use labor::aufzeichnung::{Aufzeichner, Aufzeichnung};
use labor::messung::{Messung, in_tagen};
use labor::pflege::{Mangel, Pflege};
use labor::versuch;
use simulation::zeit::SCHRITTE_JE_TAG;
use simulation::{Beduerfnis, Stoff, Welt};
use std::fmt::Write as _;
use std::process::ExitCode;
use std::time::Instant;
use std::{env, fs};

const HILFE: &str = "\
Labor der Floraunis

  labor lauf         ein Florauni leben lassen und alle Werte zusammenfassen
      --startwert N  (1)
      --tage N       (10)
      --ohne X       wasser, nahrung, licht, waerme, schlaf, zuwendung, alles
      --tabelle D    Verlauf als CSV-Datei schreiben
      --aufzeichnung D  Lauf für die Wiedergabe speichern
      --abstand N    Schritte zwischen Prüfpunkten der Aufzeichnung (1)
  labor wiedergabe D Aufzeichnung neu rechnen und erste Abweichung suchen
  labor abnahme      Abnahme von Phase 1 über viele Startwerte
      --laeufe N     (100)
      --tage N       (100)";

type Ergebnis<T> = Result<T, String>;

fn main() -> ExitCode {
    let argumente: Vec<String> = env::args().skip(1).collect();
    let ergebnis = match argumente.split_first() {
        Some((befehl, rest)) => match befehl.as_str() {
            "lauf" => lauf(rest),
            "wiedergabe" => wiedergabe(rest),
            "abnahme" => abnahme(rest),
            "hilfe" | "--help" | "-h" => {
                println!("{HILFE}");
                Ok(())
            }
            _ => Err(format!("Unbekannter Befehl: {befehl}\n\n{HILFE}")),
        },
        None => Err(HILFE.into()),
    };
    match ergebnis {
        Ok(()) => ExitCode::SUCCESS,
        Err(meldung) => {
            eprintln!("{meldung}");
            ExitCode::FAILURE
        }
    }
}

/// Zerlegt `--name wert`-Paare und lehnt unbekannte Namen ab.
fn optionen<'a>(rest: &'a [String], erlaubt: &[&str]) -> Ergebnis<Vec<(&'a str, &'a str)>> {
    rest.chunks(2)
        .map(|paar| {
            let name = paar[0].strip_prefix("--").unwrap_or("");
            if !erlaubt.contains(&name) {
                return Err(format!("Unbekannte Angabe: {}", paar[0]));
            }
            let wert = paar.get(1).ok_or(format!("Wert fehlt nach --{name}"))?;
            Ok((name, wert.as_str()))
        })
        .collect()
}

fn ganzzahl(name: &str, wert: &str) -> Ergebnis<u64> {
    wert.parse()
        .map_err(|_| format!("--{name} braucht eine ganze Zahl, nicht {wert}"))
}

fn mindestens_eins(name: &str, wert: &str) -> Ergebnis<u64> {
    match ganzzahl(name, wert)? {
        0 => Err(format!("--{name} muss mindestens 1 sein")),
        zahl => Ok(zahl),
    }
}

fn schreibe_datei(pfad: &str, inhalt: &[u8]) -> Ergebnis<()> {
    fs::write(pfad, inhalt).map_err(|e| format!("{pfad}: {e}"))
}

fn lauf(rest: &[String]) -> Ergebnis<()> {
    let (mut startwert, mut tage, mut abstand, mut mangel) = (1, 10, 1, None);
    let (mut tabelle, mut aufzeichnung) = (None, None);
    let erlaubt = [
        "startwert",
        "tage",
        "ohne",
        "tabelle",
        "aufzeichnung",
        "abstand",
    ];
    for (name, wert) in optionen(rest, &erlaubt)? {
        match name {
            "startwert" => startwert = ganzzahl(name, wert)?,
            "tage" => tage = mindestens_eins(name, wert)?,
            "abstand" => abstand = mindestens_eins(name, wert)?,
            "tabelle" => tabelle = Some(wert),
            "aufzeichnung" => aufzeichnung = Some(wert),
            _ => {
                let treffer = Mangel::ALLE.iter().find(|(name, _)| *name == wert);
                mangel = Some(treffer.ok_or(format!("--ohne kennt {wert} nicht"))?.1);
            }
        }
    }

    let mut pflege = Pflege::neu(startwert, mangel);
    let mut aufzeichner = Aufzeichner::neu(startwert, 1, abstand);
    let mut messung = Messung::default();
    let mut zeilen = tabellenkopf();
    for schritt in 0..tage * SCHRITTE_JE_TAG {
        let eingaben = pflege.eingaben(aufzeichner.welt());
        aufzeichner.schritt(&eingaben);
        let welt = aufzeichner.welt();
        messung.melde(welt, &welt.floraunis()[0]);
        // Hundert Zeilen je Spieltag genügen für einen Verlauf.
        if tabelle.is_some() && schritt % (SCHRITTE_JE_TAG / 100) == 0 {
            tabellenzeile(&mut zeilen, welt);
        }
    }

    zeige(&messung);
    if let Some(pfad) = tabelle {
        schreibe_datei(pfad, zeilen.as_bytes())?;
    }
    if let Some(pfad) = aufzeichnung {
        schreibe_datei(pfad, &aufzeichner.beende().1.speichern())?;
    }
    Ok(())
}

fn zeige(messung: &Messung) {
    println!(
        "{:<14} {:>8} {:>8} {:>8}   längste Zeit am Rand in Tagen",
        "Wert", "kleinst", "Mittel", "größt"
    );
    for (titel, reihen) in [
        ("Stoffe", &messung.stoffe),
        ("Zustände", &messung.zustaende),
        ("Bedürfnisse", &messung.beduerfnisse),
    ] {
        println!("-- {titel}");
        for r in reihen {
            println!(
                "{:<14} {:>8.3} {:>8.3} {:>8.3}   unten {:>6.2}  oben {:>6.2}",
                r.name,
                r.kleinster,
                r.mittel(),
                r.groesster,
                in_tagen(r.unten.laengste),
                in_tagen(r.oben.laengste),
            );
        }
    }
    println!();
    if let (Some(seit), Some(tod)) = (messung.anzeichen_seit, messung.tod) {
        println!(
            "Deutliche Anzeichen ab Tag {:.2}, Tod an Tag {:.2}.",
            in_tagen(seit),
            in_tagen(tod)
        );
    }
    let maengel = messung.maengel();
    if maengel.is_empty() {
        println!("Keine Auffälligkeiten.");
    } else {
        println!("Auffällig: {}", maengel.join(", "));
    }
}

fn tabellenkopf() -> String {
    let mut kopf =
        "tag,licht,waerme,feuchte,taetigkeit,gesundheit,schmerz,angst,anregung".to_string();
    for stoff in Stoff::ALLE {
        let _ = write!(kopf, ",Stoff {}", stoff.name());
    }
    for beduerfnis in Beduerfnis::ALLE {
        let _ = write!(kopf, ",Bedürfnis {}", beduerfnis.name());
    }
    kopf + "\n"
}

fn tabellenzeile(zeilen: &mut String, welt: &Welt) {
    let (klima, f) = (welt.klima(), &welt.floraunis()[0]);
    let _ = write!(
        zeilen,
        "{:.2},{:.4},{:.4},{:.4},{:?},{:.4},{:.4},{:.4},{:.4}",
        in_tagen(welt.schrittzahl()),
        klima.licht,
        klima.waerme,
        klima.feuchte,
        f.taetigkeit,
        f.gesundheit,
        f.schmerz,
        f.angst,
        f.anregung,
    );
    let stoffe = Stoff::ALLE.map(|s| f.stoffe[s]);
    let beduerfnisse = f.beduerfnisse(klima).map(|b| b.staerke);
    for wert in stoffe.iter().chain(&beduerfnisse) {
        let _ = write!(zeilen, ",{wert:.4}");
    }
    zeilen.push('\n');
}

fn wiedergabe(rest: &[String]) -> Ergebnis<()> {
    let [pfad] = rest else {
        return Err("Bitte genau eine Datei angeben.".into());
    };
    let bytes = fs::read(pfad).map_err(|e| format!("{pfad}: {e}"))?;
    let aufzeichnung = Aufzeichnung::laden(&bytes).map_err(|e| format!("{pfad}: {e}"))?;
    match aufzeichnung.wiedergeben() {
        Ok(_) => {
            println!("Alle {} Schritte stimmen überein.", aufzeichnung.schritte());
            Ok(())
        }
        Err(abweichung) => Err(format!("Erste Abweichung: {abweichung}")),
    }
}

fn abnahme(rest: &[String]) -> Ergebnis<()> {
    let (mut laeufe, mut tage) = (100, 100);
    for (name, wert) in optionen(rest, &["laeufe", "tage"])? {
        match name {
            "laeufe" => laeufe = mindestens_eins(name, wert)?,
            _ => tage = mindestens_eins(name, wert)?,
        }
    }

    let beginn = Instant::now();
    let messungen = versuch::reihe(laeufe, |startwert| {
        versuch::lebenslauf(startwert, tage, None)
    });
    // Nicht nach stdout, damit sich zwei Ausgaben direkt vergleichen lassen.
    eprintln!("Rechenzeit: {:.1} s", beginn.elapsed().as_secs_f64());

    println!("{laeufe} Läufe über {tage} Tage bei guter Versorgung\n");
    println!(
        "{:<14} {:>8} {:>8} {:>8}   längste Zeit am Rand / kritisch in Tagen",
        "Wert", "kleinst", "Mittel", "größt"
    );
    let anzahl_reihen = messungen[0].1.reihen().count();
    let erstes_beduerfnis = anzahl_reihen - Beduerfnis::ANZAHL;
    for i in 0..anzahl_reihen {
        let reihen: Vec<_> = messungen
            .iter()
            .filter_map(|(_, m)| m.reihen().nth(i))
            .collect();
        let laengste = |dauer: &dyn Fn(usize) -> u64| {
            in_tagen((0..reihen.len()).map(dauer).max().unwrap_or(0))
        };
        print!(
            "{:<14} {:>8.3} {:>8.3} {:>8.3}   unten {:>6.2}  oben {:>6.2}",
            reihen[0].name,
            reihen.iter().map(|r| r.kleinster).fold(f64::MAX, f64::min),
            reihen.iter().map(|r| r.mittel()).sum::<f64>() / reihen.len() as f64,
            reihen.iter().map(|r| r.groesster).fold(f64::MIN, f64::max),
            laengste(&|n| reihen[n].unten.laengste),
            laengste(&|n| reihen[n].oben.laengste),
        );
        match i.checked_sub(erstes_beduerfnis) {
            Some(b) => println!(
                "  kritisch {:>6.2}",
                laengste(&|n| messungen[n].1.kritisch[b].laengste)
            ),
            None => println!(),
        }
    }

    println!();
    let mut verstoesse = 0;
    for (startwert, messung) in &messungen {
        let maengel = messung.maengel();
        if !maengel.is_empty() {
            verstoesse += 1;
            println!("Startwert {startwert}: {}", maengel.join(", "));
        }
    }
    if verstoesse == 0 {
        println!("Bestanden: alle überleben, kein Wert entgleist oder klebt.");
        Ok(())
    } else {
        Err(format!("Nicht bestanden: {verstoesse} von {laeufe} Läufen"))
    }
}

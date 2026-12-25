//! Aufzeichnung und Wiedergabe mit Prüfsummen je Phase (Kapitel 9).
//!
//! Gespeichert werden Startwert, Eingaben und Prüfsummen, nicht der Zustand.
//! Die Wiedergabe rechnet den Lauf neu und findet die erste Abweichung.

use simulation::daten::{self, Fehler, Leser, Pruefsumme, Senke, Zustand};
use simulation::{Eingabe, Phase, Welt};
use std::fmt;

const DATEIART: [u8; 8] = *b"FLORLAUF";
const DATEIVERSION: u64 = 1;

/// Fortlaufende Prüfsummen, eine je Phase.
type Summen = [Pruefsumme; Phase::ANZAHL];

#[derive(Clone, Debug, PartialEq)]
struct Eintrag {
    schritt: u64,
    eingabe: Eingabe,
}

#[derive(Clone, Debug, PartialEq)]
struct Pruefpunkt(Summen);

#[derive(Clone, Debug, PartialEq)]
pub struct Aufzeichnung {
    startwert: u64,
    floraunis: u64,
    schritte: u64,
    /// Schritte zwischen zwei Prüfpunkten. Nur bei 1 lässt sich die
    /// abweichende Phase bestimmen.
    abstand: u64,
    eintraege: Vec<Eintrag>,
    pruefpunkte: Vec<Pruefpunkt>,
}

/// Erste Stelle, an der eine Wiedergabe nicht mehr passt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Abweichung {
    /// Der Fehler liegt in einem dieser Schritte (gezählt ab 0).
    pub von: u64,
    pub bis: u64,
    /// Nur bekannt, wenn `von` und `bis` gleich sind.
    pub phase: Option<Phase>,
}

impl fmt::Display for Abweichung {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.phase {
            Some(phase) => write!(f, "Schritt {}, Phase {phase:?}", self.von),
            None => write!(
                f,
                "zwischen Schritt {} und {} (für die genaue Phase mit --abstand 1 aufzeichnen)",
                self.von, self.bis
            ),
        }
    }
}

fn startwelt(startwert: u64, floraunis: u64) -> Welt {
    let mut welt = Welt::neu(startwert);
    for _ in 0..floraunis {
        welt.setze_florauni();
    }
    welt
}

fn schritt_mit_summen(welt: &mut Welt, eingaben: &[Eingabe], summen: &mut Summen) {
    welt.schritt_beobachtet(eingaben, |phase, welt| {
        welt.schreibe(&mut summen[phase as usize]);
    });
}

/// Eine Welt, deren Lauf mitgeschrieben wird.
pub struct Aufzeichner {
    welt: Welt,
    summen: Summen,
    aufzeichnung: Aufzeichnung,
}

impl Aufzeichner {
    pub fn neu(startwert: u64, floraunis: u64, abstand: u64) -> Self {
        Self {
            welt: startwelt(startwert, floraunis),
            summen: Summen::default(),
            aufzeichnung: Aufzeichnung {
                startwert,
                floraunis,
                schritte: 0,
                abstand: abstand.max(1),
                eintraege: Vec::new(),
                pruefpunkte: Vec::new(),
            },
        }
    }

    pub fn welt(&self) -> &Welt {
        &self.welt
    }

    pub fn schritt(&mut self, eingaben: &[Eingabe]) {
        let a = &mut self.aufzeichnung;
        a.eintraege.extend(eingaben.iter().map(|&eingabe| Eintrag {
            schritt: a.schritte,
            eingabe,
        }));
        schritt_mit_summen(&mut self.welt, eingaben, &mut self.summen);
        a.schritte += 1;
        if a.schritte.is_multiple_of(a.abstand) {
            a.pruefpunkte.push(Pruefpunkt(self.summen));
        }
    }

    /// Schließt ab. Der letzte Schritt bekommt immer einen Prüfpunkt.
    pub fn beende(mut self) -> (Welt, Aufzeichnung) {
        let a = &mut self.aufzeichnung;
        if !a.schritte.is_multiple_of(a.abstand) {
            a.pruefpunkte.push(Pruefpunkt(self.summen));
        }
        (self.welt, self.aufzeichnung)
    }
}

impl Aufzeichnung {
    pub fn schritte(&self) -> u64 {
        self.schritte
    }

    /// Rechnet den Lauf neu und gibt die Welt am Ende zurück.
    pub fn wiedergeben(&self) -> Result<Welt, Abweichung> {
        self.wiedergeben_mit(|_| ())
    }

    /// Wie [`Self::wiedergeben`], `eingriff` läuft vor jedem Schritt. Damit
    /// lässt sich prüfen, ob etwa Speichern und Laden den Lauf verändert.
    pub fn wiedergeben_mit(&self, mut eingriff: impl FnMut(&mut Welt)) -> Result<Welt, Abweichung> {
        let mut welt = startwelt(self.startwert, self.floraunis);
        let mut summen = Summen::default();
        let mut eintraege = self.eintraege.iter().peekable();
        let mut pruefpunkte = self.pruefpunkte.iter();
        let mut eingaben = Vec::new();
        let mut geprueft_bis = 0;

        for schritt in 0..self.schritte {
            eingaben.clear();
            while let Some(e) = eintraege.next_if(|e| e.schritt == schritt) {
                eingaben.push(e.eingabe);
            }
            eingriff(&mut welt);
            schritt_mit_summen(&mut welt, &eingaben, &mut summen);

            let fertig = schritt + 1;
            if fertig.is_multiple_of(self.abstand) || fertig == self.schritte {
                let soll = pruefpunkte.next().map(|p| p.0);
                if soll != Some(summen) {
                    let phase = soll.filter(|_| geprueft_bis == schritt).and_then(|soll| {
                        Phase::ALLE
                            .into_iter()
                            .find(|&p| soll[p as usize] != summen[p as usize])
                    });
                    return Err(Abweichung {
                        von: geprueft_bis,
                        bis: schritt,
                        phase,
                    });
                }
                geprueft_bis = fertig;
            }
        }
        Ok(welt)
    }

    pub fn speichern(&self) -> Vec<u8> {
        daten::verpacke(DATEIART, DATEIVERSION, self)
    }

    pub fn laden(bytes: &[u8]) -> Result<Self, Fehler> {
        daten::entpacke(DATEIART, DATEIVERSION, bytes)
    }
}

impl Zustand for Eintrag {
    fn schreibe(&self, senke: &mut impl Senke) {
        senke.wort(self.schritt);
        self.eingabe.schreibe(senke);
    }

    fn lies(leser: &mut Leser) -> Result<Self, Fehler> {
        Ok(Self {
            schritt: leser.wort()?,
            eingabe: Eingabe::lies(leser)?,
        })
    }
}

impl Zustand for Pruefpunkt {
    fn schreibe(&self, senke: &mut impl Senke) {
        self.0.iter().for_each(|summe| senke.wort(summe.0));
    }

    fn lies(leser: &mut Leser) -> Result<Self, Fehler> {
        let mut summen = Summen::default();
        for summe in &mut summen {
            summe.0 = leser.wort()?;
        }
        Ok(Self(summen))
    }
}

impl Zustand for Aufzeichnung {
    fn schreibe(&self, senke: &mut impl Senke) {
        senke.wort(self.startwert);
        senke.wort(self.floraunis);
        senke.wort(self.schritte);
        senke.wort(self.abstand);
        daten::schreibe_liste(&self.eintraege, senke);
        daten::schreibe_liste(&self.pruefpunkte, senke);
    }

    fn lies(leser: &mut Leser) -> Result<Self, Fehler> {
        Ok(Self {
            startwert: leser.wort()?,
            floraunis: leser.wort()?,
            schritte: leser.wort()?,
            abstand: leser.wort()?.max(1),
            eintraege: daten::lies_liste(leser)?,
            pruefpunkte: daten::lies_liste(leser)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pflege::Pflege;
    use simulation::Gabe;

    fn lauf(startwert: u64, schritte: u64, abstand: u64) -> (Welt, Aufzeichnung) {
        let mut pflege = Pflege::neu(startwert, None);
        let mut aufzeichner = Aufzeichner::neu(startwert, 2, abstand);
        for _ in 0..schritte {
            let eingaben = pflege.eingaben(aufzeichner.welt());
            aufzeichner.schritt(&eingaben);
        }
        aufzeichner.beende()
    }

    #[test]
    fn gleicher_startwert_ergibt_denselben_lauf() {
        let (welt, aufzeichnung) = lauf(11, 15_000, 1);
        assert_eq!(lauf(11, 15_000, 1), (welt.clone(), aufzeichnung.clone()));
        assert_ne!(lauf(12, 15_000, 1).1.pruefpunkte, aufzeichnung.pruefpunkte);

        let gelesen = Aufzeichnung::laden(&aufzeichnung.speichern()).unwrap();
        assert_eq!(gelesen, aufzeichnung);
        assert_eq!(gelesen.wiedergeben(), Ok(welt));
    }

    #[test]
    fn speichern_und_laden_veraendert_den_lauf_nicht() {
        let (welt, aufzeichnung) = lauf(11, 15_000, 700);
        let ergebnis = aufzeichnung.wiedergeben_mit(|welt| {
            if welt.schrittzahl() % 37 == 0 {
                *welt = Welt::laden(&welt.speichern()).unwrap();
            }
        });
        assert_eq!(ergebnis, Ok(welt));
    }

    #[test]
    fn erste_abweichung_wird_mit_schritt_und_phase_gefunden() {
        let (_, mut aufzeichnung) = lauf(11, 3_000, 1);
        // Eine heimliche zusätzliche Gabe wirkt in der Phase Handlungen.
        let kennung = Welt::neu(0).setze_florauni();
        let stelle = aufzeichnung
            .eintraege
            .partition_point(|e| e.schritt <= 1_234);
        let eintrag = Eintrag {
            schritt: 1_234,
            eingabe: Eingabe::Gabe(kennung, Gabe::Schmerz, 1e-9),
        };
        aufzeichnung.eintraege.insert(stelle, eintrag.clone());
        assert_eq!(
            aufzeichnung.wiedergeben(),
            Err(Abweichung {
                von: 1_234,
                bis: 1_234,
                phase: Some(Phase::Handlungen)
            })
        );

        let (_, mut grob) = lauf(11, 3_000, 500);
        grob.eintraege.insert(stelle, eintrag);
        assert_eq!(
            grob.wiedergeben(),
            Err(Abweichung {
                von: 1_000,
                bis: 1_499,
                phase: None
            })
        );
    }
}

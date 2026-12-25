//! Körper eines Florauni: Stoffwechsel, Bedürfnisse, Gesundheit (Kapitel 4).
//!
//! Alle Raten gelten je Spieltag. Sämtliche Zahlen hier sind Startwerte (S).
//! Lebensphasen und Gene fehlen noch, jedes Florauni ist ein altersloser
//! Erwachsener.

use crate::daten::{Fehler, Leser, Senke, Zustand};
use crate::eingabe::Gabe;
use crate::klima::Klima;
use crate::stoffe::{Stoff, Stoffe, Umwandlung};
use crate::zufall::{Bereich, Zufall};
use crate::{anteil, rampe};
use Stoff::*;

/// Unterhalb dieser Gesundheit sind Anzeichen deutlich zu sehen.
pub const GESUNDHEIT_ANZEICHEN: f64 = 0.5;

/// Größter Verlust an Gesundheit je Spieltag, gleich aus wie vielen Ursachen.
/// Von [`GESUNDHEIT_ANZEICHEN`] bis zum Tod vergeht so immer mindestens ein
/// halber Spieltag.
const SCHADEN_HOECHSTENS: f64 = 0.9;

/// Feste Kennung, wird innerhalb einer Welt nie wiederverwendet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Kennung(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taetigkeit {
    Schlafen,
    Ruhen,
    Bewegen,
}

impl Zustand for Taetigkeit {
    fn schreibe(&self, senke: &mut impl Senke) {
        senke.wort(*self as u64);
    }

    fn lies(leser: &mut Leser) -> Result<Self, Fehler> {
        match leser.wort()? {
            0 => Ok(Taetigkeit::Schlafen),
            1 => Ok(Taetigkeit::Ruhen),
            2 => Ok(Taetigkeit::Bewegen),
            _ => Err(Fehler::Beschaedigt),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beduerfnis {
    Wasser,
    Naehrstoffe,
    Licht,
    Waerme,
    Ruhe,
    Naehe,
    Neugier,
}

impl Beduerfnis {
    pub const ANZAHL: usize = 7;
    pub const ALLE: [Beduerfnis; Self::ANZAHL] = [
        Beduerfnis::Wasser,
        Beduerfnis::Naehrstoffe,
        Beduerfnis::Licht,
        Beduerfnis::Waerme,
        Beduerfnis::Ruhe,
        Beduerfnis::Naehe,
        Beduerfnis::Neugier,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Beduerfnis::Wasser => "Wasser",
            Beduerfnis::Naehrstoffe => "Nährstoffe",
            Beduerfnis::Licht => "Licht",
            Beduerfnis::Waerme => "Wärme",
            Beduerfnis::Ruhe => "Ruhe",
            Beduerfnis::Naehe => "Nähe",
            Beduerfnis::Neugier => "Neugier",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Richtung {
    ZuWenig,
    ZuViel,
}

/// Wie stark ein Bedürfnis ist, von 0 (erfüllt) bis 1 (kritisch).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bedarf {
    pub staerke: f64,
    pub richtung: Richtung,
}

impl Bedarf {
    fn zu_wenig(staerke: f64) -> Self {
        Self {
            staerke,
            richtung: Richtung::ZuWenig,
        }
    }

    fn aus(zu_wenig: f64, zu_viel: f64) -> Self {
        if zu_viel > zu_wenig {
            Self {
                staerke: zu_viel,
                richtung: Richtung::ZuViel,
            }
        } else {
            Self::zu_wenig(zu_wenig)
        }
    }

    /// 0 bis kurz vor dem kritischen Bereich, danach steil bis 1.
    fn kritisch(self) -> f64 {
        rampe(self.staerke, 0.8, 1.0)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Florauni {
    pub kennung: Kennung,
    pub taetigkeit: Taetigkeit,
    pub stoffe: Stoffe,
    /// Bei 0 ist das Florauni tot, sein Zustand ändert sich dann nicht mehr.
    pub gesundheit: f64,
    pub schmerz: f64,
    pub angst: f64,
    /// Nachklang neuer Erlebnisse, daraus ergibt sich die Neugier.
    pub anregung: f64,
    zufall: Zufall,
}

impl Florauni {
    pub(crate) fn neu(kennung: Kennung, startwert: u64) -> Self {
        let mut zufall = Zufall::strom(startwert, Bereich::Florauni, kennung.0);
        let mut stoffe = Stoffe::default();
        for (stoff, mitte) in [
            (Wasser, 1.0),
            (Naehrsaft, 0.9),
            (Energie, 0.7),
            (Muedstoff, 0.15),
            (Unruhe, 0.05),
            (Bindungsstoff, 0.5),
            (Abwehrstoff, 0.5),
        ] {
            stoffe[stoff] = mitte * zufall.zwischen(0.8, 1.2);
        }
        Self {
            kennung,
            taetigkeit: Taetigkeit::Ruhen,
            stoffe,
            gesundheit: 0.9,
            schmerz: 0.0,
            angst: 0.0,
            anregung: 0.5,
            zufall,
        }
    }

    pub fn lebt(&self) -> bool {
        self.gesundheit > 0.0
    }

    /// Bedürfnisse in der Reihenfolge von [`Beduerfnis::ALLE`]. Sie werden
    /// immer frisch berechnet und nirgends gespeichert.
    pub fn beduerfnisse(&self, klima: &Klima) -> [Bedarf; Beduerfnis::ANZAHL] {
        let s = &self.stoffe;
        // Dunkelheit stört erst, wenn die Energie knapp wird. Sonst wäre jede
        // Nacht ein Notstand.
        let dunkel = rampe(klima.licht, 0.4, 0.0) * rampe(s[Energie], 0.7, 0.1);
        [
            Bedarf::zu_wenig(rampe(s[Wasser], 1.1, 0.1)),
            Bedarf::zu_wenig(rampe(s[Naehrsaft], 1.0, 0.05)),
            Bedarf::aus(dunkel, rampe(klima.licht, 0.8, 1.2)),
            Bedarf::aus(
                rampe(klima.waerme, 0.45, 0.1),
                rampe(klima.waerme, 0.6, 0.95),
            ),
            Bedarf::zu_wenig(rampe(s[Muedstoff], 0.1, 0.9)),
            Bedarf::aus(
                rampe(s[Bindungsstoff], 0.5, 0.0),
                rampe(s[Bindungsstoff], 0.75, 1.0),
            ),
            Bedarf::zu_wenig(rampe(self.anregung, 0.8, 0.0)),
        ]
    }

    pub fn bedarf(&self, beduerfnis: Beduerfnis, klima: &Klima) -> Bedarf {
        self.beduerfnisse(klima)[beduerfnis as usize]
    }

    /// Ein Schritt Stoffwechsel über `dt` Spieltage.
    pub(crate) fn stoffwechsel(&mut self, klima: &Klima, dt: f64) {
        if !self.lebt() {
            return;
        }
        let s = self.stoffe;
        let bedarf = self.beduerfnisse(klima);
        let schlaeft = self.taetigkeit == Taetigkeit::Schlafen;
        let bewegt = self.taetigkeit == Taetigkeit::Bewegen;
        let wenn = |bedingung: bool, wert: f64| if bedingung { wert } else { 0.0 };
        let aktiv = if schlaeft { 0.6 } else { 1.0 };
        let hitze = rampe(klima.waerme, 0.6, 1.0);
        let schimmel = klima.schimmelneigung();

        // Umwandlungen im Körper. Heilung steht vorn, weil ihr Ausmaß unten
        // für die Gesundheit gebraucht wird.
        let [heilung, ..] = self.stoffe.wandle_um(&[
            // Heilung braucht Energie und gelingt ausgeruht und schlafend besser.
            Umwandlung::neu(
                &[(Energie, 1.0)],
                &[],
                dt * 0.8
                    * (1.0 - self.gesundheit)
                    * s[Energie]
                    * (1.0 - bedarf[Beduerfnis::Ruhe as usize].staerke)
                    * if schlaeft { 1.5 } else { 0.8 },
            ),
            // Verdunstung
            Umwandlung::neu(
                &[(Wasser, 1.0)],
                &[],
                dt * 1.2 * aktiv * (1.0 + 2.0 * hitze),
            ),
            // Nährsaft wird mit Licht zu Energie, volle Speicher bremsen.
            Umwandlung::neu(
                &[(Naehrsaft, 1.0)],
                &[(Energie, 0.9)],
                dt * 16.0
                    * klima.licht
                    * (s[Naehrsaft] / (s[Naehrsaft] + 0.3))
                    * (1.0 - s[Energie]),
            ),
            // Grundumsatz
            Umwandlung::neu(&[(Energie, 1.0)], &[], dt * 0.6 * aktiv),
            // Bewegung
            Umwandlung::neu(
                &[(Energie, 1.0)],
                &[(Muedstoff, 0.4)],
                dt * wenn(bewegt, 0.9),
            ),
            // Unruhe zehrt an der Energie.
            Umwandlung::neu(&[(Energie, 1.0)], &[], dt * 0.8 * s[Unruhe]),
            // Ein gesunder Körper baut Abwehr auf.
            Umwandlung::neu(
                &[(Energie, 1.0)],
                &[(Abwehrstoff, 1.0)],
                dt * 0.3 * self.gesundheit * (1.0 - s[Abwehrstoff]),
            ),
            // Abwehr bekämpft Sporen und wird dabei verbraucht.
            Umwandlung::neu(
                &[(Sporenlast, 1.0), (Abwehrstoff, 0.5)],
                &[],
                dt * 5.0 * s[Sporenlast] * s[Abwehrstoff],
            ),
            // Geborgenheit beruhigt.
            Umwandlung::neu(
                &[(Unruhe, 1.0), (Bindungsstoff, 0.2)],
                &[],
                dt * 6.0 * s[Unruhe] * s[Bindungsstoff],
            ),
            // Abbau
            Umwandlung::neu(
                &[(Muedstoff, 1.0)],
                &[],
                dt * wenn(schlaeft, 7.0) * s[Muedstoff],
            ),
            Umwandlung::neu(&[(Unruhe, 1.0)], &[], dt * 4.0 * s[Unruhe]),
            Umwandlung::neu(&[(Bindungsstoff, 1.0)], &[], dt * 1.2 * s[Bindungsstoff]),
            Umwandlung::neu(&[(Gift, 1.0)], &[], dt * 0.8 * s[Gift]),
            Umwandlung::neu(&[(Abwehrstoff, 1.0)], &[], dt * 0.2 * s[Abwehrstoff]),
        ]);

        // Quellen, die kein Stoff des Körpers sind: Wachsein, Gefühle, Luft.
        let not =
            bedarf.iter().map(|b| b.staerke * b.staerke).sum::<f64>() / Beduerfnis::ANZAHL as f64;
        let erregung = self.schmerz + self.angst + not;
        let mut quellen = Stoffe::default();
        quellen[Muedstoff] = dt * wenn(!schlaeft, 0.9) * (1.0 - s[Muedstoff]);
        quellen[Unruhe] = dt * 6.0 * erregung * (1.0 - s[Unruhe]);
        // Einzelne Sporen fliegen immer, bei Schimmelklima wachsen sie auch.
        quellen[Sporenlast] =
            dt * (0.05 + schimmel * (1.0 + 3.0 * s[Sporenlast])) * (1.0 - s[Sporenlast]);
        self.stoffe.nimm_auf(&quellen);

        let mangel = 0.7 * bedarf[Beduerfnis::Wasser as usize].kritisch()
            + 0.3 * bedarf[Beduerfnis::Naehrstoffe as usize].kritisch()
            + 0.4 * rampe(s[Energie], 0.1, 0.0)
            + 0.5 * bedarf[Beduerfnis::Waerme as usize].kritisch()
            + 0.3 * bedarf[Beduerfnis::Ruhe as usize].kritisch();
        let verschleiss = 0.02;
        let schaden = verschleiss + mangel + 0.5 * s[Gift] + 0.8 * s[Sporenlast] * s[Sporenlast];
        self.gesundheit = anteil(self.gesundheit + heilung - dt * schaden.min(SCHADEN_HOECHSTENS));

        self.schmerz -= self.schmerz * (dt * 15.0).min(1.0);
        self.angst -= self.angst * (dt * 10.0).min(1.0);
        self.anregung -= self.anregung * (dt * 2.0 * aktiv).min(1.0);
    }

    /// Wendet alle Gaben eines Schritts gemeinsam an. Ihre Reihenfolge spielt
    /// bis auf Rundung keine Rolle.
    pub(crate) fn nimm_gaben(&mut self, gaben: impl Iterator<Item = (Gabe, f64)>) {
        if !self.lebt() {
            return;
        }
        let mut quelle = Stoffe::default();
        let (mut schmerz, mut angst, mut anregung) = (0.0, 0.0, 0.0);
        for (gabe, menge) in gaben {
            // Fehlerhafte Mengen (auch NaN) zählen als keine Gabe.
            let menge = if menge > 0.0 { menge.min(1.0) } else { 0.0 };
            match gabe {
                Gabe::Wasser => quelle[Wasser] += menge,
                Gabe::Nahrung => quelle[Naehrsaft] += menge,
                Gabe::Bitterblatt => {
                    quelle[Naehrsaft] += 0.3 * menge;
                    quelle[Gift] += 0.25 * menge;
                }
                Gabe::Heilkraut => {
                    quelle[Naehrsaft] += 0.1 * menge;
                    quelle[Abwehrstoff] += 0.5 * menge;
                }
                Gabe::Zuwendung => quelle[Bindungsstoff] += menge,
                Gabe::Anregung => anregung += menge,
                Gabe::Schmerz => schmerz += menge,
                Gabe::Schreck => angst += menge,
            }
        }
        self.stoffe.nimm_auf(&quelle);
        self.schmerz = anteil(self.schmerz + schmerz);
        self.angst = anteil(self.angst + angst);
        self.anregung = anteil(self.anregung + anregung);
    }
}

impl Zustand for Florauni {
    fn schreibe(&self, senke: &mut impl Senke) {
        senke.wort(self.kennung.0);
        self.taetigkeit.schreibe(senke);
        self.stoffe.schreibe(senke);
        senke.zahl(self.gesundheit);
        senke.zahl(self.schmerz);
        senke.zahl(self.angst);
        senke.zahl(self.anregung);
        self.zufall.schreibe(senke);
    }

    fn lies(leser: &mut Leser) -> Result<Self, Fehler> {
        Ok(Self {
            kennung: Kennung(leser.wort()?),
            taetigkeit: Taetigkeit::lies(leser)?,
            stoffe: Stoffe::lies(leser)?,
            gesundheit: leser.zahl()?,
            schmerz: leser.zahl()?,
            angst: leser.zahl()?,
            anregung: leser.zahl()?,
            zufall: Zufall::lies(leser)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mildes_klima() -> Klima {
        let mut klima = Klima::neu(1);
        klima.licht = 0.5;
        klima
    }

    #[test]
    fn zu_viel_und_zu_wenig_sind_unterscheidbar() {
        let mut klima = mildes_klima();
        let f = Florauni::neu(Kennung(1), 1);
        assert_eq!(f.bedarf(Beduerfnis::Waerme, &klima).staerke, 0.0);
        klima.waerme = 0.2;
        let kalt = f.bedarf(Beduerfnis::Waerme, &klima);
        klima.waerme = 0.9;
        let heiss = f.bedarf(Beduerfnis::Waerme, &klima);
        assert!(kalt.staerke > 0.5 && kalt.richtung == Richtung::ZuWenig);
        assert!(heiss.staerke > 0.5 && heiss.richtung == Richtung::ZuViel);
    }

    #[test]
    fn stoffe_wirken_wie_in_der_tabelle() {
        let start = Florauni::neu(Kennung(1), 1);
        let mild = mildes_klima();
        // Ein Zehntel Spieltag unter leicht veränderten Bedingungen.
        let nach = |klima: &Klima, aendern: &dyn Fn(&mut Florauni)| {
            let mut f = start.clone();
            aendern(&mut f);
            for _ in 0..1_200 {
                f.stoffwechsel(klima, crate::zeit::SCHRITTDAUER);
            }
            f
        };
        let normal = nach(&mild, &|_| ());

        let mut heiss = mild.clone();
        heiss.waerme = 0.9;
        assert!(nach(&heiss, &|_| ()).stoffe[Wasser] < normal.stoffe[Wasser]);

        let mut dunkel = mild.clone();
        dunkel.licht = 0.0;
        assert!(nach(&dunkel, &|_| ()).stoffe[Energie] < normal.stoffe[Energie]);
        assert_eq!(
            nach(&dunkel, &|_| ()).stoffe[Naehrsaft],
            start.stoffe[Naehrsaft]
        );

        let mut klamm = mild.clone();
        (klamm.waerme, klamm.feuchte) = (0.2, 0.9);
        assert!(nach(&klamm, &|_| ()).stoffe[Sporenlast] > normal.stoffe[Sporenlast]);

        let bewegt = nach(&mild, &|f| f.taetigkeit = Taetigkeit::Bewegen);
        assert!(bewegt.stoffe[Energie] < normal.stoffe[Energie]);
        assert!(bewegt.stoffe[Muedstoff] > normal.stoffe[Muedstoff]);

        let schlaf = nach(&mild, &|f| f.taetigkeit = Taetigkeit::Schlafen);
        assert!(schlaf.stoffe[Muedstoff] < start.stoffe[Muedstoff]);

        let verletzt = nach(&mild, &|f| f.schmerz = 1.0);
        assert!(verletzt.stoffe[Unruhe] > normal.stoffe[Unruhe]);
        assert!(verletzt.stoffe[Energie] < normal.stoffe[Energie]);
        let getroestet = nach(&mild, &|f| {
            f.schmerz = 1.0;
            f.stoffe[Bindungsstoff] = 1.0;
        });
        assert!(getroestet.stoffe[Unruhe] < verletzt.stoffe[Unruhe]);

        let vergiftet = nach(&mild, &|f| f.stoffe[Gift] = 0.5);
        assert!(vergiftet.gesundheit < normal.gesundheit);
        assert!(vergiftet.stoffe[Gift] < 0.5);

        let befallen = nach(&mild, &|f| f.stoffe[Sporenlast] = 0.5);
        let abwehrend = nach(&mild, &|f| {
            f.stoffe[Sporenlast] = 0.5;
            f.stoffe[Abwehrstoff] = 1.0;
        });
        assert!(abwehrend.stoffe[Sporenlast] < befallen.stoffe[Sporenlast]);
    }

    #[test]
    fn raten_haengen_nicht_an_der_schrittlaenge() {
        let klima = mildes_klima();
        let nach_halbem_tag = |schritte: u32| {
            let mut f = Florauni::neu(Kennung(1), 1);
            for _ in 0..schritte {
                f.stoffwechsel(&klima, 0.5 / f64::from(schritte));
            }
            f
        };
        let (grob, fein) = (nach_halbem_tag(3_000), nach_halbem_tag(12_000));
        for stoff in Stoff::ALLE {
            assert!(
                (grob.stoffe[stoff] - fein.stoffe[stoff]).abs() < 0.002,
                "{stoff:?}"
            );
        }
        assert!((grob.gesundheit - fein.gesundheit).abs() < 0.002);
    }

    #[test]
    fn selbst_alle_uebel_zugleich_lassen_einen_halben_tag_zeit() {
        let mut klima = mildes_klima();
        (klima.licht, klima.waerme, klima.feuchte) = (0.0, 0.0, 1.0);
        let mut f = Florauni::neu(Kennung(1), 1);
        f.gesundheit = GESUNDHEIT_ANZEICHEN;
        let mut schritte = 0;
        while f.lebt() {
            for stoff in Stoff::ALLE {
                f.stoffe[stoff] = match stoff {
                    Muedstoff | Unruhe | Gift | Sporenlast => 1.0,
                    _ => 0.0,
                };
            }
            f.schmerz = 1.0;
            f.stoffwechsel(&klima, crate::zeit::SCHRITTDAUER);
            schritte += 1;
        }
        assert!(schritte >= crate::zeit::SCHRITTE_JE_TAG / 2, "{schritte}");
    }

    #[test]
    fn fehlerhafte_gaben_richten_nichts_an() {
        let mut f = Florauni::neu(Kennung(1), 1);
        let vorher = f.clone();
        let falsch = [f64::NAN, -1.0, f64::NEG_INFINITY];
        f.nimm_gaben(falsch.into_iter().map(|menge| (Gabe::Wasser, menge)));
        assert_eq!(f, vorher);
    }
}

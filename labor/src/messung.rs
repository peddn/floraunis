//! Überwacht alle Werte eines Florauni während eines Laufs.

use simulation::zeit::SCHRITTE_JE_TAG;
use simulation::{Beduerfnis, Florauni, GESUNDHEIT_ANZEICHEN, Stoff, Welt};

/// So nah an der Grenze (Anteil des Bereichs) gilt ein Wert als am Rand (S).
const RAND: f64 = 0.005;
/// So viele Spieltage am Stück am Rand gelten als festklebend (S).
const KLEBT_AB_TAGEN: f64 = 2.0;
/// Ab dieser Stärke zählt ein Bedürfnis als kritisch (S).
const KRITISCH: f64 = 0.9;

pub fn in_tagen(schritte: u64) -> f64 {
    schritte as f64 / SCHRITTE_JE_TAG as f64
}

/// Längste ununterbrochene Dauer, in der eine Bedingung galt.
#[derive(Clone, Copy, Debug, Default)]
pub struct Dauer {
    laufend: u64,
    pub laengste: u64,
}

impl Dauer {
    fn melde(&mut self, gilt: bool) {
        self.laufend = if gilt { self.laufend + 1 } else { 0 };
        self.laengste = self.laengste.max(self.laufend);
    }
}

#[derive(Clone, Debug)]
pub struct Reihe {
    pub name: &'static str,
    obergrenze: f64,
    /// 0 ist der gesunde Ruhewert: Ohne Anlass gibt es weder Gift noch Schmerz
    /// noch Angst. Am unteren Rand zu liegen ist dann kein Fehler.
    ruht_bei_null: bool,
    pub kleinster: f64,
    pub groesster: f64,
    summe: f64,
    anzahl: u64,
    pub unten: Dauer,
    pub oben: Dauer,
    entgleist: bool,
}

impl Reihe {
    fn neu(name: &'static str, obergrenze: f64, ruht_bei_null: bool) -> Self {
        Self {
            name,
            obergrenze,
            ruht_bei_null,
            kleinster: f64::INFINITY,
            groesster: f64::NEG_INFINITY,
            summe: 0.0,
            anzahl: 0,
            unten: Dauer::default(),
            oben: Dauer::default(),
            entgleist: false,
        }
    }

    fn melde(&mut self, wert: f64) {
        // Schließt ungültige Zahlen ein, sie liegen in keinem Bereich.
        self.entgleist |= !(0.0..=self.obergrenze).contains(&wert);
        self.kleinster = self.kleinster.min(wert);
        self.groesster = self.groesster.max(wert);
        self.summe += wert;
        self.anzahl += 1;
        let rand = RAND * self.obergrenze;
        self.unten.melde(wert <= rand);
        self.oben.melde(wert >= self.obergrenze - rand);
    }

    pub fn mittel(&self) -> f64 {
        self.summe / self.anzahl as f64
    }

    fn mangel(&self) -> Option<String> {
        let klebt = |dauer: Dauer| in_tagen(dauer.laengste) > KLEBT_AB_TAGEN;
        if self.entgleist {
            Some(format!("{} ist entgleist", self.name))
        } else if klebt(self.oben) || (klebt(self.unten) && !self.ruht_bei_null) {
            Some(format!("{} klebt an der Grenze", self.name))
        } else {
            None
        }
    }
}

#[derive(Clone, Debug)]
pub struct Messung {
    pub stoffe: Vec<Reihe>,
    pub zustaende: Vec<Reihe>,
    pub beduerfnisse: Vec<Reihe>,
    /// Längste kritische Dauer je Bedürfnis.
    pub kritisch: [Dauer; Beduerfnis::ANZAHL],
    /// Schritt, seit dem deutliche Anzeichen ohne Unterbrechung bestehen.
    pub anzeichen_seit: Option<u64>,
    pub tod: Option<u64>,
}

impl Default for Messung {
    fn default() -> Self {
        let zustand = |name, ruht| Reihe::neu(name, 1.0, ruht);
        Self {
            stoffe: Stoff::ALLE
                .map(|s| Reihe::neu(s.name(), s.obergrenze(), s == Stoff::Gift))
                .into(),
            zustaende: vec![
                zustand("Gesundheit", false),
                zustand("Schmerz", true),
                zustand("Angst", true),
                zustand("Anregung", false),
            ],
            beduerfnisse: Beduerfnis::ALLE.map(|b| zustand(b.name(), false)).into(),
            kritisch: Default::default(),
            anzeichen_seit: None,
            tod: None,
        }
    }
}

impl Messung {
    pub fn melde(&mut self, welt: &Welt, florauni: &Florauni) {
        if self.tod.is_some() {
            return;
        }
        for (reihe, stoff) in self.stoffe.iter_mut().zip(Stoff::ALLE) {
            reihe.melde(florauni.stoffe[stoff]);
        }
        let zustaende = [
            florauni.gesundheit,
            florauni.schmerz,
            florauni.angst,
            florauni.anregung,
        ];
        for (reihe, wert) in self.zustaende.iter_mut().zip(zustaende) {
            reihe.melde(wert);
        }
        let bedarf = florauni.beduerfnisse(welt.klima());
        for (i, b) in bedarf.iter().enumerate() {
            self.beduerfnisse[i].melde(b.staerke);
            self.kritisch[i].melde(b.staerke >= KRITISCH);
        }

        if florauni.gesundheit >= GESUNDHEIT_ANZEICHEN {
            self.anzeichen_seit = None;
        } else if self.anzeichen_seit.is_none() {
            self.anzeichen_seit = Some(welt.schrittzahl());
        }
        if !florauni.lebt() {
            self.tod = Some(welt.schrittzahl());
        }
    }

    pub fn reihen(&self) -> impl Iterator<Item = &Reihe> {
        self.stoffe
            .iter()
            .chain(&self.zustaende)
            .chain(&self.beduerfnisse)
    }

    /// Verstöße gegen die Abnahme von Phase 1, leer wenn alles stimmt.
    pub fn maengel(&self) -> Vec<String> {
        let mut maengel: Vec<String> = self.reihen().filter_map(Reihe::mangel).collect();
        if let Some(tod) = self.tod {
            maengel.push(format!("gestorben an Tag {:.1}", in_tagen(tod)));
        }
        maengel
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nach_drei_tagen(ruht_bei_null: bool, wert: f64) -> Option<String> {
        let mut reihe = Reihe::neu("Probe", 1.0, ruht_bei_null);
        (0..3 * SCHRITTE_JE_TAG).for_each(|_| reihe.melde(wert));
        reihe.mangel()
    }

    #[test]
    fn erkennt_festkleben_und_entgleisen() {
        assert_eq!(nach_drei_tagen(false, 0.5), None);
        assert!(nach_drei_tagen(false, 0.0).is_some());
        assert_eq!(nach_drei_tagen(true, 0.0), None);
        assert!(nach_drei_tagen(true, 1.0).is_some());
        assert!(
            nach_drei_tagen(true, f64::NAN)
                .unwrap()
                .contains("entgleist")
        );
        assert!(nach_drei_tagen(false, 1.1).unwrap().contains("entgleist"));
    }
}

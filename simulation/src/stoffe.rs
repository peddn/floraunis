//! Stoffe und ihre Umwandlungen (Kapitel 4.3).
//!
//! Dieses Modul kennt nur die Rechenregeln. Welche Umwandlungen ein Florauni
//! hat und wie schnell sie laufen, steht in `florauni.rs`.

use crate::daten::{Fehler, Leser, Senke, Zustand};
use std::ops::{Index, IndexMut};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stoff {
    Wasser,
    Naehrsaft,
    Energie,
    Muedstoff,
    Unruhe,
    Bindungsstoff,
    Gift,
    Sporenlast,
    Abwehrstoff,
}

impl Stoff {
    pub const ANZAHL: usize = 9;
    pub const ALLE: [Stoff; Self::ANZAHL] = [
        Stoff::Wasser,
        Stoff::Naehrsaft,
        Stoff::Energie,
        Stoff::Muedstoff,
        Stoff::Unruhe,
        Stoff::Bindungsstoff,
        Stoff::Gift,
        Stoff::Sporenlast,
        Stoff::Abwehrstoff,
    ];

    /// Größte Menge im Körper (S).
    pub const fn obergrenze(self) -> f64 {
        match self {
            Stoff::Wasser | Stoff::Naehrsaft => 1.5,
            _ => 1.0,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Stoff::Wasser => "Wasser",
            Stoff::Naehrsaft => "Nährsaft",
            Stoff::Energie => "Energie",
            Stoff::Muedstoff => "Müdstoff",
            Stoff::Unruhe => "Unruhe",
            Stoff::Bindungsstoff => "Bindungsstoff",
            Stoff::Gift => "Gift",
            Stoff::Sporenlast => "Sporenlast",
            Stoff::Abwehrstoff => "Abwehrstoff",
        }
    }
}

/// Eine Menge je Stoff.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stoffe([f64; Stoff::ANZAHL]);

impl Index<Stoff> for Stoffe {
    type Output = f64;
    fn index(&self, stoff: Stoff) -> &f64 {
        &self.0[stoff as usize]
    }
}

impl IndexMut<Stoff> for Stoffe {
    fn index_mut(&mut self, stoff: Stoff) -> &mut f64 {
        &mut self.0[stoff as usize]
    }
}

impl Stoffe {
    /// Fügt Mengen aus einer Quelle hinzu, die kein Stoff des Körpers ist.
    /// Nur hier wird begrenzt, alle Änderungen von außen laufen hier durch.
    pub(crate) fn nimm_auf(&mut self, quelle: &Stoffe) {
        for stoff in Stoff::ALLE {
            self[stoff] = (self[stoff] + quelle[stoff]).clamp(0.0, stoff.obergrenze());
        }
    }

    /// Führt alle Umwandlungen gleichzeitig aus und gibt zurück, in welchem
    /// Ausmaß jede stattfand. Alle rechnen mit demselben Ausgangszustand.
    /// Reicht ein Stoff nicht für alle, wird anteilig gekürzt.
    pub(crate) fn wandle_um<const N: usize>(&mut self, umwandlungen: &[Umwandlung; N]) -> [f64; N] {
        let mut bedarf = Stoffe::default();
        for u in umwandlungen {
            for &(stoff, menge) in u.von {
                bedarf[stoff] += menge * u.ausmass;
            }
        }

        let ausgang = *self;
        let deckung = |stoff: Stoff| {
            if bedarf[stoff] > ausgang[stoff] {
                ausgang[stoff] / bedarf[stoff]
            } else {
                1.0
            }
        };
        let ausmasse = umwandlungen.each_ref().map(|u| {
            u.von.iter().fold(u.ausmass, |a, &(stoff, _)| {
                a.min(u.ausmass * deckung(stoff))
            })
        });

        let mut aenderung = Stoffe::default();
        for (u, ausmass) in umwandlungen.iter().zip(ausmasse) {
            for &(stoff, menge) in u.von {
                aenderung[stoff] -= menge * ausmass;
            }
            for &(stoff, menge) in u.nach {
                aenderung[stoff] += menge * ausmass;
            }
        }
        self.nimm_auf(&aenderung);
        ausmasse
    }
}

impl Zustand for Stoffe {
    fn schreibe(&self, senke: &mut impl Senke) {
        self.0.iter().for_each(|&menge| senke.zahl(menge));
    }

    fn lies(leser: &mut Leser) -> Result<Self, Fehler> {
        let mut stoffe = Self::default();
        for menge in &mut stoffe.0 {
            *menge = leser.zahl()?;
        }
        Ok(stoffe)
    }
}

/// Wandelt je Einheit `ausmass` die Mengen `von` in die Mengen `nach` um.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Umwandlung {
    von: &'static [(Stoff, f64)],
    nach: &'static [(Stoff, f64)],
    ausmass: f64,
}

impl Umwandlung {
    /// `ausmass` ist die gewünschte Menge in diesem Schritt.
    pub(crate) fn neu(
        von: &'static [(Stoff, f64)],
        nach: &'static [(Stoff, f64)],
        ausmass: f64,
    ) -> Self {
        let summe = |seite: &[(Stoff, f64)]| seite.iter().map(|&(_, menge)| menge).sum::<f64>();
        debug_assert!(summe(nach) <= summe(von), "erzeugt mehr als verbraucht");
        debug_assert!(ausmass >= 0.0, "läuft rückwärts");
        Self { von, nach, ausmass }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zufall::{Bereich, Zufall};
    use Stoff::*;

    #[test]
    fn knapper_stoff_wird_anteilig_verteilt() {
        let mut stoffe = Stoffe::default();
        stoffe[Energie] = 0.3;
        let ausmasse = stoffe.wandle_um(&[
            Umwandlung::neu(&[(Energie, 1.0)], &[(Muedstoff, 0.5)], 0.4),
            Umwandlung::neu(&[(Energie, 1.0)], &[], 0.2),
        ]);
        assert!((ausmasse[0] - 0.2).abs() < 1e-12);
        assert!((ausmasse[1] - 0.1).abs() < 1e-12);
        assert!(stoffe[Energie].abs() < 1e-12);
        assert!((stoffe[Muedstoff] - 0.1).abs() < 1e-12);
    }

    #[test]
    fn frisch_erzeugtes_ist_erst_im_naechsten_schritt_verfuegbar() {
        let mut stoffe = Stoffe::default();
        stoffe[Naehrsaft] = 1.0;
        let kette = [
            Umwandlung::neu(&[(Naehrsaft, 1.0)], &[(Energie, 0.9)], 0.5),
            Umwandlung::neu(&[(Energie, 1.0)], &[(Muedstoff, 1.0)], 0.5),
        ];
        assert_eq!(stoffe.wandle_um(&kette)[1], 0.0);
        assert!(stoffe.wandle_um(&kette)[1] > 0.0);
    }

    #[test]
    fn umwandlungen_schaffen_nie_masse_und_werden_nie_negativ() {
        let mut z = Zufall::strom(7, Bereich::Pflege, 0);
        for _ in 0..10_000 {
            let mut stoffe = Stoffe::default();
            for stoff in Stoff::ALLE {
                stoffe[stoff] = z.zwischen(0.0, stoff.obergrenze());
            }
            let vorher: f64 = stoffe.0.iter().sum();
            stoffe.wandle_um(&[
                Umwandlung::neu(&[(Naehrsaft, 1.0)], &[(Energie, 0.9)], z.zwischen(0.0, 5.0)),
                Umwandlung::neu(&[(Energie, 1.0)], &[(Muedstoff, 0.5)], z.zwischen(0.0, 5.0)),
                Umwandlung::neu(
                    &[(Energie, 0.5), (Unruhe, 1.0)],
                    &[(Abwehrstoff, 1.0)],
                    z.zwischen(0.0, 5.0),
                ),
            ]);
            assert!(stoffe.0.iter().sum::<f64>() <= vorher + 1e-12);
            assert!(
                Stoff::ALLE
                    .iter()
                    .all(|&s| (0.0..=s.obergrenze()).contains(&stoffe[s]))
            );
        }
    }
}

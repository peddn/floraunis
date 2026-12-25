//! Die Welt und der Ablauf eines Schritts (Kapitel 2).

use crate::daten::{self, Fehler, Leser, Senke, Zustand};
use crate::eingabe::Eingabe;
use crate::florauni::{Florauni, Kennung};
use crate::klima::{Klima, Regler};
use crate::{anteil, zeit};

/// Die Phasen eines Schritts in ihrer festen Reihenfolge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Eingaben,
    Klima,
    /// Noch leer, kommt mit dem Gehirn.
    Wahrnehmung,
    Stoffwechsel,
    /// Noch leer, kommt mit dem Gehirn.
    Lernen,
    /// Noch leer, kommt mit dem Gehirn.
    Entscheidung,
    Handlungen,
}

impl Phase {
    pub const ANZAHL: usize = 7;
    pub const ALLE: [Phase; Self::ANZAHL] = [
        Phase::Eingaben,
        Phase::Klima,
        Phase::Wahrnehmung,
        Phase::Stoffwechsel,
        Phase::Lernen,
        Phase::Entscheidung,
        Phase::Handlungen,
    ];
}

const DATEIART: [u8; 8] = *b"FLORWELT";
const DATEIVERSION: u64 = 1;

#[derive(Clone, Debug, PartialEq)]
pub struct Welt {
    startwert: u64,
    schritt: u64,
    naechste_kennung: u64,
    klima: Klima,
    floraunis: Vec<Florauni>,
}

impl Welt {
    pub fn neu(startwert: u64) -> Self {
        Self {
            startwert,
            schritt: 0,
            naechste_kennung: 1,
            klima: Klima::neu(startwert),
            floraunis: Vec::new(),
        }
    }

    pub fn setze_florauni(&mut self) -> Kennung {
        let kennung = Kennung(self.naechste_kennung);
        self.naechste_kennung += 1;
        self.floraunis.push(Florauni::neu(kennung, self.startwert));
        kennung
    }

    /// Anzahl der bisher gerechneten Schritte.
    pub fn schrittzahl(&self) -> u64 {
        self.schritt
    }

    pub fn klima(&self) -> &Klima {
        &self.klima
    }

    pub fn floraunis(&self) -> &[Florauni] {
        &self.floraunis
    }

    pub fn schritt(&mut self, eingaben: &[Eingabe]) {
        self.schritt_beobachtet(eingaben, |_, _| ());
    }

    /// Wie [`Welt::schritt`], meldet aber den Zustand nach jeder Phase.
    pub fn schritt_beobachtet(
        &mut self,
        eingaben: &[Eingabe],
        mut beobachter: impl FnMut(Phase, &Welt),
    ) {
        for phase in Phase::ALLE {
            match phase {
                Phase::Eingaben => self.uebernimm(eingaben),
                Phase::Klima => self.klima.schritt(self.schritt, zeit::SCHRITTDAUER),
                // Jedes Florauni liest nur sich selbst und das Klima, das in
                // dieser Phase fest ist. Die Reihenfolge ist deshalb egal.
                Phase::Stoffwechsel => {
                    for florauni in &mut self.floraunis {
                        florauni.stoffwechsel(&self.klima, zeit::SCHRITTDAUER);
                    }
                }
                Phase::Handlungen => {
                    self.wende_gaben_an(eingaben);
                    self.schritt += 1;
                }
                Phase::Wahrnehmung | Phase::Lernen | Phase::Entscheidung => {}
            }
            beobachter(phase, self);
        }
    }

    /// Eingaben an unbekannte oder tote Floraunis bleiben ohne Wirkung.
    fn uebernimm(&mut self, eingaben: &[Eingabe]) {
        for &eingabe in eingaben {
            match eingabe {
                Eingabe::Klima(neu) => {
                    // Fehlerhafte Werte lassen den Regler, wo er ist.
                    let stelle = |neu: f64, alt: f64| if neu.is_nan() { alt } else { anteil(neu) };
                    let alt = self.klima.regler;
                    self.klima.regler = Regler {
                        licht: stelle(neu.licht, alt.licht),
                        heizung: stelle(neu.heizung, alt.heizung),
                        bewaesserung: stelle(neu.bewaesserung, alt.bewaesserung),
                        lueftung: stelle(neu.lueftung, alt.lueftung),
                    };
                }
                Eingabe::Taetigkeit(ziel, taetigkeit) => {
                    let mut alle = self.floraunis.iter_mut();
                    if let Some(f) = alle.find(|f| f.kennung == ziel && f.lebt()) {
                        f.taetigkeit = taetigkeit;
                    }
                }
                Eingabe::Gabe(..) => {} // wirkt erst in der Phase Handlungen
            }
        }
    }

    fn wende_gaben_an(&mut self, eingaben: &[Eingabe]) {
        if eingaben.is_empty() {
            return;
        }
        for florauni in &mut self.floraunis {
            let kennung = florauni.kennung;
            florauni.nimm_gaben(eingaben.iter().filter_map(|&eingabe| match eingabe {
                Eingabe::Gabe(ziel, gabe, menge) if ziel == kennung => Some((gabe, menge)),
                _ => None,
            }));
        }
    }

    pub fn speichern(&self) -> Vec<u8> {
        daten::verpacke(DATEIART, DATEIVERSION, self)
    }

    pub fn laden(bytes: &[u8]) -> Result<Self, Fehler> {
        daten::entpacke(DATEIART, DATEIVERSION, bytes)
    }
}

impl Zustand for Welt {
    fn schreibe(&self, senke: &mut impl Senke) {
        senke.wort(self.startwert);
        senke.wort(self.schritt);
        senke.wort(self.naechste_kennung);
        self.klima.schreibe(senke);
        daten::schreibe_liste(&self.floraunis, senke);
    }

    fn lies(leser: &mut Leser) -> Result<Self, Fehler> {
        Ok(Self {
            startwert: leser.wort()?,
            schritt: leser.wort()?,
            naechste_kennung: leser.wort()?,
            klima: Klima::lies(leser)?,
            floraunis: daten::lies_liste(leser)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Gabe;

    #[test]
    fn reihenfolge_der_floraunis_ist_egal() {
        let mut vorwaerts = Welt::neu(5);
        let a = vorwaerts.setze_florauni();
        let b = vorwaerts.setze_florauni();
        assert_ne!(a, b);
        let mut rueckwaerts = vorwaerts.clone();
        rueckwaerts.floraunis.reverse();
        for i in 0..5_000 {
            let eingaben = [
                Eingabe::Gabe(a, Gabe::Wasser, 0.4),
                Eingabe::Gabe(b, Gabe::Nahrung, 0.3),
            ];
            let eingaben = if i % 1_000 == 0 { &eingaben[..] } else { &[] };
            vorwaerts.schritt(eingaben);
            rueckwaerts.schritt(eingaben);
        }
        rueckwaerts.floraunis.reverse();
        assert_eq!(vorwaerts, rueckwaerts);
    }

    #[test]
    fn ein_weiteres_florauni_aendert_die_anderen_nicht() {
        let mut allein = Welt::neu(5);
        allein.setze_florauni();
        let mut zu_zweit = allein.clone();
        zu_zweit.setze_florauni();
        for _ in 0..5_000 {
            allein.schritt(&[]);
            zu_zweit.schritt(&[]);
        }
        assert_eq!(allein.floraunis[0], zu_zweit.floraunis[0]);
    }

    #[test]
    fn beschaedigte_speicherstaende_werden_abgelehnt() {
        let mut welt = Welt::neu(3);
        welt.setze_florauni();
        let bytes = welt.speichern();
        assert_eq!(Welt::laden(&bytes).as_ref(), Ok(&welt));
        for laenge in 0..bytes.len() {
            assert!(Welt::laden(&bytes[..laenge]).is_err());
        }
        for stelle in 0..bytes.len() {
            let mut kaputt = bytes.clone();
            kaputt[stelle] ^= 1;
            assert!(Welt::laden(&kaputt).is_err());
        }
        let mut alt = bytes.clone();
        alt[8] = 99;
        assert_eq!(
            Welt::laden(&alt),
            Err(Fehler::FalscheVersion {
                gefunden: 99,
                erwartet: DATEIVERSION
            })
        );
    }

    #[test]
    fn unbekannte_ziele_und_ungueltige_regler_schaden_nicht() {
        let mut welt = Welt::neu(3);
        welt.setze_florauni();
        let mut vergleich = welt.clone();
        let kaputt = Regler {
            licht: f64::NAN,
            ..Regler::default()
        };
        welt.schritt(&[
            Eingabe::Gabe(Kennung(99), Gabe::Wasser, 1.0),
            Eingabe::Klima(kaputt),
        ]);
        vergleich.schritt(&[]);
        assert_eq!(welt, vergleich);
    }
}

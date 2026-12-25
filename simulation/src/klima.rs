//! Klima einer Zone (Kapitel 3.1). Bis zur Testwelt gibt es genau eine.
//!
//! Alle Werte liegen zwischen 0 und 1 und folgen ihren Zielwerten träge.

use crate::daten::{Fehler, Leser, Senke, Zustand};
use crate::zufall::{Bereich, Zufall};
use crate::{anteil, zeit};

// Trägheit: Annäherung an den Zielwert je Spieltag (S).
const TEMPO_LICHT: f64 = 60.0;
const TEMPO_WAERME: f64 = 10.0;
const TEMPO_FEUCHTE: f64 = 6.0;
const TEMPO_WETTER: f64 = 12.0;

/// So oft je Spieltag ändert sich das Wetter (S).
const WETTERWECHSEL_JE_TAG: u64 = 6;

/// Was der Spieler einstellt, jeweils 0 bis 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Regler {
    pub licht: f64,
    pub heizung: f64,
    pub bewaesserung: f64,
    pub lueftung: f64,
}

impl Default for Regler {
    fn default() -> Self {
        Self {
            licht: 0.5,
            heizung: 0.5,
            bewaesserung: 0.5,
            lueftung: 0.3,
        }
    }
}

impl Zustand for Regler {
    fn schreibe(&self, senke: &mut impl Senke) {
        senke.zahl(self.licht);
        senke.zahl(self.heizung);
        senke.zahl(self.bewaesserung);
        senke.zahl(self.lueftung);
    }

    fn lies(leser: &mut Leser) -> Result<Self, Fehler> {
        Ok(Self {
            licht: leser.zahl()?,
            heizung: leser.zahl()?,
            bewaesserung: leser.zahl()?,
            lueftung: leser.zahl()?,
        })
    }
}

/// Wetter draußen: Bewölkung und Milde, jeweils 0 bis 1.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Wetter {
    wolken: f64,
    milde: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Klima {
    pub licht: f64,
    pub waerme: f64,
    pub feuchte: f64,
    pub regler: Regler,
    wetter: Wetter,
    wetterziel: Wetter,
    zufall: Zufall,
}

impl Klima {
    pub(crate) fn neu(startwert: u64) -> Self {
        let wetter = Wetter {
            wolken: 0.5,
            milde: 0.5,
        };
        Self {
            licht: 0.0,
            waerme: 0.5,
            feuchte: 0.5,
            regler: Regler::default(),
            wetter,
            wetterziel: wetter,
            zufall: Zufall::strom(startwert, Bereich::Klima, 0),
        }
    }

    pub(crate) fn schritt(&mut self, schritt: u64, dt: f64) {
        if schritt.is_multiple_of(zeit::SCHRITTE_JE_TAG / WETTERWECHSEL_JE_TAG) {
            self.wetterziel = Wetter {
                wolken: self.zufall.zwischen(0.0, 1.0),
                milde: self.zufall.zwischen(0.0, 1.0),
            };
        }

        let Self { wetter, regler, .. } = *self;
        let sonne = zeit::sonne(schritt) * (1.0 - 0.5 * wetter.wolken);
        let licht = 1.8 * sonne * regler.licht;
        let waerme =
            0.3 * wetter.milde + 0.4 * sonne + 0.6 * regler.heizung - 0.3 * regler.lueftung;
        let feuchte = 0.3 + 0.1 * wetter.wolken + 0.7 * regler.bewaesserung - 0.4 * regler.lueftung;

        let folge = |wert: &mut f64, ziel: f64, tempo: f64| {
            *wert += (anteil(ziel) - *wert) * (tempo * dt).min(1.0);
        };
        folge(&mut self.licht, licht, TEMPO_LICHT);
        folge(&mut self.waerme, waerme, TEMPO_WAERME);
        folge(&mut self.feuchte, feuchte, TEMPO_FEUCHTE);
        folge(
            &mut self.wetter.wolken,
            self.wetterziel.wolken,
            TEMPO_WETTER,
        );
        folge(&mut self.wetter.milde, self.wetterziel.milde, TEMPO_WETTER);
    }

    /// Wie günstig das Klima für Schimmel ist: kühl und feucht zugleich.
    pub fn schimmelneigung(&self) -> f64 {
        crate::rampe(self.waerme, 0.5, 0.2) * crate::rampe(self.feuchte, 0.5, 0.8)
    }
}

impl Zustand for Klima {
    fn schreibe(&self, senke: &mut impl Senke) {
        senke.zahl(self.licht);
        senke.zahl(self.waerme);
        senke.zahl(self.feuchte);
        self.regler.schreibe(senke);
        for wetter in [self.wetter, self.wetterziel] {
            senke.zahl(wetter.wolken);
            senke.zahl(wetter.milde);
        }
        self.zufall.schreibe(senke);
    }

    fn lies(leser: &mut Leser) -> Result<Self, Fehler> {
        let wetter = |leser: &mut Leser| {
            Ok(Wetter {
                wolken: leser.zahl()?,
                milde: leser.zahl()?,
            })
        };
        Ok(Self {
            licht: leser.zahl()?,
            waerme: leser.zahl()?,
            feuchte: leser.zahl()?,
            regler: Regler::lies(leser)?,
            wetter: wetter(leser)?,
            wetterziel: wetter(leser)?,
            zufall: Zufall::lies(leser)?,
        })
    }
}

//! Schreiben, Lesen und Prüfsummen.
//!
//! Jeder Zustand beschreibt seine Felder genau einmal in [`Zustand::schreibe`].
//! Daraus entstehen Speicherstand und Prüfsumme, sodass beide immer denselben
//! Umfang haben. Alles wird als Folge von 64-Bit-Worten abgelegt.

use std::fmt;

pub trait Senke {
    fn wort(&mut self, wort: u64);

    /// Bitgenau, auch für ungültige Zahlen.
    fn zahl(&mut self, zahl: f64) {
        self.wort(zahl.to_bits());
    }
}

impl Senke for Vec<u8> {
    fn wort(&mut self, wort: u64) {
        self.extend_from_slice(&wort.to_le_bytes());
    }
}

/// Fortlaufende Prüfsumme. Erkennt Abweichungen, schützt nicht vor Absicht.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pruefsumme(pub u64);

impl Default for Pruefsumme {
    fn default() -> Self {
        Self(0x51_7c_c1_b7_27_22_0a_95)
    }
}

impl Senke for Pruefsumme {
    fn wort(&mut self, wort: u64) {
        let h = (self.0 ^ wort).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        self.0 = h ^ (h >> 32);
    }
}

pub trait Zustand: Sized {
    fn schreibe(&self, senke: &mut impl Senke);
    fn lies(leser: &mut Leser) -> Result<Self, Fehler>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fehler {
    FalscheArt,
    FalscheVersion { gefunden: u64, erwartet: u64 },
    Beschaedigt,
}

impl fmt::Display for Fehler {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::FalscheArt => write!(f, "Datei hat eine andere Art"),
            Self::FalscheVersion { gefunden, erwartet } => {
                write!(f, "Version {gefunden} statt {erwartet}")
            }
            Self::Beschaedigt => write!(f, "Datei ist unvollständig oder beschädigt"),
        }
    }
}

impl std::error::Error for Fehler {}

pub struct Leser<'a>(&'a [u8]);

impl Leser<'_> {
    pub fn wort(&mut self) -> Result<u64, Fehler> {
        let (kopf, rest) = self.0.split_first_chunk().ok_or(Fehler::Beschaedigt)?;
        self.0 = rest;
        Ok(u64::from_le_bytes(*kopf))
    }

    pub fn zahl(&mut self) -> Result<f64, Fehler> {
        self.wort().map(f64::from_bits)
    }
}

pub fn schreibe_liste<T: Zustand>(liste: &[T], senke: &mut impl Senke) {
    senke.wort(liste.len() as u64);
    liste.iter().for_each(|eintrag| eintrag.schreibe(senke));
}

pub fn lies_liste<T: Zustand>(leser: &mut Leser) -> Result<Vec<T>, Fehler> {
    let anzahl = leser.wort()?;
    (0..anzahl).map(|_| T::lies(leser)).collect()
}

fn summe(bytes: &[u8]) -> u64 {
    let mut summe = Pruefsumme::default();
    summe.wort(bytes.len() as u64);
    for stueck in bytes.chunks(8) {
        let mut wort = [0; 8];
        wort[..stueck.len()].copy_from_slice(stueck);
        summe.wort(u64::from_le_bytes(wort));
    }
    summe.0
}

/// Datei aus Art, Version, Inhalt und Prüfsumme.
pub fn verpacke(art: [u8; 8], version: u64, inhalt: &impl Zustand) -> Vec<u8> {
    let mut bytes = art.to_vec();
    bytes.wort(version);
    inhalt.schreibe(&mut bytes);
    let summe = summe(&bytes);
    bytes.wort(summe);
    bytes
}

pub fn entpacke<T: Zustand>(art: [u8; 8], version: u64, bytes: &[u8]) -> Result<T, Fehler> {
    let rest = bytes.strip_prefix(&art).ok_or(Fehler::FalscheArt)?;
    let gefunden = Leser(rest).wort()?;
    if gefunden != version {
        return Err(Fehler::FalscheVersion {
            gefunden,
            erwartet: version,
        });
    }
    let (inhalt, ende) = rest[8..].split_last_chunk().ok_or(Fehler::Beschaedigt)?;
    if summe(&bytes[..bytes.len() - 8]) != u64::from_le_bytes(*ende) {
        return Err(Fehler::Beschaedigt);
    }
    let mut leser = Leser(inhalt);
    let wert = T::lies(&mut leser)?;
    if leser.0.is_empty() {
        Ok(wert)
    } else {
        Err(Fehler::Beschaedigt)
    }
}

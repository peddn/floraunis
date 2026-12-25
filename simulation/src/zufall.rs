//! Zufallsströme. Jedes Teilsystem und jedes Florauni besitzt einen eigenen,
//! damit zusätzliche Ziehungen an einer Stelle nirgends sonst etwas ändern.
//!
//! Verfahren: xoshiro256++, gestartet mit SplitMix64 (siehe `QUELLEN.md`).

use crate::daten::{Fehler, Leser, Senke, Zustand};

/// Wofür ein Zufallsstrom gedacht ist. Die Nummern dürfen sich nie ändern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bereich {
    Klima = 1,
    Florauni = 2,
    /// Versuchsaufbau des Labors, nicht Teil der Welt.
    Pflege = 3,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Zufall([u64; 4]);

fn splitmix(zustand: &mut u64) -> u64 {
    *zustand = zustand.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *zustand;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

impl Zufall {
    /// Eigener Strom für einen Bereich und eine Nummer darin.
    pub fn strom(startwert: u64, bereich: Bereich, nummer: u64) -> Self {
        let mut z = startwert;
        z = splitmix(&mut z) ^ bereich as u64;
        z = splitmix(&mut z) ^ nummer;
        Self(std::array::from_fn(|_| splitmix(&mut z)))
    }

    pub fn wort(&mut self) -> u64 {
        let s = &mut self.0;
        let ergebnis = s[0].wrapping_add(s[3]).rotate_left(23).wrapping_add(s[0]);
        let t = s[1] << 17;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(45);
        ergebnis
    }

    /// Gleichverteilt von `von` bis unter `bis`.
    pub fn zwischen(&mut self, von: f64, bis: f64) -> f64 {
        let einheit = (self.wort() >> 11) as f64 / (1u64 << 53) as f64;
        von + (bis - von) * einheit
    }

    pub fn chance(&mut self, wahrscheinlichkeit: f64) -> bool {
        self.zwischen(0.0, 1.0) < wahrscheinlichkeit
    }
}

impl Zustand for Zufall {
    fn schreibe(&self, senke: &mut impl Senke) {
        self.0.iter().for_each(|&w| senke.wort(w));
    }

    fn lies(leser: &mut Leser) -> Result<Self, Fehler> {
        Ok(Self([
            leser.wort()?,
            leser.wort()?,
            leser.wort()?,
            leser.wort()?,
        ]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verfahren_liefern_bekannte_folgen() {
        let mut s = 1_234_567;
        assert_eq!(splitmix(&mut s), 6_457_827_717_110_365_317);
        assert_eq!(splitmix(&mut s), 3_203_168_211_198_807_973);
        let mut z = Zufall([1, 2, 3, 4]);
        assert_eq!(z.wort(), 41_943_041);
        assert_eq!(z.wort(), 58_720_359);
        assert_eq!(z.wort(), 3_588_806_011_781_223);
    }

    #[test]
    fn stroeme_sind_verschieden() {
        let mut erste: Vec<u64> = Vec::new();
        for startwert in 0..20 {
            for nummer in 0..20 {
                erste.push(Zufall::strom(startwert, Bereich::Klima, nummer).wort());
                erste.push(Zufall::strom(startwert, Bereich::Florauni, nummer).wort());
            }
        }
        erste.sort_unstable();
        erste.dedup();
        assert_eq!(erste.len(), 800);
    }

    #[test]
    fn zwischen_bleibt_im_bereich_und_trifft_die_mitte() {
        let mut z = Zufall::strom(1, Bereich::Pflege, 0);
        let werte: Vec<f64> = (0..10_000).map(|_| z.zwischen(2.0, 4.0)).collect();
        assert!(werte.iter().all(|w| (2.0..4.0).contains(w)));
        let mittel = werte.iter().sum::<f64>() / 10_000.0;
        assert!((mittel - 3.0).abs() < 0.03);
    }
}

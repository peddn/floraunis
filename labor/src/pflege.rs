//! Ersatz für Spieler, Objekte und Gehirn, solange es sie nicht gibt.
//!
//! Die Pflege sieht die Welt nur an und wirkt ausschließlich über Eingaben.
//! Sie gehört nicht zur Welt und hat einen eigenen Zufallsstrom.

use simulation::zeit::{SCHRITTE_JE_TAG, ist_nacht};
use simulation::{
    Beduerfnis, Bereich, Eingabe, Florauni, Gabe, Regler, Richtung, Stoff, Taetigkeit, Welt, Zufall,
};

/// Was in einem Versuch absichtlich fehlt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mangel {
    Wasser,
    Nahrung,
    Licht,
    Waerme,
    Schlaf,
    Zuwendung,
    /// Gar keine Pflege.
    Alles,
}

impl Mangel {
    pub const ALLE: [(&'static str, Mangel); 7] = [
        ("wasser", Mangel::Wasser),
        ("nahrung", Mangel::Nahrung),
        ("licht", Mangel::Licht),
        ("waerme", Mangel::Waerme),
        ("schlaf", Mangel::Schlaf),
        ("zuwendung", Mangel::Zuwendung),
        ("alles", Mangel::Alles),
    ];
}

pub struct Pflege {
    mangel: Option<Mangel>,
    zufall: Zufall,
    naechster_besuch: u64,
}

impl Pflege {
    pub fn neu(startwert: u64, mangel: Option<Mangel>) -> Self {
        Self {
            mangel,
            zufall: Zufall::strom(startwert, Bereich::Pflege, 0),
            naechster_besuch: 0,
        }
    }

    /// Eingaben für den nächsten Schritt. Meist leer, denn die Pflege schaut
    /// nur etwa 30-mal je Spieltag vorbei.
    pub fn eingaben(&mut self, welt: &Welt) -> Vec<Eingabe> {
        let mut eingaben = Vec::new();
        if welt.schrittzahl() < self.naechster_besuch || self.mangel == Some(Mangel::Alles) {
            return eingaben;
        }
        let pause = self.zufall.zwischen(0.01, 0.055) * SCHRITTE_JE_TAG as f64;
        self.naechster_besuch = welt.schrittzahl() + pause as u64;

        eingaben.push(Eingabe::Klima(self.regler(welt)));
        for florauni in welt.floraunis().iter().filter(|f| f.lebt()) {
            self.versorge(florauni, welt, &mut eingaben);
        }
        eingaben
    }

    /// Greift wie ein Mensch erst ein, wenn es deutlich zu kalt oder zu warm
    /// ist. Kleine Schwankungen über den Tag bleiben.
    fn regler(&self, welt: &Welt) -> Regler {
        let mut regler = Regler::default();
        if welt.klima().waerme < 0.4 {
            regler.heizung = 0.8;
        } else if welt.klima().waerme > 0.65 {
            (regler.heizung, regler.lueftung) = (0.3, 0.6);
        }
        match self.mangel {
            Some(Mangel::Licht) => regler.licht = 0.0,
            Some(Mangel::Waerme) => (regler.heizung, regler.lueftung) = (0.0, 0.5),
            _ => {}
        }
        regler
    }

    fn versorge(&mut self, florauni: &Florauni, welt: &Welt, eingaben: &mut Vec<Eingabe>) {
        let zufall = &mut self.zufall;
        let fehlt = |mangel| self.mangel == Some(mangel);
        let mut gib = |gabe, menge| {
            eingaben.push(Eingabe::Gabe(florauni.kennung, gabe, menge));
        };
        let zu_wenig = |beduerfnis| {
            let bedarf = florauni.bedarf(beduerfnis, welt.klima());
            match bedarf.richtung {
                Richtung::ZuWenig => bedarf.staerke,
                Richtung::ZuViel => 0.0,
            }
        };

        if zu_wenig(Beduerfnis::Wasser) > 0.4 && !fehlt(Mangel::Wasser) {
            gib(Gabe::Wasser, zufall.zwischen(0.3, 0.6));
        }
        if zu_wenig(Beduerfnis::Naehrstoffe) > 0.4 && !fehlt(Mangel::Nahrung) {
            gib(Gabe::Nahrung, zufall.zwischen(0.2, 0.5));
        }
        if zu_wenig(Beduerfnis::Naehe) > 0.3 && !fehlt(Mangel::Zuwendung) {
            gib(Gabe::Zuwendung, zufall.zwischen(0.1, 0.4));
        }
        if florauni.stoffe[Stoff::Abwehrstoff] < 0.3 {
            gib(Gabe::Heilkraut, 0.5);
        }

        let nacht = ist_nacht(welt.schrittzahl());
        let erschoepft = zu_wenig(Beduerfnis::Ruhe) > 0.9;
        let taetigkeit = if (nacht || erschoepft) && !fehlt(Mangel::Schlaf) {
            Taetigkeit::Schlafen
        } else if zufall.chance(0.4) {
            Taetigkeit::Bewegen
        } else {
            Taetigkeit::Ruhen
        };
        if taetigkeit != Taetigkeit::Schlafen {
            if zu_wenig(Beduerfnis::Neugier) > 0.4 {
                gib(Gabe::Anregung, zufall.zwischen(0.2, 0.5));
            }
            // Zum normalen Leben gehören auch kleine Missgeschicke.
            if zufall.chance(0.01) {
                gib(Gabe::Bitterblatt, zufall.zwischen(0.3, 0.8));
            }
            if zufall.chance(0.03) {
                gib(Gabe::Schmerz, zufall.zwischen(0.1, 0.5));
            }
            if zufall.chance(0.03) {
                gib(Gabe::Schreck, zufall.zwischen(0.1, 0.5));
            }
        }
        if taetigkeit != florauni.taetigkeit {
            eingaben.push(Eingabe::Taetigkeit(florauni.kennung, taetigkeit));
        }
    }
}

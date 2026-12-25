//! Alles, was von außen in die Welt kommt. Nur Startwert und Eingaben
//! bestimmen einen Lauf, deshalb genügt es, sie aufzuzeichnen.

use crate::daten::{Fehler, Leser, Senke, Zustand};
use crate::florauni::{Kennung, Taetigkeit};
use crate::klima::Regler;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Eingabe {
    /// Der Spieler stellt das Klima ein.
    Klima(Regler),
    /// Vorläufig: Solange es kein Gehirn gibt, wird die Tätigkeit vorgegeben.
    Taetigkeit(Kennung, Taetigkeit),
    /// Vorläufig: Solange es keine Objekte gibt, kommen Futter, Zuwendung und
    /// Reize direkt beim Florauni an.
    Gabe(Kennung, Gabe, f64),
}

/// Wird mit einer Menge von 0 bis 1 verabreicht.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gabe {
    Wasser,
    Nahrung,
    Bitterblatt,
    Heilkraut,
    /// Nähe, Streicheln und Lob.
    Zuwendung,
    /// Neues erleben, spielen.
    Anregung,
    Schmerz,
    Schreck,
}

impl Gabe {
    const ALLE: [Gabe; 8] = [
        Gabe::Wasser,
        Gabe::Nahrung,
        Gabe::Bitterblatt,
        Gabe::Heilkraut,
        Gabe::Zuwendung,
        Gabe::Anregung,
        Gabe::Schmerz,
        Gabe::Schreck,
    ];
}

impl Zustand for Eingabe {
    fn schreibe(&self, senke: &mut impl Senke) {
        match *self {
            Eingabe::Klima(regler) => {
                senke.wort(0);
                regler.schreibe(senke);
            }
            Eingabe::Taetigkeit(ziel, taetigkeit) => {
                senke.wort(1);
                senke.wort(ziel.0);
                taetigkeit.schreibe(senke);
            }
            Eingabe::Gabe(ziel, gabe, menge) => {
                senke.wort(2);
                senke.wort(ziel.0);
                senke.wort(gabe as u64);
                senke.zahl(menge);
            }
        }
    }

    fn lies(leser: &mut Leser) -> Result<Self, Fehler> {
        Ok(match leser.wort()? {
            0 => Eingabe::Klima(Regler::lies(leser)?),
            1 => Eingabe::Taetigkeit(Kennung(leser.wort()?), Taetigkeit::lies(leser)?),
            2 => {
                let ziel = Kennung(leser.wort()?);
                let nummer = leser.wort()?;
                let gabe = Gabe::ALLE.into_iter().find(|&g| g as u64 == nummer);
                Eingabe::Gabe(ziel, gabe.ok_or(Fehler::Beschaedigt)?, leser.zahl()?)
            }
            _ => return Err(Fehler::Beschaedigt),
        })
    }
}

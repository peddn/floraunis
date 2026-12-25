//! Einzelne Läufe und Reihen über viele Startwerte.

use crate::messung::Messung;
use crate::pflege::{Mangel, Pflege};
use simulation::Welt;
use simulation::zeit::SCHRITTE_JE_TAG;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

/// Lässt ein Florauni `tage` Spieltage leben oder bis zu seinem Tod.
pub fn lebenslauf(startwert: u64, tage: u64, mangel: Option<Mangel>) -> Messung {
    let mut welt = Welt::neu(startwert);
    welt.setze_florauni();
    let mut pflege = Pflege::neu(startwert, mangel);
    let mut messung = Messung::default();
    for _ in 0..tage * SCHRITTE_JE_TAG {
        welt.schritt(&pflege.eingaben(&welt));
        messung.melde(&welt, &welt.floraunis()[0]);
        if messung.tod.is_some() {
            break;
        }
    }
    messung
}

/// Führt `versuch` für die Startwerte 1 bis `anzahl` auf allen Kernen aus.
/// Die Ergebnisse sind nach Startwert geordnet, unabhängig vom Ablauf.
pub fn reihe<T: Send>(anzahl: u64, versuch: impl Fn(u64) -> T + Sync) -> Vec<(u64, T)> {
    let naechster = AtomicU64::new(1);
    let arbeite = || {
        let mut ergebnisse = Vec::new();
        loop {
            let startwert = naechster.fetch_add(1, Ordering::Relaxed);
            if startwert > anzahl {
                return ergebnisse;
            }
            ergebnisse.push((startwert, versuch(startwert)));
        }
    };
    let kerne = thread::available_parallelism().map_or(1, |n| n.get());
    let mut ergebnisse: Vec<_> = thread::scope(|bereich| {
        let helfer: Vec<_> = (0..kerne).map(|_| bereich.spawn(arbeite)).collect();
        helfer
            .into_iter()
            .flat_map(|h| h.join().expect("ein Versuch ist abgestürzt"))
            .collect()
    });
    ergebnisse.sort_by_key(|&(startwert, _)| startwert);
    ergebnisse
}

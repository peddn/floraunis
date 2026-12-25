//! Simulation der Floraunis. Kennt weder Grafik noch Bedienung.
//!
//! Einstieg ist [`Welt`]: Sie rechnet in festen Schritten und hängt nur von
//! Startwert und [`Eingabe`]n ab. Die Kapitelangaben in den Kommentaren
//! beziehen sich auf `SPEZIFIKATION.md`.
//!
//! In der Simulation sind nur Grundrechenarten erlaubt. Funktionen wie `sin`
//! oder `exp` können je nach Plattform abweichen und gefährden die
//! Wiederholbarkeit.

pub mod daten;
mod eingabe;
mod florauni;
mod klima;
mod stoffe;
mod welt;
pub mod zeit;
mod zufall;

pub use eingabe::{Eingabe, Gabe};
pub use florauni::{
    Bedarf, Beduerfnis, Florauni, GESUNDHEIT_ANZEICHEN, Kennung, Richtung, Taetigkeit,
};
pub use klima::{Klima, Regler};
pub use stoffe::{Stoff, Stoffe};
pub use welt::{Phase, Welt};
pub use zufall::{Bereich, Zufall};

/// Begrenzt auf 0 bis 1.
fn anteil(wert: f64) -> f64 {
    wert.clamp(0.0, 1.0)
}

/// Steigt geradlinig von 0 bei `von` auf 1 bei `bis`. `von` darf größer sein.
fn rampe(wert: f64, von: f64, bis: f64) -> f64 {
    anteil((wert - von) / (bis - von))
}

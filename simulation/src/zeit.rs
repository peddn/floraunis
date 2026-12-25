//! Feste Zeitschritte (Kapitel 2). Alle Raten gelten je Spieltag.

pub const SCHRITTE_JE_SEKUNDE: u64 = 10; // (S)
pub const MINUTEN_JE_TAG: u64 = 20; // (S)
pub const SCHRITTE_JE_TAG: u64 = MINUTEN_JE_TAG * 60 * SCHRITTE_JE_SEKUNDE;

/// Der Tag beginnt morgens, die Nacht liegt am Ende.
pub const NACHTANTEIL: f64 = 0.3; // (S)

/// Länge eines Schritts in Spieltagen.
pub const SCHRITTDAUER: f64 = 1.0 / SCHRITTE_JE_TAG as f64;

/// Tageszeit von 0 (Morgen) bis knapp 1 (Ende der Nacht).
pub fn tageszeit(schritt: u64) -> f64 {
    (schritt % SCHRITTE_JE_TAG) as f64 * SCHRITTDAUER
}

pub fn ist_nacht(schritt: u64) -> bool {
    tageszeit(schritt) >= 1.0 - NACHTANTEIL
}

/// Sonnenstand: 0 in der Nacht, 1 in der Mitte des hellen Tages.
pub fn sonne(schritt: u64) -> f64 {
    let x = tageszeit(schritt) / (1.0 - NACHTANTEIL);
    if x >= 1.0 { 0.0 } else { 4.0 * x * (1.0 - x) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tag_hat_12000_schritte_und_30_prozent_nacht() {
        assert_eq!(SCHRITTE_JE_TAG, 12_000);
        let nacht = (0..SCHRITTE_JE_TAG).filter(|&s| ist_nacht(s)).count();
        assert_eq!(nacht, 3_600);
        assert!((0..SCHRITTE_JE_TAG).all(|s| !ist_nacht(s) || sonne(s) == 0.0));
    }
}

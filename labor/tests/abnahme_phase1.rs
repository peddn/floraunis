//! Abnahme von Phase 1 (Kapitel 9) und Gegenproben, die zeigen, dass die
//! Pflege wirklich nötig ist.

use labor::messung::in_tagen;
use labor::pflege::Mangel;
use labor::versuch::{lebenslauf, reihe};

#[test]
fn hundert_tage_bei_guter_versorgung() {
    for (startwert, messung) in reihe(100, |startwert| lebenslauf(startwert, 100, None)) {
        let maengel = messung.maengel();
        assert!(maengel.is_empty(), "Startwert {startwert}: {maengel:?}");
    }
}

#[test]
fn wer_lebenswichtiges_nicht_bekommt_stirbt_mit_vorwarnung() {
    for (name, mangel) in Mangel::ALLE {
        // Kälte schadet über Schimmel nur langsam, Einsamkeit tötet nicht.
        if matches!(mangel, Mangel::Waerme | Mangel::Zuwendung) {
            continue;
        }
        for (startwert, messung) in reihe(20, |startwert| lebenslauf(startwert, 20, Some(mangel))) {
            let tod = messung.tod;
            let tod = tod.unwrap_or_else(|| panic!("ohne {name}, Startwert {startwert}: überlebt"));
            let anzeichen = messung.anzeichen_seit.expect("Tod ohne Anzeichen");
            let vorwarnung = in_tagen(tod - anzeichen);
            assert!(
                vorwarnung >= 0.5,
                "ohne {name}, Startwert {startwert}: {vorwarnung}"
            );
        }
    }
}

#[test]
fn einsamkeit_ist_unangenehm_aber_nicht_toedlich() {
    let messung = lebenslauf(1, 60, Some(Mangel::Zuwendung));
    assert_eq!(messung.tod, None);
    assert!(messung.maengel().iter().any(|m| m.starts_with("Nähe")));
}

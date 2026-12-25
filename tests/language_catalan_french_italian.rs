//! Words, ordinals and phrase rewriting of Catalan, French and Italian (DL-43).

use ricemath_datelogic::language::{WordTable, day_ordinal};

#[test]
fn ordinals_have_the_endings_of_each_language() {
    let got = |language: &str, day| day_ordinal(language, day).unwrap_or_default();
    assert_eq!(got("Catalan", 1), "1er");
    assert_eq!(got("Catalan", 4), "4t");
    assert_eq!(got("Catalan", 31), "31è");
    assert_eq!(got("French", 1), "1er");
    assert_eq!(got("French", 22), "22e");
    assert_eq!(got("Italian", 17), "17o");
}

#[test]
fn a_day_outside_1_to_31_is_a_typed_error_not_a_panic() {
    for language in ["Catalan", "French", "Italian", "Klingon", ""] {
        for day in [0, -1, 32, i64::MAX, i64::MIN] {
            assert!(day_ordinal(language, day).is_err());
        }
    }
}

#[test]
fn names_are_found_without_accents_and_letter_case() {
    let italian = WordTable::selected("Italian");
    assert_eq!(italian.weekday_of("MERCOLEDI"), Some(3));
    assert_eq!(italian.month_of("febbraio"), Some(2));
    let french = WordTable::selected("french");
    assert_eq!(french.month_of("FEVRIER"), Some(2));
    assert_eq!(french.month_of(""), None);
    let catalan = WordTable::selected("CATALAN");
    assert_eq!(catalan.month_of("març"), Some(3));
    assert_eq!(catalan.weekday_of("dg."), Some(7));
}

#[test]
fn phrases_become_english_and_english_key_words_are_refused() {
    let catalan = WordTable::selected("Catalan");
    assert_eq!(
        catalan.phrases_to_english("fa 3 dies").as_deref(),
        Some("3 days ago")
    );
    assert_eq!(catalan.phrases_to_english("tomorrow"), None);
    let french = WordTable::selected("French");
    assert_eq!(
        french.phrases_to_english("il y a 2 semaines").as_deref(),
        Some("2 weeks ago")
    );
    assert_eq!(
        french.phrases_to_english("tous les 3 jours").as_deref(),
        Some("every 3rd day")
    );
    assert_eq!(french.phrases_to_english("").as_deref(), Some(""));
    let italian = WordTable::selected("Italian");
    assert_eq!(
        italian.phrases_to_english("2 mesi dopo").as_deref(),
        Some("2 months from now")
    );
}

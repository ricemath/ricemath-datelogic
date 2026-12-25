//! Tests of the Dutch, German and Finnish tables and the phrase translation (DL-42).

use ricemath_datelogic::language::{OrdinalStyle, WordTable, day_ordinal};

#[test]
fn day_ordinals_follow_the_language() {
    assert_eq!(day_ordinal("Dutch", 1).as_deref(), Ok("1ste"));
    assert_eq!(day_ordinal("Dutch", 2).as_deref(), Ok("2de"));
    assert_eq!(day_ordinal("German", 26).as_deref(), Ok("26."));
    assert_eq!(day_ordinal("Finnish", 3).as_deref(), Ok("3."));
}

#[test]
fn a_day_outside_one_to_thirty_one_is_a_typed_error() {
    for language in ["Dutch", "German", "Finnish", "Klingon"] {
        assert!(day_ordinal(language, 0).is_err());
        assert!(day_ordinal(language, 32).is_err());
        assert!(day_ordinal(language, i64::MIN).is_err());
    }
}

#[test]
fn tables_find_names_and_unknown_words_give_none() {
    let german = WordTable::for_language("german").expect("german");
    assert_eq!(german.month_of("maerz"), Some(3));
    assert_eq!(german.weekday_of("mittwoch"), Some(3));
    let finnish = WordTable::for_language("FINNISH").expect("finnish");
    assert_eq!(finnish.month_of("syyskuun"), Some(9));
    let dutch = WordTable::for_language("Dutch").expect("dutch");
    assert_eq!(dutch.month_of("zzz"), None);
    assert_eq!(dutch.extra.ordinal, OrdinalStyle::Dutch);
}

#[test]
fn phrases_become_english_and_unknown_words_stay() {
    let german = WordTable::for_language("German").expect("german");
<<<<<<< HEAD
    assert_eq!(german.to_english_phrase("vor 3 Tagen"), "3 days ago");
    assert_eq!(german.to_english_phrase("übermorgen"), "overmorrow");
    let finnish = WordTable::for_language("Finnish").expect("finnish");
    assert_eq!(
        finnish.to_english_phrase("viimeinen perjantai joka kuukausi"),
        "last friday of every month"
    );
    assert_eq!(finnish.to_english_phrase("eilen"), "eilen");
=======
    assert_eq!(german.to_english_phrase("vor 3 Tagen"), "3 days ago");
    assert_eq!(german.to_english_phrase("übermorgen"), "overmorrow");
    let finnish = WordTable::for_language("Finnish").expect("finnish");
    assert_eq!(
        finnish.to_english_phrase("viimeinen perjantai joka kuukausi"),
        "last friday of every month"
    );
    assert_eq!(finnish.to_english_phrase("eilen"), "eilen");
>>>>>>> origin/dev-001
}

#[test]
fn translation_never_panics_on_odd_input() {
    let dutch = WordTable::for_language("Dutch").expect("dutch");
    for text in [
        "",
        " ",
        ".",
        "..",
        "3.",
        "é.é",
        "99999999999999999999de",
        "\u{0}",
    ] {
<<<<<<< HEAD
        let _ = dutch.to_english_phrase(text);
=======
        let _ = dutch.to_english_phrase(text);
>>>>>>> origin/dev-001
    }
}

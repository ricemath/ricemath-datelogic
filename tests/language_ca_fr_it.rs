//! Words of Catalan, French and Italian.
use ricemath_datelogic::language::{WordTable, day_ordinal};

#[test]
fn day_ordinals_end_as_the_language_says() {
    assert_eq!(day_ordinal("French", 1).unwrap(), "1er");
    assert_eq!(day_ordinal("French", 2).unwrap(), "2e");
    assert_eq!(day_ordinal("Italian", 5).unwrap(), "5o");
    assert_eq!(day_ordinal("Catalan", 4).unwrap(), "4t");
    assert_eq!(day_ordinal("Catalan", 5).unwrap(), "5è");
}

#[test]
fn a_day_outside_the_range_is_a_typed_error() {
    for language in ["French", "Italian", "Catalan"] {
        for day in [0, -1, 32, i64::MAX, i64::MIN] {
            assert!(day_ordinal(language, day).is_err());
        }
    }
}

#[test]
fn french_phrases_become_english_and_foreign_words_are_rejected() {
    let table = WordTable::for_language("French").unwrap();
    assert_eq!(
        table.phrases_to_english("il y a 5 jours").unwrap(),
        "5 days ago"
    );
    assert_eq!(table.phrases_to_english("tomorrow"), None);
}

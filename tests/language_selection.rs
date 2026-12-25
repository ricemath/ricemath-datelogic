//! Language selection and English day ordinals.

use ricemath_datelogic::language::{WordTable, day_ordinal};

#[test]
fn a_language_that_is_not_available_keeps_english_names() {
    assert_eq!(WordTable::selected("Hungarian"), WordTable::english());
}

#[test]
fn english_aliases_select_the_english_table() {
    for alias in ["English", "en", "EN_US", "en-us"] {
        assert_eq!(WordTable::selected(alias), WordTable::english(), "{alias}");
    }
}

#[test]
fn english_ordinals_follow_the_suffix_rule() {
    assert_eq!(day_ordinal("English", 22).unwrap(), "22nd");
    assert_eq!(day_ordinal("English", 13).unwrap(), "13th");
    assert_eq!(day_ordinal("English", 31).unwrap(), "31st");
}

#[test]
fn a_day_outside_the_range_is_a_typed_error_not_a_panic() {
    for day in [0, -5, 32, i64::MAX, i64::MIN] {
        assert!(day_ordinal("English", day).is_err());
    }
}

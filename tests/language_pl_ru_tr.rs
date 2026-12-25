//! Polish, Russian and Turkish words and day numbers (DL-45).

use ricemath_datelogic::language::{WordTable, day_ordinal};

#[test]
fn day_numbers_are_written_as_each_language_writes_them() {
    assert_eq!(day_ordinal("Polish", 1).unwrap(), "1.");
    assert_eq!(day_ordinal("Russian", 31).unwrap(), "31");
    assert_eq!(day_ordinal("Turkish", 23).unwrap(), "yirmi üç");
}

#[test]
fn a_day_outside_the_range_is_a_typed_error_not_a_panic() {
    for language in ["Polish", "Russian", "Turkish", "English", "", "Klingon"] {
        for day in [i64::MIN, -1, 0, 32, i64::MAX] {
            assert!(day_ordinal(language, day).is_err());
        }
    }
}

#[test]
fn words_without_accents_find_the_same_month_and_weekday() {
    let polish = WordTable::selected("Polish");
    assert_eq!(polish.weekday_of("sroda"), polish.weekday_of("środa"));
    let turkish = WordTable::selected("Turkish");
    assert_eq!(turkish.weekday_of("carsamba"), Some(3));
    assert_eq!(turkish.month_of("subat"), Some(2));
}

#[test]
fn english_day_words_are_not_words_of_these_languages() {
    for language in ["Polish", "Russian", "Turkish"] {
        let table = WordTable::selected(language);
        assert_eq!(table.relative_day("tomorrow"), "");
    }
    assert_eq!(
        WordTable::selected("Polish").relative_day("jutro"),
        "tomorrow"
    );
    assert_eq!(
        WordTable::selected("Turkish").relative_day("yarın"),
        "tomorrow"
    );
    assert_eq!(
        WordTable::selected("Russian").relative_day("завтра"),
        "tomorrow"
    );
}

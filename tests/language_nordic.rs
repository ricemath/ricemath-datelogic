//! Tests of the Danish, Norwegian and Swedish word tables (DL-41).

use ricemath_datelogic::language::{WordTable, day_ordinal};

#[test]
fn months_and_weekdays_are_read_with_every_form() {
    let da = WordTable::selected("Danish");
    assert_eq!(da.month_of("MARTS"), Some(3));
    assert_eq!(da.month_of("Mar"), Some(3));
    assert_eq!(da.weekday_of("tirs"), Some(2));
    let no = WordTable::selected("norwegian");
    assert_eq!(no.weekday_of("on"), Some(3));
    assert_eq!(no.month_of("des"), Some(12));
    let sv = WordTable::selected("SWEDISH");
    assert_eq!(sv.month_of("mars"), Some(3));
    assert_eq!(sv.weekday_of("söndag"), Some(7));
    assert_eq!(sv.month_of("marts"), None);
    assert_eq!(sv.month_of(""), None);
}

#[test]
fn day_ordinals_follow_each_language() {
    assert_eq!(day_ordinal("Danish", 22).as_deref(), Ok("22."));
    assert_eq!(day_ordinal("Norwegian", 21).as_deref(), Ok("tjueførste"));
    assert_eq!(day_ordinal("Swedish", 11).as_deref(), Ok("11:e"));
    assert_eq!(day_ordinal("Swedish", 31).as_deref(), Ok("31:a"));
}

#[test]
fn a_day_outside_the_month_is_a_typed_error() {
    for language in ["Danish", "Norwegian", "Swedish"] {
        for day in [0, 32, -1, i64::MAX, i64::MIN] {
            assert!(day_ordinal(language, day).is_err());
        }
    }
}

#[test]
fn translation_gives_english_words_and_rejects_english_keywords() {
    let da = WordTable::selected("Danish");
    assert_eq!(
        da.to_english("3 dage siden", false).as_deref(),
        Ok("3 days ago")
    );
    assert_eq!(da.to_english("kl 17.45", false).as_deref(), Ok("at 17:45"));
    assert!(da.to_english("tomorrow", false).is_err());
    assert_eq!(da.to_english("", false).as_deref(), Ok(""));
    let no = WordTable::selected("Norwegian");
    assert_eq!(
        no.to_english("siste fredag hver måned", true).as_deref(),
        Ok("last friday of every month")
    );
    let sv = WordTable::selected("Swedish");
    assert_eq!(
        sv.to_english("varje 3:e dag", true).as_deref(),
        Ok("every 3rd day")
    );
    assert_eq!(
        WordTable::english()
            .to_english("tomorrow", false)
            .as_deref(),
        Ok("tomorrow")
    );
}

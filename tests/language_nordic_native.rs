//! Tests of the native Danish, Norwegian and Swedish wording (DL-53).

use ricemath_datelogic::language::WordTable;

fn english(language: &str, text: &str) -> String {
    WordTable::for_language(language)
        .expect("language exists")
        .to_english(text, false)
        .expect("translates")
}

#[test]
fn relative_day_phrases_read_with_and_without_the_preposition() {
    assert_eq!(english("Danish", "i dag"), "today");
    assert_eq!(english("Danish", "i overmorgen"), "overmorrow");
    assert_eq!(english("Norwegian", "idag"), "today");
    assert_eq!(english("Norwegian", "forgårs"), "ereyesterday");
    assert_eq!(english("Swedish", "övermorgon"), "overmorrow");
}

#[test]
fn the_word_before_a_length_of_time_is_dropped() {
    assert_eq!(english("Danish", "for 3 dage siden"), "3 days ago");
    assert_eq!(english("Norwegian", "for 5 timer siden"), "5 hours ago");
    assert_eq!(english("Swedish", "för 1 år sedan"), "1 year ago");
}

#[test]
fn a_clock_word_before_an_hour_gives_the_full_hour() {
    assert_eq!(english("Norwegian", "klokken 12"), "at 12:00");
    assert_eq!(english("Swedish", "klockan 12"), "at 12:00");
    assert_eq!(english("Danish", "kl. 17.06"), "at 17:06");
}

#[test]
fn norwegian_period_time_after_the_clock_word_stays_a_decimal_hour() {
    assert_eq!(english("Norwegian", "kl. 17.06"), "at 17.06");
}

#[test]
fn swedish_day_ordinal_mark_is_dropped_before_a_month() {
    assert_eq!(english("Swedish", "1:a oktober 2041"), "1 oktober 2041");
    assert_eq!(english("Swedish", "3:e oktober 2041"), "3 oktober 2041");
}

#[test]
fn letters_with_the_accent_left_out_read_like_the_name() {
    assert_eq!(WordTable::selected("Danish").weekday_of("lordag"), Some(6));
    assert_eq!(WordTable::selected("Swedish").weekday_of("mandag"), Some(1));
}

#[test]
fn odd_input_gives_a_typed_result_and_no_panic() {
    for language in ["Danish", "Norwegian", "Swedish"] {
        let table = WordTable::for_language(language).expect("language exists");
        for input in [
            "",
            " ",
            "kl.",
            "kl. ",
            "klokken",
            "99999999999999999999:a",
            ":a",
            "\u{0}",
            "i",
            "for",
        ] {
            let _ = table.to_english(input, false);
            let _ = table.to_english(input, true);
        }
    }
}

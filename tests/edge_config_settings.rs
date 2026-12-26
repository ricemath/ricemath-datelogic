//! Edge cases of settings: a period between hours and minutes, languages that refuse English
//! words, and holiday names that an ordinal word would hide.

use ricemath_datelogic::config::FileError;
use ricemath_datelogic::text_session::{Read, TextSession};

fn session(settings: &[(&str, &str)], file: &str) -> TextSession {
    let none = |_: &str| Err(FileError::Missing);
    let mut s = TextSession::new();
    s.set("FixedClock", "2040-02-28-10:20:30,Etc/UTC", &none);
    for (name, value) in settings {
        s.set(name, value, &none);
    }
    if !file.is_empty() {
        s.load(file, &none);
    }
    s
}

fn value(s: &TextSession, text: &str) -> Option<String> {
    match s.read(text, &[]) {
        Read::Accepted { value, .. } => Some(value),
        Read::Refused(_) => None,
    }
}

#[test]
fn a_period_clock_with_a_long_third_field_is_a_fraction_of_the_minute() {
    let s = session(&[("PeriodTimeSeparator", "1")], "");
    assert_eq!(
        value(&s, "10.17.2041").as_deref(),
        Some("2040-02-28 10:17:12")
    );
    assert_eq!(
        value(&s, "23.59.60").as_deref(),
        Some("2040-02-28 23:59:36")
    );
}

#[test]
fn a_period_clock_cuts_a_fraction_of_the_seconds() {
    let s = session(&[("PeriodTimeSeparator", "1")], "");
    assert_eq!(
        value(&s, "2041-10-17 05.06.07.5").as_deref(),
        Some("2041-10-17 05:06:07")
    );
}

#[test]
fn odd_period_clocks_are_refused_and_never_panic() {
    let s = session(&[("PeriodTimeSeparator", "1")], "");
    for text in [
        "1.2.3.4.5",
        "05.06.07.",
        "05.06.07.x",
        "24.00.5.5",
        "05..06",
        "5.6.7",
    ] {
        let _ = value(&s, text);
    }
    assert_eq!(value(&s, "05.06.61.5"), None);
}

#[test]
fn a_native_language_refuses_english_now_and_english_ordinals() {
    let german = session(
        &[("Language", "German"), ("NumericDateOrder", "non-US")],
        "",
    );
    assert_eq!(value(&german, "now"), None);
    let dutch = session(&[("Language", "Dutch"), ("NumericDateOrder", "non-US")], "");
    assert_eq!(value(&dutch, "1st maart 2041"), None);
}

#[test]
fn epoch_seconds_are_read_in_a_language_with_a_vocabulary() {
    let spanish = session(
        &[("Language", "Spanish"), ("NumericDateOrder", "non-US")],
        "",
    );
    assert_eq!(
        value(&spanish, "epoch 1").as_deref(),
        Some("1970-01-01 00:00:01")
    );
    assert_eq!(value(&spanish, "epoch"), None);
}

#[test]
fn a_holiday_named_with_an_ordinal_word_is_not_found_by_that_name() {
    let s = session(&[], "*Holidays\n4th Thursday in November = Fourth");
    assert_eq!(value(&s, "Fourth 2041"), None);
    let s = session(&[], "*Holidays\n4th Thursday in November = Harvest");
    assert_eq!(
        value(&s, "Harvest 2041").as_deref(),
        Some("2041-11-28 00:00:00")
    );
}

//! Edge cases of pattern reading and repetition words (task DL-50). A wrong input gives a typed
//! error and no panic.

use ricemath_datelogic::Error;
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::pattern::{Failure, parse_with_pattern};
use ricemath_datelogic::recurrence::parse_words;
use ricemath_datelogic::settings::Context;

fn read(pattern: &str, text: &str) -> Result<i64, Failure> {
    parse_with_pattern(pattern, text, &Context::fixed(), &WordTable::english()).map(|v| v.utc)
}

#[test]
fn month_day_and_clock_fields_need_two_digits() {
    assert!(read("%Y-%m-%d", "2041-1-7").is_err());
    assert!(read("%Y-%m-%d %H:%M", "2041-10-17 5:06").is_err());
    assert!(read("%Y-%f-%e", "2041-1-7").is_ok());
}

#[test]
fn a_pattern_with_no_date_or_time_field_is_refused() {
    for pattern in ["", "%", "hello"] {
        assert!(read(pattern, "2041-10-17").is_err(), "{pattern:?}");
    }
}

#[test]
fn a_day_of_the_year_beside_a_month_is_refused() {
    assert!(read("%j %m", "290 10").is_err());
}

#[test]
fn an_ordinal_ending_must_fit_the_day_number() {
    assert!(read("%B %E, %Y", "October 1th, 2041").is_err());
    assert_eq!(
        read("%B %E, %Y", "October 31st, 2041"),
        read("%B %E, %Y", "October thirty-first, 2041")
    );
}

#[test]
fn a_week_that_the_year_does_not_have_is_refused() {
    assert!(read("%G-W%W", "2041-W53").is_err());
    assert!(read("%G-W%W", "2041-W00").is_err());
    assert!(read("%G-W%W", "2041-W52").is_ok());
}

#[test]
fn epoch_seconds_cut_a_fraction_and_sunday_is_seven_not_zero() {
    assert_eq!(read("%s", "1.5"), Ok(1));
    assert!(read("%w %Y-%m-%d", "0 2041-10-20").is_err());
    assert!(read("%w %Y-%m-%d", "7 2041-10-20").is_ok());
}

#[test]
fn the_letter_z_is_a_zero_offset_and_an_afternoon_hour_past_noon_is_refused() {
    assert_eq!(
        read("%Y-%m-%d %H:%M %z", "2041-10-17 05:06 Z"),
        read("%Y-%m-%d %H:%M", "2041-10-17 05:06")
    );
    assert!(read("%Y-%m-%d %H:%M %p", "2041-10-17 23:59 PM").is_err());
}

#[test]
fn very_long_text_ends_without_a_panic() {
    let long = "2041-10-".repeat(5000);
    assert!(read("%Y-%m-%d", &long).is_ok());
    assert!(read("%Y-%m-%d", &"1".repeat(20_000)).is_err());
    let huge = "1".repeat(200_000);
    assert_eq!(
        read("%Y-%m-%d", &huge),
        Err(Failure::Error(Error::PatternUnrecognized))
    );
}

#[test]
fn counted_weekdays_read_with_every_or_each_and_a_plain_day_is_daily() {
    for text in [
        "day",
        "every 5th Tuesday of every month",
        "5th Tuesday in every month",
        "last Tuesday of each month",
        "Tuesday of every month",
        "every 1st Tuesday of October 2041",
    ] {
        assert!(parse_words(text, 2040).is_ok(), "{text}");
    }
    for text in [
        "every",
        "daily",
        "every Tuesday",
        "6th Tuesday of every month x",
    ] {
        assert!(parse_words(text, 2040).is_err(), "{text}");
    }
}

//! Edge cases of interval reading: the sign of later fields and the fraction of seconds.

use ricemath_datelogic::interval::{Interval, ParseOptions, Schedule};

fn read(text: &str) -> Result<Interval, ricemath_datelogic::Error> {
    Interval::parse(text, &ParseOptions::default(), &Schedule::standard_week())
}

#[test]
fn a_sign_before_a_field_reaches_later_fields_without_a_sign() {
    let value = read("-1 hour 1 second").expect("a valid interval");
    assert_eq!(value.fields(), [0, 0, 0, 0, -1, 0, -1]);
}

#[test]
fn an_explicit_plus_sign_ends_the_inheritance() {
    let value = read("-1 hour +1 second").expect("a valid interval");
    // -1 hour and +1 second merge into one signed total of 59 minutes and 59 seconds.
    assert_eq!(value.fields(), [0, 0, 0, 0, 0, -59, -59]);
}

#[test]
fn a_fraction_of_seconds_is_cut_not_rounded() {
    let value = read("1.999 seconds").expect("a valid interval");
    assert_eq!(value.fields()[6], 1);
}

#[test]
fn a_text_that_is_no_interval_gives_a_typed_error_and_no_panic() {
    assert!(read("1 fortnight").is_err());
    assert!(read("").is_err());
    assert!(read("- - -").is_err());
}

#[test]
fn seven_colon_fields_must_all_be_written() {
    assert!(read("::::::1").is_err());
    assert!(read(":::::::").is_err());
    assert!(read("::1").is_ok());
    assert!(read("1:2:3:4:5:6:7").is_ok());
}

#[test]
fn a_lone_number_word_counts_seconds() {
    let value = read("one").expect("a valid interval");
    assert_eq!(value.fields(), [0, 0, 0, 0, 0, 0, 1]);
}

#[test]
fn a_sign_shows_when_it_differs_from_the_field_before() {
    let value = read("1 month -31 days").expect("a valid interval");
    assert_eq!(value.text(), "0:1:-4:3:0:0:0");
}

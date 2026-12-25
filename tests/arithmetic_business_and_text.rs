//! Tests of DL-22: business addition, option records, fractions and the text form of intervals.

use ricemath_datelogic::arithmetic::add_business;
use ricemath_datelogic::error::Error;
use ricemath_datelogic::interval::{Entry, Interval, Kind, Mode, ParseOptions, Schedule};
use ricemath_datelogic::value::Instant;

fn parse(text: &str, options: &ParseOptions) -> Result<Interval, Error> {
    Interval::parse(text, options, &Schedule::standard_week())
}

#[test]
fn hours_stay_hours_for_an_exact_interval_and_carry_for_a_semi_one() {
    let exact = parse("25 hours", &ParseOptions::default()).unwrap();
    assert_eq!(exact.field_text(), "0:0:0:0:25:0:0");
    let semi = parse("1 day 25 hours", &ParseOptions::default()).unwrap();
    assert_eq!(semi.field_text(), "0:0:0:2:1:0:0");
}

#[test]
fn fractions_make_an_estimated_interval_and_a_chosen_type_wins() {
    let half = parse("1.5 days", &ParseOptions::default()).unwrap();
    assert_eq!(half.kind(), Kind::Estimated);
    let options = ParseOptions {
        kind: Some(Kind::Semi),
        ..ParseOptions::default()
    };
    assert_eq!(parse("1 day", &options).unwrap().kind(), Kind::Semi);
}

#[test]
fn a_business_word_with_the_standard_mode_word_is_a_typed_error() {
    let options = ParseOptions {
        mode_word: Some("standard".to_owned()),
        ..ParseOptions::default()
    };
    assert_eq!(
        parse("1 business day", &options),
        Err(Error::ParseInvalidDuration)
    );
}

#[test]
fn later_and_ordinal_words_are_read_and_junk_is_refused() {
    let options = ParseOptions::default();
    assert_eq!(
        parse("3 days later", &options).unwrap().field_text(),
        "0:0:0:3:0:0:0"
    );
    assert_eq!(
        parse("first day", &options).unwrap().field_text(),
        "0:0:0:1:0:0:0"
    );
    for bad in ["", "later", "first", "1 later", "eleventh day"] {
        assert!(parse(bad, &options).is_err(), "{bad}");
    }
}

#[test]
fn the_text_form_shows_the_sign_once() {
    let negative = parse("-1:2:3:4:5:6:7", &ParseOptions::default()).unwrap();
    assert_eq!(negative.text(), "-1:2:3:4:5:6:7");
    assert_eq!(negative.field_text(), "-1:-2:-3:-4:-5:-6:-7");
}

#[test]
fn an_exact_standard_type_with_days_is_refused() {
    let one_day = parse("1 day", &ParseOptions::default()).unwrap();
    let entries = [("type".to_owned(), Entry::Text("exact".to_owned()))];
    assert_eq!(
        one_day.change(&entries, false, &Schedule::standard_week()),
        Err(Error::SetInvalidArguments)
    );
}

#[test]
fn business_addition_follows_working_time_and_refuses_bad_input() {
    let week = Schedule::standard_week();
    let day = parse("1 business day", &ParseOptions::default()).unwrap();
    let friday = Instant::parse_shown_utc("2040-03-02 12:00:00 Etc/UTC").unwrap();
    let monday = add_business(friday, &day, false, 32_400, &week).unwrap();
    assert_eq!(monday.utc_fields(), [2040, 3, 5, 12, 0, 0]);
    let sunday = Instant::parse_shown_utc("2040-03-04 10:00:00 Etc/UTC").unwrap();
    let back = add_business(sunday, &day, true, 32_400, &week).unwrap();
    assert_eq!(back.utc_fields(), [2040, 3, 2, 9, 0, 0]);
    // A standard interval, a day start outside the day and a result outside the years 1 to 9999
    // are typed errors.
    let standard = parse("1 day", &ParseOptions::default()).unwrap();
    assert_eq!(
        add_business(friday, &standard, false, 32_400, &week),
        Err(Error::CalculateUnusableOperand)
    );
    assert!(add_business(friday, &day, false, -1, &week).is_err());
    assert!(add_business(friday, &day, false, 86_400, &week).is_err());
    let last = Instant::parse_shown_utc("9999-12-30 12:00:00 Etc/UTC").unwrap();
    let many = parse("5 business days", &ParseOptions::default()).unwrap();
    assert!(add_business(last, &many, false, 32_400, &week).is_err());
    let first = Instant::parse_shown_utc("0001-01-02 12:00:00 Etc/UTC").unwrap();
    assert!(add_business(first, &many, true, 32_400, &week).is_err());
    assert_eq!(Mode::Business, day.mode());
}

//! ISO 8601 date forms: the public function gives a typed error for every bad input.

use ricemath_datelogic::Error;
use ricemath_datelogic::parse::{ISO_TEMPLATES, parse_iso_date};
use ricemath_datelogic::settings::ShortYearRule;

const TODAY: [i64; 3] = [2040, 2, 28];
const RULE: ShortYearRule = ShortYearRule::Window(89);

#[test]
fn every_form_of_one_day_gives_that_day() {
    for text in [
        "20400229",
        "2040-02-29",
        "2040060",
        "2040W093",
        "2040-W09-3",
        "40-02-29",
    ] {
        assert_eq!(
            parse_iso_date(text, TODAY, RULE),
            Ok([2040, 2, 29]),
            "{text}"
        );
    }
}

#[test]
fn bad_input_is_a_typed_error() {
    let cases = [
        ("", Error::ParseEmpty),
        ("2040-02-3", Error::ParseUnrecognized),
        ("2040-02-29x", Error::ParseUnrecognized),
        ("\u{0663}\u{0660}", Error::ParseUnrecognized),
        ("2040-00-10", Error::ParseInvalidDate),
        ("2040-02-30", Error::ParseInvalidDate),
        ("2040000", Error::ParseInvalidDate),
        ("2040367", Error::ParseInvalidDate),
        ("2040W000", Error::ParseInvalidDate),
        ("2040W540", Error::ParseInvalidDate),
        ("2040-W09-0", Error::ParseInvalidDate),
        ("0000-01-01", Error::ParseInvalidDate),
    ];
    for (text, error) in cases {
        assert_eq!(parse_iso_date(text, TODAY, RULE), Err(error), "{text:?}");
    }
}

#[test]
fn short_year_rules_apply_to_two_digit_years() {
    assert_eq!(parse_iso_date("99-01-01", TODAY, RULE), Ok([1999, 1, 1]));
    assert_eq!(
        parse_iso_date("99-01-01", TODAY, ShortYearRule::PresentCentury),
        Ok([2099, 1, 1])
    );
    assert_eq!(
        parse_iso_date("99-01-01", TODAY, ShortYearRule::Century(19)),
        Ok([1999, 1, 1])
    );
}

#[test]
fn no_panic_on_odd_input() {
    for text in ["-", "--", "---", "W", "-W", "é", "2040-W", "\0", "9999W53"] {
        let _ = parse_iso_date(text, TODAY, RULE);
    }
    assert!(!ISO_TEMPLATES.is_empty());
}

#[test]
fn week_letter_in_lower_case_and_a_week_without_year_are_read() {
    assert_eq!(parse_iso_date("2040w093", TODAY, RULE), Ok([2040, 2, 29]));
    assert_eq!(parse_iso_date("W09", TODAY, RULE), Ok([2040, 2, 27]));
    assert!(parse_iso_date("W093", TODAY, RULE).is_err());
}

#[test]
fn a_week_form_without_year_may_pass_the_end_of_the_year() {
    assert_eq!(
        parse_iso_date("-W53-5", [2044, 1, 1], RULE),
        Ok([2045, 1, 6])
    );
    assert_eq!(
        parse_iso_date("2040-W53-1", TODAY, RULE),
        Err(Error::ParseInvalidDate)
    );
}

#[test]
fn text_with_a_multibyte_dash_is_a_typed_error_and_no_panic() {
    assert!(parse_iso_date("2039\u{2013}02\u{2013}28", TODAY, RULE).is_err());
}

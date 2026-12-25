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

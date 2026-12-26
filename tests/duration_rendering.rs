//! Tests of the one-call duration rendering and of fractional colon fields.

use ricemath_datelogic::interval::{Calc, Interval, ParseOptions, Schedule};

fn parse(text: &str) -> Interval {
    Interval::parse(text, &ParseOptions::default(), &Schedule::standard_week()).unwrap()
}

#[test]
fn exact_mode_counts_only_fixed_length_units() {
    let v = parse("1:2:3:4:5:6:7");
    let s = Schedule::standard_week();
    assert_eq!(v.render_with("%dd", &s, Calc::Exact, 2), "4.00");
    assert_eq!(v.render_with("%dd", &s, Calc::Semi, 2), "4.21");
}

#[test]
fn approx_mode_joins_all_units() {
    let v = parse("1:2:3:4:5:6:7");
    let s = Schedule::standard_week();
    assert_eq!(v.render_with("%st", &s, Calc::Approx, 0), "38994811");
}

#[test]
fn unknown_two_letter_form_stays_literal() {
    let v = parse("1:2:3:4:5:6:7");
    let s = Schedule::standard_week();
    assert_eq!(v.render_with("%yq", &s, Calc::Exact, 2), "%yq");
    assert_eq!(v.render_with("%", &s, Calc::Exact, 2), "%");
}

#[test]
fn fractional_colon_field_spreads_to_months() {
    assert_eq!(parse("1.5:0:0:0:0:0:0").field_text(), "1:6:0:0:0:0:0");
}

#[test]
fn bad_colon_text_is_a_typed_error() {
    let p = ParseOptions::default();
    let s = Schedule::standard_week();
    assert!(Interval::parse("1..:2", &p, &s).is_err());
    assert!(Interval::parse("a:b", &p, &s).is_err());
    assert!(Interval::parse("1:2:3:4:5:6:7:8", &p, &s).is_err());
}

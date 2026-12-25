//! Tests of the calendar questions of the edge cases: typed errors and no panic.

use ricemath_datelogic::edge_calendar::{
    civil_fields, numbered_day, numbered_weekday, ordinal_date, shown, weekday_name, weekday_number,
};

#[test]
fn civil_text_with_and_without_clock_is_read() {
    assert_eq!(
        civil_fields("2040-02-29").ok(),
        Some([2040, 2, 29, 0, 0, 0])
    );
    assert_eq!(
        civil_fields("-1-12-31 23:59:58").ok(),
        Some([-1, 12, 31, 23, 59, 58])
    );
}

#[test]
fn bad_civil_text_is_a_typed_error() {
    for bad in [
        "",
        "2040",
        "2040-1",
        "a-b-c",
        "1-2-3-4",
        "1-2-3 4:5",
        "1-2-3 1:2:3:4",
        "1-2-+3",
    ] {
        assert!(civil_fields(bad).is_err(), "{bad}");
    }
}

#[test]
fn weekday_names_and_numbers_agree_and_reject_others() {
    for n in 1..=7 {
        assert_eq!(weekday_number(weekday_name(n).unwrap()).unwrap(), n);
    }
    assert!(weekday_name(0).is_err());
    assert!(weekday_name(8).is_err());
    assert!(weekday_name(i64::MIN).is_err());
    assert!(weekday_number("Funday").is_err());
}

#[test]
fn ordinal_dates_have_edges_and_reject_non_finite_numbers() {
    assert!(ordinal_date(2040, f64::NAN).is_err());
    assert!(ordinal_date(2040, f64::INFINITY).is_err());
    assert_eq!(ordinal_date(2040, 0.0).unwrap(), None);
    assert_eq!(ordinal_date(2039, 366.0).unwrap(), None);
    let (fields, clock) = ordinal_date(2040, 366.5).unwrap().unwrap();
    assert_eq!(shown(fields, clock), "2040-12-31 12:00:00");
}

#[test]
fn numbered_days_outside_the_calendar_give_nothing() {
    assert_eq!(numbered_day(0), None);
    assert_eq!(numbered_day(3_652_060), None);
    assert_eq!(numbered_day(i64::MAX), None);
    assert!(numbered_day(1).is_some());
}

#[test]
fn numbered_weekdays_reject_bad_input_without_panic() {
    assert!(numbered_weekday(2040, 2, 1, 0).is_err());
    assert!(numbered_weekday(2040, 13, 1, 1).is_err());
    assert!(numbered_weekday(0, 1, 1, 1).is_err());
    assert!(numbered_weekday(2040, 1, 8, 1).is_err());
    assert_eq!(numbered_weekday(2039, 2, 1, 5).unwrap(), None);
}

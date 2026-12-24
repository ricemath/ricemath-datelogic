//! Tests of the civil date core through the public API: typed errors and no panic.

use ricemath_datelogic::Error;
use ricemath_datelogic::calendar::*;
use ricemath_datelogic::value::Instant;

#[test]
fn out_of_range_inputs_give_typed_errors() {
    assert_eq!(days_in_month(2040, 13), Err(Error::SetInvalidArguments));
    assert_eq!(weekday(2041, 2, 29), Err(Error::SetInvalidDate));
    assert_eq!(
        epoch_seconds(10_000, 1, 1, 0, 0, 0),
        Err(Error::SetInvalidDate)
    );
    assert_eq!(
        civil_from_epoch(MAX_EPOCH_SECONDS + 1),
        Err(Error::SetInvalidArguments)
    );
    assert!(Instant::parse_shown_utc("not a date").is_err());
}

#[test]
fn extreme_values_do_not_panic() {
    for n in [i64::MIN, i64::MAX, 0, -1] {
        let _ = (days_in_month(n, n), weekday(n, n, n), day_number(n, 1, 1));
        let _ = (
            date_of_day_number(n),
            civil_from_epoch(n),
            expand_short_year(n, n),
        );
        let _ = epoch_seconds(n, n, n, n, n, n);
        assert_eq!(is_leap_year(n), is_leap_year(n));
        let _ = days_in_year(n);
    }
}

#[test]
fn every_day_number_in_four_centuries_round_trips() {
    for number in 1..=146_097 {
        let (y, m, d) = date_of_day_number(number).unwrap();
        assert_eq!(day_number(y, m, d), Ok(number));
    }
}

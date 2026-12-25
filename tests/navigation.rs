//! Tests of the navigation functions through the public API.

use ricemath_datelogic::Error;
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::navigation::{Direction, navigate, read_source, utc_seconds};
use ricemath_datelogic::settings::Context;

#[test]
fn a_moved_value_in_a_zone_with_a_repeated_hour_gets_the_later_instant() {
    let fields = navigate(
        [2024, 11, 3, 0, 30, 0],
        "America/New_York",
        Direction::Next,
        None,
        0,
        Some([Some(1), Some(30), Some(0)]),
    )
    .unwrap();
    assert_eq!(fields, [2024, 11, 3, 1, 30, 0]);
    let utc = utc_seconds("America/New_York", fields).unwrap();
    assert_eq!(utc % 86_400, 6 * 3600 + 30 * 60);
}

#[test]
fn a_time_in_a_skipped_hour_is_a_typed_error() {
    let result = navigate(
        [2024, 3, 10, 1, 30, 0],
        "America/New_York",
        Direction::Next,
        None,
        0,
        Some([Some(2), Some(30), Some(0)]),
    );
    assert_eq!(result, Err(Error::ParseInvalidInZone));
}

#[test]
fn wrong_arguments_and_bad_text_give_errors_and_no_panic() {
    let start = [2040, 11, 23, 18, 15, 0];
    for (weekday, mode, clock) in [
        (Some(-1), 0, None),
        (Some(9), 0, None),
        (None, -1, Some([Some(1), None, None])),
        (None, 0, Some([Some(-1), None, None])),
        (None, 0, Some([None, Some(60), None])),
        (None, 0, None),
    ] {
        let result = navigate(start, "Etc/UTC", Direction::Previous, weekday, mode, clock);
        assert_eq!(result, Err(Error::SetInvalidArguments));
    }
    let ctx = Context::fixed();
    let words = WordTable::english();
    assert!(read_source("not a valid date phrase", &ctx, &words).is_err());
    assert!(read_source("", &ctx, &words).is_err());
    assert!(
        navigate(
            [0, 0, 0, 0, 0, 0],
            "Etc/UTC",
            Direction::Next,
            Some(1),
            0,
            None
        )
        .is_err()
    );
}

#[test]
fn the_first_and_last_days_are_limits() {
    let first = navigate(
        [1, 1, 8, 0, 0, 0],
        "Etc/UTC",
        Direction::Previous,
        Some(1),
        0,
        None,
    );
    assert!(first.is_err());
    let last = navigate(
        [9999, 12, 31, 0, 0, 0],
        "Etc/UTC",
        Direction::Next,
        Some(6),
        0,
        None,
    );
    assert_eq!(last, Err(Error::DatesOutOfRange));
}

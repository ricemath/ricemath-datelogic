//! Tests of the zone period functions: typed errors, limits and the footer rules.

use ricemath_datelogic::Error;
use ricemath_datelogic::zone::period::{
    FIRST_START, LAST_END, MAX_YEAR, epoch_from_fields, parse_shown, period_at_utc, period_at_wall,
    periods_beginning, periods_intersecting, shown,
};

#[test]
fn unknown_zone_is_a_typed_error() {
    assert_eq!(period_at_utc("Not/A_Zone", 0), Err(Error::ParseUnknownZone));
    assert_eq!(period_at_wall("", 0, false), Err(Error::ParseUnknownZone));
    assert_eq!(
        periods_intersecting("Not/A_Zone", 2040),
        Err(Error::ParseUnknownZone)
    );
}

#[test]
fn year_outside_the_range_is_a_typed_error() {
    for year in [i64::MIN, -1, 0, MAX_YEAR + 1, i64::MAX] {
        assert_eq!(
            periods_intersecting("America/Chicago", year),
            Err(Error::DatesOutOfRange)
        );
        assert_eq!(
            periods_beginning("America/Chicago", Some(year), 2040),
            Err(Error::DatesOutOfRange)
        );
        assert_eq!(
            periods_beginning("America/Chicago", None, year),
            Err(Error::DatesOutOfRange)
        );
    }
}

#[test]
fn bad_field_lists_are_typed_errors() {
    assert_eq!(
        epoch_from_fields(&[2040, 13, 1, 0, 0, 0]),
        Err(Error::ParseInvalidDate)
    );
    assert_eq!(
        epoch_from_fields(&[2041, 2, 29, 0, 0, 0]),
        Err(Error::ParseInvalidDate)
    );
    assert_eq!(
        epoch_from_fields(&[2040, 1, 1, 24, 0, 0]),
        Err(Error::ParseInvalidDate)
    );
    assert_eq!(
        epoch_from_fields(&[2040, 1, 1]),
        Err(Error::ParseInvalidDate)
    );
    assert_eq!(
        epoch_from_fields(&[i64::MAX, 1, 1, 0, 0, 0]),
        Err(Error::ParseInvalidDate)
    );
    assert!(epoch_from_fields(&[2040, 2, 29, 23, 59, 59]).is_ok());
}

#[test]
fn bad_shown_text_is_a_typed_error() {
    for text in [
        "",
        "2040-01-01",
        "2040-01-01 00:00",
        "x-1-1 0:0:0",
        "2040-01-01 00:00:00 UTC",
    ] {
        assert_eq!(parse_shown(text), Err(Error::ParseUnrecognized), "{text}");
    }
    assert_eq!(
        parse_shown("0000-01-01 00:00:00"),
        Err(Error::ParseInvalidDate)
    );
    assert_eq!(
        parse_shown("2040-02-30 00:00:00"),
        Err(Error::ParseInvalidDate)
    );
    assert_eq!(parse_shown("1970-01-01 00:00:01"), Ok(1));
}

#[test]
fn instants_outside_the_limits_have_no_period() {
    assert_eq!(period_at_utc("America/Chicago", FIRST_START - 1), Ok(None));
    assert_eq!(period_at_utc("America/Chicago", LAST_END + 1), Ok(None));
    assert_eq!(period_at_utc("America/Chicago", i64::MIN), Ok(None));
    assert_eq!(period_at_utc("America/Chicago", i64::MAX), Ok(None));
    assert!(period_at_utc("Asia/Tokyo", LAST_END).unwrap().is_some());
}

#[test]
fn wall_time_of_extreme_values_does_not_panic() {
    for wall in [i64::MIN / 4, -1, 0, i64::MAX / 4] {
        assert!(period_at_wall("Europe/London", wall, true).is_ok());
    }
}

#[test]
fn rules_after_the_last_change_give_periods_in_far_years() {
    let list = periods_beginning("America/Chicago", Some(10_000), 10_000).unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(shown(list[0].utc_start), "10000-03-12 08:00:00");
    assert!(list[0].is_dst);
    assert_eq!(shown(list[1].utc_start), "10000-11-05 07:00:00");
}

#[test]
fn southern_hemisphere_rules_after_the_table_alternate() {
    let list = periods_beginning("Australia/Lord_Howe", Some(2100), 2100).unwrap();
    assert_eq!(list.len(), 2);
    assert_ne!(list[0].is_dst, list[1].is_dst);
}

#[test]
fn a_decreasing_range_is_empty() {
    assert_eq!(
        periods_beginning("America/Chicago", Some(2041), 2040),
        Ok(vec![])
    );
}

#[test]
fn gaza_changes_far_in_the_future_follow_the_open_ended_rules() {
    let shown_list = |year: i64| -> Vec<String> {
        periods_beginning("Asia/Gaza", Some(year), year)
            .expect("the year is in range")
            .iter()
            .map(|p| shown(p.wall_start()))
            .collect()
    };
    assert_eq!(
        shown_list(2100),
        ["2100-03-27 03:00:00", "2100-10-30 01:00:00"]
    );
    assert_eq!(
        shown_list(2099),
        ["2099-03-28 03:00:00", "2099-10-24 01:00:00"]
    );
}

//! Tests of DL-34: standard intervals in a zone (daylight saving) and business intervals with
//! holidays.

use ricemath_datelogic::arithmetic::{
    add_interval_in_zone, instant_of_wall, invert_interval_in_zone, wall_of,
};
use ricemath_datelogic::business::Calendar;
use ricemath_datelogic::business_arith::{add_business_in, invert_business_in};
use ricemath_datelogic::error::Error;
use ricemath_datelogic::interval::{Interval, ParseOptions, Schedule};
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::recurrence::Env;
use ricemath_datelogic::settings::{Context, RepeatRange};
use ricemath_datelogic::value::Instant;
use ricemath_datelogic::week::WeekRules;

const CHICAGO: &str = "America/Chicago";

fn at(y: i64, mo: i64, d: i64, h: i64, mi: i64) -> Instant {
    let seconds = ricemath_datelogic::calendar::epoch_seconds(y, mo, d, h, mi, 0).unwrap();
    Instant::from_epoch_seconds(seconds).unwrap()
}

fn interval(text: &str) -> Interval {
    Interval::parse(text, &ParseOptions::default(), &Schedule::standard_week()).unwrap()
}

fn calendar(holidays: &[&str]) -> Calendar {
    let env = Env {
        rules: WeekRules::default(),
        now: [2040, 2, 28, 10, 20, 30],
        range: RepeatRange::None,
        zone: None,
        work_week: Env::MONDAY_TO_FRIDAY,
        tomorrow_first: true,
        holidays: None,
        search_limit: 100,
    };
    let list: Vec<(String, String)> = holidays
        .iter()
        .map(|d| ((*d).to_owned(), "Holiday".to_owned()))
        .collect();
    Calendar::new(&list, &Context::fixed(), &WordTable::english(), env)
}

fn local(zone: &str, instant: Instant) -> [i64; 6] {
    wall_of(zone, instant).unwrap().utc_fields()
}

#[test]
fn an_elapsed_hour_crosses_the_spring_gap_and_a_day_keeps_the_wall_clock() {
    let start = instant_of_wall(CHICAGO, at(2040, 3, 11, 1, 30), true, false).unwrap();
    let hour = add_interval_in_zone(CHICAGO, start, &interval("1 hour"), false).unwrap();
    assert_eq!(local(CHICAGO, hour), [2040, 3, 11, 3, 30, 0]);
    let noon = instant_of_wall(CHICAGO, at(2040, 3, 10, 12, 0), true, false).unwrap();
    let day = add_interval_in_zone(CHICAGO, noon, &interval("1 day"), false).unwrap();
    assert_eq!(local(CHICAGO, day), [2040, 3, 11, 12, 0, 0]);
}

#[test]
fn a_skipped_wall_time_moves_with_the_direction_and_has_no_inverse() {
    let start = instant_of_wall(CHICAGO, at(2040, 3, 10, 2, 30), true, false).unwrap();
    let forward = add_interval_in_zone(CHICAGO, start, &interval("1 day"), false).unwrap();
    assert_eq!(local(CHICAGO, forward), [2040, 3, 11, 3, 30, 0]);
    let april = instant_of_wall(CHICAGO, at(2040, 4, 11, 2, 30), true, false).unwrap();
    let back = add_interval_in_zone(CHICAGO, april, &interval("1 month"), true).unwrap();
    assert_eq!(local(CHICAGO, back), [2040, 3, 11, 1, 30, 0]);
    assert_eq!(
        invert_interval_in_zone(CHICAGO, april, &interval("1 month")),
        Err(Error::CalculateUnusableOperand)
    );
}

#[test]
fn a_wall_time_that_the_zone_skips_is_a_typed_error_when_strict() {
    let skipped = at(2040, 3, 11, 2, 30);
    assert_eq!(
        instant_of_wall(CHICAGO, skipped, true, true),
        Err(Error::CalculateUnusableOperand)
    );
    assert!(instant_of_wall("Mars/Base", skipped, true, false).is_err());
    assert!(wall_of("Mars/Base", skipped).is_err());
}

#[test]
fn a_business_interval_is_a_typed_error_in_a_zone_step_and_a_standard_one_in_a_business_step() {
    let start = at(2040, 3, 2, 16, 0);
    let schedule = Schedule::standard_week();
    let cal = calendar(&[]);
    let business = Interval::parse("1 business day", &ParseOptions::default(), &schedule).unwrap();
    assert_eq!(
        add_interval_in_zone("Etc/UTC", start, &business, false),
        Err(Error::CalculateUnusableOperand)
    );
    assert_eq!(
        add_business_in(&cal, start, &interval("1 day"), false, 32_400, &schedule),
        Err(Error::CalculateUnusableOperand)
    );
    assert_eq!(
        add_business_in(&cal, start, &business, false, 90_000, &schedule),
        Err(Error::CalculateUnusableOperand)
    );
    assert_eq!(
        invert_business_in(&cal, at(2040, 3, 3, 12, 0), &business, 32_400, &schedule),
        Err(Error::CalculateUnusableOperand)
    );
}

#[test]
fn a_holiday_moves_business_hours_forward_and_back() {
    let schedule = Schedule::standard_week();
    let cal = calendar(&["2040-03-05"]);
    let two = Interval::parse("2 business hours", &ParseOptions::default(), &schedule).unwrap();
    let forward = add_business_in(&cal, at(2040, 3, 2, 16, 0), &two, false, 32_400, &schedule);
    assert_eq!(forward.unwrap().utc_fields(), [2040, 3, 6, 10, 0, 0]);
    let back = add_business_in(&cal, at(2040, 3, 6, 9, 0), &two, true, 32_400, &schedule);
    assert_eq!(back.unwrap().utc_fields(), [2040, 3, 2, 15, 0, 0]);
}

#[test]
fn a_business_month_is_a_calendar_step_then_moves_into_working_time() {
    let schedule = Schedule::standard_week();
    let cal = calendar(&[]);
    let month = Interval::parse("1 business month", &ParseOptions::default(), &schedule).unwrap();
    let clamp = add_business_in(
        &cal,
        at(2040, 3, 31, 10, 0),
        &month,
        false,
        32_400,
        &schedule,
    );
    assert_eq!(clamp.unwrap().utc_fields(), [2040, 4, 30, 10, 0, 0]);
    let inverse = invert_business_in(&cal, at(2040, 3, 2, 16, 0), &month, 32_400, &schedule);
    assert_eq!(inverse.unwrap().utc_fields(), [2040, 2, 2, 16, 0, 0]);
}

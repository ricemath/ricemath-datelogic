//! Tests of recurrence adjustments, bounds and clock changes (DL-62 part 1).

use ricemath_datelogic::Error;
use ricemath_datelogic::recurrence::{Civil, Env, Field, Recurrence, shown};
use ricemath_datelogic::settings::RepeatRange;
use ricemath_datelogic::week::WeekRules;

fn env(zone: Option<&str>) -> Env {
    Env {
        rules: WeekRules::default(),
        now: [2040, 2, 28, 10, 20, 30],
        range: RepeatRange::None,
        zone: zone.map(str::to_owned),
        work_week: Env::MONDAY_TO_FRIDAY,
        tomorrow_first: false,
        holidays: None,
        search_limit: 100,
    }
}

fn made(rule: &str, adjust: Option<&str>, anchor: Civil, env: &Env) -> Recurrence {
    let mut r = Recurrence::new();
    r.set_frequency(rule, env).unwrap();
    if let Some(a) = adjust {
        r.set_modifiers(&[a.to_owned()]).unwrap();
    }
    r.set_field(Field::Anchor, Ok(anchor)).unwrap();
    r
}

fn listed(r: &mut Recurrence, low: Civil, high: Civil, early: bool, env: &Env) -> Vec<String> {
    r.dates(Some(low), Some(high), early, env)
        .unwrap()
        .iter()
        .map(shown)
        .collect()
}

#[test]
fn hourly_steps_skip_the_missing_hour_and_repeat_the_doubled_hour() {
    let e = env(Some("America/New_York"));
    let mut r = made("0:0:0:0:1:0:0", None, [2040, 3, 11, 0, 0, 0], &e);
    let spring = listed(
        &mut r,
        [2040, 3, 11, 0, 0, 0],
        [2040, 3, 11, 5, 0, 0],
        false,
        &e,
    );
    assert_eq!(spring.len(), 5);
    assert!(!spring.iter().any(|t| t.contains("02:00:00")));
    let mut r = made("0:0:0:0:1:0:0", None, [2040, 11, 4, 0, 0, 0], &e);
    let autumn = listed(
        &mut r,
        [2040, 11, 4, 0, 0, 0],
        [2040, 11, 4, 4, 0, 0],
        false,
        &e,
    );
    assert_eq!(autumn.iter().filter(|t| t.contains("01:00:00")).count(), 2);
}

#[test]
fn an_adjusted_event_on_a_missing_time_is_dropped() {
    let e = env(Some("America/New_York"));
    let mut r = made(
        "*2040:3:0:10:2:30:0",
        Some("FD1"),
        [2040, 1, 1, 0, 0, 0],
        &e,
    );
    assert!(
        listed(
            &mut r,
            [2040, 1, 1, 0, 0, 0],
            [2040, 12, 31, 0, 0, 0],
            false,
            &e
        )
        .is_empty()
    );
}

#[test]
fn a_move_followed_by_a_filter_that_refuses_it_is_a_typed_error() {
    let e = env(None);
    let mut r = made("0:1*0:1:0:0:0", Some("NT3,NW3"), [2040, 1, 1, 0, 0, 0], &e);
    let status = r.dates(
        Some([2040, 1, 1, 0, 0, 0]),
        Some([2040, 12, 31, 0, 0, 0]),
        false,
        &e,
    );
    assert_eq!(status, Err(Error::DatesSearchLimit));
}

#[test]
fn bounds_count_for_the_event_before_the_move_when_asked() {
    let e = env(None);
    let mut r = made("0:1*0:-1:0:0:0", Some("FD1"), [2040, 1, 1, 0, 0, 0], &e);
    let early = listed(
        &mut r,
        [2040, 3, 1, 0, 0, 0],
        [2040, 4, 1, 0, 0, 0],
        true,
        &e,
    );
    assert_eq!(early, ["2040-04-01 00:00:00"]);
}

#[test]
fn a_lookup_with_bad_input_gives_an_error_and_no_panic() {
    let e = env(Some("America/New_York"));
    let mut r = Recurrence::new();
    assert!(r.set_frequency("0:0:0:0:x:0:0", &e).is_err());
    assert!(r.set_modifiers(&["nope".to_owned()]).is_err());
    let mut r = made("0:0:0:0:1:0:0", None, [9999, 12, 31, 23, 0, 0], &e);
    let _ = r.dates(
        Some([9999, 12, 31, 0, 0, 0]),
        Some([9999, 12, 31, 23, 59, 59]),
        false,
        &e,
    );
}

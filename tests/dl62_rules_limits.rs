//! Rules that never give a date, limits of the search and listed positions (DL-62).

use ricemath_datelogic::Error;
use ricemath_datelogic::recurrence::{Env, Field, Recurrence};
use ricemath_datelogic::settings::RepeatRange;
use ricemath_datelogic::week::WeekRules;
use std::time::Instant;

fn env(limit: i64) -> Env {
    Env {
        rules: WeekRules::default(),
        now: [2040, 2, 28, 10, 20, 30],
        range: RepeatRange::None,
        zone: None,
        work_week: Env::MONDAY_TO_FRIDAY,
        tomorrow_first: true,
        holidays: None,
        search_limit: limit,
    }
}

fn rule(text: &str, anchor: [i64; 6], from: [i64; 6], to: [i64; 6], limit: i64) -> Recurrence {
    let mut r = Recurrence::new();
    assert_eq!(r.set_frequency(text, &env(limit)), Ok(()));
    assert_eq!(r.set_field(Field::Anchor, Ok(anchor)), Ok(()));
    assert_eq!(r.set_field(Field::Lower, Ok(from)), Ok(()));
    assert_eq!(r.set_field(Field::Upper, Ok(to)), Ok(()));
    r
}

#[test]
fn a_rule_that_never_has_a_date_is_refused_fast_and_without_panic() {
    let start = Instant::now();
    let mut r = rule(
        "1*2:0:30:0:0:0",
        [2040, 1, 1, 0, 0, 0],
        [2040, 1, 1, 0, 0, 0],
        [2045, 12, 31, 0, 0, 0],
        20,
    );
    assert_eq!(
        r.dates(None, None, false, &env(20)),
        Err(Error::DatesSearchLimit)
    );
    assert!(start.elapsed().as_secs() < 1);
}

#[test]
fn the_number_of_attempts_bounds_a_search_for_a_rare_date() {
    let day = [2041, 1, 1, 0, 0, 0];
    let end = [2112, 12, 31, 0, 0, 0];
    let mut few = rule("1*2:0:29:0:0:0", day, day, end, 2);
    assert_eq!(few.step(true, &env(2)), Err(Error::DatesSearchLimit));
    let mut many = rule("1*2:0:29:0:0:0", day, day, end, 20);
    assert_eq!(many.step(true, &env(20)), Ok(Some([2044, 2, 29, 0, 0, 0])));
}

#[test]
fn a_selection_listed_twice_gives_two_events() {
    let mut r = rule(
        "0:1*0:3,3:0:0:0",
        [2040, 1, 1, 0, 0, 0],
        [2040, 1, 1, 0, 0, 0],
        [2040, 1, 31, 0, 0, 0],
        100,
    );
    assert_eq!(
        r.dates(None, None, false, &env(100)),
        Ok(vec![[2040, 1, 3, 0, 0, 0], [2040, 1, 3, 0, 0, 0]])
    );
}

#[test]
fn a_span_of_weeks_counts_from_both_ends_of_the_month() {
    let mut r = rule(
        "0:1*2--2:1:0:0:0",
        [2040, 1, 1, 0, 0, 0],
        [2040, 2, 1, 0, 0, 0],
        [2040, 2, 29, 0, 0, 0],
        100,
    );
    assert_eq!(
        r.dates(None, None, false, &env(100)),
        Ok(vec![[2040, 2, 13, 0, 0, 0], [2040, 2, 20, 0, 0, 0]])
    );
}

#[test]
fn texts_outside_the_grammar_are_typed_errors() {
    for text in [
        "0:1*0:32:0:0:0",
        "0:1*0:5-3:0:0:0",
        "*0:0:0:0:0:0:0:0",
        "1*a:0:1:0:0:0",
        "0:0:0:1",
        "",
    ] {
        let mut r = Recurrence::new();
        assert_eq!(
            r.set_frequency(text, &env(100)),
            Err(Error::ParseInvalidFrequency),
            "{text}"
        );
    }
}

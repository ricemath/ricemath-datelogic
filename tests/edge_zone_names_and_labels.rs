//! Zone-name ranking and offset labels: a conflict is a typed error and no panic.

use ricemath_datelogic::Error;
use ricemath_datelogic::compare::compare_texts;
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::settings::Context;
use ricemath_datelogic::zone::names::{Arg, ZoneNames};

fn first(hints: &[&str]) -> Option<String> {
    let args: Vec<Arg> = hints.iter().map(|h| Arg::Text((*h).to_owned())).collect();
    ZoneNames::new().resolve_first(&args).ok().flatten()
}

#[test]
fn an_offset_label_that_contradicts_the_offset_is_refused() {
    let context = Context::fixed();
    let words = WordTable::english();
    let bad = compare_texts(
        "2040-01-01 12:00:00 -0600 EST",
        "2040-01-01 12:00:00",
        &context,
        &words,
    );
    assert_eq!(bad, Err(Error::ParseInvalidInZone));
    let good = compare_texts(
        "2040-01-01 12:00:00 -0500 EST",
        "2040-01-01 17:00:00 Z",
        &context,
        &words,
    );
    assert_eq!(good, Ok(0));
}

#[test]
fn a_zone_that_uses_the_offset_today_comes_before_one_that_did_once() {
    assert_eq!(first(&["+0530"]).as_deref(), Some("Asia/Colombo"));
    assert_eq!(first(&["+1000", "dstonly"]).as_deref(), Some("Asia/Chita"));
}

#[test]
fn a_dst_preference_orders_and_does_not_filter() {
    assert_eq!(
        first(&["-0400", "dst"]).as_deref(),
        Some("America/New_York")
    );
    assert_eq!(
        first(&["-0400", "std"]).as_deref(),
        Some("America/Puerto_Rico")
    );
}

#[test]
fn unknown_hints_give_an_error_and_no_panic() {
    let args = [Arg::Text("+2500".to_owned())];
    assert!(ZoneNames::new().resolve_first(&args).is_err());
}

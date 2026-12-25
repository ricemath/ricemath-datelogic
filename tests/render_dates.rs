//! Rendering of dates: typed errors and no panic on odd input.

use ricemath_datelogic::Error;
use ricemath_datelogic::format::{Moment, render};
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::parse_text::Parsed;
use ricemath_datelogic::settings::Context;

fn parsed(fields: [i64; 6], zone: &str) -> Parsed {
    Parsed {
        fields,
        zone: zone.to_owned(),
        source_zone: None,
        source: None,
        utc: 0,
        supplied: [true; 5],
    }
}

#[test]
fn an_unknown_zone_is_a_typed_error() {
    let result = Moment::from_parsed(&parsed([2040, 2, 29, 16, 5, 9], "Mars/Base"));
    assert_eq!(result, Err(Error::ParseUnknownZone));
}

#[test]
fn a_date_outside_the_calendar_is_an_error_not_a_panic() {
    assert!(Moment::from_parsed(&parsed([2040, 13, 40, 0, 0, 0], "Etc/UTC")).is_err());
    assert!(Moment::from_parsed(&parsed([10_000, 1, 1, 0, 0, 0], "Etc/UTC")).is_err());
}

#[test]
fn every_directive_renders_for_a_valid_moment_without_panic() {
    let moment = Moment::from_parsed(&parsed([2040, 2, 29, 16, 5, 9], "America/New_York")).unwrap();
    let ctx = Context::fixed();
    let words = WordTable::english();
    for c in ('!'..='~').chain(['é', ' ']) {
        let _ = render(&format!("%{c}"), &moment, &ctx, &words);
    }
    assert_eq!(
        render("%Z %z %N", &moment, &ctx, &words),
        "EST -0500 -05:00:00"
    );
}

#[test]
fn a_moment_with_impossible_fields_renders_without_panic() {
    let moment = Moment {
        fields: [0, 0, 0, 99, 99, 99],
        utc: 0,
        utoff: 0,
        is_dst: false,
        abbreviation: String::new(),
        current_standard: None,
    };
    let ctx = Context::fixed();
    let words = WordTable::english();
    for c in ('!'..='~').chain(['é']) {
        let _ = render(&format!("%{c}%<A=3>%<B=1>"), &moment, &ctx, &words);
    }
}

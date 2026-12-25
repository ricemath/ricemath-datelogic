//! Zone conversion, working time and events through the public functions.

use ricemath_datelogic::business::Calendar;
use ricemath_datelogic::error::Error;
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::recurrence::Env;
use ricemath_datelogic::settings::{Context, RepeatRange};
use ricemath_datelogic::week::WeekRules;
use ricemath_datelogic::working::{self, Hours};
use ricemath_datelogic::zone::convert::{self, Failure, Place};
use ricemath_datelogic::zone::names::ZoneNames;
use ricemath_datelogic::zone::period::{parse_shown, shown};
use ricemath_datelogic::zone_events as events;

fn calendar(rows: &[(&str, &str)]) -> Calendar {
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
    let rows: Vec<(String, String)> = rows
        .iter()
        .map(|(d, n)| ((*d).to_owned(), (*n).to_owned()))
        .collect();
    Calendar::new(&rows, &Context::fixed(), &WordTable::english(), env)
}

#[test]
fn lord_howe_overlap_follows_the_daylight_choice() {
    let wall = parse_shown("2040-04-01 01:45:00").unwrap();
    let std = convert::convert_zones(wall, "Australia/Lord_Howe", "Etc/UTC", false).unwrap();
    let dst = convert::convert_zones(wall, "Australia/Lord_Howe", "Etc/UTC", true).unwrap();
    assert_eq!(shown(std.wall), "2040-03-31 15:15:00");
    assert_eq!(shown(dst.wall), "2040-03-31 14:45:00");
}

#[test]
fn conversion_failures_carry_the_protocol_codes() {
    let wall = parse_shown("2011-12-30 12:00:00").unwrap();
    let skipped = convert::convert_zones(wall, "Pacific/Apia", "Etc/UTC", false);
    assert_eq!(skipped.unwrap_err().code(), 4);
    let places = |a: &str, b: &str| {
        convert::convert_places(wall, &Place::Zone(a.into()), &Place::Zone(b.into()), false)
    };
    assert_eq!(
        places("Nope/Zone", "Etc/UTC").unwrap_err(),
        Failure::UnknownSource
    );
    assert_eq!(
        places("Etc/UTC", "Nope/Zone").unwrap_err(),
        Failure::UnknownTarget
    );
    assert_eq!(
        Error::from(Failure::InvalidTime),
        Error::ConvertInvalidInZone
    );
}

#[test]
fn a_far_offset_pair_and_odd_text_do_not_panic() {
    let names = ZoneNames::new();
    let wall = parse_shown("2040-03-10 12:00:00").unwrap();
    let got = convert::convert_text(wall, "+1400", "-1200", &names, "Etc/UTC");
    assert_eq!(got.map(shown).as_deref(), Some("2040-03-09 10:00:00"));
    for text in ["+99:99", "-", "💥", "\0", "+0000000"] {
        let _ = convert::convert_text(wall, text, "", &names, "Etc/UTC");
    }
}

#[test]
fn working_moves_return_typed_errors() {
    let c = calendar(&[("Mar 1", "A")]);
    let hours = Hours {
        start: 9 * 3600,
        end: 17 * 3600,
    };
    assert_eq!(
        working::step(&c, hours, [2040, 2, 30, 0, 0, 0], 1, false, true),
        Err(Error::ParseInvalidDate)
    );
    assert_eq!(
        working::step(&c, hours, [2040, 3, 5, 0, 0, 0], -3, true, true),
        Err(Error::SetInvalidArguments)
    );
    assert_eq!(
        working::nearest(&c, [2040, 3, 1, 10, 0, 0], false),
        Ok([2040, 2, 29, 10, 0, 0])
    );
}

#[test]
fn events_with_bad_definitions_are_skipped() {
    let rows = [
        ("", "x"),
        (";", "y"),
        ("Mar 1 ; 0 hours", "z"),
        ("Mar 1 ; 3 days", "ok"),
    ]
    .map(|(d, n)| (d.to_owned(), n.to_owned()));
    let list = events::load(&rows, &Context::fixed(), &WordTable::english());
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].end - list[0].start, 3 * 86_400);
}

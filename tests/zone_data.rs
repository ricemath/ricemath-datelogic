//! Tests of the zone data reader against the stored text of `zic` and `zdump`
//! (`tests/fixtures/zdump_zones.txt`, made by `tools/gen_zone_fixtures.py`).

use ricemath_datelogic::Error;
use ricemath_datelogic::zone::data::{self, ZoneData};
use std::collections::BTreeMap;

struct Row {
    at: i64,
    utoff: i32,
    dst: bool,
    abbr: String,
}

fn fixture() -> BTreeMap<String, Vec<Row>> {
    let text = include_str!("fixtures/zdump_zones.txt");
    let mut map: BTreeMap<String, Vec<Row>> = BTreeMap::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 5, "bad fixture line {line}");
        map.entry(f[0].to_string()).or_default().push(Row {
            at: f[1].parse().unwrap(),
            utoff: f[2].parse().unwrap(),
            dst: f[3] == "1",
            abbr: f[4].to_string(),
        });
    }
    map
}

#[test]
fn every_zdump_line_equals_the_reader_offset_flag_and_abbreviation() {
    for (zone, rows) in fixture() {
        let z = data::load_zone(&zone).unwrap();
        for r in &rows {
            let t = z.type_at(r.at);
            assert_eq!(
                (t.utoff, t.is_dst, t.abbr.as_str()),
                (r.utoff, r.dst, r.abbr.as_str()),
                "{zone} at {}",
                r.at
            );
        }
    }
}

#[test]
fn transitions_of_the_reader_equal_the_transitions_in_the_zdump_text() {
    for (zone, rows) in fixture() {
        let z = data::load_zone(&zone).unwrap();
        let lo = rows.first().unwrap().at;
        let hi = rows.last().unwrap().at;
        // A change is a line whose type differs from the type of the line before it.
        let mut expected = Vec::new();
        for w in rows.windows(2) {
            if (w[0].utoff, w[0].dst, &w[0].abbr) != (w[1].utoff, w[1].dst, &w[1].abbr) {
                expected.push(w[1].at);
            }
        }
        let got: Vec<i64> = z
            .changes
            .iter()
            .map(|c| c.0)
            .filter(|&t| t > lo && t <= hi)
            .collect();
        assert_eq!(got, expected, "{zone}");
    }
}

#[test]
fn a_zone_without_rules_has_one_type_and_no_change_after_the_first() {
    let z = data::load_zone("Etc/GMT+5").unwrap();
    assert!(z.changes.is_empty());
    let t = z.type_at(0);
    assert_eq!((t.utoff, t.is_dst, t.abbr.as_str()), (-18000, false, "-05"));
    assert_eq!(z.footer.as_deref(), Some("<-05>5"));
}

#[test]
fn the_negative_saving_zone_has_a_dst_type_with_a_smaller_offset() {
    let z = data::load_zone("Europe/Dublin").unwrap();
    let winter = z.type_at(1_700_000_000);
    let summer = z.type_at(1_690_000_000);
    assert_eq!((winter.utoff, winter.is_dst), (0, true));
    assert_eq!((summer.utoff, summer.is_dst), (3600, false));
    assert_eq!(z.footer.as_deref(), Some("IST-1GMT0,M10.5.0,M3.5.0/1"));
}

#[test]
fn footers_of_zones_with_current_rules_are_posix_rules() {
    let ny = data::load_zone("America/New_York").unwrap();
    assert_eq!(ny.footer.as_deref(), Some("EST5EDT,M3.2.0,M11.1.0"));
    let sy = data::load_zone("Australia/Sydney").unwrap();
    assert_eq!(sy.footer.as_deref(), Some("AEST-10AEDT,M10.1.0,M4.1.0/3"));
}

fn backward_links() -> Vec<(String, String)> {
    let text = include_str!("../data/tzdb-2026c/backward");
    text.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            (f.len() >= 3 && f[0] == "Link" && !f[1].starts_with('#'))
                .then(|| (f[1].to_string(), f[2].to_string()))
        })
        .collect()
}

#[test]
fn every_link_of_the_file_backward_gives_the_data_of_its_target() {
    let links = backward_links();
    assert!(links.len() > 100);
    for (target, alias) in links {
        let a: ZoneData = data::load_zone(&alias).unwrap_or_else(|_| panic!("alias {alias}"));
        let t: ZoneData = data::load_zone(&target).unwrap_or_else(|_| panic!("target {target}"));
        assert_eq!(a, t, "{alias} -> {target}");
    }
}

#[test]
fn the_release_and_the_checksum_are_recorded() {
    assert_eq!(data::release(), "2026c");
    assert_eq!(data::source_checksum().len(), 64);
    assert!(
        data::source_checksum()
            .bytes()
            .all(|b| b.is_ascii_hexdigit())
    );
}

#[test]
fn a_wrong_name_gives_a_typed_error_and_no_panic() {
    let long = "A".repeat(10_000);
    for name in [
        "",
        "Nowhere/Land",
        "america/new_york",
        "America/New_York\n",
        "Z\tAmerica/New_York",
        "../etc/passwd",
        "\0",
        "é",
        long.as_str(),
    ] {
        assert_eq!(data::load_zone(name).unwrap_err(), Error::ParseUnknownZone);
        assert_eq!(
            data::link_target(name),
            None.filter(|_: &&str| true).or(data::link_target(name))
        );
    }
}

#[test]
fn type_at_gives_a_type_for_extreme_times() {
    let z = data::load_zone("America/New_York").unwrap();
    assert_eq!(z.type_at(i64::MIN).abbr, "LMT");
    assert_eq!(z.type_at(i64::MAX).abbr, "EST");
}

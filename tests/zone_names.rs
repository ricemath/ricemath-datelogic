//! Tests of the zone-name service: typed answers for odd input, preferences and aliases.

use ricemath_datelogic::zone::names::{
    Arg, Item, Resolution, SetOutcome, ZoneNames, offset_of_numbers, parse_offset_text,
};

fn t(s: &str) -> Arg {
    Arg::Text(s.to_owned())
}

fn first(service: &ZoneNames, args: &[Arg]) -> ricemath_datelogic::Result<Option<String>> {
    service.resolve_first(args)
}

#[test]
fn offset_text_rejects_wrong_forms_without_panic() {
    for bad in [
        "",
        "+",
        "-",
        "5",
        "+5",
        "+05:",
        "+05:6",
        "+99:00",
        "+24:00",
        "+05:60",
        "+05:45:60",
        "05:45",
        "+0",
        "+05:45:00:00",
        "+é1:00",
        "+１２:00",
        "abc",
        "+05 45",
    ] {
        assert_eq!(parse_offset_text(bad), None, "{bad}");
    }
    assert_eq!(parse_offset_text("+05:45"), Some(20_700));
    assert_eq!(parse_offset_text("-0330"), Some(-12_600));
    assert_eq!(parse_offset_text("-05:50:36"), Some(-21_036));
}

#[test]
fn offset_numbers_reject_mixed_signs_and_large_values() {
    assert_eq!(offset_of_numbers(&[5, 45, 0]), Some(20_700));
    assert_eq!(offset_of_numbers(&[-5, -50, -36]), Some(-21_036));
    assert_eq!(offset_of_numbers(&[-5, 30, 0]), None);
    assert_eq!(offset_of_numbers(&[99, 0, 0]), None);
    assert_eq!(offset_of_numbers(&[i64::MAX, i64::MIN, 0]), None);
    assert_eq!(offset_of_numbers(&[1, 2]), None);
}

#[test]
fn malformed_requests_are_unrecognized_not_a_panic() {
    let s = ZoneNames::new();
    let odd: Vec<Vec<Arg>> = vec![
        vec![Arg::Null],
        vec![Arg::Other],
        vec![Arg::Numbers(vec![])],
        vec![Arg::Numbers(vec![i64::MAX; 6])],
        vec![Arg::Numbers(vec![2040, 13, 1, 0, 0, 0])],
        vec![t(&"x".repeat(10_000))],
        vec![t("America/Chicago"), t("Europe/London")],
    ];
    for args in odd {
        assert_eq!(s.resolve_all(&args), Resolution::Unrecognized, "{args:?}");
    }
}

#[test]
fn no_criteria_select_the_configured_zone() {
    let s = ZoneNames::new();
    assert_eq!(first(&s, &[]), Ok(Some("Etc/UTC".to_owned())));
}

#[test]
fn preference_errors_have_codes_and_items() {
    let mut s = ZoneNames::new();
    assert_eq!(
        s.set_abbreviation_preference(&[]),
        SetOutcome::Rejected {
            code: 1,
            reason: "unknown abbreviation",
            item: Item::None
        }
    );
    assert_eq!(
        s.set_abbreviation_preference(&[t("EDT"), Arg::Null]),
        SetOutcome::Rejected {
            code: 2,
            reason: "unknown zone",
            item: Item::Null
        }
    );
    assert_eq!(
        s.set_offset_preference(&[Arg::Other, t("America/Chicago")]),
        SetOutcome::Rejected {
            code: 9,
            reason: "invalid offset",
            item: Item::None
        }
    );
    assert_eq!(
        s.set_offset_preference(&[]),
        SetOutcome::Rejected {
            code: 9,
            reason: "invalid offset",
            item: Item::None
        }
    );
}

#[test]
fn a_rejected_preference_changes_nothing() {
    let mut s = ZoneNames::new();
    let before = s.resolve_all(&[t("EDT")]);
    let _ = s.set_abbreviation_preference(&[t("EDT"), t("America/Toronto"), t("Asia/Tokyo")]);
    assert_eq!(s.resolve_all(&[t("EDT")]), before);
}

#[test]
fn aliases_are_snapshots_and_reset_works() {
    let mut s = ZoneNames::new();
    assert!(s.define_alias(&[t("a"), t("America/Chicago")]));
    assert!(s.define_alias(&[t("b"), t("a")]));
    assert!(s.define_alias(&[t("a"), t("Europe/London")]));
    assert_eq!(first(&s, &[t("B")]), Ok(Some("America/Chicago".to_owned())));
    assert!(!s.define_alias(&[t("c")]));
    assert!(!s.define_alias(&[Arg::Null, t("Europe/London")]));
    assert!(s.define_alias(&[t("RESET")]));
    assert_eq!(
        first(&s, &[t("b")]),
        Err(ricemath_datelogic::Error::ParseUnrecognized)
    );
}

#[test]
fn a_civil_date_in_a_gap_matches_no_period() {
    let s = ZoneNames::new();
    let gap = Arg::Numbers(vec![2040, 3, 11, 2, 30, 0]);
    assert_eq!(first(&s, &[gap, t("America/Chicago")]), Ok(None));
}

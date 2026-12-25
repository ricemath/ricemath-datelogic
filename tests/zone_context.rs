//! Tests of the zone settings and the discovery of the local zone.

use ricemath_datelogic::Error;
use ricemath_datelogic::zone::context::{UNIVERSAL_ZONE, ZoneContext};

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn forced_date_in_zone_selects_zone_and_offset() {
    let mut z = ZoneContext::new();
    z.set_date_setting("FixedClock", "2040-07-01-12:00:00,America/Chicago")
        .unwrap();
    assert_eq!(
        z.read_current_instant("%Y-%m-%d %H:%M:%S %Z %z"),
        "2040-07-01 12:00:00 CDT -0500"
    );
    assert_eq!(z.current_zone(false).as_deref(), Some("America/Chicago"));
}

#[test]
fn bad_settings_give_typed_errors_and_change_nothing() {
    let mut z = ZoneContext::new();
    let before = z.read_current_instant("%Y-%m-%d %H:%M:%S");
    assert_eq!(
        z.set_date_setting("FixedClock", "2040-07-01-12:00:00,No/Such_Zone"),
        Err(Error::ParseUnknownZone)
    );
    assert_eq!(
        z.set_date_setting("FixedClock", "yesterday"),
        Err(Error::ParseInvalidDate)
    );
    assert_eq!(
        z.set_date_setting("FixedClock", "2040-03-11-02:30:00,America/Chicago"),
        Err(Error::ParseInvalidDate)
    );
    assert_eq!(
        z.set_date_setting("FixedClock", "2040-13-45-99:00:00"),
        Err(Error::ParseInvalidDate)
    );
    assert_eq!(
        z.set_date_setting("Bogus", "x"),
        Err(Error::ParseUnrecognized)
    );
    assert_eq!(z.read_current_instant("%Y-%m-%d %H:%M:%S"), before);
}

#[test]
fn odd_texts_do_not_panic() {
    let mut z = ZoneContext::new();
    for text in [
        "",
        ",",
        ",,",
        "é",
        "2040070112:00:0é",
        "now,now",
        "std,std",
        "%",
    ] {
        let _ = z.set_date_setting("FixedClock", text);
        let _ = z.set_date_setting("TZ", text);
        let _ = z.read_current_instant(text);
    }
}

#[test]
fn refused_method_lists_give_no_result() {
    let mut z = ZoneContext::new();
    for list in [
        &["bogus"][..],
        &["env"],
        &["env", "kind", "X"],
        &["tzdata", "a"],
        &["cmdfield", "true", "x"],
    ] {
        assert_eq!(
            z.set_discovery_methods(&words(list)),
            Err(Error::ParseUnrecognized)
        );
        assert_eq!(z.current_zone(true), None);
    }
}

#[test]
fn environment_zone_and_universal_fallback() {
    let mut z = ZoneContext::new();
    z.set_environment("Z1", ":Europe/Paris");
    z.set_discovery_methods(&words(&["env", "zone", "NONE", "env", "zone", "Z1"]))
        .unwrap();
    assert_eq!(z.current_zone(true).as_deref(), Some("Europe/Paris"));
    z.set_discovery_methods(&[]).unwrap();
    assert_eq!(z.current_zone(true).as_deref(), Some(UNIVERSAL_ZONE));
}

//! Tests of `parse_offset_datetime`: typed errors for bad input, and no panic.

use ricemath_datelogic::Error;
use ricemath_datelogic::offset_text::parse_offset_datetime;
use ricemath_datelogic::zone::names::ZoneNames;

fn read(text: &str) -> Result<String, Error> {
    parse_offset_datetime(text, &ZoneNames::new()).map(|p| p.formatted())
}

#[test]
fn numeric_offset_keeps_civil_fields_and_gives_utc() {
    let p = parse_offset_datetime("2040-02-29 12:34:56 +0545", &ZoneNames::new()).unwrap();
    assert_eq!(p.fields, [2040, 2, 29, 12, 34, 56]);
    assert_eq!(p.utc_fields, [2040, 2, 29, 6, 49, 56]);
    assert_eq!(p.offset_text(), "+05:45:00");
}

#[test]
fn bad_forms_give_typed_errors() {
    assert_eq!(read(""), Err(Error::ParseUnrecognized));
    assert_eq!(read("2040-02-29"), Err(Error::ParseUnrecognized));
    assert_eq!(
        read("2040-02-30 12:00:00 +01"),
        Err(Error::ParseInvalidDate)
    );
    assert_eq!(
        read("2040-02-29 25:00:00 +01"),
        Err(Error::ParseInvalidDate)
    );
    assert_eq!(
        read("2040-02-29 12:00:00 +25:00"),
        Err(Error::ParseUnknownZone)
    );
    assert_eq!(
        read("2040-02-29 12:00:00 +00:00:30"),
        Err(Error::ParseUnknownZone)
    );
    assert_eq!(
        read("2040-02-29 12:00:00 No/Such_Zone"),
        Err(Error::ParseUnknownZone)
    );
    assert_eq!(
        read("2040-03-11 02:30:00 America/New_York"),
        Err(Error::ParseInvalidInZone)
    );
    assert_eq!(
        read("2040-02-29 12:00:00 +01 x y"),
        Err(Error::ParseUnrecognized)
    );
}

#[test]
fn odd_input_never_panics() {
    for text in [
        "\u{0}",
        "é é é",
        "0000-00-00 00:00:00 Z",
        "9999-12-31 23:59:59 -14",
        "-",
        "+ + +",
    ] {
        let _ = read(text);
    }
}

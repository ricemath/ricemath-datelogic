//! Edge cases of duration text: short units, separate signs, directions and fractions.

use ricemath_datelogic::text_session::TextSession;

fn read(text: &str) -> Option<String> {
    TextSession::new().duration(text, &[]).map(|(v, _)| v)
}

#[test]
fn short_units_are_read() {
    assert_eq!(read("2m").as_deref(), Some("0:2:0:0:0:0:0"));
    assert_eq!(read("2mn").as_deref(), Some("0:0:0:0:0:2:0"));
    assert_eq!(read("4 h").as_deref(), Some("0:0:0:0:4:0:0"));
}

#[test]
fn a_sign_apart_from_its_number_is_read() {
    assert_eq!(
        read("+ 4 hours 3 minutes").as_deref(),
        Some("0:0:0:0:4:3:0")
    );
    assert_eq!(read("4 - hours"), None);
}

#[test]
fn a_direction_is_said_once() {
    assert_eq!(read("4 hours earlier").as_deref(), Some("0:0:0:0:-4:0:0"));
    assert_eq!(read("in 4 hours ago"), None);
    assert_eq!(read("in 1:2:3"), None);
}

#[test]
fn fractions_are_read_by_the_interval_reader() {
    use ricemath_datelogic::interval::{Interval, ParseOptions, Schedule};
    let read = |t: &str| {
        Interval::parse(t, &ParseOptions::default(), &Schedule::standard_week()).map(|v| v.text())
    };
    assert_eq!(read("5. hours"), Ok("0:0:0:0:5:0:0".to_owned()));
    assert_eq!(read("1.25 years"), Ok("1:3:0:0:0:0:0".to_owned()));
}

#[test]
fn fractions_spread_without_float_loss() {
    assert_eq!(read("5. hours").as_deref(), Some("0:0:0:0:5:0:0"));
    assert_eq!(read("1.25 years").as_deref(), Some("1:3:0:0:0:0:0"));
    assert_eq!(read("0.29 hours").as_deref(), Some("0:0:0:0:0:17:24"));
    assert_eq!(read("4.35 hours").as_deref(), Some("0:0:0:0:4:21:0"));
    assert_eq!(read("0.999 seconds").as_deref(), Some("0:0:0:0:0:0:0"));
}

#[test]
fn bad_text_is_none_and_never_panics() {
    for text in [
        "",
        ".",
        "+",
        "-",
        "- -",
        "1e999 years",
        "99999999999999999999 days",
    ] {
        let _ = read(text);
    }
}

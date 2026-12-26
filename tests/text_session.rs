//! Tests of the text session: bad input gives a refusal, never a panic.

use ricemath_datelogic::text_session::{Read, TextSession};

#[test]
fn an_unknown_option_word_is_refused() {
    let session = TextSession::new();
    assert_eq!(
        session.read("2041-07-15", &["no-such-option"]),
        Read::Refused("failure")
    );
}

#[test]
fn empty_and_odd_texts_give_a_refusal() {
    let session = TextSession::new();
    for text in ["", " ", "%", "\u{0}", "Z", "99999999-99-99"] {
        assert!(
            matches!(session.read(text, &[]), Read::Refused(_)),
            "{text:?}"
        );
    }
}

#[test]
fn a_bad_pattern_or_duration_gives_no_value() {
    let mut session = TextSession::new();
    assert!(matches!(session.read_pattern("(", "x"), Read::Refused(_)));
    assert!(session.duration("not a duration", &[]).is_none());
    assert_eq!(session.duration_write("bad", &["%sv"]), vec![String::new()]);
    assert_eq!(session.write("bad", &["%Y"]), vec![String::new()]);
    assert!(matches!(session.kept_read("", &[]), Read::Refused(_)));
    assert_eq!(session.kept_value(), None);
}

#[test]
fn a_text_that_names_a_zone_is_written_in_that_zone() {
    let mut session = TextSession::new();
    let none = |_: &str| Err(ricemath_datelogic::config::FileError::Missing);
    assert!(session.set("FixedClock", "2040-02-28-10:20:30,Etc/UTC", &none));
    let written = session.write("2041-07-15 12:00:00 +05:30", &["%z"]);
    assert_eq!(written, vec!["+0530".to_owned()]);
}

#[test]
fn repeat_with_a_bad_phrase_or_limit_gives_no_dates_and_no_panic() {
    let session = TextSession::new();
    for (text, low, high) in [
        ("", "2041-01-01", "2041-01-05"),
        ("no such phrase", "2041-01-01", "2041-01-05"),
        ("every day", "x", "2041-01-05"),
        ("every day", "2041-01-01", "2041-13"),
    ] {
        assert!(
            session.repeat(text, low, low, high).is_none(),
            "{text:?} {low:?}"
        );
    }
}

#[test]
fn repeat_with_no_limit_and_range_none_lists_no_dates() {
    // Spec EC-RANGE-004: nothing bounds the search, so the answer is accepted and empty.
    let session = TextSession::new();
    assert_eq!(session.repeat("every day", "", "", ""), Some(Vec::new()));
}

#[test]
fn repeat_lists_the_dates_of_an_english_phrase() {
    let session = TextSession::new();
    let dates = session.repeat("every 3 days", "2041-10-28", "2041-10-28", "2041-11-05");
    assert_eq!(
        dates,
        Some(vec![
            "2041-10-28 00:00:00".to_owned(),
            "2041-10-31 00:00:00".to_owned(),
            "2041-11-03 00:00:00".to_owned(),
        ])
    );
}

#[test]
fn repeat_gives_none_for_bad_text_and_never_panics() {
    let session = TextSession::new();
    assert!(session.repeat("", "", "x", "y").is_none());
    assert!(
        session
            .repeat("tous les", "", "2041-10-30", "bad")
            .is_none()
    );
}

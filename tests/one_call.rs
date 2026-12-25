//! One-call functions: wrong forms give typed errors and never a panic.
use ricemath_datelogic::interval::{Mode, Schedule};
use ricemath_datelogic::one_call::{
    check_interval_mode, convert_named, date_mode, read_interval, read_interval_words,
};

#[test]
fn bad_interval_text_gives_an_error() {
    let s = Schedule::standard_week();
    for text in [
        "",
        "junk",
        "2 days junk",
        "\u{0}",
        "99999999999999999999 days",
    ] {
        assert!(read_interval(text, None, &s).is_err(), "{text:?}");
    }
}

#[test]
fn unknown_type_name_gives_an_error() {
    let s = Schedule::standard_week();
    let v = read_interval("1 day", None, &s).unwrap();
    assert!(convert_named(v, Some("bogus"), &s).is_err());
    assert!(read_interval("1 day", Some("exact"), &s).is_ok());
}

#[test]
fn word_list_without_interval_gives_an_error() {
    let s = Schedule::standard_week();
    assert!(read_interval_words(&[], &s).is_err());
    assert!(read_interval_words(&["please"], &s).is_err());
}

#[test]
fn bad_modes_give_errors() {
    assert!(date_mode(Some("9")).is_err());
    assert!(date_mode(Some("0,7")).is_err());
    assert!(check_interval_mode(Some("0"), &[Mode::Business]).is_err());
    assert!(check_interval_mode(Some("9"), &[Mode::Standard]).is_err());
}

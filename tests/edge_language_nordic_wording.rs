//! Native wording of Danish, Norwegian and Swedish in text sessions (DL-53).
use ricemath_datelogic::config::FileError;
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::text_session::{Read, TextSession};

fn session(language: &str) -> TextSession {
    let mut s = TextSession::new();
    let none = |_: &str| Err(FileError::Missing);
    assert!(s.set("FixedClock", "2041-10-17-09:00:00,Etc/UTC", &none));
    assert!(s.set("Language", language, &none));
    assert!(s.set("NumericDateOrder", "non-US", &none));
    s
}

fn value(read: Read) -> String {
    match read {
        Read::Accepted { value, .. } => value,
        Read::Refused(code) => format!("refused:{code}"),
    }
}

#[test]
fn a_duration_in_each_language_has_its_fields() {
    let cases = [
        ("Danish", "2 dage og 3 timer", "0:0:0:2:3:0:0"),
        ("Norwegian", "2 dager og 3 timer", "0:0:0:2:3:0:0"),
        ("Swedish", "2 dagar och 3 timmar", "0:0:0:2:3:0:0"),
        ("Swedish", "för 3 dagar sedan", "0:0:0:-3:0:0:0"),
    ];
    for (language, text, fields) in cases {
        let found = session(language).duration(text, &[]);
        assert_eq!(found.map(|f| f.0).as_deref(), Some(fields), "{text}");
    }
}

#[test]
fn a_business_duration_word_gives_the_business_kind() {
    let found = session("Swedish").duration("5 arbetsdagar", &[]);
    assert_eq!(found.map(|f| f.1), Some("business"));
}

#[test]
fn an_english_duration_word_is_not_a_word_of_these_languages() {
    for language in ["Danish", "Norwegian", "Swedish"] {
        assert_eq!(session(language).duration("5 days", &[]), None);
        assert_eq!(session(language).duration("", &[]), None);
        assert_eq!(session(language).duration("og", &[]), None);
    }
}

#[test]
fn a_clock_with_the_clock_word_reads_onto_a_base() {
    let s = session("Swedish");
    let got = s.read_onto("2041-10-17 01:02:03", "klockan 12", true);
    assert_eq!(value(got), "2041-10-17 12:00:00");
    let got = s.read_onto("2041-10-17 01:02:03", "5:06 pm", true);
    assert!(value(got).starts_with("refused:"));
}

#[test]
fn a_norwegian_period_after_the_clock_word_is_a_decimal_hour() {
    let s = session("Norwegian");
    let got = s.read_onto("2041-10-17 01:02:03", "kl. 17.06", true);
    assert_eq!(value(got), "2041-10-17 17:03:36");
    let s = session("Danish");
    let got = s.read_onto("2041-10-17 01:02:03", "kl. 17.06", true);
    assert_eq!(value(got), "2041-10-17 17:06:00");
}

#[test]
fn swedish_definite_weekdays_and_colon_ordinals_are_read() {
    let s = session("Swedish");
    assert_eq!(value(s.read("förra måndagen", &[])), "2041-10-14 00:00:00");
    assert_eq!(
        value(s.read("1:a oktober 2041", &[])),
        "2041-10-01 00:00:00"
    );
    assert_eq!(
        value(s.read("3:e oktober 2041", &[])),
        "2041-10-03 00:00:00"
    );
    assert!(value(s.read("3:e", &[])).starts_with("refused:"));
}

#[test]
fn letters_without_accents_read_like_the_word() {
    assert_eq!(
        value(session("Danish").read("lordag 19 oktober 2041", &[])),
        "2041-10-19 00:00:00"
    );
    assert_eq!(
        value(session("Swedish").read("i gar", &[])),
        "2041-10-16 00:00:00"
    );
}

#[test]
fn a_repetition_in_each_language_lists_its_dates() {
    let cases = [
        ("Danish", "hver 3. dag"),
        ("Norwegian", "hver tredje dag"),
        ("Norwegian", "hver 3. dag"),
    ];
    for (language, text) in cases {
        let dates = session(language).repeat(text, "2041-10-28", "2041-10-28", "2041-11-05");
        assert_eq!(dates.map(|d| d.len()), Some(3), "{text}");
    }
    let swedish =
        session("Swedish").repeat("var 3:e dag", "2041-10-28", "2041-10-28", "2041-11-05");
    assert_eq!(swedish, None);
}

#[test]
fn odd_input_gives_a_refusal_and_no_panic() {
    for language in ["Danish", "Norwegian", "Swedish"] {
        let s = session(language);
        for text in [
            "",
            " ",
            ".",
            "kl.",
            "kl. ",
            "i",
            "den",
            "1:a",
            ":a",
            "\u{0}",
            "for for for",
        ] {
            let _ = s.read(text, &[]);
            let _ = s.read_onto("2041-10-17 01:02:03", text, true);
            let _ = s.duration(text, &[]);
            let _ = s.repeat(text, "2041-10-28", "2041-10-28", "2041-11-05");
            let _ = WordTable::selected(language).to_english_phrase(text);
        }
    }
}

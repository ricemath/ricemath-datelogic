//! Holiday names read back by name: a rule gives the date of the named year (spec EC-HOL).
use ricemath_datelogic::config::FileError;
use ricemath_datelogic::text_session::{Read, TextSession};

fn session(file: &str) -> TextSession {
    let nf = |_: &str| Err(FileError::Missing);
    let mut s = TextSession::new();
    assert!(s.set("FixedClock", "2040-02-28-10:20:30,Etc/UTC", &nf));
    assert!(s.load(file, &nf));
    s
}

fn value(s: &TextSession, text: &str) -> Option<String> {
    match s.read(text, &[]) {
        Read::Accepted { value, .. } => Some(value),
        _ => None,
    }
}

#[test]
fn a_rule_holiday_gives_the_date_of_the_named_year() {
    let cases = [
        (
            "last Monday in May = Late May",
            "Late May 2041",
            "2041-05-27 00:00:00",
        ),
        (
            "1*0:0:0:0:0:0*EASTER = Spring Feast",
            "Spring Feast 2041",
            "2041-04-21 00:00:00",
        ),
        (
            "1*0:0:0:0:0:0*EASTER,BD2 = Good Day",
            "Good Day 2041",
            "2041-04-19 00:00:00",
        ),
        (
            "4th Thursday in November = Harvest",
            "Harvest 2041",
            "2041-11-28 00:00:00",
        ),
    ];
    for (line, text, want) in cases {
        let s = session(&format!("*Holidays\n{line}"));
        assert_eq!(value(&s, text).as_deref(), Some(want), "{line}");
    }
}

#[test]
fn a_holiday_name_is_case_sensitive_and_a_year_bound_day_stays_in_its_year() {
    let s = session("*Holidays\n1/2 = Sample Day\n2041-07-09 = Once");
    assert_eq!(value(&s, "sample day"), None);
    assert_eq!(value(&s, "SAMPLE DAY 2041"), None);
    assert_eq!(value(&s, "Once"), None);
    assert_eq!(
        value(&s, "Once 2041").as_deref(),
        Some("2041-07-09 00:00:00")
    );
}

#[test]
fn odd_holiday_text_never_panics() {
    let s = session("*Holidays\n1/2 = Sample Day");
    for text in [
        "Sample Day 0000",
        "Sample Day 99999",
        "",
        " Sample Day",
        "Sample Day  2041",
    ] {
        let _ = s.read(text, &[]);
    }
}

//! Tests of the settings store (`spec/PROTOCOL.md`, sections 1.4 and 1.5).

use ricemath_datelogic::Error;
use ricemath_datelogic::settings::{Clock, Context, Outcome, SETTING_NAMES, ShortYearRule};

#[test]
fn new_context_has_the_defaults_of_section_1_5() {
    let c = Context::new();
    let expect = [
        ("language", "English"),
        ("encoding", ""),
        ("numericdateorder", "US"),
        ("monthyearorder", ""),
        ("shortyearrule", "89"),
        ("omittedtime", "midnight"),
        ("periodtimeseparator", "0"),
        ("firstweekday", "1"),
        ("weekonerule", "jan4"),
        ("businessweekstart", "1"),
        ("businessweekend", "5"),
        ("businessdaystart", "08:00:00"),
        ("businessdayend", "17:00:00"),
        ("businessdayallhours", "0"),
        ("nearestpreferslater", "1"),
        ("repeatrange", "none"),
        ("repeatsearchlimit", "100"),
        ("serializedform", "0"),
        ("posixdirectives", "0"),
    ];
    for (n, v) in expect {
        assert_eq!(c.get(n).as_deref(), Ok(v), "{n}");
    }
    assert!(c.holidays().is_empty() && c.events().is_empty());
}

#[test]
fn fixed_context_and_restore_defaults() {
    let mut c = Context::fixed();
    assert_eq!(c.get("businessdaystart").as_deref(), Ok("09:00:00"));
    assert_eq!(c.zone(), Some("Etc/UTC"));
    assert!(matches!(c.clock(), Clock::Fixed(s) if s.fields == [2040, 2, 28, 10, 20, 30]));
    c.set("RestoreDefaults", "").unwrap();
    assert_eq!(c.get("businessdaystart").as_deref(), Ok("08:00:00"));
    assert_eq!(c, Context::new());
}

#[test]
fn names_ignore_case_and_values_store() {
    let mut c = Context::new();
    assert_eq!(c.set("FIRSTWEEKDAY", "7"), Ok(Outcome::Stored));
    assert_eq!(c.first_weekday(), 7);
    c.set("ShortYearRule", "C1900").unwrap();
    assert_eq!(c.short_year_rule(), ShortYearRule::StartYear(1900));
    assert_eq!(c.get("shortyearrule").as_deref(), Ok("C1900"));
    c.set("WeekOneRule", "dow3").unwrap();
    assert_eq!(c.get("weekonerule").as_deref(), Ok("dow3"));
    assert_eq!(c.set("JanuaryFirstRule", "1"), Ok(Outcome::Deprecated));
    assert_eq!(c.get("weekonerule").as_deref(), Ok("jan1"));
    assert_eq!(c.set("BusinessDayEnd", "24:00:00"), Ok(Outcome::Stored));
    assert_eq!(
        c.set("SettingsFile", "a.conf"),
        Ok(Outcome::FileRequested("a.conf".into()))
    );
}

#[test]
fn invalid_values_are_errors_and_keep_the_value() {
    let bad: &[(&str, &str)] = &[
        ("FirstWeekday", "0"),
        ("FirstWeekday", "8"),
        ("FirstWeekday", ""),
        ("FirstWeekday", "x"),
        ("ShortYearRule", "C1"),
        ("ShortYearRule", "-1"),
        ("OmittedTime", "noon"),
        ("PeriodTimeSeparator", "2"),
        ("WeekOneRule", "jan8"),
        ("WeekOneRule", "jan0"),
        ("WeekOneRule", "dow"),
        ("BusinessWeekStart", "9"),
        ("BusinessDayStart", "25:00"),
        ("BusinessDayStart", "24:01"),
        ("BusinessDayEnd", "10:60"),
        ("BusinessDayEnd", "abc"),
        ("RepeatRange", "decade"),
        ("RepeatSearchLimit", "-5"),
        ("RepeatSearchLimit", "99999999999999999999"),
        ("SerializedForm", "3"),
        ("MonthYearOrder", "middle"),
        ("FixedClock", "2040-02-30 10:00:00"),
        ("FixedClock", "2040-02-28 25:00:00"),
        ("FixedClock", "2040-02-28,dst,UTC,extra"),
        ("FixedClock", "2040-02-28,std,dst"),
        ("FixedClock", "garbage"),
        ("RunningClock", ""),
        ("TZ", ""),
        ("Language", ""),
    ];
    for (n, v) in bad {
        let mut c = Context::fixed();
        let before = c.clone();
        assert_eq!(c.set(n, v), Err(Error::SetInvalidArguments), "{n}={v:?}");
        assert_eq!(c, before, "{n}={v:?} changed the context");
    }
    let mut c = Context::new();
    assert_eq!(c.set("NoSuchSetting", "1"), Err(Error::SetUnknownOption));
    assert_eq!(c.get("NoSuchSetting"), Err(Error::SetUnknownOption));
    assert_eq!(c, Context::new());
}

#[test]
fn clocks_parse() {
    let mut c = Context::new();
    c.set("FixedClock", "2040-02-29 01:02:03,dstonly,Europe/Paris")
        .unwrap();
    match c.clock() {
        Clock::Fixed(s) => {
            assert_eq!(s.fields, [2040, 2, 29, 1, 2, 3]);
            assert_eq!(s.zone.as_deref(), Some("Europe/Paris"));
        }
        other => panic!("{other:?}"),
    }
    c.set("RunningClock", "now,Asia/Tokyo").unwrap();
    assert_eq!(c.clock(), &Clock::RunningNow("Asia/Tokyo".into()));
    c.set("RunningClock", "Asia/Tokyo,UTC").unwrap();
    assert_eq!(
        c.clock(),
        &Clock::RunningZones("Asia/Tokyo".into(), "UTC".into())
    );
    c.set("RunningClock", "2041-01-01").unwrap();
    assert!(matches!(c.clock(), Clock::Running(_)));
}

#[test]
fn copy_is_independent_in_both_directions() {
    let mut original = Context::fixed();
    original.add_holiday("2040-12-25", "Christmas");
    let mut copy = original.clone();
    copy.set("NumericDateOrder", "other").unwrap();
    copy.set("ClearHolidays", "").unwrap();
    assert_eq!(original.get("numericdateorder").as_deref(), Ok("US"));
    assert_eq!(original.holidays().len(), 1);
    assert_eq!(copy.get("numericdateorder").as_deref(), Ok("other"));
    original.set("FirstWeekday", "3").unwrap();
    assert_eq!(copy.first_weekday(), 1);
}

#[test]
fn no_panic_on_odd_input() {
    let mut c = Context::new();
    let odd = [
        "",
        " ",
        "\0",
        "é,é",
        ",,,",
        "2040-",
        "99999999999",
        "C",
        "C12345",
        ":::",
    ];
    for n in SETTING_NAMES.iter().copied().chain(["", "é", "\0"]) {
        for v in odd {
            let _ = c.set(n, v);
            let _ = c.get(n);
        }
    }
}

#[test]
fn fixed_clock_24_00_00_is_the_next_midnight_and_other_hour_24_is_refused() {
    let mut c = Context::new();
    assert!(c.set("FixedClock", "2041-10-17-24:00:00").is_ok());
    assert!(c.set("FixedClock", "2041-10-17-24:00:01").is_err());
    assert!(c.set("FixedClock", "9999-12-31-24:00:00").is_err());
}

#[test]
fn fixed_clock_24_00_00_in_a_zone_does_not_panic() {
    let mut zones = ricemath_datelogic::zone::context::ZoneContext::default();
    let _ = zones.set_date_setting("FixedClock", "2041-12-31-24:00:00,Etc/UTC");
    let _ = zones.set_date_setting("FixedClock", "9999-12-31-24:00:00,Etc/UTC");
}

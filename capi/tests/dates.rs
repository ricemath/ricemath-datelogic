//! Part 3b: the date value handle and the business calendar handle give the result of the Rust
//! call, and a bad input gives a status.
use ricemath_datelogic::{
    business::Calendar, date_set::DateValue, language::WordTable, recurrence::Env,
    settings::Context,
};
use ricemath_datelogic_capi::*;
use std::ptr::{null, null_mut};

type DT = rm_datelogic_datetime;

fn dt(y: i64, m: i32, d: i32, h: i32, mi: i32, s: i32) -> DT {
    DT {
        year: y,
        month: m,
        day: d,
        hour: h,
        minute: mi,
        second: s,
        ..Default::default()
    }
}

fn key(v: &DT) -> [i64; 6] {
    [
        v.year,
        v.month.into(),
        v.day.into(),
        v.hour.into(),
        v.minute.into(),
        v.second.into(),
    ]
}

fn t(s: &str) -> (*const u8, usize) {
    (s.as_ptr(), s.len())
}

fn text<F: Fn(*mut u8, usize, *mut usize, *mut rm_datelogic_detail) -> i32>(f: F) -> String {
    let mut buf = [0u8; 1024];
    let (mut n, mut d) = (0usize, rm_datelogic_detail::default());
    assert_eq!(f(buf.as_mut_ptr(), buf.len(), &mut n, &mut d), 0);
    String::from_utf8(buf[..n].to_vec()).unwrap()
}

#[test]
fn date_value_equals_rust() {
    let mut d = rm_datelogic_detail::default();
    let mut h: *mut rm_datelogic_datevalue = null_mut();
    let f = dt(2024, 3, 10, 12, 30, 15);
    let rust = DateValue::from_civil("America/New_York", key(&f), false).unwrap();
    unsafe {
        let (z, zn) = t("America/New_York");
        assert_eq!(
            rm_datelogic_date_set_datevalue_from_civil(z, zn, &f, 0, &mut h, &mut d),
            0
        );
        let mut o = DT::default();
        assert_eq!(rm_datelogic_date_set_datevalue_fields(h, &mut o, &mut d), 0);
        assert_eq!(key(&o), rust.fields());
        assert_eq!(
            rm_datelogic_date_set_datevalue_utc_fields(h, &mut o, &mut d),
            0
        );
        assert_eq!(key(&o), rust.utc_fields());
        let mut e = 0i64;
        assert_eq!(
            rm_datelogic_date_set_datevalue_epoch_seconds(h, &mut e, &mut d),
            0
        );
        assert_eq!(e, rust.epoch_seconds());
        assert_eq!(
            text(|b, c, n, d| rm_datelogic_date_set_datevalue_zone(h, b, c, n, d)),
            rust.zone()
        );
        assert_eq!(
            text(|b, c, n, d| rm_datelogic_date_set_datevalue_compact(h, b, c, n, d)),
            rust.compact()
        );
        let (tz, tn) = t("Asia/Tokyo");
        assert_eq!(
            rm_datelogic_date_set_datevalue_fields_in(h, tz, tn, &mut o, &mut d),
            0
        );
        assert_eq!(key(&o), rust.fields_in("Asia/Tokyo").unwrap());
        let mut h2: *mut rm_datelogic_datevalue = null_mut();
        assert_eq!(
            rm_datelogic_date_set_datevalue_in_zone(h, tz, tn, &mut h2, &mut d),
            0
        );
        assert_eq!(
            text(|b, c, n, d| rm_datelogic_date_set_datevalue_compact(h2, b, c, n, d)),
            rust.in_zone("Asia/Tokyo").unwrap().compact()
        );
        assert_eq!(rm_datelogic_date_set_datevalue_free(h2, &mut d), 0);
        let (fp, fnn) = t("m");
        let mut h3: *mut rm_datelogic_datevalue = null_mut();
        assert_eq!(
            rm_datelogic_date_set_datevalue_with_field(h, fp, fnn, 5, 0, 0, &mut h3, &mut d),
            0
        );
        assert_eq!(
            text(|b, c, n, d| rm_datelogic_date_set_datevalue_compact(h3, b, c, n, d)),
            rust.with_field("m", 5, None).unwrap().compact()
        );
        assert_eq!(rm_datelogic_date_set_datevalue_free(h3, &mut d), 0);
        let mut h4: *mut rm_datelogic_datevalue = null_mut();
        assert_eq!(
            rm_datelogic_date_set_datevalue_with_field_text(h, fp, fnn, 5, 1, 1, &mut h4, &mut d),
            0
        );
        assert_eq!(
            text(|b, c, n, d| rm_datelogic_date_set_datevalue_compact(h4, b, c, n, d)),
            rust.with_field_text("m", 5, Some(1)).unwrap().compact()
        );
        assert_eq!(rm_datelogic_date_set_datevalue_free(h4, &mut d), 0);
        let (up, un) = t("century");
        let mut h6: *mut rm_datelogic_datevalue = null_mut();
        assert_eq!(
            rm_datelogic_date_set_datevalue_with_field(h, up, un, 5, 0, 0, &mut h6, &mut d),
            4
        );
        assert_eq!(
            rm_datelogic_date_set_datevalue_with_field_text(h, up, un, 5, 0, 0, &mut h6, &mut d),
            4
        );
        assert!(h6.is_null());
        // from_utc
        let mut h5: *mut rm_datelogic_datevalue = null_mut();
        assert_eq!(
            rm_datelogic_date_set_datevalue_from_utc(z, zn, 1_700_000_000, &mut h5, &mut d),
            0
        );
        assert_eq!(
            rm_datelogic_date_set_datevalue_fields(h5, &mut o, &mut d),
            0
        );
        assert_eq!(
            key(&o),
            DateValue::from_utc("America/New_York", 1_700_000_000)
                .unwrap()
                .fields()
        );
        assert_eq!(rm_datelogic_date_set_datevalue_free(h5, &mut d), 0);
        assert_eq!(rm_datelogic_date_set_datevalue_free(h, &mut d), 0);
    }
}

#[test]
fn date_value_bad_input() {
    let mut d = rm_datelogic_detail::default();
    let mut h: *mut rm_datelogic_datevalue = null_mut();
    let f = dt(2024, 2, 30, 0, 0, 0);
    let ok = dt(2024, 2, 20, 0, 0, 0);
    let mut o = DT::default();
    let (mut e, mut n) = (0i64, 0usize);
    unsafe {
        let (z, zn) = t("UTC");
        // a date that does not exist: a typed error
        assert_eq!(
            rm_datelogic_date_set_datevalue_from_civil(z, zn, &f, 0, &mut h, &mut d),
            4
        );
        assert!(h.is_null());
        let (bz, bn) = t("Nowhere/Zone");
        assert_ne!(
            rm_datelogic_date_set_datevalue_from_civil(bz, bn, &ok, 0, &mut h, &mut d),
            0
        );
        assert_eq!(
            rm_datelogic_date_set_datevalue_from_civil(null(), 1, &ok, 0, &mut h, &mut d),
            1
        );
        assert_eq!(
            rm_datelogic_date_set_datevalue_from_civil(z, zn, null(), 0, &mut h, &mut d),
            1
        );
        assert_eq!(
            rm_datelogic_date_set_datevalue_from_civil(z, zn, &ok, 0, null_mut(), &mut d),
            1
        );
        assert_eq!(
            rm_datelogic_date_set_datevalue_from_utc(z, zn, 0, null_mut(), &mut d),
            1
        );
        assert_eq!(
            rm_datelogic_date_set_datevalue_fields(null(), &mut o, &mut d),
            1
        );
        assert_eq!(
            rm_datelogic_date_set_datevalue_epoch_seconds(null(), &mut e, &mut d),
            1
        );
        assert_eq!(
            rm_datelogic_date_set_datevalue_compact(null(), null_mut(), 0, &mut n, &mut d),
            1
        );
        assert_eq!(rm_datelogic_date_set_datevalue_free(null_mut(), &mut d), 1);
        assert_eq!(
            rm_datelogic_date_set_datevalue_zone(null(), null_mut(), 0, &mut n, &mut d),
            1
        );
        assert_eq!(
            rm_datelogic_date_set_datevalue_from_utc(z, zn, 0, &mut h, null_mut()),
            1
        );
    }
}

fn settings() -> (*mut rm_datelogic_settings, Context) {
    let mut d = rm_datelogic_detail::default();
    let mut h: *mut rm_datelogic_settings = null_mut();
    let mut c = Context::fixed();
    unsafe {
        assert_eq!(rm_datelogic_settings_context_new(&mut h, &mut d), 0);
        let ((a, an), (b, bn)) = (t("2040-03-01"), t("Test day"));
        assert_eq!(
            rm_datelogic_settings_context_add_holiday(h, a, an, b, bn, &mut d),
            0
        );
    }
    c.add_holiday("2040-03-01", "Test day");
    (h, c)
}

fn rust_calendar(c: &Context, now: [i64; 6]) -> Calendar {
    let words = WordTable::selected(&c.get("language").unwrap_or_default());
    Calendar::new(c.holidays(), c, &words, rust_env(c, now))
}

fn rust_env(c: &Context, now: [i64; 6]) -> Env {
    use ricemath_datelogic::settings::RepeatRange;
    use ricemath_datelogic::week::{WeekOneRule, WeekRules};
    let rule = WeekOneRule::parse(&c.get("weekonerule").unwrap_or_default())
        .unwrap_or(WeekOneRule::January(4));
    let rules = WeekRules::new(c.first_weekday().into(), rule).unwrap_or_default();
    let range = match c.get("repeatrange").unwrap_or_default().as_str() {
        "year" => RepeatRange::Year,
        "month" => RepeatRange::Month,
        "week" => RepeatRange::Week,
        "day" => RepeatRange::Day,
        "all" => RepeatRange::All,
        _ => RepeatRange::None,
    };
    Env {
        rules,
        now,
        range,
        zone: c.zone().map(str::to_owned),
        work_week: [false; 7],
        tomorrow_first: c.nearest_prefers_later(),
        holidays: None,
        search_limit: 100,
    }
}

#[test]
fn business_calendar_equals_rust() {
    let mut d = rm_datelogic_detail::default();
    let (s, c) = settings();
    let now = dt(2040, 1, 1, 0, 0, 0);
    let rust = rust_calendar(&c, key(&now));
    let mut h: *mut rm_datelogic_business_calendar = null_mut();
    unsafe {
        assert_eq!(
            rm_datelogic_business_calendar_new(s, &now, &mut h, &mut d),
            0
        );
        let (mut a, mut b) = (0i64, 0i64);
        assert_eq!(
            rm_datelogic_business_calendar_hours(h, &mut a, &mut b, &mut d),
            0
        );
        assert_eq!((a, b), rust.hours());
        assert_eq!(rm_datelogic_business_calendar_len(h, &mut a, &mut d), 0);
        assert_eq!(a, rust.len() as i64);
        let mut flag = 7i32;
        assert_eq!(
            rm_datelogic_business_calendar_is_empty(h, &mut flag, &mut d),
            0
        );
        assert_eq!(flag, i32::from(rust.is_empty()));
        let listed = text(|b, c, n, d| rm_datelogic_business_calendar_list(h, 2040, b, c, n, d));
        let mut expect = String::new();
        for day in rust.list(2040).unwrap() {
            expect += &format!("{:04}-{:02}-{:02}", day.date[0], day.date[1], day.date[2]);
            for l in &day.labels {
                expect += &format!("\t{l}");
            }
            expect += "\n";
        }
        assert_eq!(listed, expect);
        assert!(listed.contains("Test day"));
        let day = dt(2040, 3, 1, 10, 0, 0);
        assert_eq!(
            text(|b, c, n, d| rm_datelogic_business_calendar_labels_on(h, &day, b, c, n, d)),
            "Test day\n"
        );
        assert_eq!(
            rm_datelogic_business_calendar_is_working_day(h, &day, &mut flag, &mut d),
            0
        );
        assert_eq!(flag, i32::from(rust.is_working_day([2040, 3, 1])));
        for check in [0, 1] {
            assert_eq!(
                rm_datelogic_business_calendar_is_working_moment(h, &day, check, &mut flag, &mut d),
                0
            );
            assert_eq!(
                flag,
                i32::from(rust.is_working_moment(key(&day), check != 0).unwrap())
            );
        }
        let mut o = DT::default();
        assert_eq!(
            rm_datelogic_business_calendar_next(h, &day, 2, 1, &mut o, &mut d),
            0
        );
        assert_eq!(key(&o), rust.next(key(&day), 2, true).unwrap());
        assert_eq!(
            rm_datelogic_business_calendar_previous(h, &day, 1, 0, &mut o, &mut d),
            0
        );
        assert_eq!(key(&o), rust.previous(key(&day), 1, false).unwrap());
        for (code, later) in [(-1, None), (0, Some(false)), (1, Some(true))] {
            assert_eq!(
                rm_datelogic_business_calendar_nearest(h, &day, code, &mut o, &mut d),
                0
            );
            assert_eq!(key(&o), rust.nearest(key(&day), later).unwrap());
        }
        assert_eq!(rm_datelogic_business_calendar_free(h, &mut d), 0);
        assert_eq!(rm_datelogic_settings_context_free(s, &mut d), 0);
    }
}

#[test]
fn business_calendar_bad_input() {
    let mut d = rm_datelogic_detail::default();
    let (s, _) = settings();
    let now = dt(2040, 1, 1, 0, 0, 0);
    let bad = dt(2040, 2, 31, 0, 0, 0);
    let mut h: *mut rm_datelogic_business_calendar = null_mut();
    let (mut a, mut b) = (0i64, 0i64);
    let (mut flag, mut n) = (0i32, 0usize);
    let mut o = DT::default();
    unsafe {
        assert_eq!(
            rm_datelogic_business_calendar_new(null(), &now, &mut h, &mut d),
            1
        );
        assert_eq!(
            rm_datelogic_business_calendar_new(s, null(), &mut h, &mut d),
            1
        );
        assert_eq!(
            rm_datelogic_business_calendar_new(s, &now, null_mut(), &mut d),
            1
        );
        assert_eq!(
            rm_datelogic_business_calendar_new(s, &bad, &mut h, &mut d),
            4
        );
        assert!(h.is_null());
        assert_eq!(
            rm_datelogic_business_calendar_new(s, &now, &mut h, &mut d),
            0
        );
        assert_eq!(
            rm_datelogic_business_calendar_hours(null(), &mut a, &mut b, &mut d),
            1
        );
        assert_eq!(
            rm_datelogic_business_calendar_hours(h, null_mut(), &mut b, &mut d),
            1
        );
        assert_eq!(
            rm_datelogic_business_calendar_len(null(), &mut a, &mut d),
            1
        );
        assert_eq!(
            rm_datelogic_business_calendar_is_empty(h, null_mut(), &mut d),
            1
        );
        assert_eq!(
            rm_datelogic_business_calendar_list(h, 2040, null_mut(), 0, &mut n, &mut d),
            1
        );
        let mut tiny = [0u8; 2];
        assert_eq!(
            rm_datelogic_business_calendar_list(h, 2040, tiny.as_mut_ptr(), 2, &mut n, &mut d),
            RM_DATELOGIC_BUFFER_TOO_SMALL
        );
        assert!(n > 2);
        assert_eq!(
            rm_datelogic_business_calendar_labels_on(
                h,
                null(),
                tiny.as_mut_ptr(),
                2,
                &mut n,
                &mut d
            ),
            1
        );
        assert_eq!(
            rm_datelogic_business_calendar_is_working_day(h, &now, null_mut(), &mut d),
            1
        );
        assert_ne!(
            rm_datelogic_business_calendar_is_working_moment(h, &bad, 1, &mut flag, &mut d),
            0
        );
        assert_ne!(
            rm_datelogic_business_calendar_next(h, &bad, 1, 1, &mut o, &mut d),
            0
        );
        assert_eq!(
            rm_datelogic_business_calendar_previous(h, &now, 1, 1, null_mut(), &mut d),
            1
        );
        assert_eq!(
            rm_datelogic_business_calendar_nearest(null(), &now, 0, &mut o, &mut d),
            1
        );
        assert_eq!(rm_datelogic_business_calendar_free(null_mut(), &mut d), 1);
        assert_eq!(rm_datelogic_business_calendar_free(h, &mut d), 0);
        assert_eq!(rm_datelogic_settings_context_free(s, &mut d), 0);
    }
}

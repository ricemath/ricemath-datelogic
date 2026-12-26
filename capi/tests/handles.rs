//! The settings handle and the recurrence handle through the C functions.
use ricemath_datelogic_capi::*;
use std::ptr::{null, null_mut};

type S = *mut rm_datelogic_settings;
type R = *mut rm_datelogic_recurrence;

fn dt(year: i64, month: i32, day: i32) -> rm_datelogic_datetime {
    rm_datelogic_datetime {
        year,
        month,
        day,
        ..Default::default()
    }
}

fn key(v: &rm_datelogic_datetime) -> [i64; 6] {
    [
        v.year,
        v.month.into(),
        v.day.into(),
        v.hour.into(),
        v.minute.into(),
        v.second.into(),
    ]
}

fn settings() -> (S, rm_datelogic_detail) {
    let mut d = rm_datelogic_detail::default();
    let mut h: S = null_mut();
    assert_eq!(
        unsafe { rm_datelogic_settings_context_new(&mut h, &mut d) },
        0
    );
    let t = |s: &str| (s.as_ptr(), s.len());
    unsafe {
        let (p, n) = t("French");
        assert_eq!(rm_datelogic_settings_set_language(h, p, n, &mut d), 0);
        assert_eq!(rm_datelogic_settings_set_date_order(h, 0, &mut d), 0);
        let ((a, an), (b, bn)) = (t("2040-03-01"), t("Test day"));
        assert_eq!(
            rm_datelogic_settings_context_add_holiday(h, a, an, b, bn, &mut d),
            0
        );
        assert_eq!(
            rm_datelogic_settings_set_working_day(h, 8 * 3600, 16 * 3600, &mut d),
            0
        );
    }
    (h, d)
}

fn rust_context() -> ricemath_datelogic::settings::Context {
    let mut c = ricemath_datelogic::settings::Context::fixed();
    c.set("language", "French").unwrap();
    c.set("numericdateorder", "other").unwrap();
    c.add_holiday("2040-03-01", "Test day");
    c.set("businessdaystart", "08:00:00").unwrap();
    c.set("businessdayend", "16:00:00").unwrap();
    c
}

fn words(c: &ricemath_datelogic::settings::Context) -> ricemath_datelogic::language::WordTable {
    ricemath_datelogic::language::WordTable::selected(&c.get("language").unwrap())
}

fn parse(h: S, text: &str, today: &rm_datelogic_datetime) -> (i32, rm_datelogic_datetime) {
    let (mut o, mut d) = (
        rm_datelogic_datetime::default(),
        rm_datelogic_detail::default(),
    );
    let s = unsafe {
        rm_datelogic_parse_parse_date_text(h, text.as_ptr(), text.len(), today, &mut o, &mut d)
    };
    (s, o)
}

#[test]
fn settings_parse_format_and_business_days_equal_the_rust_result() {
    let (h, mut d) = settings();
    let ctx = rust_context();
    let today = dt(2040, 2, 28);
    let (s, o) = parse(h, "15/03/2040", &today);
    let want =
        ricemath_datelogic::parse::parse_date_text("15/03/2040", [2040, 2, 28], &ctx, &words(&ctx))
            .unwrap();
    assert_eq!(s, 0);
    assert_eq!(key(&o)[..3], want.date);
    // format
    let mut buf = [0u8; 64];
    let mut needed = 0usize;
    let v = dt(2040, 3, 15);
    let st = unsafe {
        rm_datelogic_format_render(
            h,
            &v,
            "%A %d %B %Y".as_ptr(),
            11,
            buf.as_mut_ptr(),
            64,
            &mut needed,
            &mut d,
        )
    };
    let moment = ricemath_datelogic::format::Moment {
        fields: key(&v),
        utc: 2_219_788_800,
        utoff: 0,
        is_dst: false,
        abbreviation: "UTC".into(),
        current_standard: None,
    };
    let _ = moment.utc;
    let moment = ricemath_datelogic::format::Moment {
        utc: ricemath_datelogic::calendar::epoch_seconds(2040, 3, 15, 0, 0, 0).unwrap(),
        ..moment
    };
    let text = ricemath_datelogic::format::render("%A %d %B %Y", &moment, &ctx, &words(&ctx));
    assert_eq!(st, 0);
    assert_eq!(std::str::from_utf8(&buf[..needed]).unwrap(), text);
    assert!(text.contains("mars"));
    // business days: 2040-02-29 + 2 working days skips the holiday and the weekend
    let start = dt(2040, 2, 29);
    let mut out = rm_datelogic_datetime::default();
    assert_eq!(
        unsafe { rm_datelogic_working_step(h, &start, 2, 0, &mut out, &mut d) },
        0
    );
    let mut cal_words = words(&ctx);
    let _ = &mut cal_words;
    let env = {
        let rules = ricemath_datelogic::week::WeekRules::new(
            ctx.first_weekday().into(),
            ricemath_datelogic::week::WeekOneRule::parse(&ctx.get("weekonerule").unwrap()).unwrap(),
        )
        .unwrap();
        let (a, b) = ctx.business_week();
        let mut w = [false; 7];
        for x in a..=b {
            w[usize::from(x) - 1] = true;
        }
        ricemath_datelogic::recurrence::Env {
            rules,
            now: key(&start),
            range: ricemath_datelogic::settings::RepeatRange::None,
            zone: ctx.zone().map(str::to_owned),
            work_week: w,
            tomorrow_first: ctx.nearest_prefers_later(),
            holidays: None,
            search_limit: 100,
        }
    };
    let cal = ricemath_datelogic::business::Calendar::new(ctx.holidays(), &ctx, &words(&ctx), env);
    let want = ricemath_datelogic::working::step(
        &cal,
        ricemath_datelogic::working::Hours::from_context(&ctx),
        key(&start),
        2,
        false,
        false,
    )
    .unwrap();
    assert_eq!(key(&out), want);
    assert_eq!(unsafe { rm_datelogic_settings_context_free(h, &mut d) }, 0);
}

fn recurrence(h: S) -> R {
    let mut d = rm_datelogic_detail::default();
    let mut r: R = null_mut();
    assert_eq!(
        unsafe { rm_datelogic_recurrence_recurrence_new(&mut r, &mut d) },
        0
    );
    let (now, anchor, low, high) = (
        dt(2040, 2, 28),
        dt(2040, 3, 1),
        dt(2040, 3, 1),
        dt(2040, 3, 20),
    );
    unsafe {
        let t = "every 3 days";
        assert_eq!(
            rm_datelogic_recurrence_recurrence_set_frequency(
                r,
                h,
                &now,
                t.as_ptr(),
                t.len(),
                &mut d
            ),
            0,
            "{}",
            d.reason
        );
        assert_eq!(rm_datelogic_recurrence_set_anchor(r, &anchor, &mut d), 0);
        assert_eq!(rm_datelogic_recurrence_set_lower(r, &low, &mut d), 0);
        assert_eq!(rm_datelogic_recurrence_set_upper(r, &high, &mut d), 0);
    }
    r
}

#[test]
fn recurrence_dates_equal_the_rust_dates() {
    let (h, mut d) = settings();
    let r = recurrence(h);
    let (now, low, high) = (dt(2040, 2, 28), dt(2040, 3, 1), dt(2040, 3, 20));
    let mut out = [rm_datelogic_datetime::default(); 32];
    let mut n = 0usize;
    let s = unsafe {
        rm_datelogic_recurrence_recurrence_dates(
            r,
            h,
            &now,
            &low,
            &high,
            out.as_mut_ptr(),
            32,
            &mut n,
            &mut d,
        )
    };
    assert_eq!(s, 0);
    let ctx = rust_context();
    let rules = ricemath_datelogic::week::WeekRules::new(
        ctx.first_weekday().into(),
        ricemath_datelogic::week::WeekOneRule::parse(&ctx.get("weekonerule").unwrap()).unwrap(),
    )
    .unwrap();
    let (a, b) = ctx.business_week();
    let mut w = [false; 7];
    for x in a..=b {
        w[usize::from(x) - 1] = true;
    }
    let env = ricemath_datelogic::recurrence::Env {
        rules,
        now: key(&now),
        range: ricemath_datelogic::settings::RepeatRange::None,
        zone: ctx.zone().map(str::to_owned),
        work_week: w,
        tomorrow_first: ctx.nearest_prefers_later(),
        holidays: None,
        search_limit: 100,
    };
    let mut rec = ricemath_datelogic::recurrence::Recurrence::new();
    rec.set_frequency("every 3 days", &env).unwrap();
    use ricemath_datelogic::recurrence::Field;
    rec.set_field(Field::Anchor, Ok(key(&dt(2040, 3, 1))))
        .unwrap();
    rec.set_field(Field::Lower, Ok(key(&low))).unwrap();
    rec.set_field(Field::Upper, Ok(key(&high))).unwrap();
    let want = rec
        .dates(Some(key(&low)), Some(key(&high)), false, &env)
        .unwrap();
    assert!(!want.is_empty());
    assert_eq!(n, want.len());
    let got: Vec<[i64; 6]> = out[..n].iter().map(key).collect();
    assert_eq!(got, want);
    // a small buffer: own status, nothing written
    let mut small = [rm_datelogic_datetime::default(); 1];
    let s = unsafe {
        rm_datelogic_recurrence_recurrence_dates(
            r,
            h,
            &now,
            &low,
            &high,
            small.as_mut_ptr(),
            1,
            &mut n,
            &mut d,
        )
    };
    assert_eq!(s, RM_DATELOGIC_BUFFER_TOO_SMALL);
    assert_eq!(small[0].year, 0);
    assert_eq!(n, want.len());
    unsafe {
        assert_eq!(rm_datelogic_recurrence_recurrence_free(r, &mut d), 0);
        assert_eq!(rm_datelogic_settings_context_free(h, &mut d), 0);
    }
}

#[test]
fn null_handles_and_pointers_give_the_null_status() {
    let (h, mut d) = settings();
    let dp: *mut rm_datelogic_detail = &mut d;
    let v = dt(2040, 3, 1);
    let mut o = rm_datelogic_datetime::default();
    let mut n = 0usize;
    let mut buf = [0u8; 8];
    let mut r: R = null_mut();
    unsafe {
        assert_eq!(rm_datelogic_recurrence_recurrence_new(&mut r, dp), 0);
        let t = "x".as_ptr();
        let all = [
            rm_datelogic_settings_context_new(null_mut(), dp),
            rm_datelogic_settings_context_new(&mut null_mut(), null_mut()),
            rm_datelogic_settings_context_free(null_mut(), dp),
            rm_datelogic_recurrence_recurrence_free(null_mut(), dp),
            rm_datelogic_recurrence_recurrence_new(null_mut(), dp),
            rm_datelogic_settings_set_language(null_mut(), t, 1, dp),
            rm_datelogic_settings_set_language(h, null(), 1, dp),
            rm_datelogic_settings_set_date_order(null_mut(), 1, dp),
            rm_datelogic_settings_context_add_holiday(null_mut(), t, 1, t, 1, dp),
            rm_datelogic_settings_context_add_holiday(h, null(), 1, t, 1, dp),
            rm_datelogic_settings_set_working_day(null_mut(), 0, 1, dp),
            rm_datelogic_parse_parse_date_text(null(), t, 1, &v, &mut o, dp),
            rm_datelogic_parse_parse_date_text(h, null(), 1, &v, &mut o, dp),
            rm_datelogic_parse_parse_date_text(h, t, 1, null(), &mut o, dp),
            rm_datelogic_parse_parse_date_text(h, t, 1, &v, null_mut(), dp),
            rm_datelogic_format_render(null(), &v, t, 1, buf.as_mut_ptr(), 8, &mut n, dp),
            rm_datelogic_format_render(h, null(), t, 1, buf.as_mut_ptr(), 8, &mut n, dp),
            rm_datelogic_format_render(h, &v, null(), 1, buf.as_mut_ptr(), 8, &mut n, dp),
            rm_datelogic_format_render(h, &v, t, 1, null_mut(), 8, &mut n, dp),
            rm_datelogic_format_render(h, &v, t, 1, buf.as_mut_ptr(), 8, null_mut(), dp),
            rm_datelogic_working_step(null(), &v, 1, 0, &mut o, dp),
            rm_datelogic_working_step(h, null(), 1, 0, &mut o, dp),
            rm_datelogic_working_step(h, &v, 1, 0, null_mut(), dp),
            rm_datelogic_recurrence_recurrence_set_frequency(null_mut(), h, &v, t, 1, dp),
            rm_datelogic_recurrence_recurrence_set_frequency(r, null(), &v, t, 1, dp),
            rm_datelogic_recurrence_recurrence_set_frequency(r, h, null(), t, 1, dp),
            rm_datelogic_recurrence_recurrence_set_frequency(r, h, &v, null(), 1, dp),
            rm_datelogic_recurrence_set_anchor(null_mut(), &v, dp),
            rm_datelogic_recurrence_set_anchor(r, null(), dp),
            rm_datelogic_recurrence_set_lower(null_mut(), &v, dp),
            rm_datelogic_recurrence_set_lower(r, null(), dp),
            rm_datelogic_recurrence_set_upper(null_mut(), &v, dp),
            rm_datelogic_recurrence_set_upper(r, null(), dp),
            rm_datelogic_recurrence_recurrence_dates(null(), h, &v, &v, &v, &mut o, 1, &mut n, dp),
            rm_datelogic_recurrence_recurrence_dates(r, null(), &v, &v, &v, &mut o, 1, &mut n, dp),
            rm_datelogic_recurrence_recurrence_dates(r, h, null(), &v, &v, &mut o, 1, &mut n, dp),
            rm_datelogic_recurrence_recurrence_dates(r, h, &v, null(), &v, &mut o, 1, &mut n, dp),
            rm_datelogic_recurrence_recurrence_dates(r, h, &v, &v, null(), &mut o, 1, &mut n, dp),
            rm_datelogic_recurrence_recurrence_dates(r, h, &v, &v, &v, &mut o, 1, null_mut(), dp),
            rm_datelogic_settings_context_free(h, null_mut()),
            rm_datelogic_parse_parse_date_text(h, t, 1, &v, &mut o, null_mut()),
        ];
        for (i, s) in all.iter().enumerate() {
            assert_eq!(*s, RM_DATELOGIC_NULL_POINTER, "call {i}");
        }
        // the null detail case did not free the handles: free them now
        assert_eq!(rm_datelogic_recurrence_recurrence_free(r, dp), 0);
        assert_eq!(rm_datelogic_settings_context_free(h, dp), 0);
    }
}

#[test]
fn bad_utf8_and_short_buffers_give_their_status_and_keep_the_guard_bytes() {
    let (h, mut d) = settings();
    let today = dt(2040, 2, 28);
    let bad = [0xffu8, 0xfe];
    let mut o = rm_datelogic_datetime::default();
    let s =
        unsafe { rm_datelogic_parse_parse_date_text(h, bad.as_ptr(), 2, &today, &mut o, &mut d) };
    assert_eq!(s, RM_DATELOGIC_INVALID_UTF8);
    assert_eq!(d.argument, 1);
    let v = dt(2040, 3, 15);
    let s = unsafe { rm_datelogic_settings_set_language(h, bad.as_ptr(), 2, &mut d) };
    assert_eq!(s, RM_DATELOGIC_INVALID_UTF8);
    let s = unsafe {
        rm_datelogic_format_render(
            h,
            &v,
            bad.as_ptr(),
            2,
            [0u8; 4].as_mut_ptr(),
            4,
            &mut 0,
            &mut d,
        )
    };
    assert_eq!(s, RM_DATELOGIC_INVALID_UTF8);
    let mut buf = [0xAAu8; 12];
    let mut n = 0usize;
    let s = unsafe {
        rm_datelogic_format_render(
            h,
            &v,
            "%Y-%m-%d".as_ptr(),
            8,
            buf.as_mut_ptr(),
            4,
            &mut n,
            &mut d,
        )
    };
    assert_eq!(s, RM_DATELOGIC_BUFFER_TOO_SMALL);
    assert_eq!(n, 10);
    assert!(buf.iter().all(|b| *b == 0xAA), "nothing is written");
    let s = unsafe {
        rm_datelogic_format_render(
            h,
            &v,
            "%Y-%m-%d".as_ptr(),
            8,
            buf.as_mut_ptr(),
            10,
            &mut n,
            &mut d,
        )
    };
    assert_eq!(s, 0);
    assert_eq!(&buf[..10], b"2040-03-15");
    assert_eq!(&buf[10..], &[0xAA, 0xAA]);
    unsafe { rm_datelogic_settings_context_free(h, &mut d) };
}

#[test]
fn a_relative_date_with_the_present_time_as_argument_is_stable() {
    let (h, mut d) = settings();
    let today = dt(2040, 2, 28);
    let (s1, a) = parse(h, "15 mars", &today);
    let (s2, b) = parse(h, "15 mars", &today);
    assert_eq!((s1, s2), (0, 0));
    assert_eq!(key(&a), key(&b));
    let ctx = rust_context();
    let want =
        ricemath_datelogic::parse::parse_date_text("15 mars", [2040, 2, 28], &ctx, &words(&ctx))
            .unwrap();
    assert_eq!(key(&a)[..3], want.date);
    assert_eq!(want.date, [2040, 3, 15]);
    let other = dt(2041, 1, 1);
    let (_, c) = parse(h, "15 mars", &other);
    assert_eq!(key(&c)[..3], [2041, 3, 15]);
    unsafe { rm_datelogic_settings_context_free(h, &mut d) };
}

#[test]
fn calendar_functions_without_a_handle_equal_the_rust_result() {
    use ricemath_datelogic::calendar;
    let mut d = rm_datelogic_detail::default();
    for year in [1900, 2000, 2040] {
        let mut lengths = [0u32; 12];
        assert_eq!(
            unsafe { rm_datelogic_calendar_days_in_all_months(year, lengths.as_mut_ptr(), &mut d) },
            0
        );
        assert_eq!(lengths, calendar::days_in_all_months(year));
    }
    let mut y = 0i64;
    assert_eq!(
        unsafe { rm_datelogic_calendar_expand_short_year(5, 2040, &mut y, &mut d) },
        0
    );
    assert_eq!(Ok(y), calendar::expand_short_year(5, 2040));
    assert_eq!(
        unsafe { rm_datelogic_calendar_expand_short_year(100, 2040, &mut y, &mut d) },
        4
    );
    let (mut m, mut day) = (0i64, 0i64);
    assert_eq!(
        unsafe { rm_datelogic_calendar_date_of_ordinal(2040, 60, &mut m, &mut day, &mut d) },
        0
    );
    assert_eq!(Ok((m, day)), calendar::date_of_ordinal(2040, 60));
    assert_eq!(
        unsafe { rm_datelogic_calendar_date_of_ordinal(2041, 366, &mut m, &mut day, &mut d) },
        4
    );
    for (n, wd, mo) in [(1, 3, 2), (-1, 4, 2), (5, 4, 2), (2, 1, 0)] {
        let (mut found, mut out) = (9i32, rm_datelogic_datetime::default());
        let month = if mo == 0 { None } else { Some(mo) };
        assert_eq!(
            unsafe {
                rm_datelogic_calendar_nth_weekday(2040, n, wd, mo, &mut found, &mut out, &mut d)
            },
            0
        );
        match calendar::nth_weekday(2040, n, wd, month).unwrap() {
            Some((a, b, c)) => assert_eq!((found, key(&out)), (1, [a, b, c, 0, 0, 0])),
            None => assert_eq!(found, 0),
        }
    }
    assert_eq!(
        unsafe { rm_datelogic_calendar_days_in_all_months(2040, null_mut(), &mut d) },
        1
    );
    assert_eq!(
        unsafe { rm_datelogic_calendar_expand_short_year(1, 2, null_mut(), &mut d) },
        1
    );
}

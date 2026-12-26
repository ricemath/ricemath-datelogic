//! Part 3 of the C library: each function gives the result of the Rust call, and a null pointer
//! gives a status.
use ricemath_datelogic::{
    arithmetic::{self, CalcMode},
    calendar, compare, edge_calendar,
    interval::{Calc, Interval, Kind, Mode, ParseOptions, Schedule},
    value::Instant,
    week::{WeekOneRule, WeekRules},
};
use ricemath_datelogic_capi::*;
use std::ptr::{null, null_mut};

type DT = rm_datelogic_datetime;
type DF = rm_datelogic_difference;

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

fn inst(v: &DT) -> Instant {
    let k = key(v);
    Instant::from_epoch_seconds(
        calendar::epoch_seconds(k[0], k[1], k[2], k[3], k[4], k[5]).unwrap(),
    )
    .unwrap()
}

fn diff(f: [i64; 7]) -> DF {
    DF {
        years: f[0],
        months: f[1],
        weeks: f[2],
        days: f[3],
        hours: f[4],
        minutes: f[5],
        seconds: f[6],
    }
}

fn text<F: Fn(*mut u8, usize, *mut usize, *mut rm_datelogic_detail) -> i32>(f: F) -> String {
    let mut buf = [0u8; 512];
    let (mut n, mut d) = (0usize, rm_datelogic_detail::default());
    assert_eq!(f(buf.as_mut_ptr(), buf.len(), &mut n, &mut d), 0);
    String::from_utf8(buf[..n].to_vec()).unwrap()
}

fn t(s: &str) -> (*const u8, usize) {
    (s.as_ptr(), s.len())
}

#[test]
fn edge_calendar_and_week_equal_rust() {
    let mut d = rm_datelogic_detail::default();
    let rules = WeekRules::new(1, WeekOneRule::January(4)).unwrap();
    let (mut o, mut found, mut frac) = (DT::default(), 0i32, 0i32);
    unsafe {
        let (p, n) = t("2024-03-05 10:11:12");
        assert_eq!(
            rm_datelogic_edge_calendar_civil_fields(p, n, &mut o, &mut d),
            0
        );
        assert_eq!(
            key(&o),
            edge_calendar::civil_fields("2024-03-05 10:11:12").unwrap()
        );
        assert_eq!(
            rm_datelogic_edge_calendar_civil_fields(p, n, null_mut(), &mut d),
            1
        );
        let (p, n) = t("x");
        assert_ne!(
            rm_datelogic_edge_calendar_civil_fields(p, n, &mut o, &mut d),
            0
        );
        assert_eq!(
            text(|b, c, n, d| rm_datelogic_edge_calendar_weekday_name(3, b, c, n, d)),
            "Wednesday"
        );
        assert_eq!(
            rm_datelogic_edge_calendar_weekday_name(3, null_mut(), 0, &mut 0, &mut d),
            1
        );
        let mut e = 0;
        assert_eq!(
            rm_datelogic_edge_calendar_weekday_name(9, [0u8; 9].as_mut_ptr(), 9, &mut e, &mut d),
            4
        );
        let (p, n) = t("Friday");
        let mut num = 0i64;
        assert_eq!(
            rm_datelogic_edge_calendar_weekday_number(p, n, &mut num, &mut d),
            0
        );
        assert_eq!(num, edge_calendar::weekday_number("Friday").unwrap());
        assert_eq!(
            rm_datelogic_edge_calendar_weekday_number(p, n, null_mut(), &mut d),
            1
        );
        let v = dt(2024, 3, 5, 10, 11, 12);
        for clock in [0, 1] {
            let s = text(|b, c, n, d| rm_datelogic_edge_calendar_shown(&v, clock, b, c, n, d));
            assert_eq!(s, edge_calendar::shown(key(&v), clock != 0));
        }
        assert_eq!(
            rm_datelogic_edge_calendar_shown(null(), 0, null_mut(), 0, &mut 0, &mut d),
            1
        );
        assert_eq!(
            rm_datelogic_edge_calendar_ordinal_date(
                2024, 60.5, &mut o, &mut found, &mut frac, &mut d
            ),
            0
        );
        let (f, fr) = edge_calendar::ordinal_date(2024, 60.5).unwrap().unwrap();
        assert_eq!((found, frac, key(&o)), (1, i32::from(fr), f));
        assert_eq!(
            rm_datelogic_edge_calendar_ordinal_date(
                2024, 400.0, &mut o, &mut found, &mut frac, &mut d
            ),
            0
        );
        assert_eq!(found, 0);
        assert_eq!(
            rm_datelogic_edge_calendar_ordinal_date(
                2024,
                f64::NAN,
                &mut o,
                &mut found,
                &mut frac,
                &mut d
            ),
            4
        );
        assert_eq!(
            rm_datelogic_edge_calendar_numbered_day(45000, &mut o, &mut found, &mut d),
            0
        );
        assert_eq!(key(&o), edge_calendar::numbered_day(45000).unwrap());
        assert_eq!(
            rm_datelogic_edge_calendar_numbered_day(45000, null_mut(), &mut found, &mut d),
            1
        );
        assert_eq!(
            rm_datelogic_edge_calendar_numbered_weekday(2024, 3, 1, 2, &mut o, &mut found, &mut d),
            0
        );
        assert_eq!(
            key(&o),
            edge_calendar::numbered_weekday(2024, 3, 1, 2)
                .unwrap()
                .unwrap()
        );
        assert_eq!(
            rm_datelogic_edge_calendar_numbered_weekday(2024, 3, 9, 2, &mut o, &mut found, &mut d),
            4
        );
        let s = text(|b, c, n, d| rm_datelogic_edge_calendar_week_text(1, 0, 4, &v, b, c, n, d));
        assert_eq!(s, edge_calendar::week_text(&rules, key(&v)).unwrap());
        assert_eq!(
            rm_datelogic_edge_calendar_week_text(1, 9, 4, &v, null_mut(), 0, &mut 0, &mut d),
            4
        );
        assert_eq!(
            rm_datelogic_edge_calendar_week_start_fields(1, 0, 4, 2024, 10, &mut o, &mut d),
            0
        );
        assert_eq!(
            key(&o),
            edge_calendar::week_start_fields(&rules, 2024, 10).unwrap()
        );
        assert_eq!(
            rm_datelogic_edge_calendar_week_start_fields(1, 0, 4, 2024, 10, null_mut(), &mut d),
            1
        );
        // week module
        let (mut k, mut nn) = (0i32, 0i32);
        let (p, n) = t("dow3");
        assert_eq!(
            rm_datelogic_week_weekonerule_parse(p, n, &mut k, &mut nn, &mut d),
            0
        );
        assert_eq!((k, nn), (1, 3));
        assert_eq!(WeekOneRule::parse("dow3").unwrap(), WeekOneRule::Weekday(3));
        let (p, n) = t("zzz");
        assert_eq!(
            rm_datelogic_week_weekonerule_parse(p, n, &mut k, &mut nn, &mut d),
            4
        );
        let mut x = 0i64;
        assert_eq!(
            rm_datelogic_week_weekrules_week_year_start_number(1, 0, 4, 2024, &mut x, &mut d),
            0
        );
        assert_eq!(x, rules.week_year_start_number(2024).unwrap());
        assert_eq!(
            rm_datelogic_week_weekrules_week_year_start_number(1, 0, 4, 2024, null_mut(), &mut d),
            1
        );
        assert_eq!(
            rm_datelogic_week_weekrules_week_year_start(1, 0, 4, 2024, &mut o, &mut d),
            0
        );
        let (y, m, dd) = rules.week_year_start(2024).unwrap();
        assert_eq!(key(&o), [y, m, dd, 0, 0, 0]);
        assert_eq!(
            rm_datelogic_week_weekrules_week_year_start(0, 0, 4, 2024, &mut o, &mut d),
            4
        );
        assert_eq!(
            rm_datelogic_week_weekrules_week_in_calendar_year(1, 0, 4, 2024, 3, 5, &mut x, &mut d),
            0
        );
        assert_eq!(x, rules.week_in_calendar_year(2024, 3, 5).unwrap());
        assert_eq!(
            rm_datelogic_week_weekrules_week_in_calendar_year(
                1,
                0,
                4,
                2024,
                3,
                5,
                null_mut(),
                &mut d
            ),
            1
        );
    }
}

#[test]
fn arithmetic_and_compare_equal_rust() {
    let mut d = rm_datelogic_detail::default();
    let v = dt(2024, 1, 31, 9, 0, 0);
    let f = [0, 1, 0, 2, 3, 0, 0];
    let df = diff(f);
    let sched = Schedule::standard_week();
    let (ds, wd) = (sched.day_seconds(), sched.week_days());
    let std = Interval::new(f, Mode::Standard, Kind::Approx).unwrap();
    let bus = Interval::new([0, 0, 0, 3, 2, 0, 0], Mode::Business, Kind::Semi).unwrap();
    let bdf = diff(bus.fields());
    let mut o = DT::default();
    unsafe {
        for sub in [0, 1] {
            assert_eq!(
                rm_datelogic_arithmetic_add_interval(&v, &df, 2, sub, &mut o, &mut d),
                0
            );
            assert_eq!(
                key(&o),
                arithmetic::add_interval(inst(&v), &std, sub != 0)
                    .unwrap()
                    .utc_fields()
            );
        }
        assert_eq!(
            rm_datelogic_arithmetic_add_interval(&v, &df, 2, 0, null_mut(), &mut d),
            1
        );
        assert_eq!(
            rm_datelogic_arithmetic_add_interval(&v, &df, 9, 0, &mut o, &mut d),
            4
        );
        assert_eq!(
            rm_datelogic_arithmetic_invert_interval(&v, &df, 2, &mut o, &mut d),
            0
        );
        assert_eq!(
            key(&o),
            arithmetic::invert_interval(inst(&v), &std)
                .unwrap()
                .utc_fields()
        );
        assert_eq!(
            rm_datelogic_arithmetic_invert_interval(null(), &df, 2, &mut o, &mut d),
            1
        );
        assert_eq!(
            rm_datelogic_arithmetic_add_business(&v, &bdf, 1, 0, 32400, ds, wd, &mut o, &mut d),
            0
        );
        let r = arithmetic::add_business(inst(&v), &bus, false, 32400, &sched).unwrap();
        assert_eq!(key(&o), r.utc_fields());
        assert_eq!(
            rm_datelogic_arithmetic_add_business(&v, &bdf, 1, 0, 32400, 0, wd, &mut o, &mut d),
            4
        );
        assert_eq!(
            rm_datelogic_arithmetic_invert_business(&v, &bdf, 1, 32400, ds, wd, &mut o, &mut d),
            0
        );
        let r = arithmetic::invert_business(inst(&v), &bus, 32400, &sched).unwrap();
        assert_eq!(key(&o), r.utc_fields());
        assert_eq!(
            rm_datelogic_arithmetic_invert_business(&v, &bdf, 1, 32400, ds, wd, null_mut(), &mut d),
            1
        );
        let (mut n, mut m) = (0i32, 0i32);
        let (p, l) = t("bsemi");
        assert_eq!(
            rm_datelogic_arithmetic_calcmode_from_name(p, l, &mut n, &mut d),
            0
        );
        assert_eq!(n, 4);
        let (p, l) = t("nope");
        assert_eq!(
            rm_datelogic_arithmetic_calcmode_from_name(p, l, &mut n, &mut d),
            0
        );
        assert_eq!(n, -1);
        assert_eq!(
            rm_datelogic_arithmetic_calcmode_from_name(p, l, null_mut(), &mut d),
            1
        );
        let to = dt(2025, 3, 7, 17, 30, 5);
        let mut out = DF::default();
        for (num, name) in [
            (0, "exact"),
            (1, "semi"),
            (2, "approx"),
            (3, "business"),
            (4, "bsemi"),
            (5, "bapprox"),
        ] {
            assert_eq!(
                rm_datelogic_arithmetic_difference(
                    &v, &to, num, 32400, ds, wd, &mut out, &mut m, &mut d
                ),
                0
            );
            let r = arithmetic::difference(
                inst(&v),
                inst(&to),
                CalcMode::from_name(name).unwrap(),
                &sched,
                32400,
            )
            .unwrap();
            assert_eq!(
                (diff(r.fields()).years, diff(r.fields()).seconds, m),
                (
                    out.years,
                    out.seconds,
                    i32::from(r.mode() == Mode::Business)
                )
            );
            assert_eq!(out.days, r.fields()[3]);
        }
        assert_eq!(
            rm_datelogic_arithmetic_difference(&v, &to, 9, 32400, ds, wd, &mut out, &mut m, &mut d),
            4
        );
        assert_eq!(rm_datelogic_arithmetic_check_size(&df, 2, &mut d), 0);
        assert_eq!(arithmetic::check_size(&std), Ok(()));
        let huge = diff([0, 0, 0, i64::MAX / 2, 0, 0, 0]);
        let big = Interval::new(
            [0, 0, 0, i64::MAX / 2, 0, 0, 0],
            Mode::Standard,
            Kind::Approx,
        );
        let st = rm_datelogic_arithmetic_check_size(&huge, 2, &mut d);
        assert_eq!(
            st != 0,
            big.map_or(true, |i| arithmetic::check_size(&i).is_err())
        );
        assert_eq!(rm_datelogic_arithmetic_check_size(null(), 2, &mut d), 1);
        for sub in [0, 1] {
            assert_eq!(
                rm_datelogic_arithmetic_range_interrupts(&df, 2, sub, &mut n, &mut d),
                0
            );
            assert_eq!(n == 1, arithmetic::range_interrupts(&std, sub != 0));
        }
        assert_eq!(
            rm_datelogic_arithmetic_range_interrupts(&df, 2, 0, null_mut(), &mut d),
            1
        );
        let (a, b, c) = (t("add days"), t("2024-03-05"), t("10"));
        let s = text(|bf, cp, nn, dd| {
            rm_datelogic_arithmetic_civil(a.0, a.1, b.0, b.1, c.0, c.1, 0, bf, cp, nn, dd)
        });
        assert_eq!(
            s,
            arithmetic::civil("add days", "2024-03-05", "10", false).unwrap()
        );
        assert_eq!(
            rm_datelogic_arithmetic_civil(
                null(),
                0,
                b.0,
                b.1,
                c.0,
                c.1,
                0,
                null_mut(),
                0,
                &mut 0,
                &mut d
            ),
            1
        );
        // compare
        let (l, r) = (diff([0, 0, 0, 1, 0, 0, 0]), diff([0, 0, 0, 0, 25, 0, 0]));
        assert_eq!(
            rm_datelogic_compare_compare_durations(&l, &r, 0, 1, ds, wd, &mut n, &mut d),
            0
        );
        let (li, ri) = (
            Interval::new(l_f(&l), Mode::Standard, Kind::Semi).unwrap(),
            Interval::new(l_f(&r), Mode::Standard, Kind::Semi).unwrap(),
        );
        assert_eq!(n, compare::compare_durations(&li, &ri, &sched).unwrap());
        assert_eq!(
            rm_datelogic_compare_compare_durations(&l, null(), 0, 1, ds, wd, &mut n, &mut d),
            1
        );
        // interval compare and combine
        assert_eq!(
            rm_datelogic_interval_interval_compare(&l, &r, 0, 1, ds, wd, &mut n, &mut d),
            0
        );
        assert_eq!(n, li.compare(&ri, &sched).unwrap());
        let mut comb = DF::default();
        assert_eq!(
            rm_datelogic_interval_interval_combine(&l, &r, 0, 1, 0, 1, ds, wd, &mut comb, &mut d),
            0
        );
        assert_eq!(
            l_f(&comb),
            li.combine(&ri, false, true, &sched).unwrap().fields()
        );
        assert_eq!(
            rm_datelogic_interval_interval_combine(&l, &r, 0, 1, 0, 1, ds, wd, null_mut(), &mut d),
            1
        );
    }
}

fn l_f(d: &DF) -> [i64; 7] {
    [
        d.years, d.months, d.weeks, d.days, d.hours, d.minutes, d.seconds,
    ]
}

#[test]
fn interval_functions_equal_rust() {
    let mut d = rm_datelogic_detail::default();
    let sched = Schedule::standard_week();
    let (ds, wd) = (sched.day_seconds(), sched.week_days());
    let f = [1, 14, 0, 40, 30, 70, 0];
    let df = diff(f);
    let iv = Interval::new(f, Mode::Standard, Kind::Approx).unwrap();
    let (mut n, mut o) = (0i32, DF::default());
    unsafe {
        for (name, want) in [("exact", 0), ("semi", 1), ("approx", 2), ("x", -1)] {
            let (p, l) = t(name);
            assert_eq!(
                rm_datelogic_interval_calc_from_name(p, l, &mut n, &mut d),
                0
            );
            assert_eq!(n, want);
            assert_eq!(Calc::from_name(name).is_some(), want >= 0);
            assert_eq!(
                rm_datelogic_interval_kind_from_name(p, l, &mut n, &mut d),
                0
            );
            assert_eq!(n, if name == "x" { -1 } else { want });
        }
        let (p, l) = t("exact");
        assert_eq!(
            rm_datelogic_interval_calc_from_name(p, l, null_mut(), &mut d),
            1
        );
        assert_eq!(
            text(|b, c, n, d| rm_datelogic_interval_mode_name(1, b, c, n, d)),
            Mode::Business.name()
        );
        assert_eq!(
            text(|b, c, n, d| rm_datelogic_interval_kind_name(3, b, c, n, d)),
            Kind::Estimated.name()
        );
        assert_eq!(
            rm_datelogic_interval_kind_name(7, [0u8; 9].as_mut_ptr(), 9, &mut 0, &mut d),
            4
        );
        assert_eq!(
            rm_datelogic_interval_mode_name(0, null_mut(), 0, &mut 0, &mut d),
            1
        );
        assert_eq!(
            text(|b, c, n, d| rm_datelogic_interval_interval_field_text(&df, 0, 2, b, c, n, d)),
            iv.field_text()
        );
        assert_eq!(
            text(|b, c, n, d| rm_datelogic_interval_interval_text(&df, 0, 2, b, c, n, d)),
            iv.text()
        );
        assert_eq!(
            text(|b, c, n, d| rm_datelogic_interval_interval_text_carry(&df, 0, 2, b, c, n, d)),
            iv.text_carry()
        );
        assert_eq!(
            rm_datelogic_interval_interval_text(null(), 0, 2, null_mut(), 0, &mut 0, &mut d),
            1
        );
        assert_eq!(
            rm_datelogic_interval_interval_text(&df, 0, 1, null_mut(), 0, &mut 0, &mut d),
            4
        );
        assert_eq!(
            rm_datelogic_interval_interval_normalized(&df, 0, 2, ds, wd, &mut o, &mut d),
            0
        );
        assert_eq!(l_f(&o), iv.normalized(&sched).unwrap().fields());
        assert_eq!(
            rm_datelogic_interval_interval_normalized(&df, 0, 2, 0, wd, &mut o, &mut d),
            4
        );
        let mut secs = 0i64;
        assert_eq!(
            rm_datelogic_interval_interval_length_seconds(&df, 0, 2, ds, wd, &mut secs, &mut d),
            0
        );
        assert_eq!(i128::from(secs), iv.length_seconds(&sched));
        assert_eq!(
            rm_datelogic_interval_interval_length_seconds(&df, 0, 2, ds, wd, null_mut(), &mut d),
            1
        );
        let mut k = 0i32;
        assert_eq!(
            rm_datelogic_interval_interval_convert(&df, 0, 2, 3, ds, wd, &mut o, &mut k, &mut d),
            0
        );
        let c = iv.convert(Kind::Estimated, &sched);
        assert_eq!((l_f(&o), k), (c.fields(), 3));
        assert_eq!(
            rm_datelogic_interval_interval_convert(&df, 0, 2, 8, ds, wd, &mut o, &mut k, &mut d),
            4
        );
        let pat = "%d days";
        let (p, l) = t(pat);
        let s = text(|b, c, n, dd| {
            rm_datelogic_interval_interval_render(&df, 0, 2, p, l, ds, wd, b, c, n, dd)
        });
        assert_eq!(s, iv.render(pat, &sched));
        let s = text(|b, c, n, dd| {
            rm_datelogic_interval_interval_render_with(&df, 0, 2, p, l, ds, wd, 1, 2, b, c, n, dd)
        });
        assert_eq!(s, iv.render_with(pat, &sched, Calc::Semi, 2));
        assert_eq!(
            rm_datelogic_interval_interval_render_with(
                &df,
                0,
                2,
                p,
                l,
                ds,
                wd,
                7,
                2,
                null_mut(),
                0,
                &mut 0,
                &mut d
            ),
            4
        );
        assert_eq!(
            rm_datelogic_interval_interval_render(
                &df,
                0,
                2,
                null(),
                0,
                ds,
                wd,
                null_mut(),
                0,
                &mut 0,
                &mut d
            ),
            1
        );
        // parse
        let (tp, tl) = t("2 days 3 hours");
        let (mp, ml) = t("");
        let mut m = 0i32;
        assert_eq!(
            rm_datelogic_interval_interval_parse(
                tp, tl, mp, ml, 0, -1, ds, wd, &mut o, &mut m, &mut k, &mut d
            ),
            0
        );
        let r = Interval::parse("2 days 3 hours", &ParseOptions::default(), &sched).unwrap();
        assert_eq!((l_f(&o), m, k), (r.fields(), 0, 1));
        let (bp, bl) = t("???");
        assert_eq!(
            rm_datelogic_interval_interval_parse(
                bp, bl, mp, ml, 0, -1, ds, wd, &mut o, &mut m, &mut k, &mut d
            ),
            4
        );
        assert_eq!(
            rm_datelogic_interval_interval_parse(
                tp,
                tl,
                mp,
                ml,
                0,
                -1,
                ds,
                wd,
                null_mut(),
                &mut m,
                &mut k,
                &mut d
            ),
            1
        );
        // parse_words with the settings
        let mut h: *mut rm_datelogic_settings = null_mut();
        assert_eq!(rm_datelogic_settings_context_new(&mut h, &mut d), 0);
        assert_eq!(
            rm_datelogic_interval_interval_parse_words(
                tp, tl, mp, ml, 0, -1, ds, wd, h, &mut o, &mut m, &mut k, &mut d
            ),
            0
        );
        assert_eq!(l_f(&o), r.fields());
        assert_eq!(
            rm_datelogic_interval_interval_parse_words(
                tp,
                tl,
                mp,
                ml,
                0,
                -1,
                ds,
                wd,
                null(),
                &mut o,
                &mut m,
                &mut k,
                &mut d
            ),
            1
        );
        // compare_texts and the working functions with the settings
        let (a, b) = (t("2024-03-05"), t("2024-03-06"));
        assert_eq!(
            rm_datelogic_compare_compare_texts(a.0, a.1, b.0, b.1, h, &mut n, &mut d),
            0
        );
        let ctx = ricemath_datelogic::settings::Context::fixed();
        let words =
            ricemath_datelogic::language::WordTable::selected(&ctx.get("language").unwrap());
        assert_eq!(
            n,
            compare::compare_texts("2024-03-05", "2024-03-06", &ctx, &words).unwrap()
        );
        assert_eq!(
            rm_datelogic_compare_compare_texts(a.0, a.1, b.0, b.1, null(), &mut n, &mut d),
            1
        );
        let sat = dt(2024, 3, 9, 10, 0, 0);
        let mut w = DT::default();
        assert_eq!(
            rm_datelogic_working_is_working_time(h, &sat, &mut n, &mut d),
            0
        );
        assert_eq!(n, 0);
        assert_eq!(
            rm_datelogic_working_is_working_time(h, &sat, null_mut(), &mut d),
            1
        );
        assert_eq!(rm_datelogic_working_nearest(h, &sat, 1, &mut w, &mut d), 0);
        assert_eq!(key(&w)[..3], [2024, 3, 8]);
        assert_eq!(
            rm_datelogic_working_nearest(null(), &sat, 1, &mut w, &mut d),
            1
        );
        let mon = dt(2024, 3, 4, 9, 0, 0);
        let bd = diff([0, 0, 0, 2, 0, 0, 0]);
        assert_eq!(
            rm_datelogic_business_arith_add_business_in(
                h, &mon, &bd, 1, 0, 32400, ds, wd, &mut w, &mut d
            ),
            0
        );
        assert_eq!(
            rm_datelogic_business_arith_invert_business_in(
                h, &mon, &bd, 1, 32400, ds, wd, &mut w, &mut d
            ),
            0
        );
        assert_eq!(
            rm_datelogic_business_arith_add_business_in(
                null(),
                &mon,
                &bd,
                1,
                0,
                32400,
                ds,
                wd,
                &mut w,
                &mut d
            ),
            1
        );
        assert_eq!(
            rm_datelogic_business_arith_invert_business_in(
                h,
                &mon,
                &bd,
                1,
                32400,
                ds,
                wd,
                null_mut(),
                &mut d
            ),
            1
        );
        assert_eq!(rm_datelogic_settings_context_free(h, &mut d), 0);
    }
}

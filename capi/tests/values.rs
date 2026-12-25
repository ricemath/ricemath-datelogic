//! The C functions give the results of the Rust functions.
use ricemath_datelogic::{
    arithmetic, calendar, compare,
    value::Instant,
    week::{WeekOneRule, WeekRules},
};
use ricemath_datelogic_capi::*;

const DAYS: [(i64, i64, i64); 6] = [
    (2024, 2, 29),
    (2023, 12, 31),
    (2024, 1, 31),
    (2100, 2, 28),
    (1, 1, 1),
    (9999, 12, 31),
];

fn dt(y: i64, m: i64, d: i64, h: i32, mi: i32, s: i32) -> rm_datelogic_datetime {
    rm_datelogic_datetime {
        year: y,
        month: m as i32,
        day: d as i32,
        hour: h,
        minute: mi,
        second: s,
        ..Default::default()
    }
}

fn fields(v: &rm_datelogic_datetime) -> [i64; 6] {
    [
        v.year,
        v.month.into(),
        v.day.into(),
        v.hour.into(),
        v.minute.into(),
        v.second.into(),
    ]
}

#[test]
fn calendar_functions_equal_rust() {
    let mut x = rm_datelogic_detail::default();
    let d = &mut x as *mut _;
    for (y, m, day) in DAYS {
        let (mut b, mut n, mut wd, mut doy, mut dim, mut diy) =
            (0i32, 0i64, 0i64, 0i64, 0i64, 0i64);
        unsafe {
            assert_eq!(rm_datelogic_calendar_is_leap_year(y, &mut b, d), 0);
            assert_eq!(b == 1, calendar::is_leap_year(y));
            assert_eq!(rm_datelogic_calendar_days_in_year(y, &mut diy, d), 0);
            assert_eq!(diy, i64::from(calendar::days_in_year(y)));
            assert_eq!(rm_datelogic_calendar_days_in_month(y, m, &mut dim, d), 0);
            assert_eq!(dim, i64::from(calendar::days_in_month(y, m).unwrap()));
            assert_eq!(rm_datelogic_calendar_day_number(y, m, day, &mut n, d), 0);
            assert_eq!(n, calendar::day_number(y, m, day).unwrap());
            let mut back = rm_datelogic_datetime::default();
            assert_eq!(rm_datelogic_calendar_date_of_day_number(n, &mut back, d), 0);
            assert_eq!(fields(&back)[..3], [y, m, day]);
            assert_eq!(rm_datelogic_calendar_weekday(y, m, day, &mut wd, d), 0);
            assert_eq!(wd, i64::from(calendar::weekday(y, m, day).unwrap()));
            assert_eq!(rm_datelogic_calendar_day_of_year(y, m, day, &mut doy, d), 0);
            assert_eq!(doy, i64::from(calendar::day_of_year(y, m, day).unwrap()));
            let v = dt(y, m, day, 23, 59, 59);
            let mut secs = 0i64;
            assert_eq!(rm_datelogic_calendar_epoch_seconds(&v, &mut secs, d), 0);
            assert_eq!(
                secs,
                calendar::epoch_seconds(y, m, day, 23, 59, 59).unwrap()
            );
            let mut c = rm_datelogic_datetime::default();
            assert_eq!(rm_datelogic_calendar_civil_from_epoch(secs, &mut c, d), 0);
            assert_eq!(fields(&c), calendar::civil_from_epoch(secs).unwrap());
            assert_eq!(rm_datelogic_calendar_is_valid_date_time(&v, &mut b, d), 0);
            assert!(b == 1);
        }
    }
    let mut b = 0i32;
    let bad = dt(2023, 2, 29, 0, 0, 0);
    unsafe {
        assert_eq!(rm_datelogic_calendar_is_valid_date_time(&bad, &mut b, d), 0);
        assert_eq!(b, 0);
        assert_eq!(rm_datelogic_calendar_is_valid_clock(24, 0, 0, &mut b, d), 0);
        assert_eq!(b == 1, calendar::is_valid_clock(24, 0, 0));
        assert_eq!(rm_datelogic_calendar_is_valid_clock(24, 0, 1, &mut b, d), 0);
        assert_eq!(b, 0);
    }
}

#[test]
fn week_compare_and_text_equal_rust() {
    let mut x = rm_datelogic_detail::default();
    let d = &mut x as *mut _;
    let rules = WeekRules::new(1, WeekOneRule::January(4)).unwrap();
    for (y, m, day) in DAYS {
        let (mut wy, mut w, mut n) = (0i64, 0i64, 0i64);
        unsafe {
            assert_eq!(
                rm_datelogic_week_week_pair(1, 0, 4, y, m, day, &mut wy, &mut w, d),
                0
            );
            assert_eq!((wy, w), rules.week_pair(y, m, day).unwrap());
            assert_eq!(rm_datelogic_week_weeks_in_year(1, 0, 4, y, &mut n, d), 0);
            assert_eq!(n, rules.weeks_in_year(y).unwrap());
            let mut s = rm_datelogic_datetime::default();
            assert_eq!(rm_datelogic_week_week_start(1, 0, 4, wy, w, &mut s, d), 0);
            let (a, b, c) = rules.week_start(wy, w).unwrap();
            assert_eq!(fields(&s)[..3], [a, b, c]);
        }
    }
    let (a, b) = ([2024i64, 2, 29, 12, 0, 0], [2023i64, 12, 31, 0, 0, 0]);
    let mut out = 9i32;
    unsafe {
        assert_eq!(
            rm_datelogic_compare_compare_fields(a.as_ptr(), 6, b.as_ptr(), 6, &mut out, d),
            0
        );
        assert_eq!(out, compare::compare_fields(&a, &b).unwrap());
        assert_eq!(
            rm_datelogic_compare_compare_fields(a.as_ptr(), 2, b.as_ptr(), 6, &mut out, d),
            RM_DATELOGIC_ERROR
        );
    }
    let text = b"2024-02-29 23:59:59 Etc/UTC";
    let mut v = rm_datelogic_datetime::default();
    unsafe {
        assert_eq!(
            rm_datelogic_instant_parse_shown_utc(text.as_ptr(), text.len(), &mut v, d),
            0
        );
    }
    let i = Instant::parse_shown_utc(std::str::from_utf8(text).unwrap()).unwrap();
    assert_eq!(fields(&v), i.utc_fields());
}

#[test]
fn add_fields_equals_rust_at_month_and_year_end() {
    let mut x = rm_datelogic_detail::default();
    let d = &mut x as *mut _;
    let diffs = [
        [0, 1, 0, 0, 0, 0, 0],
        [1, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 1, 0, 0, 0],
        [0, 0, 1, 0, 25, 0, 61],
    ];
    for (y, m, day) in DAYS.iter().take(5) {
        for f in diffs {
            for subtract in [false, true] {
                let v = dt(*y, *m, *day, 12, 30, 0);
                let diff = rm_datelogic_difference {
                    years: f[0],
                    months: f[1],
                    weeks: f[2],
                    days: f[3],
                    hours: f[4],
                    minutes: f[5],
                    seconds: f[6],
                };
                let mut out = rm_datelogic_datetime::default();
                let status = unsafe {
                    rm_datelogic_arithmetic_add_fields(&v, &diff, i32::from(subtract), &mut out, d)
                };
                let i = Instant::from_epoch_seconds(
                    calendar::epoch_seconds(*y, *m, *day, 12, 30, 0).unwrap(),
                )
                .unwrap();
                match arithmetic::add_fields(i, f, subtract) {
                    Ok(r) => {
                        assert_eq!(status, 0);
                        assert_eq!(fields(&out), r.utc_fields());
                    }
                    Err(_) => assert_eq!(status, RM_DATELOGIC_ERROR),
                }
            }
        }
    }
}

//! Null pointers, bad text and short buffers.
use ricemath_datelogic_capi::*;
use std::ptr::{null, null_mut};

const NULL: i32 = RM_DATELOGIC_NULL_POINTER;

fn dt(year: i64, month: i32, day: i32) -> rm_datelogic_datetime {
    rm_datelogic_datetime {
        year,
        month,
        day,
        ..Default::default()
    }
}

#[test]
fn a_null_pointer_gives_the_status_for_each_function() {
    let mut d = rm_datelogic_detail::default();
    let dp: *mut rm_datelogic_detail = &mut d;
    let (mut i, mut l) = (0i32, 0i64);
    let (ip, lp): (*mut i32, *mut i64) = (&mut i, &mut l);
    let mut v = dt(2024, 2, 29);
    let vp: *mut rm_datelogic_datetime = &mut v;
    let diff = rm_datelogic_difference::default();
    let six = [2024i64, 2, 29, 0, 0, 0];
    let mut l2 = 0i64;
    let l2p: *mut i64 = &mut l2;
    let mut n = 0usize;
    let mut buf = [0u8; 40];
    unsafe {
        let all = [
            rm_datelogic_calendar_is_leap_year(2024, null_mut(), dp),
            rm_datelogic_calendar_is_leap_year(2024, ip, null_mut()),
            rm_datelogic_calendar_days_in_year(2024, null_mut(), dp),
            rm_datelogic_calendar_days_in_year(2024, lp, null_mut()),
            rm_datelogic_calendar_days_in_month(2024, 2, null_mut(), dp),
            rm_datelogic_calendar_days_in_month(2024, 2, lp, null_mut()),
            rm_datelogic_calendar_day_number(2024, 2, 29, null_mut(), dp),
            rm_datelogic_calendar_day_number(2024, 2, 29, lp, null_mut()),
            rm_datelogic_calendar_date_of_day_number(1, null_mut(), dp),
            rm_datelogic_calendar_date_of_day_number(1, vp, null_mut()),
            rm_datelogic_calendar_weekday(2024, 2, 29, null_mut(), dp),
            rm_datelogic_calendar_weekday(2024, 2, 29, lp, null_mut()),
            rm_datelogic_calendar_epoch_seconds(null(), lp, dp),
            rm_datelogic_calendar_epoch_seconds(vp, null_mut(), dp),
            rm_datelogic_calendar_epoch_seconds(vp, lp, null_mut()),
            rm_datelogic_calendar_civil_from_epoch(0, null_mut(), dp),
            rm_datelogic_calendar_civil_from_epoch(0, vp, null_mut()),
            rm_datelogic_calendar_is_valid_date_time(null(), ip, dp),
            rm_datelogic_calendar_is_valid_date_time(vp, null_mut(), dp),
            rm_datelogic_calendar_is_valid_date_time(vp, ip, null_mut()),
            rm_datelogic_calendar_is_valid_clock(1, 2, 3, null_mut(), dp),
            rm_datelogic_calendar_is_valid_clock(1, 2, 3, ip, null_mut()),
            rm_datelogic_calendar_day_of_year(2024, 2, 29, null_mut(), dp),
            rm_datelogic_calendar_day_of_year(2024, 2, 29, lp, null_mut()),
            rm_datelogic_compare_compare_fields(null(), 6, six.as_ptr(), 6, ip, dp),
            rm_datelogic_compare_compare_fields(six.as_ptr(), 6, null(), 6, ip, dp),
            rm_datelogic_compare_compare_fields(six.as_ptr(), 6, six.as_ptr(), 6, null_mut(), dp),
            rm_datelogic_compare_compare_fields(six.as_ptr(), 6, six.as_ptr(), 6, ip, null_mut()),
            rm_datelogic_week_weeks_in_year(1, 0, 4, 2024, null_mut(), dp),
            rm_datelogic_week_weeks_in_year(1, 0, 4, 2024, lp, null_mut()),
            rm_datelogic_week_week_pair(1, 0, 4, 2024, 2, 29, null_mut(), l2p, dp),
            rm_datelogic_week_week_pair(1, 0, 4, 2024, 2, 29, lp, null_mut(), dp),
            rm_datelogic_week_week_pair(1, 0, 4, 2024, 2, 29, lp, l2p, null_mut()),
            rm_datelogic_week_week_start(1, 0, 4, 2024, 9, null_mut(), dp),
            rm_datelogic_week_week_start(1, 0, 4, 2024, 9, vp, null_mut()),
            rm_datelogic_arithmetic_add_fields(null(), &diff, 0, vp, dp),
            rm_datelogic_arithmetic_add_fields(vp, null(), 0, vp, dp),
            rm_datelogic_arithmetic_add_fields(vp, &diff, 0, null_mut(), dp),
            rm_datelogic_arithmetic_add_fields(vp, &diff, 0, vp, null_mut()),
            rm_datelogic_instant_parse_shown_utc(null(), 3, vp, dp),
            rm_datelogic_instant_parse_shown_utc(b"x".as_ptr(), 1, null_mut(), dp),
            rm_datelogic_instant_parse_shown_utc(b"x".as_ptr(), 1, vp, null_mut()),
            rm_datelogic_instant_format_shown_utc(null(), buf.as_mut_ptr(), 40, &mut n, dp),
            rm_datelogic_instant_format_shown_utc(vp, null_mut(), 40, &mut n, dp),
            rm_datelogic_instant_format_shown_utc(vp, buf.as_mut_ptr(), 40, null_mut(), dp),
            rm_datelogic_instant_format_shown_utc(vp, buf.as_mut_ptr(), 40, &mut n, null_mut()),
        ];
        assert!(all.iter().all(|s| *s == NULL), "{all:?}");
    }
    assert_eq!(d.kind, NULL, "the detail of a null argument has the kind");
}

#[test]
fn bad_utf8_is_its_own_status() {
    let mut d = rm_datelogic_detail::default();
    let mut v = rm_datelogic_datetime::default();
    let bad = [0x32u8, 0xff, 0xfe];
    let status = unsafe { rm_datelogic_instant_parse_shown_utc(bad.as_ptr(), 3, &mut v, &mut d) };
    assert_eq!(status, RM_DATELOGIC_INVALID_UTF8);
    assert_eq!((d.kind, d.argument), (RM_DATELOGIC_INVALID_UTF8, 0));
}

#[test]
fn a_short_buffer_gives_its_status_and_the_length_and_writes_nothing() {
    let mut d = rm_datelogic_detail::default();
    let v = dt(2040, 2, 29);
    let text = "2040-02-29 00:00:00 Etc/UTC";
    let mut buffer = [0xAAu8; 64];
    let mut needed = 0usize;
    let short = text.len() - 1;
    let status = unsafe {
        rm_datelogic_instant_format_shown_utc(&v, buffer.as_mut_ptr(), short, &mut needed, &mut d)
    };
    assert_eq!(status, RM_DATELOGIC_BUFFER_TOO_SMALL);
    assert_eq!(needed, text.len());
    assert!(buffer.iter().all(|b| *b == 0xAA), "nothing is written");
    let status = unsafe {
        rm_datelogic_instant_format_shown_utc(
            &v,
            buffer.as_mut_ptr(),
            text.len(),
            &mut needed,
            &mut d,
        )
    };
    assert_eq!(status, RM_DATELOGIC_OK);
    assert_eq!(&buffer[..text.len()], text.as_bytes());
    assert!(
        buffer[text.len()..].iter().all(|b| *b == 0xAA),
        "the guard bytes stay"
    );
}

#[test]
fn a_typed_error_is_status_four_with_a_reason() {
    let mut d = rm_datelogic_detail::default();
    let mut out = 0i64;
    let status = unsafe { rm_datelogic_calendar_days_in_month(2024, 13, &mut out, &mut d) };
    assert_eq!(status, RM_DATELOGIC_ERROR);
    assert_eq!(d.kind, RM_DATELOGIC_ERROR);
}

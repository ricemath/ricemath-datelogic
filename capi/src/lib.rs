//! The C library of `ricemath-datelogic`, part 1: the shared base and the functions that need no
//! handle.
//!
//! Rules of the base:
//! * Every function gives an `int32_t` status and writes a detail struct (kind, argument, reason).
//! * Text in is a pointer and a length, UTF-8, no zero byte needed. Text out is a buffer of the
//!   caller, its length and the necessary length; a buffer that is too small gives
//!   `RM_DATELOGIC_BUFFER_TOO_SMALL` and nothing is written.
//! * No function gives memory that the caller must free.
//! * A null pointer gives `RM_DATELOGIC_NULL_POINTER`. No panic goes across the boundary.
//! * The library reads no clock, no file and no environment.
//!
//! The header `include/ricemath_datelogic.h` is written from this file by `tools/gen_capi.py`.
#![allow(
    non_camel_case_types,
    clippy::missing_safety_doc,
    clippy::too_many_arguments
)]

use ricemath_datelogic::calendar;
use ricemath_datelogic::error::Error;
use ricemath_datelogic::value::Instant;
use ricemath_datelogic::week::{WeekOneRule, WeekRules};
use std::panic::{AssertUnwindSafe, catch_unwind};

mod dates;
mod events;
mod handles;
mod parsing;
mod surface;
pub use dates::*;
pub use events::*;
pub use handles::*;
pub use parsing::*;
pub use surface::*;

/// The call worked.
pub const RM_DATELOGIC_OK: i32 = 0;
/// A pointer argument was null.
pub const RM_DATELOGIC_NULL_POINTER: i32 = 1;
/// Text in is not UTF-8.
pub const RM_DATELOGIC_INVALID_UTF8: i32 = 2;
/// The buffer of the caller is too small; the necessary length is written.
pub const RM_DATELOGIC_BUFFER_TOO_SMALL: i32 = 3;
/// The library gave a typed error; `reason` is the number of the error.
pub const RM_DATELOGIC_ERROR: i32 = 4;
/// A panic was caught inside the library.
pub const RM_DATELOGIC_PANIC: i32 = 5;

/// Detail of a status: `kind` is the status, `argument` the number (from 0) of the argument that
/// caused it or -1, `reason` the number of the typed error or 0.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct rm_datelogic_detail {
    pub kind: i32,
    pub argument: i32,
    pub reason: i32,
}

/// A date-time value. `offset_seconds` is 0 and `zone_index` is 0 for UTC.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct rm_datelogic_datetime {
    pub year: i64,
    pub month: i32,
    pub day: i32,
    pub hour: i32,
    pub minute: i32,
    pub second: i32,
    pub offset_seconds: i32,
    pub zone_index: i32,
}

/// A difference: the seven fields of the Rust interval (year, month, week, day, hour, minute,
/// second).
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct rm_datelogic_difference {
    pub years: i64,
    pub months: i64,
    pub weeks: i64,
    pub days: i64,
    pub hours: i64,
    pub minutes: i64,
    pub seconds: i64,
}

struct Fail(i32, i32, i32);

type Done = Result<(), Fail>;

fn typed(error: Error) -> Fail {
    Fail(RM_DATELOGIC_ERROR, -1, error as i32)
}

fn input<'a, T>(pointer: *const T, argument: i32) -> Result<&'a T, Fail> {
    // SAFETY: the caller gives null or a pointer to a valid value (see the header).
    unsafe { pointer.as_ref() }.ok_or(Fail(RM_DATELOGIC_NULL_POINTER, argument, 0))
}

fn output<'a, T>(pointer: *mut T, argument: i32) -> Result<&'a mut T, Fail> {
    // SAFETY: the caller gives null or a pointer to writable memory of the type.
    unsafe { pointer.as_mut() }.ok_or(Fail(RM_DATELOGIC_NULL_POINTER, argument, 0))
}

/// Runs `body`, catches a panic and writes the detail.
fn run(detail: *mut rm_datelogic_detail, body: impl FnOnce() -> Done) -> i32 {
    // SAFETY: null is checked; otherwise the caller gives writable memory.
    let Some(detail) = (unsafe { detail.as_mut() }) else {
        return RM_DATELOGIC_NULL_POINTER;
    };
    let Fail(kind, argument, reason) = match catch_unwind(AssertUnwindSafe(body)) {
        Ok(Ok(())) => Fail(RM_DATELOGIC_OK, -1, 0),
        Ok(Err(fail)) => fail,
        Err(_) => Fail(RM_DATELOGIC_PANIC, -1, 0),
    };
    *detail = rm_datelogic_detail {
        kind,
        argument,
        reason,
    };
    kind
}

fn to_instant(value: &rm_datelogic_datetime) -> Result<Instant, Fail> {
    if value.offset_seconds != 0 || value.zone_index != 0 {
        return Err(typed(Error::SetInvalidArguments));
    }
    let seconds = calendar::epoch_seconds(
        value.year,
        value.month.into(),
        value.day.into(),
        value.hour.into(),
        value.minute.into(),
        value.second.into(),
    )
    .map_err(typed)?;
    Instant::from_epoch_seconds(seconds).map_err(typed)
}

fn from_fields(f: [i64; 6]) -> rm_datelogic_datetime {
    let small = |v: i64| i32::try_from(v).unwrap_or(0);
    rm_datelogic_datetime {
        year: f[0],
        month: small(f[1]),
        day: small(f[2]),
        hour: small(f[3]),
        minute: small(f[4]),
        second: small(f[5]),
        offset_seconds: 0,
        zone_index: 0,
    }
}

fn rules(first: i32, kind: i32, n: i32) -> Result<WeekRules, Fail> {
    let n = u8::try_from(n).map_err(|_| typed(Error::SetUnknownOption))?;
    let rule = match kind {
        0 => WeekOneRule::January(n),
        1 => WeekOneRule::Weekday(n),
        2 => WeekOneRule::FirstWeekday,
        _ => return Err(typed(Error::SetUnknownOption)),
    };
    WeekRules::new(first.into(), rule).map_err(typed)
}

/// Writes text to the buffer of the caller. The necessary length is always written.
fn put_text(text: &str, buffer: *mut u8, capacity: usize, needed: *mut usize) -> Done {
    let needed = output(needed, 3)?;
    *needed = text.len();
    let buffer = output(buffer, 1)?;
    if capacity < text.len() {
        return Err(Fail(RM_DATELOGIC_BUFFER_TOO_SMALL, 2, 0));
    }
    // SAFETY: the caller gives `capacity` writable bytes at `buffer`, and `text.len()` fits.
    unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), buffer, text.len()) };
    Ok(())
}

/// Reads text in: pointer and length, UTF-8.
fn get_text<'a>(text: *const u8, length: usize, argument: i32) -> Result<&'a str, Fail> {
    let first = input(text, argument)?;
    // SAFETY: the caller gives `length` readable bytes at `text`.
    let bytes = unsafe { std::slice::from_raw_parts(std::ptr::from_ref(first), length) };
    std::str::from_utf8(bytes).map_err(|_| Fail(RM_DATELOGIC_INVALID_UTF8, argument, 0))
}

/// `calendar::is_leap_year`: writes 1 or 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_calendar_is_leap_year(
    year: i64,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        *output(out, 1)? = i32::from(calendar::is_leap_year(year));
        Ok(())
    })
}

/// `calendar::days_in_year`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_calendar_days_in_year(
    year: i64,
    out: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        *output(out, 1)? = calendar::days_in_year(year).into();
        Ok(())
    })
}

/// `calendar::days_in_month`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_calendar_days_in_month(
    year: i64,
    month: i64,
    out: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let out = output(out, 2)?;
        *out = calendar::days_in_month(year, month).map_err(typed)?.into();
        Ok(())
    })
}

/// `calendar::day_number`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_calendar_day_number(
    year: i64,
    month: i64,
    day: i64,
    out: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let out = output(out, 3)?;
        *out = calendar::day_number(year, month, day).map_err(typed)?;
        Ok(())
    })
}

/// `calendar::date_of_day_number`: writes year, month and day to `out` (a date-time at 00:00:00).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_calendar_date_of_day_number(
    number: i64,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let out = output(out, 1)?;
        let (y, m, d) = calendar::date_of_day_number(number).map_err(typed)?;
        *out = from_fields([y, m, d, 0, 0, 0]);
        Ok(())
    })
}

/// `calendar::days_in_all_months`: writes 12 lengths to `out` (an array of 12 `uint32_t`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_calendar_days_in_all_months(
    year: i64,
    out: *mut u32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        if out.is_null() {
            return Err(Fail(RM_DATELOGIC_NULL_POINTER, 1, 0));
        }
        let lengths = calendar::days_in_all_months(year);
        // SAFETY: the caller gives an array of 12 `uint32_t` (see the header).
        unsafe { std::ptr::copy_nonoverlapping(lengths.as_ptr(), out, 12) };
        Ok(())
    })
}

/// `calendar::expand_short_year`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_calendar_expand_short_year(
    two_digits: i64,
    current_year: i64,
    out: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let out = output(out, 2)?;
        *out = calendar::expand_short_year(two_digits, current_year).map_err(typed)?;
        Ok(())
    })
}

/// `calendar::date_of_ordinal`: writes month and day.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_calendar_date_of_ordinal(
    year: i64,
    ordinal: i64,
    out_month: *mut i64,
    out_day: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let m = output(out_month, 2)?;
        let d = output(out_day, 3)?;
        (*m, *d) = calendar::date_of_ordinal(year, ordinal).map_err(typed)?;
        Ok(())
    })
}

/// `calendar::nth_weekday`: `month` 0 means no month (the whole year). Writes `out_found` 1 and
/// the date, or `out_found` 0 when the weekday does not exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_calendar_nth_weekday(
    year: i64,
    n: i64,
    weekday_number: i64,
    month: i64,
    out_found: *mut i32,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let found = output(out_found, 4)?;
        let out = output(out, 5)?;
        let month = if month == 0 { None } else { Some(month) };
        match calendar::nth_weekday(year, n, weekday_number, month).map_err(typed)? {
            Some((y, m, d)) => {
                *found = 1;
                *out = from_fields([y, m, d, 0, 0, 0]);
            }
            None => *found = 0,
        }
        Ok(())
    })
}

/// `calendar::weekday`: 1 (Monday) to 7 (Sunday).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_calendar_weekday(
    year: i64,
    month: i64,
    day: i64,
    out: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let out = output(out, 3)?;
        *out = calendar::weekday(year, month, day).map_err(typed)?.into();
        Ok(())
    })
}

/// `calendar::epoch_seconds` (and `Instant::epoch_seconds`): the value must be in UTC.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_calendar_epoch_seconds(
    value: *const rm_datelogic_datetime,
    out: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let value = input(value, 0)?;
        let out = output(out, 1)?;
        *out = to_instant(value)?.epoch_seconds();
        Ok(())
    })
}

/// `calendar::civil_from_epoch` (and `Instant::from_epoch_seconds`, `Instant::utc_fields`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_calendar_civil_from_epoch(
    seconds: i64,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let out = output(out, 1)?;
        *out = from_fields(calendar::civil_from_epoch(seconds).map_err(typed)?);
        Ok(())
    })
}

/// `calendar::is_valid_date_time`: writes 1 or 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_calendar_is_valid_date_time(
    value: *const rm_datelogic_datetime,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let v = input(value, 0)?;
        let out = output(out, 1)?;
        *out = i32::from(calendar::is_valid_date_time(
            v.year,
            v.month.into(),
            v.day.into(),
            v.hour.into(),
            v.minute.into(),
            v.second.into(),
        ));
        Ok(())
    })
}

/// `calendar::is_valid_clock`: writes 1 or 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_calendar_is_valid_clock(
    hour: i64,
    minute: i64,
    second: i64,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        *output(out, 3)? = i32::from(calendar::is_valid_clock(hour, minute, second));
        Ok(())
    })
}

/// `calendar::day_of_year`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_calendar_day_of_year(
    year: i64,
    month: i64,
    day: i64,
    out: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let out = output(out, 3)?;
        *out = calendar::day_of_year(year, month, day)
            .map_err(typed)?
            .into();
        Ok(())
    })
}

/// `compare::compare_fields`: each side is `length` values of year, month, day, hour, minute,
/// second. Writes -1, 0 or 1.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_compare_compare_fields(
    left: *const i64,
    left_length: usize,
    right: *const i64,
    right_length: usize,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let l = input(left, 0)?;
        let r = input(right, 2)?;
        let out = output(out, 4)?;
        // SAFETY: the caller gives the stated number of readable values.
        let (l, r) = unsafe {
            (
                std::slice::from_raw_parts(std::ptr::from_ref(l), left_length),
                std::slice::from_raw_parts(std::ptr::from_ref(r), right_length),
            )
        };
        *out = ricemath_datelogic::compare::compare_fields(l, r).map_err(typed)?;
        Ok(())
    })
}

/// `WeekRules::weeks_in_year`. `rule_kind` is 0 (January N), 1 (weekday N of January) or 2 (first
/// weekday); `rule_n` is the N.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_week_weeks_in_year(
    first_weekday: i32,
    rule_kind: i32,
    rule_n: i32,
    year: i64,
    out: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let out = output(out, 4)?;
        *out = rules(first_weekday, rule_kind, rule_n)?
            .weeks_in_year(year)
            .map_err(typed)?;
        Ok(())
    })
}

/// `WeekRules::week_pair`: writes week year and week.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_week_week_pair(
    first_weekday: i32,
    rule_kind: i32,
    rule_n: i32,
    year: i64,
    month: i64,
    day: i64,
    out_week_year: *mut i64,
    out_week: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let wy = output(out_week_year, 6)?;
        let w = output(out_week, 7)?;
        (*wy, *w) = rules(first_weekday, rule_kind, rule_n)?
            .week_pair(year, month, day)
            .map_err(typed)?;
        Ok(())
    })
}

/// `WeekRules::week_start`: writes the date of the first day of the week (at 00:00:00).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_week_week_start(
    first_weekday: i32,
    rule_kind: i32,
    rule_n: i32,
    week_year: i64,
    week: i64,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let out = output(out, 5)?;
        let (y, m, d) = rules(first_weekday, rule_kind, rule_n)?
            .week_start(week_year, week)
            .map_err(typed)?;
        *out = from_fields([y, m, d, 0, 0, 0]);
        Ok(())
    })
}

/// `arithmetic::add_fields`: adds (or, with `subtract` not 0, subtracts) a difference.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_arithmetic_add_fields(
    value: *const rm_datelogic_datetime,
    difference: *const rm_datelogic_difference,
    subtract: i32,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let v = input(value, 0)?;
        let f = input(difference, 1)?;
        let out = output(out, 3)?;
        let fields = [
            f.years, f.months, f.weeks, f.days, f.hours, f.minutes, f.seconds,
        ];
        let result =
            ricemath_datelogic::arithmetic::add_fields(to_instant(v)?, fields, subtract != 0)
                .map_err(typed)?;
        *out = from_fields(result.utc_fields());
        Ok(())
    })
}

/// `Instant::parse_shown_utc`: reads `YYYY-MM-DD HH:MM:SS Etc/UTC`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_instant_parse_shown_utc(
    text: *const u8,
    text_length: usize,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let text = get_text(text, text_length, 0)?;
        let out = output(out, 2)?;
        *out = from_fields(Instant::parse_shown_utc(text).map_err(typed)?.utc_fields());
        Ok(())
    })
}

/// Writes the shown form `YYYY-MM-DD HH:MM:SS Etc/UTC` of a value (a helper of the C library).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_instant_format_shown_utc(
    value: *const rm_datelogic_datetime,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let f = to_instant(input(value, 0)?)?.utc_fields();
        let text = format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02} Etc/UTC",
            f[0], f[1], f[2], f[3], f[4], f[5]
        );
        put_text(&text, buffer, capacity, needed)
    })
}

//! Part 3 of the C library: edge calendar, week, arithmetic, compare and interval functions.
//!
//! An interval is a `rm_datelogic_difference` with a `mode` (0 standard, 1 business) and a `kind`
//! (0 exact, 1 semi, 2 approx, 3 estimated). A schedule is the two numbers `day_seconds` and
//! `week_days`. A week configuration is the three numbers `first_weekday`, `rule_kind`, `rule_n`.

use super::*;
use ricemath_datelogic::arithmetic::{self, CalcMode};
use ricemath_datelogic::compare;
use ricemath_datelogic::edge_calendar;
use ricemath_datelogic::interval::{Calc, Interval, Kind, Mode, ParseOptions, Schedule};
use ricemath_datelogic::language::WordTable;

fn six(v: &rm_datelogic_datetime) -> [i64; 6] {
    [
        v.year,
        v.month.into(),
        v.day.into(),
        v.hour.into(),
        v.minute.into(),
        v.second.into(),
    ]
}

fn seven(d: &rm_datelogic_difference) -> [i64; 7] {
    [
        d.years, d.months, d.weeks, d.days, d.hours, d.minutes, d.seconds,
    ]
}

fn unseven(f: [i64; 7]) -> rm_datelogic_difference {
    rm_datelogic_difference {
        years: f[0],
        months: f[1],
        weeks: f[2],
        days: f[3],
        hours: f[4],
        minutes: f[5],
        seconds: f[6],
    }
}

fn bad_option() -> Fail {
    typed(Error::SetUnknownOption)
}

fn mode_of(mode: i32) -> Result<Mode, Fail> {
    match mode {
        0 => Ok(Mode::Standard),
        1 => Ok(Mode::Business),
        _ => Err(bad_option()),
    }
}

fn kind_of(kind: i32) -> Result<Kind, Fail> {
    match kind {
        0 => Ok(Kind::Exact),
        1 => Ok(Kind::Semi),
        2 => Ok(Kind::Approx),
        3 => Ok(Kind::Estimated),
        _ => Err(bad_option()),
    }
}

fn kind_number(kind: Kind) -> i32 {
    match kind {
        Kind::Exact => 0,
        Kind::Semi => 1,
        Kind::Approx => 2,
        Kind::Estimated => 3,
    }
}

fn mode_number(mode: Mode) -> i32 {
    i32::from(mode == Mode::Business)
}

pub(crate) fn interval_of(
    d: *const rm_datelogic_difference,
    mode: i32,
    kind: i32,
    arg: i32,
) -> Result<Interval, Fail> {
    let d = input(d, arg)?;
    Interval::new(seven(d), mode_of(mode)?, kind_of(kind)?).map_err(typed)
}

pub(crate) fn schedule_of(day_seconds: i64, week_days: i64) -> Result<Schedule, Fail> {
    Schedule::new(day_seconds, week_days).map_err(typed)
}

fn calc_number(name: &str, table: &[&str]) -> i32 {
    table
        .iter()
        .position(|n| *n == name)
        .map_or(-1, |i| i as i32)
}

/// `edge_calendar::civil_fields`: reads `Y-M-D` or `Y-M-D h:m:s`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_edge_calendar_civil_fields(
    text: *const u8,
    text_length: usize,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let text = get_text(text, text_length, 0)?;
        let out = output(out, 2)?;
        *out = from_fields(edge_calendar::civil_fields(text).map_err(typed)?);
        Ok(())
    })
}

/// `edge_calendar::weekday_name`: writes the English name of the weekday 1 to 7.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_edge_calendar_weekday_name(
    number: i64,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let name = edge_calendar::weekday_name(number).map_err(typed)?;
        put_text(name, buffer, capacity, needed)
    })
}

/// `edge_calendar::weekday_number`: writes the number 1 to 7 of a weekday name.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_edge_calendar_weekday_number(
    name: *const u8,
    name_length: usize,
    out: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let name = get_text(name, name_length, 0)?;
        *output(out, 2)? = edge_calendar::weekday_number(name).map_err(typed)?;
        Ok(())
    })
}

/// `edge_calendar::shown`: writes the date, and with `with_clock` not 0 the clock.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_edge_calendar_shown(
    value: *const rm_datelogic_datetime,
    with_clock: i32,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let text = edge_calendar::shown(six(input(value, 0)?), with_clock != 0);
        put_text(&text, buffer, capacity, needed)
    })
}

/// `edge_calendar::ordinal_date`: `found` is 0 when there is no such day; `has_fraction` is 1
/// when the day number has a fraction.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_edge_calendar_ordinal_date(
    year: i64,
    day: f64,
    out: *mut rm_datelogic_datetime,
    found: *mut i32,
    has_fraction: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let (out, found, frac) = (output(out, 2)?, output(found, 3)?, output(has_fraction, 4)?);
        let result = edge_calendar::ordinal_date(year, day).map_err(typed)?;
        *found = i32::from(result.is_some());
        if let Some((fields, fraction)) = result {
            *out = from_fields(fields);
            *frac = i32::from(fraction);
        }
        Ok(())
    })
}

/// `edge_calendar::numbered_day`: `found` is 0 when the number has no date.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_edge_calendar_numbered_day(
    number: i64,
    out: *mut rm_datelogic_datetime,
    found: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let (out, found) = (output(out, 1)?, output(found, 2)?);
        let result = edge_calendar::numbered_day(number);
        *found = i32::from(result.is_some());
        if let Some(fields) = result {
            *out = from_fields(fields);
        }
        Ok(())
    })
}

/// `edge_calendar::numbered_weekday`: `found` is 0 when there is no such day.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_edge_calendar_numbered_weekday(
    year: i64,
    month: i64,
    weekday: i64,
    occurrence: i64,
    out: *mut rm_datelogic_datetime,
    found: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let (out, found) = (output(out, 4)?, output(found, 5)?);
        let result =
            edge_calendar::numbered_weekday(year, month, weekday, occurrence).map_err(typed)?;
        *found = i32::from(result.is_some());
        if let Some(fields) = result {
            *out = from_fields(fields);
        }
        Ok(())
    })
}

/// `edge_calendar::week_text`: writes `<week year> week <week>`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_edge_calendar_week_text(
    first_weekday: i32,
    rule_kind: i32,
    rule_n: i32,
    value: *const rm_datelogic_datetime,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let r = rules(first_weekday, rule_kind, rule_n)?;
        let text = edge_calendar::week_text(&r, six(input(value, 3)?)).map_err(typed)?;
        put_text(&text, buffer, capacity, needed)
    })
}

/// `edge_calendar::week_start_fields`: writes the first day of a week at 00:00:00.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_edge_calendar_week_start_fields(
    first_weekday: i32,
    rule_kind: i32,
    rule_n: i32,
    year: i64,
    week: i64,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let out = output(out, 5)?;
        let r = rules(first_weekday, rule_kind, rule_n)?;
        *out = from_fields(edge_calendar::week_start_fields(&r, year, week).map_err(typed)?);
        Ok(())
    })
}

/// `WeekOneRule::parse`: writes the `rule_kind` (0, 1 or 2) and `rule_n` of a rule name.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_week_weekonerule_parse(
    text: *const u8,
    text_length: usize,
    out_kind: *mut i32,
    out_n: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let text = get_text(text, text_length, 0)?;
        let (k, n) = (output(out_kind, 2)?, output(out_n, 3)?);
        (*k, *n) = match WeekOneRule::parse(text).map_err(typed)? {
            WeekOneRule::January(n) => (0, n.into()),
            WeekOneRule::Weekday(n) => (1, n.into()),
            WeekOneRule::FirstWeekday => (2, 0),
        };
        Ok(())
    })
}

/// `WeekRules::week_year_start_number`: writes the day number of the first day of week one.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_week_weekrules_week_year_start_number(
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
            .week_year_start_number(year)
            .map_err(typed)?;
        Ok(())
    })
}

/// `WeekRules::week_year_start`: writes the date of the first day of week one.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_week_weekrules_week_year_start(
    first_weekday: i32,
    rule_kind: i32,
    rule_n: i32,
    year: i64,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let out = output(out, 4)?;
        let (y, m, d) = rules(first_weekday, rule_kind, rule_n)?
            .week_year_start(year)
            .map_err(typed)?;
        *out = from_fields([y, m, d, 0, 0, 0]);
        Ok(())
    })
}

/// `WeekRules::week_in_calendar_year`: writes the week number in the calendar year.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_week_weekrules_week_in_calendar_year(
    first_weekday: i32,
    rule_kind: i32,
    rule_n: i32,
    year: i64,
    month: i64,
    day: i64,
    out: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let out = output(out, 6)?;
        *out = rules(first_weekday, rule_kind, rule_n)?
            .week_in_calendar_year(year, month, day)
            .map_err(typed)?;
        Ok(())
    })
}

/// `arithmetic::add_interval`: the interval has the standard mode and the type `kind`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_arithmetic_add_interval(
    value: *const rm_datelogic_datetime,
    difference: *const rm_datelogic_difference,
    kind: i32,
    subtract: i32,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let v = to_instant(input(value, 0)?)?;
        let i = interval_of(difference, 0, kind, 1)?;
        let out = output(out, 4)?;
        let r = arithmetic::add_interval(v, &i, subtract != 0).map_err(typed)?;
        *out = from_fields(r.utc_fields());
        Ok(())
    })
}

/// `arithmetic::invert_interval`: the date that, with the interval added, gives `value`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_arithmetic_invert_interval(
    value: *const rm_datelogic_datetime,
    difference: *const rm_datelogic_difference,
    kind: i32,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let v = to_instant(input(value, 0)?)?;
        let i = interval_of(difference, 0, kind, 1)?;
        let out = output(out, 3)?;
        *out = from_fields(
            arithmetic::invert_interval(v, &i)
                .map_err(typed)?
                .utc_fields(),
        );
        Ok(())
    })
}

/// `arithmetic::add_business`: the interval has the business mode.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_arithmetic_add_business(
    value: *const rm_datelogic_datetime,
    difference: *const rm_datelogic_difference,
    kind: i32,
    subtract: i32,
    day_start: i64,
    day_seconds: i64,
    week_days: i64,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let v = to_instant(input(value, 0)?)?;
        let i = interval_of(difference, 1, kind, 1)?;
        let s = schedule_of(day_seconds, week_days)?;
        let out = output(out, 7)?;
        let r = arithmetic::add_business(v, &i, subtract != 0, day_start, &s).map_err(typed)?;
        *out = from_fields(r.utc_fields());
        Ok(())
    })
}

/// `arithmetic::invert_business`: the business-time inverse of `add_business`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_arithmetic_invert_business(
    value: *const rm_datelogic_datetime,
    difference: *const rm_datelogic_difference,
    kind: i32,
    day_start: i64,
    day_seconds: i64,
    week_days: i64,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let v = to_instant(input(value, 0)?)?;
        let i = interval_of(difference, 1, kind, 1)?;
        let s = schedule_of(day_seconds, week_days)?;
        let out = output(out, 6)?;
        let r = arithmetic::invert_business(v, &i, day_start, &s).map_err(typed)?;
        *out = from_fields(r.utc_fields());
        Ok(())
    })
}

/// `CalcMode::from_name`: writes 0 exact, 1 semi, 2 approx, 3 business, 4 bsemi, 5 bapprox, or
/// -1 for an unknown name.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_arithmetic_calcmode_from_name(
    name: *const u8,
    name_length: usize,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let name = get_text(name, name_length, 0)?;
        let out = output(out, 2)?;
        let names = ["exact", "semi", "approx", "business", "bsemi", "bapprox"];
        *out = match CalcMode::from_name(name) {
            Some(_) => calc_number(name, &names),
            None => -1,
        };
        Ok(())
    })
}

fn calcmode(number: i32) -> Result<CalcMode, Fail> {
    [
        CalcMode::Exact,
        CalcMode::Semi,
        CalcMode::Approx,
        CalcMode::Business,
        CalcMode::BusinessSemi,
        CalcMode::BusinessApprox,
    ]
    .get(usize::try_from(number).map_err(|_| bad_option())?)
    .copied()
    .ok_or_else(bad_option)
}

/// `arithmetic::difference`: `calc_mode` is the number of `CalcMode::from_name`. Writes the
/// fields and the mode (0 or 1) of the interval.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_arithmetic_difference(
    from: *const rm_datelogic_datetime,
    to: *const rm_datelogic_datetime,
    calc_mode: i32,
    day_start: i64,
    day_seconds: i64,
    week_days: i64,
    out: *mut rm_datelogic_difference,
    out_mode: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let a = to_instant(input(from, 0)?)?;
        let b = to_instant(input(to, 1)?)?;
        let m = calcmode(calc_mode)?;
        let s = schedule_of(day_seconds, week_days)?;
        let (out, out_mode) = (output(out, 6)?, output(out_mode, 7)?);
        let i = arithmetic::difference(a, b, m, &s, day_start).map_err(typed)?;
        *out = unseven(i.fields());
        *out_mode = mode_number(i.mode());
        Ok(())
    })
}

/// `arithmetic::check_size`: status OK when no field is too large.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_arithmetic_check_size(
    difference: *const rm_datelogic_difference,
    kind: i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let i = interval_of(difference, 0, kind, 0)?;
        arithmetic::check_size(&i).map_err(typed)
    })
}

/// `arithmetic::range_interrupts`: writes 1 or 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_arithmetic_range_interrupts(
    difference: *const rm_datelogic_difference,
    kind: i32,
    subtract: i32,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let i = interval_of(difference, 0, kind, 0)?;
        *output(out, 3)? = i32::from(arithmetic::range_interrupts(&i, subtract != 0));
        Ok(())
    })
}

/// `arithmetic::civil`: the calculation of a function name on two texts; writes the text.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_arithmetic_civil(
    function: *const u8,
    function_length: usize,
    left: *const u8,
    left_length: usize,
    right: *const u8,
    right_length: usize,
    subtract: i32,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let f = get_text(function, function_length, 0)?;
        let l = get_text(left, left_length, 2)?;
        let r = get_text(right, right_length, 4)?;
        let text = arithmetic::civil(f, l, r, subtract != 0).map_err(typed)?;
        put_text(&text, buffer, capacity, needed)
    })
}

/// `compare::compare_durations`: writes -1, 0 or 1.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_compare_compare_durations(
    left: *const rm_datelogic_difference,
    right: *const rm_datelogic_difference,
    mode: i32,
    kind: i32,
    day_seconds: i64,
    week_days: i64,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let l = interval_of(left, mode, kind, 0)?;
        let r = interval_of(right, mode, kind, 1)?;
        let s = schedule_of(day_seconds, week_days)?;
        *output(out, 6)? = compare::compare_durations(&l, &r, &s).map_err(typed)?;
        Ok(())
    })
}

/// `compare::compare_texts`: reads both texts with the settings and its language; writes -1, 0
/// or 1.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_compare_compare_texts(
    left: *const u8,
    left_length: usize,
    right: *const u8,
    right_length: usize,
    settings: *const rm_datelogic_settings,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let l = get_text(left, left_length, 0)?;
        let r = get_text(right, right_length, 2)?;
        let s = input(settings, 4)?;
        let out = output(out, 5)?;
        let words = WordTable::selected(&s.ctx.get("language").unwrap_or_default());
        *out = compare::compare_texts(l, r, &s.ctx, &words).map_err(typed)?;
        Ok(())
    })
}

/// `Calc::from_name`: writes 0 exact, 1 semi, 2 approx, or -1 for an unknown name.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_interval_calc_from_name(
    name: *const u8,
    name_length: usize,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let name = get_text(name, name_length, 0)?;
        *output(out, 2)? = match Calc::from_name(name) {
            Some(_) => calc_number(name, &["exact", "semi", "approx"]),
            None => -1,
        };
        Ok(())
    })
}

/// `Mode::name`: writes `standard` or `business`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_interval_mode_name(
    mode: i32,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        put_text(mode_of(mode)?.name(), buffer, capacity, needed)
    })
}

/// `Kind::name`: writes the name of the type 0 to 3.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_interval_kind_name(
    kind: i32,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        put_text(kind_of(kind)?.name(), buffer, capacity, needed)
    })
}

/// `Kind::from_name`: writes the type 0 to 3 of a name, or -1 for an unknown name.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_interval_kind_from_name(
    name: *const u8,
    name_length: usize,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let name = get_text(name, name_length, 0)?;
        *output(out, 2)? = Kind::from_name(name).map_or(-1, kind_number);
        Ok(())
    })
}

/// `Interval::field_text`: writes the seven fields as text.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_interval_interval_field_text(
    difference: *const rm_datelogic_difference,
    mode: i32,
    kind: i32,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let i = interval_of(difference, mode, kind, 0)?;
        put_text(&i.field_text(), buffer, capacity, needed)
    })
}

/// `Interval::text`: writes the text of the interval.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_interval_interval_text(
    difference: *const rm_datelogic_difference,
    mode: i32,
    kind: i32,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let i = interval_of(difference, mode, kind, 0)?;
        put_text(&i.text(), buffer, capacity, needed)
    })
}

/// `Interval::text_carry`: writes the text of the interval with a carried sign.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_interval_interval_text_carry(
    difference: *const rm_datelogic_difference,
    mode: i32,
    kind: i32,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let i = interval_of(difference, mode, kind, 0)?;
        put_text(&i.text_carry(), buffer, capacity, needed)
    })
}

/// `Interval::normalized`: writes the normalized fields.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_interval_interval_normalized(
    difference: *const rm_datelogic_difference,
    mode: i32,
    kind: i32,
    day_seconds: i64,
    week_days: i64,
    out: *mut rm_datelogic_difference,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let i = interval_of(difference, mode, kind, 0)?;
        let s = schedule_of(day_seconds, week_days)?;
        *output(out, 5)? = unseven(i.normalized(&s).map_err(typed)?.fields());
        Ok(())
    })
}

/// `Interval::length_seconds`: writes the length; a length that does not fit in 64 bits gives a
/// typed error.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_interval_interval_length_seconds(
    difference: *const rm_datelogic_difference,
    mode: i32,
    kind: i32,
    day_seconds: i64,
    week_days: i64,
    out: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let i = interval_of(difference, mode, kind, 0)?;
        let s = schedule_of(day_seconds, week_days)?;
        let out = output(out, 5)?;
        *out =
            i64::try_from(i.length_seconds(&s)).map_err(|_| typed(Error::SetInvalidArguments))?;
        Ok(())
    })
}

/// `Interval::convert`: writes the fields and the type of the converted interval.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_interval_interval_convert(
    difference: *const rm_datelogic_difference,
    mode: i32,
    kind: i32,
    to_kind: i32,
    day_seconds: i64,
    week_days: i64,
    out: *mut rm_datelogic_difference,
    out_kind: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let i = interval_of(difference, mode, kind, 0)?;
        let to = kind_of(to_kind)?;
        let s = schedule_of(day_seconds, week_days)?;
        let (out, out_kind) = (output(out, 6)?, output(out_kind, 7)?);
        let c = i.convert(to, &s);
        *out = unseven(c.fields());
        *out_kind = kind_number(c.kind());
        Ok(())
    })
}

/// `Interval::combine`: both intervals have the same mode and type; writes the fields.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_interval_interval_combine(
    left: *const rm_datelogic_difference,
    right: *const rm_datelogic_difference,
    mode: i32,
    kind: i32,
    subtract: i32,
    normalize: i32,
    day_seconds: i64,
    week_days: i64,
    out: *mut rm_datelogic_difference,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let l = interval_of(left, mode, kind, 0)?;
        let r = interval_of(right, mode, kind, 1)?;
        let s = schedule_of(day_seconds, week_days)?;
        let out = output(out, 8)?;
        let c = l
            .combine(&r, subtract != 0, normalize != 0, &s)
            .map_err(typed)?;
        *out = unseven(c.fields());
        Ok(())
    })
}

/// `Interval::compare`: writes -1, 0 or 1.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_interval_interval_compare(
    left: *const rm_datelogic_difference,
    right: *const rm_datelogic_difference,
    mode: i32,
    kind: i32,
    day_seconds: i64,
    week_days: i64,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let l = interval_of(left, mode, kind, 0)?;
        let r = interval_of(right, mode, kind, 1)?;
        let s = schedule_of(day_seconds, week_days)?;
        *output(out, 6)? = l.compare(&r, &s).map_err(typed)?;
        Ok(())
    })
}

/// `Interval::render`: writes the interval in a pattern.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_interval_interval_render(
    difference: *const rm_datelogic_difference,
    mode: i32,
    kind: i32,
    pattern: *const u8,
    pattern_length: usize,
    day_seconds: i64,
    week_days: i64,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let i = interval_of(difference, mode, kind, 0)?;
        let p = get_text(pattern, pattern_length, 3)?;
        let s = schedule_of(day_seconds, week_days)?;
        put_text(&i.render(p, &s), buffer, capacity, needed)
    })
}

/// `Interval::render_with`: like `render`, with `calc` (0 exact, 1 semi, 2 approx) and `decimals`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_interval_interval_render_with(
    difference: *const rm_datelogic_difference,
    mode: i32,
    kind: i32,
    pattern: *const u8,
    pattern_length: usize,
    day_seconds: i64,
    week_days: i64,
    calc: i32,
    decimals: usize,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let i = interval_of(difference, mode, kind, 0)?;
        let p = get_text(pattern, pattern_length, 3)?;
        let s = schedule_of(day_seconds, week_days)?;
        let c = match calc {
            0 => Calc::Exact,
            1 => Calc::Semi,
            2 => Calc::Approx,
            _ => return Err(bad_option()),
        };
        put_text(&i.render_with(p, &s, c, decimals), buffer, capacity, needed)
    })
}

fn parse_options(mode_word: &str, no_normalize: i32, kind: i32) -> Result<ParseOptions, Fail> {
    Ok(ParseOptions {
        mode_word: (!mode_word.is_empty()).then(|| mode_word.to_string()),
        no_normalize: no_normalize != 0,
        kind: if kind < 0 { None } else { Some(kind_of(kind)?) },
    })
}

/// `Interval::parse`: `mode_word` is the older mode word (empty for none); `kind` is -1 or a
/// type to select. Writes the fields, the mode and the type.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_interval_interval_parse(
    text: *const u8,
    text_length: usize,
    mode_word: *const u8,
    mode_word_length: usize,
    no_normalize: i32,
    kind: i32,
    day_seconds: i64,
    week_days: i64,
    out: *mut rm_datelogic_difference,
    out_mode: *mut i32,
    out_kind: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let t = get_text(text, text_length, 0)?;
        let w = get_text(mode_word, mode_word_length, 2)?;
        let o = parse_options(w, no_normalize, kind)?;
        let s = schedule_of(day_seconds, week_days)?;
        let (out, m, k) = (output(out, 8)?, output(out_mode, 9)?, output(out_kind, 10)?);
        let i = Interval::parse(t, &o, &s).map_err(typed)?;
        (*out, *m, *k) = (
            unseven(i.fields()),
            mode_number(i.mode()),
            kind_number(i.kind()),
        );
        Ok(())
    })
}

/// `Interval::parse_words`: like `parse`, with the words of the language of the settings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_interval_interval_parse_words(
    text: *const u8,
    text_length: usize,
    mode_word: *const u8,
    mode_word_length: usize,
    no_normalize: i32,
    kind: i32,
    day_seconds: i64,
    week_days: i64,
    settings: *const rm_datelogic_settings,
    out: *mut rm_datelogic_difference,
    out_mode: *mut i32,
    out_kind: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let t = get_text(text, text_length, 0)?;
        let w = get_text(mode_word, mode_word_length, 2)?;
        let o = parse_options(w, no_normalize, kind)?;
        let s = schedule_of(day_seconds, week_days)?;
        let st = input(settings, 8)?;
        let (out, m, k) = (
            output(out, 9)?,
            output(out_mode, 10)?,
            output(out_kind, 11)?,
        );
        let words = WordTable::selected(&st.ctx.get("language").unwrap_or_default());
        let i = Interval::parse_words(t, &o, &s, &words).map_err(typed)?;
        (*out, *m, *k) = (
            unseven(i.fields()),
            mode_number(i.mode()),
            kind_number(i.kind()),
        );
        Ok(())
    })
}

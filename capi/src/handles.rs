//! Part 2 of the C library: the settings handle, the recurrence handle and the functions that
//! need them.
//!
//! Thread safety: `_new` and `_free` and every setter need exclusive access to the handle. Every
//! other function only reads its handles (it copies what it changes), so any number of threads
//! may call them on the same handles at the same time while no thread calls a setter or `_free`.

use super::*;
use ricemath_datelogic::business::Calendar;
use ricemath_datelogic::format::{Moment, render};
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::parse::parse_date_text;
use ricemath_datelogic::recurrence::{Civil, Env, Field, Recurrence};
use ricemath_datelogic::settings::{Context, RepeatRange};
use ricemath_datelogic::working::{Hours, step};

/// Opaque settings: language, date order, holidays and working day.
pub struct rm_datelogic_settings {
    pub(crate) ctx: Context,
}

/// Opaque recurrence: a frequency, an anchor and bounds.
pub struct rm_datelogic_recurrence {
    pub(crate) rec: Recurrence,
}

pub(crate) fn civil_of(v: &rm_datelogic_datetime) -> Result<Civil, Fail> {
    to_instant(v)?;
    Ok([
        v.year,
        v.month.into(),
        v.day.into(),
        v.hour.into(),
        v.minute.into(),
        v.second.into(),
    ])
}

fn words_of(ctx: &Context) -> WordTable {
    WordTable::selected(&ctx.get("language").unwrap_or_default())
}

pub(crate) fn env_of(ctx: &Context, now: Civil) -> Env {
    let rule =
        ricemath_datelogic::week::WeekOneRule::parse(&ctx.get("weekonerule").unwrap_or_default())
            .unwrap_or(ricemath_datelogic::week::WeekOneRule::January(4));
    let rules = ricemath_datelogic::week::WeekRules::new(ctx.first_weekday().into(), rule)
        .unwrap_or_default();
    let range = match ctx.get("repeatrange").unwrap_or_default().as_str() {
        "year" => RepeatRange::Year,
        "month" => RepeatRange::Month,
        "week" => RepeatRange::Week,
        "day" => RepeatRange::Day,
        "all" => RepeatRange::All,
        _ => RepeatRange::None,
    };
    let (first, last) = ctx.business_week();
    let mut work_week = [false; 7];
    for day in first..=last {
        work_week[usize::from(day) - 1] = true;
    }
    Env {
        rules,
        now,
        range,
        zone: ctx.zone().map(str::to_owned),
        work_week,
        tomorrow_first: ctx.nearest_prefers_later(),
        holidays: None,
        search_limit: 100,
    }
}

pub(crate) fn settings_ref<'a>(h: *const rm_datelogic_settings) -> Result<&'a Context, Fail> {
    settings_in(h)
}

/// The Rust calendar of the settings at the time `now`.
pub(crate) fn calendar_for(ctx: &Context, now: Civil) -> Calendar {
    Calendar::new(ctx.holidays(), ctx, &words_of(ctx), env_of(ctx, now))
}

pub(crate) fn settings_in<'a>(h: *const rm_datelogic_settings) -> Result<&'a Context, Fail> {
    Ok(&input(h, 0)?.ctx)
}

fn settings_mut<'a>(h: *mut rm_datelogic_settings) -> Result<&'a mut Context, Fail> {
    Ok(&mut output(h, 0)?.ctx)
}

fn set(h: *mut rm_datelogic_settings, name: &str, value: &str) -> Done {
    settings_mut(h)?.set(name, value).map_err(typed)?;
    Ok(())
}

fn free_box<T>(h: *mut T, detail: *mut rm_datelogic_detail) -> i32 {
    run(detail, || {
        output(h, 0)?;
        // SAFETY: the pointer came from `Box::into_raw` in `_new` and the caller frees it once.
        drop(unsafe { Box::from_raw(h) });
        Ok(())
    })
}

/// Makes a settings handle (fixed defaults: English, UTC, working day 09:00 to 17:00). Free it
/// with `rm_datelogic_settings_context_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_settings_context_new(
    out: *mut *mut rm_datelogic_settings,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        *output(out, 0)? = Box::into_raw(Box::new(rm_datelogic_settings {
            ctx: Context::fixed(),
        }));
        Ok(())
    })
}

/// Frees a settings handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_settings_context_free(
    handle: *mut rm_datelogic_settings,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    free_box(handle, detail)
}

/// Sets the language (English name or code, for example `French`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_settings_set_language(
    handle: *mut rm_datelogic_settings,
    text: *const u8,
    text_length: usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let text = get_text(text, text_length, 1)?;
        set(handle, "language", text)
    })
}

/// Sets the numeric date order: not 0 for month first (US), 0 for day first.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_settings_set_date_order(
    handle: *mut rm_datelogic_settings,
    us_order: i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        set(
            handle,
            "numericdateorder",
            if us_order != 0 { "US" } else { "other" },
        )
    })
}

/// Adds a holiday: a date text and a name.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_settings_context_add_holiday(
    handle: *mut rm_datelogic_settings,
    date: *const u8,
    date_length: usize,
    name: *const u8,
    name_length: usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let date = get_text(date, date_length, 1)?;
        let name = get_text(name, name_length, 3)?;
        settings_mut(handle)?.add_holiday(date, name);
        Ok(())
    })
}

/// Sets the working day, in seconds from midnight (0 to 86399, start before end).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_settings_set_working_day(
    handle: *mut rm_datelogic_settings,
    start_seconds: i32,
    end_seconds: i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let clock = |s: i32| format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60);
        if !(0..86_400).contains(&start_seconds) || !(0..86_400).contains(&end_seconds) {
            return Err(typed(Error::SetInvalidArguments));
        }
        set(handle, "businessdaystart", &clock(start_seconds))?;
        set(handle, "businessdayend", &clock(end_seconds))
    })
}

/// `parse::parse_date_text`: reads a date text (also relative words) in the language and date
/// order of the settings. `today` is the present date, an argument. Writes the date at 00:00:00,
/// or at 23:59:59 for a text that means the end of the day.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_parse_parse_date_text(
    handle: *const rm_datelogic_settings,
    text: *const u8,
    text_length: usize,
    today: *const rm_datelogic_datetime,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let ctx = settings_in(handle)?;
        let text = get_text(text, text_length, 1)?;
        let c = civil_of(input(today, 3)?)?;
        let out = output(out, 4)?;
        let parsed =
            parse_date_text(text, [c[0], c[1], c[2]], ctx, &words_of(ctx)).map_err(typed)?;
        let [y, m, d] = parsed.date;
        *out = if parsed.end_of_day {
            from_fields([y, m, d, 23, 59, 59])
        } else {
            from_fields([y, m, d, 0, 0, 0])
        };
        Ok(())
    })
}

/// `format::render`: writes a date-time (in UTC) by a pattern, in the language of the settings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_format_render(
    handle: *const rm_datelogic_settings,
    value: *const rm_datelogic_datetime,
    pattern: *const u8,
    pattern_length: usize,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let ctx = settings_in(handle)?;
        let v = input(value, 1)?;
        let pattern = get_text(pattern, pattern_length, 2)?;
        let moment = Moment {
            fields: civil_of(v)?,
            utc: to_instant(v)?.epoch_seconds(),
            utoff: 0,
            is_dst: false,
            abbreviation: "UTC".to_string(),
            current_standard: None,
        };
        let text = render(pattern, &moment, ctx, &words_of(ctx));
        put_text(&text, buffer, capacity, needed)
    })
}

/// `working::step`: moves a date-time by `days` working days (the working week and holidays of
/// the settings), forward or, with `backward` not 0, backward.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_working_step(
    handle: *const rm_datelogic_settings,
    value: *const rm_datelogic_datetime,
    days: i64,
    backward: i32,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let ctx = settings_in(handle)?;
        let c = civil_of(input(value, 1)?)?;
        let out = output(out, 4)?;
        let calendar = Calendar::new(ctx.holidays(), ctx, &words_of(ctx), env_of(ctx, c));
        let f = step(
            &calendar,
            Hours::from_context(ctx),
            c,
            days,
            backward != 0,
            false,
        )
        .map_err(typed)?;
        *out = from_fields(f);
        Ok(())
    })
}

/// Makes an empty recurrence handle. Free it with `rm_datelogic_recurrence_recurrence_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_recurrence_recurrence_new(
    out: *mut *mut rm_datelogic_recurrence,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        *output(out, 0)? = Box::into_raw(Box::new(rm_datelogic_recurrence {
            rec: Recurrence::new(),
        }));
        Ok(())
    })
}

/// Frees a recurrence handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_recurrence_recurrence_free(
    handle: *mut rm_datelogic_recurrence,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    free_box(handle, detail)
}

/// `Recurrence::set_frequency`: sets the frequency text. `now` is the present time, an argument.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_recurrence_recurrence_set_frequency(
    handle: *mut rm_datelogic_recurrence,
    settings: *const rm_datelogic_settings,
    now: *const rm_datelogic_datetime,
    text: *const u8,
    text_length: usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let r = output(handle, 0)?;
        let ctx = settings_in(settings)?;
        let env = env_of(ctx, civil_of(input(now, 2)?)?);
        let text = get_text(text, text_length, 3)?;
        r.rec.set_frequency(text, &env).map_err(typed)
    })
}

fn set_date(
    handle: *mut rm_datelogic_recurrence,
    value: *const rm_datelogic_datetime,
    field: Field,
) -> Done {
    let r = output(handle, 0)?;
    let c = civil_of(input(value, 1)?)?;
    r.rec.set_field(field, Ok(c)).map_err(typed)
}

/// `Recurrence::set_field` for the anchor.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_recurrence_set_anchor(
    handle: *mut rm_datelogic_recurrence,
    value: *const rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || set_date(handle, value, Field::Anchor))
}

/// `Recurrence::set_field` for the lower bound.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_recurrence_set_lower(
    handle: *mut rm_datelogic_recurrence,
    value: *const rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || set_date(handle, value, Field::Lower))
}

/// `Recurrence::set_field` for the upper bound.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_recurrence_set_upper(
    handle: *mut rm_datelogic_recurrence,
    value: *const rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || set_date(handle, value, Field::Upper))
}

/// `Recurrence::dates` between `low` and `high`. Writes the dates to `out` (`capacity` values)
/// and their number to `needed`; with too small a capacity nothing is written.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_recurrence_recurrence_dates(
    handle: *const rm_datelogic_recurrence,
    settings: *const rm_datelogic_settings,
    now: *const rm_datelogic_datetime,
    low: *const rm_datelogic_datetime,
    high: *const rm_datelogic_datetime,
    out: *mut rm_datelogic_datetime,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let mut rec = input(handle, 0)?.rec.clone();
        let ctx = settings_in(settings)?;
        let env = env_of(ctx, civil_of(input(now, 2)?)?);
        let (low, high) = (civil_of(input(low, 3)?)?, civil_of(input(high, 4)?)?);
        let needed = output(needed, 7)?;
        let dates = rec
            .dates(Some(low), Some(high), false, &env)
            .map_err(typed)?;
        *needed = dates.len();
        let out = output(out, 5)?;
        if capacity < dates.len() {
            return Err(Fail(RM_DATELOGIC_BUFFER_TOO_SMALL, 6, 0));
        }
        for (i, d) in dates.iter().enumerate() {
            // SAFETY: the caller gives `capacity` writable values at `out`, and `i < capacity`.
            unsafe { *std::ptr::from_mut(out).add(i) = from_fields(*d) };
        }
        Ok(())
    })
}

/// `working::is_working_time`: writes 1 when the date-time is in the working week and the working
/// hours of the settings and no holiday. The calendar is built for the date-time.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_working_is_working_time(
    handle: *const rm_datelogic_settings,
    value: *const rm_datelogic_datetime,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let ctx = settings_in(handle)?;
        let c = civil_of(input(value, 1)?)?;
        let out = output(out, 2)?;
        let calendar = Calendar::new(ctx.holidays(), ctx, &words_of(ctx), env_of(ctx, c));
        *out = i32::from(ricemath_datelogic::working::is_working_time(
            &calendar,
            Hours::from_context(ctx),
            c,
        ));
        Ok(())
    })
}

/// `working::nearest`: writes the nearest working day; `later` not 0 prefers the later day.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_working_nearest(
    handle: *const rm_datelogic_settings,
    value: *const rm_datelogic_datetime,
    later: i32,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let ctx = settings_in(handle)?;
        let c = civil_of(input(value, 1)?)?;
        let out = output(out, 3)?;
        let calendar = Calendar::new(ctx.holidays(), ctx, &words_of(ctx), env_of(ctx, c));
        *out = from_fields(
            ricemath_datelogic::working::nearest(&calendar, c, later != 0).map_err(typed)?,
        );
        Ok(())
    })
}

/// `business_arith::add_business_in`: like `rm_datelogic_arithmetic_add_business`, with the
/// holidays and the working week of the settings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_business_arith_add_business_in(
    handle: *const rm_datelogic_settings,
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
        let ctx = settings_in(handle)?;
        let c = civil_of(input(value, 1)?)?;
        let i = crate::surface::interval_of(difference, 1, kind, 2)?;
        let s = crate::surface::schedule_of(day_seconds, week_days)?;
        let out = output(out, 8)?;
        let calendar = Calendar::new(ctx.holidays(), ctx, &words_of(ctx), env_of(ctx, c));
        let r = ricemath_datelogic::business_arith::add_business_in(
            &calendar,
            to_instant(input(value, 1)?)?,
            &i,
            subtract != 0,
            day_start,
            &s,
        )
        .map_err(typed)?;
        *out = from_fields(r.utc_fields());
        Ok(())
    })
}

/// `business_arith::invert_business_in`: the inverse of `add_business_in`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_business_arith_invert_business_in(
    handle: *const rm_datelogic_settings,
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
        let ctx = settings_in(handle)?;
        let c = civil_of(input(value, 1)?)?;
        let i = crate::surface::interval_of(difference, 1, kind, 2)?;
        let s = crate::surface::schedule_of(day_seconds, week_days)?;
        let out = output(out, 7)?;
        let calendar = Calendar::new(ctx.holidays(), ctx, &words_of(ctx), env_of(ctx, c));
        let r = ricemath_datelogic::business_arith::invert_business_in(
            &calendar,
            to_instant(input(value, 1)?)?,
            &i,
            day_start,
            &s,
        )
        .map_err(typed)?;
        *out = from_fields(r.utc_fields());
        Ok(())
    })
}

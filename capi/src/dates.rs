//! Part 3b of the C library: the date value handle (module date_set) and the business calendar
//! handle (module business_calendar).
//!
//! A calendar handle keeps a copy of the settings and the present time. Each call builds the
//! Rust calendar from them, so the handles are read-only and safe to share between threads.

use super::*;
use ricemath_datelogic::business::Calendar;
use ricemath_datelogic::date_set::DateValue;
use ricemath_datelogic::recurrence::Civil;
use ricemath_datelogic::settings::Context;

/// Opaque date value: a zone and an instant.
pub struct rm_datelogic_datevalue {
    value: DateValue,
}

/// Opaque business calendar: the holidays and working week of the settings at a given time.
pub struct rm_datelogic_business_calendar {
    ctx: Context,
    now: Civil,
}

fn plain(v: &rm_datelogic_datetime) -> Result<[i64; 6], Fail> {
    if v.offset_seconds != 0 || v.zone_index != 0 {
        return Err(typed(Error::SetInvalidArguments));
    }
    Ok([
        v.year,
        v.month.into(),
        v.day.into(),
        v.hour.into(),
        v.minute.into(),
        v.second.into(),
    ])
}

fn make_value(
    out: *mut *mut rm_datelogic_datevalue,
    argument: i32,
    value: Result<DateValue, Error>,
) -> Done {
    let out = output(out, argument)?;
    *out = Box::into_raw(Box::new(rm_datelogic_datevalue {
        value: value.map_err(typed)?,
    }));
    Ok(())
}

fn value_in<'a>(h: *const rm_datelogic_datevalue) -> Result<&'a DateValue, Fail> {
    Ok(&input(h, 0)?.value)
}

/// `DateValue::from_civil`: makes a date value. `prefer_dst` not 0 takes the daylight-saving
/// occurrence of a repeated wall-clock time. Free it with `rm_datelogic_date_set_datevalue_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_date_set_datevalue_from_civil(
    zone: *const u8,
    zone_length: usize,
    fields: *const rm_datelogic_datetime,
    prefer_dst: i32,
    out: *mut *mut rm_datelogic_datevalue,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let zone = get_text(zone, zone_length, 0)?;
        let f = plain(input(fields, 2)?)?;
        make_value(out, 4, DateValue::from_civil(zone, f, prefer_dst != 0))
    })
}

/// `DateValue::from_utc`: makes a date value from seconds since 1970-01-01 00:00:00 UTC.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_date_set_datevalue_from_utc(
    zone: *const u8,
    zone_length: usize,
    utc: i64,
    out: *mut *mut rm_datelogic_datevalue,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let zone = get_text(zone, zone_length, 0)?;
        make_value(out, 3, DateValue::from_utc(zone, utc))
    })
}

/// `DateValue::in_zone`: makes the same instant in another zone.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_date_set_datevalue_in_zone(
    handle: *const rm_datelogic_datevalue,
    zone: *const u8,
    zone_length: usize,
    out: *mut *mut rm_datelogic_datevalue,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let v = value_in(handle)?;
        let zone = get_text(zone, zone_length, 1)?;
        make_value(out, 3, v.in_zone(zone))
    })
}

/// `DateValue::with_field`: makes a copy with one field changed. `has_flag` 0 means no flag.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_date_set_datevalue_with_field(
    handle: *const rm_datelogic_datevalue,
    field: *const u8,
    field_length: usize,
    value: i64,
    has_flag: i32,
    flag: i64,
    out: *mut *mut rm_datelogic_datevalue,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let v = value_in(handle)?;
        let field = get_text(field, field_length, 1)?;
        let flag = (has_flag != 0).then_some(flag);
        make_value(out, 6, v.with_field(field, value, flag))
    })
}

/// `DateValue::with_field_text`: like `rm_datelogic_date_set_datevalue_with_field`, with the
/// field read as text.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_date_set_datevalue_with_field_text(
    handle: *const rm_datelogic_datevalue,
    field: *const u8,
    field_length: usize,
    value: i64,
    has_flag: i32,
    flag: i64,
    out: *mut *mut rm_datelogic_datevalue,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let v = value_in(handle)?;
        let field = get_text(field, field_length, 1)?;
        let flag = (has_flag != 0).then_some(flag);
        make_value(out, 6, v.with_field_text(field, value, flag))
    })
}

/// Frees a date value handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_date_set_datevalue_free(
    handle: *mut rm_datelogic_datevalue,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        output(handle, 0)?;
        // SAFETY: the pointer came from `Box::into_raw` in a constructor; the caller frees it once.
        drop(unsafe { Box::from_raw(handle) });
        Ok(())
    })
}

/// `DateValue::zone`: writes the zone name.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_date_set_datevalue_zone(
    handle: *const rm_datelogic_datevalue,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        put_text(value_in(handle)?.zone(), buffer, capacity, needed)
    })
}

/// `DateValue::compact`: writes the compact text.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_date_set_datevalue_compact(
    handle: *const rm_datelogic_datevalue,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        put_text(&value_in(handle)?.compact(), buffer, capacity, needed)
    })
}

/// `DateValue::fields`: writes the civil fields in the zone of the value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_date_set_datevalue_fields(
    handle: *const rm_datelogic_datevalue,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let v = value_in(handle)?;
        *output(out, 1)? = from_fields(v.fields());
        Ok(())
    })
}

/// `DateValue::utc_fields`: writes the civil fields in UTC.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_date_set_datevalue_utc_fields(
    handle: *const rm_datelogic_datevalue,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let v = value_in(handle)?;
        *output(out, 1)? = from_fields(v.utc_fields());
        Ok(())
    })
}

/// `DateValue::epoch_seconds`: writes seconds since 1970-01-01 00:00:00 UTC.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_date_set_datevalue_epoch_seconds(
    handle: *const rm_datelogic_datevalue,
    out: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let v = value_in(handle)?;
        *output(out, 1)? = v.epoch_seconds();
        Ok(())
    })
}

/// `DateValue::fields_in`: writes the civil fields of the instant in another zone.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_date_set_datevalue_fields_in(
    handle: *const rm_datelogic_datevalue,
    zone: *const u8,
    zone_length: usize,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let v = value_in(handle)?;
        let zone = get_text(zone, zone_length, 1)?;
        let out = output(out, 3)?;
        *out = from_fields(v.fields_in(zone).map_err(typed)?);
        Ok(())
    })
}

// ---- business calendar ----

/// Makes a calendar handle from a copy of the settings. `now` is the present time, an argument.
/// Free it with `rm_datelogic_business_calendar_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_business_calendar_new(
    settings: *const handles::rm_datelogic_settings,
    now: *const rm_datelogic_datetime,
    out: *mut *mut rm_datelogic_business_calendar,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let ctx = handles::settings_ref(settings)?.clone();
        let given = input(now, 1)?;
        to_instant(given)?;
        let now = plain(given)?;
        *output(out, 2)? = Box::into_raw(Box::new(rm_datelogic_business_calendar { ctx, now }));
        Ok(())
    })
}

/// Frees a calendar handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_business_calendar_free(
    handle: *mut rm_datelogic_business_calendar,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        output(handle, 0)?;
        // SAFETY: the pointer came from `Box::into_raw` in `_new`; the caller frees it once.
        drop(unsafe { Box::from_raw(handle) });
        Ok(())
    })
}

fn calendar_of(h: *const rm_datelogic_business_calendar) -> Result<Calendar, Fail> {
    let h = input(h, 0)?;
    Ok(handles::calendar_for(&h.ctx, h.now))
}

/// `Calendar::hours`: writes the start and the end of the working day in seconds after midnight.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_business_calendar_hours(
    handle: *const rm_datelogic_business_calendar,
    start: *mut i64,
    end: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let c = calendar_of(handle)?;
        let (s, e) = c.hours();
        *output(start, 1)? = s;
        *output(end, 2)? = e;
        Ok(())
    })
}

/// `Calendar::len`: writes the number of usable holiday definitions.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_business_calendar_len(
    handle: *const rm_datelogic_business_calendar,
    out: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let c = calendar_of(handle)?;
        *output(out, 1)? = i64::try_from(c.len()).unwrap_or(i64::MAX);
        Ok(())
    })
}

/// `Calendar::is_empty`: writes 1 or 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_business_calendar_is_empty(
    handle: *const rm_datelogic_business_calendar,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let c = calendar_of(handle)?;
        *output(out, 1)? = i32::from(c.is_empty());
        Ok(())
    })
}

/// `Calendar::list`: writes the holidays of a year as text. One line per day: `YYYY-MM-DD`, then
/// a tab and the names of the holidays, each after a tab. Lines end with a line feed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_business_calendar_list(
    handle: *const rm_datelogic_business_calendar,
    year: i64,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let c = calendar_of(handle)?;
        let mut text = String::new();
        for day in c.list(year).map_err(typed)? {
            text.push_str(&format!(
                "{:04}-{:02}-{:02}",
                day.date[0], day.date[1], day.date[2]
            ));
            for label in &day.labels {
                text.push('\t');
                text.push_str(label);
            }
            text.push('\n');
        }
        put_text(&text, buffer, capacity, needed)
    })
}

/// `Calendar::labels_on`: writes the holiday names of a day (the date part of `value`), each
/// followed by a line feed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_business_calendar_labels_on(
    handle: *const rm_datelogic_business_calendar,
    value: *const rm_datelogic_datetime,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let c = calendar_of(handle)?;
        let f = plain(input(value, 1)?)?;
        let text: String = c
            .labels_on([f[0], f[1], f[2]])
            .iter()
            .map(|l| format!("{l}\n"))
            .collect();
        put_text(&text, buffer, capacity, needed)
    })
}

/// `Calendar::is_working_day`: writes 1 or 0 for the date part of `value`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_business_calendar_is_working_day(
    handle: *const rm_datelogic_business_calendar,
    value: *const rm_datelogic_datetime,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let c = calendar_of(handle)?;
        let f = plain(input(value, 1)?)?;
        *output(out, 2)? = i32::from(c.is_working_day([f[0], f[1], f[2]]));
        Ok(())
    })
}

/// `Calendar::is_standard_week`: writes 1 or 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_business_calendar_is_standard_week(
    handle: *const rm_datelogic_business_calendar,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let c = calendar_of(handle)?;
        *output(out, 1)? = i32::from(c.is_standard_week());
        Ok(())
    })
}

/// `Calendar::is_working_moment`: writes 1 or 0. `check_time` not 0 also checks the hours.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_business_calendar_is_working_moment(
    handle: *const rm_datelogic_business_calendar,
    value: *const rm_datelogic_datetime,
    check_time: i32,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let c = calendar_of(handle)?;
        let f = plain(input(value, 1)?)?;
        let out = output(out, 3)?;
        *out = i32::from(c.is_working_moment(f, check_time != 0).map_err(typed)?);
        Ok(())
    })
}

/// `Calendar::next`: writes the working moment `offset` steps later.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_business_calendar_next(
    handle: *const rm_datelogic_business_calendar,
    value: *const rm_datelogic_datetime,
    offset: u32,
    check_time: i32,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let c = calendar_of(handle)?;
        let f = plain(input(value, 1)?)?;
        let out = output(out, 4)?;
        *out = from_fields(c.next(f, offset, check_time != 0).map_err(typed)?);
        Ok(())
    })
}

/// `Calendar::previous`: writes the working moment `offset` steps earlier.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_business_calendar_previous(
    handle: *const rm_datelogic_business_calendar,
    value: *const rm_datelogic_datetime,
    offset: u32,
    check_time: i32,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let c = calendar_of(handle)?;
        let f = plain(input(value, 1)?)?;
        let out = output(out, 4)?;
        *out = from_fields(c.previous(f, offset, check_time != 0).map_err(typed)?);
        Ok(())
    })
}

/// `Calendar::nearest`: writes the nearest working moment. `later` is 1 for the later one, 0 for
/// the earlier one and -1 for the setting of the calendar.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_business_calendar_nearest(
    handle: *const rm_datelogic_business_calendar,
    value: *const rm_datelogic_datetime,
    later: i32,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let c = calendar_of(handle)?;
        let f = plain(input(value, 1)?)?;
        let out = output(out, 3)?;
        let later = match later {
            -1 => None,
            0 => Some(false),
            _ => Some(true),
        };
        *out = from_fields(c.nearest(f, later).map_err(typed)?);
        Ok(())
    })
}

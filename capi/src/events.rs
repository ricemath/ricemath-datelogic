//! Part 5 of the C library: functions of the modules recurrence, settings, zone_events and
//! text_session that a C program can use. The other names of these modules are in the table
//! "Rust only" of docs/language-surface.md.

use super::*;
use crate::handles::{civil_of, env_of, settings_in};
use ricemath_datelogic::recurrence::{Frequency, shown};

/// `Recurrence::frequency_text`: the frequency text of the handle (empty when none is set).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_recurrence_recurrence_frequency_text(
    handle: *const rm_datelogic_recurrence,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        put_text(
            &input(handle, 0)?.rec.frequency_text(),
            buffer,
            capacity,
            needed,
        )
    })
}

/// `Recurrence::describe`: the description of the recurrence.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_recurrence_recurrence_describe(
    handle: *const rm_datelogic_recurrence,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        put_text(&input(handle, 0)?.rec.describe(), buffer, capacity, needed)
    })
}

/// `Recurrence::modifier_text`: the modifiers, joined with a comma.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_recurrence_recurrence_modifier_text(
    handle: *const rm_datelogic_recurrence,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        put_text(
            &input(handle, 0)?.rec.modifier_text(),
            buffer,
            capacity,
            needed,
        )
    })
}

/// `Recurrence::nth`: the date number `n`. `found` is 1 and `out` is written, or `found` is 0
/// when there is no such date. `now` is the present time, an argument.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_recurrence_recurrence_nth(
    handle: *const rm_datelogic_recurrence,
    settings: *const rm_datelogic_settings,
    now: *const rm_datelogic_datetime,
    n: i64,
    out: *mut rm_datelogic_datetime,
    found: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let rec = &input(handle, 0)?.rec;
        let env = env_of(settings_in(settings)?, civil_of(input(now, 2)?)?);
        let out = output(out, 4)?;
        let found = output(found, 5)?;
        let date = rec.nth(n, &env).map_err(typed)?;
        *found = i32::from(date.is_some());
        if let Some(d) = date {
            *out = from_fields(d);
        }
        Ok(())
    })
}

/// `Frequency::parse`: returns status 0 when the text is a frequency, and the error otherwise.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_recurrence_frequency_parse(
    text: *const u8,
    text_length: usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        Frequency::parse(get_text(text, text_length, 0)?).map_err(typed)?;
        Ok(())
    })
}

/// `Frequency::text`: the standard form of a frequency text.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_recurrence_frequency_text(
    text: *const u8,
    text_length: usize,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let f = Frequency::parse(get_text(text, text_length, 0)?).map_err(typed)?;
        put_text(&f.text(), buffer, capacity, needed)
    })
}

/// `Frequency::is_fixed_date`: writes 1 or 0 for a frequency text.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_recurrence_frequency_is_fixed_date(
    text: *const u8,
    text_length: usize,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let f = Frequency::parse(get_text(text, text_length, 0)?).map_err(typed)?;
        *output(out, 2)? = i32::from(f.is_fixed_date());
        Ok(())
    })
}

/// `recurrence::shown`: the text `YYYY-MM-DD HH:MM:SS` of a date-time struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_recurrence_shown(
    value: *const rm_datelogic_datetime,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        put_text(
            &shown(&civil_of(input(value, 0)?)?),
            buffer,
            capacity,
            needed,
        )
    })
}

/// `settings::Context::get`: the text of a setting by its name.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_settings_context_get(
    handle: *const rm_datelogic_settings,
    name: *const u8,
    name_length: usize,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let name = get_text(name, name_length, 1)?;
        let text = settings_in(handle)?.get(name).map_err(typed)?;
        put_text(&text, buffer, capacity, needed)
    })
}

/// `settings::Context::first_weekday`: writes the number 1 to 7.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_settings_context_first_weekday(
    handle: *const rm_datelogic_settings,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        *output(out, 1)? = settings_in(handle)?.first_weekday().into();
        Ok(())
    })
}

/// `settings::Context::us_order`: writes 1 or 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_settings_context_us_order(
    handle: *const rm_datelogic_settings,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        *output(out, 1)? = i32::from(settings_in(handle)?.us_order());
        Ok(())
    })
}

/// `settings::Context::all_hours`: writes 1 or 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_settings_context_all_hours(
    handle: *const rm_datelogic_settings,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        *output(out, 1)? = i32::from(settings_in(handle)?.all_hours());
        Ok(())
    })
}

/// `settings::Context::nearest_prefers_later`: writes 1 or 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_settings_context_nearest_prefers_later(
    handle: *const rm_datelogic_settings,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        *output(out, 1)? = i32::from(settings_in(handle)?.nearest_prefers_later());
        Ok(())
    })
}

/// `zone_events::seconds_of`: the local seconds of a date-time struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_zone_events_seconds_of(
    value: *const rm_datelogic_datetime,
    out: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let fields = civil_of(input(value, 0)?)?;
        let seconds = ricemath_datelogic::zone_events::seconds_of(fields)
            .ok_or_else(|| typed(Error::SetInvalidArguments))?;
        *output(out, 1)? = seconds;
        Ok(())
    })
}

/// `zone_events::fields_from`: the date-time struct of local seconds.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_zone_events_fields_from(
    seconds: i64,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        *output(out, 1)? = from_fields(ricemath_datelogic::zone_events::fields_from(seconds));
        Ok(())
    })
}

/// `text_session::shown`: the text `YYYY-MM-DD hh:mm:ss` of a date-time struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_text_session_shown(
    value: *const rm_datelogic_datetime,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let text = ricemath_datelogic::text_session::shown(civil_of(input(value, 0)?)?);
        put_text(&text, buffer, capacity, needed)
    })
}

//! Business intervals added to dates, with holidays.
//!
//! The work week, the work hours and the holidays come from a [`Calendar`]. Years and months are
//! calendar steps (the day of the month stays, or becomes the last day of a shorter month); the
//! date then moves into working time. Weeks, days, hours, minutes and seconds are counted in
//! working time. The end of a work day and the start of the next one are the same position on
//! the line of working time.

use crate::arithmetic::{add_business, add_fields};
use crate::business::Calendar;
use crate::calendar;
use crate::error::{Error, Result};
use crate::interval::{Interval, Kind, Mode, Schedule};
use crate::value::Instant;

/// The most days that a search for a working day or a walk in working time looks at.
const LIMIT_DAYS: i64 = 400_000;

fn date_of(number: i64) -> Result<[i64; 3]> {
    let seconds = number
        .checked_mul(86_400)
        .ok_or(Error::SetInvalidArguments)?;
    let [y, m, d, ..] = calendar::civil_from_epoch(seconds)?;
    Ok([y, m, d])
}

fn working(cal: &Calendar, number: i64) -> Result<bool> {
    Ok(cal.is_working_day(date_of(number)?))
}

/// The nearest working day after (`step` 1) or before (`step` -1) a day number.
fn next_working(cal: &Calendar, mut number: i64, step: i64) -> Result<i64> {
    for _ in 0..LIMIT_DAYS {
        number += step;
        if working(cal, number)? {
            return Ok(number);
        }
    }
    Err(Error::SetInvalidArguments)
}

fn instant_at(number: i64, second: i64) -> Result<Instant> {
    let seconds = number
        .checked_mul(86_400)
        .and_then(|v| v.checked_add(second))
        .ok_or(Error::SetInvalidArguments)?;
    Instant::from_epoch_seconds(seconds)
}

/// Moves a date along working time by `amount` working seconds (negative: back), with holidays.
fn walk(cal: &Calendar, date: Instant, amount: i128) -> Result<Instant> {
    let (hs, he) = cal.hours();
    let epoch = date.epoch_seconds();
    let mut day = epoch.div_euclid(86_400);
    let mut time = epoch.rem_euclid(86_400);
    let mut steps = 0_i64;
    if amount >= 0 {
        let mut left = amount;
        if working(cal, day)? {
            if time < hs {
                time = hs;
            } else if time > he {
                day = next_working(cal, day, 1)?;
                time = hs;
            }
        } else {
            day = next_working(cal, day, 1)?;
            time = hs;
        }
        loop {
            let avail = i128::from(he - time);
            if left < avail {
                let moved = i64::try_from(left).map_err(|_| Error::SetInvalidArguments)?;
                return instant_at(day, time + moved);
            }
            left -= avail;
            day = next_working(cal, day, 1)?;
            time = hs;
            steps += 1;
            if steps > LIMIT_DAYS {
                return Err(Error::SetInvalidArguments);
            }
        }
    }
    let mut left = -amount;
    if working(cal, day)? {
        if time > he {
            time = he;
        } else if time < hs {
            day = next_working(cal, day, -1)?;
            time = he;
        }
    } else {
        day = next_working(cal, day, -1)?;
        time = he;
    }
    loop {
        let avail = i128::from(time - hs);
        if left <= avail {
            let moved = i64::try_from(left).map_err(|_| Error::SetInvalidArguments)?;
            return instant_at(day, time - moved);
        }
        left -= avail;
        day = next_working(cal, day, -1)?;
        time = he;
        steps += 1;
        if steps > LIMIT_DAYS {
            return Err(Error::SetInvalidArguments);
        }
    }
}

fn parts(interval: &Interval) -> Result<([i64; 7], [i64; 7])> {
    let f = interval.fields();
    Ok((
        [f[0], f[1], 0, 0, 0, 0, 0],
        [0, 0, f[2], f[3], f[4], f[5], f[6]],
    ))
}

fn move_working(
    cal: &Calendar,
    date: Instant,
    rest: [i64; 7],
    subtract: bool,
    day_start: i64,
    schedule: &Schedule,
) -> Result<Instant> {
    let length = Interval::new(rest, Mode::Business, Kind::Exact)?;
    if cal.is_empty() && cal.is_standard_week() {
        return add_business(date, &length, subtract, day_start, schedule);
    }
    let seconds = length.length_seconds(schedule);
    walk(cal, date, if subtract { -seconds } else { seconds })
}

/// Adds a business interval to a wall-clock date, or subtracts it. The years and months come
/// first, then the date moves into working time, then the rest counts in working time.
///
/// # Errors
/// [`Error::CalculateUnusableOperand`] for a standard interval or a bad day start;
/// [`Error::SetInvalidArguments`] when the result is outside the years 1 to 9999 or no working
/// day is near.
///
/// # References
///
/// - Method: `docs/methods/business_arith.md#add_business_in` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
pub fn add_business_in(
    cal: &Calendar,
    date: Instant,
    interval: &Interval,
    subtract: bool,
    day_start: i64,
    schedule: &Schedule,
) -> Result<Instant> {
    if interval.mode() != Mode::Business || !(0..86_400).contains(&day_start) {
        return Err(Error::CalculateUnusableOperand);
    }
    let (months, rest) = parts(interval)?;
    let base = add_fields(date, months, subtract)?;
    move_working(cal, base, rest, subtract, day_start, schedule)
}

/// The position of a working moment on the line of working time: the end of a work day is the
/// start of the next one.
fn position(cal: &Calendar, date: Instant) -> Result<(i64, i64)> {
    let (hs, he) = cal.hours();
    let epoch = date.epoch_seconds();
    let (day, time) = (epoch.div_euclid(86_400), epoch.rem_euclid(86_400));
    if time >= he && working(cal, day)? {
        return Ok((next_working(cal, day, 1)?, hs));
    }
    Ok((day, time))
}

/// The date that gives `date` when the business interval is added, if there is one. The date must
/// be a working moment. The rest of the interval is taken away in working time, then the years
/// and months in the calendar; a candidate outside working time is replaced by the start of the
/// next or of the earlier work day. The first candidate that gives the day or the position of
/// `date` when the interval is added again is the answer.
///
/// # Errors
/// [`Error::CalculateUnusableOperand`] for a standard interval, a date outside working time or
/// when no date gives `date`; [`Error::SetInvalidArguments`] outside the years 1 to 9999.
///
/// # References
///
/// - Method: `docs/methods/business_arith.md#invert_business_in` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
pub fn invert_business_in(
    cal: &Calendar,
    date: Instant,
    interval: &Interval,
    day_start: i64,
    schedule: &Schedule,
) -> Result<Instant> {
    if interval.mode() != Mode::Business || !(0..86_400).contains(&day_start) {
        return Err(Error::CalculateUnusableOperand);
    }
    if !cal.is_working_moment(date.utc_fields(), true)? {
        return Err(Error::CalculateUnusableOperand);
    }
    let (months, rest) = parts(interval)?;
    let early = move_working(cal, date, rest, true, day_start, schedule)?;
    let calendar_date = add_fields(early, months, true)?;
    let mut candidates = vec![calendar_date];
    if months != [0; 7] {
        let moved = move_working(cal, calendar_date, [0; 7], false, day_start, schedule)?;
        if moved != calendar_date {
            candidates = vec![moved];
            let mut day = calendar_date.epoch_seconds().div_euclid(86_400);
            let mut found = None;
            for _ in 0..LIMIT_DAYS {
                if working(cal, day)? {
                    found = Some(day);
                    break;
                }
                day -= 1;
            }
            candidates.push(instant_at(
                found.ok_or(Error::SetInvalidArguments)?,
                cal.hours().0,
            )?);
        }
    }
    let target = position(cal, date)?;
    for candidate in candidates {
        let Ok(forward) = add_business_in(cal, candidate, interval, false, day_start, schedule)
        else {
            continue;
        };
        let same_day =
            forward.epoch_seconds().div_euclid(86_400) == date.epoch_seconds().div_euclid(86_400);
        if same_day || position(cal, forward) == Ok(target) {
            return Ok(candidate);
        }
    }
    Err(Error::CalculateUnusableOperand)
}

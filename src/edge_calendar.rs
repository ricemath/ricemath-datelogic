//! Calendar questions of the edge cases: dates written as civil text, ordinal and numbered days,
//! numbered weekdays and weeks. Every function returns a typed error and never panics.
//!
//! The calendar is the proleptic Gregorian one (ISO 8601, years 1 to 9999).

use crate::calendar;
use crate::error::{Error, Result};
use crate::week::WeekRules;

/// The English names of the weekdays, Monday first.
const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// Reads `Y-M-D` or `Y-M-D h:m:s` (numbers only; the year can be negative) as six fields.
///
/// # Errors
/// [`Error::ParseUnrecognized`] for text of another form. The fields are not checked.
///
/// # References
///
/// - Method: `docs/methods/edge_calendar.md#civil_fields` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: text form set by the scenarios; no published source
pub fn civil_fields(text: &str) -> Result<[i64; 6]> {
    let (date, clock) = match text.split_once(' ') {
        Some((d, c)) => (d, Some(c)),
        None => (text, None),
    };
    let (sign, digits) = match date.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, date),
    };
    let mut parts = digits.split('-');
    let number = |part: Option<&str>| -> Result<i64> {
        let part = part.ok_or(Error::ParseUnrecognized)?;
        if part.is_empty() || part.len() > 9 || !part.bytes().all(|b| b.is_ascii_digit()) {
            return Err(Error::ParseUnrecognized);
        }
        part.parse().map_err(|_| Error::ParseUnrecognized)
    };
    let year = sign * number(parts.next())?;
    let month = number(parts.next())?;
    let day = number(parts.next())?;
    if parts.next().is_some() {
        return Err(Error::ParseUnrecognized);
    }
    let mut time = [0_i64; 3];
    if let Some(clock) = clock {
        let mut pieces = clock.split(':');
        for slot in &mut time {
            *slot = number(pieces.next())?;
        }
        if pieces.next().is_some() {
            return Err(Error::ParseUnrecognized);
        }
    }
    Ok([year, month, day, time[0], time[1], time[2]])
}

/// The name of a weekday number (1 Monday to 7 Sunday).
///
/// # Errors
/// [`Error::SetInvalidArguments`] for a number outside 1 to 7.
///
/// # References
///
/// - Method: `docs/methods/edge_calendar.md#weekday_name` (definition).
/// - Sources: none needed; see the method section.
pub fn weekday_name(number: i64) -> Result<&'static str> {
    number
        .checked_sub(1)
        .and_then(|i| usize::try_from(i).ok())
        .and_then(|i| WEEKDAYS.get(i))
        .copied()
        .ok_or(Error::SetInvalidArguments)
}

/// The number (1 to 7) of an English weekday name.
///
/// # Errors
/// [`Error::SetInvalidArguments`] for another word.
///
/// # References
///
/// - Method: `docs/methods/edge_calendar.md#weekday_number` (definition).
/// - Sources: none needed; see the method section.
pub fn weekday_number(name: &str) -> Result<i64> {
    WEEKDAYS
        .iter()
        .position(|w| w.eq_ignore_ascii_case(name))
        .map(|i| i as i64 + 1)
        .ok_or(Error::SetInvalidArguments)
}

/// `YYYY-MM-DD` for a date, or `YYYY-MM-DD hh:mm:ss` with a clock.
///
/// # References
///
/// - Method: `docs/methods/edge_calendar.md#shown` (definition).
/// - Sources: none needed; see the method section.
pub fn shown(fields: [i64; 6], with_clock: bool) -> String {
    let [y, mo, d, h, mi, s] = fields;
    if with_clock {
        format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}")
    } else {
        format!("{y:04}-{mo:02}-{d:02}")
    }
}

/// The date of day `day` of `year`. A fraction of the day gives the clock; the result then has
/// a clock part. A day number that the year does not have gives `None`.
///
/// # Errors
/// [`Error::SetInvalidArguments`] for a number that is not finite.
///
/// # References
///
/// - Method: `docs/methods/edge_calendar.md#ordinal_date` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: fraction rule for the clock set by the scenarios; no published source
pub fn ordinal_date(year: i64, day: f64) -> Result<Option<([i64; 6], bool)>> {
    if !day.is_finite() {
        return Err(Error::SetInvalidArguments);
    }
    let whole = day.floor();
    if whole < 1.0 || whole > 366.0 {
        return Ok(None);
    }
    let Ok((month, mday)) = calendar::date_of_ordinal(year, whole as i64) else {
        return Ok(None);
    };
    let fraction = day - whole;
    // The clock is cut, not rounded; the small term removes the error of the binary fraction.
    let seconds = (fraction * 86_400.0 + 1e-6).floor() as i64;
    let fields = [
        year,
        month,
        mday,
        seconds / 3600,
        seconds % 3600 / 60,
        seconds % 60,
    ];
    Ok(Some((fields, fraction > 0.0)))
}

/// The date with a day number of the calendar, or `None` outside years 1 to 9999.
///
/// # References
///
/// - Method: `docs/methods/edge_calendar.md#numbered_day` (definition).
/// - Sources: none needed; see the method section.
pub fn numbered_day(number: i64) -> Option<[i64; 6]> {
    let (y, m, d) = calendar::date_of_day_number(number).ok()?;
    (1..=9999).contains(&y).then_some([y, m, d, 0, 0, 0])
}

/// The numbered weekday of a month (or of the year when `month` is 0), or `None` when it does
/// not exist.
///
/// # Errors
/// The errors of [`calendar::nth_weekday`].
///
/// # References
///
/// - Method: `docs/methods/edge_calendar.md#numbered_weekday` (definition).
/// - Sources: none needed; see the method section.
pub fn numbered_weekday(
    year: i64,
    month: i64,
    weekday: i64,
    occurrence: i64,
) -> Result<Option<[i64; 6]>> {
    let month = if month == 0 { None } else { Some(month) };
    Ok(
        calendar::nth_weekday(year, occurrence, weekday, month)?
            .map(|(y, m, d)| [y, m, d, 0, 0, 0]),
    )
}

/// The text `Y week N` of the week of a date.
///
/// # Errors
/// [`Error::SetInvalidDate`] for a date that does not exist.
///
/// # References
///
/// - Method: `docs/methods/edge_calendar.md#week_text` (definition).
/// - Sources: none needed; see the method section.
pub fn week_text(rules: &WeekRules, fields: [i64; 6]) -> Result<String> {
    let (y, w) = rules.week_pair(fields[0], fields[1], fields[2])?;
    Ok(format!("{y} week {w}"))
}

/// The first day of a week.
///
/// # Errors
/// The errors of [`WeekRules::week_start`].
///
/// # References
///
/// - Method: `docs/methods/edge_calendar.md#week_start_fields` (definition).
/// - Sources: none needed; see the method section.
pub fn week_start_fields(rules: &WeekRules, year: i64, week: i64) -> Result<[i64; 6]> {
    let (y, m, d) = rules.week_start(year, week)?;
    Ok([y, m, d, 0, 0, 0])
}

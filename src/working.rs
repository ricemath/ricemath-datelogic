//! Working time: the working hours of a day and the moves to the next, the previous and the
//! nearest working day.
//!
//! Decisions where the scenarios are silent: the end of the working hours is inclusive. A move by
//! zero days goes forward to the first working time at or after the start, for `next` and for
//! `previous`. A move by `n` days keeps the time of day. With the time check, a result outside the
//! working hours goes forward to the start of the next working period. The nearest working day is
//! the one with the smallest distance in days; at a tie the caller chooses the later or the
//! earlier day. A search that finds nothing in ten years is [`Error::DatesOutOfRange`].

use crate::business::Calendar;
use crate::error::{Error, Result};
use crate::settings::Context;
use crate::zone::period::{epoch_from_fields, fields_of};

const DAY: i64 = 86_400;
const LIMIT: i64 = 3_700;

/// Working hours of a day in seconds after midnight; both ends are inclusive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hours {
    /// First working second of a day.
    pub start: i64,
    /// Last working second of a day.
    pub end: i64,
}

fn clock_seconds(text: &str) -> Option<i64> {
    let mut total = 0;
    let mut parts = 0;
    for part in text.split(':') {
        let n: i64 = part.parse().ok()?;
        total = total * 60 + n;
        parts += 1;
    }
    if parts == 2 {
        total *= 60;
    } else if parts != 3 {
        return None;
    }
    Some(total)
}

impl Hours {
    /// The hours of the settings. A setting that cannot be read gives `09:00` to `17:00`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/working.md#hours-from_context` (definition).
    /// - Sources: none needed; see the method section.
    pub fn from_context(ctx: &Context) -> Self {
        if ctx.get("BusinessDayAllHours").is_ok_and(|v| v == "1") {
            return Self {
                start: 0,
                end: DAY - 1,
            };
        }
        let read = |name: &str, fallback: i64| {
            ctx.get(name)
                .ok()
                .and_then(|t| clock_seconds(&t))
                .unwrap_or(fallback)
        };
        Self {
            start: read("BusinessDayStart", 9 * 3600),
            end: read("BusinessDayEnd", 17 * 3600),
        }
    }
}

fn day_of(fields: [i64; 6]) -> [i64; 3] {
    [fields[0], fields[1], fields[2]]
}

fn seconds_of(fields: [i64; 6]) -> i64 {
    fields[3] * 3600 + fields[4] * 60 + fields[5]
}

/// Whether a time is inside the working hours of a working day.
///
/// # References
///
/// - Method: `docs/methods/working.md#is_working_time` (definition).
/// - Sources: none needed; see the method section.
pub fn is_working_time(calendar: &Calendar, hours: Hours, fields: [i64; 6]) -> bool {
    let clock = seconds_of(fields);
    calendar.is_working_day(day_of(fields)) && (hours.start..=hours.end).contains(&clock)
}

fn shift_days(fields: [i64; 6], days: i64) -> Result<[i64; 6]> {
    let base = epoch_from_fields(&fields).map_err(|_| Error::ParseInvalidDate)?;
    let moved = days
        .checked_mul(DAY)
        .and_then(|d| base.checked_add(d))
        .ok_or(Error::DatesOutOfRange)?;
    let result = fields_of(moved);
    if !(1..=9999).contains(&result[0]) {
        return Err(Error::DatesOutOfRange);
    }
    Ok(result)
}

fn with_clock(fields: [i64; 6], seconds: i64) -> [i64; 6] {
    [
        fields[0],
        fields[1],
        fields[2],
        seconds / 3600,
        seconds % 3600 / 60,
        seconds % 60,
    ]
}

/// The first working time at or after `fields`.
fn forward(calendar: &Calendar, hours: Hours, fields: [i64; 6]) -> Result<[i64; 6]> {
    let clock = seconds_of(fields);
    if calendar.is_working_day(day_of(fields)) {
        if clock < hours.start {
            return Ok(with_clock(fields, hours.start));
        }
        if clock <= hours.end {
            return Ok(fields);
        }
    }
    let mut day = fields;
    for _ in 0..LIMIT {
        day = shift_days(day, 1)?;
        if calendar.is_working_day(day_of(day)) {
            return Ok(with_clock(day, hours.start));
        }
    }
    Err(Error::DatesOutOfRange)
}

/// Moves `days` working days forward (`previous` false) or backward, and then applies the time
/// check when `check_time` is true.
///
/// # Errors
/// [`Error::ParseInvalidDate`] for fields that do not exist, [`Error::DatesOutOfRange`] when the
/// result leaves the years 1 to 9999 or no working day is near.
///
/// # References
///
/// - Method: `docs/methods/working.md#step` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
pub fn step(
    calendar: &Calendar,
    hours: Hours,
    fields: [i64; 6],
    days: i64,
    previous: bool,
    check_time: bool,
) -> Result<[i64; 6]> {
    epoch_from_fields(&fields).map_err(|_| Error::ParseInvalidDate)?;
    if days < 0 {
        return Err(Error::SetInvalidArguments);
    }
    let mut at = fields;
    if days == 0 {
        if check_time {
            return forward(calendar, hours, at);
        }
        let mut day = at;
        for _ in 0..LIMIT {
            if calendar.is_working_day(day_of(day)) {
                return Ok(day);
            }
            day = shift_days(day, 1)?;
        }
        return Err(Error::DatesOutOfRange);
    }
    let direction = if previous { -1 } else { 1 };
    let mut left = days;
    let mut tried = 0;
    while left > 0 {
        tried += 1;
        if tried > LIMIT.saturating_mul(days.min(1_000)) {
            return Err(Error::DatesOutOfRange);
        }
        at = shift_days(at, direction)?;
        if calendar.is_working_day(day_of(at)) {
            left -= 1;
        }
    }
    if check_time {
        at = forward(calendar, hours, at)?;
    }
    Ok(at)
}

/// The working day nearest to a day, with the same time of day.
///
/// # Errors
/// [`Error::ParseInvalidDate`] for fields that do not exist, [`Error::DatesOutOfRange`] when no
/// working day is found.
///
/// # References
///
/// - Method: `docs/methods/working.md#nearest` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
pub fn nearest(calendar: &Calendar, fields: [i64; 6], later: bool) -> Result<[i64; 6]> {
    epoch_from_fields(&fields).map_err(|_| Error::ParseInvalidDate)?;
    if calendar.is_working_day(day_of(fields)) {
        return Ok(fields);
    }
    let order = if later { [1, -1] } else { [-1, 1] };
    for distance in 1..=LIMIT {
        for sign in order {
            if let Ok(day) = shift_days(fields, sign * distance) {
                if calendar.is_working_day(day_of(day)) {
                    return Ok(day);
                }
            }
        }
    }
    Err(Error::DatesOutOfRange)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::WordTable;
    use crate::recurrence::Env;
    use crate::settings::RepeatRange;
    use crate::week::WeekRules;

    fn calendar() -> Calendar {
        let env = Env {
            rules: WeekRules::default(),
            now: [2040, 2, 28, 10, 20, 30],
            range: RepeatRange::None,
            zone: None,
            work_week: Env::MONDAY_TO_FRIDAY,
            tomorrow_first: true,
            holidays: None,
            search_limit: 100,
        };
        let rows = vec![
            ("Mar 1".to_owned(), "A".to_owned()),
            ("Mar 2".to_owned(), "B".to_owned()),
        ];
        Calendar::new(&rows, &Context::fixed(), &WordTable::english(), env)
    }

    const HOURS: Hours = Hours {
        start: 9 * 3600,
        end: 17 * 3600,
    };

    #[test]
    fn hours_are_inclusive() {
        let c = calendar();
        assert!(is_working_time(&c, HOURS, [2040, 3, 5, 17, 0, 0]));
        assert!(!is_working_time(&c, HOURS, [2040, 3, 5, 17, 0, 1]));
        assert!(!is_working_time(&c, HOURS, [2040, 3, 5, 8, 59, 59]));
    }

    #[test]
    fn moves_skip_closures() {
        let c = calendar();
        let go = |f, n, p, t| step(&c, HOURS, f, n, p, t);
        assert_eq!(
            go([2040, 3, 1, 10, 0, 0], 0, false, true),
            Ok([2040, 3, 5, 9, 0, 0])
        );
        assert_eq!(
            go([2040, 3, 5, 10, 0, 0], 1, true, false),
            Ok([2040, 2, 29, 10, 0, 0])
        );
        assert_eq!(
            nearest(&c, [2040, 3, 3, 10, 0, 0], true),
            Ok([2040, 3, 5, 10, 0, 0])
        );
    }

    #[test]
    fn bad_input_is_a_typed_error() {
        let c = calendar();
        assert_eq!(
            step(&c, HOURS, [2040, 2, 30, 0, 0, 0], 1, false, false),
            Err(Error::ParseInvalidDate)
        );
        assert_eq!(
            step(&c, HOURS, [2040, 3, 5, 0, 0, 0], -1, false, false),
            Err(Error::SetInvalidArguments)
        );
        assert_eq!(
            step(&c, HOURS, [9999, 12, 31, 10, 0, 0], 5, false, false),
            Err(Error::DatesOutOfRange)
        );
        assert_eq!(
            nearest(&c, [2040, 13, 1, 0, 0, 0], true),
            Err(Error::ParseInvalidDate)
        );
    }
}

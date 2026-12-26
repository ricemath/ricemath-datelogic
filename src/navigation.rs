//! Move a local date and time to the previous or next weekday, clock time or both.
//!
//! The rules below follow the scenarios in `spec/features/navigation/`.
//!
//! * The target has an optional ISO weekday (1 Monday to 7 Sunday) and an optional clock of
//!   three fields (hour, minute, second). The fields before the first given field keep the value
//!   of the start; the fields after it are 0. A clock with no field at all and no weekday is the
//!   clock `[null, null, 0]`: the next or previous whole minute.
//! * Without a weekday the target repeats every day (first field is the hour), every hour
//!   (first field is the minute) or every minute (first field is the second); one step is enough
//!   to pass the start.
//! * With a weekday the search looks at the 8 days from the start day in the direction.
//! * Inclusion mode 0 is strict. Mode 1 accepts the start itself; with a weekday it accepts the
//!   start day at any time. Mode 2 is the same as mode 1
//!   without a weekday, and the same as mode 0 with a weekday (the same day only at another
//!   time, in the direction of the search).
//! * The hour 24 is allowed with minute and second 0, and stays `24:00:00` of its day.
//! * A result that has no year 1 to 9999, or that the zone skips, is a typed error. A wall time
//!   that the zone shows twice gives the later one (standard time).

use crate::error::{Error, Result};
use crate::language::WordTable;
use crate::parse_text::{Options, parse_instant};
use crate::settings::Context;
use crate::zone::data::load_zone;
use crate::zone::period::{
    epoch_from_fields, fields_of, period_at_utc, period_at_wall, periods_at_wall_in,
};

const DAY: i64 = 86_400;

/// The direction of a move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Later than the start.
    Next,
    /// Earlier than the start.
    Previous,
}

/// A clock target: hour, minute and second; `None` is an absent field.
pub type ClockTarget = [Option<i64>; 3];

/// A start value read from text: local fields and the zone of the fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    /// Year, month, day, hour, minute, second in `zone`.
    pub fields: [i64; 6],
    /// The zone of the value.
    pub zone: String,
}

fn local_in(zone: &str, utc: i64) -> Result<[i64; 6]> {
    let period = period_at_utc(zone, utc)?.ok_or(Error::ParseInvalidInZone)?;
    Ok(fields_of(utc + i64::from(period.utoff)))
}

/// Reads date text as the start of a move.
///
/// # Errors
/// The `parse` errors of [`parse_instant`], and [`Error::ParseInvalidInZone`] for a time that
/// the zone skips.
///
/// # References
///
/// - Method: `docs/methods/navigation.md#read_source` (definition).
/// - Sources: none needed; see the method section.
pub fn read_source(text: &str, ctx: &Context, words: &WordTable) -> Result<Source> {
    let parsed = parse_instant(text, ctx, words, &Options::default())?;
    let zone = parsed.source_zone.clone().unwrap_or(parsed.zone.clone());
    let wall = epoch_from_fields(&parsed.fields)?;
    let data = load_zone(&parsed.zone)?;
    let found = periods_at_wall_in(&data, wall);
    let period = found
        .iter()
        .find(|p| p.is_dst)
        .or(found.first())
        .ok_or(Error::ParseInvalidInZone)?;
    let fields = local_in(&zone, wall - i64::from(period.utoff))?;
    Ok(Source { fields, zone })
}

/// The weekday number (1 to 7) of a weekday word or digit text, or `None`. A single letter must
/// be unambiguous in the word table (`F`, `W` and `M` in English).
///
/// # References
///
/// - Method: `docs/methods/navigation.md#weekday_from_text` (definition).
/// - Sources: none needed; see the method section.
pub fn weekday_from_text(text: &str, words: &WordTable) -> Option<i64> {
    if let Some(day) = words.weekday_of(text) {
        return Some(day);
    }
    let mut chars = text.chars();
    let (Some(first), None) = (chars.next(), chars.next()) else {
        return None;
    };
    if first.is_ascii_digit() {
        return first.to_digit(10).map(i64::from);
    }
    let mut found = None;
    for (index, names) in words.weekdays.iter().enumerate() {
        if names
            .full
            .chars()
            .next()
            .is_some_and(|c| c.eq_ignore_ascii_case(&first))
        {
            if found.is_some() {
                return None;
            }
            found = i64::try_from(index + 1).ok();
        }
    }
    found
}

fn weekday_of_day(day: i64) -> i64 {
    (day + 3).rem_euclid(7) + 1
}

fn accepted(direction: Direction, mode: i64, weekday: bool, candidate: i64, now: i64) -> bool {
    if weekday && mode == 1 && candidate.div_euclid(DAY) == now.div_euclid(DAY) {
        return true;
    }
    let inclusive = mode == 1 || (mode == 2 && !weekday);
    match direction {
        Direction::Next => candidate > now || (inclusive && candidate == now),
        Direction::Previous => candidate < now || (inclusive && candidate == now),
    }
}

/// Moves local `fields` to the previous or next weekday and/or clock time and returns the new
/// local fields. The hour of the result can be 24.
///
/// `weekday` is `None` or `Some(0)` for no weekday, or 1 to 7. `mode` is 0 (strict), 1 or 2.
///
/// # Errors
/// [`Error::SetInvalidArguments`] for a weekday, mode or clock field outside its range, or when
/// there is neither a weekday nor a clock; [`Error::DatesOutOfRange`] when the result is outside
/// the years 1 to 9999; [`Error::ParseInvalidInZone`] when the zone skips the result;
/// [`Error::ParseInvalidDate`] for invalid start fields.
///
/// # References
///
/// - Method: `docs/methods/navigation.md#navigate` (definition).
/// - Sources: none needed; see the method section.
pub fn navigate(
    fields: [i64; 6],
    zone: &str,
    direction: Direction,
    weekday: Option<i64>,
    mode: i64,
    clock: Option<ClockTarget>,
) -> Result<[i64; 6]> {
    let weekday = match weekday {
        None | Some(0) => None,
        Some(w @ 1..=7) => Some(w),
        Some(_) => return Err(Error::SetInvalidArguments),
    };
    if !(0..=2).contains(&mode) {
        return Err(Error::SetInvalidArguments);
    }
    let mut clock = clock;
    if let Some(c) = clock {
        let [h, m, s] = c;
        let bad = |v: Option<i64>, max: i64| v.is_some_and(|v| !(0..=max).contains(&v));
        if bad(h, 24) || bad(m, 59) || bad(s, 59) {
            return Err(Error::SetInvalidArguments);
        }
        if h == Some(24) && (m.unwrap_or(0) != 0 || s.unwrap_or(0) != 0) {
            return Err(Error::SetInvalidArguments);
        }
        if c.iter().all(Option::is_none) {
            clock = if weekday.is_none() {
                Some([None, None, Some(0)])
            } else {
                None
            };
        }
    }
    if weekday.is_none() && clock.is_none() {
        return Err(Error::SetInvalidArguments);
    }
    let start = epoch_from_fields(&fields)?;
    let now_day = start.div_euclid(DAY);
    let now_secs = start.rem_euclid(DAY);
    let now = start;
    let (secs, unit) = match clock {
        None => (now_secs, DAY),
        Some(c) => {
            let first = c.iter().position(Option::is_some).unwrap_or(2);
            let current = [now_secs / 3600, now_secs % 3600 / 60, now_secs % 60];
            let mut v = [0_i64; 3];
            for (i, slot) in v.iter_mut().enumerate() {
                *slot = if i < first {
                    current[i]
                } else {
                    c[i].unwrap_or(0)
                };
            }
            let unit = [DAY, 3600, 60][first];
            (v[0] * 3600 + v[1] * 60 + v[2], unit)
        }
    };
    let sign = match direction {
        Direction::Next => 1,
        Direction::Previous => -1,
    };
    let (day, secs) = if let Some(target) = weekday {
        let mut found = None;
        // A strict search for a weekday never keeps the present day.
        let first_offset = i64::from(mode == 0);
        for offset in first_offset..=7 {
            let d = now_day + sign * offset;
            if weekday_of_day(d) == target && accepted(direction, mode, true, d * DAY + secs, now) {
                found = Some((d, secs));
                break;
            }
        }
        found.ok_or(Error::DatesOutOfRange)?
    } else if accepted(direction, mode, false, now_day * DAY + secs, now) {
        (now_day, secs)
    } else if unit == DAY {
        (now_day + sign, secs)
    } else {
        let moved = secs + sign * unit;
        let carry = moved.div_euclid(DAY);
        (now_day + carry, moved.rem_euclid(DAY))
    };
    let date = fields_of(day * DAY);
    if !(1..=9999).contains(&date[0]) {
        return Err(Error::DatesOutOfRange);
    }
    if period_at_wall(zone, day * DAY + secs, false)?.is_none() {
        return Err(Error::ParseInvalidInZone);
    }
    Ok([
        date[0],
        date[1],
        date[2],
        secs / 3600,
        secs % 3600 / 60,
        secs % 60,
    ])
}

/// The UTC epoch seconds of local `fields` in `zone`. The hour can be 24. A wall time that the
/// zone shows twice gives the later one.
///
/// # Errors
/// [`Error::ParseInvalidDate`] for fields that do not exist, [`Error::ParseInvalidInZone`] for a
/// time that the zone skips, and [`Error::ParseUnknownZone`] for an unknown zone.
///
/// # References
///
/// - Method: `docs/methods/navigation.md#utc_seconds` (definition).
/// - Sources: none needed; see the method section.
pub fn utc_seconds(zone: &str, fields: [i64; 6]) -> Result<i64> {
    let day = if fields[3] == 24 {
        epoch_from_fields(&[fields[0], fields[1], fields[2], 0, fields[4], fields[5]])? + DAY
    } else {
        epoch_from_fields(&fields)?
    };
    let period = period_at_wall(zone, day, false)?.ok_or(Error::ParseInvalidInZone)?;
    Ok(day - i64::from(period.utoff))
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: [i64; 6] = [2040, 11, 23, 18, 15, 0];

    fn go(d: Direction, w: Option<i64>, mode: i64, c: Option<ClockTarget>) -> Result<[i64; 6]> {
        navigate(START, "Etc/UTC", d, w, mode, c)
    }

    #[test]
    fn weekday_modes() {
        assert_eq!(
            go(Direction::Next, Some(5), 0, None),
            Ok([2040, 11, 30, 18, 15, 0])
        );
        assert_eq!(go(Direction::Next, Some(5), 1, None), Ok(START));
        assert_eq!(
            go(Direction::Previous, Some(5), 2, None),
            Ok([2040, 11, 16, 18, 15, 0])
        );
    }

    #[test]
    fn partial_clocks() {
        let c = Some([None, Some(30), None]);
        assert_eq!(
            go(Direction::Previous, None, 0, c),
            Ok([2040, 11, 23, 17, 30, 0])
        );
        let end = Some([Some(24), Some(0), Some(0)]);
        assert_eq!(
            go(Direction::Previous, None, 0, end),
            Ok([2040, 11, 22, 24, 0, 0])
        );
    }

    #[test]
    fn bad_input_is_a_typed_error() {
        assert_eq!(
            go(Direction::Next, Some(8), 0, None),
            Err(Error::SetInvalidArguments)
        );
        assert_eq!(
            go(Direction::Next, None, 0, None),
            Err(Error::SetInvalidArguments)
        );
        assert_eq!(
            go(Direction::Next, None, 3, Some([Some(1), None, None])),
            Err(Error::SetInvalidArguments)
        );
        assert_eq!(
            go(Direction::Next, None, 0, Some([Some(25), None, None])),
            Err(Error::SetInvalidArguments)
        );
        assert_eq!(
            go(Direction::Next, None, 0, Some([Some(24), Some(1), None])),
            Err(Error::SetInvalidArguments)
        );
        assert!(
            navigate(
                [2040, 2, 30, 0, 0, 0],
                "Etc/UTC",
                Direction::Next,
                Some(1),
                0,
                None
            )
            .is_err()
        );
        assert!(navigate(START, "No/Zone", Direction::Next, Some(1), 0, None).is_err());
        assert_eq!(
            navigate(
                [9999, 12, 31, 0, 0, 0],
                "Etc/UTC",
                Direction::Next,
                Some(6),
                0,
                None
            ),
            Err(Error::DatesOutOfRange)
        );
        assert!(utc_seconds("Etc/UTC", [2040, 13, 1, 0, 0, 0]).is_err());
        assert_eq!(weekday_from_text("T", &WordTable::english()), None);
        assert_eq!(weekday_from_text("F", &WordTable::english()), Some(5));
    }
}

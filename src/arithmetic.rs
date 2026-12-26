//! Adding, subtracting and comparing dates and durations.
//!
//! This version adds a standard interval to a date in UTC. Business intervals, differences of
//! dates and the calculation modes come with later tasks.

use crate::calendar;
use crate::error::{Error, Result};
use crate::interval::{Interval, Kind, Mode, Schedule};
use crate::value::Instant;
use crate::zone::period::{period_at_utc, period_at_wall};

/// Adds an interval to an instant, or subtracts it. Years and months move the calendar month and
/// keep the day of the month, or the last day of a shorter month; then weeks, days and the clock
/// part are added as exact lengths.
///
/// # Errors
/// [`Error::CalculateUnusableOperand`] for a business interval;
/// [`Error::SetInvalidArguments`] when the result is outside the years 1 to 9999.
///
/// # References
///
/// - Method: `docs/methods/arithmetic.md#add_interval` (definition).
/// - Sources: none needed; see the method section.
pub fn add_interval(instant: Instant, interval: &Interval, subtract: bool) -> Result<Instant> {
    if interval.mode() != Mode::Standard {
        return Err(Error::CalculateUnusableOperand);
    }
    add_fields(instant, interval.fields(), subtract)
}

/// Adds a business interval to an instant, or subtracts it, in UTC and without holidays. Work
/// days are the first `week_days` days of a week that starts on Monday; a work day lasts
/// `day_seconds` from `day_start` seconds after midnight. The instant is first moved into
/// working time: a time outside it goes to the end of the earlier work period when the interval
/// is subtracted, and to the start of the later one when it is added. Then the length of the
/// interval in working seconds is moved along the working time.
///
/// # Errors
/// [`Error::CalculateUnusableOperand`] for a standard interval or a day start that leaves the
/// day; [`Error::SetInvalidArguments`] when the result is outside the years 1 to 9999.
///
/// # References
///
/// - Method: `docs/methods/arithmetic.md#add_business` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
pub fn add_business(
    instant: Instant,
    interval: &Interval,
    subtract: bool,
    day_start: i64,
    schedule: &Schedule,
) -> Result<Instant> {
    let len = i128::from(schedule.day_seconds());
    let per_week = i128::from(schedule.week_days());
    if interval.mode() != Mode::Business || !(0..86_400).contains(&day_start) {
        return Err(Error::CalculateUnusableOperand);
    }
    let mut position = business_position(instant, per_week, len, day_start);
    let length = interval.length_seconds(schedule);
    position += if subtract { -length } else { length };
    let index = position.div_euclid(len);
    let offset = position.rem_euclid(len);
    let new_days = 4 + index.div_euclid(per_week) * 7 + index.rem_euclid(per_week);
    let total = new_days * 86_400 + i128::from(day_start) + offset;
    let total = i64::try_from(total).map_err(|_| Error::SetInvalidArguments)?;
    Instant::from_epoch_seconds(total)
}

/// The position of an instant on the line of working time, in working seconds: a time outside
/// working time has the position of the end of the earlier work period.
fn business_position(instant: Instant, per_week: i128, len: i128, day_start: i64) -> i128 {
    let epoch = i128::from(instant.epoch_seconds());
    let (days, time) = (epoch.div_euclid(86_400), epoch.rem_euclid(86_400));
    // 1970-01-01 is a Thursday, so day 4 is the first Monday.
    let (week, weekday) = ((days - 4).div_euclid(7), (days - 4).rem_euclid(7));
    let mut position = (week * per_week + weekday.min(per_week)) * len;
    if weekday < per_week {
        position += (time - i128::from(day_start)).clamp(0, len);
    }
    position
}

/// The way a difference of two dates is counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalcMode {
    /// Hours, minutes and seconds of calendar time.
    Exact,
    /// Weeks, days and the clock of calendar time.
    Semi,
    /// Years and months of the calendar, then weeks, days and the clock.
    Approx,
    /// Days and the clock of working time.
    Business,
    /// Weeks, days and the clock of working time.
    BusinessSemi,
    /// Years and months of the calendar, then weeks, days and the clock of working time.
    BusinessApprox,
}

impl CalcMode {
    /// The mode of a lower case name: `exact`, `semi`, `approx`, `business`, `bsemi`, `bapprox`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/arithmetic.md#calcmode-from_name` (definition).
    /// - Sources: none needed; see the method section.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "exact" => Some(Self::Exact),
            "semi" => Some(Self::Semi),
            "approx" => Some(Self::Approx),
            "business" => Some(Self::Business),
            "bsemi" => Some(Self::BusinessSemi),
            "bapprox" => Some(Self::BusinessApprox),
            _ => None,
        }
    }
}

fn split_clock(rest: i128) -> [i128; 3] {
    [rest / 3600, rest % 3600 / 60, rest % 60]
}

fn to_fields(values: [i128; 7]) -> Result<[i64; 7]> {
    let mut fields = [0_i64; 7];
    for (slot, value) in fields.iter_mut().zip(values) {
        *slot = i64::try_from(value).map_err(|_| Error::SetInvalidArguments)?;
    }
    Ok(fields)
}

/// The interval from one date to another in a mode. Exact and business modes count lengths of
/// time; the approximate modes first count the whole months of the calendar from the first date
/// (the day of the month does not matter), then the rest in weeks, days and the clock. Working
/// time counts from `day_start` seconds after midnight for `schedule`; a time outside it is
/// the end of the earlier work period. All parts of the result have the sign of the direction.
///
/// # Errors
/// [`Error::SetInvalidArguments`] when a part is too large or the calendar part leaves the
/// years 1 to 9999.
///
/// # References
///
/// - Method: `docs/methods/arithmetic.md#difference` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
pub fn difference(
    from: Instant,
    to: Instant,
    mode: CalcMode,
    schedule: &Schedule,
    day_start: i64,
) -> Result<Interval> {
    difference_with(from, to, mode, schedule, day_start, None)
}

/// A count of working seconds between two instants, for a calendar with holidays.
pub type WorkCounter<'a> = &'a dyn Fn(Instant, Instant) -> Result<i128>;

/// Like [`difference`]; a business mode counts with `counter` when it is given.
///
/// # Errors
/// The errors of [`difference`] and those of `counter`.
///
/// # References
///
/// - Method: `docs/methods/arithmetic.md#difference_with` (definition).
/// - Sources: none needed; see the method section.
pub fn difference_with(
    from: Instant,
    to: Instant,
    mode: CalcMode,
    schedule: &Schedule,
    day_start: i64,
    counter: Option<WorkCounter<'_>>,
) -> Result<Interval> {
    let business = matches!(
        mode,
        CalcMode::Business | CalcMode::BusinessSemi | CalcMode::BusinessApprox
    );
    let (day, per_week) = if business {
        (
            i128::from(schedule.day_seconds()),
            i128::from(schedule.week_days()),
        )
    } else {
        (86_400, 7)
    };
    let (start, months) = if matches!(mode, CalcMode::Approx | CalcMode::BusinessApprox) {
        let [y1, m1, ..] = from.utc_fields();
        let [y2, m2, ..] = to.utc_fields();
        let months = (y2 * 12 + m2) - (y1 * 12 + m1);
        let moved = add_fields(from, [months / 12, months % 12, 0, 0, 0, 0, 0], false)?;
        (moved, months)
    } else {
        (from, 0)
    };
    let seconds = if let (true, Some(count)) = (business, counter) {
        count(start, to)?
    } else if business {
        let len = day;
        business_position(to, per_week, len, day_start)
            - business_position(start, per_week, len, day_start)
    } else {
        i128::from(to.epoch_seconds()) - i128::from(start.epoch_seconds())
    };
    let [h, mi, s] = split_clock(seconds % day);
    let days = seconds / day;
    let months = i128::from(months);
    let values = match mode {
        CalcMode::Exact => [
            0,
            0,
            0,
            0,
            seconds / 3600,
            seconds % 3600 / 60,
            seconds % 60,
        ],
        CalcMode::Business => [0, 0, 0, days, h, mi, s],
        CalcMode::Semi | CalcMode::BusinessSemi => {
            [0, 0, days / per_week, days % per_week, h, mi, s]
        }
        CalcMode::Approx | CalcMode::BusinessApprox => [
            months / 12,
            months % 12,
            days / per_week,
            days % per_week,
            h,
            mi,
            s,
        ],
    };
    let fields = to_fields(values)?;
    let (kind, interval_mode) = match mode {
        CalcMode::Exact => (Kind::Exact, Mode::Standard),
        CalcMode::Semi => (Kind::Semi, Mode::Standard),
        CalcMode::Approx => (Kind::Approx, Mode::Standard),
        CalcMode::Business => (Kind::Exact, Mode::Business),
        CalcMode::BusinessSemi => (Kind::Semi, Mode::Business),
        CalcMode::BusinessApprox => (Kind::Approx, Mode::Business),
    };
    Interval::new(fields, interval_mode, kind)
}

/// The largest absolute value of each field of an interval that a date calculation accepts: about
/// 10 000 years in each unit.
pub const DATE_LIMITS: [i64; 7] = [
    10_000,
    120_000,
    530_000,
    3_660_000,
    87_840_000,
    5_270_400_000,
    316_224_000_000,
];

/// Checks the size of an interval for a calculation with a date.
///
/// # Errors
/// [`Error::SetInvalidArguments`] when a field is larger than [`DATE_LIMITS`].
///
/// # References
///
/// - Method: `docs/methods/arithmetic.md#check_size` (definition).
/// - Sources: none needed; see the method section.
pub fn check_size(interval: &Interval) -> Result<()> {
    for (field, limit) in interval.fields().iter().zip(DATE_LIMITS) {
        if field.unsigned_abs() > limit.unsigned_abs() {
            return Err(Error::SetInvalidArguments);
        }
    }
    Ok(())
}

/// Tells whether a result outside the years 1 to 9999 is an interruption and not a normal
/// rejection. The calculation of the scenarios stops without an answer when a year, month or
/// week field leaves the range, or a day field leaves it at the end; a clock part or a day
/// field at the start gives a normal rejection.
///
/// # References
///
/// - Method: `docs/methods/arithmetic.md#range_interrupts` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: rule set by the scenarios; no published source
pub fn range_interrupts(interval: &Interval, subtract: bool) -> bool {
    let f = interval.fields();
    let weights: [i128; 7] = [31_556_952, 2_629_746, 604_800, 86_400, 3_600, 60, 1];
    let total: i128 = f.iter().zip(weights).map(|(v, w)| i128::from(*v) * w).sum();
    let upward = (total >= 0) != subtract;
    if upward {
        f[..4].iter().any(|v| *v != 0)
    } else {
        f[..3].iter().any(|v| *v != 0)
    }
}

/// The date that gives `date` when `interval` is added to it, if there is one. The clock part
/// and the weeks and days are taken away first, then the months and years; the answer is checked
/// by adding the interval again.
///
/// # Errors
/// [`Error::CalculateUnusableOperand`] for a business interval, or when no date gives `date`;
/// [`Error::SetInvalidArguments`] when the result is outside the years 1 to 9999.
///
/// # References
///
/// - Method: `docs/methods/arithmetic.md#invert_interval` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
pub fn invert_interval(date: Instant, interval: &Interval) -> Result<Instant> {
    if interval.mode() != Mode::Standard {
        return Err(Error::CalculateUnusableOperand);
    }
    let f = interval.fields();
    let rest = add_fields(date, [0, 0, f[2], f[3], f[4], f[5], f[6]], true)?;
    let found = add_fields(rest, [f[0], f[1], 0, 0, 0, 0, 0], true)?;
    if add_fields(found, f, false)? == date {
        Ok(found)
    } else {
        Err(Error::CalculateUnusableOperand)
    }
}

/// The date that gives `date` when a business interval with a year or month part is added, if
/// there is one. The weeks, days and the clock part are taken away in working time, then the
/// years and months in the calendar. A candidate in working time keeps its clock time. Else the
/// start of the next, or of the earlier, work day is tried, and the first candidate that gives
/// the same calendar day when the interval is added again is the answer.
///
/// # Errors
/// [`Error::CalculateUnusableOperand`] for a standard interval, a bad day start, or when no date
/// gives `date`; [`Error::SetInvalidArguments`] when a result is outside the years 1 to 9999.
///
/// # References
///
/// - Method: `docs/methods/arithmetic.md#invert_business` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
pub fn invert_business(
    date: Instant,
    interval: &Interval,
    day_start: i64,
    schedule: &Schedule,
) -> Result<Instant> {
    let f = interval.fields();
    let zero = Interval::new([0; 7], Mode::Business, Kind::Exact)?;
    let rest = Interval::new(
        [0, 0, f[2], f[3], f[4], f[5], f[6]],
        Mode::Business,
        Kind::Exact,
    )?;
    let months = [f[0], f[1], 0, 0, 0, 0, 0];
    let forward = |from: Instant| -> Result<Instant> {
        let moved = add_fields(from, months, false)?;
        let moved = add_business(moved, &zero, false, day_start, schedule)?;
        add_business(moved, &rest, false, day_start, schedule)
    };
    let early = add_business(date, &rest, true, day_start, schedule)?;
    let calendar = add_fields(early, months, true)?;
    let moved = add_business(calendar, &zero, false, day_start, schedule)?;
    let mut candidates = Vec::new();
    if moved == calendar {
        candidates.push(calendar);
    } else {
        let mut day = calendar.epoch_seconds().div_euclid(86_400);
        while (day - 4).rem_euclid(7) >= schedule.week_days() {
            day -= 1;
        }
        let start = day * 86_400 + day_start;
        candidates.push(moved);
        candidates.push(Instant::from_epoch_seconds(start)?);
    }
    let day = |at: Instant| at.epoch_seconds().div_euclid(86_400);
    for candidate in candidates {
        if forward(candidate).is_ok_and(|got| day(got) == day(date)) {
            return Ok(candidate);
        }
    }
    Err(Error::CalculateUnusableOperand)
}

/// Adds seven interval fields (year, month, week, day, hour, minute, second) to an instant, or
/// subtracts them. The rules are those of [`add_interval`].
///
/// # Errors
/// [`Error::SetInvalidArguments`] when the result is outside the years 1 to 9999.
///
/// # References
///
/// - Method: `docs/methods/arithmetic.md#add_fields` (definition).
/// - Sources: none needed; see the method section.
pub fn add_fields(instant: Instant, fields: [i64; 7], subtract: bool) -> Result<Instant> {
    let sign: i128 = if subtract { -1 } else { 1 };
    let f = fields.map(|v| i128::from(v) * sign);
    let [year, month, day, hour, minute, second] = instant.utc_fields();
    let index = i128::from(year) * 12 + i128::from(month - 1) + f[0] * 12 + f[1];
    let new_year = i64::try_from(index.div_euclid(12)).map_err(|_| Error::SetInvalidArguments)?;
    let new_month =
        i64::try_from(index.rem_euclid(12)).map_err(|_| Error::SetInvalidArguments)? + 1;
    if !(1..=9999).contains(&new_year) {
        return Err(Error::SetInvalidArguments);
    }
    let last = i64::from(calendar::days_in_month(new_year, new_month)?);
    let base = calendar::epoch_seconds(new_year, new_month, day.min(last), hour, minute, second)?;
    let extra = (f[2] * 7 + f[3]) * 86_400 + f[4] * 3_600 + f[5] * 60 + f[6];
    let total = i64::try_from(i128::from(base) + extra).map_err(|_| Error::SetInvalidArguments)?;
    Instant::from_epoch_seconds(total)
}

/// A civil timestamp: the instant and whether the text showed a clock part.
struct Civil {
    instant: Instant,
    has_clock: bool,
}

fn number(text: &str) -> Result<i64> {
    text.trim()
        .parse::<i64>()
        .map_err(|_| Error::SetInvalidArguments)
}

fn parse_civil(text: &str) -> Result<Civil> {
    let text = text.trim();
    let (date, clock) = match text.split_once(' ') {
        Some((d, c)) => (d, Some(c)),
        None => (text, None),
    };
    let parts: Vec<&str> = date.split('-').collect();
    let [y, m, d] = parts.as_slice() else {
        return Err(Error::SetInvalidArguments);
    };
    let (y, m, d) = (number(y)?, number(m)?, number(d)?);
    let clock = match clock {
        Some(c) => {
            let [h, mi, s] = parse_clock(c)?;
            if !(0..24).contains(&h) || !(0..60).contains(&mi) || !(0..60).contains(&s) {
                return Err(Error::SetInvalidArguments);
            }
            [h, mi, s]
        }
        None => [0, 0, 0],
    };
    if !(1..=i64::from(calendar::days_in_month(y, m)?)).contains(&d) {
        return Err(Error::SetInvalidArguments);
    }
    let seconds = calendar::epoch_seconds(y, m, d, clock[0], clock[1], clock[2])?;
    Ok(Civil {
        instant: Instant::from_epoch_seconds(seconds)?,
        has_clock: text.contains(' '),
    })
}

fn parse_clock(text: &str) -> Result<[i64; 3]> {
    let parts: Vec<&str> = text.split(':').collect();
    let [h, m, s] = parts.as_slice() else {
        return Err(Error::SetInvalidArguments);
    };
    Ok([number(h)?, number(m)?, number(s)?])
}

fn show_civil(civil: &Civil, instant: Instant) -> String {
    let [y, mo, d, h, mi, s] = instant.utc_fields();
    if civil.has_clock {
        format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}")
    } else {
        format!("{y:04}-{mo:02}-{d:02}")
    }
}

/// Shows a number of seconds as signed `hours:minutes:seconds`; all parts have the sign of the
/// total and the hours are not limited to a day.
fn show_clock(total: i128) -> String {
    let (h, m, s) = (total / 3600, total % 3600 / 60, total % 60);
    format!("{h}:{m}:{s}")
}

fn clock_seconds(text: &str) -> Result<i128> {
    let [h, m, s] = parse_clock(text)?;
    Ok(i128::from(h) * 3600 + i128::from(m) * 60 + i128::from(s))
}

/// The civil functions on texts, without a zone: `add days`, `add interval`, `add clock`,
/// `combine` and `difference`. Dates are `YYYY-MM-DD` with an optional ` hh:mm:ss`; intervals
/// are `y:M:w:d:h:m:s` and clocks are `h:m:s`, with signs and without a limit on each part.
/// Every result of a date function is in the years 1 to 9999.
///
/// # Errors
/// [`Error::SetInvalidArguments`] for an unknown function, a text of a wrong form, or a result
/// outside the range.
///
/// # References
///
/// - Method: `docs/methods/arithmetic.md#civil` (definition).
/// - Sources: none needed; see the method section.
pub fn civil(function: &str, left: &str, right: &str, subtract: bool) -> Result<String> {
    match function {
        "add days" => {
            let date = parse_civil(left)?;
            let days = number(right)?;
            let moved = add_fields(date.instant, [0, 0, 0, days, 0, 0, 0], subtract)?;
            Ok(show_civil(&date, moved))
        }
        "add interval" | "add clock" => {
            let date = parse_civil(left)?;
            let fields = if function == "add clock" {
                let [h, m, s] = parse_clock(right)?;
                [0, 0, 0, 0, h, m, s]
            } else {
                let parts: Vec<&str> = right.split(':').collect();
                if parts.len() != 7 {
                    return Err(Error::SetInvalidArguments);
                }
                let mut fields = [0; 7];
                for (slot, part) in fields.iter_mut().zip(parts) {
                    *slot = number(part)?;
                }
                fields
            };
            let moved = add_fields(date.instant, fields, subtract)?;
            Ok(show_civil(&date, moved))
        }
        "combine" => {
            let (a, b) = (clock_seconds(left)?, clock_seconds(right)?);
            Ok(show_clock(if subtract { a - b } else { a + b }))
        }
        "difference" => {
            let (a, b) = (parse_civil(left)?, parse_civil(right)?);
            let total =
                i128::from(b.instant.epoch_seconds()) - i128::from(a.instant.epoch_seconds());
            Ok(show_clock(total))
        }
        _ => Err(Error::SetInvalidArguments),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interval::{ParseOptions, Schedule};

    fn interval(text: &str) -> Interval {
        Interval::parse(text, &ParseOptions::default(), &Schedule::standard_week()).unwrap()
    }

    #[test]
    fn a_day_is_added_and_a_month_keeps_the_last_day() {
        let start = Instant::parse_shown_utc("2040-01-31 00:00:00 Etc/UTC").unwrap();
        let day = add_interval(start, &interval("1 day"), false).unwrap();
        assert_eq!(day.utc_fields(), [2040, 2, 1, 0, 0, 0]);
        let month = add_interval(start, &interval("1 month"), false).unwrap();
        assert_eq!(month.utc_fields(), [2040, 2, 29, 0, 0, 0]);
    }

    #[test]
    fn business_time_moves_along_working_hours() {
        let week = Schedule::standard_week();
        let business = Interval::parse("1 business day", &ParseOptions::default(), &week).unwrap();
        // Sunday 10:00 minus one business day is Friday 09:00.
        let sunday = Instant::parse_shown_utc("2040-03-04 10:00:00 Etc/UTC").unwrap();
        let back = add_business(sunday, &business, true, 32_400, &week).unwrap();
        assert_eq!(back.utc_fields(), [2040, 3, 2, 9, 0, 0]);
        // Friday 12:00 plus one business day is Monday 12:00.
        let friday = Instant::parse_shown_utc("2040-03-02 12:00:00 Etc/UTC").unwrap();
        let next = add_business(friday, &business, false, 32_400, &week).unwrap();
        assert_eq!(next.utc_fields(), [2040, 3, 5, 12, 0, 0]);
        assert_eq!(
            add_business(friday, &interval("1 day"), false, 32_400, &week),
            Err(Error::CalculateUnusableOperand)
        );
        assert!(add_business(friday, &business, false, 90_000, &week).is_err());
        let end = Instant::parse_shown_utc("9999-12-31 12:00:00 Etc/UTC").unwrap();
        let far = Interval::parse("100000 business days", &ParseOptions::default(), &week);
        if let Ok(far) = far {
            assert!(add_business(end, &far, false, 32_400, &week).is_err());
        }
    }

    #[test]
    fn out_of_range_and_business_are_typed_errors() {
        let end = Instant::parse_shown_utc("9999-12-31 23:59:59 Etc/UTC").unwrap();
        assert!(add_interval(end, &interval("1 second"), false).is_err());
        assert!(add_interval(end, &interval("1000000 years"), false).is_err());
        assert_eq!(
            add_interval(end, &interval("1 business day"), true),
            Err(Error::CalculateUnusableOperand)
        );
    }

    #[test]
    fn civil_functions_work_and_reject_bad_input_without_panic() {
        assert_eq!(
            civil(
                "difference",
                "2040-02-28 10:20:30",
                "2040-03-01 11:22:33",
                false
            )
            .unwrap(),
            "49:2:3"
        );
        assert_eq!(
            civil("combine", "0:0:0", "1:2:3", true).unwrap(),
            "-1:-2:-3"
        );
        assert_eq!(
            civil("add days", "2040-12-31", "1", false).unwrap(),
            "2041-01-01"
        );
        for bad in [
            "",
            "x",
            "2040-13-01",
            "2040-02-30",
            "2040-01-01 25:00:00",
            "0000-01-01",
        ] {
            assert!(civil("add days", bad, "1", false).is_err(), "{bad}");
            assert!(
                civil("difference", bad, "2040-01-01", false).is_err(),
                "{bad}"
            );
        }
        assert!(civil("add days", "9999-12-31", "1", false).is_err());
        assert!(civil("add days", "2040-01-01", "9223372036854775807", false).is_err());
        assert!(civil("add clock", "2040-01-01", "1:2", false).is_err());
        assert!(civil("add interval", "2040-01-01", "1:2:3", false).is_err());
        assert!(civil("combine", "a:b:c", "0:0:0", false).is_err());
        assert!(civil("nothing", "", "", false).is_err());
    }
}

#[cfg(test)]
mod mode_tests {
    use super::*;
    use crate::interval::ParseOptions;

    fn at(text: &str) -> Instant {
        Instant::parse_shown_utc(&format!("{text} Etc/UTC")).unwrap()
    }

    fn diff(a: &str, b: &str, mode: CalcMode) -> Interval {
        difference(at(a), at(b), mode, &Schedule::standard_week(), 32_400).unwrap()
    }

    #[test]
    fn each_mode_counts_a_long_difference_in_its_own_units() {
        let (a, b) = ("2040-01-31 10:00:00", "2041-03-15 11:30:45");
        assert_eq!(
            diff(a, b, CalcMode::Exact).field_text(),
            "0:0:0:0:9817:30:45"
        );
        assert_eq!(diff(a, b, CalcMode::Semi).field_text(), "0:0:58:3:1:30:45");
        assert_eq!(
            diff(a, b, CalcMode::Approx).field_text(),
            "1:2:-2:-1:-22:-29:-15"
        );
        assert_eq!(
            diff(a, b, CalcMode::Business).field_text(),
            "0:0:0:293:1:30:45"
        );
        assert_eq!(
            diff(b, a, CalcMode::Approx).field_text(),
            "-1:-2:2:1:22:29:15"
        );
    }

    #[test]
    fn business_difference_stops_at_the_end_of_the_work_week() {
        let (a, b) = ("2040-03-01 10:00:00", "2040-03-04 10:00:00");
        assert_eq!(diff(a, b, CalcMode::Business).field_text(), "0:0:0:1:7:0:0");
    }

    #[test]
    fn calendar_inverse_needs_a_date_that_gives_the_answer_back() {
        let one_month = Interval::parse(
            "1 month",
            &ParseOptions::default(),
            &Schedule::standard_week(),
        )
        .unwrap();
        assert_eq!(
            invert_interval(at("2040-02-29 12:00:00"), &one_month).unwrap(),
            at("2040-01-29 12:00:00")
        );
        assert_eq!(
            invert_interval(at("2041-03-31 00:00:00"), &one_month),
            Err(Error::CalculateUnusableOperand)
        );
    }

    #[test]
    fn business_inverse_and_limits_give_typed_errors() {
        let week = Schedule::standard_week();
        let month =
            Interval::parse("0:1:0:0:0:0:0 business", &ParseOptions::default(), &week).unwrap();
        assert_eq!(
            invert_business(at("2040-01-31 12:00:00"), &month, 32_400, &week),
            Err(Error::CalculateUnusableOperand)
        );
        assert!(invert_business(at("9999-12-31 12:00:00"), &month, 32_400, &week).is_err());
        assert!(invert_business(at("2040-01-31 12:00:00"), &month, 90_000, &week).is_err());
        let big = Interval::parse(
            "20000 years",
            &ParseOptions {
                no_normalize: true,
                ..ParseOptions::default()
            },
            &week,
        )
        .unwrap();
        assert_eq!(check_size(&big), Err(Error::SetInvalidArguments));
        assert!(
            difference(
                at("0001-01-01 00:00:00"),
                at("9999-12-31 23:59:59"),
                CalcMode::Approx,
                &week,
                32_400
            )
            .is_ok()
        );
        assert_eq!(CalcMode::from_name("EXACT"), None);
    }
}

/// The local wall-clock time of an instant in a zone, as seconds counted as if the wall clock
/// were UTC.
///
/// # Errors
/// [`Error::ParseUnknownZone`] for an unknown zone; [`Error::DatesOutOfRange`] outside the data.
///
/// # References
///
/// - Method: `docs/methods/arithmetic.md#wall_of` (definition).
/// - Sources: none needed; see the method section.
pub fn wall_of(zone: &str, instant: Instant) -> Result<Instant> {
    let period = period_at_utc(zone, instant.epoch_seconds())?.ok_or(Error::DatesOutOfRange)?;
    Instant::from_epoch_seconds(instant.epoch_seconds() + i64::from(period.utoff))
}

/// The instant of a wall-clock time in a zone. A time shown twice is the later one (standard
/// time). A time that the zone skips is moved with the offset before the change when `later` is
/// true, and with the offset after the change otherwise; with `strict` it is an error.
///
/// # Errors
/// [`Error::CalculateUnusableOperand`] for a skipped time with `strict`; zone errors.
///
/// # References
///
/// - Method: `docs/methods/arithmetic.md#instant_of_wall` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: gap rule for skipped times set by the scenarios; no published source
pub fn instant_of_wall(zone: &str, wall: Instant, later: bool, strict: bool) -> Result<Instant> {
    instant_of_wall_preferring(zone, wall, later, strict, false)
}

/// As [`instant_of_wall`], but a time that the zone shows twice is the daylight one when
/// `prefer_dst` is true (the earlier of the two in the usual change at the end of summer time).
///
/// # Errors
/// As [`instant_of_wall`].
///
/// # References
///
/// - Method: `docs/methods/arithmetic.md#instant_of_wall_preferring` (definition).
/// - Sources: none needed; see the method section.
pub fn instant_of_wall_preferring(
    zone: &str,
    wall: Instant,
    later: bool,
    strict: bool,
    prefer_dst: bool,
) -> Result<Instant> {
    let seconds = wall.epoch_seconds();
    let utc = if let Some(period) = period_at_wall(zone, seconds, prefer_dst)? {
        seconds - i64::from(period.utoff)
    } else if strict {
        return Err(Error::CalculateUnusableOperand);
    } else {
        let probe = if later {
            seconds - 86_400
        } else {
            seconds + 86_400
        };
        let period = period_at_utc(zone, probe)?.ok_or(Error::DatesOutOfRange)?;
        seconds - i64::from(period.utoff)
    };
    Instant::from_epoch_seconds(utc)
}

fn elapsed_seconds(fields: [i64; 7]) -> Result<i64> {
    fields[4]
        .checked_mul(3600)
        .and_then(|h| h.checked_add(fields[5].checked_mul(60)?))
        .and_then(|v| v.checked_add(fields[6]))
        .ok_or(Error::SetInvalidArguments)
}

fn shift_utc(instant: Instant, seconds: i64, subtract: bool) -> Result<Instant> {
    let moved = if subtract {
        instant.epoch_seconds().checked_sub(seconds)
    } else {
        instant.epoch_seconds().checked_add(seconds)
    };
    Instant::from_epoch_seconds(moved.ok_or(Error::SetInvalidArguments)?)
}

/// Adds a standard interval to an instant in a zone, or subtracts it. Years, months, weeks and
/// days move the wall clock; a result that the zone skips moves forward when adding and back when
/// subtracting. Hours, minutes and seconds are elapsed time.
///
/// # Errors
/// As [`add_interval`]; zone errors.
///
/// # References
///
/// - Method: `docs/methods/arithmetic.md#add_interval_in_zone` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
pub fn add_interval_in_zone(
    zone: &str,
    instant: Instant,
    interval: &Interval,
    subtract: bool,
) -> Result<Instant> {
    add_interval_in_zone_preferring(zone, instant, interval, subtract, false)
}

/// As [`add_interval_in_zone`]; a result wall-clock time that the zone shows twice is the
/// daylight one when `prefer_dst` is true.
///
/// # Errors
/// As [`add_interval_in_zone`].
///
/// # References
///
/// - Method: `docs/methods/arithmetic.md#add_interval_in_zone_preferring` (definition).
/// - Sources: none needed; see the method section.
pub fn add_interval_in_zone_preferring(
    zone: &str,
    instant: Instant,
    interval: &Interval,
    subtract: bool,
    prefer_dst: bool,
) -> Result<Instant> {
    if interval.mode() != Mode::Standard {
        return Err(Error::CalculateUnusableOperand);
    }
    let f = interval.fields();
    let moved = if f[..4].iter().all(|v| *v == 0) {
        instant
    } else {
        let start = wall_of(zone, instant)?;
        let wall = add_fields(start, [f[0], f[1], f[2], f[3], 0, 0, 0], subtract)?;
        // A skipped time moves in the direction of the movement.
        // A repeated time is the first one reached from the start: the daylight reading when
        // moving forward, the standard reading when moving back.
        let forward = wall.epoch_seconds() >= start.epoch_seconds();
        let by_flag =
            instant_of_wall_preferring(zone, wall, forward, false, prefer_dst && forward)?;
        if prefer_dst && forward {
            // The first reading reached is the earlier instant; a zone with a negative saving
            // (the clock goes back to the "daylight" reading) shows it with the standard flag.
            let other = instant_of_wall_preferring(zone, wall, forward, false, false)?;
            if other.epoch_seconds() < by_flag.epoch_seconds() {
                other
            } else {
                by_flag
            }
        } else {
            by_flag
        }
    };
    shift_utc(moved, elapsed_seconds(f)?, subtract)
}

/// The instant that gives `date` when the standard interval is added in the zone, if there is
/// one: a wall-clock time that the zone skips has no answer.
///
/// # Errors
/// [`Error::CalculateUnusableOperand`] when no instant gives `date`; zone errors.
///
/// # References
///
/// - Method: `docs/methods/arithmetic.md#invert_interval_in_zone` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
pub fn invert_interval_in_zone(zone: &str, date: Instant, interval: &Interval) -> Result<Instant> {
    if interval.mode() != Mode::Standard {
        return Err(Error::CalculateUnusableOperand);
    }
    let f = interval.fields();
    if f[..2].iter().any(|v| *v != 0) {
        // A calendar step of the operand that leaves the range makes the operand unusable,
        // even when the elapsed part would bring the result back.
        add_fields(wall_of(zone, date)?, [f[0], f[1], 0, 0, 0, 0, 0], true)
            .map_err(|_| Error::CalculateUnusableOperand)?;
    }
    let early = shift_utc(date, elapsed_seconds(f)?, true)?;
    let found = if f[..4].iter().all(|v| *v == 0) {
        early
    } else {
        let wall = wall_of(zone, early)?;
        // Back in the order weeks, years and months, days; days that were taken away go back
        // before the months, days that were added after them.
        let late_days = if f[3] > 0 { f[3] } else { 0 };
        let wall = add_fields(wall, [0, 0, f[2], f[3] - late_days, 0, 0, 0], true)?;
        let wall = add_fields(wall, [f[0], f[1], 0, 0, 0, 0, 0], true)?;
        let wall = add_fields(wall, [0, 0, 0, late_days, 0, 0, 0], true)?;
        instant_of_wall(zone, wall, false, true)?
    };
    if add_interval_in_zone(zone, found, interval, false)? == date {
        Ok(found)
    } else {
        Err(Error::CalculateUnusableOperand)
    }
}

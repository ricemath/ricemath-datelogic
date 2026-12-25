//! Adding, subtracting and comparing dates and durations.
//!
//! This version adds a standard interval to a date in UTC. Business intervals, differences of
//! dates and the calculation modes come with later tasks.

use crate::calendar;
use crate::error::{Error, Result};
use crate::interval::{Interval, Mode, Schedule};
use crate::value::Instant;

/// Adds an interval to an instant, or subtracts it. Years and months move the calendar month and
/// keep the day of the month, or the last day of a shorter month; then weeks, days and the clock
/// part are added as exact lengths.
///
/// # Errors
/// [`Error::CalculateUnusableOperand`] for a business interval;
/// [`Error::SetInvalidArguments`] when the result is outside the years 1 to 9999.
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
    let epoch = i128::from(instant.epoch_seconds());
    let (days, time) = (epoch.div_euclid(86_400), epoch.rem_euclid(86_400));
    // 1970-01-01 is a Thursday, so day 4 is the first Monday.
    let (week, weekday) = ((days - 4).div_euclid(7), (days - 4).rem_euclid(7));
    let mut position = (week * per_week + weekday.min(per_week)) * len;
    if weekday < per_week {
        position += (time - i128::from(day_start)).clamp(0, len);
    }
    let length = interval.length_seconds(schedule);
    position += if subtract { -length } else { length };
    let index = position.div_euclid(len);
    let offset = position.rem_euclid(len);
    let new_days = 4 + index.div_euclid(per_week) * 7 + index.rem_euclid(per_week);
    let total = new_days * 86_400 + i128::from(day_start) + offset;
    let total = i64::try_from(total).map_err(|_| Error::SetInvalidArguments)?;
    Instant::from_epoch_seconds(total)
}

/// Adds seven interval fields (year, month, week, day, hour, minute, second) to an instant, or
/// subtracts them. The rules are those of [`add_interval`].
///
/// # Errors
/// [`Error::SetInvalidArguments`] when the result is outside the years 1 to 9999.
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
        let business = Interval::parse(
            "1 business day",
            &ParseOptions::default(),
            &week,
        )
        .unwrap();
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

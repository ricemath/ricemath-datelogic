//! Adding, subtracting and comparing dates and durations.
//!
//! This version adds a standard interval to a date in UTC. Business intervals, differences of
//! dates and the calculation modes come with later tasks.

use crate::calendar;
use crate::error::{Error, Result};
use crate::interval::{Interval, Mode};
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
    let sign: i128 = if subtract { -1 } else { 1 };
    let f = interval.fields().map(|v| i128::from(v) * sign);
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
    fn out_of_range_and_business_are_typed_errors() {
        let end = Instant::parse_shown_utc("9999-12-31 23:59:59 Etc/UTC").unwrap();
        assert!(add_interval(end, &interval("1 second"), false).is_err());
        assert!(add_interval(end, &interval("1000000 years"), false).is_err());
        assert_eq!(
            add_interval(end, &interval("1 business day"), true),
            Err(Error::CalculateUnusableOperand)
        );
    }
}

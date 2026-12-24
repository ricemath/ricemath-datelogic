//! Civil calendar: leap years, month lengths, day numbers, weekdays and epoch seconds.
//!
//! The calendar is the proleptic Gregorian calendar. The algorithms are the known day-count
//! algorithms for this calendar (days from civil and civil from days, after H. Hinnant's public
//! description of the era method). Year numbers can be any `i64` inside the safe range of the
//! arithmetic; the supported interval of epoch seconds is year 1 to year 9999.
//!
//! Every function returns a typed [`Error`] for an input that is outside its range. None panics.

use crate::error::{Error, Result};

/// Number of years before the current year at which the window of a two-digit year starts.
pub const SHORT_YEAR_WINDOW: i64 = 89;

/// Largest year magnitude that the functions of this module accept without an overflow.
const YEAR_LIMIT: i64 = 1_000_000_000;

/// Seconds in one day.
const DAY_SECONDS: i64 = 86_400;

/// Day number (day 1 is 0001-01-01) of 1970-01-01.
const EPOCH_DAY_NUMBER: i64 = 719_163;

/// Epoch seconds of 0001-01-01 00:00:00 and of 9999-12-31 23:59:59.
pub const MIN_EPOCH_SECONDS: i64 = -62_135_596_800;
/// Epoch seconds of 9999-12-31 23:59:59.
pub const MAX_EPOCH_SECONDS: i64 = 253_402_300_799;

/// Whether `year` is a leap year in the proleptic Gregorian calendar. Year 0 and negative
/// years follow the same rule.
pub fn is_leap_year(year: i64) -> bool {
    year.rem_euclid(4) == 0 && (year.rem_euclid(100) != 0 || year.rem_euclid(400) == 0)
}

/// Number of days in `year`: 365 or 366.
pub fn days_in_year(year: i64) -> u32 {
    if is_leap_year(year) { 366 } else { 365 }
}

/// Number of days in `month` (1 to 12) of `year`.
///
/// # Errors
/// [`Error::SetInvalidArguments`] when the month is not 1 to 12.
pub fn days_in_month(year: i64, month: i64) -> Result<u32> {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Ok(31),
        4 | 6 | 9 | 11 => Ok(30),
        2 => Ok(if is_leap_year(year) { 29 } else { 28 }),
        _ => Err(Error::SetInvalidArguments),
    }
}

/// The lengths of the twelve months of `year`, January first.
pub fn days_in_all_months(year: i64) -> [u32; 12] {
    let mut lengths = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if is_leap_year(year) {
        lengths[1] = 29;
    }
    lengths
}

/// The year that a two-digit text stands for. The window starts [`SHORT_YEAR_WINDOW`] years
/// before `current_year` and has 100 years. `two_digits` is 0 to 99.
///
/// # Errors
/// [`Error::SetInvalidArguments`] when `two_digits` is not 0 to 99.
pub fn expand_short_year(two_digits: i64, current_year: i64) -> Result<i64> {
    if !(0..=99).contains(&two_digits) || current_year.unsigned_abs() > YEAR_LIMIT as u64 {
        return Err(Error::SetInvalidArguments);
    }
    let start = current_year - SHORT_YEAR_WINDOW;
    Ok(start + (two_digits - start).rem_euclid(100))
}

fn check_date(year: i64, month: i64, day: i64) -> Result<()> {
    if year.unsigned_abs() > YEAR_LIMIT as u64 {
        return Err(Error::SetInvalidDate);
    }
    let length = days_in_month(year, month).map_err(|_| Error::SetInvalidDate)?;
    if day < 1 || day > i64::from(length) {
        return Err(Error::SetInvalidDate);
    }
    Ok(())
}

/// Days from 0001-01-01 plus one: day 1 is 0001-01-01. The date must be valid.
///
/// # Errors
/// [`Error::SetInvalidDate`] for a date that does not exist.
pub fn day_number(year: i64, month: i64, day: i64) -> Result<i64> {
    check_date(year, month, day)?;
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let year_of_era = y - era * 400;
    let shifted_month = (month + 9) % 12;
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    // Day 0 of the algorithm is 0000-03-01; 0001-01-01 is 306 days later, and is day 1, so subtract 305.
    Ok(era * 146_097 + day_of_era - 305)
}

/// The date `(year, month, day)` of a day number. Day 1 is 0001-01-01.
///
/// # Errors
/// [`Error::SetInvalidArguments`] when the day number is outside the range of the arithmetic.
pub fn date_of_day_number(number: i64) -> Result<(i64, i64, i64)> {
    if number.unsigned_abs() > (YEAR_LIMIT * 366) as u64 {
        return Err(Error::SetInvalidArguments);
    }
    let z = number + 305;
    let era = z.div_euclid(146_097);
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    Ok((year, month, day))
}

/// Weekday of a date: 1 is Monday and 7 is Sunday.
///
/// For years 1 and later this is the proleptic Gregorian weekday. For year 0 and earlier the
/// scenarios (`weekdays/invalid-and-short-years`, years 0 and -1) show a result one weekday
/// after the proleptic one. The leap days before such a year are counted with a division that
/// rounds toward zero, and this gives that result. Only these two years are given.
///
/// # Errors
/// [`Error::SetInvalidDate`] for a date that does not exist.
pub fn weekday(year: i64, month: i64, day: i64) -> Result<u32> {
    let number = day_number(year, month, day)?;
    let shift = if year < 1 {
        // Difference between the rounding toward zero and the floor of the leap-day count.
        let before = year - 1;
        (before / 4 - before.div_euclid(4)) - (before / 100 - before.div_euclid(100))
            + (before / 400 - before.div_euclid(400))
    } else {
        0
    };
    // 0001-01-01 is a Monday.
    Ok(u32::try_from((number - 1 + shift).rem_euclid(7) + 1).unwrap_or(1))
}

/// Epoch seconds of a civil date and time in UTC. Hour 24 is allowed with minute and second 0.
/// The year must be 1 to 9999.
///
/// # Errors
/// [`Error::SetInvalidDate`] for a date or a year that is not supported, and
/// [`Error::SetInvalidTimeArgument`] for a time that does not exist.
pub fn epoch_seconds(
    year: i64,
    month: i64,
    day: i64,
    hour: i64,
    minute: i64,
    second: i64,
) -> Result<i64> {
    if !(1..=9999).contains(&year) {
        return Err(Error::SetInvalidDate);
    }
    let number = day_number(year, month, day)?;
    let clock_ok =
        (0..24).contains(&hour) && (0..60).contains(&minute) && (0..60).contains(&second)
            || (hour == 24 && minute == 0 && second == 0);
    if !clock_ok {
        return Err(Error::SetInvalidTimeArgument);
    }
    let seconds = (number - EPOCH_DAY_NUMBER) * DAY_SECONDS + hour * 3600 + minute * 60 + second;
    if seconds > MAX_EPOCH_SECONDS {
        return Err(Error::SetInvalidDate);
    }
    Ok(seconds)
}

/// The UTC fields `[year, month, day, hour, minute, second]` of epoch seconds.
///
/// # Errors
/// [`Error::SetInvalidArguments`] when the instant is before year 1 or after year 9999.
pub fn civil_from_epoch(seconds: i64) -> Result<[i64; 6]> {
    if !(MIN_EPOCH_SECONDS..=MAX_EPOCH_SECONDS).contains(&seconds) {
        return Err(Error::SetInvalidArguments);
    }
    let days = seconds.div_euclid(DAY_SECONDS);
    let rest = seconds.rem_euclid(DAY_SECONDS);
    let (year, month, day) = date_of_day_number(days + EPOCH_DAY_NUMBER)?;
    Ok([year, month, day, rest / 3600, rest % 3600 / 60, rest % 60])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leap_rule_covers_the_century_cases() {
        assert!(is_leap_year(2000) && is_leap_year(2040) && is_leap_year(0) && is_leap_year(-4));
        assert!(!is_leap_year(1900) && !is_leap_year(2100) && !is_leap_year(-100));
        assert!(is_leap_year(-400) && !is_leap_year(2041));
    }

    #[test]
    fn month_and_year_lengths_are_right() {
        assert_eq!(days_in_month(2040, 2), Ok(29));
        assert_eq!(days_in_month(2041, 2), Ok(28));
        assert_eq!(days_in_month(2040, 4), Ok(30));
        assert_eq!(days_in_year(1900), 365);
        assert_eq!(days_in_all_months(2040).iter().sum::<u32>(), 366);
    }

    #[test]
    fn a_bad_month_is_a_typed_error() {
        for month in [0, 13, -1, i64::MIN, i64::MAX] {
            assert_eq!(days_in_month(2040, month), Err(Error::SetInvalidArguments));
        }
    }

    #[test]
    fn bad_dates_are_typed_errors_and_never_panic() {
        for (y, m, d) in [
            (2041, 2, 29),
            (2040, 4, 31),
            (2040, 1, 0),
            (i64::MAX, 1, 1),
            (i64::MIN, 1, 1),
        ] {
            assert_eq!(weekday(y, m, d), Err(Error::SetInvalidDate));
            assert_eq!(day_number(y, m, d), Err(Error::SetInvalidDate));
        }
        assert!(date_of_day_number(i64::MAX).is_err() && date_of_day_number(i64::MIN).is_err());
        assert!(civil_from_epoch(i64::MAX).is_err() && civil_from_epoch(i64::MIN).is_err());
        assert!(epoch_seconds(2040, 1, 1, 25, 0, 0).is_err());
        assert!(epoch_seconds(2040, 1, 1, 24, 0, 1).is_err());
        assert!(epoch_seconds(10_000, 1, 1, 0, 0, 0).is_err());
        assert!(expand_short_year(100, 2040).is_err() && expand_short_year(-1, 2040).is_err());
    }

    #[test]
    fn day_numbers_round_trip() {
        assert_eq!(day_number(1, 1, 1), Ok(1));
        for number in (-800_000..4_000_000).step_by(997) {
            let (y, m, d) = date_of_day_number(number).unwrap();
            assert_eq!(day_number(y, m, d), Ok(number));
        }
    }

    #[test]
    fn weekdays_are_right() {
        assert_eq!(weekday(1, 1, 1), Ok(1));
        assert_eq!(weekday(1970, 1, 1), Ok(4));
        assert_eq!(weekday(2040, 2, 29), Ok(3));
        assert_eq!(weekday(0, 1, 1), Ok(7));
        assert_eq!(weekday(-1, 1, 1), Ok(6));
    }

    #[test]
    fn epoch_seconds_round_trip() {
        assert_eq!(epoch_seconds(1970, 1, 1, 0, 0, 0), Ok(0));
        assert_eq!(epoch_seconds(2040, 2, 29, 12, 34, 56), Ok(2_214_131_696));
        assert_eq!(epoch_seconds(1, 1, 1, 0, 0, 0), Ok(MIN_EPOCH_SECONDS));
        assert_eq!(
            epoch_seconds(9999, 12, 31, 23, 59, 59),
            Ok(MAX_EPOCH_SECONDS)
        );
        assert_eq!(civil_from_epoch(-1), Ok([1969, 12, 31, 23, 59, 59]));
        assert_eq!(civil_from_epoch(MIN_EPOCH_SECONDS), Ok([1, 1, 1, 0, 0, 0]));
    }

    #[test]
    fn short_years_use_the_window() {
        assert_eq!(expand_short_year(0, 2040), Ok(2000));
        assert_eq!(expand_short_year(40, 2040), Ok(2040));
        assert_eq!(expand_short_year(51, 2040), Ok(1951));
        assert_eq!(expand_short_year(50, 2040), Ok(2050));
    }
}

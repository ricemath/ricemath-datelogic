//! Week rules: the first weekday of a week, the rule that selects week one, week numbers, the
//! number of weeks in a year and the first day of a week or of a week-year.
//!
//! A rule `janN` makes week one the week that contains January N. A rule `dowN` makes it the week
//! that contains the first weekday N of January. The rule `firstweekday` makes week one start on
//! the first day of January that has the configured first weekday. Weekdays are 1 (Monday) to 7
//! (Sunday). The dates are the proleptic Gregorian dates of [`crate::calendar`].
//!
//! Every function returns a typed [`Error`] for an input outside its range. None panics.

use crate::calendar::{date_of_day_number, day_number, weekday};
use crate::error::{Error, Result};

/// The rule that selects week one of a year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeekOneRule {
    /// Week one contains January N (1 to 7).
    January(u8),
    /// Week one contains the first weekday N (1 to 7) of January.
    Weekday(u8),
    /// Week one starts on the first configured first weekday of January.
    FirstWeekday,
}

impl WeekOneRule {
    /// Reads a rule name: `jan1` to `jan7`, `dow1` to `dow7` or `firstweekday`. The case of the
    /// letters does not matter.
    ///
    /// # Errors
    /// [`Error::SetUnknownOption`] for any other text.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/week.md#weekonerule-parse` (definition).
    /// - Sources: none needed; see the method section.
    pub fn parse(text: &str) -> Result<Self> {
        let lower = text.to_ascii_lowercase();
        if lower == "firstweekday" {
            return Ok(Self::FirstWeekday);
        }
        let digit = |rest: &str| match rest.as_bytes() {
            [d @ b'1'..=b'7'] => Some(d - b'0'),
            _ => None,
        };
        if let Some(n) = lower.strip_prefix("jan").and_then(digit) {
            return Ok(Self::January(n));
        }
        if let Some(n) = lower.strip_prefix("dow").and_then(digit) {
            return Ok(Self::Weekday(n));
        }
        Err(Error::SetUnknownOption)
    }
}

/// A week configuration: first weekday and week-one rule. The default is Monday and `jan4`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeekRules {
    first_weekday: u8,
    rule: WeekOneRule,
}

impl Default for WeekRules {
    fn default() -> Self {
        Self {
            first_weekday: 1,
            rule: WeekOneRule::January(4),
        }
    }
}

impl WeekRules {
    /// A configuration. `first_weekday` is 1 (Monday) to 7 (Sunday).
    ///
    /// # Errors
    /// [`Error::SetUnknownOption`] when the weekday is not 1 to 7.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/week.md#weekrules-new` (definition).
    /// - Sources: none needed; see the method section.
    pub fn new(first_weekday: i64, rule: WeekOneRule) -> Result<Self> {
        match u8::try_from(first_weekday) {
            Ok(first_weekday @ 1..=7) => Ok(Self {
                first_weekday,
                rule,
            }),
            _ => Err(Error::SetUnknownOption),
        }
    }

    /// The first weekday of a week, 1 to 7.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/week.md#weekrules-first_weekday` (definition).
    /// - Sources: none needed; see the method section.
    pub fn first_weekday(&self) -> u8 {
        self.first_weekday
    }

    /// The week-one rule.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/week.md#weekrules-rule` (definition).
    /// - Sources: none needed; see the method section.
    pub fn rule(&self) -> WeekOneRule {
        self.rule
    }

    /// The same rule with another first weekday.
    ///
    /// # Errors
    /// [`Error::SetUnknownOption`] when the weekday is not 1 to 7.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/week.md#weekrules-with_first_weekday` (definition).
    /// - Sources: none needed; see the method section.
    pub fn with_first_weekday(&self, first_weekday: i64) -> Result<Self> {
        Self::new(first_weekday, self.rule)
    }

    /// The day number of the first day of week one of `year`.
    ///
    /// # Errors
    /// [`Error::SetInvalidDate`] when the year is outside the range of the calendar.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/week.md#weekrules-week_year_start_number` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: week rules are set by the scenarios; the standard that they follow (ISO 8601) is paid and was not read; no derivation written
    pub fn week_year_start_number(&self, year: i64) -> Result<i64> {
        let jan1 = i64::from(weekday(year, 1, 1)?);
        let first = i64::from(self.first_weekday);
        // Day of January that the rule selects.
        let target = match self.rule {
            WeekOneRule::January(n) => i64::from(n),
            WeekOneRule::Weekday(n) => 1 + (i64::from(n) - jan1).rem_euclid(7),
            WeekOneRule::FirstWeekday => 1 + (first - jan1).rem_euclid(7),
        };
        let target_weekday = (jan1 - 1 + target - 1).rem_euclid(7) + 1;
        Ok(day_number(year, 1, target)? - (target_weekday - first).rem_euclid(7))
    }

    /// The date `(year, month, day)` of the first day of week one of `year`.
    ///
    /// # Errors
    /// [`Error::SetInvalidDate`] when the year is outside the range of the calendar.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/week.md#weekrules-week_year_start` (definition).
    /// - Sources: none needed; see the method section.
    pub fn week_year_start(&self, year: i64) -> Result<(i64, i64, i64)> {
        date_of_day_number(self.week_year_start_number(year)?)
    }

    /// The number of weeks of the week-year `year`.
    ///
    /// # Errors
    /// [`Error::SetInvalidDate`] when the year is outside the range of the calendar.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/week.md#weekrules-weeks_in_year` (definition).
    /// - Sources: none needed; see the method section.
    pub fn weeks_in_year(&self, year: i64) -> Result<i64> {
        let next = year.checked_add(1).ok_or(Error::SetInvalidDate)?;
        let days = self.week_year_start_number(next)? - self.week_year_start_number(year)?;
        Ok(days.div_euclid(7))
    }

    /// The week-year and the week number of a date.
    ///
    /// # Errors
    /// [`Error::SetInvalidDate`] for a date that does not exist.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/week.md#weekrules-week_pair` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: week rules are set by the scenarios; the standard that they follow (ISO 8601) is paid and was not read; no derivation written
    pub fn week_pair(&self, year: i64, month: i64, day: i64) -> Result<(i64, i64)> {
        let number = day_number(year, month, day)?;
        let mut week_year = year;
        if number >= self.week_year_start_number(year + 1)? {
            week_year = year + 1;
        } else if number < self.week_year_start_number(year)? {
            week_year = year - 1;
        }
        let start = self.week_year_start_number(week_year)?;
        Ok((week_year, (number - start).div_euclid(7) + 1))
    }

    /// The week number of a date inside its own calendar year: 0 for a date in the last week of
    /// the year before, and 53 for a date in week one of the next year.
    ///
    /// # Errors
    /// [`Error::SetInvalidDate`] for a date that does not exist.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/week.md#weekrules-week_in_calendar_year` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: week rules are set by the scenarios; no published source; method section describes the code only
    pub fn week_in_calendar_year(&self, year: i64, month: i64, day: i64) -> Result<i64> {
        let number = day_number(year, month, day)?;
        if number >= self.week_year_start_number(year + 1)? {
            return Ok(53);
        }
        let start = self.week_year_start_number(year)?;
        if number < start {
            return Ok(0);
        }
        Ok((number - start).div_euclid(7) + 1)
    }

    /// The date of the first day of week `week` of the week-year `week_year`.
    ///
    /// # Errors
    /// [`Error::SetInvalidArguments`] when the week is not 1 to 53 (week 53 can fall in the next year),
    /// and [`Error::SetInvalidDate`] when the year is outside the range of the calendar.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/week.md#weekrules-week_start` (definition).
    /// - Sources: none needed; see the method section.
    pub fn week_start(&self, week_year: i64, week: i64) -> Result<(i64, i64, i64)> {
        if !(1..=53).contains(&week) {
            return Err(Error::SetInvalidArguments);
        }
        date_of_day_number(self.week_year_start_number(week_year)? + (week - 1) * 7)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_rules_follow_the_iso_pattern() {
        let rules = WeekRules::default();
        assert_eq!(rules.week_year_start(2024), Ok((2024, 1, 1)));
        assert_eq!(rules.week_year_start(2021), Ok((2021, 1, 4)));
        assert_eq!(rules.weeks_in_year(2020), Ok(53));
        assert_eq!(rules.weeks_in_year(2021), Ok(52));
        assert_eq!(rules.week_pair(2040, 1, 1), Ok((2039, 52)));
        assert_eq!(rules.week_start(2040, 53), Ok((2040, 12, 31)));
    }

    #[test]
    fn other_rules_move_week_one() {
        let jan1 = WeekRules::new(1, WeekOneRule::January(1)).unwrap();
        assert_eq!(jan1.week_year_start(2022), Ok((2021, 12, 27)));
        let dow7 = WeekRules::new(1, WeekOneRule::Weekday(7)).unwrap();
        assert_eq!(dow7.week_year_start(2023), Ok((2022, 12, 26)));
        let first = WeekRules::new(3, WeekOneRule::FirstWeekday).unwrap();
        assert_eq!(first.week_year_start(2023), Ok((2023, 1, 4)));
    }

    #[test]
    fn calendar_year_week_numbers_use_zero_and_53() {
        let rules = WeekRules::default();
        assert_eq!(rules.week_in_calendar_year(2039, 1, 1), Ok(0));
        assert_eq!(rules.week_in_calendar_year(2040, 12, 31), Ok(53));
    }

    #[test]
    fn rule_names_are_strict() {
        assert_eq!(WeekOneRule::parse("JAN4"), Ok(WeekOneRule::January(4)));
        assert_eq!(WeekOneRule::parse("dow7"), Ok(WeekOneRule::Weekday(7)));
        for bad in [
            "",
            "jan0",
            "jan8",
            "dow0",
            "dow8",
            "jan10",
            "first-day",
            "jan",
        ] {
            assert_eq!(WeekOneRule::parse(bad), Err(Error::SetUnknownOption));
        }
        assert!(WeekRules::new(0, WeekOneRule::FirstWeekday).is_err());
        assert!(WeekRules::new(8, WeekOneRule::FirstWeekday).is_err());
    }

    #[test]
    fn bad_input_is_a_typed_error_and_never_a_panic() {
        let rules = WeekRules::default();
        for year in [i64::MIN, i64::MAX, 2_000_000_000, -2_000_000_000] {
            assert!(rules.week_year_start(year).is_err());
            assert!(rules.weeks_in_year(year).is_err());
        }
        assert!(rules.week_pair(2040, 2, 30).is_err());
        assert!(rules.week_pair(i64::MAX, 1, 1).is_err());
        assert!(rules.week_in_calendar_year(i64::MIN, 1, 1).is_err());
        for week in [i64::MIN, -1, 0, 54, i64::MAX] {
            assert!(rules.week_start(2040, week).is_err());
        }
        assert!(rules.week_start(2039, 54).is_err());
    }
}

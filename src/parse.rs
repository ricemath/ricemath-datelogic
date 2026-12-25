//! Reading dates, times and durations from text.
//!
//! This version reads the ISO 8601 date forms, complete and truncated (ISO 8601-1, calendar,
//! ordinal and week dates, with the omitted parts of ISO 8601:2000 truncated forms).

use crate::calendar;
use crate::error::{Error, Result};
use crate::settings::ShortYearRule;
use crate::week::{WeekOneRule, WeekRules};

/// The ISO forms. Each form is a template, read from left to right:
/// `4` four-digit year, `2` two-digit year, `C` century (two digits), `1` one-digit year of the
/// decade, `M` month, `D` day, `J` day of the year (three digits), `w` week (two digits),
/// `d` weekday 1 to 7. `-` and `W` stand for themselves. The forms have different shapes, so
/// at most one form fits a text.
pub const ISO_TEMPLATES: &[&str] = &[
    // Calendar dates.
    "4MD", "4-M-D", "2MD", "2-M-D", "-2MD", "-2-M-D", "--MD", "--M-D", "---D",
    // Ordinal dates.
    "4J", "4-J", "2J", "2-J", "-2J", "-2-J", "-J", // Week dates.
    "4Wwd", "4-Ww-d", "2Wwd", "2-Ww-d", "-2Wwd", "-2-Ww-d", "-1Wwd", "-1-Ww-d", "-Wwd", "-Ww-d",
    "-W-d", "---d", // Truncated forms.
    "4-M", "4", "C", "-2M", "-2-M", "-2", "--M", "4Ww", "4-Ww", "2Ww", "2-Ww", "-2Ww", "-2-Ww",
    "-Ww",
];

/// The parts that a template reads from a text.
#[derive(Default)]
struct Parts {
    year4: Option<i64>,
    year2: Option<i64>,
    century: Option<i64>,
    year1: Option<i64>,
    month: Option<i64>,
    day: Option<i64>,
    ordinal: Option<i64>,
    week: Option<i64>,
    weekday: Option<i64>,
}

fn read_digits(text: &[u8], at: &mut usize, count: usize) -> Option<i64> {
    let part = text.get(*at..*at + count)?;
    if !part.iter().all(u8::is_ascii_digit) {
        return None;
    }
    *at += count;
    Some(part.iter().fold(0, |n, d| n * 10 + i64::from(d - b'0')))
}

/// Reads `text` with one template, or `None` when the text does not fit it.
fn read_template(template: &str, text: &str) -> Option<Parts> {
    let bytes = text.as_bytes();
    let mut at = 0;
    let mut parts = Parts::default();
    for symbol in template.bytes() {
        match symbol {
            b'-' | b'W' => {
                if bytes.get(at) != Some(&symbol) {
                    return None;
                }
                at += 1;
            }
            b'4' => parts.year4 = Some(read_digits(bytes, &mut at, 4)?),
            b'2' => parts.year2 = Some(read_digits(bytes, &mut at, 2)?),
            b'C' => parts.century = Some(read_digits(bytes, &mut at, 2)?),
            b'1' => parts.year1 = Some(read_digits(bytes, &mut at, 1)?),
            b'M' => parts.month = Some(read_digits(bytes, &mut at, 2)?),
            b'D' => parts.day = Some(read_digits(bytes, &mut at, 2)?),
            b'J' => parts.ordinal = Some(read_digits(bytes, &mut at, 3)?),
            b'w' => parts.week = Some(read_digits(bytes, &mut at, 2)?),
            b'd' => parts.weekday = Some(read_digits(bytes, &mut at, 1)?),
            _ => return None,
        }
    }
    (at == bytes.len()).then_some(parts)
}

/// The year of a two-digit text under a short-year rule.
fn short_year(two: i64, rule: ShortYearRule, current_year: i64) -> i64 {
    let window = |start: i64| start + (two - start).rem_euclid(100);
    match rule {
        ShortYearRule::Window(n) => window(current_year - i64::from(n)),
        ShortYearRule::PresentCentury => current_year.div_euclid(100) * 100 + two,
        ShortYearRule::Century(n) => i64::from(n) * 100 + two,
        ShortYearRule::StartYear(start) => window(i64::from(start)),
    }
}

/// Reads a complete or truncated ISO 8601 date. Omitted parts come from `today`
/// (`[year, month, day]`); a two-digit year follows `rule`. A truncated form that stops at the
/// month, the year or the week gives the first day of that period.
///
/// Weeks are ISO weeks: they start on Monday and week one contains January 4.
///
/// Decisions where the scenarios are silent: a form that is not in [`ISO_TEMPLATES`] is rejected,
/// as is a date that does not exist (month 13, day 30 in February, ordinal 366 in a common year,
/// week 53 in a year with 52 weeks, weekday 0, 8 or 9).
///
/// # Errors
/// [`Error::ParseEmpty`] for an empty text, [`Error::ParseUnrecognized`] for a text that fits no
/// form, [`Error::ParseInvalidDate`] for a date that does not exist or is outside the calendar.
pub fn parse_iso_date(text: &str, today: [i64; 3], rule: ShortYearRule) -> Result<[i64; 3]> {
    if text.is_empty() {
        return Err(Error::ParseEmpty);
    }
    let parts = ISO_TEMPLATES
        .iter()
        .find_map(|template| read_template(template, text))
        .ok_or(Error::ParseUnrecognized)?;
    parse_parts(&parts, today, rule)
}

/// The date of the parts that a template read.
fn parse_parts(parts: &Parts, today: [i64; 3], rule: ShortYearRule) -> Result<[i64; 3]> {
    let date = resolve(parts, today, rule)?;
    if (1..=9999).contains(&date[0]) {
        Ok(date)
    } else {
        Err(Error::ParseInvalidDate)
    }
}

fn resolve(parts: &Parts, today: [i64; 3], rule: ShortYearRule) -> Result<[i64; 3]> {
    let invalid = |_| Error::ParseInvalidDate;
    let [current_year, current_month, current_day] = today;
    let year = if let Some(y) = parts.year4 {
        y
    } else if let Some(two) = parts.year2 {
        short_year(two, rule, current_year)
    } else if let Some(c) = parts.century {
        c * 100
    } else if let Some(one) = parts.year1 {
        current_year.div_euclid(10) * 10 + one
    } else {
        current_year
    };
    let iso = WeekRules::new(1, WeekOneRule::January(4)).map_err(invalid)?;
    let week_start = |week_year: i64, week: i64| -> Result<[i64; 3]> {
        if week < 1 || week > iso.weeks_in_year(week_year).map_err(invalid)? {
            return Err(Error::ParseInvalidDate);
        }
        let (y, m, d) = iso.week_start(week_year, week).map_err(invalid)?;
        Ok([y, m, d])
    };
    let in_week = |start: [i64; 3], weekday: i64| -> Result<[i64; 3]> {
        if !(1..=7).contains(&weekday) {
            return Err(Error::ParseInvalidDate);
        }
        let number = calendar::day_number(start[0], start[1], start[2]).map_err(invalid)?;
        let (y, m, d) = calendar::date_of_day_number(number + weekday - 1).map_err(invalid)?;
        Ok([y, m, d])
    };
    if let Some(ordinal) = parts.ordinal {
        if ordinal < 1 || ordinal > i64::from(calendar::days_in_year(year)) {
            return Err(Error::ParseInvalidDate);
        }
        let (month, day) = calendar::date_of_ordinal(year, ordinal).map_err(invalid)?;
        return Ok([year, month, day]);
    }
    if let Some(week) = parts.week {
        return in_week(week_start(year, week)?, parts.weekday.unwrap_or(1));
    }
    if let Some(weekday) = parts.weekday {
        // A weekday of the current week: `---3` and `-W-3`.
        let (week_year, week) = iso
            .week_pair(current_year, current_month, current_day)
            .map_err(invalid)?;
        return in_week(week_start(week_year, week)?, weekday);
    }
    let month = parts.month.unwrap_or(if parts.day.is_some() {
        current_month
    } else {
        1
    });
    let day = parts.day.unwrap_or(1);
    let length = calendar::days_in_month(year, month).map_err(invalid)?;
    if day < 1 || day > i64::from(length) {
        return Err(Error::ParseInvalidDate);
    }
    calendar::day_number(year, month, day).map_err(invalid)?;
    Ok([year, month, day])
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODAY: [i64; 3] = [2040, 2, 28];
    const RULE: ShortYearRule = ShortYearRule::Window(89);

    #[test]
    fn complete_and_truncated_forms() {
        let read = |t| parse_iso_date(t, TODAY, RULE);
        assert_eq!(read("2040-W09-3"), Ok([2040, 2, 29]));
        assert_eq!(read("-W-3"), Ok([2040, 2, 29]));
        assert_eq!(read("---29"), Ok([2040, 2, 29]));
        assert_eq!(read("2040060"), Ok([2040, 2, 29]));
        assert_eq!(read("20"), Ok([2000, 1, 1]));
        assert_eq!(read("-4002"), Ok([2040, 2, 1]));
    }

    #[test]
    fn bad_text_is_a_typed_error_and_never_a_panic() {
        let read = |t| parse_iso_date(t, TODAY, RULE);
        assert_eq!(read(""), Err(Error::ParseEmpty));
        assert_eq!(read("2040-2-29"), Err(Error::ParseUnrecognized));
        assert_eq!(read("20é0"), Err(Error::ParseUnrecognized));
        assert_eq!(read("2041-02-29"), Err(Error::ParseInvalidDate));
        assert_eq!(read("2041-366"), Err(Error::ParseInvalidDate));
        assert_eq!(read("2041-W53-1"), Err(Error::ParseInvalidDate));
        assert_eq!(read("2040-W09-8"), Err(Error::ParseInvalidDate));
        assert_eq!(read("2040-13-01"), Err(Error::ParseInvalidDate));
    }
}

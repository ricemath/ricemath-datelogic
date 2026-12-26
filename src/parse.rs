//! Reading dates, times and durations from text.
//!
//! This version reads the ISO 8601 date forms, complete and truncated (ISO 8601-1, calendar,
//! ordinal and week dates, with the omitted parts of ISO 8601:2000 truncated forms).

use crate::calendar;
use crate::error::{Error, Result};
use crate::language::WordTable;
use crate::settings::{Context, ShortYearRule};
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
    "-Ww", "Ww",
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
                // The week letter can be lower case: `2040w093`.
                if !bytes
                    .get(at)
                    .is_some_and(|b| b.eq_ignore_ascii_case(&symbol))
                {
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
///
/// # References
///
/// - Method: `docs/methods/parse.md#short_year` (definition).
/// - Sources: none needed; see the method section.
pub fn short_year(two: i64, rule: ShortYearRule, current_year: i64) -> i64 {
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
///
/// # References
///
/// - Method: `docs/methods/parse.md#parse_iso_date` (definition).
/// - Sources: none needed; see the method section.
pub fn parse_iso_date(text: &str, today: [i64; 3], rule: ShortYearRule) -> Result<[i64; 3]> {
    match WeekRules::new(1, WeekOneRule::January(4)) {
        Ok(iso) => parse_iso_date_with(text, today, rule, &iso),
        Err(_) => Err(Error::ParseInvalidDate),
    }
}

/// Like [`parse_iso_date`], with the given week rules for the week forms: the weekday number 1 is
/// the first day of such a week.
///
/// # Errors
/// As [`parse_iso_date`].
///
/// # References
///
/// - Method: `docs/methods/parse.md#parse_iso_date_with` (definition).
/// - Sources: none needed; see the method section.
pub fn parse_iso_date_with(
    text: &str,
    today: [i64; 3],
    rule: ShortYearRule,
    weeks: &WeekRules,
) -> Result<[i64; 3]> {
    if text.is_empty() {
        return Err(Error::ParseEmpty);
    }
    let parts = ISO_TEMPLATES
        .iter()
        .find_map(|template| read_template(template, text))
        .ok_or(Error::ParseUnrecognized)?;
    parse_parts(&parts, today, rule, weeks)
}

/// The date of the parts that a template read.
fn parse_parts(
    parts: &Parts,
    today: [i64; 3],
    rule: ShortYearRule,
    weeks: &WeekRules,
) -> Result<[i64; 3]> {
    let date = resolve(parts, today, rule, weeks)?;
    if (1..=9999).contains(&date[0]) {
        Ok(date)
    } else {
        Err(Error::ParseInvalidDate)
    }
}

fn resolve(
    parts: &Parts,
    today: [i64; 3],
    rule: ShortYearRule,
    weeks: &WeekRules,
) -> Result<[i64; 3]> {
    let invalid = |_| Error::ParseInvalidDate;
    let [current_year, current_month, current_day] = today;
    // A one-digit year names the year of the current decade. Another digit is rejected.
    if parts
        .year1
        .is_some_and(|d| d != current_year.rem_euclid(10))
    {
        return Err(Error::ParseUnrecognized);
    }
    let year = if let Some(y) = parts.year4 {
        y
    } else if let Some(two) = parts.year2 {
        short_year(two, rule, current_year)
    } else if let Some(c) = parts.century {
        c * 100
    } else {
        current_year
    };
    let iso = weeks;
    let yearless = parts.year4.is_none()
        && parts.year2.is_none()
        && parts.century.is_none()
        && parts.year1.is_none();
    let week_start = |week_year: i64, week: i64| -> Result<[i64; 3]> {
        if !(1..=53).contains(&week) {
            return Err(Error::ParseInvalidDate);
        }
        // A week form without a year can name week 53 of a year that has 52 weeks: the date
        // is then in the first week of the next year.
        if !yearless && week > iso.weeks_in_year(week_year).map_err(invalid)? {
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

/// A date read from text, with the moment of the day that the text means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateText {
    /// `[year, month, day]`.
    pub date: [i64; 3],
    /// `true` when the text means the last second of the day (a month and year read as `last`).
    pub end_of_day: bool,
}

/// The kind of a piece of text.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Piece<'a> {
    Number(&'a str),
    Month(i64),
}

/// Cuts a text into pieces and a shape string: `M` for a month name, `n` for a number, and the
/// separators `/`, `:` and ` ` for themselves.
fn tokenize<'a>(text: &'a str, words: &WordTable) -> Result<(Vec<Piece<'a>>, String)> {
    let mut pieces = Vec::new();
    let mut shape = String::new();
    let mut start = 0;
    let mut kind = 0; // 0 separator, 1 digits, 2 letters
    let mut last_separator = true;
    let flush = |from: usize,
                 to: usize,
                 kind: u8,
                 pieces: &mut Vec<Piece<'a>>,
                 shape: &mut String|
     -> Result<()> {
        match kind {
            1 => {
                pieces.push(Piece::Number(&text[from..to]));
                shape.push('n');
            }
            2 => {
                let month = words
                    .month_of(&text[from..to])
                    .ok_or(Error::ParseUnrecognized)?;
                pieces.push(Piece::Month(month));
                shape.push('M');
            }
            _ => {}
        }
        Ok(())
    };
    for (at, c) in text.char_indices() {
        let now = if c.is_ascii_digit() {
            1
        } else if c.is_alphabetic() {
            2
        } else if matches!(c, '/' | ':' | ' ') {
            0
        } else {
            return Err(Error::ParseUnrecognized);
        };
        if now != kind || now == 0 {
            flush(start, at, kind, &mut pieces, &mut shape)?;
            start = at;
            kind = now;
        }
        if now == 0 {
            if last_separator {
                return Err(Error::ParseUnrecognized);
            }
            shape.push(c);
            start = at + 1;
        }
        last_separator = now == 0;
    }
    if last_separator {
        return Err(Error::ParseUnrecognized);
    }
    flush(start, text.len(), kind, &mut pieces, &mut shape)?;
    Ok((pieces, shape))
}

/// The roles of the numbers of a shape that has a month name: `d` day, `y` year. `None` when
/// the shape is not a date form.
fn named_roles(shape: &str, first_len: usize) -> Option<&'static str> {
    let year_first = first_len == 4;
    Some(match shape {
        "Mn" | "M/n" | "nM" | "n/M" => "d",
        "M/n/n" | "M/n n" | "Mn n" | "n/M n" | "nM n" => "dy",
        "n/M/n" | "nMn" => {
            if year_first {
                "yd"
            } else {
                "dy"
            }
        }
        "n M/n" | "n nM" | "n n/M" | "n n M" => "yd",
        "M n" | "n M" => "d",
        "M n n" => "dy",
        "n M n" => {
            if year_first {
                "yd"
            } else {
                "dy"
            }
        }
        // A two-digit year before a month name that is joined to its day is not a form.
        "n Mn" if year_first => "yd",
        "n Mn" => "dy",
        _ => return None,
    })
}

fn year_of(digits: &str, today_year: i64, rule: ShortYearRule) -> Result<i64> {
    let value = digits.bytes().fold(0, |n, d| n * 10 + i64::from(d - b'0'));
    match digits.len() {
        4 => Ok(value),
        2 => Ok(short_year(value, rule, today_year)),
        _ => Err(Error::ParseUnrecognized),
    }
}

fn small_of(digits: &str) -> Result<i64> {
    if digits.len() > 2 {
        return Err(Error::ParseUnrecognized);
    }
    Ok(digits.bytes().fold(0, |n, d| n * 10 + i64::from(d - b'0')))
}

/// Reads a date from the usual numeric and named forms, and the ISO forms.
///
/// Forms (`d` day, `y` year of two or four digits, `m` month number, `Mon` a month name of
/// `words`, any letter case): `m/d`, `m/d/y` (or `d/m`, `d/m/y` when `context` has the day first),
/// `yyyy/m/d`, `yyyy:m:d`; with a month name `Mon/d`, `Mon/d/y`, `d/Mon`, `d/Mon/y`, `yyyy/Mon/d`,
/// those with a blank before or after the year, and the joined forms `Mond`, `Mondyy`,
/// `Mondyyyy`, `dMon`, `dMony`, `yyyyMond`, with a blank before or after the year. A month name
/// with a four-digit year alone (`Mon2040`, `2040Mon`, `Mon/2040`, `2040/Mon`) is allowed only
/// when the setting `MonthYearOrder` is `first` or `last`; it gives the first day, or the last
/// second of the last day. In the default mode `Mon2040` reads day 20 and year 40.
///
/// Decisions where the scenarios are silent: any other shape is rejected, also a blank between
/// the month name and the day, a two-digit year before a joined month and day (`40 Feb29`), a
/// year of three digits, and a day or month of more than two digits.
///
/// # Errors
/// [`Error::ParseEmpty`] for an empty text, [`Error::ParseUnrecognized`] for a text that fits no
/// form, [`Error::ParseInvalidDate`] for a date that does not exist.
///
/// # References
///
/// - Method: `docs/methods/parse.md#parse_date_text` (definition).
/// - Sources: none needed; see the method section.
pub fn parse_date_text(
    text: &str,
    today: [i64; 3],
    context: &Context,
    words: &WordTable,
) -> Result<DateText> {
    parse_date_text_with(text, today, context, words, true)
}

/// Like [`parse_date_text`]; with `allow_iso` false the ISO 8601 forms are not tried first.
///
/// # Errors
/// The errors of [`parse_date_text`].
///
/// # References
///
/// - Method: `docs/methods/parse.md#parse_date_text_with` (definition).
/// - Sources: none needed; see the method section.
pub fn parse_date_text_with(
    text: &str,
    today: [i64; 3],
    context: &Context,
    words: &WordTable,
    allow_iso: bool,
) -> Result<DateText> {
    let rule = context.short_year_rule();
    let plain = |date| DateText {
        date,
        end_of_day: false,
    };
    if text.is_empty() {
        return Err(Error::ParseEmpty);
    }
    if allow_iso {
        if let Ok(date) = parse_iso_date(text, today, rule) {
            return Ok(plain(date));
        }
    }
    let (pieces, shape) = tokenize(text, words)?;
    let numbers: Vec<&str> = pieces
        .iter()
        .filter_map(|p| match p {
            Piece::Number(n) => Some(*n),
            Piece::Month(_) => None,
        })
        .collect();
    let month = pieces.iter().find_map(|p| match p {
        Piece::Month(m) => Some(*m),
        Piece::Number(_) => None,
    });
    let [today_year, _, _] = today;
    let first_len = numbers.first().map_or(0, |n| n.len());
    let (year, month, day) = match month {
        None => {
            let (year, a, b) = match (shape.as_str(), numbers.as_slice()) {
                ("n/n", [a, b]) => (None, small_of(a)?, small_of(b)?),
                ("n/n/n" | "n:n:n", [a, b, c]) if first_len == 4 => (
                    Some(year_of(a, today_year, rule)?),
                    small_of(b)?,
                    small_of(c)?,
                ),
                ("n/n/n", [a, b, c]) => (
                    Some(year_of(c, today_year, rule)?),
                    small_of(a)?,
                    small_of(b)?,
                ),
                _ => return Err(Error::ParseUnrecognized),
            };
            let year_first = first_len == 4 && year.is_some();
            let (m, d) = if year_first || context.us_order() {
                (a, b)
            } else {
                (b, a)
            };
            (year.unwrap_or(today_year), m, d)
        }
        Some(month) => {
            let four = numbers.len() == 1 && first_len == 4;
            if four && matches!(shape.as_str(), "M/n" | "nM" | "n/M" | "Mn" | "M n" | "n M") {
                if let Some(first) = context.month_year_order() {
                    let year = year_of(numbers[0], today_year, rule)?;
                    return month_year(year, month, first);
                }
                if !matches!(shape.as_str(), "Mn" | "M n") {
                    return Err(Error::ParseUnrecognized);
                }
            }
            // Without `MonthYearOrder`, digits that follow a month name are a day and a year:
            // `Jun 2040` is June 20, year 40.
            let joined = shape == "Mn"
                || (numbers.len() == 1
                    && matches!(first_len, 4 | 6)
                    && matches!(shape.as_str(), "M n" | "n M"));
            if joined && first_len > 2 {
                // Joined digits: day of two digits, then a year of two or four digits.
                let (day, year) = numbers[0].split_at(2);
                let year = year_of(year, today_year, rule)?;
                (year, month, small_of(day)?)
            } else {
                let roles = named_roles(&shape, first_len).ok_or(Error::ParseUnrecognized)?;
                let mut year = today_year;
                let mut day = 0;
                for (role, digits) in roles.chars().zip(&numbers) {
                    if role == 'd' {
                        day = small_of(digits)?;
                    } else {
                        year = year_of(digits, today_year, rule)?;
                    }
                }
                (year, month, day)
            }
        }
    };
    let invalid = |_| Error::ParseInvalidDate;
    if !(1..=9999).contains(&year) || !(1..=12).contains(&month) {
        return Err(Error::ParseInvalidDate);
    }
    let length = calendar::days_in_month(year, month).map_err(invalid)?;
    if day < 1 || day > i64::from(length) {
        return Err(Error::ParseInvalidDate);
    }
    Ok(plain([year, month, day]))
}

fn month_year(year: i64, month: i64, first: bool) -> Result<DateText> {
    let invalid = |_| Error::ParseInvalidDate;
    if !(1..=9999).contains(&year) {
        return Err(Error::ParseInvalidDate);
    }
    let day = if first {
        1
    } else {
        i64::from(calendar::days_in_month(year, month).map_err(invalid)?)
    };
    Ok(DateText {
        date: [year, month, day],
        end_of_day: !first,
    })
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
        assert_eq!(read("2040-W53-1"), Err(Error::ParseInvalidDate));
        assert_eq!(read("2041-W54-1"), Err(Error::ParseInvalidDate));
        assert_eq!(read("2040-W09-8"), Err(Error::ParseInvalidDate));
        assert_eq!(read("2040-13-01"), Err(Error::ParseInvalidDate));
    }

    fn text(t: &str, mode: &str, us: bool) -> Result<DateText> {
        let mut context = Context::fixed();
        context.set("monthyearorder", mode).unwrap();
        context
            .set("numericdateorder", if us { "US" } else { "other" })
            .unwrap();
        parse_date_text(t, TODAY, &context, &WordTable::english())
    }

    #[test]
    fn numeric_forms_follow_the_date_order() {
        let day = |r: Result<DateText>| r.map(|d| d.date);
        assert_eq!(day(text("2/29", "", true)), Ok([2040, 2, 29]));
        assert_eq!(day(text("29/2/40", "", false)), Ok([2040, 2, 29]));
        assert_eq!(day(text("2/29", "", false)), Err(Error::ParseInvalidDate));
        assert_eq!(day(text("2040:02:29", "", false)), Ok([2040, 2, 29]));
    }

    #[test]
    fn named_forms_and_month_year() {
        let day = |r: Result<DateText>| r.map(|d| d.date);
        assert_eq!(day(text("29feb 2040", "", true)), Ok([2040, 2, 29]));
        assert_eq!(day(text("Feb2040", "", true)), Ok([2040, 2, 20]));
        assert_eq!(text("2040Feb", "", true), Err(Error::ParseUnrecognized));
        assert_eq!(text("40 Feb29", "", true), Err(Error::ParseInvalidDate));
        assert_eq!(
            text("2040/Feb", "last", true),
            Ok(DateText {
                date: [2040, 2, 29],
                end_of_day: true
            })
        );
        assert_eq!(day(text("Feb/2040", "first", true)), Ok([2040, 2, 1]));
    }

    #[test]
    fn month_name_with_blank_forms() {
        let day = |r: Result<DateText>| r.map(|d| d.date);
        assert_eq!(day(text("Feb 29", "", true)), Ok([2040, 2, 29]));
        assert_eq!(day(text("29 Feb 2040", "", true)), Ok([2040, 2, 29]));
        assert_eq!(day(text("2040 Dec 1", "", true)), Ok([2040, 12, 1]));
        assert_eq!(text("Mar 2040 1", "", true), Err(Error::ParseUnrecognized));
    }

    #[test]
    fn bad_date_text_is_a_typed_error_and_never_a_panic() {
        assert_eq!(text("", "", true), Err(Error::ParseEmpty));
        for bad in [
            "Feb",
            "Feb//29",
            " ",
            "/",
            "Feb29/",
            "Feb30",
            "2039/02/29",
            "é",
            "Feb29é",
            "Feb 2040 1",
            "12345/Feb",
            "Feb123",
            "0000Feb",
            "Foo/29",
            "1/2/3",
            "13/1",
        ] {
            assert!(text(bad, "first", true).is_err(), "{bad}");
        }
    }
}

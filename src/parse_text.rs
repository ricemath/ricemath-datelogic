//! Reading complete date-time text: clock forms, zone suffixes, relative words and composed
//! text, and the replacement of the time of a date.
//!
//! The text is cut into blank-separated chunks. A zone chunk (a numeric offset, a zone name or
//! an abbreviation) and a clock chunk are taken out, then the rest is read as one date
//! expression. The civil calendar functions are the known proleptic Gregorian algorithms.
//!
//! Decisions where the scenarios are silent: a weekday name alone, with or without `on`, is that
//! day of the current week; a number alone that is no ISO date is a count of seconds after the clock; `now` and
//! `epoch N` are instants that ignore a zone suffix; every other form reads its wall time in the
//! zone of the suffix, or in the local zone; a repeated local time is read as daylight time first;
//! a text that no form reads is [`Error::ParseUnrecognized`].

use crate::calendar;
use crate::error::{Error, Result};
use crate::language::WordTable;
use crate::parse::{parse_date_text_with, parse_iso_date, parse_iso_date_with};
use crate::relative_span::{Kind, Span};
use crate::settings::{Clock, Context};
use crate::zone::data::load_zone;
use crate::zone::names::{Arg, ZoneNames, parse_offset_text};
use crate::zone::period::{
    epoch_from_fields, fields_of, period_at_utc, period_at_wall, periods_at_wall_in,
};

/// The groups of input forms that a request turns off. `true` turns the group off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// ISO 8601 forms.
    pub iso: bool,
    /// Usual month, day and year forms.
    pub common: bool,
    /// A weekday name.
    pub weekday: bool,
    /// Words such as `now` and `epoch`.
    pub special: bool,
    /// A duration as a date.
    pub duration: bool,
    /// Names of holidays.
    pub holidays: bool,
    /// All other forms.
    pub other: bool,
}

impl Options {
    /// Turns off the group of an option name (`skip-iso` and so on). `false` for an unknown name.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/parse_text.md#options-skip` (definition).
    /// - Sources: none needed; see the method section.
    pub fn skip(&mut self, name: &str) -> bool {
        match name {
            "skip-iso" => self.iso = true,
            "skip-common" => self.common = true,
            "skip-weekday" => self.weekday = true,
            "skip-special" => self.special = true,
            "skip-duration" => self.duration = true,
            "skip-holidays" => self.holidays = true,
            "skip-other" => self.other = true,
            _ => return false,
        }
        true
    }
}

/// A date and time read from text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parsed {
    /// Local fields in the local zone: year, month, day, hour, minute, second.
    pub fields: [i64; 6],
    /// The local zone.
    pub zone: String,
    /// The zone name of the text, when the text has one.
    pub source_zone: Option<String>,
    /// The instant that the text names, in seconds from 1970-01-01 00:00:00 UTC.
    pub utc: i64,
    /// The zone of the text, when the text has one.
    pub source: Option<Zone>,
    /// Which of month, day, hour, minute and second the text supplied. A default that the form
    /// fills from the clock counts as supplied; see [`supplied`].
    pub supplied: [bool; 5],
}

#[path = "partial.rs"]
pub mod partial;

#[path = "supplied.rs"]
pub mod supplied;

type Hms = (i64, i64, i64);

/// The zone that the text of a date names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Zone {
    /// A numeric offset in seconds east of UTC.
    Offset(i64),
    /// A zone name, or the zone of an abbreviation (`abbr`).
    Named {
        /// The IANA zone name.
        name: String,
        /// The abbreviation that the text used, when it used one.
        abbr: Option<String>,
    },
}

enum Tok {
    W(String),
    T(i64, i64, i64),
}

enum Part {
    Date([i64; 3], bool),
    Iso([i64; 3]),
    Keep([i64; 3]),
    Full([i64; 6]),
    Abs(i64),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Unit {
    Second,
    Minute,
    Hour,
    Day,
    Week,
    Month,
    Year,
    Business,
}

struct State<'a> {
    ctx: &'a Context,
    words: &'a WordTable,
    opts: &'a Options,
    zone: String,
    now_utc: i64,
    now_local: [i64; 6],
    period_sep: bool,
    decimal_comma: bool,
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn number(s: &str) -> i64 {
    s.bytes()
        .take(15)
        .fold(0, |n, d| n * 10 + i64::from(d - b'0'))
}

fn invalid<T>(_: T) -> Error {
    Error::ParseInvalidDate
}

/// True for `YYYY-MM-DD`.
fn is_iso_calendar_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    matches!(parts.as_slice(), [y, m, d] if digits(y) && y.len() == 4 && digits(m) && m.len() == 2 && digits(d) && d.len() == 2)
}

/// True for `YYYY-MM`, `YYYY-Www` and `YYYYWww`: a date that has no day cannot take a time.
fn is_partial_iso_head(head: &str) -> bool {
    let b = head.as_bytes();
    let year = b.len() >= 4 && b[..4].iter().all(u8::is_ascii_digit);
    let rest = head.get(4..).unwrap_or("");
    let rest = rest.strip_prefix('-').unwrap_or(rest);
    year && (matches!(rest.len(), 2) && digits(rest)
        || rest.len() == 3 && rest.starts_with(['W', 'w']) && digits(&rest[1..]))
        && head.len() <= 8
}

fn normalize(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (i, c) in chars.iter().enumerate() {
        if *c == ',' {
            let before = i > 0 && chars[i - 1].is_ascii_digit();
            let after = chars.get(i + 1).is_some_and(char::is_ascii_digit);
            out.push(if before && after { '.' } else { ' ' });
        } else {
            out.push(*c);
        }
    }
    out
}

/// Applies the fraction of the last clock field. The fraction is cut, not rounded, and a
/// fraction of the seconds is dropped. `unit` is the length of the last field in seconds.
/// A clock of hour 24 with a fraction is refused.
fn with_fraction(t: (i64, i64, i64), frac: &str, unit: i64) -> Option<(i64, i64, i64)> {
    if frac.is_empty() {
        return Some(t);
    }
    if !digits(frac) || t.0 >= 24 {
        return None;
    }
    if unit == 1 {
        return Some(t);
    }
    let cut = frac.get(..frac.len().min(9)).unwrap_or("");
    let scale = 10_i64.pow(u32::try_from(cut.len()).ok()?);
    let extra = number(cut) * unit / scale;
    Some(if unit == 3600 {
        (t.0, extra / 60, extra % 60)
    } else {
        (t.0, t.1, extra)
    })
}

/// Reads `H`, `HH`, `HH:MM`, `HH:MM:SS`, and the compact `HHMM` and `HHMMSS`. A fraction
/// (a period or a comma, already a period here) belongs to the last field; it is cut, not
/// rounded. With `period` a period can separate the fields.
fn clock_of(s: &str, period: bool) -> Option<(i64, i64, i64)> {
    let main = s.split('.').next().unwrap_or("");
    let has_fraction = s.contains('.');
    if s.matches('.').count() > 1 && (s.contains(':') || !period) {
        return None;
    }
    let frac = s.split_once('.').map_or("", |(_, f)| f);
    if s.contains(':') {
        let parts: Vec<&str> = main.split(':').collect();
        if !(2..=3).contains(&parts.len()) {
            return None;
        }
        if !(digits(parts[0])
            && parts[0].len() <= 2
            && parts[1..].iter().all(|p| digits(p) && p.len() == 2))
        {
            return None;
        }
        let p: Vec<i64> = parts.iter().map(|p| number(p)).collect();
        let t = (p[0], p[1], p.get(2).copied().unwrap_or(0));
        let unit = if parts.len() == 2 { 60 } else { 1 };
        return with_fraction(t, frac, unit);
    }
    if period && s.contains('.') {
        let parts: Vec<&str> = s.split('.').collect();
        if !((2..=4).contains(&parts.len())
            && digits(parts[0])
            && parts[0].len() <= 2
            && digits(parts[1])
            && parts[1].len() == 2)
        {
            return None;
        }
        let (h, m) = (number(parts[0]), number(parts[1]));
        let Some(third) = parts.get(2).copied() else {
            return Some((h, m, 0));
        };
        if !digits(third) {
            return None;
        }
        // Two digits up to 59 are seconds; a fraction of the seconds (a fourth field) is cut.
        if third.len() == 2 && number(third) <= 59 {
            return match parts.get(3) {
                None => Some((h, m, number(third))),
                Some(f) if digits(f) && h < 24 => Some((h, m, number(third))),
                Some(_) => None,
            };
        }
        // Any other third field is the fraction of the minutes, as after a colon.
        if parts.len() == 3 && (third.len() > 2 || number(third) > 59) {
            return with_fraction((h, m, 0), third, 60);
        }
        return None;
    }
    if digits(main) && matches!(main.len(), 2 | 4 | 6) {
        if has_fraction && main.len() == 2 && !digits(frac) {
            return None;
        }
        let p = |a: usize, b: usize| main.get(a..b).map_or(0, number);
        let unit = match main.len() {
            2 => 3600,
            4 => 60,
            _ => 1,
        };
        return with_fraction((p(0, 2), p(2, 4), p(4, 6)), frac, unit);
    }
    None
}

/// A decimal number of hours (`16.05`) as hours, minutes and seconds.
fn decimal_hours(s: &str) -> Option<(i64, i64, i64)> {
    let (h, f) = s.split_once('.')?;
    if !(digits(h) && h.len() <= 2 && digits(f) && f.len() <= 3) {
        return None;
    }
    let scale = 10_i64.pow(u32::try_from(f.len()).ok()?);
    let seconds = number(f) * 3600 / scale;
    Some((number(h), seconds / 60, seconds % 60))
}

fn valid_time(t: (i64, i64, i64)) -> Result<(i64, i64, i64)> {
    let (h, m, s) = t;
    if (0..=23).contains(&h) && (0..=59).contains(&m) && (0..=59).contains(&s) || t == (24, 0, 0) {
        Ok(t)
    } else {
        Err(Error::ParseUnrecognized)
    }
}

fn meridiem(h: i64, pm: bool) -> Result<i64> {
    if !(1..=12).contains(&h) {
        return Err(Error::ParseUnrecognized);
    }
    Ok(match (h, pm) {
        (12, false) => 0,
        (12, true) => 12,
        (h, true) => h + 12,
        (h, false) => h,
    })
}

/// `16h30` and `16h` for the hour mark `h`: hours, and optional two-digit minutes.
fn hour_mark_time(word: &str, mark: &str) -> Option<(i64, i64, i64)> {
    if mark.is_empty() {
        return None;
    }
    let (hours, minutes) = word.split_once(mark)?;
    if !digits(hours)
        || hours.len() > 2
        || !(minutes.is_empty() || (digits(minutes) && minutes.len() == 2))
    {
        return None;
    }
    let m = if minutes.is_empty() {
        0
    } else {
        number(minutes)
    };
    Some((number(hours), m, 0))
}

fn ordinal_suffix(w: &str) -> Option<i64> {
    let lower = w.to_lowercase();
    let at = lower.find(|c: char| !c.is_ascii_digit())?;
    let (n, suffix) = lower.split_at(at);
    let value = number(n);
    // English: 1st, 2nd, 3rd, 4th ... 11th, 12th, 13th, 21st.
    let right = match (value % 10, value % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    (at > 0 && at <= 2 && suffix == right).then_some(value)
}

/// English ordinal words of the days 1 to 31 (`ninth`, `twenty-first`), in lower case.
fn day_ordinal_word(w: &str) -> Option<i64> {
    const UNITS: [&str; 19] = [
        "first",
        "second",
        "third",
        "fourth",
        "fifth",
        "sixth",
        "seventh",
        "eighth",
        "ninth",
        "tenth",
        "eleventh",
        "twelfth",
        "thirteenth",
        "fourteenth",
        "fifteenth",
        "sixteenth",
        "seventeenth",
        "eighteenth",
        "nineteenth",
    ];
    let unit = |u: &str| {
        UNITS
            .iter()
            .position(|n| *n == u)
            .and_then(|i| i64::try_from(i + 1).ok())
    };
    match w {
        "twentieth" => Some(20),
        "thirtieth" => Some(30),
        _ => {
            if let Some(rest) = w.strip_prefix("twenty-") {
                return unit(rest).filter(|n| *n <= 9).map(|n| n + 20);
            }
            if let Some(rest) = w.strip_prefix("thirty-") {
                return unit(rest).filter(|n| *n == 1).map(|n| n + 30);
            }
            unit(w)
        }
    }
}

/// The words of a written date with the English forms of the day made plain: ordinal words and
/// the word `one` become digits, `of` and `day of` after a day are dropped, and a period
/// (a comma between digits) becomes a blank.
fn written_words(original: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (i, w) in original.iter().enumerate() {
        let lower = w.to_lowercase();
        let day_before = out.last().is_some_and(|p| digits(p));
        if matches!(lower.as_str(), "of" | "in") && day_before && i + 1 < original.len() {
            continue;
        }
        if lower == "day"
            && day_before
            && original
                .get(i + 1)
                .is_some_and(|n| n.eq_ignore_ascii_case("of"))
        {
            continue;
        }
        if let Some(n) = ordinal_suffix(w)
            .or_else(|| day_ordinal_word(&lower))
            .or_else(|| (lower == "one").then_some(1))
        {
            out.push(n.to_string());
        } else if w.contains('.')
            && w.bytes().any(|b| b.is_ascii_digit())
            && w.bytes().any(|b| b.is_ascii_alphabetic())
        {
            out.push(w.replace('.', " "));
        } else {
            out.push(w.clone());
        }
    }
    out
}

/// The week number of an ordinal word or of an ordinal with a suffix (`22nd`, `twenty-second`).
fn week_ordinal(w: &str) -> Option<i64> {
    ordinal_suffix(w).or_else(|| day_ordinal_word(w))
}

fn ordinal_word(w: &str) -> Option<i64> {
    Some(match w {
        "first" | "1st" => 1,
        "second" | "2nd" => 2,
        "third" | "3rd" => 3,
        "fourth" | "4th" => 4,
        "fifth" | "5th" => 5,
        _ => return None,
    })
}

fn count_word(w: &str) -> Option<i64> {
    if digits(w) && w.len() <= 12 {
        return Some(number(w));
    }
    if let Some(n) = crate::relative_span::number_word(w) {
        return Some(n);
    }
    [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    ]
    .iter()
    .position(|n| *n == w)
    .and_then(|i| i64::try_from(i).ok())
}

fn unit_of(words: &[&str]) -> Option<Unit> {
    Some(match words {
        ["second" | "seconds" | "sec" | "secs"] => Unit::Second,
        ["minute" | "minutes" | "min" | "mins"] => Unit::Minute,
        ["hour" | "hours"] => Unit::Hour,
        ["day" | "days"] => Unit::Day,
        ["week" | "weeks"] => Unit::Week,
        ["month" | "months"] => Unit::Month,
        ["year" | "years"] => Unit::Year,
        ["business", "day" | "days"] => Unit::Business,
        _ => return None,
    })
}

fn day_number(date: [i64; 3]) -> Result<i64> {
    calendar::day_number(date[0], date[1], date[2]).map_err(invalid)
}

fn date_of(number: i64, range_error: Error) -> Result<[i64; 3]> {
    let (y, m, d) = calendar::date_of_day_number(number).map_err(|_| range_error)?;
    if (1..=9999).contains(&y) {
        Ok([y, m, d])
    } else {
        Err(range_error)
    }
}

fn weekday_of(date: [i64; 3]) -> Result<i64> {
    Ok(i64::from(
        calendar::weekday(date[0], date[1], date[2]).map_err(invalid)?,
    ))
}

fn add_months(date: [i64; 3], months: i64) -> Result<[i64; 3]> {
    let total = date[0]
        .checked_mul(12)
        .and_then(|v| v.checked_add(date[1] - 1))
        .and_then(|v| v.checked_add(months))
        .ok_or(Error::ParseOffsetTooLarge)?;
    let (year, month) = (total.div_euclid(12), total.rem_euclid(12) + 1);
    if !(1..=9999).contains(&year) {
        return Err(Error::ParseOffsetTooLarge);
    }
    let length = i64::from(calendar::days_in_month(year, month).map_err(invalid)?);
    Ok([year, month, date[2].min(length)])
}

fn is_business(date: [i64; 3]) -> Result<bool> {
    Ok(weekday_of(date)? <= 5)
}

/// An offset that is not a multiple of 15 minutes must be the offset of a type of some zone.
/// Whether some zone shows `abbr` with exactly the offset `offset` (seconds).
fn abbreviation_has_offset(abbr: &str, offset: i32) -> bool {
    crate::zone::data::all_zones()
        .iter()
        .any(|z| z.types.iter().any(|t| t.abbr == abbr && t.utoff == offset))
}

fn offset_exists(offset: i32) -> Result<()> {
    if offset % 900 == 0
        || crate::zone::data::all_zones()
            .iter()
            .any(|z| z.types.iter().any(|t| t.utoff == offset))
    {
        Ok(())
    } else {
        Err(Error::ParseUnknownZone)
    }
}

/// An offset that no `Etc/GMT` zone shows (a part of an hour, or beyond -12 to +14 hours) is read
/// only when some zone has it at that instant.
fn offset_in_use(offset: i64, utc: i64) -> Result<()> {
    if offset % 3600 == 0 && (-12 * 3600..=14 * 3600).contains(&offset) {
        return Ok(());
    }
    let in_use = crate::zone::data::all_zones().iter().any(|z| {
        period_at_utc(&z.name, utc)
            .ok()
            .flatten()
            .is_some_and(|p| i64::from(p.utoff) == offset)
    });
    if in_use {
        Ok(())
    } else {
        Err(Error::ParseUnknownZone)
    }
}

fn local_of(zone: &str, utc: i64) -> Result<[i64; 6]> {
    let period = period_at_utc(zone, utc)
        .map_err(|_| Error::ParseInvalidInZone)?
        .ok_or(Error::ParseInvalidInZone)?;
    Ok(fields_of(utc + i64::from(period.utoff)))
}

/// Reads complete text as a date and time in the local zone of `ctx`.
///
/// # Errors
/// [`Error::ParseEmpty`] for an empty text (also the text `0`), and the other `parse` errors of
/// `spec/PROTOCOL.md`, section 1.6, for text that no form reads.
///
/// # References
///
/// - Method: `docs/methods/parse_text.md#parse_instant` (definition).
/// - Sources: none needed; see the method section.
pub fn parse_instant(
    text: &str,
    ctx: &Context,
    words: &WordTable,
    opts: &Options,
) -> Result<Parsed> {
    if text.is_empty() || text == "0" {
        return Err(Error::ParseEmpty);
    }
    // The encoding ASCII carries no letters outside ASCII (`среда` is not a date word there).
    let ascii = ctx
        .get("encoding")
        .is_ok_and(|e| e.eq_ignore_ascii_case("ascii"));
    if ascii && !text.is_ascii() {
        return Err(Error::ParseUnrecognized);
    }
    let mut state = state_for(ctx, words, opts)?;
    state.decimal_comma = text
        .as_bytes()
        .windows(3)
        .any(|w| w[0].is_ascii_digit() && w[1] == b',' && w[2].is_ascii_digit());
    // A language with a lexicon is read as English words after the translation.
    // A table without a lexicon (Dutch, German, Finnish) is read natively by the parser.
    let english = if words.extra.lexicon.is_empty() {
        normalize(text)
    } else {
        words.to_english(&normalize(text), false)?
    };
    state.parse(&english)
}

fn state_for<'a>(ctx: &'a Context, words: &'a WordTable, opts: &'a Options) -> Result<State<'a>> {
    let (now_utc, zone) = match ctx.clock() {
        Clock::Fixed(clock) | Clock::Running(clock) => {
            // The fields of the clock are local times of the zone of the clock.
            let wall = epoch_from_fields(&clock.fields.map(i64::from)).map_err(invalid)?;
            let prefer_dst = matches!(
                clock.dst,
                Some(crate::settings::DstMode::Dst | crate::settings::DstMode::DstOnly)
            );
            let clock_zone = clock.zone.as_deref().unwrap_or("Etc/UTC").trim();
            let utc = match period_at_wall(clock_zone, wall, prefer_dst) {
                Ok(Some(period)) => wall - i64::from(period.utoff),
                _ => wall,
            };
            let zone = ctx
                .zone()
                .map(str::to_owned)
                .or_else(|| clock.zone.clone())
                .unwrap_or_else(|| "Etc/UTC".to_owned());
            (utc, zone)
        }
        Clock::RunningNow(zone) | Clock::RunningZones(_, zone) => {
            // The system time: the setting `RunningClock` asks for it.
            let seconds = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0));
            (seconds, zone.trim().to_owned())
        }
        Clock::System => return Err(Error::ParseUnrecognized),
    };
    let now_local = local_of(&zone, now_utc)?;
    Ok(State {
        ctx,
        words,
        opts,
        zone,
        now_utc,
        now_local,
        period_sep: ctx.get("periodtimeseparator").is_ok_and(|v| v == "1"),
        decimal_comma: false,
    })
}

impl State<'_> {
    fn today(&self) -> [i64; 3] {
        [self.now_local[0], self.now_local[1], self.now_local[2]]
    }

    /// The table is the English one; the `native` flag (wording of text sessions) is not a
    /// difference of language.
    fn is_english(&self) -> bool {
        let mut table = self.words.clone();
        table.extra.native = false;
        table == WordTable::english()
    }

    fn is_word(&self, w: &str) -> bool {
        self.words.month_of(w).is_some()
            || self.weekday_word(w).is_some()
            || matches!(
                w.to_lowercase().as_str(),
                "am" | "pm" | "at" | "in" | "ago" | "now" | "from"
            )
    }

    fn parse(&self, text: &str) -> Result<Parsed> {
        let composed = crate::language::compose_marks(text);
        let english = self
            .words
            .phrases_to_english(&composed)
            .ok_or(Error::ParseUnrecognized)?;
        let text = english.as_str();
        let mut chunks: Vec<String> = text.split_whitespace().map(str::to_owned).collect();
        if chunks.is_empty() {
            return Err(Error::ParseUnrecognized);
        }
        // A weekday word in parentheses, as in `(среда)`, is the weekday word.
        let english_table = self.is_english();
        // A language that the parser reads natively has no English `now` and no `1st`.
        let native = !english_table
            && !self.words.extra.rewrite
            && self.words.extra.lexicon.is_empty()
            && self.words.extra.vocab.is_none();
        if native
            && chunks
                .iter()
                .any(|c| c.eq_ignore_ascii_case("now") || ordinal_suffix(c).is_some())
        {
            return Err(Error::ParseUnrecognized);
        }
        for chunk in chunks.iter_mut().filter(|_| !english_table) {
            let inner = chunk.strip_prefix('(').and_then(|c| c.strip_suffix(')'));
            if let Some(word) = inner {
                if self.weekday_word(word).is_some() {
                    *chunk = word.to_owned();
                }
            }
        }
        // The year mark of the language can follow the year, as in `2040 г.`.
        let mark = self.words.extra.year_mark;
        if !mark.is_empty() && chunks.len() > 1 {
            let last = chunks[chunks.len() - 1].to_lowercase();
            let year_before = chunks[chunks.len() - 2].chars().all(|c| c.is_ascii_digit());
            if year_before && last.trim_end_matches('.') == mark {
                chunks.pop();
            }
        }
        // A day number can end with a period (`29.`) in a language that writes it so.
        if self.words.extra.ordinal_dot {
            for chunk in &mut chunks {
                if let Some(day) = chunk.strip_suffix('.') {
                    if !day.is_empty() && day.len() <= 2 && day.bytes().all(|b| b.is_ascii_digit())
                    {
                        *chunk = day.to_owned();
                    }
                }
            }
        }
        // A short month or weekday name can end with a period (`Sept.`).
        for chunk in &mut chunks {
            if let Some(day) = chunk.strip_suffix('.') {
                // A day number can end with a period (`29. Feb.`) in some languages.
                if self.words.extra.ordinal_dot
                    && (1..=2).contains(&day.len())
                    && day.bytes().all(|b| b.is_ascii_digit())
                {
                    *chunk = day.to_owned();
                    continue;
                }
            }
            if let Some(word) = chunk.strip_suffix('.') {
                if word.chars().all(char::is_alphabetic)
                    && (self.words.month_of(word).is_some() || self.weekday_word(word).is_some())
                {
                    *chunk = word.to_owned();
                } else if self.words.extra.ordinal_dot
                    && (1..=2).contains(&word.len())
                    && word.bytes().all(|b| b.is_ascii_digit())
                {
                    // A day number can end with a period (`29.` in German).
                    *chunk = word.to_owned();
                }
            }
        }
        let chunks = self
            .words
            .words_to_english(&chunks, crate::language::Phrase::Date);
        let mut chunks = chunks;
        // `previous` and `following` are the words `last` and `next`, but only when no language
        // table already took them.
        if self.is_english() && chunks.len() == 2 {
            if chunks[0].eq_ignore_ascii_case("previous") {
                "last".clone_into(&mut chunks[0]);
            } else if chunks[0].eq_ignore_ascii_case("following") {
                "next".clone_into(&mut chunks[0]);
            }
        }
        // `epoch N`: counted seconds from 1970-01-01 00:00:00 UTC, with an optional sign. Decision:
        // the last instant is the start of 9999-12-31, and the first is the start of year 1.
        if chunks.len() == 2 && chunks[0].eq_ignore_ascii_case("epoch") && !self.opts.special {
            let body = chunks[1].trim_start_matches(['+', '-']);
            let sign_len = chunks[1].len() - body.len();
            if sign_len <= 1 && digits(body) && body.len() <= 12 {
                let count = if chunks[1].starts_with('-') {
                    -number(body)
                } else {
                    number(body)
                };
                if !(-62_135_596_800..=253_402_214_400).contains(&count) {
                    return Err(Error::ParseOffsetTooLarge);
                }
                return self.compose(Part::Abs(count), None, &None, [true; 5]);
            }
        }
        if !self.opts.duration {
            let low: Vec<String> = chunks.iter().map(|c| c.to_lowercase()).collect();
            let low: Vec<&str> = low.iter().map(String::as_str).collect();
            if let Some(span) = crate::relative_span::read_span(&low) {
                if self.decimal_comma {
                    return Err(Error::ParseUnrecognized);
                }
                let utc = self.span_instant(&span)?;
                return self.compose(Part::Abs(utc), None, &None, [true; 5]);
            }
        }
        let zone = self.extract_zone(&mut chunks)?;
        if let Some(Zone::Offset(o)) = &zone {
            self.drop_offset_abbreviation(&mut chunks, *o)?;
        }
        let before_time = chunks.join(" ");
        // A weekday word beside an ISO date with a clock (`...T13:14:15 Monday`) is refused.
        if chunks.len() > 1
            && chunks.iter().any(|c| {
                let b = c.as_bytes();
                b.windows(3)
                    .any(|w| w[0].is_ascii_digit() && w[1] == b'T' && w[2].is_ascii_digit())
            })
            && chunks.iter().any(|c| self.weekday_word(c).is_some())
        {
            return Err(Error::ParseWeekdayNotAllowed);
        }
        let (rest, time) = self.extract_time(chunks)?;
        let part = self.date_part(&rest)?;
        let iso = matches!(part, Part::Iso(_));
        let [month, day] = if iso {
            supplied::date_text_flags(&rest.join(" "))
        } else {
            [true; 2]
        };
        let [hour, minute, second] = match (time, iso) {
            (Some(_), _) => supplied::time_text_flags(&before_time),
            (None, iso) => [!iso; 3],
        };
        self.compose(part, time, &zone, [month, day, hour, minute, second])
    }

    /// The weekday number of a word. English also takes the forms `Tues`, `Thur`, `Thurs` and
    /// the letters `M` and `W` (the letters of the CLDR narrow names that no other day has).
    fn weekday_word(&self, w: &str) -> Option<i64> {
        self.words.weekday_of(w).or_else(|| {
            if !self.is_english() {
                return None;
            }
            match w.to_lowercase().as_str() {
                "m" => Some(1),
                "tues" => Some(2),
                "w" => Some(3),
                "thur" | "thurs" => Some(4),
                _ => None,
            }
        })
    }

    /// An abbreviation next to an offset (`-0400 EST`) must be one that some zone shows with that
    /// offset; the offset alone decides the instant. Another pair is `parse/invalid-in-zone`.
    fn drop_offset_abbreviation(&self, chunks: &mut Vec<String>, offset: i64) -> Result<()> {
        let names = ZoneNames::new();
        for i in 1..chunks.len() {
            let chunk = chunks[i].clone();
            let upper = chunk.len() >= 2 && chunk.bytes().all(|b| b.is_ascii_uppercase());
            if !upper || self.is_word(&chunk) || !names.uses_abbreviation(&chunk) {
                continue;
            }
            if !names.abbreviation_fits_offset(&chunk, offset) {
                return Err(Error::ParseInvalidInZone);
            }
            chunks.remove(i);
            return Ok(());
        }
        Ok(())
    }

    fn extract_zone(&self, chunks: &mut Vec<String>) -> Result<Option<Zone>> {
        for i in 0..chunks.len() {
            let chunk = chunks[i].clone();
            let signed = |s: &str| {
                s.len() > 1
                    && s.starts_with(['+', '-'])
                    && s[1..].bytes().all(|b| b.is_ascii_digit() || b == b':')
            };
            if i > 0 && signed(&chunk) {
                if let Some(o) = parse_offset_text(&chunk) {
                    offset_exists(o)?;
                    chunks.remove(i);
                    // A label after the offset (`-0500 EST`, `-0500 (EST)`) only repeats it.
                    let label = chunks
                        .get(i)
                        .map(|c| c.trim_matches(|ch| ch == '(' || ch == ')').to_owned())
                        .filter(|inner| {
                            (2..=5).contains(&inner.len())
                                && inner.bytes().all(|b| b.is_ascii_uppercase())
                        });
                    if let Some(label) = label {
                        // A known label that no zone uses with this offset is a conflict.
                        // An abbreviation that a zone shows is a wrong pair; a bare zone name is
                        // not recognized with an offset.
                        let used = ZoneNames::new().uses_abbreviation(&label);
                        let asked = [Arg::Text(label.clone()), Arg::Text(chunk.clone())];
                        if (used && !abbreviation_has_offset(&label, o))
                            || matches!(
                                ZoneNames::new().resolve_all(&asked),
                                crate::zone::names::Resolution::Zones(found) if found.is_empty()
                            )
                        {
                            return Err(if used {
                                Error::ParseInvalidInZone
                            } else {
                                Error::ParseUnrecognized
                            });
                        }
                        chunks.remove(i);
                    }
                    return Ok(Some(Zone::Offset(i64::from(o))));
                }
                continue;
            }
            // `GMT+5`: an offset written after the name GMT.
            if i > 0
                && chunk.len() > 4
                && chunk
                    .get(..3)
                    .is_some_and(|p| p.eq_ignore_ascii_case("gmt"))
                && signed(&chunk[3..])
            {
                let tail = &chunk[3..];
                // One hour digit is allowed here: `GMT+5` is `+05`.
                let padded = if tail.len() == 2 {
                    format!("{}0{}", &tail[..1], &tail[1..])
                } else {
                    tail.to_owned()
                };
                if let Some(o) = parse_offset_text(&padded) {
                    offset_exists(o)?;
                    chunks.remove(i);
                    return Ok(Some(Zone::Offset(i64::from(o))));
                }
            }
            // One letter after a clock is a military zone letter (RFC 822): `A` to `I` are
            // one to nine hours west, `K` to `M` ten to twelve west, `N` to `Y` one to twelve east.
            if i > 0
                && i + 1 == chunks.len()
                && chunks[i - 1].contains(':')
                && chunk.len() == 1
                && chunk.as_bytes()[0].is_ascii_uppercase()
                && chunk != "J"
                && chunk != "Z"
            {
                let letter = i64::from(chunk.as_bytes()[0] - b'A');
                let hours = match letter {
                    0..=8 => -(letter + 1),
                    10..=12 => -letter,
                    _ => letter - 12,
                };
                chunks.remove(i);
                return Ok(Some(Zone::Offset(hours * 3600)));
            }
            if i > 0 && chunk.eq_ignore_ascii_case("z") && chunks[i - 1].contains(':') {
                chunks.remove(i);
                return Ok(Some(Zone::Offset(0)));
            }
            if i > 0 && chunk.eq_ignore_ascii_case("ut") {
                chunks.remove(i);
                return Ok(Some(Zone::Offset(0)));
            }
            let dash_clock = chunk.len() > 11
                && chunk.get(..10).is_some_and(is_iso_calendar_date)
                && chunk.as_bytes()[10] == b'-'
                && chunk.get(11..).is_some_and(|t| t.matches(':').count() == 2);
            if (chunk.contains(':') || chunk.contains('T')) && !dash_clock {
                if let Some(at) = chunk.rfind(['+', '-']) {
                    let (head, tail) = chunk.split_at(at);
                    if at > 0 && head.ends_with(|c: char| c.is_ascii_digit()) && signed(tail) {
                        if let Some(o) = parse_offset_text(tail) {
                            offset_exists(o)?;
                            chunks[i] = head.to_owned();
                            return Ok(Some(Zone::Offset(i64::from(o))));
                        }
                    }
                }
                if chunk.len() > 1
                    && chunk.ends_with(['Z', 'z'])
                    && chunk[..chunk.len() - 1].ends_with(|c: char| c.is_ascii_digit())
                {
                    chunks[i] = chunk[..chunk.len() - 1].to_owned();
                    return Ok(Some(Zone::Offset(0)));
                }
            }
            if i > 0 && chunk == "Z" {
                // The letter Z after the date is the zone of offset zero (ISO 8601).
                chunks.remove(i);
                return Ok(Some(Zone::Offset(0)));
            }
            let first_abbr = i == 0
                && chunks.len() > 1
                && chunk.len() >= 2
                && chunk.bytes().all(|b| b.is_ascii_uppercase())
                && chunks[1].starts_with(|c: char| c.is_ascii_digit());
            if (i == 0 && !first_abbr) || self.is_word(&chunk) {
                continue;
            }
            // A zone abbreviation in lower case (`est`, `utc`) is the same abbreviation.
            let chunk = if chunk.len() <= 5
                && chunk.len() >= 2
                && chunk.bytes().all(|b| b.is_ascii_lowercase())
                && chunks[i - 1].contains(':')
            {
                chunk.to_ascii_uppercase()
            } else {
                chunk
            };
            if chunk == "Z" {
                chunks.remove(i);
                return Ok(Some(Zone::Offset(0)));
            }
            let upper = chunk
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
                && chunk.len() >= 2
                && chunk.starts_with(|c: char| c.is_ascii_uppercase());
            let slashed = chunk.contains('/')
                && chunk.starts_with(|c: char| c.is_ascii_alphabetic())
                && chunk
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'_' | b'+' | b'-'));
            if !(upper || slashed) {
                continue;
            }
            let names = ZoneNames::new();
            // A word that a zone shows as its abbreviation is an abbreviation, also when a
            // backward link has the same name (`CET`, `WET`, `EST`); `MET` is only a name.
            if upper && chunk.bytes().all(|b| b.is_ascii_uppercase()) {
                let first = match names.resolve_all(&[Arg::Text(chunk.clone())]) {
                    crate::zone::names::Resolution::Zones(z) => {
                        z.into_iter().find(|n| !n.eq_ignore_ascii_case(&chunk))
                    }
                    crate::zone::names::Resolution::Unrecognized => None,
                };
                if let Some(name) = first {
                    if names.uses_abbreviation(&chunk) && names.lookup_name(&chunk).is_some() {
                        chunks.remove(i);
                        return Ok(Some(Zone::Named {
                            name,
                            abbr: Some(chunk),
                        }));
                    }
                }
            }
            if let Some(name) = names.lookup_name(&chunk) {
                chunks.remove(i);
                if i > 0 && chunks[i - 1].eq_ignore_ascii_case("in") {
                    chunks.remove(i - 1);
                }
                return Ok(Some(Zone::Named { name, abbr: None }));
            }
            if upper && chunk.bytes().all(|b| b.is_ascii_uppercase()) {
                if let Ok(Some(name)) = names.resolve_first(&[Arg::Text(chunk.clone())]) {
                    chunks.remove(i);
                    return Ok(Some(Zone::Named {
                        name,
                        abbr: Some(chunk),
                    }));
                }
            }
        }
        Ok(None)
    }

    fn extract_time(&self, chunks: Vec<String>) -> Result<(Vec<String>, Option<Hms>)> {
        // `in the morning` is `am`; `in the afternoon` is `pm`, after a clock time.
        let mut joined: Vec<String> = Vec::with_capacity(chunks.len());
        let mut k = 0;
        while k < chunks.len() {
            let three = chunks.get(k..k + 3).map(|w| {
                [
                    w[0].to_lowercase(),
                    w[1].to_lowercase(),
                    w[2].to_lowercase(),
                ]
            });
            let after_clock = joined.last().is_some_and(|p| p.contains(':'));
            if let Some([a, b, c]) = three.filter(|_| after_clock) {
                if a == "in" && b == "the" && matches!(c.as_str(), "morning" | "afternoon") {
                    joined.push(if c == "morning" { "am" } else { "pm" }.to_string());
                    k += 3;
                    continue;
                }
            }
            joined.push(chunks[k].clone());
            k += 1;
        }
        let chunks = joined;
        let mut list: Vec<Tok> = Vec::new();
        let mut previous = String::new();
        for chunk in chunks {
            // The count after `epoch` is a number, not a compact date and time.
            let (date, time) = if previous.eq_ignore_ascii_case("epoch") {
                (chunk.clone(), None)
            } else {
                self.split_compound(&chunk)
            };
            previous.clone_from(&chunk);
            match time {
                Some(t) => {
                    list.push(Tok::W(date));
                    list.push(Tok::T(t.0, t.1, t.2));
                }
                None => list.push(Tok::W(chunk)),
            }
        }
        let mut out: Vec<String> = Vec::new();
        let mut found: Option<(i64, i64, i64)> = None;
        let mut i = 0;
        while i < list.len() {
            let mut taken = 1;
            let mut time = None;
            match &list[i] {
                Tok::T(h, m, s) => time = Some((*h, *m, *s)),
                Tok::W(w) if w.is_empty() => {}
                Tok::W(w) => {
                    let lower = w.to_lowercase();
                    let next = match list.get(i + 1) {
                        Some(Tok::W(n)) => n.to_lowercase(),
                        _ => String::new(),
                    };
                    let apm = |t: (i64, i64, i64), pm: bool| -> Result<(i64, i64, i64)> {
                        Ok((meridiem(t.0, pm)?, t.1, t.2))
                    };
                    let base = clock_of(w, self.period_sep)
                        .filter(|_| w.contains(':') || (self.period_sep && w.contains('.')))
                        .or_else(|| (!self.period_sep).then(|| decimal_hours(w)).flatten());
                    if !self.words.extra.clock_prefix.is_empty()
                        && lower == self.words.extra.clock_prefix
                        && matches!(list.get(i + 1), Some(Tok::W(n)) if clock_of(n, false).is_some())
                    {
                        i += 1;
                        continue;
                    }
                    if lower == "noon"
                        || (!self.words.extra.noon.is_empty() && lower == self.words.extra.noon)
                    {
                        time = Some((12, 0, 0));
                    } else if let Some(t) = hour_mark_time(&lower, self.words.extra.hour_mark) {
                        time = Some(valid_time(t)?);
                    } else if lower == "midnight" {
                        time = Some((0, 0, 0));
                    } else if let Some(t) = base.filter(|_| matches!(next.as_str(), "am" | "pm")) {
                        time = Some(apm(t, next == "pm")?);
                        taken = 2;
                    } else if let Some(t) = base {
                        time = Some(valid_time(t)?);
                    } else if digits(w) && w.len() <= 2 && matches!(next.as_str(), "am" | "pm") {
                        time = Some(apm((number(w), 0, 0), next == "pm")?);
                        taken = 2;
                    } else if let Some(n) = lower
                        .strip_suffix("am")
                        .or_else(|| lower.strip_suffix("pm"))
                        .filter(|n| digits(n) && n.len() <= 2)
                    {
                        time = Some(apm((number(n), 0, 0), lower.ends_with("pm"))?);
                    } else if let Some(t) = lower
                        .strip_suffix("am")
                        .or_else(|| lower.strip_suffix("pm"))
                        .filter(|n| n.contains(':'))
                        .and_then(|n| clock_of(n, false))
                    {
                        // `9:15am`: the mark is glued to the clock.
                        time = Some(apm(t, lower.ends_with("pm"))?);
                    } else if digits(w)
                        && w.len() <= 2
                        && next.is_empty()
                        && out.last().is_some_and(|d| is_iso_calendar_date(d))
                    {
                        // `2040-02-29 16`: a bare hour after a full ISO calendar date.
                        time = Some(valid_time((number(w), 0, 0))?);
                    } else if list.len() == 1
                        && w.len() == 5
                        && w.starts_with('-')
                        && digits(&w[1..])
                        && parse_iso_date(w, self.today(), self.ctx.short_year_rule()).is_err()
                    {
                        // `-MMSS`: the hour stays the hour of the clock.
                        let t = (self.now_local[3], number(&w[1..3]), number(&w[3..5]));
                        time = Some(valid_time(t)?);
                    } else if digits(w)
                        && w.len() == 6
                        && (list.len() == 1
                            || out.last().is_some_and(|d| digits(d) && d.len() == 8))
                        && (self.opts.iso
                            || list.len() > 1
                            || parse_iso_date(w, self.today(), self.ctx.short_year_rule()).is_err())
                    {
                        if let Some(t) = clock_of(w, false).filter(|t| valid_time(*t).is_ok()) {
                            time = Some(t);
                        }
                    }
                }
            }
            if let Some(t) = time {
                if found.is_some() {
                    return Err(Error::ParseTwoTimes);
                }
                found = Some(t);
                if out.last().is_some_and(|l| l.eq_ignore_ascii_case("at")) {
                    out.pop();
                }
            } else if let Tok::W(w) = &list[i] {
                if !w.is_empty() {
                    out.push(w.clone());
                }
            }
            i += taken;
        }
        Ok((out, found))
    }

    /// Splits `DATE T TIME`, a compact `YYYYMMDDHHMMSS` and a log-format `DATE:TIME`.
    fn split_compound(&self, chunk: &str) -> (String, Option<(i64, i64, i64)>) {
        let bytes = chunk.as_bytes();
        if let Some(at) = chunk.find(['T', 't']) {
            let head = &chunk[..at];
            let head_ok = !is_partial_iso_head(head);
            // The hour after the letter has two digits.
            let two = bytes.get(at + 2).is_some_and(u8::is_ascii_digit);
            if head_ok
                && at > 0
                && bytes[at - 1].is_ascii_digit()
                && bytes.get(at + 1).is_some_and(u8::is_ascii_digit)
                && two
            {
                if let Some(t) = clock_of(&chunk[at + 1..], false) {
                    return (head.to_owned(), Some(t));
                }
            }
        }
        if chunk.len() > 11
            && chunk.get(..10).is_some_and(is_iso_calendar_date)
            && chunk.as_bytes()[10] == b'-'
        {
            let tail = &chunk[11..];
            if tail.matches(':').count() == 2 {
                if let Some(t) = clock_of(tail, false) {
                    return (chunk[..10].to_owned(), Some(t));
                }
            }
        }
        if chunk.is_ascii() && digits(chunk) && matches!(chunk.len(), 10 | 12 | 14) {
            return (chunk[..8].to_owned(), clock_of(&chunk[8..], false));
        }
        if chunk.len() == 16
            && chunk.is_ascii()
            && chunk.get(..10).is_some_and(digits)
            && chunk.get(10..).is_some_and(|r| r.starts_with(':'))
        {
            if let Some(t) = clock_of(&chunk[8..], false) {
                return (chunk[..8].to_owned(), Some(t));
            }
        }
        if chunk.contains('/') {
            if let Some(at) = chunk.find(':') {
                if let Some(t) = clock_of(&chunk[at + 1..], false) {
                    return (chunk[..at].to_owned(), Some(t));
                }
            }
        }
        (chunk.to_owned(), None)
    }

    fn shift_days(&self, date: [i64; 3], days: i64) -> Result<[i64; 3]> {
        let n = day_number(date)?
            .checked_add(days)
            .ok_or(Error::ParseOffsetTooLarge)?;
        date_of(n, Error::ParseOffsetTooLarge)
    }

    /// The first date after `from` (or the last one before) with weekday `wd`.
    fn weekday_from(&self, from: [i64; 3], wd: i64, forward: bool) -> Result<[i64; 3]> {
        let current = weekday_of(from)?;
        let delta = if forward {
            (wd - current - 1).rem_euclid(7) + 1
        } else {
            -((current - wd - 1).rem_euclid(7) + 1)
        };
        self.shift_days(from, delta)
    }

    fn nth_weekday(
        &self,
        year: i64,
        month: Option<i64>,
        wd: i64,
        n: i64,
        last: bool,
    ) -> Result<[i64; 3]> {
        let (start, length) = match month {
            Some(m) => (
                day_number([year, m, 1])?,
                i64::from(calendar::days_in_month(year, m).map_err(invalid)?),
            ),
            None => (
                day_number([year, 1, 1])?,
                i64::from(calendar::days_in_year(year)),
            ),
        };
        let first_wd = weekday_of(date_of(start, Error::ParseInvalidDate)?)?;
        let offset = (wd - first_wd).rem_euclid(7);
        let count = (length - 1 - offset) / 7 + 1;
        let index = if last { count } else { n };
        if index < 1 || index > count {
            return Err(Error::ParseUnrecognized);
        }
        date_of(start + offset + (index - 1) * 7, Error::ParseUnrecognized)
    }

    fn date_part(&self, rest: &[String]) -> Result<Part> {
        if rest.is_empty() {
            return Ok(Part::Date(self.today(), false));
        }
        let lower: Vec<String> = rest.iter().map(|w| w.to_lowercase()).collect();
        let today = self.today();
        let year = today[0];
        // `last day of Month Year`, `Nth Weekday in|of Month Year`.
        let nth = ordinal_word(&lower[0])
            .or_else(|| ordinal_suffix(&lower[0]))
            .or_else(|| day_ordinal_word(&lower[0]));
        let ordinal_form = nth.is_some() || lower[0] == "last";
        if ordinal_form && lower.len() >= 3 {
            let first =
                lower[0] == "last" && lower[1] == "day" || lower[0] == "first" && lower[1] == "day";
            let weekday = self.weekday_word(&lower[1]);
            // `last Monday March 2041` has no joining word; no other count can drop it.
            let joined = matches!(lower[2].as_str(), "of" | "in");
            let bare_last = lower[0] == "last" && weekday.is_some() && !joined;
            if (first || weekday.is_some()) && (joined || bare_last) {
                if self.opts.other {
                    return Err(Error::ParseUnrecognized);
                }
                let tail = if joined { &lower[3..] } else { &lower[2..] };
                let (mut month, mut y) = (None, year);
                let short = self.ctx.short_year_rule();
                match tail {
                    [a] => match self.words.month_of(a) {
                        Some(m) => month = Some(m),
                        None if digits(a) && a.len() == 4 => y = number(a),
                        None => return Err(Error::ParseUnrecognized),
                    },
                    [a, b] if digits(b) && matches!(b.len(), 2 | 4) => {
                        month = Some(self.words.month_of(a).ok_or(Error::ParseUnrecognized)?);
                        y = if b.len() == 4 {
                            number(b)
                        } else {
                            crate::parse::short_year(number(b), short, year)
                        };
                    }
                    _ => return Err(Error::ParseUnrecognized),
                }
                if !(1..=9999).contains(&y) {
                    return Err(Error::ParseInvalidDate);
                }
                let last = lower[0] == "last";
                if let Some(wd) = weekday {
                    let n = nth.unwrap_or(0);
                    return Ok(Part::Date(self.nth_weekday(y, month, wd, n, last)?, false));
                }
                let m = month.ok_or(Error::ParseUnrecognized)?;
                let day = if last {
                    i64::from(calendar::days_in_month(y, m).map_err(invalid)?)
                } else {
                    1
                };
                return Ok(Part::Date([y, m, day], false));
            }
        }
        // Weekday names.
        let weekdays: Vec<(usize, i64)> = lower
            .iter()
            .enumerate()
            .filter_map(|(i, w)| {
                // A short month name after a day number is the month (`31 mar`).
                let month_after_day = i > 0
                    && lower[i - 1].len() <= 2
                    && digits(&lower[i - 1])
                    && self.words.month_of(w).is_some();
                self.weekday_word(w)
                    .filter(|_| !month_after_day)
                    .map(|d| (i, d))
            })
            .collect();
        if weekdays.len() > 1 {
            return Err(Error::ParseUnrecognized);
        }
        let wd = weekdays.first().map(|(_, d)| *d);
        if wd.is_some() && self.opts.weekday {
            return Err(Error::ParseUnrecognized);
        }
        let others: Vec<String> = rest
            .iter()
            .enumerate()
            .filter(|(i, w)| {
                // The word `on` before a weekday name only joins the two.
                weekdays.first().is_none_or(|(at, _)| at != i)
                    && !(w.eq_ignore_ascii_case("on")
                        && weekdays.first().is_some_and(|(at, _)| *at == i + 1))
            })
            .map(|(_, w)| w.clone())
            .collect();
        let low: Vec<String> = others.iter().map(|w| w.to_lowercase()).collect();
        let low_ref: Vec<&str> = low.iter().map(String::as_str).collect();
        if let Some(wd) = wd {
            match low_ref.as_slice() {
                ["next"] => {
                    return Ok(Part::Date(self.weekday_from(today, wd, true)?, false));
                }
                [] => {
                    // A bare weekday, with or without `on`, is that weekday of the current
                    // week (the week starts on the first weekday of the week rules).
                    let first = i64::from(self.week_rules().first_weekday());
                    let back = (weekday_of(today)? - first).rem_euclid(7);
                    let forward = (wd - first).rem_euclid(7);
                    return Ok(Part::Date(self.shift_days(today, forward - back)?, false));
                }
                ["last"] => return Ok(Part::Date(self.weekday_from(today, wd, false)?, false)),
                ["week"] => {
                    let d = self.weekday_from(today, wd, true)?;
                    return Ok(Part::Date(self.shift_days(d, 7)?, false));
                }
                ["week", n, y] | ["week", n, "in", y] if digits(n) && digits(y) && y.len() == 4 => {
                    return self.week_date(number(n), number(y), wd);
                }
                ["week", n] if digits(n) => return self.week_date(number(n), year, wd),
                [o, "week", y] | [o, "week", "in", y]
                    if digits(y) && y.len() == 4 && week_ordinal(o).is_some() =>
                {
                    return self.week_date(week_ordinal(o).unwrap_or(0), number(y), wd);
                }
                [o, "week"] if week_ordinal(o).is_some() => {
                    return self.week_date(week_ordinal(o).unwrap_or(0), year, wd);
                }
                [o] if ordinal_suffix(o).is_some() => {
                    let n = ordinal_suffix(o).unwrap_or(0);
                    return Ok(Part::Date(
                        self.nth_weekday(year, None, wd, n, false)?,
                        false,
                    ));
                }
                ["next" | "last", "week"] if self.week_rules().first_weekday() != 1 => {
                    // The weekday of the next or last week; the time of day is kept.
                    let sign = if low_ref[0] == "next" { 7 } else { -7 };
                    let date = self.shift_days(today, sign)?;
                    let first = i64::from(self.week_rules().first_weekday());
                    let back = (weekday_of(date)? - first).rem_euclid(7);
                    let forward = (wd - first).rem_euclid(7);
                    return Ok(Part::Keep(self.shift_days(date, forward - back)?));
                }
                _ => {}
            }
        }
        let part = self.expression(&others, &low_ref)?;
        let Some(wd) = wd else { return Ok(part) };
        match part {
            Part::Date(date, eod) => {
                if weekday_of(date)? == wd {
                    Ok(Part::Date(date, eod))
                } else {
                    Err(Error::ParseWrongWeekday)
                }
            }
            Part::Keep(date) => {
                if self.duration_unit(&low_ref) == Some(Unit::Week) {
                    // The weekday of the week that holds the date; the week starts on the
                    // setting `firstweekday`.
                    let first = i64::from(self.week_rules().first_weekday());
                    let back = (weekday_of(date)? - first).rem_euclid(7);
                    let forward = (wd - first).rem_euclid(7);
                    Ok(Part::Keep(self.shift_days(date, forward - back)?))
                } else if self
                    .duration_unit(&low_ref)
                    .is_some_and(|u| matches!(u, Unit::Month | Unit::Year))
                {
                    Ok(Part::Keep(self.weekday_from(
                        self.shift_days(date, -1)?,
                        wd,
                        true,
                    )?))
                } else if self.duration_unit(&low_ref).is_some() {
                    Err(Error::ParseWeekdayNotAllowed)
                } else if weekday_of(date)? == wd {
                    Ok(Part::Keep(date))
                } else {
                    Err(Error::ParseWrongWeekday)
                }
            }
            Part::Iso(date) => {
                if weekday_of(date)? == wd {
                    Ok(Part::Iso(date))
                } else {
                    Err(Error::ParseWrongWeekday)
                }
            }
            Part::Full(_) => Err(Error::ParseWeekdayNotAllowed),
            Part::Abs(_) => Err(Error::ParseUnrecognized),
        }
    }

    /// The week rules of the settings `firstweekday` and `weekonerule`.
    fn week_rules(&self) -> crate::week::WeekRules {
        let first = self
            .ctx
            .get("firstweekday")
            .ok()
            .and_then(|v| v.parse::<i64>().ok())
            .filter(|v| (1..=7).contains(v))
            .unwrap_or(1);
        let rule = self
            .ctx
            .get("weekonerule")
            .ok()
            .and_then(|v| crate::week::WeekOneRule::parse(&v).ok())
            .unwrap_or_else(|| crate::week::WeekRules::default().rule());
        crate::week::WeekRules::new(first, rule).unwrap_or_default()
    }

    fn week_date(&self, week: i64, year: i64, wd: i64) -> Result<Part> {
        let first = self
            .ctx
            .get("firstweekday")
            .ok()
            .and_then(|v| v.parse::<i64>().ok())
            .filter(|v| (1..=7).contains(v))
            .unwrap_or(1);
        let rule = self
            .ctx
            .get("weekonerule")
            .ok()
            .and_then(|v| crate::week::WeekOneRule::parse(&v).ok())
            .unwrap_or_else(|| crate::week::WeekRules::default().rule());
        let rules = crate::week::WeekRules::new(first, rule).map_err(invalid)?;
        if week == 0 {
            return Err(Error::ParseUnrecognized);
        }
        if !(1..=53).contains(&week) || !(1..=9999).contains(&year) {
            return Err(Error::ParseInvalidDate);
        }
        if week > rules.weeks_in_year(year).map_err(invalid)? {
            return Err(Error::ParseInvalidDate);
        }
        let (y, m, d) = rules.week_start(year, week).map_err(invalid)?;
        Ok(Part::Date(
            date_of(
                day_number([y, m, d])? + (wd - first).rem_euclid(7),
                Error::ParseInvalidDate,
            )?,
            false,
        ))
    }

    fn duration_unit(&self, low: &[&str]) -> Option<Unit> {
        match low {
            ["in", n, unit @ ..] if count_word(n).or_else(|| ordinal_suffix(n)).is_some() => {
                unit_of(unit)
            }
            [n, unit @ .., "ago"] if count_word(n).is_some() => unit_of(unit),
            [n, unit @ .., "from", "now"] if count_word(n).is_some() => unit_of(unit),
            _ => None,
        }
    }

    fn expression(&self, original: &[String], low: &[&str]) -> Result<Part> {
        // A language with its own day words does not accept the English ones.
        if self.words.extra.vocab.is_some()
            && low.iter().any(|w| {
                matches!(
                    *w,
                    "today" | "tomorrow" | "yesterday" | "overmorrow" | "ereyesterday"
                )
            })
        {
            return Err(Error::ParseUnrecognized);
        }
        let mut mapped: Vec<&str> = low.iter().map(|w| self.words.relative_day(w)).collect();
        // `a year ago` / `an hour ago`.
        if self.words.extra.day_phrases.0 && mapped.starts_with(&["day", "after", "tomorrow"]) {
            mapped.splice(0..3, ["overmorrow"]);
        } else if self.words.extra.day_phrases.0
            && mapped.starts_with(&["day", "before", "yesterday"])
        {
            mapped.splice(0..3, ["ereyesterday"]);
        } else if mapped.len() == 3
            && matches!(mapped[0], "a" | "an")
            && mapped[2] == "ago"
            && unit_of(&mapped[1..2]).is_some()
        {
            mapped[0] = "1";
        }
        // A language with its own day words does not accept the English day words.
        // A language with word orders is rewritten before, and rejects English words there.
        if !self.words.extra.tomorrow.is_empty()
            && !self.words.extra.rewrite
            && low.iter().zip(&mapped).any(|(own, english)| {
                own == english
                    && matches!(
                        *own,
                        "today" | "tomorrow" | "yesterday" | "overmorrow" | "ereyesterday"
                    )
            })
        {
            return Err(Error::ParseUnrecognized);
        }
        let low = &mapped[..];
        let today = self.today();
        let limit = |skip: bool| {
            if skip {
                Err(Error::ParseUnrecognized)
            } else {
                Ok(())
            }
        };
        match low {
            ["now"] => {
                limit(self.opts.special)?;
                return Ok(Part::Abs(self.now_utc));
            }
            ["epoch", n] if digits(n) && n.len() <= 11 => {
                limit(self.opts.special)?;
                return Ok(Part::Abs(number(n)));
            }
            [
                "today" | "tomorrow" | "yesterday" | "overmorrow" | "ereyesterday",
                rest @ ..,
            ] if rest.is_empty() || rest == ["week"] => {
                limit(self.opts.other)?;
                let mut days = match low[0] {
                    "tomorrow" => 1,
                    "overmorrow" => 2,
                    "yesterday" => -1,
                    "ereyesterday" => -2,
                    _ => 0,
                };
                if !rest.is_empty() {
                    days += 7;
                }
                return Ok(Part::Date(self.shift_days(today, days)?, false));
            }
            ["next" | "last", unit @ ("week" | "month" | "year")] => {
                limit(self.opts.other)?;
                let sign = if low[0] == "next" { 1 } else { -1 };
                let date = match *unit {
                    "week" => self.shift_days(today, 7 * sign)?,
                    "month" => add_months(today, sign)?,
                    _ => add_months(today, 12 * sign)?,
                };
                return Ok(Part::Date(date, false));
            }
            ["week", n, y] if digits(n) && digits(y) && y.len() == 4 => {
                limit(self.opts.other)?;
                return Err(Error::ParseInvalidDate);
            }
            [o] if ordinal_suffix(o).is_some() => {
                limit(self.opts.common)?;
                let day = ordinal_suffix(o).unwrap_or(0);
                let length =
                    i64::from(calendar::days_in_month(today[0], today[1]).map_err(invalid)?);
                if !(1..=length).contains(&day) {
                    return Err(Error::ParseInvalidDate);
                }
                return Ok(Part::Date([today[0], today[1], day], false));
            }
            _ => {}
        }
        if self.duration_unit(low).is_some() {
            limit(self.opts.duration)?;
            return self.duration(low);
        }
        if !self.opts.holidays {
            if let Some(part) = self.holiday(&original.join(" "))? {
                return Ok(part);
            }
        }
        let joined = original.join(" ");
        let single_digits = original.len() == 1 && digits(&original[0]);
        let mut first_error: Option<Error> = None;
        // A week above 53 and the day 000 of a year are no dates of any form: not recognized.
        let no_form = joined.find('W').is_some_and(|at| {
            joined
                .get(at + 1..at + 3)
                .is_some_and(|w| digits(w) && (number(w) == 0 || number(w) > 53))
        }) || (joined.len() >= 7
            && digits(&joined.replace('-', ""))
            && joined.ends_with("000"));
        let mut note = |e: Error| {
            if first_error.is_none()
                && !no_form
                && e != Error::ParseUnrecognized
                && e != Error::ParseEmpty
            {
                first_error = Some(e);
            }
        };
        if !self.opts.iso {
            match parse_iso_date_with(
                &joined,
                today,
                self.ctx.short_year_rule(),
                &self.week_rules(),
            ) {
                Ok(date) => return Ok(Part::Iso(date)),
                Err(e) => note(e),
            }
        }
        if single_digits {
            // Eight digits are a compact date; one that is no date is refused, never read as seconds.
            if original[0].len() == 8 {
                if let Some(e) = first_error {
                    return Err(e);
                }
            }
            // Decision: a count of zero seconds, or six digits that are no date, are refused.
            if number(&original[0]) == 0 || original[0].len() == 6 {
                return Err(first_error.unwrap_or(Error::ParseUnrecognized));
            }
            if original[0].len() <= 10 {
                limit(self.opts.special && false)?;
                let wall =
                    epoch_from_fields(&self.now_local).map_err(invalid)? + number(&original[0]);
                return Ok(Part::Full(fields_of(wall)));
            }
            return Err(Error::ParseUnrecognized);
        }
        // Decision: `H:M:S` that is no clock time (a field with more than two digits, or one
        // digit) is a length of time after the clock.
        if original.len() == 1 {
            let parts: Vec<&str> = original[0].split(':').collect();
            if parts.len() == 3
                && parts.iter().all(|p| digits(p) && p.len() <= 6)
                && parts[0].len() != 4
            {
                let secs = number(parts[0]) * 3600 + number(parts[1]) * 60 + number(parts[2]);
                let wall = epoch_from_fields(&self.now_local).map_err(invalid)? + secs;
                return Ok(Part::Full(fields_of(wall)));
            }
        }
        if !self.opts.common {
            let mut candidates = vec![joined.clone()];
            let swapped: String = joined
                .chars()
                .map(|c| if matches!(c, '.' | '-') { '/' } else { c })
                .collect();
            // Decision: two kinds of separator in one date are refused.
            let mixed = joined.contains('/') && joined.contains(['-', '.']);
            if !mixed {
                candidates.push(swapped);
            }
            if original.iter().all(|w| digits(w)) {
                candidates.push(original.join("/"));
            }
            let stripped = written_words(original);
            candidates.push(stripped.join(" "));
            candidates.push(stripped.join(" ").replace(['.', ','], " "));
            for text in candidates {
                match parse_date_text_with(&text, today, self.ctx, self.words, false) {
                    Ok(found) => return Ok(Part::Date(found.date, found.end_of_day)),
                    Err(e) => note(e),
                }
            }
        }
        Err(first_error.unwrap_or(Error::ParseUnrecognized))
    }

    /// A holiday name, alone or with a four-digit year before or after it. The name must match
    /// letter for letter; the date is the day that the holiday has in that year (the year of
    /// today without a year in the text), so a rule such as `last Monday in May` or a
    /// recurrence of the holiday list gives the date of the named year.
    fn holiday(&self, text: &str) -> Result<Option<Part>> {
        let env = crate::recurrence::Env {
            rules: crate::week::WeekRules::default(),
            now: self.now_local,
            range: crate::settings::RepeatRange::None,
            zone: None,
            work_week: crate::recurrence::Env::MONDAY_TO_FRIDAY,
            tomorrow_first: true,
            holidays: None,
            search_limit: 100,
        };
        let mut calendar: Option<crate::business::Calendar> = None;
        for (_, name) in self.ctx.holidays() {
            let name = name.trim();
            // A word that the date text already reads (an ordinal word such as `Fourth`) is
            // never the name of a holiday, as a weekday name is not.
            if name.is_empty() || day_ordinal_word(&name.to_lowercase()).is_some() {
                continue;
            }
            let year = if text == name {
                None
            } else if let Some(y) = text.strip_suffix(&format!(" {name}")) {
                if digits(y) && y.len() == 4 {
                    Some(number(y))
                } else {
                    continue;
                }
            } else if let Some(y) = text.strip_prefix(&format!("{name} ")) {
                if digits(y) && y.len() == 4 {
                    Some(number(y))
                } else {
                    continue;
                }
            } else {
                continue;
            };
            if year.is_some_and(|y| !(1..=9999).contains(&y)) {
                return Err(Error::ParseInvalidDate);
            }
            let calendar = calendar.get_or_insert_with(|| {
                crate::business::Calendar::new(
                    self.ctx.holidays(),
                    self.ctx,
                    self.words,
                    env.clone(),
                )
            });
            let list = calendar
                .list(year.unwrap_or(self.now_local[0]))
                .unwrap_or_default();
            // A holiday that the year does not have, such as a day of another year, is not found.
            if let Some(day) = list
                .iter()
                .find(|d| d.labels.iter().any(|l| l.trim() == name))
            {
                return Ok(Some(Part::Date(day.date, false)));
            }
            // A written rule such as `last Monday in May` has its own date in each year.
            let wanted = year.unwrap_or(self.now_local[0]);
            if let Some(date) = self.written_rule_day(name, wanted) {
                return Ok(Some(Part::Date(date, false)));
            }
        }
        Ok(None)
    }

    /// The day of the year `year` of a holiday that a written date without a year defines and
    /// whose month and day change from year to year (`4th Thursday in November`).
    fn written_rule_day(&self, name: &str, year: i64) -> Option<[i64; 3]> {
        let at = |definition: &str, y: i64| {
            let text = format!("{definition} {y}");
            let options = Options {
                holidays: true,
                ..Options::default()
            };
            let found = parse_instant(&text, self.ctx, self.words, &options).ok()?;
            Some([found.fields[0], found.fields[1], found.fields[2]])
        };
        for (definition, label) in self.ctx.holidays() {
            let definition = definition.trim();
            let has_year = definition
                .split(|c: char| !c.is_ascii_digit())
                .any(|part| part.len() == 4);
            if label.trim() != name || definition.contains('*') || has_year {
                continue;
            }
            let (Some(first), Some(second)) = (at(definition, 2000), at(definition, 2004)) else {
                continue;
            };
            if (first[0], second[0]) == (2000, 2004)
                && (first[1], first[2]) != (second[1], second[2])
            {
                let day = at(definition, year)?;
                if day[0] == year {
                    return Some(day);
                }
            }
        }
        None
    }

    fn duration(&self, low: &[&str]) -> Result<Part> {
        let (n, unit, sign) = match low {
            ["in", n, unit @ ..] => (
                count_word(n).or_else(|| ordinal_suffix(n)),
                unit_of(unit),
                1,
            ),
            [n, unit @ .., "ago"] => (count_word(n), unit_of(unit), -1),
            [n, unit @ .., "from", "now"] => (count_word(n), unit_of(unit), 1),
            _ => (None, None, 1),
        };
        let (Some(n), Some(unit)) = (n, unit) else {
            return Err(Error::ParseUnrecognized);
        };
        let n = n * sign;
        let today = self.today();
        let too_large = Error::ParseOffsetTooLarge;
        let seconds = |per: i64| -> Result<Part> {
            let wall = epoch_from_fields(&self.now_local)
                .map_err(invalid)?
                .checked_add(n.checked_mul(per).ok_or(Error::ParseOffsetTooLarge)?)
                .ok_or(Error::ParseOffsetTooLarge)?;
            let f = fields_of(wall);
            if (1..=9999).contains(&f[0]) {
                Ok(Part::Full(f))
            } else {
                Err(Error::ParseOffsetTooLarge)
            }
        };
        match unit {
            Unit::Second => seconds(1),
            Unit::Minute => seconds(60),
            Unit::Hour => seconds(3600),
            Unit::Day => Ok(Part::Keep(self.shift_days(today, n)?)),
            Unit::Week => Ok(Part::Keep(
                self.shift_days(today, n.checked_mul(7).ok_or(too_large)?)?,
            )),
            Unit::Month => Ok(Part::Keep(add_months(today, n)?)),
            Unit::Year => Ok(Part::Keep(add_months(
                today,
                n.checked_mul(12).ok_or(too_large)?,
            )?)),
            Unit::Business => {
                let step = sign;
                let mut date = today;
                let mut left = n.abs();
                if left > 100_000 {
                    return Err(too_large);
                }
                while left > 0 {
                    date = self.shift_days(date, step)?;
                    if is_business(date)? {
                        left -= 1;
                    }
                }
                Ok(Part::Keep(date))
            }
        }
    }

    /// The instant of a span from the clock. Months, years, weeks and days keep the wall time of
    /// the clock; hours, minutes and seconds count elapsed time. A wall time that the zone skips
    /// moves on in the direction of the span. Working units count Monday to Friday, 08:00 to
    /// 17:00.
    fn span_instant(&self, span: &Span) -> Result<i64> {
        let too_large = Error::ParseOffsetTooLarge;
        let (mut months, mut days, mut secs) = (0_i64, 0_i64, 0_i64);
        let mut ordered: Vec<(i64, Kind)> = Vec::new();
        for (n, kind) in &span.terms {
            let n = n.checked_mul(span.direction).ok_or(too_large)?;
            ordered.push((n, *kind));
            let (slot, per) = match kind {
                Kind::Second => (&mut secs, 1),
                Kind::Minute => (&mut secs, 60),
                Kind::Hour => (&mut secs, 3600),
                Kind::Day => (&mut days, 1),
                Kind::Week => (&mut days, 7),
                Kind::Month => (&mut months, 1),
                Kind::Year => (&mut months, 12),
            };
            *slot = n
                .checked_mul(per)
                .and_then(|v| slot.checked_add(v))
                .ok_or(too_large)?;
        }
        let in_range = |utc: i64| -> Result<i64> {
            let local = local_of(&self.zone, utc).map_err(|_| too_large)?;
            if (1..=9999).contains(&local[0]) {
                Ok(utc)
            } else {
                Err(too_large)
            }
        };
        if span.business {
            return in_range(self.business_instant(&ordered)?);
        }
        let mut utc = self.now_utc;
        if months != 0 || days != 0 {
            let date = self.shift_days(add_months(self.today(), months)?, days)?;
            let time = self.now_local[3] * 3600 + self.now_local[4] * 60 + self.now_local[5];
            let wall =
                epoch_from_fields(&[date[0], date[1], date[2], 0, 0, 0]).map_err(invalid)? + time;
            let forward = span.direction > 0;
            utc = self.wall_near(wall, forward)?;
        }
        in_range(utc.checked_add(secs).ok_or(too_large)?)
    }

    /// The instant of a wall time in the local zone. A repeated wall time keeps the offset of the
    /// clock when it can. A skipped wall time takes the offset before the gap going forward and
    /// the offset after it going back.
    fn wall_near(&self, wall: i64, forward: bool) -> Result<i64> {
        let data = load_zone(&self.zone).map_err(|_| Error::ParseUnknownZone)?;
        let found = periods_at_wall_in(&data, wall);
        if !found.is_empty() {
            let current = period_at_utc(&self.zone, self.now_utc)
                .ok()
                .flatten()
                .map(|p| p.utoff);
            let chosen = found
                .iter()
                .find(|p| Some(p.utoff) == current)
                .or(found.first());
            return chosen
                .map(|p| wall - i64::from(p.utoff))
                .ok_or(Error::ParseInvalidInZone);
        }
        let probe = if forward {
            wall - 86_400
        } else {
            wall + 86_400
        };
        let period = period_at_utc(&self.zone, probe)
            .map_err(|_| Error::ParseInvalidInZone)?
            .ok_or(Error::ParseInvalidInZone)?;
        Ok(wall - i64::from(period.utoff))
    }

    fn business_instant(&self, terms: &[(i64, Kind)]) -> Result<i64> {
        const OPEN: i64 = 8 * 3600;
        const CLOSE: i64 = 17 * 3600;
        let too_large = Error::ParseOffsetTooLarge;
        let next = |date: [i64; 3], step: i64| -> Result<[i64; 3]> {
            let mut d = self.shift_days(date, step)?;
            while !is_business(d)? {
                d = self.shift_days(d, step)?;
            }
            Ok(d)
        };
        let mut date = self.today();
        let mut time = self.now_local[3] * 3600 + self.now_local[4] * 60 + self.now_local[5];
        if !is_business(date)? || time >= CLOSE {
            date = next(date, 1)?;
            time = OPEN;
        } else if time < OPEN {
            time = OPEN;
        }
        let mut forward = true;
        for (n, kind) in terms {
            forward = *n >= 0;
            let step = if forward { 1 } else { -1 };
            let (count, per) = match kind {
                Kind::Day => (*n, 0),
                Kind::Week => (n.checked_mul(5).ok_or(too_large)?, 0),
                Kind::Month | Kind::Year => {
                    let months = if *kind == Kind::Year {
                        n.checked_mul(12).ok_or(too_large)?
                    } else {
                        *n
                    };
                    date = add_months(date, months)?;
                    continue;
                }
                Kind::Hour => (*n, 3600),
                Kind::Minute => (*n, 60),
                Kind::Second => (*n, 1),
            };
            if per == 0 {
                if count.abs() > 100_000 {
                    return Err(too_large);
                }
                for _ in 0..count.abs() {
                    date = next(date, step)?;
                }
                continue;
            }
            let mut left = count.checked_mul(per).ok_or(too_large)?.abs();
            if left > 100_000 * 3600 {
                return Err(too_large);
            }
            while left > 0 {
                let room = if forward { CLOSE - time } else { time - OPEN };
                if left <= room {
                    time += step * left;
                    left = 0;
                } else {
                    left -= room;
                    date = next(date, step)?;
                    time = if forward { OPEN } else { CLOSE };
                }
            }
        }
        let wall =
            epoch_from_fields(&[date[0], date[1], date[2], 0, 0, 0]).map_err(invalid)? + time;
        self.wall_near(wall, forward)
    }

    fn wall_to_utc(&self, wall: i64, source: &mut Option<Zone>) -> Result<i64> {
        let owned = source.clone();
        let (name, abbr) = match owned.as_ref() {
            Some(Zone::Offset(o)) => {
                let utc = wall - o;
                offset_in_use(*o, utc)?;
                return Ok(utc);
            }
            Some(Zone::Named { name, abbr }) => (name.as_str(), abbr.as_deref()),
            None => (self.zone.as_str(), None),
        };
        let mut data = load_zone(name).map_err(|_| Error::ParseUnknownZone)?;
        let mut found = periods_at_wall_in(&data, wall);
        if let Some(a) = abbr {
            // The zone of an abbreviation is the first zone that uses it at this wall time.
            let args = [
                Arg::Text(a.to_owned()),
                Arg::Numbers(fields_of(wall).to_vec()),
            ];
            if let Ok(Some(other)) = ZoneNames::new().resolve_first(&args) {
                if let Ok(d) = load_zone(&other) {
                    data = d;
                    found = periods_at_wall_in(&data, wall);
                    *source = Some(Zone::Named {
                        name: other,
                        abbr: Some(a.to_owned()),
                    });
                }
            }
        }
        let chosen = match abbr {
            Some(a) => found
                .iter()
                .find(|p| p.abbreviation.eq_ignore_ascii_case(a))
                // A standard-time abbreviation in summer reads as the daylight time of the zone;
                // a daylight abbreviation in winter names no zone that is in use.
                .or_else(|| found.iter().find(|p| p.is_dst)),
            // A repeated clock read in a named zone takes the standard reading; in the local
            // zone it takes the daylight reading first.
            None if matches!(source, Some(Zone::Named { .. })) => {
                found.iter().find(|p| !p.is_dst).or(found.first())
            }
            None => found.iter().find(|p| p.is_dst).or(found.first()),
        };
        match chosen {
            Some(p) => Ok(wall - i64::from(p.utoff)),
            None if abbr.is_some() => Err(Error::ParseUnknownZone),
            None => Err(Error::ParseInvalidInZone),
        }
    }

    fn compose(
        &self,
        part: Part,
        time: Option<(i64, i64, i64)>,
        source: &Option<Zone>,
        supplied: [bool; 5],
    ) -> Result<Parsed> {
        let mut source = source.clone();
        let policy_curr = self
            .ctx
            .get("omittedtime")
            .is_ok_and(|v| v.eq_ignore_ascii_case("curr"));
        let now_time = (self.now_local[3], self.now_local[4], self.now_local[5]);
        let at = |date: [i64; 3], t: (i64, i64, i64)| -> Result<i64> {
            let base = epoch_from_fields(&[date[0], date[1], date[2], 0, 0, 0]).map_err(invalid)?;
            let wall = base + t.0 * 3600 + t.1 * 60 + t.2;
            if !(1..=9999).contains(&fields_of(wall)[0]) {
                return Err(Error::ParseInvalidDate);
            }
            Ok(wall)
        };
        let mut resolved: Option<Zone> = None;
        let utc = match part {
            Part::Abs(utc) => {
                if time.is_some() {
                    return Err(Error::ParseUnrecognized);
                }
                // An abbreviation reads as the first zone that shows it at that instant; when no
                // zone does, as the first zone that uses it, and the instant is then refused.
                if let Some(Zone::Named {
                    name,
                    abbr: Some(abbr),
                }) = &source
                {
                    let names = ZoneNames::new();
                    let zones = names.zones_showing(abbr, utc);
                    let shows = |zone: &str| {
                        period_at_utc(zone, utc)
                            .ok()
                            .flatten()
                            .is_some_and(|p| p.abbreviation.eq_ignore_ascii_case(abbr))
                    };
                    let chosen = zones.iter().find(|z| shows(z)).cloned();
                    match chosen {
                        Some(zone) => {
                            resolved = Some(Zone::Named {
                                name: zone,
                                abbr: Some(abbr.clone()),
                            });
                        }
                        None if shows(name) => {}
                        None => {
                            // A standard abbreviation in summer is an invalid reading; a
                            // daylight abbreviation in winter is not recognized.
                            let summer = period_at_utc(name, utc)
                                .ok()
                                .flatten()
                                .is_some_and(|p| p.is_dst);
                            return Err(if summer {
                                Error::ParseInvalidInZone
                            } else {
                                Error::ParseUnrecognized
                            });
                        }
                    }
                }
                utc
            }
            Part::Full(fields) => {
                if time.is_some() {
                    return Err(Error::ParseTwoTimes);
                }
                self.wall_to_utc(epoch_from_fields(&fields).map_err(invalid)?, &mut source)?
            }
            Part::Iso(date) => {
                self.wall_to_utc(at(date, time.unwrap_or((0, 0, 0)))?, &mut source)?
            }
            Part::Date(date, end_of_day) => {
                let t = time.unwrap_or(if end_of_day {
                    (23, 59, 59)
                } else if policy_curr {
                    now_time
                } else {
                    (0, 0, 0)
                });
                self.wall_to_utc(at(date, t)?, &mut source)?
            }
            Part::Keep(date) => {
                self.wall_to_utc(at(date, time.unwrap_or(now_time))?, &mut source)?
            }
        };
        let source = if resolved.is_some() { resolved } else { source };
        let source_zone = match &source {
            Some(Zone::Named { name, .. }) => Some(name.clone()),
            _ => None,
        };
        Ok(Parsed {
            fields: local_of(&self.zone, utc)?,
            zone: self.zone.clone(),
            source_zone,
            utc,
            source,
            supplied,
        })
    }
}

/// Reads time text for [`replace_time`]: `HH`, `HH:MM`, `HH:MM:SS` or `HHMMSS`; `24:00:00` is
/// allowed.
///
/// # Errors
/// [`Error::ParseUnrecognized`] for any other text.
///
/// # References
///
/// - Method: `docs/methods/parse_text.md#read_time_text` (definition).
/// - Sources: none needed; see the method section.
pub fn read_time_text(text: &str) -> Result<[i64; 3]> {
    let two = |s: &str| digits(s) && s.len() == 2;
    let t = if two(text) {
        (number(text), 0, 0)
    } else if digits(text) && text.len() == 6 {
        clock_of(text, false).ok_or(Error::ParseUnrecognized)?
    } else {
        let parts: Vec<&str> = text.split(':').collect();
        if !(2..=3).contains(&parts.len()) || !parts.iter().all(|p| two(p)) {
            return Err(Error::ParseUnrecognized);
        }
        let n: Vec<i64> = parts.iter().map(|p| number(p)).collect();
        (n[0], n[1], n.get(2).copied().unwrap_or(0))
    };
    let (h, m, s) = valid_time(t)?;
    Ok([h, m, s])
}

/// Reads a clock text that is put onto a date. `now` is the clock, which fills the fields that
/// the text leaves out (`-34` is the minute 34 of the hour of the clock).
///
/// The result is `None` when the form is not one of the strict clock forms here, so that the
/// general reader takes the text. Decisions: a form that is only digits needs two, four or six
/// digits; with a colon the hour has one or two digits and the other fields two; `24` is
/// accepted only as `24:00:00` and means `00:00:00`; a fraction after the last field counts
/// parts of that field and is cut to whole seconds; a mark `a` or `p` alone is accepted only
/// after minutes and does not change the hour; `now` and `12 noon` are no clock text.
#[must_use]
pub(crate) fn read_clock_only(text: &str, now: [i64; 6]) -> Option<Result<(i64, i64, i64)>> {
    let lower = text.to_lowercase();
    let bad = || Some(Err(Error::ParseUnrecognized));
    if lower == "now" {
        return bad();
    }
    let words: Vec<&str> = lower.split_whitespace().collect();
    if words.len() == 2 && digits(words[0]) && matches!(words[1], "noon" | "midnight") {
        return bad();
    }
    // A morning or afternoon mark after the clock.
    let compact = lower.trim().replace(['\u{a0}', '\u{202f}', '\t'], " ");
    let split_at = compact.find(|c: char| c.is_ascii_alphabetic());
    if let Some(i) = split_at.filter(|i| *i > 0) {
        let clock = compact[..i].trim();
        let mark = &compact[i..];
        let clock_like =
            !clock.is_empty() && clock.bytes().all(|b| b.is_ascii_digit() || b == b':');
        if !clock_like || !matches!(mark, "am" | "pm" | "a.m." | "p.m." | "a" | "p") {
            return None;
        }
        let pm = match mark {
            "am" | "a.m." => Some(false),
            "pm" | "p.m." => Some(true),
            _ if clock.contains(':') => None,
            _ => return bad(),
        };
        let parts: Vec<&str> = clock.split(':').collect();
        let fits = (1..=3).contains(&parts.len())
            && (1..=2).contains(&parts[0].len())
            && parts[1..].iter().all(|p| p.len() == 2)
            && parts.iter().all(|p| digits(p));
        if !fits {
            return bad();
        }
        let n: Vec<i64> = parts.iter().map(|p| number(p)).collect();
        let (m, sec) = (
            n.get(1).copied().unwrap_or(0),
            n.get(2).copied().unwrap_or(0),
        );
        if m > 59 || sec > 59 {
            return bad();
        }
        let h = match pm {
            Some(pm) => match meridiem(n[0], pm) {
                Ok(h) => h,
                Err(e) => return Some(Err(e)),
            },
            None if (1..=12).contains(&n[0]) => n[0],
            None => return bad(),
        };
        return Some(Ok((h, m, sec)));
    }
    let numeric = !lower.is_empty()
        && lower
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b':' | b'.' | b',' | b'-' | b'+'));
    if !numeric {
        return None;
    }
    let (body, fraction) = match lower.split_once(['.', ',']) {
        Some((b, f)) if digits(f) => (b.to_owned(), Some(f.to_owned())),
        Some(_) => return bad(),
        None => (lower.clone(), None),
    };
    // Hour, minute and second, with the length of the last field in seconds.
    let mut fields: [Option<i64>; 3] = [None; 3];
    let unit: i64;
    if let Some(rest) = body.strip_prefix("--") {
        if !(digits(rest) && rest.len() == 2) {
            return bad();
        }
        fields = [Some(now[3]), Some(now[4]), Some(number(rest))];
        unit = 1;
    } else if let Some(rest) = body.strip_prefix('-') {
        let packed = rest.replace(':', "");
        let colon_ok = !rest.contains(':') || rest.split(':').all(|p| p.len() == 2);
        if !(colon_ok && digits(&packed) && matches!(packed.len(), 2 | 4)) {
            return bad();
        }
        fields = [
            Some(now[3]),
            Some(number(&packed[..2])),
            packed.get(2..4).map(number),
        ];
        unit = if packed.len() == 2 { 60 } else { 1 };
    } else if body.contains(['+', '-']) {
        return bad();
    } else if body.contains(':') {
        let parts: Vec<&str> = body.split(':').collect();
        let fits = (2..=3).contains(&parts.len())
            && (1..=2).contains(&parts[0].len())
            && parts[1..].iter().all(|p| p.len() == 2)
            && parts.iter().all(|p| digits(p));
        if !fits {
            return bad();
        }
        for (slot, p) in fields.iter_mut().zip(&parts) {
            *slot = Some(number(p));
        }
        unit = if parts.len() == 2 { 60 } else { 1 };
    } else if digits(&body) && matches!(body.len(), 2 | 4 | 6) {
        for (k, slot) in fields.iter_mut().enumerate().take(body.len() / 2) {
            *slot = Some(number(&body[k * 2..k * 2 + 2]));
        }
        unit = match body.len() {
            2 => 3600,
            4 => 60,
            _ => 1,
        };
    } else {
        return bad();
    }
    let [h, m, sec] = fields.map(|f| f.unwrap_or(0));
    let extra = fraction.map_or(0, |f| {
        let f = f.get(..f.len().min(6)).unwrap_or("0");
        let scale = 10_i64.pow(u32::try_from(f.len()).unwrap_or(0));
        number(f) * unit / scale
    });
    if m > 59 || sec > 59 || h > 24 || (h == 24 && (m != 0 || sec != 0 || extra != 0)) {
        return bad();
    }
    let total = (h * 3600 + m * 60 + sec + extra) % 86_400;
    Some(Ok((total / 3600, total % 3600 / 60, total % 60)))
}

/// Replaces the time of the date in `date_text`. The result is the compact text
/// `YYYYMMDDHH:MM:SS` in the zone of the date text (or the local zone), or `None` when the date
/// text cannot be read, the time is outside `00:00:00` to `24:00:00`, or the zone skips that
/// local time.
///
/// # References
///
/// - Method: `docs/methods/parse_text.md#replace_time` (definition).
/// - Sources: none needed; see the method section.
pub fn replace_time(
    date_text: &str,
    time: [i64; 3],
    ctx: &Context,
    words: &WordTable,
) -> Option<String> {
    let [h, m, s] = time;
    valid_time((h, m, s)).ok()?;
    let parsed = parse_instant(date_text, ctx, words, &Options::default()).ok()?;
    let zone = parsed.source_zone.clone().unwrap_or(parsed.zone.clone());
    let utc = epoch_from_fields(&parsed.fields).ok()?;
    let local_utc = {
        // The local fields are wall time of `parsed.zone`; find the instant, then the date in `zone`.
        let data = load_zone(&parsed.zone).ok()?;
        let found = periods_at_wall_in(&data, utc);
        let p = found.iter().find(|p| p.is_dst).or(found.first())?;
        utc - i64::from(p.utoff)
    };
    let date = local_of(&zone, local_utc).ok()?;
    let base = epoch_from_fields(&[date[0], date[1], date[2], 0, 0, 0]).ok()?;
    let wall = base + h * 3600 + m * 60 + s;
    let data = load_zone(&zone).ok()?;
    if periods_at_wall_in(&data, wall).is_empty() {
        return None;
    }
    Some(format!(
        "{:04}{:02}{:02}{h:02}:{m:02}:{s:02}",
        date[0], date[1], date[2]
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Result<[i64; 6]> {
        parse_instant(
            text,
            &Context::fixed(),
            &WordTable::english(),
            &Options::default(),
        )
        .map(|p| p.fields)
    }

    #[test]
    fn offset_with_a_mismatched_abbreviation_is_invalid_in_zone() {
        assert_eq!(
            read("Jan 5 2041 12:00 +0900 EST"),
            Err(Error::ParseInvalidInZone)
        );
    }

    #[test]
    fn clock_forms_and_zones() {
        assert_eq!(read("2040-02-29 4pm"), Ok([2040, 2, 29, 16, 0, 0]));
        assert_eq!(
            read("2040-02-29 16:05:09 +05:30"),
            Ok([2040, 2, 29, 10, 35, 9])
        );
        assert_eq!(read("today EST"), Ok([2040, 2, 28, 5, 0, 0]));
        assert_eq!(read("in 2 hours"), Ok([2040, 2, 28, 12, 20, 30]));
    }

    #[test]
    fn bad_text_is_a_typed_error_and_never_a_panic() {
        assert_eq!(read(""), Err(Error::ParseEmpty));
        assert_eq!(read("0"), Err(Error::ParseEmpty));
        assert_eq!(read("\t \t"), Err(Error::ParseUnrecognized));
        assert_eq!(read("in 2 hours at 12:00"), Err(Error::ParseTwoTimes));
        assert_eq!(read("2040-02-29 25:00:00"), Err(Error::ParseUnrecognized));
        assert_eq!(read("in 100000 years"), Err(Error::ParseOffsetTooLarge));
        assert_eq!(read("Friday in 2 days"), Err(Error::ParseWeekdayNotAllowed));
        for bad in [
            "é",
            "+",
            "in",
            "in 1",
            "T",
            "1:",
            "::",
            "Z",
            "last Friday in",
            "week 99 2040",
        ] {
            assert!(read(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn replace_time_reads_strict_time_text() {
        assert_eq!(read_time_text("24:00:00"), Ok([24, 0, 0]));
        assert_eq!(read_time_text("070809"), Ok([7, 8, 9]));
        assert_eq!(read_time_text("7:5"), Err(Error::ParseUnrecognized));
        assert_eq!(read_time_text(""), Err(Error::ParseUnrecognized));
        let ctx = Context::fixed();
        let words = WordTable::english();
        let go = |d: &str, t: [i64; 3]| replace_time(d, t, &ctx, &words);
        assert_eq!(
            go("2040-02-29 16:05:09", [7, 8, 9]).as_deref(),
            Some("2040022907:08:09")
        );
        assert_eq!(go("2040-02-29 16:05:09", [7, 60, 0]), None);
        assert_eq!(go("not a calendar date", [7, 8, 9]), None);
        assert_eq!(go("2040-03-11 16:05:09 America/New_York", [2, 30, 0]), None);
    }
}

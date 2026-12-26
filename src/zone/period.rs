//! Zone periods: the stretches of time in which one local time type is in force.
//!
//! A period is built from the explicit changes of the zone data and, after the last explicit
//! change, from the POSIX TZ rule text of the zone (the footer). The rules of the footer repeat
//! without an end, so a year after the last explicit change still has periods.
//!
//! The first period of every zone starts at `0001-01-02 00:00:00` UTC ([`FIRST_START`]). A zone
//! without further changes ends its last period at `9999-12-31 00:00:00` UTC ([`LAST_END`]).
//! A period lookup for one UTC instant outside these two limits has no result.
//!
//! The civil calendar functions use the known proleptic Gregorian day-count algorithm
//! (days from civil date and civil date from days).
//!
//! Decisions where the scenarios are silent: a year outside `1..=MAX_YEAR` is
//! [`Error::DatesOutOfRange`]; a field list with an impossible date or clock is
//! [`Error::ParseInvalidDate`]; an unknown zone is [`Error::ParseUnknownZone`].

use super::data::{ZoneData, ZoneType, load_zone};
use crate::error::{Error, Result};

/// The first UTC second of the first period: `0001-01-02 00:00:00`.
pub const FIRST_START: i64 = -62_135_510_400;
/// The last UTC second of the last period of a zone without further changes:
/// `9999-12-31 00:00:00`.
pub const LAST_END: i64 = 253_402_214_400;
/// The largest year that a year argument can have.
pub const MAX_YEAR: i64 = 20_000;

/// One period of a zone. The two UTC limits are inclusive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Period {
    /// First UTC second, as seconds from 1970-01-01 00:00:00 UTC.
    pub utc_start: i64,
    /// Last UTC second.
    pub utc_end: i64,
    /// Seconds east of UTC.
    pub utoff: i32,
    /// True when the local time type is a daylight saving type.
    pub is_dst: bool,
    /// The abbreviation.
    pub abbreviation: String,
}

impl Period {
    /// The first local second of the period.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_period.md#period-wall_start` (definition).
    /// - Sources: none needed; see the method section.
    pub fn wall_start(&self) -> i64 {
        self.utc_start + i64::from(self.utoff)
    }

    /// The last local second of the period.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_period.md#period-wall_end` (definition).
    /// - Sources: none needed; see the method section.
    pub fn wall_end(&self) -> i64 {
        self.utc_end + i64::from(self.utoff)
    }
}

fn floor_div(a: i64, b: i64) -> i64 {
    a.div_euclid(b)
}

/// Days from 1970-01-01 of a proleptic Gregorian date (month 1 to 12).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = floor_div(y, 400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The proleptic Gregorian date of a day count from 1970-01-01.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = floor_div(z, 146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

fn year_of(seconds: i64) -> i64 {
    civil_from_days(floor_div(seconds, 86_400)).0
}

fn is_leap(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// The UTC seconds of a list of six fields: year, month, day, hour, minute, second.
///
/// A list with another length, a month outside 1 to 12, a day that the month does not have, or a
/// clock outside `00:00:00` to `23:59:59` gives `Error::ParseInvalidDate`. The year must be
/// between -100000 and 100000.
///
/// # References
///
/// - Method: `docs/methods/zone_period.md#epoch_from_fields` (algorithm).
/// - Source: Hinnant, Howard (2013), chrono-Compatible Low-Level Date Algorithms (days_from_civil and civil_from_days); see-also; locator missing; not read.
/// - Gap: uses the era method of days_from_civil; Hinnant's page was not read; no derivation written here
pub fn epoch_from_fields(fields: &[i64]) -> Result<i64> {
    let [y, mo, d, h, mi, s] = *fields else {
        return Err(Error::ParseInvalidDate);
    };
    if !(-100_000..=100_000).contains(&y) || !(1..=12).contains(&mo) {
        return Err(Error::ParseInvalidDate);
    }
    let month_days = match mo {
        2 if is_leap(y) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if !(1..=month_days).contains(&d)
        || !(0..24).contains(&h)
        || !(0..60).contains(&mi)
        || !(0..60).contains(&s)
    {
        return Err(Error::ParseInvalidDate);
    }
    Ok(days_from_civil(y, mo, d) * 86_400 + h * 3600 + mi * 60 + s)
}

/// Reads the text `YYYY-MM-DD HH:MM:SS` (four-digit year, no zone name) as seconds.
///
/// Another form gives `Error::ParseUnrecognized`; a date or clock that does not exist, or a year
/// before 0001 or after 9999, gives `Error::ParseInvalidDate`.
///
/// # References
///
/// - Method: `docs/methods/zone_period.md#parse_shown` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: text form set by the scenarios; no published source
pub fn parse_shown(text: &str) -> Result<i64> {
    let (date, clock) = text.split_once(' ').ok_or(Error::ParseUnrecognized)?;
    let mut fields = Vec::with_capacity(6);
    for part in date.split('-').chain(clock.split(':')) {
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) || part.len() > 6 {
            return Err(Error::ParseUnrecognized);
        }
        fields.push(part.parse::<i64>().map_err(|_| Error::ParseUnrecognized)?);
    }
    if fields.len() != 6 {
        return Err(Error::ParseUnrecognized);
    }
    if !(1..=9999).contains(&fields[0]) {
        return Err(Error::ParseInvalidDate);
    }
    epoch_from_fields(&fields)
}

/// The text `YYYY-MM-DD HH:MM:SS` of UTC seconds. The year has at least four digits.
///
/// # References
///
/// - Method: `docs/methods/zone_period.md#shown` (algorithm).
/// - Source: Hinnant, Howard (2013), chrono-Compatible Low-Level Date Algorithms (days_from_civil and civil_from_days); see-also; locator missing; not read.
/// - Gap: uses the era method of days_from_civil; Hinnant's page was not read; no derivation written here
pub fn shown(seconds: i64) -> String {
    let days = floor_div(seconds, 86_400);
    let rest = seconds - days * 86_400;
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

/// The numeric fields (year, month, day, hour, minute, second) of seconds.
///
/// # References
///
/// - Method: `docs/methods/zone_period.md#fields_of` (algorithm).
/// - Source: Hinnant, Howard (2013), chrono-Compatible Low-Level Date Algorithms (days_from_civil and civil_from_days); see-also; locator missing; not read.
/// - Gap: uses the era method of days_from_civil; Hinnant's page was not read; no derivation written here
pub fn fields_of(seconds: i64) -> [i64; 6] {
    let days = floor_div(seconds, 86_400);
    let rest = seconds - days * 86_400;
    let (y, m, d) = civil_from_days(days);
    [y, m, d, rest / 3600, rest % 3600 / 60, rest % 60]
}

/// An offset as `+HH:MM:SS`.
///
/// # References
///
/// - Method: `docs/methods/zone_period.md#offset_text` (definition).
/// - Sources: none needed; see the method section.
pub fn offset_text(utoff: i32) -> String {
    let sign = if utoff < 0 { '-' } else { '+' };
    let a = utoff.unsigned_abs();
    format!("{sign}{:02}:{:02}:{:02}", a / 3600, a % 3600 / 60, a % 60)
}

/// An offset as `+HHMM`, or `+HHMMSS` when it has seconds (the form of `%z`).
///
/// # References
///
/// - Method: `docs/methods/zone_period.md#offset_compact` (definition).
/// - Sources: none needed; see the method section.
pub fn offset_compact(utoff: i32) -> String {
    let sign = if utoff < 0 { '-' } else { '+' };
    let a = utoff.unsigned_abs();
    if a % 60 == 0 {
        format!("{sign}{:02}{:02}", a / 3600, a % 3600 / 60)
    } else {
        format!("{sign}{:02}{:02}{:02}", a / 3600, a % 3600 / 60, a % 60)
    }
}

// ---------------------------------------------------------------------------------------------
// The POSIX TZ rule text (footer)

#[derive(Clone, Copy, Debug)]
enum Day {
    /// `Jn`: day 1 to 365, February 29 is never counted.
    Julian(i64),
    /// `n`: day 0 to 365, February 29 is counted.
    Zero(i64),
    /// `Mm.w.d`: month, week (5 = last) and weekday (0 = Sunday).
    Month(i64, i64, i64),
    /// `Gm.d.w`: the first weekday `w` on or after day `d` of month `m` (own form).
    OnOrAfter(i64, i64, i64),
    /// `Lm.d.w`: the last weekday `w` on or before day `d` of month `m` (own form).
    OnOrBefore(i64, i64, i64),
}

#[derive(Clone, Copy, Debug)]
struct Rule {
    day: Day,
    time: i64,
}

#[derive(Debug)]
struct Footer {
    standard: ZoneType,
    daylight: Option<(ZoneType, Rule, Rule)>,
}

struct Cursor<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Cursor<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn eat(&mut self, b: u8) -> bool {
        if self.peek() == Some(b) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn name(&mut self) -> Option<String> {
        let start = self.at;
        if self.eat(b'<') {
            let from = self.at;
            while self.peek().is_some_and(|b| b != b'>') {
                self.at += 1;
            }
            let text = std::str::from_utf8(&self.bytes[from..self.at])
                .ok()?
                .to_owned();
            return self.eat(b'>').then_some(text);
        }
        while self.peek().is_some_and(|b| b.is_ascii_alphabetic()) {
            self.at += 1;
        }
        (self.at - start >= 3)
            .then(|| String::from_utf8_lossy(&self.bytes[start..self.at]).into_owned())
    }

    fn number(&mut self) -> Option<i64> {
        let start = self.at;
        let mut n: i64 = 0;
        while let Some(b) = self.peek().filter(u8::is_ascii_digit) {
            n = n.checked_mul(10)?.checked_add(i64::from(b - b'0'))?;
            self.at += 1;
        }
        (self.at > start).then_some(n)
    }

    /// `[+-]hh[:mm[:ss]]` as signed seconds.
    fn clock(&mut self) -> Option<i64> {
        let negative = if self.eat(b'-') {
            true
        } else {
            self.eat(b'+');
            false
        };
        let mut total = self.number()?.checked_mul(3600)?;
        if self.eat(b':') {
            total += self.number()?.checked_mul(60)?;
            if self.eat(b':') {
                total += self.number()?;
            }
        }
        Some(if negative { -total } else { total })
    }

    fn rule(&mut self) -> Option<Rule> {
        let own = if self.eat(b'G') {
            Some(true)
        } else if self.eat(b'L') {
            Some(false)
        } else {
            None
        };
        let day = if let Some(after) = own {
            let m = self.number()?;
            self.eat(b'.').then_some(())?;
            let d = self.number()?;
            self.eat(b'.').then_some(())?;
            let w = self.number()?;
            if !(1..=12).contains(&m) || !(1..=31).contains(&d) || !(0..=6).contains(&w) {
                return None;
            }
            if after {
                Day::OnOrAfter(m, d, w)
            } else {
                Day::OnOrBefore(m, d, w)
            }
        } else if self.eat(b'M') {
            let m = self.number()?;
            self.eat(b'.').then_some(())?;
            let w = self.number()?;
            self.eat(b'.').then_some(())?;
            let d = self.number()?;
            if !(1..=12).contains(&m) || !(1..=5).contains(&w) || !(0..=6).contains(&d) {
                return None;
            }
            Day::Month(m, w, d)
        } else if self.eat(b'J') {
            let n = self.number()?;
            if !(1..=365).contains(&n) {
                return None;
            }
            Day::Julian(n)
        } else {
            let n = self.number()?;
            if !(0..=365).contains(&n) {
                return None;
            }
            Day::Zero(n)
        };
        let time = if self.eat(b'/') { self.clock()? } else { 7200 };
        Some(Rule { day, time })
    }
}

fn parse_footer(text: &str) -> Option<Footer> {
    let mut c = Cursor {
        bytes: text.as_bytes(),
        at: 0,
    };
    let std_name = c.name()?;
    let std_off = i32::try_from(-c.clock()?).ok()?;
    let standard = ZoneType {
        utoff: std_off,
        is_dst: false,
        abbr: std_name,
    };
    if c.peek().is_none() {
        return Some(Footer {
            standard,
            daylight: None,
        });
    }
    let dst_name = c.name()?;
    let dst_off = if matches!(c.peek(), Some(b',') | None) {
        std_off.checked_add(3600)?
    } else {
        i32::try_from(-c.clock()?).ok()?
    };
    c.eat(b',').then_some(())?;
    let start = c.rule()?;
    c.eat(b',').then_some(())?;
    let end = c.rule()?;
    if c.peek().is_some() {
        return None;
    }
    let daylight = ZoneType {
        utoff: dst_off,
        is_dst: true,
        abbr: dst_name,
    };
    Some(Footer {
        standard,
        daylight: Some((daylight, start, end)),
    })
}

/// The local seconds (from 1970-01-01 00:00:00 local) at which a rule fires in a year.
fn rule_local(rule: Rule, year: i64) -> i64 {
    let jan1 = days_from_civil(year, 1, 1);
    let day = match rule.day {
        Day::Julian(n) => jan1 + n - 1 + i64::from(is_leap(year) && n >= 60),
        Day::Zero(n) => jan1 + n,
        Day::OnOrAfter(m, d, w) => {
            let from = days_from_civil(year, m, d);
            from + (w - (from + 4).rem_euclid(7)).rem_euclid(7)
        }
        Day::OnOrBefore(m, d, w) => {
            let from = days_from_civil(year, m, d);
            from - ((from + 4).rem_euclid(7) - w).rem_euclid(7)
        }
        Day::Month(m, w, d) => {
            let first = days_from_civil(year, m, 1);
            let next = if m == 12 {
                days_from_civil(year + 1, 1, 1)
            } else {
                days_from_civil(year, m + 1, 1)
            };
            let weekday = (first + 4).rem_euclid(7);
            let mut day = first + (d - weekday).rem_euclid(7) + (w - 1) * 7;
            while day >= next {
                day -= 7;
            }
            day
        }
    };
    day * 86_400 + rule.time
}

/// The changes that a footer makes in the years `from..=to`, in rising order.
fn footer_changes(footer: &Footer, from: i64, to: i64) -> Vec<(i64, ZoneType)> {
    let Some((daylight, start, end)) = &footer.daylight else {
        return Vec::new();
    };
    let mut list = Vec::new();
    for year in from..=to {
        let begin = rule_local(*start, year) - i64::from(footer.standard.utoff);
        let finish = rule_local(*end, year) - i64::from(daylight.utoff);
        list.push((begin, daylight.clone()));
        list.push((finish, footer.standard.clone()));
    }
    list.sort_by_key(|c| c.0);
    list
}

// ---------------------------------------------------------------------------------------------
// Period lists

fn period_of(start: i64, end: i64, t: &ZoneType) -> Period {
    Period {
        utc_start: start,
        utc_end: end,
        utoff: t.utoff,
        is_dst: t.is_dst,
        abbreviation: t.abbr.clone(),
    }
}

/// The periods of a zone that overlap the UTC seconds `lo..=hi` (both inclusive), in order.
fn periods_overlapping(zone: &ZoneData, lo: i64, hi: i64) -> Vec<Period> {
    let footer = zone.footer.as_deref().and_then(parse_footer);
    let open_end = footer.as_ref().is_some_and(|f| f.daylight.is_some());
    let mut changes: Vec<(i64, ZoneType)> = zone
        .changes
        .iter()
        .filter(|&&(t, _)| t > FIRST_START)
        .map(|&(t, i)| (t, zone.types[i].clone()))
        .collect();
    if let Some(f) = footer.as_ref().filter(|_| open_end) {
        let last = zone.changes.last().map(|c| c.0);
        let mut from = year_of(lo.max(FIRST_START)) - 1;
        if let Some(t) = last {
            from = from.max(year_of(t));
        }
        let to = year_of(hi.max(FIRST_START)) + 1;
        for change in footer_changes(f, from, to) {
            if last.is_none_or(|t| change.0 > t) {
                changes.push(change);
            }
        }
    }
    let mut current = zone.type_at(FIRST_START);
    let mut start = FIRST_START;
    let mut out = Vec::new();
    for (t, ty) in &changes {
        if *t > start {
            if *t > lo && start <= hi {
                out.push(period_of(start, *t - 1, current));
            }
            start = *t;
        }
        current = ty;
    }
    if !open_end && start <= LAST_END && LAST_END >= lo && start <= hi {
        out.push(period_of(start, LAST_END, current));
    }
    out
}

fn year_check(year: i64) -> Result<()> {
    if (1..=MAX_YEAR).contains(&year) {
        Ok(())
    } else {
        Err(Error::DatesOutOfRange)
    }
}

fn year_start(year: i64) -> i64 {
    days_from_civil(year, 1, 1) * 86_400
}

/// The period that holds one UTC instant (seconds from 1970-01-01 00:00:00 UTC).
///
/// An instant before `0001-01-02 00:00:00` or after `9999-12-31 00:00:00` has no period
/// (`Ok(None)`). An unknown zone gives `Error::ParseUnknownZone`.
///
/// # References
///
/// - Method: `docs/methods/zone_period.md#period_at_utc` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: period lookup rules (skipped and repeated times) set by the scenarios; the zone data come from IANA, whose documentation was not read for this entry
pub fn period_at_utc(zone: &str, utc: i64) -> Result<Option<Period>> {
    let data = load_zone(zone)?;
    if !(FIRST_START..=LAST_END).contains(&utc) {
        return Ok(None);
    }
    Ok(periods_overlapping(&data, utc, utc).into_iter().next())
}

/// The period that holds one wall-clock time (local seconds counted as if they were UTC).
///
/// A time that the zone skips has no period (`Ok(None)`). A time that the zone shows twice has
/// two periods: the first one with a daylight flag equal to `prefer_dst` is returned, and when
/// no period has that flag, the later one. An unknown zone gives `Error::ParseUnknownZone`.
///
/// # References
///
/// - Method: `docs/methods/zone_period.md#period_at_wall` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: period lookup rules (skipped and repeated times) set by the scenarios; the zone data come from IANA, whose documentation was not read for this entry
pub fn period_at_wall(zone: &str, wall: i64, prefer_dst: bool) -> Result<Option<Period>> {
    let data = crate::zone::data::load_zone_shared(zone)?;
    let window = 2 * 86_400;
    let found: Vec<Period> = periods_overlapping(&data, wall - window, wall + window)
        .into_iter()
        .filter(|p| p.wall_start() <= wall && wall <= p.wall_end())
        .collect();
    let chosen = found
        .iter()
        .find(|p| p.is_dst == prefer_dst)
        .or_else(|| found.last());
    Ok(chosen.cloned())
}

/// The periods that start in the UTC years `start_year..=end_year`. Without a start year the
/// list starts with the first period. A start year after the end year gives an empty list.
///
/// A year outside `1..=MAX_YEAR` gives `Error::DatesOutOfRange`.
///
/// # References
///
/// - Method: `docs/methods/zone_period.md#periods_beginning` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: period lookup rules (skipped and repeated times) set by the scenarios; the zone data come from IANA, whose documentation was not read for this entry
pub fn periods_beginning(
    zone: &str,
    start_year: Option<i64>,
    end_year: i64,
) -> Result<Vec<Period>> {
    let data = load_zone(zone)?;
    year_check(end_year)?;
    if let Some(y) = start_year {
        year_check(y)?;
        if y > end_year {
            return Ok(Vec::new());
        }
    }
    let lo = start_year.map_or(FIRST_START, year_start);
    let hi = year_start(end_year + 1) - 1;
    let mut list = periods_overlapping(&data, lo, hi);
    list.retain(|p| p.utc_start >= lo && p.utc_start <= hi);
    Ok(list)
}

/// The periods that overlap the UTC year, including the one that began before it.
///
/// A year outside `1..=MAX_YEAR` gives `Error::DatesOutOfRange`.
///
/// # References
///
/// - Method: `docs/methods/zone_period.md#periods_intersecting` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: period lookup rules (skipped and repeated times) set by the scenarios; the zone data come from IANA, whose documentation was not read for this entry
pub fn periods_intersecting(zone: &str, year: i64) -> Result<Vec<Period>> {
    let data = load_zone(zone)?;
    year_check(year)?;
    Ok(periods_overlapping(
        &data,
        year_start(year),
        year_start(year + 1) - 1,
    ))
}

/// The periods of a loaded zone that show one wall-clock time (local seconds counted as if they
/// were UTC): none for a skipped time, two for a repeated time.
///
/// # References
///
/// - Method: `docs/methods/zone_period.md#periods_at_wall_in` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: period lookup rules (skipped and repeated times) set by the scenarios; the zone data come from IANA, whose documentation was not read for this entry
pub fn periods_at_wall_in(data: &ZoneData, wall: i64) -> Vec<Period> {
    let window = 2 * 86_400;
    periods_overlapping(data, wall - window, wall + window)
        .into_iter()
        .filter(|p| p.wall_start() <= wall && wall <= p.wall_end())
        .collect()
}

//! Recurring dates and their frequencies.
//!
//! A frequency has seven slots: year, month, week, day, hour, minute and second. The text form
//! is `A:B:C:D:E:F:G`. A `*` splits the slots. The slots before it are an interval (a count of
//! units); the slots after it select fields inside each period of that interval. A text that
//! starts with `*` has no interval: all seven slots select fields of a fixed date.
//!
//! Decisions where the scenarios are silent: a text is rejected when it is not covered by a
//! scenario form (a `*` with an interval of zero, a `*` after the last slot, a negative interval,
//! a list that mixes `0` with other numbers in the year, month, week or day slot, a mixed-sign
//! range outside the day slot). Every input gives a typed error, never a panic.

use crate::calendar;
use crate::error::{Error, Result};
use crate::language::WordTable;
use crate::settings::RepeatRange;
use crate::week::WeekRules;
use crate::zone::period::{period_at_utc, period_at_wall};

/// A date and time: year, month, day, hour, minute, second.
pub type Civil = [i64; 6];

const SCAN_LIMIT: i64 = 20_000;
const ENUMERATE_LIMIT: i64 = 2_000_000;

/// The settings that a recurrence reads.
#[derive(Clone, Debug)]
pub struct Env {
    /// Week rules (first weekday and week one).
    pub rules: WeekRules,
    /// The fixed "now".
    pub now: Civil,
    /// The default range of a recurrence.
    pub range: RepeatRange,
    /// The zone of the local times, if any.
    pub zone: Option<String>,
    /// The working days, Monday first.
    pub work_week: [bool; 7],
    /// The setting `tomorrow first`: of two equally near working days, the later one wins.
    pub tomorrow_first: bool,
    /// The holidays: a day with a holiday is no working day.
    pub holidays: Option<std::rc::Rc<crate::business::Calendar>>,
    /// The most empty intervals in a row that a search may pass; below zero, no search starts.
    pub search_limit: i64,
}

impl Env {
    /// The work week Monday to Friday.
    pub const MONDAY_TO_FRIDAY: [bool; 7] = [true, true, true, true, true, false, false];

    /// For a local time that the zone skips: the seconds to add to reach the first valid
    /// time. `None` when there is no zone or the time exists.
    /// The seconds of a local time on the clock of the zone, counted as elapsed time. Without
    /// a zone, or for a time that the zone skips, the local reading serves.
    fn elapsed_of(&self, c: &Civil) -> Option<i64> {
        use crate::zone::period::period_at_wall;
        let wall = seconds_of(c)?;
        let Some(zone) = self.zone.as_deref() else {
            return Some(wall);
        };
        let wall = wall + self.gap_shift(c).unwrap_or(0);
        Some(match period_at_wall(zone, wall, true) {
            Ok(Some(period)) => wall - i64::from(period.utoff),
            _ => wall,
        })
    }

    /// The local reading of elapsed seconds: the inverse of [`Env::elapsed_of`].
    fn wall_of_elapsed(&self, elapsed: i64) -> Option<i64> {
        use crate::zone::period::period_at_utc;
        let Some(zone) = self.zone.as_deref() else {
            return Some(elapsed);
        };
        Some(match period_at_utc(zone, elapsed) {
            Ok(Some(period)) => elapsed + i64::from(period.utoff),
            _ => elapsed,
        })
    }

    fn gap_shift(&self, c: &Civil) -> Option<i64> {
        use crate::zone::period::period_at_wall;
        let zone = self.zone.as_deref()?;
        let wall = seconds_of(c)?;
        if period_at_wall(zone, wall, false).ok()?.is_some() {
            return None;
        }
        let before = period_at_wall(zone, wall - 86_400, false).ok()??;
        let after = period_at_wall(zone, wall + 86_400, false).ok()??;
        Some(i64::from(after.utoff) - i64::from(before.utoff))
    }
}

/// What the limits of a listing bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Limits {
    /// The events after the modifiers moved them.
    Moved,
    /// Whole periods, before the modifiers; no modifier is set.
    Periods,
    /// The events before the modifiers move them.
    Events,
}

/// Which day wins when two working days are equally near.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tie {
    /// The setting `tomorrow first`.
    Setting,
    /// The later day.
    Later,
    /// The earlier day.
    Earlier,
}

/// A modifier of a recurrence: a filter or a move of each event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Modifier {
    /// `ibd`: a working day.
    Business,
    /// `nbd`: not a working day.
    NonBusiness,
    /// `iw1` to `iw7`: Monday to Sunday.
    Weekday(i64),
    /// `nw1` to `nw7`: any day but this weekday.
    NotWeekday(i64),
    /// `pd1` to `pd7`: the weekday before the event.
    PreviousDay(i64),
    /// `pt1` to `pt7`: the weekday before the event, or the event.
    PreviousOrThis(i64),
    /// `nd1` to `nd7`: the weekday after the event.
    NextDay(i64),
    /// `nt1` to `nt7`: the weekday after the event, or the event.
    NextOrThis(i64),
    /// `wd1` to `wd7`: the weekday in the week of the event.
    WeekDay(i64),
    /// `fdN`: N days forward.
    Forward(i64),
    /// `bdN`: N days back.
    Backward(i64),
    /// `fwN`: N working days forward.
    ForwardWork(i64),
    /// `bwN`: N working days back.
    BackwardWork(i64),
    /// `cwd`, `cwn`, `cwp`: the closest other working day.
    Closest(Tie),
    /// `dwd`: the closest working day, the event itself when it works.
    NearestWork,
    /// `nwd`: the event or the next working day.
    NextWork,
    /// `pwd`: the event or the previous working day.
    PreviousWork,
    /// `easter`: Easter Sunday of the year of the event.
    Easter,
}

const MAX_DAYS: i64 = 1_000_000;
const MAX_WORK_DAYS: i64 = 100_000;
const WORK_SEARCH: i64 = 4_000;

impl Modifier {
    fn parse(token: &str) -> Result<Self> {
        let unknown = Error::ModifiersUnknownModifier;
        match token {
            "ibd" => return Ok(Self::Business),
            "nbd" => return Ok(Self::NonBusiness),
            "cwd" => return Ok(Self::Closest(Tie::Setting)),
            "cwn" => return Ok(Self::Closest(Tie::Later)),
            "cwp" => return Ok(Self::Closest(Tie::Earlier)),
            "dwd" => return Ok(Self::NearestWork),
            "nwd" => return Ok(Self::NextWork),
            "pwd" => return Ok(Self::PreviousWork),
            "easter" => return Ok(Self::Easter),
            _ => {}
        }
        let (name, digits) = token.split_at_checked(2).ok_or(unknown)?;
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return Err(unknown);
        }
        let n: i64 = digits.parse().map_err(|_| unknown)?;
        let weekday = (1..=7).contains(&n);
        match name {
            "iw" if weekday => Ok(Self::Weekday(n)),
            "nw" if weekday => Ok(Self::NotWeekday(n)),
            "pd" if weekday => Ok(Self::PreviousDay(n)),
            "pt" if weekday => Ok(Self::PreviousOrThis(n)),
            "nd" if weekday => Ok(Self::NextDay(n)),
            "nt" if weekday => Ok(Self::NextOrThis(n)),
            "wd" if weekday => Ok(Self::WeekDay(n)),
            "fd" if n <= MAX_DAYS => Ok(Self::Forward(n)),
            "bd" if n <= MAX_DAYS => Ok(Self::Backward(n)),
            "fw" if n <= MAX_WORK_DAYS => Ok(Self::ForwardWork(n)),
            "bw" if n <= MAX_WORK_DAYS => Ok(Self::BackwardWork(n)),
            _ => Err(unknown),
        }
    }

    fn text(self) -> String {
        match self {
            Self::Business => "ibd".to_owned(),
            Self::NonBusiness => "nbd".to_owned(),
            Self::Weekday(d) => format!("iw{d}"),
            Self::NotWeekday(d) => format!("nw{d}"),
            Self::PreviousDay(d) => format!("pd{d}"),
            Self::PreviousOrThis(d) => format!("pt{d}"),
            Self::NextDay(d) => format!("nd{d}"),
            Self::NextOrThis(d) => format!("nt{d}"),
            Self::WeekDay(d) => format!("wd{d}"),
            Self::Forward(n) => format!("fd{n}"),
            Self::Backward(n) => format!("bd{n}"),
            Self::ForwardWork(n) => format!("fw{n}"),
            Self::BackwardWork(n) => format!("bw{n}"),
            Self::Closest(Tie::Setting) => "cwd".to_owned(),
            Self::Closest(Tie::Later) => "cwn".to_owned(),
            Self::Closest(Tie::Earlier) => "cwp".to_owned(),
            Self::NearestWork => "dwd".to_owned(),
            Self::NextWork => "nwd".to_owned(),
            Self::PreviousWork => "pwd".to_owned(),
            Self::Easter => "easter".to_owned(),
        }
    }

    /// Whether a list of modifiers can never give an event: a move that always ends on one
    /// weekday, followed by a filter that refuses that weekday.
    fn contradict(list: &[Modifier]) -> bool {
        let mut known: Option<i64> = None;
        for m in list {
            match *m {
                Self::PreviousDay(d)
                | Self::PreviousOrThis(d)
                | Self::NextDay(d)
                | Self::NextOrThis(d)
                | Self::WeekDay(d) => known = Some(d),
                Self::Easter => known = Some(7),
                Self::Weekday(d) if known.is_some_and(|k| k != d) => return true,
                Self::NotWeekday(d) if known == Some(d) => return true,
                Self::Forward(n)
                | Self::Backward(n)
                | Self::ForwardWork(n)
                | Self::BackwardWork(n)
                    if n != 0 =>
                {
                    known = None
                }
                Self::Closest(_) | Self::NearestWork | Self::NextWork | Self::PreviousWork => {
                    known = None;
                }
                _ => {}
            }
        }
        false
    }

    /// An upper bound, in days, of how far this modifier moves an event.
    fn reach(self) -> i64 {
        match self {
            Self::Business | Self::NonBusiness | Self::Weekday(_) | Self::NotWeekday(_) => 0,
            Self::PreviousDay(_)
            | Self::PreviousOrThis(_)
            | Self::NextDay(_)
            | Self::NextOrThis(_)
            | Self::WeekDay(_) => 7,
            Self::Forward(n) | Self::Backward(n) => n,
            Self::ForwardWork(n) | Self::BackwardWork(n) => n.saturating_mul(7).saturating_add(60),
            Self::Closest(_) | Self::NearestWork | Self::NextWork | Self::PreviousWork => 60,
            Self::Easter => 400,
        }
    }

    /// The event after this modifier, or `None` when the modifier refuses it.
    fn apply(self, c: &Civil, env: &Env) -> Option<Civil> {
        let day = day_of(c)?;
        let weekday = weekday_of_day(day);
        let at = |d: i64| civil_of_day(d, c[3], c[4], c[5]);
        let working_here = working(day, env);
        match self {
            Self::Business => working_here.then_some(*c),
            Self::NonBusiness => (!working_here).then_some(*c),
            Self::Weekday(d) => (weekday == d).then_some(*c),
            Self::NotWeekday(d) => (weekday != d).then_some(*c),
            Self::PreviousDay(n) => {
                let back = (weekday - n).rem_euclid(7);
                at(day - if back == 0 { 7 } else { back })
            }
            Self::PreviousOrThis(n) => at(day - (weekday - n).rem_euclid(7)),
            Self::NextDay(n) => {
                let ahead = (n - weekday).rem_euclid(7);
                at(day + if ahead == 0 { 7 } else { ahead })
            }
            Self::NextOrThis(n) => at(day + (n - weekday).rem_euclid(7)),
            Self::WeekDay(n) => {
                let start = week_start(day, env);
                at(start + (n - weekday_of_day(start)).rem_euclid(7))
            }
            Self::Forward(n) => at(day.checked_add(n)?),
            Self::Backward(n) => at(day.checked_sub(n)?),
            Self::ForwardWork(n) => {
                let mut d = if working_here {
                    day
                } else {
                    working_from(day, 1, env)?
                };
                for _ in 0..n {
                    d = working_from(d, 1, env)?;
                }
                at(d)
            }
            Self::BackwardWork(n) => {
                let mut d = day;
                for _ in 0..n {
                    d = working_from(d, -1, env)?;
                }
                at(d)
            }
            Self::Closest(tie) => at(closest(day, tie, env)?),
            Self::NearestWork => at(if working_here {
                day
            } else {
                closest(day, Tie::Setting, env)?
            }),
            Self::NextWork => at(if working_here {
                day
            } else {
                working_from(day, 1, env)?
            }),
            Self::PreviousWork => at(if working_here {
                day
            } else {
                working_from(day, -1, env)?
            }),
            Self::Easter => {
                let (month, date) = easter_month_day(c[0])?;
                Some([c[0], month, date, c[3], c[4], c[5]])
            }
        }
    }
}

/// Applies one named modifier (`nwd`, `pwd`, `easter`, `fdN`, `pdN` and the others of the
/// recurrence notation) to an event. The outer `None` means that the name is no modifier; the
/// inner `None` means that the modifier refuses the event.
#[must_use]
pub(crate) fn apply_modifier(name: &str, event: &Civil, env: &Env) -> Option<Option<Civil>> {
    let modifier = Modifier::parse(name).ok()?;
    Some(modifier.apply(event, env))
}

/// Whether a day number is a working day: a day of the work week that is no holiday.
fn working(day: i64, env: &Env) -> bool {
    let works = usize::try_from(weekday_of_day(day) - 1)
        .ok()
        .and_then(|i| env.work_week.get(i).copied())
        .unwrap_or(false);
    if !works {
        return false;
    }
    let Some(calendar) = &env.holidays else {
        return true;
    };
    match calendar::date_of_day_number(day) {
        Ok((y, m, d)) => calendar.labels_on([y, m, d]).is_empty(),
        Err(_) => false,
    }
}

/// The first working day after (`dir` 1) or before (`dir` -1) a day, searching a limited span.
fn working_from(day: i64, dir: i64, env: &Env) -> Option<i64> {
    (1..=WORK_SEARCH)
        .map(|k| day + dir * k)
        .find(|d| working(*d, env))
}

/// The closest working day that is not the day itself.
fn closest(day: i64, tie: Tie, env: &Env) -> Option<i64> {
    for k in 1..=WORK_SEARCH {
        let (before, after) = (working(day - k, env), working(day + k, env));
        let later = match tie {
            Tie::Setting => env.tomorrow_first,
            Tie::Later => true,
            Tie::Earlier => false,
        };
        match (before, after) {
            (true, true) => return Some(if later { day + k } else { day - k }),
            (true, false) => return Some(day - k),
            (false, true) => return Some(day + k),
            (false, false) => {}
        }
    }
    None
}

/// Easter Sunday of a year of the Gregorian calendar (the anonymous Gregorian algorithm of
/// Meeus, Jones and Butcher), as month and day. `None` for a year below 1.
fn easter_month_day(year: i64) -> Option<(i64, i64)> {
    if year < 1 {
        return None;
    }
    let (a, b, c) = (year % 19, year / 100, year % 100);
    let (d, e) = (b / 4, b % 4);
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let (i, k) = (c / 4, c % 4);
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = (h + l - 7 * m + 114) % 31 + 1;
    Some((month, day))
}

/// Applies the modifiers in order. `None` when one of them refuses the event.
fn modified(modifiers: &[Modifier], c: &Civil, env: &Env) -> Option<Civil> {
    modifiers
        .iter()
        .try_fold(*c, |event, m| m.apply(&event, env))
        // A moved event on a time that the zone skips is no event.
        .filter(|moved| moved == c || env.gap_shift(moved).is_none())
}

fn shifted(c: Civil, seconds: i64) -> Option<Civil> {
    civil_of_seconds(seconds_of(&c)?.checked_add(seconds)?)
}

// ---------------------------------------------------------------- small helpers

fn day_of(c: &Civil) -> Option<i64> {
    calendar::day_number(c[0], c[1], c[2]).ok()
}

fn civil_of_day(day: i64, h: i64, mi: i64, s: i64) -> Option<Civil> {
    let (y, m, d) = calendar::date_of_day_number(day).ok()?;
    if (1..=9999).contains(&y) {
        Some([y, m, d, h, mi, s])
    } else {
        None
    }
}

fn seconds_of(c: &Civil) -> Option<i64> {
    calendar::epoch_seconds(c[0], c[1], c[2], c[3], c[4], c[5]).ok()
}

fn civil_of_seconds(s: i64) -> Option<Civil> {
    calendar::civil_from_epoch(s).ok()
}

/// Weekday of a day number: 1 Monday to 7 Sunday. Day 1 (0001-01-01) is a Monday.
fn weekday_of_day(day: i64) -> i64 {
    (day - 1).rem_euclid(7) + 1
}

fn month_length(year: i64, month: i64) -> i64 {
    calendar::days_in_month(year, month).map_or(31, i64::from)
}

fn ceil_div(a: i64, b: i64) -> i64 {
    -((-a).div_euclid(b))
}

/// The shown form `YYYY-MM-DD HH:MM:SS`.
///
/// # References
///
/// - Method: `docs/methods/recurrence.md#shown` (definition).
/// - Sources: none needed; see the method section.
pub fn shown(c: &Civil) -> String {
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        c[0], c[1], c[2], c[3], c[4], c[5]
    )
}

// ---------------------------------------------------------------- selectors

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Value(i64),
    Span(i64, i64),
}

/// A list of numbers and ranges for one slot.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Sel(Vec<Item>);

fn read_int(text: &str) -> Option<i64> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    if digits.is_empty() || digits.len() > 9 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

fn order_key(item: &Item) -> (i64, i64) {
    match *item {
        Item::Value(0) => (0, 0),
        Item::Value(v) if v > 0 => (1, v),
        Item::Value(v) => (2, v),
        Item::Span(a, _) => (3, a),
    }
}

impl Sel {
    fn zero() -> Sel {
        Sel(vec![Item::Value(0)])
    }

    fn is_zero(&self) -> bool {
        self.0 == [Item::Value(0)]
    }

    fn has_span(&self) -> bool {
        self.0.iter().any(|i| matches!(i, Item::Span(..)))
    }

    fn values(&self) -> Vec<i64> {
        self.0
            .iter()
            .filter_map(|i| match i {
                Item::Value(v) => Some(*v),
                Item::Span(..) => None,
            })
            .collect()
    }

    fn text(&self) -> String {
        let parts: Vec<String> = self
            .0
            .iter()
            .map(|i| match i {
                Item::Value(v) => v.to_string(),
                Item::Span(a, b) => format!("{a}-{b}"),
            })
            .collect();
        parts.join(",")
    }

    fn parse(text: &str, slot: usize) -> Result<Sel> {
        let signed = slot == 2 || slot == 3;
        if text.is_empty() {
            return Ok(Sel::zero());
        }
        let bad = Error::ParseInvalidFrequency;
        let mut items = Vec::new();
        for part in text.split(',') {
            if let Some(v) = read_int(part) {
                if v < 0 && !signed {
                    return Err(bad);
                }
                items.push(Item::Value(v));
                continue;
            }
            let cut = part
                .char_indices()
                .skip(1)
                .find(|(_, c)| *c == '-')
                .map(|(i, _)| i)
                .ok_or(bad)?;
            let a = read_int(&part[..cut]).ok_or(bad)?;
            let b = read_int(&part[cut + 1..]).ok_or(bad)?;
            if !signed && (a < 0 || b < 0) {
                return Err(bad);
            }
            if slot == 0 && ((a == 0 && b > 0) || (b == 0 && a > 0)) {
                // A year range that starts or ends at zero: the listing reports it.
                items.push(Item::Span(a, b));
                continue;
            }
            if slot >= 4 && a >= 0 && b >= 0 {
                // Hours, minutes and seconds start at zero. A reversed range is kept as a
                // span that the listing reports.
                if a > b {
                    items.push(Item::Span(a, b));
                } else {
                    items.extend((a..=b).map(Item::Value));
                }
                continue;
            }
            if a == 0 || b == 0 {
                return Err(bad);
            }
            if (a > 0) == (b > 0) {
                if a > b || b - a > 10_000 {
                    return Err(bad);
                }
                items.extend((a..=b).map(Item::Value));
            } else {
                // From the start to the end counted from the other end, or the reverse.
                items.push(Item::Span(a, b));
            }
        }
        items.sort_by_key(order_key);
        Ok(Sel(items))
    }

    /// Every number and range end is between `low` and `high`.
    fn within(&self, low: i64, high: i64) -> bool {
        self.0.iter().all(|i| match *i {
            Item::Value(v) => (low..=high).contains(&v),
            Item::Span(a, b) => (low..=high).contains(&a) && (low..=high).contains(&b),
        })
    }

    fn zero_alone(&self) -> bool {
        !self.0.contains(&Item::Value(0)) || self.0.len() == 1
    }
}

// ---------------------------------------------------------------- frequency

/// The interval and the fixed fields of a frequency.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frequency {
    interval: [i64; 7],
    sel: [Sel; 7],
    /// The first slot that selects a field: 0 for a fixed date, 7 for a pure interval.
    first_fixed: usize,
}

fn interval_number(text: &str) -> Result<i64> {
    if text.is_empty() {
        return Ok(0);
    }
    if text.len() > 9 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::ParseInvalidFrequency);
    }
    text.parse().map_err(|_| Error::ParseInvalidFrequency)
}

impl Frequency {
    /// Reads the numeric form.
    ///
    /// # Errors
    /// [`Error::ParseInvalidFrequency`] for a text that is not a frequency.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#frequency-parse` (definition).
    /// - Sources: none needed; see the method section.
    pub fn parse(text: &str) -> Result<Frequency> {
        let bad = Error::ParseInvalidFrequency;
        let stars = text.matches('*').count();
        let slots: Vec<String>;
        let mut first_fixed;
        if stars == 0 {
            let tokens: Vec<&str> = text.split(':').collect();
            if tokens.len() != 7 {
                return Err(bad);
            }
            slots = tokens.iter().map(|t| (*t).to_owned()).collect();
            first_fixed = 7;
        } else if stars > 1 {
            return Err(bad);
        } else if let Some(rest) = text.strip_prefix('*') {
            let tokens: Vec<&str> = rest.split(':').collect();
            if tokens.len() != 7 {
                return Err(bad);
            }
            slots = tokens.iter().map(|t| (*t).to_owned()).collect();
            first_fixed = 0;
        } else {
            let tokens: Vec<&str> = text.split(':').collect();
            if tokens.len() != 6 {
                return Err(bad);
            }
            let at = tokens.iter().position(|t| t.contains('*')).ok_or(bad)?;
            let (left, right) = tokens[at].split_once('*').ok_or(bad)?;
            let mut all: Vec<String> = tokens[..at].iter().map(|t| (*t).to_owned()).collect();
            all.push(left.to_owned());
            all.push(right.to_owned());
            all.extend(tokens[at + 1..].iter().map(|t| (*t).to_owned()));
            slots = all;
            first_fixed = at + 1;
        }
        let mut interval = [0_i64; 7];
        for (i, slot) in slots.iter().enumerate().take(first_fixed) {
            interval[i] = interval_number(slot)?;
        }
        if first_fixed == 7 {
            if interval.iter().all(|v| *v == 0) {
                interval[6] = 1;
            }
        } else if first_fixed > 0 {
            // An interval of zeros means one step of the unit before the star.
            match interval.iter().rposition(|v| *v != 0) {
                Some(last) => first_fixed = last + 1,
                None if first_fixed > 1 => interval[first_fixed - 1] = 1,
                None => return Err(bad),
            }
        }
        let mut sel: [Sel; 7] = std::array::from_fn(|_| Sel::zero());
        for (i, slot) in slots.iter().enumerate().skip(first_fixed) {
            sel[i] = Sel::parse(slot, i)?;
        }
        let frequency = Frequency {
            interval,
            sel,
            first_fixed,
        };
        frequency.check()?;
        Ok(frequency)
    }

    fn check(&self) -> Result<()> {
        let bad = Error::ParseInvalidFrequency;
        let f = self.first_fixed;
        let sel = &self.sel;
        if f == 7 {
            return Ok(());
        }
        if f == 0 && !sel[0].within(0, 9999) {
            return Err(bad);
        }
        for s in sel.iter().take(4).skip(f) {
            if !s.zero_alone() {
                return Err(bad);
            }
        }
        if f <= 1 && !sel[1].within(0, 12) {
            return Err(bad);
        }
        let in_month = f == 2 || (f <= 1 && !sel[1].is_zero());
        if f <= 2 {
            let max_week = if in_month { 5 } else { 53 };
            if (sel[2].has_span() && !in_month) || !sel[2].within(-max_week, max_week) {
                return Err(bad);
            }
            if sel[2].is_zero() {
                let max_day = if in_month { 31 } else { 366 };
                if !sel[3].within(-max_day, max_day) {
                    return Err(bad);
                }
            } else if sel[3].has_span() || !sel[3].within(0, 7) {
                return Err(bad);
            }
        } else if f == 3 && (sel[3].has_span() || !sel[3].within(0, 7)) {
            return Err(bad);
        }
        if f <= 4 && !sel[4].within(0, 23) {
            return Err(bad);
        }
        if f <= 5 && !sel[5].within(0, 59) {
            return Err(bad);
        }
        if f <= 6 && !sel[6].within(0, 59) {
            return Err(bad);
        }
        Ok(())
    }

    /// The normalised text.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#frequency-text` (definition).
    /// - Sources: none needed; see the method section.
    pub fn text(&self) -> String {
        let join = |from: usize, to: usize, sel: bool| -> String {
            let parts: Vec<String> = (from..to)
                .map(|i| {
                    if sel {
                        self.sel[i].text()
                    } else {
                        self.interval[i].to_string()
                    }
                })
                .collect();
            parts.join(":")
        };
        match self.first_fixed {
            7 => join(0, 7, false),
            0 => format!("*{}", join(0, 7, true)),
            f => format!("{}*{}", join(0, f, false), join(f, 7, true)),
        }
    }

    /// Whether the frequency is a fixed date (no interval).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#frequency-is_fixed_date` (definition).
    /// - Sources: none needed; see the method section.
    pub fn is_fixed_date(&self) -> bool {
        self.first_fixed == 0
    }

    fn level(&self) -> Option<usize> {
        (1..=6)
            .contains(&self.first_fixed)
            .then(|| self.first_fixed - 1)
    }

    fn step(&self, level: usize) -> i64 {
        self.interval[level] * if level == 2 { 7 } else { 1 }
    }

    // ------------------------------------------------------------ period contents

    fn times(&self, hour: Option<i64>, minute: Option<i64>) -> Vec<(i64, i64, i64)> {
        let hours = hour.map_or_else(|| self.sel[4].values(), |h| vec![h]);
        let minutes = minute.map_or_else(|| self.sel[5].values(), |m| vec![m]);
        let seconds = self.sel[6].values();
        let mut out = Vec::new();
        for h in &hours {
            for m in &minutes {
                for s in &seconds {
                    out.push((*h, *m, *s));
                }
            }
        }
        out
    }

    fn unit_value(&self, level: usize, c: &Civil, env: &Env) -> Option<i64> {
        Some(match level {
            0 => c[0],
            1 => c[0] * 12 + c[1] - 1,
            2 => week_start(day_of(c)?, env),
            3 => day_of(c)?,
            4 => env.elapsed_of(c)?.div_euclid(3600),
            _ => env.elapsed_of(c)?.div_euclid(60),
        })
    }

    /// The events of one period. A local time that the zone skips has no event.
    fn events_of_unit(&self, level: usize, unit: i64, env: &Env) -> Vec<Option<Civil>> {
        let mut events = self.events_of_unit_raw(level, unit, env);
        for event in &mut events {
            if event.is_some_and(|c| env.gap_shift(&c).is_some()) {
                *event = None;
            }
        }
        events
    }

    fn events_of_unit_raw(&self, level: usize, unit: i64, env: &Env) -> Vec<Option<Civil>> {
        let mut out = Vec::new();
        let dates: Vec<Option<i64>> = match level {
            0 => self.year_days(unit, env),
            1 => {
                let year = unit.div_euclid(12);
                let month = unit.rem_euclid(12) + 1;
                self.month_days(year, month, env)
            }
            2 => {
                let mut offsets: Vec<i64> = self.sel[3]
                    .values()
                    .iter()
                    .map(|d| {
                        if *d == 0 {
                            0
                        } else {
                            (d - i64::from(env.rules.first_weekday())).rem_euclid(7)
                        }
                    })
                    .collect();
                offsets.sort_unstable();
                offsets.iter().map(|o| Some(unit + o)).collect()
            }
            3 => vec![Some(unit)],
            _ => Vec::new(),
        };
        if level <= 3 {
            let times = self.times(None, None);
            for day in dates {
                for (h, m, s) in &times {
                    out.push(day.and_then(|d| civil_of_day(d, *h, *m, *s)));
                }
            }
            return out;
        }
        let Some(start) = unit
            .checked_mul(if level == 4 { 3600 } else { 60 })
            .and_then(|elapsed| env.wall_of_elapsed(elapsed))
            .and_then(civil_of_seconds)
        else {
            return out;
        };
        let Some(day) = day_of(&start) else {
            return out;
        };
        let times = if level == 4 {
            self.times(Some(start[3]), None)
        } else {
            self.times(Some(start[3]), Some(start[4]))
        };
        for (h, m, s) in times {
            out.push(civil_of_day(day, h, m, s));
        }
        out
    }

    fn year_days(&self, year: i64, env: &Env) -> Vec<Option<i64>> {
        let mut out = Vec::new();
        let months: Vec<i64> = self.sel[1]
            .values()
            .into_iter()
            .filter(|m| *m != 0)
            .collect();
        if !months.is_empty() {
            for m in months {
                out.extend(self.month_days(year, m, env));
            }
            return out;
        }
        let Some(first) = calendar::day_number(year, 1, 1).ok() else {
            return out;
        };
        let length = i64::from(calendar::days_in_year(year));
        let (week, day) = (&self.sel[2], &self.sel[3]);
        if week.is_zero() {
            return day_items(day, length)
                .into_iter()
                .map(|d| d.map(|d| first + d - 1))
                .collect();
        }
        let weeks = env.rules.weeks_in_year(year).unwrap_or(52);
        let year_start = env.rules.week_year_start_number(year).unwrap_or(first);
        for w in week.values() {
            for d in day.values() {
                if d == 0 {
                    let n = if w > 0 { w } else { weeks + w + 1 };
                    out.push((1..=weeks).contains(&n).then(|| year_start + (n - 1) * 7));
                } else {
                    out.push(nth_in_range(first, first + length - 1, d, w));
                }
            }
        }
        out
    }

    fn month_days(&self, year: i64, month: i64, env: &Env) -> Vec<Option<i64>> {
        let mut out = Vec::new();
        let Some(first) = calendar::day_number(year, month, 1).ok() else {
            return out;
        };
        let length = month_length(year, month);
        let (week, day) = (&self.sel[2], &self.sel[3]);
        if week.is_zero() {
            return day_items(day, length)
                .into_iter()
                .map(|d| d.map(|d| first + d - 1))
                .collect();
        }
        let first_weekday = i64::from(env.rules.first_weekday());
        for item in &week.0 {
            for d in day.values() {
                let wd = if d == 0 { first_weekday } else { d };
                match *item {
                    Item::Value(w) => out.push(nth_in_range(first, first + length - 1, wd, w)),
                    Item::Span(a, b) if d != 0 => {
                        // A span of positions counts from the start or the end of the month.
                        let count = (first + length
                            - 1
                            - (first + (wd - weekday_of_day(first)).rem_euclid(7)))
                        .div_euclid(7)
                            + 1;
                        let at = |v: i64| if v > 0 { v } else { count + v + 1 };
                        for n in at(a).max(1)..=at(b).min(count) {
                            out.push(nth_in_range(first, first + length - 1, wd, n));
                        }
                    }
                    Item::Span(..) => {}
                }
            }
        }
        out
    }

    // ------------------------------------------------------------ events

    fn interval_event(&self, n: i64, anchor: &Civil, env: &Env) -> Result<Option<Civil>> {
        let out = Error::DatesSearchLimit;
        let months = 12 * self.interval[0] + self.interval[1];
        let total = (anchor[0] * 12 + anchor[1] - 1)
            .checked_add(n.checked_mul(months).ok_or(out)?)
            .ok_or(out)?;
        let (y, m) = (total.div_euclid(12), total.rem_euclid(12) + 1);
        if !(1..=9999).contains(&y) {
            return Err(out);
        }
        let d = anchor[2].min(month_length(y, m));
        let base =
            calendar::epoch_seconds(y, m, d, anchor[3], anchor[4], anchor[5]).map_err(|_| out)?;
        let days = 7 * self.interval[2] + self.interval[3];
        let secs = self.interval[4] * 3600 + self.interval[5] * 60 + self.interval[6];
        if let (true, Some(zone)) = (secs != 0, env.zone.as_deref()) {
            // Hours, minutes and seconds count elapsed time: a skipped hour has no event and
            // a repeated hour has its events twice. The days and months count on the wall.
            let wall_day = base
                .checked_add(
                    n.checked_mul(days)
                        .ok_or(out)?
                        .checked_mul(86_400)
                        .ok_or(out)?,
                )
                .ok_or(out)?;
            let civil = civil_of_seconds(wall_day).ok_or(out)?;
            let wall = wall_day + env.gap_shift(&civil).unwrap_or(0);
            let Ok(Some(start)) = period_at_wall(zone, wall, true) else {
                return Err(out);
            };
            let universal = (wall - i64::from(start.utoff))
                .checked_add(n.checked_mul(secs).ok_or(out)?)
                .ok_or(out)?;
            let Ok(Some(end)) = period_at_utc(zone, universal) else {
                return Err(out);
            };
            let civil = civil_of_seconds(universal + i64::from(end.utoff)).ok_or(out)?;
            if !(1..=9999).contains(&civil[0]) {
                return Err(out);
            }
            return Ok(Some(civil));
        }
        let delta = n
            .checked_mul(
                days.checked_mul(86_400)
                    .ok_or(out)?
                    .checked_add(secs)
                    .ok_or(out)?,
            )
            .ok_or(out)?;
        let civil = civil_of_seconds(base.checked_add(delta).ok_or(out)?).ok_or(out)?;
        if !(1..=9999).contains(&civil[0]) {
            return Err(out);
        }
        let Some(shift) = env.gap_shift(&civil) else {
            return Ok(Some(civil));
        };
        if n < 0 {
            // Before the anchor a time that the zone skips has no event.
            return Ok(None);
        }
        Ok(Some(
            civil_of_seconds(seconds_of(&civil).ok_or(out)? + shift).ok_or(out)?,
        ))
    }

    fn fixed_events(&self, default_year: i64, env: &Env) -> Vec<Civil> {
        let mut years = self.sel[0].values();
        if years.contains(&0) {
            years = vec![default_year];
        }
        let times = self.times(None, None);
        let mut out = Vec::new();
        for y in years {
            for day in self.year_days(y, env).into_iter().flatten() {
                for (h, m, s) in &times {
                    // A local time that the zone skips is left out.
                    out.extend(
                        civil_of_day(day, *h, *m, *s).filter(|c| env.gap_shift(c).is_none()),
                    );
                }
            }
        }
        out
    }

    /// Whether the fixed fields can never name a date (for example February 30).
    fn impossible(&self) -> bool {
        if self.first_fixed != 1 || !self.sel[2].is_zero() || self.sel[1].is_zero() {
            return false;
        }
        if self.sel[3].0.is_empty() {
            return false;
        }
        self.sel[1].values().iter().all(|m| {
            let length = if *m == 2 { 29 } else { month_length(2041, *m) };
            let resolve = |v: i64| if v > 0 { v } else { length + v + 1 };
            self.sel[3].0.iter().all(|item| match *item {
                Item::Value(0) => false,
                Item::Value(v) => v.abs() > length,
                Item::Span(a, b) => resolve(a).max(1) > resolve(b).min(length),
            })
        })
    }

    /// The `n`th event counted from the period of the anchor.
    fn nth(&self, n: i64, anchor: &Civil, env: &Env) -> Result<Option<Civil>> {
        if self.level().is_none() && !self.is_fixed_date() {
            return self.interval_event(n, anchor, env);
        }
        Ok(self.nth_slot(n, anchor, env))
    }

    fn nth_slot(&self, n: i64, anchor: &Civil, env: &Env) -> Option<Civil> {
        let Some(level) = self.level() else {
            let list = self.fixed_events(anchor[0], env);
            return usize::try_from(n).ok().and_then(|i| list.get(i).copied());
        };
        let base = self.unit_value(level, anchor, env)?;
        let step = self.step(level);
        let at = |p: i64| -> Option<Vec<Option<Civil>>> {
            let unit = base.checked_add(p.checked_mul(step)?)?;
            Some(self.events_of_unit(level, unit, env))
        };
        if !self.sel[3].has_span() {
            let count = i64::try_from(at(0)?.len()).ok()?;
            if count == 0 {
                return None;
            }
            let events = at(n.div_euclid(count))?;
            return events
                .get(usize::try_from(n.rem_euclid(count)).ok()?)
                .copied()
                .flatten();
        }
        if n >= 0 {
            let (mut left, mut p) = (n, 0);
            for _ in 0..SCAN_LIMIT {
                let events = at(p)?;
                let len = i64::try_from(events.len()).ok()?;
                if left < len {
                    return events.get(usize::try_from(left).ok()?).copied().flatten();
                }
                left -= len;
                p += 1;
            }
        } else {
            let (mut left, mut p) = (-n - 1, -1);
            for _ in 0..SCAN_LIMIT {
                let events = at(p)?;
                let len = i64::try_from(events.len()).ok()?;
                if left < len {
                    let i = usize::try_from(len - 1 - left).ok()?;
                    return events.get(i).copied().flatten();
                }
                left -= len;
                p -= 1;
            }
        }
        None
    }

    /// The first moment of the period of `anchor`.
    fn slot_start(&self, level: usize, anchor: &Civil, env: &Env) -> Option<Civil> {
        let [y, m, d, h, mi, _] = *anchor;
        match level {
            0 => Some([y, 1, 1, 0, 0, 0]),
            1 => Some([y, m, 1, 0, 0, 0]),
            2 => civil_of_day(week_start(day_of(anchor)?, env), 0, 0, 0),
            3 => Some([y, m, d, 0, 0, 0]),
            4 => Some([y, m, d, h, 0, 0]),
            _ => Some([y, m, d, h, mi, 0]),
        }
    }

    /// The index of the first interval event at or after `bound` (`forward`), or the last at or
    /// before it. Without a bound: index 0 forward, index -1 backward.
    fn interval_start(
        &self,
        bound: Option<Civil>,
        forward: bool,
        anchor: &Civil,
        env: &Env,
    ) -> Option<i64> {
        let Some(bound) = bound else {
            return Some(if forward { 0 } else { -1 });
        };
        let months = 12 * self.interval[0] + self.interval[1];
        let exact = (7 * self.interval[2] + self.interval[3]) * 86_400
            + self.interval[4] * 3600
            + self.interval[5] * 60
            + self.interval[6];
        let approx = (months * 2_629_746 + exact).max(1);
        let mut n = (seconds_of(&bound)? - seconds_of(anchor)?).div_euclid(approx) - 2;
        for _ in 0..SCAN_LIMIT {
            if let Ok(Some(e)) = self.interval_event(n, anchor, env) {
                if e > bound || (forward && e == bound) {
                    break;
                }
            }
            n += 1;
        }
        if forward { Some(n) } else { Some(n - 1) }
    }

    /// The first event after (or, with `forward` false, before) `cursor`.
    fn neighbour(
        &self,
        cursor: &Civil,
        anchor: &Civil,
        forward: bool,
        env: &Env,
        pass: &dyn Fn(&Civil) -> Option<Civil>,
    ) -> Result<Option<(Civil, Civil)>> {
        if self.impossible() {
            return Err(Error::DatesSearchLimit);
        }
        let Some(level) = self.level() else {
            let list = self.fixed_events(anchor[0], env);
            let pick = |e: Civil| pass(&e).map(|m| (e, m));
            return Ok(if forward {
                list.into_iter().filter(|e| e > cursor).find_map(pick)
            } else {
                list.into_iter().rev().filter(|e| e < cursor).find_map(pick)
            });
        };
        let (Some(base), Some(here)) = (
            self.unit_value(level, anchor, env),
            self.unit_value(level, cursor, env),
        ) else {
            return Ok(None);
        };
        let step = self.step(level);
        let start = (here - base).div_euclid(step);
        for k in 0..SCAN_LIMIT {
            let p = if forward {
                start - 1 + k
            } else {
                start + 1 - k
            };
            let Some(unit) = p.checked_mul(step).and_then(|v| v.checked_add(base)) else {
                break;
            };
            let events = self.events_of_unit(level, unit, env);
            let mut found = events
                .into_iter()
                .flatten()
                .filter(|e| if forward { e > cursor } else { e < cursor })
                .filter_map(|e| pass(&e).map(|m| (e, m)));
            let hit = if forward {
                found.next()
            } else {
                found.next_back()
            };
            if hit.is_some() {
                return Ok(hit);
            }
            // Each unit without an answer is one failed attempt.
            if k + 1 > env.search_limit {
                return Err(Error::DatesSearchLimit);
            }
        }
        Ok(None)
    }

    fn enumerate(
        &self,
        low: &Civil,
        high: &Civil,
        anchor: &Civil,
        env: &Env,
        limits: Limits,
        pass: &dyn Fn(&Civil) -> Option<Civil>,
    ) -> Result<Vec<Civil>> {
        let before_modifiers = limits != Limits::Moved;
        if self.impossible() {
            // A listing of whole unmodified periods has nothing to list; it is no failure.
            if before_modifiers && env.search_limit > 0 {
                return Ok(Vec::new());
            }
            return Err(Error::DatesSearchLimit);
        }
        let event_bounds = limits == Limits::Events;
        let inside = |e: &Civil| e >= low && e <= high;
        let Some(level) = self.level() else {
            if self.is_fixed_date() {
                return Ok(self
                    .fixed_events(anchor[0], env)
                    .into_iter()
                    .filter(|e| inside(e))
                    .filter_map(|e| pass(&e))
                    .collect());
            }
            return self.enumerate_interval(low, high, anchor, env, pass);
        };
        let (Some(base), Some(from), Some(to)) = (
            self.unit_value(level, anchor, env),
            self.unit_value(level, low, env),
            self.unit_value(level, high, env),
        ) else {
            return Err(Error::DatesOutOfRange);
        };
        let step = self.step(level);
        let first = ceil_div(from - base, step) - 1;
        let last = (to - base).div_euclid(step) + 1;
        if last - first > ENUMERATE_LIMIT {
            return Err(Error::DatesOutOfRange);
        }
        // A span of days that counts from both ends of the month has no answer when the
        // period of the anchor has a day on a local time that the zone skips and the listing
        // has an event.
        let mixed_span = level == 1
            && self.sel[3]
                .0
                .iter()
                .any(|i| matches!(*i, Item::Span(a, b) if (a > 0) != (b > 0)))
            && self
                .events_of_unit_raw(level, base, env)
                .iter()
                .flatten()
                .any(|c| env.gap_shift(c).is_some());
        let mut out = Vec::new();
        let mut empty_run = 0_i64;
        if env.search_limit < 0 {
            return Err(Error::DatesSearchLimit);
        }
        for p in first..=last {
            let events = self.events_of_unit(level, base + p * step, env);
            if events.iter().any(Option::is_some) {
                empty_run = 0;
            } else {
                empty_run += 1;
                if empty_run > env.search_limit {
                    return Err(Error::DatesSearchLimit);
                }
            }
            if before_modifiers {
                let mut events: Vec<Civil> = events.into_iter().flatten().collect();
                events.sort_unstable();
                if !event_bounds || self.sel.iter().any(Sel::has_span) {
                    // A range of positions, or no modifier: the limits select whole periods. A period counts
                    // when it starts no later than the upper limit and its first event is not
                    // before the lower limit.
                    if base + p * step <= to && events.first().is_some_and(|e| e >= low) {
                        out.extend(events.iter().filter_map(pass));
                    }
                } else {
                    // Single positions: the limits bound the events before the modifiers
                    // move them.
                    out.extend(events.iter().filter(|e| inside(e)).filter_map(pass));
                }
            } else {
                out.extend(
                    events
                        .into_iter()
                        .flatten()
                        .filter(|e| inside(e))
                        .filter_map(|e| pass(&e)),
                );
            }
        }
        if mixed_span && !out.is_empty() {
            return Err(Error::DatesSearchLimit);
        }
        Ok(out)
    }

    fn enumerate_interval(
        &self,
        low: &Civil,
        high: &Civil,
        anchor: &Civil,
        env: &Env,
        pass: &dyn Fn(&Civil) -> Option<Civil>,
    ) -> Result<Vec<Civil>> {
        let (Some(a), Some(l)) = (seconds_of(anchor), seconds_of(low)) else {
            return Err(Error::DatesOutOfRange);
        };
        let months = 12 * self.interval[0] + self.interval[1];
        let exact = (7 * self.interval[2] + self.interval[3]) * 86_400
            + self.interval[4] * 3600
            + self.interval[5] * 60
            + self.interval[6];
        let approx = (months * 2_629_746 + exact).max(1);
        let mut n = (l - a).div_euclid(approx) - 2;
        let mut out = Vec::new();
        let mut guard = 0_i64;
        loop {
            guard += 1;
            if guard > ENUMERATE_LIMIT {
                return Err(Error::DatesOutOfRange);
            }
            let e = match self.interval_event(n, anchor, env) {
                Ok(Some(e)) => e,
                Ok(None) => {
                    n += 1;
                    continue;
                }
                Err(_) if n < 0 => {
                    n += 1;
                    continue;
                }
                Err(_) => break,
            };
            if &e > high {
                break;
            }
            if &e >= low {
                out.extend(pass(&e));
            }
            n += 1;
        }
        Ok(out)
    }
}

fn week_start(day: i64, env: &Env) -> i64 {
    day - (weekday_of_day(day) - i64::from(env.rules.first_weekday())).rem_euclid(7)
}

/// Days of a month or a year from a selector. `0` is the first day.
fn day_items(sel: &Sel, length: i64) -> Vec<Option<i64>> {
    let resolve = |v: i64| if v > 0 { v } else { length + v + 1 };
    let mut out = Vec::new();
    for item in &sel.0 {
        match *item {
            Item::Value(0) => out.push(Some(1)),
            Item::Value(v) => {
                let d = resolve(v);
                out.push((1..=length).contains(&d).then_some(d));
            }
            Item::Span(a, b) => {
                for d in resolve(a).max(1)..=resolve(b).min(length) {
                    out.push(Some(d));
                }
            }
        }
    }
    out
}

/// The `n`th (negative: from the end) day with weekday `wd` between two day numbers.
fn nth_in_range(first: i64, last: i64, wd: i64, n: i64) -> Option<i64> {
    let start = first + (wd - weekday_of_day(first)).rem_euclid(7);
    if start > last || n == 0 {
        return None;
    }
    let count = (last - start) / 7 + 1;
    if n > 0 {
        (n <= count).then(|| start + 7 * (n - 1))
    } else {
        (-n <= count).then(|| start + 7 * (count + n))
    }
}

// ---------------------------------------------------------------- written forms

fn ordinal_word(token: &str) -> Option<i64> {
    match token {
        "first" => Some(1),
        "second" => Some(2),
        "third" => Some(3),
        "fourth" => Some(4),
        "fifth" => Some(5),
        "last" => Some(-1),
        _ => count_word(token),
    }
}

/// A number, with or without an ordinal ending.
fn count_word(token: &str) -> Option<i64> {
    let digits = token
        .strip_suffix("st")
        .or_else(|| token.strip_suffix("nd"))
        .or_else(|| token.strip_suffix("rd"))
        .or_else(|| token.strip_suffix("th"))
        .unwrap_or(token);
    if digits.is_empty() || digits.len() > 6 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok().filter(|n| *n > 0)
}

fn year_word(token: &str, now_year: i64) -> Result<i64> {
    let bad = Error::ParseInvalidFrequency;
    if !token.bytes().all(|b| b.is_ascii_digit()) {
        return Err(bad);
    }
    let value: i64 = token.parse().map_err(|_| bad)?;
    match token.len() {
        4 if value >= 1 => Ok(value),
        2 => calendar::expand_short_year(value, now_year).map_err(|_| bad),
        _ => Err(bad),
    }
}

fn year_tail(rest: &[&str], now_year: i64) -> Result<Option<i64>> {
    match rest {
        [] => Ok(None),
        ["in", year] | [year] => Ok(Some(year_word(year, now_year)?)),
        _ => Err(Error::ParseInvalidFrequency),
    }
}

/// Reads an English phrase. The result is the frequency and the year of the phrase, if it has one.
///
/// # Errors
/// [`Error::ParseInvalidFrequency`] for a phrase that is not one of the forms.
///
/// # References
///
/// - Method: `docs/methods/recurrence.md#parse_words` (definition).
/// - Sources: none needed; see the method section.
pub fn parse_words(text: &str, now_year: i64) -> Result<(Frequency, Option<i64>)> {
    let bad = Error::ParseInvalidFrequency;
    let lower = text.to_lowercase();
    let t: Vec<&str> = lower.split_whitespace().collect();
    let words = WordTable::english();
    let weekday = |w: &str| words.weekday_of(w).filter(|d| (1..=7).contains(d));
    let month = |w: &str| words.month_of(w).filter(|m| (1..=12).contains(m));
    let daily = |n: i64| format!("0:0:0:{n}*0:0:0");
    // A counted weekday may start with "every": "every 1st Tuesday of October 2041".
    let body: &[&str] = if t.len() > 3
        && t[0] == "every"
        && ordinal_word(t[1]).is_some()
        && weekday(t[2]).is_some()
    {
        &t[1..]
    } else {
        &t
    };
    let (numeric, year) = match body {
        ["each", "day"] | ["day"] => (daily(1), None),
        [
            "every",
            ord,
            "day",
            "of",
            "every" | "each",
            "month",
            rest @ ..,
        ] if ordinal_word(ord).is_some() => (
            format!("0:1*0:{}:0:0:0", ordinal_word(ord).ok_or(bad)?),
            year_tail(rest, now_year)?,
        ),
        ["every", "day", "of", "every", "month", rest @ ..] => {
            (daily(1), year_tail(rest, now_year)?)
        }
        ["every", "day", rest @ ..] => (daily(1), year_tail(rest, now_year)?),
        ["every", ord, "day", rest @ ..] if ordinal_word(ord).is_some_and(|n| n > 1) => (
            daily(ordinal_word(ord).ok_or(bad)?),
            year_tail(rest, now_year)?,
        ),
        ["every", n, "day" | "days", rest @ ..] => {
            (daily(count_word(n).ok_or(bad)?), year_tail(rest, now_year)?)
        }
        [ord, "day", "of", "every" | "each", "month", rest @ ..] => (
            format!("0:1*0:{}:0:0:0", ordinal_word(ord).ok_or(bad)?),
            year_tail(rest, now_year)?,
        ),
        ["every", wd, "in" | "of", mo, rest @ ..]
            if weekday(wd).is_some() && month(mo).is_some() =>
        {
            let year = match rest {
                [] => None,
                [y] => Some(year_word(y, now_year)?),
                _ => return Err(bad),
            };
            (
                format!(
                    "1*{}:1,2,3,4,5:{}:0:0:0",
                    month(mo).ok_or(bad)?,
                    weekday(wd).ok_or(bad)?
                ),
                year,
            )
        }
        [
            "every" | "each",
            wd,
            "in" | "of",
            "every" | "each",
            "month",
            rest @ ..,
        ]
        | [wd, "in" | "of", "every" | "each", "month", rest @ ..]
            if weekday(wd).is_some() =>
        {
            (
                format!("0:1*1,2,3,4,5:{}:0:0:0", weekday(wd).ok_or(bad)?),
                year_tail(rest, now_year)?,
            )
        }
        [ord, wd, "in" | "of", mo, rest @ ..] if weekday(wd).is_some() && month(mo).is_some() => {
            let year = match rest {
                [] => None,
                [y] => Some(year_word(y, now_year)?),
                _ => return Err(bad),
            };
            (
                format!(
                    "1*{}:{}:{}:0:0:0",
                    month(mo).ok_or(bad)?,
                    ordinal_word(ord).ok_or(bad)?,
                    weekday(wd).ok_or(bad)?
                ),
                year,
            )
        }
        [ord, wd, "in" | "of", "every" | "each", "month", rest @ ..] if weekday(wd).is_some() => (
            format!(
                "0:1*{}:{}:0:0:0",
                ordinal_word(ord).ok_or(bad)?,
                weekday(wd).ok_or(bad)?
            ),
            year_tail(rest, now_year)?,
        ),
        _ => return Err(bad),
    };
    Ok((Frequency::parse(&numeric)?, year))
}

// ---------------------------------------------------------------- the recurrence

/// A date field of a recurrence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    /// The anchor.
    Anchor,
    /// The lower bound.
    Lower,
    /// The upper bound.
    Upper,
}

/// A reader of date texts.
pub type Reader<'a> = &'a dyn Fn(&str) -> Result<Civil>;

/// An argument of a parse call.
#[derive(Clone, Debug)]
pub enum Arg {
    /// No value.
    Skipped,
    /// A text.
    Text(String),
    /// A date value, readable or not.
    Date(Result<Civil>),
}

/// A recurrence: a frequency, an anchor and bounds.
#[derive(Clone, Debug, Default)]
pub struct Recurrence {
    frequency: Option<Frequency>,
    anchor: Option<Civil>,
    lower: Option<Civil>,
    upper: Option<Civil>,
    error: Option<Error>,
    modifiers: Vec<Modifier>,
    /// The bounds `[lower, upper]` that the first move compares with the events before the
    /// modifiers change them.
    unmodified: [bool; 2],
    /// Whether the stored error comes from an unreadable date field.
    field_error: bool,
    index: Option<i64>,
    cursor: Option<Civil>,
    /// A listing of fixed dates was made; a later change of the modifiers empties the next one.
    /// The last listing had no event; the first move then ignores the bounds.
    listed_empty: bool,
}

impl Recurrence {
    /// An empty recurrence.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#recurrence-new` (definition).
    /// - Sources: none needed; see the method section.
    pub fn new() -> Self {
        Self::default()
    }

    /// The normalised frequency text, or `""`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#recurrence-frequency_text` (definition).
    /// - Sources: none needed; see the method section.
    pub fn frequency_text(&self) -> String {
        self.frequency
            .as_ref()
            .map_or_else(String::new, Frequency::text)
    }

    /// The stored error.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#recurrence-error` (definition).
    /// - Sources: none needed; see the method section.
    pub fn error(&self) -> Option<Error> {
        self.error
    }

    /// Clears the stored error.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#recurrence-clear_error` (definition).
    /// - Sources: none needed; see the method section.
    pub fn clear_error(&mut self) {
        self.error = None;
        self.field_error = false;
    }

    /// A date field.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#recurrence-field` (definition).
    /// - Sources: none needed; see the method section.
    pub fn field(&self, field: Field) -> Option<Civil> {
        match field {
            Field::Anchor => self.anchor,
            Field::Lower => self.lower,
            Field::Upper => self.upper,
        }
    }

    /// The anchor in use: the anchor, or else the lower bound.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#recurrence-effective_anchor` (definition).
    /// - Sources: none needed; see the method section.
    pub fn effective_anchor(&self) -> Option<Civil> {
        self.anchor.or(self.lower)
    }

    /// Sets the frequency from a phrase in the language of the word table; see
    /// [`Recurrence::set_frequency`].
    ///
    /// # Errors
    /// [`Error::ParseInvalidFrequency`] for a text that is no frequency.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#recurrence-set_frequency_words` (definition).
    /// - Sources: none needed; see the method section.
    pub fn set_frequency_words(
        &mut self,
        text: &str,
        env: &Env,
        words: &crate::language::WordTable,
    ) -> Result<()> {
        let tokens: Vec<String> = text.split_whitespace().map(str::to_owned).collect();
        let english = words.words_to_english(&tokens, crate::language::Phrase::Frequency);
        if english == tokens {
            return self.set_frequency(text, env);
        }
        self.set_frequency(&english.join(" "), env)
    }

    /// Sets the frequency from the numeric form or from an English phrase. An English phrase
    /// with a year also sets the bounds to that year. A rejected text clears the frequency and
    /// stores the error.
    ///
    /// # Errors
    /// [`Error::ParseInvalidFrequency`] for a text that is no frequency.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#recurrence-set_frequency` (definition).
    /// - Sources: none needed; see the method section.
    pub fn set_frequency(&mut self, text: &str, env: &Env) -> Result<()> {
        let numeric = text.contains(':') || text.starts_with('*');
        let parsed = if numeric {
            Frequency::parse(text).map(|f| (f, None))
        } else {
            parse_words(text, env.now[0])
        };
        match parsed {
            Ok((frequency, year)) => {
                self.frequency = Some(frequency);
                self.error = None;
                self.field_error = false;
                self.anchor = None;
                self.lower = None;
                self.upper = None;
                self.modifiers.clear();
                self.unmodified = [false; 2];
                self.index = None;
                self.cursor = None;
                self.listed_empty = false;
                if let Some(y) = year {
                    self.lower = Some([y, 1, 1, 0, 0, 0]);
                    self.upper = Some([y, 12, 31, 23, 59, 59]);
                }
                Ok(())
            }
            Err(error) => {
                self.frequency = None;
                self.error = Some(error);
                self.field_error = false;
                Err(error)
            }
        }
    }

    /// Like [`Recurrence::set_frequency`]; a recurrence without bounds also gets the default
    /// range of the settings.
    ///
    /// # Errors
    /// [`Error::ParseInvalidFrequency`] for a text that is no frequency.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#recurrence-parse` (definition).
    /// - Sources: none needed; see the method section.
    pub fn parse(&mut self, text: &str, env: &Env) -> Result<()> {
        self.set_frequency(text, env)?;
        self.apply_default_range(env);
        Ok(())
    }

    fn apply_default_range(&mut self, env: &Env) {
        if self.lower.is_none() && self.upper.is_none() {
            if let Some((low, high)) = default_range(env) {
                self.lower = Some(low);
                self.upper = Some(high);
            }
        }
    }

    fn fail(&mut self, error: Error) -> Result<()> {
        self.error = Some(error);
        self.field_error = false;
        Err(error)
    }

    /// Reads a serialized recurrence `frequency*modifiers*anchor*lower*upper*flag`. Parts are
    /// trimmed and may be empty. The flag `1` applies the bounds before the modifiers. More than
    /// five parts after the frequency, an unknown flag, or a part that cannot be read is refused
    /// and stores the error.
    ///
    /// # Errors
    /// The error of the first part that is refused.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#recurrence-parse_serialized` (definition).
    /// - Sources: none needed; see the method section.
    pub fn parse_serialized(&mut self, text: &str, env: &Env, read: Reader<'_>) -> Result<()> {
        let parts: Vec<&str> = text.split('*').map(str::trim).collect();
        let numeric = |p: &str| {
            p.bytes()
                .all(|b| b.is_ascii_digit() || b == b':' || b == b',')
        };
        let first = parts.first().copied().unwrap_or("");
        let (frequency, used) = if first.is_empty() {
            (format!("*{}", parts.get(1).copied().unwrap_or("")), 2)
        } else if numeric(first) && first.split(':').count() != 7 && parts.len() > 1 {
            (format!("{first}*{}", parts[1]), 2)
        } else {
            (first.to_owned(), 1)
        };
        let rest = parts.get(used..).unwrap_or(&[]);
        if rest.len() > 5 {
            return self.fail(Error::ParseInvalidFrequency);
        }
        let slot = |i: usize| rest.get(i).copied().unwrap_or("");
        let arg = |i: usize| {
            if slot(i).is_empty() {
                Arg::Skipped
            } else {
                Arg::Text(slot(i).to_owned())
            }
        };
        let before = match slot(4) {
            "" | "0" => false,
            "1" => true,
            _ => return self.fail(Error::ParseInvalidFrequency),
        };
        self.install(
            &frequency,
            slot(0),
            [arg(1), arg(2), arg(3)],
            before,
            false,
            env,
            read,
        )
    }

    /// Reads a frequency with separate arguments: modifiers, anchor, lower bound, upper bound
    /// and a flag. A first argument that is skipped gives no modifiers and shifts the others:
    /// then they are the lower bound, the upper bound and one ignored value. A first date value
    /// is the anchor. A date value that cannot be read is stored and fails at the next lookup.
    /// A first text that is no modifier but reads as a date leaves the error and answers `Ok`.
    ///
    /// # Errors
    /// The error of the first argument that is refused, also for too many arguments.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#recurrence-parse_arguments` (definition).
    /// - Sources: none needed; see the method section.
    pub fn parse_arguments(
        &mut self,
        text: &str,
        args: &[Arg],
        env: &Env,
        read: Reader<'_>,
    ) -> Result<()> {
        let (mods, rest, shifted): (&str, &[Arg], bool) = match args.first() {
            None => ("", &[], false),
            Some(Arg::Skipped) => ("", &args[1..], true),
            Some(Arg::Date(_)) => ("", args, false),
            Some(Arg::Text(t)) => (t.as_str(), &args[1..], false),
        };
        if rest.len() > if shifted { 3 } else { 4 } {
            return self.fail(Error::ParseInvalidFrequency);
        }
        let at = |i: usize| rest.get(i).cloned().unwrap_or(Arg::Skipped);
        let flag = matches!(rest.get(3), Some(Arg::Text(t)) if t == "1");
        let (dates, before) = if shifted {
            ([Arg::Skipped, at(0), at(1)], false)
        } else {
            ([at(0), at(1), at(2)], flag)
        };
        self.install(text, mods, dates, before, true, env, read)
    }

    #[allow(clippy::too_many_arguments)]
    fn install(
        &mut self,
        frequency: &str,
        modifiers: &str,
        dates: [Arg; 3],
        before: bool,
        lenient: bool,
        env: &Env,
        read: Reader<'_>,
    ) -> Result<()> {
        self.set_frequency(frequency, env)?;
        if !modifiers.is_empty() && modifiers != "0" {
            if let Err(error) = self.set_modifiers(&[modifiers.to_owned()]) {
                return if lenient && read(modifiers).is_ok() {
                    Ok(())
                } else {
                    Err(error)
                };
            }
        }
        for (field, arg) in [Field::Anchor, Field::Lower, Field::Upper]
            .into_iter()
            .zip(dates)
        {
            match arg {
                Arg::Skipped => {}
                Arg::Text(t) => self.set_field(field, read(&t))?,
                Arg::Date(value) => {
                    let _ = self.set_field(field, value);
                }
            }
        }
        self.apply_default_range(env);
        if before {
            self.unmodified = [true; 2];
        }
        Ok(())
    }

    /// The serialized form: frequency, modifiers, anchor, lower bound and upper bound, with
    /// the dates as `YYYYMMDDHH:MM:SS`. Without a frequency the text is empty.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#recurrence-describe` (definition).
    /// - Sources: none needed; see the method section.
    pub fn describe(&self) -> String {
        if self.frequency.is_none() {
            return String::new();
        }
        let compact = |d: Option<Civil>| {
            d.map_or_else(String::new, |c| {
                format!(
                    "{:04}{:02}{:02}{:02}:{:02}:{:02}",
                    c[0], c[1], c[2], c[3], c[4], c[5]
                )
            })
        };
        format!(
            "{}*{}*{}*{}*{}",
            self.frequency_text(),
            self.modifier_text().replace(", ", ","),
            compact(self.anchor),
            compact(self.lower),
            compact(self.upper)
        )
    }

    /// Makes a recurrence for a one-call function from its arguments: one serialized text, or
    /// frequency, anchor, lower bound, upper bound and modifiers. Empty arguments are absent.
    ///
    /// # Errors
    /// The error of the argument that is refused, also for more than five arguments.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#recurrence-from_function_arguments` (definition).
    /// - Sources: none needed; see the method section.
    pub fn from_function_arguments(
        args: &[&str],
        env: &Env,
        read: Reader<'_>,
    ) -> Result<Recurrence> {
        let mut recurrence = Recurrence::new();
        let arg = |i: usize| match args.get(i).map(|a| a.trim()) {
            None | Some("") => Arg::Skipped,
            Some(t) => Arg::Text(t.to_owned()),
        };
        match args {
            [] => return Err(Error::ParseInvalidFrequency),
            [one] => recurrence.parse_serialized(one, env, read)?,
            [frequency, ..] if args.len() <= 5 => {
                let modifiers = args.get(4).map_or("", |m| m.trim());
                recurrence.install(
                    frequency.trim(),
                    modifiers,
                    [arg(1), arg(2), arg(3)],
                    false,
                    false,
                    env,
                    read,
                )?;
            }
            _ => return Err(Error::ParseInvalidFrequency),
        }
        Ok(recurrence)
    }

    /// Sets a date field. A failed value clears the field and stores the error.
    ///
    /// # Errors
    /// The error of the value.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#recurrence-set_field` (definition).
    /// - Sources: none needed; see the method section.
    pub fn set_field(&mut self, field: Field, value: Result<Civil>) -> Result<()> {
        match field {
            Field::Lower => self.unmodified[0] = false,
            Field::Upper => self.unmodified[1] = false,
            Field::Anchor => {}
        }
        let slot = match field {
            Field::Anchor => &mut self.anchor,
            Field::Lower => &mut self.lower,
            Field::Upper => &mut self.upper,
        };
        match value {
            Ok(date) => {
                *slot = Some(date);
                self.index = None;
                self.cursor = None;
                Ok(())
            }
            Err(error) => {
                *slot = None;
                self.error = Some(error);
                self.field_error = true;
                Err(error)
            }
        }
    }

    /// Like [`Recurrence::set_field`] for a bound; the first move compares the bound with the
    /// events before the modifiers change them. The anchor has no such mode.
    ///
    /// # Errors
    /// The error of the value.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#recurrence-set_limit_before_modifiers` (definition).
    /// - Sources: none needed; see the method section.
    pub fn set_limit_before_modifiers(&mut self, field: Field, value: Result<Civil>) -> Result<()> {
        let result = self.set_field(field, value);
        match field {
            Field::Lower => self.unmodified[0] = true,
            Field::Upper => self.unmodified[1] = true,
            Field::Anchor => {}
        }
        result
    }

    /// The normalised modifiers, in lower case, joined with a comma and a space.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#recurrence-modifier_text` (definition).
    /// - Sources: none needed; see the method section.
    pub fn modifier_text(&self) -> String {
        let texts: Vec<String> = self.modifiers.iter().map(|m| m.text()).collect();
        texts.join(", ")
    }

    /// Sets the modifiers. A first value `+`, or a first name `+` in a single comma list,
    /// appends to the stored ones. An empty text clears the list. Names are not case
    /// sensitive.
    ///
    /// Decisions where the scenarios are silent: several values without a leading `+` are
    /// refused, clear the list and store the error; no value is refused and keeps the list; an
    /// unknown name, an empty name in a list, or a count out of range is refused, keeps the
    /// list and stores the error. A change that succeeds clears the anchor, so the next lookup
    /// needs a new anchor.
    ///
    /// # Errors
    /// [`Error::ModifiersUnknownModifier`] for a name or a form that is not a modifier.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#recurrence-set_modifiers` (definition).
    /// - Sources: none needed; see the method section.
    pub fn set_modifiers(&mut self, values: &[String]) -> Result<()> {
        self.field_error = false;
        let refuse = |this: &mut Self| {
            this.error = Some(Error::ModifiersUnknownModifier);
            Err(Error::ModifiersUnknownModifier)
        };
        let Some((first, rest)) = values.split_first() else {
            return refuse(self);
        };
        let mut tokens: Vec<&str> = Vec::new();
        let mut parts = first.split(',').map(str::trim);
        let append = parts.clone().next() == Some("+");
        if append {
            parts.next();
        } else if !rest.is_empty() {
            self.modifiers.clear();
            return refuse(self);
        }
        if !first.trim().is_empty() {
            tokens.extend(parts);
        }
        for value in rest {
            tokens.extend(value.split(',').map(str::trim));
        }
        let mut list = if append {
            self.modifiers.clone()
        } else {
            Vec::new()
        };
        for token in tokens {
            match Modifier::parse(&token.to_lowercase()) {
                Ok(m) => list.push(m),
                Err(error) => {
                    self.error = Some(error);
                    return Err(error);
                }
            }
        }
        self.modifiers = list;
        self.anchor = None;
        self.index = None;
        self.cursor = None;
        Ok(())
    }

    /// The most that the modifiers move an event, in days.
    fn reach(&self) -> i64 {
        self.modifiers
            .iter()
            .fold(0_i64, |sum, m| sum.saturating_add(m.reach()))
    }

    /// The state when a lookup can answer: `Ok(None)` for a recurrence without a frequency.
    fn ready(&self) -> Result<Option<(Frequency, Civil)>> {
        if let Some(error) = self.error {
            return Err(error);
        }
        if let (Some(low), Some(high)) = (self.lower, self.upper) {
            if low > high {
                return Err(Error::DatesOutOfRange);
            }
        }
        let Some(frequency) = self.frequency.clone() else {
            return Ok(None);
        };
        let anchor = self
            .effective_anchor()
            .or_else(|| frequency.is_fixed_date().then_some([0; 6]))
            .ok_or(Error::DatesOutOfRange)?;
        Ok(Some((frequency, anchor)))
    }

    fn fixed_anchor(&self, anchor: Civil, env: &Env) -> Civil {
        if anchor[0] == 0 {
            [env.now[0], 1, 1, 0, 0, 0]
        } else {
            anchor
        }
    }

    /// The `n`th event counted from the period of the anchor. `Ok(None)` means no event; an
    /// event that a modifier refuses is no event.
    ///
    /// # Errors
    /// An error when the recurrence cannot answer: a stored error, no anchor and no bounds,
    /// or bounds in reverse order. [`Error::DatesSearchLimit`] for an event past year 9999.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#recurrence-nth` (definition).
    /// - Sources: none needed; see the method section.
    pub fn nth(&self, n: i64, env: &Env) -> Result<Option<Civil>> {
        let Some((frequency, anchor)) = self.ready()? else {
            return Ok(None);
        };
        let anchor = self.fixed_anchor(anchor, env);
        let event = frequency.nth(n, &anchor, env)?;
        Ok(event.and_then(|e| modified(&self.modifiers, &e, env)))
    }

    /// Moves to the next (or previous) event. The first move starts at the lower bound (next),
    /// at the upper bound (previous), or else at the period of the anchor; then each move goes
    /// on from the last event. A first move that starts at a bound must end inside the bounds.
    ///
    /// # Errors
    /// [`Error::DatesSearchLimit`] when the search does not end; [`Error::DatesOutOfRange`]
    /// when the first event is outside the bounds; other errors as for [`Recurrence::nth`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#recurrence-step` (definition).
    /// - Sources: none needed; see the method section.
    pub fn step(&mut self, forward: bool, env: &Env) -> Result<Option<Civil>> {
        let Some((frequency, anchor)) = self.ready()? else {
            return Ok(None);
        };
        let anchor = self.fixed_anchor(anchor, env);
        let modifiers = self.modifiers.clone();
        let pass = |c: &Civil| modified(&modifiers, c, env);
        let empty_listing = self.listed_empty
            && frequency.is_fixed_date()
            && self.cursor.is_none()
            && self.index.is_none();
        if empty_listing {
            // A listing of the bounds had no event: no step finds one outside the bounds.
            return Ok(None);
        }
        let bound = if forward { self.lower } else { self.upper };
        let before = self.unmodified[usize::from(!forward)];
        let inside =
            |e: &Civil| self.lower.is_none_or(|l| *e >= l) && self.upper.is_none_or(|u| *e <= u);
        let inside_first = |candidate: &Civil, moved: &Civil| {
            if before {
                if forward {
                    self.lower.is_none_or(|l| *candidate >= l)
                } else {
                    self.upper.is_none_or(|u| *candidate <= u)
                }
            } else {
                inside(moved)
            }
        };
        let dir = if forward { 1 } else { -1 };
        if frequency.level().is_none() && !frequency.is_fixed_date() {
            let first = self.index.is_none();
            let Some(mut n) = (match self.index {
                Some(i) => Some(i + dir),
                None => frequency.interval_start(bound, forward, &anchor, env),
            }) else {
                return Ok(None);
            };
            for _ in 0..SCAN_LIMIT {
                match frequency.interval_event(n, &anchor, env) {
                    Ok(Some(e)) => {
                        if let Some(moved) = pass(&e) {
                            if first && bound.is_some() && !inside_first(&e, &moved) {
                                return Err(Error::DatesOutOfRange);
                            }
                            self.index = Some(n);
                            return Ok(Some(moved));
                        }
                    }
                    Ok(None) => {}
                    Err(_) => break,
                }
                n += dir;
            }
            return Ok(None);
        }
        let first = self.cursor.is_none();
        let cursor = match (self.cursor, bound) {
            (Some(c), _) => Some(c),
            (None, Some(b)) => shifted(b, -dir),
            (None, None) => match frequency.level() {
                Some(level) => frequency
                    .slot_start(level, &anchor, env)
                    .and_then(|s| shifted(s, if forward { -1 } else { 0 })),
                None if forward => Some([0; 6]),
                None => Some([10_000, 1, 1, 0, 0, 0]),
            },
        };
        let Some(cursor) = cursor else {
            return Ok(None);
        };
        let event = frequency.neighbour(&cursor, &anchor, forward, env, &pass)?;
        if let Some((candidate, moved)) = event {
            if first && bound.is_some() && !inside_first(&candidate, &moved) {
                return Err(Error::DatesOutOfRange);
            }
            self.cursor = Some(candidate);
        } else if first && bound.is_some() {
            return Err(Error::DatesOutOfRange);
        }
        Ok(event.map(|(_, moved)| moved))
    }

    /// The events between two limits; a missing limit is the stored bound. Without an anchor
    /// the lower limit serves. With `before_modifiers` the limits select whole periods before
    /// the modifiers filter the events. An error that ends the search is stored.
    ///
    /// # Errors
    /// The error of the search, or [`Error::DatesOutOfRange`] when a limit is missing.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/recurrence.md#recurrence-dates` (definition).
    /// - Sources: none needed; see the method section.
    pub fn dates(
        &mut self,
        low: Option<Civil>,
        high: Option<Civil>,
        before_modifiers: bool,
        env: &Env,
    ) -> Result<Vec<Civil>> {
        let temporary = low.is_some() && high.is_some();
        if let Some(error) = self.error {
            if !(self.field_error && temporary) {
                return Err(error);
            }
        }
        let before_modifiers = before_modifiers || self.unmodified == [true; 2];
        let Some(frequency) = self.frequency.clone() else {
            return Ok(Vec::new());
        };
        if frequency.sel[0]
            .0
            .iter()
            .any(|i| matches!(i, Item::Span(0, _) | Item::Span(_, 0)))
        {
            self.error = Some(Error::DatesOutOfRange);
            return Err(Error::DatesOutOfRange);
        }
        if frequency.sel[4..].iter().any(Sel::has_span) {
            if frequency.first_fixed != 0 {
                // A period search never finds a period with a reversed clock range.
                self.error = Some(Error::DatesSearchLimit);
                return Err(Error::DatesSearchLimit);
            }
            self.error = Some(Error::DatesReversedRange);
            return Err(Error::DatesReversedRange);
        }
        // A fixed date names its own years, so a missing limit does not bound it.
        let open = frequency.is_fixed_date();
        let low = low
            .or(self.lower)
            .or_else(|| open.then_some([1, 1, 1, 0, 0, 0]))
            .ok_or(Error::DatesOutOfRange)?;
        let high = high
            .or(self.upper)
            .or_else(|| open.then_some([9999, 12, 31, 23, 59, 59]))
            .ok_or(Error::DatesOutOfRange)?;
        if Modifier::contradict(&self.modifiers) {
            // No event can pass: the rule is refused at once, not searched.
            self.error = Some(Error::DatesSearchLimit);
            return Err(Error::DatesSearchLimit);
        }
        if low > high {
            return Ok(Vec::new());
        }
        let anchor = self
            .effective_anchor()
            .or_else(|| frequency.is_fixed_date().then_some([0; 6]))
            .unwrap_or(low);
        if self.effective_anchor().is_none() && !frequency.is_fixed_date() {
            self.anchor = Some(low);
        }
        let anchor = self.fixed_anchor(anchor, env);
        let modifiers = self.modifiers.clone();
        let pass = |c: &Civil| modified(&modifiers, c, env);
        // The limits bound the events after the modifiers move them, so the search looks at
        // candidates over a wider window and keeps the moved events that are inside the limits.
        let (search_low, search_high) = match self.reach() {
            0 => (low, high),
            _ if before_modifiers => (low, high),
            reach => {
                let span = reach.saturating_mul(86_400);
                (
                    shifted(low, span.saturating_neg()).unwrap_or(low),
                    shifted(high, span).unwrap_or(high),
                )
            }
        };
        let result = frequency
            .enumerate(
                &search_low,
                &search_high,
                &anchor,
                env,
                match (before_modifiers, modifiers.is_empty()) {
                    (false, _) => Limits::Moved,
                    (true, true) => Limits::Periods,
                    (true, false) => Limits::Events,
                },
                &pass,
            )
            .map(|mut events| {
                if !before_modifiers {
                    events.retain(|e| *e >= low && *e <= high);
                }
                // Listed positions can come out of order; a clock repeated by a zone change
                // must keep its order, so only dates of whole days are sorted.
                if !modifiers.is_empty() || frequency.first_fixed <= 4 {
                    events.sort();
                }
                events
            });
        match &result {
            Err(error) => self.error = Some(*error),
            Ok(events) => {
                self.listed_empty = events.is_empty();
            }
        }
        result
    }
}

/// The default range of the settings around "now".
fn default_range(env: &Env) -> Option<(Civil, Civil)> {
    let [y, m, d, ..] = env.now;
    let end = |y, m, d| [y, m, d, 23, 59, 59];
    match env.range {
        RepeatRange::None => None,
        RepeatRange::Year => Some(([y, 1, 1, 0, 0, 0], end(y, 12, 31))),
        RepeatRange::Month => Some(([y, m, 1, 0, 0, 0], end(y, m, month_length(y, m)))),
        RepeatRange::Day => Some(([y, m, d, 0, 0, 0], end(y, m, d))),
        RepeatRange::All => Some(([1, 2, 1, 0, 0, 0], end(9999, 11, 30))),
        RepeatRange::Week => {
            let start = week_start(calendar::day_number(y, m, d).ok()?, env);
            let low = civil_of_day(start, 0, 0, 0)?;
            let high = civil_of_day(start + 6, 23, 59, 59)?;
            Some((low, high))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env() -> Env {
        Env {
            rules: WeekRules::default(),
            now: [2040, 2, 28, 10, 20, 30],
            range: RepeatRange::None,
            zone: None,
            work_week: Env::MONDAY_TO_FRIDAY,
            tomorrow_first: true,
            holidays: None,
            search_limit: 100,
        }
    }

    #[test]
    fn bad_texts_give_a_typed_error() {
        for text in [
            "",
            ":::::::",
            "0:0:0:bad:0:0:0",
            "0:0:0:1:0:0",
            "0:0*0:1*0:0:0:0",
            "0:0:1*9:0:0:0",
            "1*13:0:1:0:0:0",
            "*10000:1:0:1:0:0:0",
            "1*5-3:0:1:0:0:0",
            "1*0:0:1,x:0:0:0",
            ":1:*1,2:0:0:0:0",
            "0:0:0:1:0:0:0*",
            "*",
            "0*1:0:0:0:0:0",
            "-1:0:0:0:0:0:0",
        ] {
            assert_eq!(
                Frequency::parse(text),
                Err(Error::ParseInvalidFrequency),
                "{text}"
            );
        }
        for text in [
            "every",
            "every week",
            "tuesday",
            "every day in 040",
            "on the of",
        ] {
            assert_eq!(
                parse_words(text, 2040).err(),
                Some(Error::ParseInvalidFrequency),
                "{text}"
            );
        }
    }

    #[test]
    fn texts_are_normalised() {
        let text = |t: &str| Frequency::parse(t).map(|f| f.text());
        assert_eq!(text("0:0:0:0:0:0:0").as_deref(), Ok("0:0:0:0:0:0:1"));
        assert_eq!(text("1:0*0:1:0:0:0").as_deref(), Ok("1*0:0:1:0:0:0"));
        assert_eq!(
            text("0:1*0:-3--1:0:0:0").as_deref(),
            Ok("0:1*0:-3,-2,-1:0:0:0")
        );
        assert_eq!(text("*:6:0:1:0:0:0").as_deref(), Ok("*0:6:0:1:0:0:0"));
    }

    #[test]
    fn monthly_events_count_slots() {
        let mut r = Recurrence::new();
        assert_eq!(r.set_frequency("0:1*0:31:0:0:0", &env()), Ok(()));
        assert_eq!(
            r.set_field(Field::Anchor, Ok([2040, 4, 13, 12, 34, 56])),
            Ok(())
        );
        assert_eq!(r.nth(0, &env()), Ok(None));
        assert_eq!(r.nth(1, &env()), Ok(Some([2040, 5, 31, 0, 0, 0])));
        assert_eq!(r.nth(-1, &env()), Ok(Some([2040, 3, 31, 0, 0, 0])));
    }

    #[test]
    fn a_lookup_without_frequency_or_anchor_is_refused() {
        let mut r = Recurrence::new();
        assert_eq!(r.nth(0, &env()), Ok(None));
        assert_eq!(r.set_frequency("0:0:0:1:0:0:0", &env()), Ok(()));
        assert!(r.nth(0, &env()).is_err());
    }

    #[test]
    fn an_impossible_selection_hits_the_search_limit() {
        let mut r = Recurrence::new();
        assert_eq!(r.set_frequency("1*2:0:30:0:0:0", &env()), Ok(()));
        assert_eq!(
            r.set_field(Field::Anchor, Ok([2040, 2, 1, 0, 0, 0])),
            Ok(())
        );
        assert_eq!(r.step(true, &env()), Err(Error::DatesSearchLimit));
    }

    #[test]
    fn written_forms_have_numeric_forms() {
        let text = |t: &str| parse_words(t, 2040).map(|(f, y)| (f.text(), y));
        assert_eq!(
            text("last Tuesday in June 2040"),
            Ok(("1*6:-1:2:0:0:0".to_owned(), Some(2040)))
        );
        assert_eq!(
            text("every 3rd day"),
            Ok(("0:0:0:3*0:0:0".to_owned(), None))
        );
        assert_eq!(text("every Monday in June 99").map(|r| r.1), Ok(Some(1999)));
    }

    #[test]
    fn navigation_starts_at_the_anchor_period_and_goes_on_from_the_cursor() {
        let mut r = Recurrence::new();
        assert_eq!(r.set_frequency("0:1*0:27--1:0:0:0", &env()), Ok(()));
        assert_eq!(
            r.set_field(Field::Anchor, Ok([2040, 4, 13, 12, 34, 56])),
            Ok(())
        );
        assert_eq!(r.step(true, &env()), Ok(Some([2040, 4, 27, 0, 0, 0])));
        assert_eq!(r.step(false, &env()), Ok(Some([2040, 3, 31, 0, 0, 0])));
    }

    #[test]
    fn reversed_bounds_and_missing_anchor_are_refused_without_panic() {
        let mut r = Recurrence::new();
        assert_eq!(r.step(true, &env()), Ok(None));
        assert_eq!(r.set_frequency("0:0:0:1:0:0:0", &env()), Ok(()));
        assert!(r.step(true, &env()).is_err());
        assert_eq!(
            r.set_field(Field::Lower, Ok([2040, 4, 15, 0, 0, 0])),
            Ok(())
        );
        assert_eq!(
            r.set_field(Field::Upper, Ok([2040, 4, 13, 0, 0, 0])),
            Ok(())
        );
        assert!(r.nth(0, &env()).is_err());
        assert!(r.step(false, &env()).is_err());
        assert_eq!(r.dates(None, None, false, &env()), Ok(Vec::new()));
    }

    #[test]
    fn an_event_past_year_9999_is_a_typed_error() {
        let mut r = Recurrence::new();
        assert_eq!(r.set_frequency("1:0:0:0:0:0:0", &env()), Ok(()));
        assert_eq!(
            r.set_field(Field::Anchor, Ok([9998, 6, 1, 0, 0, 0])),
            Ok(())
        );
        assert_eq!(r.nth(1, &env()), Ok(Some([9999, 6, 1, 0, 0, 0])));
        assert_eq!(r.nth(2, &env()), Err(Error::DatesSearchLimit));
        assert_eq!(r.nth(i64::MAX, &env()), Err(Error::DatesSearchLimit));
    }

    #[test]
    fn unknown_modifiers_are_refused_and_filters_thin_events() {
        let mut r = Recurrence::new();
        assert_eq!(
            r.set_modifiers(&["bogus".to_owned()]),
            Err(Error::ModifiersUnknownModifier)
        );
        let mut r = Recurrence::new();
        assert_eq!(r.set_frequency("0:0:0:1:0:0:0", &env()), Ok(()));
        assert_eq!(r.set_modifiers(&["ibd".to_owned()]), Ok(()));
        assert_eq!(
            r.set_field(Field::Anchor, Ok([2040, 4, 14, 0, 0, 0])),
            Ok(())
        );
        assert_eq!(r.nth(0, &env()), Ok(None));
        assert_eq!(r.step(true, &env()), Ok(Some([2040, 4, 16, 0, 0, 0])));
    }

    fn texts(values: &[&str]) -> Vec<String> {
        values.iter().map(|v| (*v).to_owned()).collect()
    }

    fn event(modifiers: &[&str], anchor: Civil) -> Option<Civil> {
        let mut r = Recurrence::new();
        assert_eq!(r.set_frequency("0:0:0:1:0:0:0", &env()), Ok(()));
        assert_eq!(r.set_modifiers(&texts(modifiers)), Ok(()));
        assert_eq!(r.set_field(Field::Anchor, Ok(anchor)), Ok(()));
        r.nth(0, &env()).unwrap()
    }

    #[test]
    fn modifier_counts_out_of_range_are_typed_errors_and_never_panic() {
        for bad in [
            "pd0",
            "pd8",
            "iw0",
            "iw8",
            "fd",
            "wd8",
            "xx",
            "fd-1",
            "fd+1",
            "fd1.5",
            "fd99999999999999999999",
            "fd1000001",
            "fw100001",
            "é",
            "p",
            "easter1",
            "cwd1",
            "",
        ] {
            let mut r = Recurrence::new();
            let result = r.set_modifiers(&texts(&[bad]));
            if bad.is_empty() {
                assert_eq!(result, Ok(()));
            } else {
                assert_eq!(result, Err(Error::ModifiersUnknownModifier), "{bad}");
            }
        }
    }

    #[test]
    fn a_far_forward_move_beyond_the_calendar_gives_no_event() {
        assert_eq!(event(&["fd1000000"], [9000, 4, 13, 1, 2, 3]), None);
        assert_eq!(event(&["bd1000000"], [1000, 4, 13, 1, 2, 3]), None);
        assert_eq!(event(&["fw100000"], [9990, 4, 13, 1, 2, 3]), None);
    }

    #[test]
    fn weekday_moves_keep_the_time_of_day() {
        assert_eq!(
            event(&["pd1"], [2040, 4, 13, 12, 34, 56]),
            Some([2040, 4, 9, 12, 34, 56])
        );
        assert_eq!(
            event(&["nt5"], [2040, 4, 14, 12, 34, 56]),
            Some([2040, 4, 20, 12, 34, 56])
        );
        assert_eq!(
            event(&["wd7"], [2040, 4, 13, 12, 34, 56]),
            Some([2040, 4, 15, 12, 34, 56])
        );
    }

    #[test]
    fn easter_follows_the_gregorian_rule_and_never_panics() {
        assert_eq!(easter_month_day(2040), Some((4, 1)));
        assert_eq!(easter_month_day(1583), Some((4, 10)));
        assert_eq!(easter_month_day(9999), Some((3, 28)));
        assert_eq!(easter_month_day(0), None);
        assert_eq!(easter_month_day(-5), None);
        assert_eq!(
            easter_month_day(i64::MAX / 1000),
            easter_month_day(i64::MAX / 1000)
        );
    }

    #[test]
    fn modifier_lists_append_replace_and_clear() {
        let mut r = Recurrence::new();
        assert_eq!(r.set_modifiers(&texts(&["FD1,ND2"])), Ok(()));
        assert_eq!(r.modifier_text(), "fd1, nd2");
        assert_eq!(r.set_modifiers(&texts(&["+", "bd2"])), Ok(()));
        assert_eq!(r.modifier_text(), "fd1, nd2, bd2");
        assert_eq!(r.set_modifiers(&texts(&["+,ibd"])), Ok(()));
        assert_eq!(r.modifier_text(), "fd1, nd2, bd2, ibd");
        assert_eq!(r.set_modifiers(&[]), Err(Error::ModifiersUnknownModifier));
        assert_eq!(r.modifier_text(), "fd1, nd2, bd2, ibd");
        assert_eq!(
            r.set_modifiers(&texts(&["fd1", "nd2"])),
            Err(Error::ModifiersUnknownModifier)
        );
        assert_eq!(r.modifier_text(), "");
        assert_eq!(r.set_modifiers(&texts(&[""])), Ok(()));
        assert_eq!(r.modifier_text(), "");
    }

    #[test]
    fn a_working_day_move_skips_holidays_of_the_calendar() {
        use crate::business::Calendar;
        use crate::language::WordTable;
        use crate::settings::Context;
        let rows = [("2040-04-16".to_owned(), "Off".to_owned())];
        let mut with = env();
        let calendar = Calendar::new(&rows, &Context::fixed(), &WordTable::english(), env());
        with.holidays = Some(std::rc::Rc::new(calendar));
        let mut r = Recurrence::new();
        assert_eq!(r.set_frequency("0:0:0:1:0:0:0", &with), Ok(()));
        assert_eq!(r.set_modifiers(&texts(&["fw1"])), Ok(()));
        assert_eq!(
            r.set_field(Field::Anchor, Ok([2040, 4, 13, 0, 0, 0])),
            Ok(())
        );
        assert_eq!(r.nth(0, &with), Ok(Some([2040, 4, 17, 0, 0, 0])));
    }
}

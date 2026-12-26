//! Business days and holidays.
//!
//! A [`Calendar`] holds holiday definitions. A definition is one of three kinds:
//!
//! * a date with a year (`2040-06-15`): one holiday in that year;
//! * a date without a year (`Jun 16`): one holiday in each year in which the day exists;
//! * a recurrence (`1*11:4:4:0:0:0*DWD`): `FREQUENCY*MODIFIERS*RANGE*START*END`.
//!
//! Decisions where the scenarios are silent:
//!
//! * A definition that no form reads is skipped.
//! * In a recurrence, `MODIFIERS` is a comma list of `ibd`, `nbd`, `iw1` to `iw7` (filters) and
//!   `dwd` (move to the nearest working day; a tie goes to the earlier day). Another name makes
//!   the definition unusable. `RANGE` is not read. `START` and `END` bound the recurrence only
//!   when both are dates.
//! * For these modifiers a working day is a day of the work week that no definition without
//!   modifiers makes a holiday. This keeps a holiday from depending on itself.
//! * The list of a year reads the recurrence in the years before and after it, because a
//!   modifier can move an event over a year boundary. Years below 2 give an empty list.
//! * A recurrence with `START` and `END` is read over those dates in each of the years from the
//!   year before to two years after the listed year (four reads); an event counts in the listed
//!   year when its date is in it. A recurrence with bounds or modifiers that needs a year above
//!   9999 gives no holiday.
//! * A name that a dated definition gives in a year replaces a yearly definition or a recurrence
//!   of the same name in that year; the first dated definition of a name wins.

use crate::calendar;
use crate::error::{Error, Result};
use crate::language::WordTable;
use crate::parse::parse_date_text_with;
use crate::parse_text::parse_instant;
use crate::recurrence::{Civil, Env, Recurrence, apply_modifier};
use crate::settings::Context;

/// One holiday definition.
#[derive(Clone, Debug)]
enum Kind {
    Dated([i64; 3]),
    Yearly(i64, i64),
    Recurring {
        frequency: String,
        /// The leading modifiers that move an event by the calendar of dates alone (`EASTER`,
        /// `BD2`); the recurrence applies them.
        inner: Vec<String>,
        /// The other modifiers, which the working days of this calendar decide.
        modifiers: Vec<String>,
        bounds: Option<(Civil, Civil)>,
    },
}

#[derive(Clone, Debug)]
struct Item {
    kind: Kind,
    name: String,
}

/// A day with its holiday names, in the order of the definitions (dated ones first).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HolidayDay {
    /// Year, month and day.
    pub date: [i64; 3],
    /// The names of the holidays on this day.
    pub labels: Vec<String>,
}

/// The holidays and the work week.
#[derive(Clone, Debug)]
pub struct Calendar {
    items: Vec<Item>,
    env: Env,
    cache: std::cell::RefCell<Vec<(i64, Vec<HolidayDay>)>>,
    /// Start and end of the working day, in seconds of the day.
    hours: (i64, i64),
    nearest_later: bool,
}

/// The longest search for a working day, in days.
const SEARCH_DAYS: i64 = 4000;

fn date_of(text: &str, ctx: &Context, words: &WordTable) -> Option<(Option<i64>, i64, i64)> {
    // A year that differs between two leap years was not in the text.
    let first = parse_date_text_with(text, [2000, 1, 1], ctx, words, true).ok()?;
    let second = parse_date_text_with(text, [2004, 1, 1], ctx, words, true).ok()?;
    let (a, b) = (first.date, second.date);
    if a[1] != b[1] || a[2] != b[2] {
        return None;
    }
    Some(((a[0] == b[0]).then_some(a[0]), a[1], a[2]))
}

fn civil_of(text: &str, ctx: &Context, words: &WordTable) -> Option<Civil> {
    let (year, month, day) = date_of(text, ctx, words)?;
    Some([year?, month, day, 0, 0, 0])
}

/// A modifier that moves an event by dates alone: Easter, or a number of days or a weekday step.
fn is_inner_modifier(name: &str) -> bool {
    name == "easter"
        || (name.len() > 2
            && matches!(&name[..2], "fd" | "bd" | "pd" | "pt" | "nd" | "nt" | "wd")
            && name[2..].bytes().all(|b| b.is_ascii_digit()))
}

fn is_modifier(name: &str) -> bool {
    matches!(
        name,
        "ibd" | "nbd" | "dwd" | "iw1" | "iw2" | "iw3" | "iw4" | "iw5" | "iw6" | "iw7"
    ) || apply_modifier(name, &[2000, 1, 1, 0, 0, 0], &probe_env()).is_some()
}

fn read_recurrence(text: &str, ctx: &Context, words: &WordTable) -> Option<Kind> {
    let parts: Vec<&str> = text.split('*').collect();
    let (frequency, rest) = if parts.first()?.is_empty() {
        (format!("*{}", parts.get(1)?), parts.get(2..)?)
    } else {
        (format!("{}*{}", parts[0], parts.get(1)?), parts.get(2..)?)
    };
    let all: Vec<String> = rest
        .first()
        .map(|m| {
            m.split(',')
                .map(|t| t.trim().to_lowercase())
                .filter(|t| !t.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let split = all.iter().take_while(|m| is_inner_modifier(m)).count();
    let (inner, modifiers) = (all[..split].to_vec(), all[split..].to_vec());
    if !modifiers.iter().all(|m| is_modifier(m)) {
        return None;
    }
    let bounds = match (rest.get(2), rest.get(3)) {
        (Some(start), Some(end)) => civil_of(start, ctx, words).zip(civil_of(end, ctx, words)),
        _ => None,
    };
    let mut probe = Recurrence::new();
    let env = probe_env();
    probe.set_frequency(&frequency, &env).ok()?;
    if !inner.is_empty() {
        probe.set_modifiers(&[inner.join(",")]).ok()?;
    }
    Some(Kind::Recurring {
        frequency,
        inner,
        modifiers,
        bounds,
    })
}

fn probe_env() -> Env {
    Env {
        rules: crate::week::WeekRules::default(),
        now: [2040, 1, 1, 0, 0, 0],
        range: crate::settings::RepeatRange::None,
        zone: None,
        work_week: Env::MONDAY_TO_FRIDAY,
        tomorrow_first: true,
        holidays: None,
        search_limit: 100,
    }
}

fn year_start(year: i64) -> Civil {
    [year, 1, 1, 0, 0, 0]
}

fn year_end(year: i64) -> Civil {
    [year, 12, 31, 23, 59, 59]
}

impl Calendar {
    /// Builds a calendar from definitions and names. A definition that no form reads is skipped.
    /// `env` gives the work week and the settings of the recurrences.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/business.md#calendar-new` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn new(
        holidays: &[(String, String)],
        ctx: &Context,
        words: &WordTable,
        mut env: Env,
    ) -> Self {
        let (first, last) = ctx.business_week();
        let mut week = [false; 7];
        let mut day = usize::from(first);
        for _ in 0..7 {
            if (1..=7).contains(&day) {
                week[day - 1] = true;
            }
            if day == usize::from(last) {
                break;
            }
            day = day % 7 + 1;
        }
        env.work_week = week;
        let seconds = |t: crate::settings::TimeOfDay| {
            i64::from(t.hour) * 3600 + i64::from(t.minute) * 60 + i64::from(t.second)
        };
        let (start, end) = ctx.business_day();
        let hours = if ctx.all_hours() {
            (0, 86_400)
        } else {
            (seconds(start), seconds(end))
        };
        let mut items = Vec::new();
        for (definition, name) in holidays {
            let text = definition.trim();
            let kind = if text.contains('*') {
                read_recurrence(text, ctx, words)
            } else {
                date_of(text, ctx, words)
                    .map(|(year, month, day)| match year {
                        Some(y) => Kind::Dated([y, month, day]),
                        None => Kind::Yearly(month, day),
                    })
                    .or_else(|| {
                        // A written date that the date-only reader does not know.
                        let found = parse_instant(
                            text,
                            ctx,
                            words,
                            &crate::parse_text::Options {
                                holidays: true,
                                ..Default::default()
                            },
                        )
                        .ok()?;
                        let [y, m, d, ..] = found.fields;
                        Some(Kind::Dated([y, m, d]))
                    })
            };
            if let Some(kind) = kind {
                items.push(Item {
                    kind,
                    name: name.clone(),
                });
            }
        }
        Self {
            items,
            env,
            cache: std::cell::RefCell::new(Vec::new()),
            hours,
            nearest_later: ctx.nearest_prefers_later(),
        }
    }

    /// The start and the end of the working day, in seconds after midnight.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/business.md#calendar-hours` (definition).
    /// - Sources: none needed; see the method section.
    pub fn hours(&self) -> (i64, i64) {
        self.hours
    }

    /// The number of usable definitions.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/business.md#calendar-len` (definition).
    /// - Sources: none needed; see the method section.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether the calendar has no usable definition.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/business.md#calendar-is_empty` (definition).
    /// - Sources: none needed; see the method section.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Whether the working days of the week are the first days of the week, Monday first, with
    /// no gap: the week that the closed form of `add_business` counts.
    pub(crate) fn week_is_leading(&self) -> bool {
        let week = &self.env.work_week;
        let days = week.iter().take_while(|d| **d).count();
        days > 0 && week.iter().skip(days).all(|d| !*d)
    }

    fn weekday_working(&self, date: [i64; 3]) -> bool {
        calendar::weekday(date[0], date[1], date[2])
            .ok()
            .and_then(|w| usize::try_from(w).ok())
            .and_then(|w| self.env.work_week.get(w.wrapping_sub(1)).copied())
            .unwrap_or(false)
    }

    /// The days of the dated and yearly definitions and of the recurrences without modifier.
    fn base_days(&self, year: i64) -> Vec<[i64; 3]> {
        let mut days = Vec::new();
        for item in &self.items {
            match &item.kind {
                Kind::Dated(d) if d[0] == year => days.push(*d),
                Kind::Yearly(m, d)
                    if calendar::days_in_month(year, *m).is_ok_and(|n| i64::from(n) >= *d) =>
                {
                    days.push([year, *m, *d]);
                }
                Kind::Recurring { modifiers, .. } if modifiers.is_empty() => {
                    days.extend(
                        self.events(item, year, false)
                            .into_iter()
                            .map(|c| [c[0], c[1], c[2]]),
                    );
                }
                _ => {}
            }
        }
        days
    }

    fn base_working(&self, date: [i64; 3]) -> bool {
        self.weekday_working(date) && !self.base_days(date[0]).contains(&date)
    }

    /// The unmoved events of a recurrence inside one year.
    fn events(&self, item: &Item, year: i64, unclipped: bool) -> Vec<Civil> {
        let Kind::Recurring {
            frequency,
            inner,
            bounds,
            ..
        } = &item.kind
        else {
            return Vec::new();
        };
        let (mut low, mut high) = (year_start(year), year_end(year));
        if let Some((start, end)) = bounds {
            if unclipped {
                (low, high) = (*start, *end);
            } else {
                low = low.max(*start);
                high = high.min(*end);
            }
        }
        if low > high {
            return Vec::new();
        }
        let mut recurrence = Recurrence::new();
        if recurrence.set_frequency(frequency, &self.env).is_err() {
            return Vec::new();
        }
        if !inner.is_empty() && recurrence.set_modifiers(&[inner.join(",")]).is_err() {
            return Vec::new();
        }
        recurrence
            .dates(Some(low), Some(high), false, &self.env)
            .unwrap_or_default()
    }

    /// Applies the modifiers to one event. `None` when a filter refuses it.
    fn moved(&self, modifiers: &[String], event: Civil, index: usize) -> Option<[i64; 3]> {
        let mut date = [event[0], event[1], event[2]];
        let mut earlier_env: Option<Env> = None;
        for modifier in modifiers {
            match modifier.as_str() {
                "ibd" if !self.base_working(date) => return None,
                "nbd" if self.base_working(date) => return None,
                "dwd" => date = self.nearest_working(date),
                name if name.starts_with("iw") => {
                    let wanted = i64::from(name.as_bytes().get(2)? - b'0');
                    let day = calendar::weekday(date[0], date[1], date[2]).ok()?;
                    if i64::from(day) != wanted {
                        return None;
                    }
                }
                other => {
                    // The other modifiers count the definitions before this one as closed days.
                    let env = earlier_env.get_or_insert_with(|| {
                        let mut env = self.env.clone();
                        env.tomorrow_first = self.nearest_later;
                        env.holidays = Some(std::rc::Rc::new(Self {
                            items: self.items[..index].to_vec(),
                            env: self.env.clone(),
                            cache: std::cell::RefCell::new(Vec::new()),
                            hours: self.hours,
                            nearest_later: self.nearest_later,
                        }));
                        env
                    });
                    let civil = [date[0], date[1], date[2], 0, 0, 0];
                    let moved = apply_modifier(other, &civil, env)??;
                    date = [moved[0], moved[1], moved[2]];
                }
            }
        }
        Some(date)
    }

    fn nearest_working(&self, date: [i64; 3]) -> [i64; 3] {
        let Ok(number) = calendar::day_number(date[0], date[1], date[2]) else {
            return date;
        };
        for distance in 0..=400 {
            for step in [-distance, distance] {
                let Ok((y, m, d)) = calendar::date_of_day_number(number + step) else {
                    continue;
                };
                if self.base_working([y, m, d]) {
                    return [y, m, d];
                }
            }
        }
        date
    }

    /// The holidays of a year, by date.
    ///
    /// # Errors
    /// [`Error::DatesOutOfRange`] for a year outside 1 to 9999. Year 1 has no holiday.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/business.md#calendar-list` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn list(&self, year: i64) -> Result<Vec<HolidayDay>> {
        if let Some((_, days)) = self.cache.borrow().iter().find(|(y, _)| *y == year) {
            return Ok(days.clone());
        }
        let days = self.compute_list(year)?;
        let mut cache = self.cache.borrow_mut();
        if cache.len() > 64 {
            cache.clear();
        }
        cache.push((year, days.clone()));
        Ok(days)
    }

    fn compute_list(&self, year: i64) -> Result<Vec<HolidayDay>> {
        if !(1..=9999).contains(&year) {
            return Err(Error::DatesOutOfRange);
        }
        if year < 2 {
            return Ok(Vec::new());
        }
        let mut found: Vec<([i64; 3], bool, usize, String)> = Vec::new();
        let mut dated_names: Vec<&str> = Vec::new();
        for (index, item) in self.items.iter().enumerate() {
            if let Kind::Dated(d) = &item.kind {
                if d[0] == year && !dated_names.contains(&item.name.as_str()) {
                    dated_names.push(&item.name);
                    found.push((*d, false, index, item.name.clone()));
                }
            }
        }
        for (index, item) in self.items.iter().enumerate() {
            if !item.name.is_empty() && dated_names.contains(&item.name.as_str()) {
                continue;
            }
            match &item.kind {
                Kind::Yearly(m, d) => {
                    if calendar::days_in_month(year, *m).is_ok_and(|n| i64::from(n) >= *d) {
                        found.push(([year, *m, *d], true, index, item.name.clone()));
                    }
                }
                Kind::Recurring {
                    modifiers, bounds, ..
                } => {
                    let last = year + if bounds.is_some() { 2 } else { 1 };
                    if last > 9999 && (bounds.is_some() || !modifiers.is_empty()) {
                        continue;
                    }
                    for around in year - 1..=last.min(9999) {
                        for event in self.events(item, around, bounds.is_some()) {
                            if let Some(date) = self.moved(modifiers, event, index) {
                                if date[0] == year {
                                    found.push((date, true, index, item.name.clone()));
                                }
                            }
                        }
                    }
                }
                Kind::Dated(_) => {}
            }
        }
        found.sort_by_key(|a| (a.0, a.1, a.2));
        let mut days: Vec<HolidayDay> = Vec::new();
        for (date, _, _, name) in found {
            match days.last_mut() {
                Some(day) if day.date == date => day.labels.push(name),
                _ => days.push(HolidayDay {
                    date,
                    labels: vec![name],
                }),
            }
        }
        Ok(days)
    }

    /// The names of the holidays on a day. Empty for no holiday or a date out of range.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/business.md#calendar-labels_on` (definition).
    /// - Sources: none needed; see the method section.
    pub fn labels_on(&self, date: [i64; 3]) -> Vec<String> {
        self.list(date[0])
            .ok()
            .and_then(|days| days.into_iter().find(|d| d.date == date))
            .map(|d| d.labels)
            .unwrap_or_default()
    }

    /// Whether a day is a working day: a day of the work week without a holiday.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/business.md#calendar-is_working_day` (definition).
    /// - Sources: none needed; see the method section.
    pub fn is_working_day(&self, date: [i64; 3]) -> bool {
        self.weekday_working(date) && self.labels_on(date).is_empty()
    }

    /// Whether a moment is a working moment: a working day and, with `check_time`, a time inside
    /// the working hours (both ends count). Errors: [`Error::DatesOutOfRange`] for a bad date.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/business.md#calendar-is_working_moment` (definition).
    /// - Sources: none needed; see the method section.
    pub fn is_working_moment(&self, fields: [i64; 6], check_time: bool) -> Result<bool> {
        let date = [fields[0], fields[1], fields[2]];
        check_date(fields)?;
        if !self.is_working_day(date) {
            return Ok(false);
        }
        if !check_time {
            return Ok(true);
        }
        let second = day_second(fields);
        Ok(second >= self.hours.0 && second <= self.hours.1)
    }

    /// The day `days` after `date` (a negative number goes back).
    fn shifted(date: [i64; 3], days: i64) -> Result<[i64; 3]> {
        let number = calendar::day_number(date[0], date[1], date[2])?;
        let (y, m, d) =
            calendar::date_of_day_number(number.checked_add(days).ok_or(Error::DatesOutOfRange)?)?;
        if !(1..=9999).contains(&y) {
            return Err(Error::DatesOutOfRange);
        }
        Ok([y, m, d])
    }

    fn time_at(&self, date: [i64; 3], second: i64) -> [i64; 6] {
        [
            date[0],
            date[1],
            date[2],
            second / 3600 % 24,
            second / 60 % 60,
            second % 60,
        ]
    }

    /// The first working moment at or after `fields`. Without `check_time` only the day moves.
    /// Before the working hours the moment moves to the start; after them, to the start of the
    /// next working day. Errors: [`Error::DatesOutOfRange`] when no working
    /// day exists in the search range.
    fn adjusted(&self, fields: [i64; 6], check_time: bool) -> Result<[i64; 6]> {
        check_date(fields)?;
        let date = [fields[0], fields[1], fields[2]];
        let second = day_second(fields);
        let mut day = date;
        let mut time = second;
        if check_time && self.is_working_day(date) && second <= self.hours.1 {
            if second >= self.hours.0 {
                return Ok(fields);
            }
            return Ok(self.time_at(date, self.hours.0));
        }
        if !check_time && self.is_working_day(date) {
            return Ok(fields);
        }
        for _ in 0..SEARCH_DAYS {
            day = Self::shifted(day, 1)?;
            if self.is_working_day(day) {
                if check_time {
                    time = self.hours.0;
                }
                return Ok(self.time_at(day, time).map_time(fields, check_time));
            }
        }
        Err(Error::DatesOutOfRange)
    }

    /// Moves `offset` working days forward from the first working moment at or after `fields`.
    /// Errors: [`Error::DatesOutOfRange`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/business.md#calendar-next` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn next(&self, fields: [i64; 6], offset: u32, check_time: bool) -> Result<[i64; 6]> {
        let start = self.adjusted(fields, check_time)?;
        self.step(start, i64::from(offset), 1)
    }

    /// Moves `offset` working days back from the first working moment at or after `fields`.
    /// Offset 0 gives the same moment as [`Calendar::next`].
    /// Errors: [`Error::DatesOutOfRange`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/business.md#calendar-previous` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn previous(&self, fields: [i64; 6], offset: u32, check_time: bool) -> Result<[i64; 6]> {
        let start = self.adjusted(fields, check_time)?;
        self.step(start, i64::from(offset), -1)
    }

    fn step(&self, start: [i64; 6], count: i64, direction: i64) -> Result<[i64; 6]> {
        let mut day = [start[0], start[1], start[2]];
        let mut left = count;
        let mut looked = 0;
        while left > 0 {
            day = Self::shifted(day, direction)?;
            if self.is_working_day(day) {
                left -= 1;
                looked = 0;
            } else {
                looked += 1;
                if looked > SEARCH_DAYS {
                    return Err(Error::DatesOutOfRange);
                }
            }
        }
        Ok([day[0], day[1], day[2], start[3], start[4], start[5]])
    }

    /// The working day nearest to `fields`, with the time of day unchanged. A tie goes to the
    /// later day when `later` is true (`None`: the setting `NearestPrefersLater`).
    /// Errors: [`Error::DatesOutOfRange`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/business.md#calendar-nearest` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn nearest(&self, fields: [i64; 6], later: Option<bool>) -> Result<[i64; 6]> {
        check_date(fields)?;
        let date = [fields[0], fields[1], fields[2]];
        if self.is_working_day(date) {
            return Ok(fields);
        }
        let later = later.unwrap_or(self.nearest_later);
        let at = |days: i64| {
            Self::shifted(date, days)
                .ok()
                .filter(|d| self.is_working_day(*d))
        };
        for distance in 1..=SEARCH_DAYS {
            let (after, before) = (at(distance), at(-distance));
            let found = if later {
                after.or(before)
            } else {
                before.or(after)
            };
            if let Some(d) = found {
                return Ok([d[0], d[1], d[2], fields[3], fields[4], fields[5]]);
            }
        }
        Err(Error::DatesOutOfRange)
    }
}

fn day_second(fields: [i64; 6]) -> i64 {
    fields[3] * 3600 + fields[4] * 60 + fields[5]
}

fn check_date(fields: [i64; 6]) -> Result<()> {
    if calendar::is_valid_date_time(
        fields[0], fields[1], fields[2], fields[3], fields[4], fields[5],
    ) {
        Ok(())
    } else {
        Err(Error::DatesOutOfRange)
    }
}

trait MapTime {
    fn map_time(self, original: [i64; 6], check_time: bool) -> Self;
}

impl MapTime for [i64; 6] {
    /// Without `check_time` the time of day of the original stays.
    fn map_time(self, original: [i64; 6], check_time: bool) -> Self {
        if check_time {
            self
        } else {
            [
                self[0],
                self[1],
                self[2],
                original[3],
                original[4],
                original[5],
            ]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calendar(rows: &[(&str, &str)]) -> Calendar {
        let rows: Vec<(String, String)> = rows
            .iter()
            .map(|(d, n)| ((*d).to_owned(), (*n).to_owned()))
            .collect();
        Calendar::new(&rows, &Context::fixed(), &WordTable::english(), probe_env())
    }

    #[test]
    fn a_year_outside_the_range_is_a_typed_error() {
        let c = calendar(&[("Jun 16", "A")]);
        for year in [0, -1, 10_000, i64::MIN, i64::MAX] {
            assert_eq!(c.list(year), Err(Error::DatesOutOfRange));
        }
        assert_eq!(c.list(1), Ok(Vec::new()));
    }

    #[test]
    fn unusable_definitions_are_skipped_without_panic() {
        let c = calendar(&[
            ("sometime soon", "A"),
            ("", "B"),
            ("*", "C"),
            ("1*", "D"),
            ("1*7:0:4:0:0:0*bogus", "E"),
            ("**", "F"),
        ]);
        assert!(c.is_empty());
        assert!(c.list(2040).unwrap().is_empty());
    }

    #[test]
    fn a_yearly_leap_day_exists_only_in_a_leap_year() {
        let c = calendar(&[("Feb 29", "Leap")]);
        assert!(c.list(2039).unwrap().is_empty());
        assert_eq!(c.list(2040).unwrap()[0].date, [2040, 2, 29]);
    }

    #[test]
    fn a_dated_name_replaces_a_yearly_name() {
        let c = calendar(&[("Jun 12 2040", "Fair"), ("Jul 20", "Fair")]);
        assert_eq!(c.list(2040).unwrap()[0].date, [2040, 6, 12]);
        assert_eq!(c.list(2041).unwrap()[0].date, [2041, 7, 20]);
    }

    #[test]
    fn a_moved_holiday_crosses_the_year_boundary() {
        let c = calendar(&[("1*1:0:1:0:0:0*DWD", "Observed")]);
        assert_eq!(c.list(2044).unwrap()[0].date, [2044, 1, 1]);
        assert_eq!(c.list(2045).unwrap()[0].date, [2045, 1, 2]);
    }

    #[test]
    fn working_moments_next_previous_and_nearest_move_over_holidays() {
        let c = calendar(&[("Mar 5", "A"), ("Mar 6", "B")]);
        let at = [2040, 3, 3, 10, 0, 0];
        assert_eq!(c.next(at, 0, false), Ok([2040, 3, 7, 10, 0, 0]));
        assert_eq!(c.next(at, 1, true), Ok([2040, 3, 8, 9, 0, 0]));
        assert_eq!(c.previous(at, 1, false), Ok([2040, 3, 2, 10, 0, 0]));
        assert_eq!(c.nearest(at, Some(false)), Ok([2040, 3, 2, 10, 0, 0]));
        assert_eq!(c.is_working_moment([2040, 3, 7, 17, 0, 1], true), Ok(false));
        assert_eq!(c.is_working_moment([2040, 3, 7, 17, 0, 0], true), Ok(true));
    }

    #[test]
    fn a_bad_date_is_a_typed_error_in_the_business_moves() {
        let c = calendar(&[]);
        for bad in [
            [0, 1, 1, 0, 0, 0],
            [2040, 13, 1, 0, 0, 0],
            [10_000, 1, 1, 0, 0, 0],
        ] {
            assert_eq!(c.next(bad, 1, true), Err(Error::DatesOutOfRange));
            assert_eq!(c.previous(bad, 0, false), Err(Error::DatesOutOfRange));
            assert_eq!(c.nearest(bad, None), Err(Error::DatesOutOfRange));
            assert_eq!(c.is_working_moment(bad, true), Err(Error::DatesOutOfRange));
        }
        assert_eq!(
            c.next([9999, 12, 31, 10, 0, 0], u32::MAX, false),
            Err(Error::DatesOutOfRange)
        );
        assert_eq!(
            c.previous([1, 1, 1, 10, 0, 0], 5, false),
            Err(Error::DatesOutOfRange)
        );
    }
}

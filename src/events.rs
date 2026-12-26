//! Named events: at an instant, on a day or in an interval, and their total durations.
//!
//! An [`EventSet`] holds event definitions with names. A definition has one or two parts
//! separated by `;`:
//!
//! * a date with a year (`2040-03-05`) or without (`Mar 5`, one event in each year); with a time
//!   of day (`2040-03-01 10:00`, `Mar 13 at 14:00`) the event lasts one hour, without it one day;
//! * a start and an end of the same kind (both with or both without a year); an end without a
//!   time is the end of that day, an end with a time is that second;
//! * a start and a length in words (`2 hours`);
//! * a recurrence (`1*3:0:12:9:0:0`) with an optional length `H:M:S` or in words (one hour
//!   without it); a recurrence with a range (`FREQUENCY*MODIFIERS*RANGE*START*END`, both
//!   dates) and no length has no start: its events end one hour after the occurrence in the range.
//!
//! Decisions where the scenarios are silent: a definition that no form reads is skipped; the
//! modifiers of a recurrence are not read; times are civil seconds without a zone; a list
//! of changes with an event that has no start holds only its first state; a state change at the
//! end of a span is not listed, except in `with_clock_lengths` sets, where it is; a span of more than 200 years is an error.

use crate::calendar;
use crate::error::{Error, Result};
use crate::interval::{Interval, ParseOptions, Schedule};
use crate::language::WordTable;
use crate::parse::parse_date_text_with;
use crate::parse_text::read_time_text;
use crate::recurrence::{Civil, Env, Recurrence};
use crate::settings::Context;
use std::collections::BTreeMap;

const MAX_YEARS: i64 = 200;
const MAX_EVENTS: usize = 100_000;
const HOUR: i64 = 3600;
const DAY: i64 = 86_400;

/// A date and, maybe, a time of day.
#[derive(Clone, Copy, Debug)]
struct Point {
    year: Option<i64>,
    month: i64,
    day: i64,
    time: Option<[i64; 3]>,
}

#[derive(Clone, Debug)]
enum End {
    Default,
    Point(Point),
    Length(i64),
}

#[derive(Clone, Debug)]
enum Shape {
    Dated(Point, End),
    Recurring {
        frequency: String,
        bounds: Option<(Civil, Civil)>,
        length: Option<i64>,
    },
}

/// One event in a span. `start` is `None` for an event without a start. Seconds count from
/// 1970-01-01 00:00:00 without a zone; `end` is the last second of the event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    /// First second, or `None`.
    pub start: Option<i64>,
    /// Last second.
    pub end: i64,
    /// The name.
    pub name: String,
}

/// The names that are active from a time on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    /// The time of the change, or `None` for an event without a start.
    pub time: Option<i64>,
    /// The active names.
    pub names: Vec<String>,
}

/// The events of a session.
#[derive(Clone, Debug)]
pub struct EventSet {
    items: Vec<(Shape, String)>,
    env: Env,
    /// Whether a state change exactly at the end of a span is listed (the `edge-business` reading).
    closed_span: bool,
}

fn point_of(text: &str, ctx: &Context, words: &WordTable) -> Option<Point> {
    let text = text.trim();
    let date = |t: &str| -> Option<(Option<i64>, i64, i64)> {
        // A year that differs between two leap years was not in the text.
        let a = parse_date_text_with(t, [2000, 1, 1], ctx, words, true)
            .ok()?
            .date;
        let b = parse_date_text_with(t, [2004, 1, 1], ctx, words, true)
            .ok()?
            .date;
        if a[1] != b[1] || a[2] != b[2] {
            return None;
        }
        Some(((a[0] == b[0]).then_some(a[0]), a[1], a[2]))
    };
    if let Some((year, month, day)) = date(text) {
        return Some(Point {
            year,
            month,
            day,
            time: None,
        });
    }
    let (date_part, time_part) = match text.rsplit_once(" at ") {
        Some(parts) => parts,
        None => match text.rsplit_once(char::is_whitespace) {
            Some(parts) => parts,
            // The dashed form: a date, a dash, then the clock (2040-06-01-10:00:00).
            None => text.rsplit_once('-')?,
        },
    };
    if !time_part.contains(':') {
        return None;
    }
    let time = read_time_text(time_part.trim()).ok()?;
    let (year, month, day) = date(date_part.trim())?;
    Some(Point {
        year,
        month,
        day,
        time: Some(time),
    })
}

fn clock_length(text: &str) -> Option<i64> {
    let parts: Vec<&str> = text.trim().split(':').collect();
    if parts.len() != 3 || !parts.iter().all(|p| !p.is_empty() && p.len() < 10) {
        return None;
    }
    let mut numbers = Vec::new();
    for part in &parts {
        if !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        numbers.push(part.parse::<i64>().ok()?);
    }
    let seconds = numbers[0] * HOUR + numbers[1] * 60 + numbers[2];
    (seconds > 0).then_some(seconds)
}

/// A length as `+Y:M:W:D:H:M:S` (years and months must be zero).
fn field_length(text: &str) -> Option<i64> {
    let fields: Vec<&str> = text.trim().strip_prefix('+')?.split(':').collect();
    // The short form `+H:M:S` counts hours, minutes and seconds.
    let fields = if fields.len() == 3 {
        let mut long = vec!["0"; 4];
        long.extend(fields);
        long
    } else {
        fields
    };
    if fields.len() != 7 || !fields.iter().all(|f| !f.is_empty() && f.len() < 10) {
        return None;
    }
    let mut n = [0i64; 7];
    for (slot, field) in n.iter_mut().zip(&fields) {
        if !field.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *slot = field.parse().ok()?;
    }
    if n[0] != 0 || n[1] != 0 {
        return None;
    }
    let seconds = n[2] * 7 * DAY + n[3] * DAY + n[4] * HOUR + n[5] * 60 + n[6];
    (seconds > 0).then_some(seconds)
}

fn word_length(text: &str) -> Option<i64> {
    if !text.chars().any(char::is_alphabetic) {
        return None;
    }
    let interval = Interval::parse(
        text.trim(),
        &ParseOptions::default(),
        &Schedule::standard_week(),
    )
    .ok()?;
    let seconds = i64::try_from(interval.length_seconds(&Schedule::standard_week())).ok()?;
    (seconds > 0 && seconds <= 100 * 366 * DAY).then_some(seconds)
}

fn civil_point(text: &str, ctx: &Context, words: &WordTable) -> Option<Civil> {
    let point = point_of(text, ctx, words)?;
    let [h, m, s] = point.time.unwrap_or([0, 0, 0]);
    Some([point.year?, point.month, point.day, h, m, s])
}

fn read_shape(
    definition: &str,
    ctx: &Context,
    words: &WordTable,
    clock_lengths: bool,
) -> Option<Shape> {
    let parts: Vec<&str> = definition.split(';').map(str::trim).collect();
    let first = *parts.first()?;
    if parts.len() > 2 {
        return None;
    }
    if first.contains('*') {
        let pieces: Vec<&str> = first.split('*').collect();
        let (frequency, rest) = if pieces.first()?.is_empty() {
            (format!("*{}", pieces.get(1)?), pieces.get(2..)?)
        } else {
            (
                format!("{}*{}", pieces[0], pieces.get(1)?),
                pieces.get(2..)?,
            )
        };
        let bounds = match (rest.get(2), rest.get(3)) {
            (Some(a), Some(b)) => civil_point(a, ctx, words).zip(civil_point(b, ctx, words)),
            _ => None,
        };
        let length = match parts.get(1) {
            None => None,
            Some(text) => Some(
                clock_length(text)
                    .or_else(|| field_length(text))
                    .or_else(|| word_length(text))?,
            ),
        };
        return Some(Shape::Recurring {
            frequency,
            bounds,
            length,
        });
    }
    let start = point_of(first, ctx, words)?;
    let end = match parts.get(1) {
        None => End::Default,
        Some(text) => match point_of(text, ctx, words) {
            Some(end) if end.year.is_some() == start.year.is_some() => End::Point(end),
            Some(_) => return None,
            None => End::Length(
                clock_length(text)
                    .filter(|_| clock_lengths)
                    .or_else(|| field_length(text))
                    .or_else(|| word_length(text))?,
            ),
        },
    };
    Some(Shape::Dated(start, end))
}

fn seconds_of(c: &Civil) -> Option<i64> {
    calendar::epoch_seconds(c[0], c[1], c[2], c[3], c[4], c[5]).ok()
}

fn instance(start: Point, end: &End, year: i64) -> Option<(i64, i64)> {
    let [h, m, s] = start.time.unwrap_or([0, 0, 0]);
    let first = seconds_of(&[year, start.month, start.day, h, m, s])?;
    let last = match end {
        End::Default => {
            first
                + if start.time.is_some() {
                    HOUR
                } else {
                    DAY - (h * HOUR + m * 60 + s)
                }
                - 1
        }
        End::Length(length) => first + length - 1,
        End::Point(p) => {
            let year = p.year.unwrap_or(year);
            match p.time {
                Some([h, m, s]) => seconds_of(&[year, p.month, p.day, h, m, s])?,
                None => seconds_of(&[year, p.month, p.day, 23, 59, 59])?,
            }
        }
    };
    (last >= first).then_some((first, last))
}

impl EventSet {
    /// Reads the definitions; a definition that no form reads is skipped. `env` gives the
    /// settings of the recurrences.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/events.md#eventset-new` (definition).
    /// - Sources: none needed; see the method section.
    #[must_use]
    pub fn new(events: &[(String, String)], ctx: &Context, words: &WordTable, env: Env) -> Self {
        Self::build(events, ctx, words, env, false)
    }

    /// Like [`EventSet::new`]; a start with a length `H:M:S` (`2040-06-01 10:00:00 ; 2:00:00`)
    /// is also read. The scenarios of `zones-business` skip such a definition, those of
    /// `edge-business` read it (see `docs/DIFFERENCES.md`, DL-61).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/events.md#eventset-with_clock_lengths` (definition).
    /// - Sources: none needed; see the method section.
    #[must_use]
    pub fn with_clock_lengths(
        events: &[(String, String)],
        ctx: &Context,
        words: &WordTable,
        env: Env,
    ) -> Self {
        Self::build(events, ctx, words, env, true)
    }

    fn build(
        events: &[(String, String)],
        ctx: &Context,
        words: &WordTable,
        env: Env,
        clock_lengths: bool,
    ) -> Self {
        let items = events
            .iter()
            .filter_map(|(definition, name)| {
                read_shape(definition, ctx, words, clock_lengths).map(|shape| (shape, name.clone()))
            })
            .collect();
        Self {
            items,
            env,
            closed_span: clock_lengths,
        }
    }

    /// The number of usable definitions.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/events.md#eventset-len` (definition).
    /// - Sources: none needed; see the method section.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether no definition is usable.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/events.md#eventset-is_empty` (definition).
    /// - Sources: none needed; see the method section.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The events that touch the span `from` to `to` (inclusive), ordered by start (an event
    /// without a start last), end and name.
    ///
    /// # Errors
    /// [`Error::DatesOutOfRange`] for a span of more than 200 years, a span outside the years
    /// 1 to 9999, or more events than the limit.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/events.md#eventset-events` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn events(&self, from: i64, to: i64) -> Result<Vec<Event>> {
        let (from, to) = if from <= to { (from, to) } else { (to, from) };
        let (low, high) = (
            calendar::civil_from_epoch(from)?,
            calendar::civil_from_epoch(to)?,
        );
        if high[0] - low[0] > MAX_YEARS {
            return Err(Error::DatesOutOfRange);
        }
        let mut found: Vec<Event> = Vec::new();
        for (shape, name) in &self.items {
            let mut push = |start: Option<i64>, end: i64| {
                if end >= from && start.is_none_or(|s| s <= to) {
                    found.push(Event {
                        start,
                        end,
                        name: name.clone(),
                    });
                }
            };
            match shape {
                Shape::Dated(start, end) => {
                    let years = match start.year {
                        Some(y) => y..=y,
                        None => (low[0] - 1).max(1)..=high[0],
                    };
                    for year in years {
                        if let Some((s, e)) = instance(*start, end, year) {
                            push(Some(s), e);
                        }
                    }
                }
                Shape::Recurring {
                    frequency,
                    bounds,
                    length,
                } => {
                    let mut recurrence = Recurrence::new();
                    if recurrence.set_frequency(frequency, &self.env).is_err() {
                        continue;
                    }
                    let span = length.unwrap_or(HOUR);
                    let (lo, hi) = match (bounds, length) {
                        (Some((a, b)), None) => (*a, *b),
                        _ => {
                            let early = calendar::civil_from_epoch(
                                (from - span - DAY).max(calendar::MIN_EPOCH_SECONDS),
                            )?;
                            let (mut lo, mut hi) = (early, high);
                            if let Some((a, b)) = bounds {
                                lo = lo.max(*a);
                                hi = hi.min(*b);
                            }
                            (lo, hi)
                        }
                    };
                    if lo > hi {
                        continue;
                    }
                    let dates = recurrence
                        .dates(Some(lo), Some(hi), false, &self.env)
                        .unwrap_or_default();
                    for date in dates {
                        let Some(s) = seconds_of(&date) else { continue };
                        if bounds.is_some() && length.is_none() {
                            push(None, s + span - 1);
                        } else {
                            push(Some(s), s + span - 1);
                        }
                    }
                }
            }
            if found.len() > MAX_EVENTS {
                return Err(Error::DatesOutOfRange);
            }
        }
        found.sort_by(|a, b| {
            (a.start.is_none(), a.start, a.end, &a.name).cmp(&(
                b.start.is_none(),
                b.start,
                b.end,
                &b.name,
            ))
        });
        Ok(found)
    }

    /// The events at one second.
    ///
    /// # Errors
    /// As [`EventSet::events`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/events.md#eventset-at_instant` (definition).
    /// - Sources: none needed; see the method section.
    pub fn at_instant(&self, at: i64) -> Result<Vec<Event>> {
        self.events(at, at)
    }

    /// The changes of the active names in the span `from` to `to`. The first state is at the
    /// start of the span; an empty list means no event touches the span.
    ///
    /// # Errors
    /// As [`EventSet::events`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/events.md#eventset-states` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn states(&self, from: i64, to: i64) -> Result<Vec<State>> {
        let (from, to) = if from <= to { (from, to) } else { (to, from) };
        let events = self.events(from, to)?;
        if events.is_empty() {
            return Ok(Vec::new());
        }
        let names_at = |t: i64| -> Vec<String> {
            let mut names: Vec<String> = Vec::new();
            for e in &events {
                if e.start.is_none_or(|s| s <= t) && t <= e.end && !names.contains(&e.name) {
                    names.push(e.name.clone());
                }
            }
            names
        };
        let mut points: Vec<i64> = Vec::new();
        for e in &events {
            for t in [e.start, e.end.checked_add(1)].into_iter().flatten() {
                if t > from && (t < to || (self.closed_span && t == to)) {
                    points.push(t);
                }
            }
        }
        points.sort_unstable();
        points.dedup();
        let open = events.iter().any(|e| e.start.is_none() && e.end >= from);
        let mut states = vec![State {
            time: if open { None } else { Some(from) },
            names: names_at(from),
        }];
        if open {
            // The scenarios list only the first state when an event has no start.
            return Ok(states);
        }
        for t in points {
            states.push(State {
                time: Some(t),
                names: names_at(t),
            });
        }
        Ok(states)
    }

    /// The total seconds of the span `from` to `to` for each name (`combined` false) or each
    /// combination of names joined with `+` (`combined` true).
    ///
    /// # Errors
    /// As [`EventSet::events`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/events.md#eventset-totals` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn totals(&self, from: i64, to: i64, combined: bool) -> Result<BTreeMap<String, i64>> {
        let (from, to) = if from <= to { (from, to) } else { (to, from) };
        let states = self.states(from, to)?;
        let mut totals = BTreeMap::new();
        for (index, state) in states.iter().enumerate() {
            let begin = if index == 0 {
                from
            } else {
                state.time.unwrap_or(from)
            };
            let finish = states
                .get(index + 1)
                .and_then(|next| next.time)
                .unwrap_or(to);
            let seconds = finish - begin;
            if seconds <= 0 || (state.names.is_empty() && !combined) {
                continue;
            }
            if combined {
                *totals.entry(state.names.join("+")).or_insert(0) += seconds;
            } else {
                for name in &state.names {
                    *totals.entry(name.clone()).or_insert(0) += seconds;
                }
            }
        }
        Ok(totals)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(defs: &[(&str, &str)]) -> EventSet {
        let pairs: Vec<(String, String)> = defs
            .iter()
            .map(|(d, n)| ((*d).to_owned(), (*n).to_owned()))
            .collect();
        let env = Env {
            rules: crate::week::WeekRules::default(),
            now: [2040, 2, 28, 10, 20, 30],
            range: crate::settings::RepeatRange::None,
            zone: None,
            work_week: Env::MONDAY_TO_FRIDAY,
            tomorrow_first: true,
            holidays: None,
            search_limit: 100,
        };
        EventSet::new(&pairs, &Context::fixed(), &WordTable::english(), env)
    }

    fn at(y: i64, m: i64, d: i64, h: i64) -> i64 {
        calendar::epoch_seconds(y, m, d, h, 0, 0).unwrap()
    }

    #[test]
    fn unusable_definitions_are_skipped() {
        let events = set(&[("whenever", "a"), ("a ; b ; c", "b"), ("2040-03-01", "c")]);
        assert_eq!(events.len(), 1);
    }

    #[test]
    fn an_hour_event_has_inclusive_endpoints() {
        let events = set(&[("2040-03-01 10:00", "x")]);
        assert!(
            events
                .at_instant(at(2040, 3, 1, 9) + 3599)
                .unwrap()
                .is_empty()
        );
        assert_eq!(events.at_instant(at(2040, 3, 1, 10)).unwrap().len(), 1);
        assert_eq!(
            events.at_instant(at(2040, 3, 1, 10) + 3599).unwrap().len(),
            1
        );
        assert!(events.at_instant(at(2040, 3, 1, 11)).unwrap().is_empty());
    }

    #[test]
    fn totals_count_each_name_and_each_combination() {
        let events = set(&[("Mar 1", "Day"), ("2040-03-01 10:00", "Hour")]);
        let (from, to) = (at(2040, 3, 1, 0), at(2040, 3, 2, 0));
        let single = events.totals(from, to, false).unwrap();
        assert_eq!(single["Day"], 86_400);
        assert_eq!(single["Hour"], 3600);
        let both = events.totals(from, to, true).unwrap();
        assert_eq!(both["Day+Hour"], 3600);
        assert_eq!(both["Day"], 86_400 - 3600);
    }

    #[test]
    fn a_span_outside_the_years_or_too_long_is_a_typed_error() {
        let events = set(&[("Mar 1", "Day")]);
        assert_eq!(events.events(i64::MIN, 0), Err(Error::SetInvalidArguments));
        assert_eq!(
            events.events(at(2040, 1, 1, 0), at(2400, 1, 1, 0)),
            Err(Error::DatesOutOfRange)
        );
        assert!(events.states(i64::MAX, i64::MAX).is_err());
        assert!(events.totals(i64::MIN, i64::MAX, true).is_err());
    }

    #[test]
    fn a_range_without_a_length_has_no_start() {
        let events = set(&[("1*4:0:3:9:0:0***2040-01-01*2040-12-31", "R")]);
        let found = events
            .events(at(2040, 3, 1, 0), at(2040, 3, 31, 0))
            .unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].start, None);
    }
}

#[cfg(test)]
mod dashed_tests {
    use super::*;

    #[test]
    fn a_dashed_date_and_clock_is_a_point_and_junk_is_not() {
        let ctx = Context::fixed();
        let words = WordTable::english();
        let p = point_of("2040-06-01-10:00:00", &ctx, &words).expect("point");
        assert_eq!(p.time, Some([10, 0, 0]));
        assert!(point_of("2040-06-01-zz:00", &ctx, &words).is_none());
        assert!(point_of("-", &ctx, &words).is_none());
    }
}

#[cfg(test)]
mod length_tests {
    use super::*;

    #[test]
    fn short_and_clock_lengths_are_read_and_junk_is_not() {
        assert_eq!(field_length("+1:00:00"), Some(HOUR));
        assert_eq!(field_length("+1:00"), None);
        assert_eq!(field_length("+x:00:00"), None);
        assert_eq!(clock_length("2:00:00"), Some(2 * HOUR));
        assert_eq!(clock_length("0:00:00"), None);
    }

    #[test]
    fn states_list_sorted_names_and_the_change_at_the_end_of_the_span() {
        let ctx = Context::fixed();
        let defs = vec![
            ("2040-06-01 10:00:00 ; 2:00:00".to_owned(), "Zed".to_owned()),
            ("2040-06-01 10:00:00 ; 2 hours".to_owned(), "Abe".to_owned()),
            (
                "2040-06-01 12:00:00 ; +1:00:00".to_owned(),
                "Noon".to_owned(),
            ),
        ];
        let words = WordTable::english();
        let env = crate::recurrence::Env {
            rules: Default::default(),
            now: [2040, 1, 1, 0, 0, 0],
            range: crate::settings::RepeatRange::None,
            zone: None,
            work_week: crate::recurrence::Env::MONDAY_TO_FRIDAY,
            tomorrow_first: true,
            holidays: None,
            search_limit: 100,
        };
        let set = EventSet::with_clock_lengths(&defs, &ctx, &words, env);
        assert_eq!(set.len(), 3);
        let from = calendar::epoch_seconds(2040, 6, 1, 11, 30, 0).unwrap();
        let to = calendar::epoch_seconds(2040, 6, 1, 12, 0, 0).unwrap();
        let states = set.states(from, to).unwrap();
        assert_eq!(states.len(), 2);
        assert_eq!(states[0].names, vec!["Abe".to_owned(), "Zed".to_owned()]);
        assert_eq!(states[1].names, vec!["Noon".to_owned()]);
    }
}

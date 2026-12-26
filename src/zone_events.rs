//! Events: a definition and a name. An event has a start and a length.
//!
//! A definition is `DATE` or `DATE ; LENGTH`. A `DATE` without a clock time is a whole day. A
//! `DATE` with a clock time and no length lasts one hour. A `LENGTH` is a whole number and a unit
//! word (`second`, `minute`, `hour`, `day`, `week`, singular or plural, English). A definition
//! that no form reads is skipped. The end of an event is inclusive in the shown records: an event
//! from 10:00 for one hour ends at 10:59:59.

use crate::date_set::DateValue;
use crate::language::WordTable;
use crate::parse_text::{Options, parse_instant};
use crate::settings::Context;
use crate::zone::period::{epoch_from_fields, fields_of};

/// One event. `end` is the first second after the event. Times are local seconds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    /// First second.
    pub start: i64,
    /// First second after the event.
    pub end: i64,
    /// The name.
    pub name: String,
}

fn length_seconds(text: &str) -> Option<i64> {
    let mut words = text.split_whitespace();
    let amount: i64 = words.next()?.parse().ok()?;
    let unit = words.next()?.to_ascii_lowercase();
    if words.next().is_some() || amount <= 0 {
        return None;
    }
    let unit = unit.strip_suffix('s').unwrap_or(&unit);
    let each = match unit {
        "second" => 1,
        "minute" => 60,
        "hour" => 3600,
        "day" => 86_400,
        "week" => 604_800,
        _ => return None,
    };
    amount.checked_mul(each)
}

/// The events of a list of definitions, in the order of the list.
///
/// # References
///
/// - Method: `docs/methods/zone_events.md#load` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: event text form set by the scenarios; no published source
pub fn load(definitions: &[(String, String)], ctx: &Context, words: &WordTable) -> Vec<Event> {
    definitions
        .iter()
        .filter_map(|(definition, name)| {
            let (date, length) = match definition.split_once(';') {
                Some((d, l)) => (d.trim(), Some(l.trim())),
                None => (definition.trim(), None),
            };
            let parsed = parse_instant(date, ctx, words, &Options::default()).ok()?;
            let fields = DateValue::from_parsed(&parsed).ok()?.fields();
            let has_clock = date.contains(':');
            let (start, span) = if has_clock {
                let span = match length {
                    Some(l) => length_seconds(l)?,
                    None => 3600,
                };
                (epoch_from_fields(&fields).ok()?, span)
            } else {
                let midnight = [fields[0], fields[1], fields[2], 0, 0, 0];
                let span = match length {
                    Some(l) => length_seconds(l)?,
                    None => 86_400,
                };
                (epoch_from_fields(&midnight).ok()?, span)
            };
            Some(Event {
                start,
                end: start.checked_add(span)?,
                name: name.clone(),
            })
        })
        .collect()
}

/// The events that are active at a local time, in the order of definition.
///
/// # References
///
/// - Method: `docs/methods/zone_events.md#active_at` (definition).
/// - Sources: none needed; see the method section.
pub fn active_at(events: &[Event], time: i64) -> Vec<&Event> {
    events
        .iter()
        .filter(|e| e.start <= time && time < e.end)
        .collect()
}

/// The names of the active events at each time where the set changes, from `from` through `to`
/// (both inclusive). The first entry is at `from`; an empty first set gives no entry.
///
/// # References
///
/// - Method: `docs/methods/zone_events.md#changes` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
pub fn changes(events: &[Event], from: i64, to: i64) -> Vec<(i64, Vec<String>)> {
    let mut times: Vec<i64> = vec![from];
    for e in events {
        for t in [e.start, e.end] {
            if t > from && t <= to {
                times.push(t);
            }
        }
    }
    times.sort_unstable();
    times.dedup();
    let mut previous: Vec<String> = Vec::new();
    let mut result = Vec::new();
    for t in times {
        let names: Vec<String> = active_at(events, t)
            .iter()
            .map(|e| e.name.clone())
            .collect();
        if names != previous {
            result.push((t, names.clone()));
        }
        previous = names;
    }
    result
}

/// The local seconds of a field list; `None` for fields that do not exist.
///
/// # References
///
/// - Method: `docs/methods/zone_events.md#seconds_of` (definition).
/// - Sources: none needed; see the method section.
pub fn seconds_of(fields: [i64; 6]) -> Option<i64> {
    epoch_from_fields(&fields).ok()
}

/// The fields of local seconds.
///
/// # References
///
/// - Method: `docs/methods/zone_events.md#fields_from` (definition).
/// - Sources: none needed; see the method section.
pub fn fields_from(seconds: i64) -> [i64; 6] {
    fields_of(seconds)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn events() -> Vec<Event> {
        let rows = [
            ("Mar 1", "Day"),
            ("2040-03-01 10:00", "Hour"),
            ("2040-03-01 13:00 ; 2 hours", "Two"),
            ("bogus", "Skipped"),
            ("2040-03-01 13:00 ; 2 parsecs", "Skipped"),
        ]
        .map(|(d, n)| (d.to_owned(), n.to_owned()));
        load(&rows, &Context::fixed(), &WordTable::english())
    }

    #[test]
    fn definitions_have_whole_day_hour_and_length() {
        let e = events();
        assert_eq!(e.len(), 3);
        assert_eq!(e[0].end - e[0].start, 86_400);
        assert_eq!(e[1].end - e[1].start, 3600);
        assert_eq!(e[2].end - e[2].start, 7200);
    }

    #[test]
    fn changes_list_each_new_set() {
        let e = events();
        let day = e[0].start;
        let got = changes(&e, day, day + 86_399);
        assert_eq!(got.len(), 5);
        assert_eq!(got[1].1, vec!["Day".to_owned(), "Hour".to_owned()]);
        assert!(changes(&e, 0, 10).is_empty());
        assert!(changes(&e, 10, 0).is_empty() || changes(&e, 10, 0).len() <= 1);
    }
}

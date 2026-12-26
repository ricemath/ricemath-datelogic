//! Operations of the family `scripted-cases`: a script of actions on named values.
//!
//! The script replays in one fresh process. Actions that the library items support are
//! answered here; the other actions give a rejected record.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::Error;
use ricemath_datelogic::lifecycle::Kind;
use ricemath_datelogic::lifecycle::{Item, ItemKind, Via};
use ricemath_datelogic::lifecycle::{PatternReply, ValueItem};
use ricemath_datelogic::recurrence::{Civil, Field, shown};
use ricemath_datelogic::zone::{convert, period};
use std::collections::HashMap;

/// The operations of this family.
pub const OPERATIONS: Operations = &[("script.run", run as Handler)];

fn reply(value: Json) -> Json {
    Json::Object(vec![("reply".to_owned(), value)])
}

fn rejected() -> Json {
    Json::Object(vec![("rejected".to_owned(), Json::Bool(true))])
}

fn status<T>(result: ricemath_datelogic::Result<T>) -> Json {
    reply(Json::Int(i64::from(result.is_err())))
}

fn setting_text(json: &Json) -> Option<String> {
    match json {
        Json::Int(n) => Some(n.to_string()),
        Json::Text(t) => Some(t.clone()),
        _ => None,
    }
}

/// Calls the handler of another family and gives its value, or `null` for a rejection.
fn delegate(family: &str, operation: &str, members: Vec<(String, Json)>) -> Json {
    let request = Json::Object(members);
    match crate::table::lookup(family, operation).map(|h| h(&request)) {
        Some(Outcome::Value(Json::Object(m))) => {
            let v = m.into_iter().find(|(k, _)| k == "value").map(|(_, v)| v);
            reply(v.unwrap_or(Json::Null))
        }
        Some(Outcome::Value(v)) => reply(v),
        Some(_) => reply(Json::Null),
        None => rejected(),
    }
}

/// Runs one action on the context.
fn root(what: &str, args: &[Json]) -> Json {
    match what {
        "split" | "join" => {
            let (Some(kind), Some(input)) = (args.first(), args.get(1)) else {
                return rejected();
            };
            let mut members = vec![
                ("kind".to_owned(), kind.clone()),
                ("input".to_owned(), input.clone()),
            ];
            if let Some(flag) = args.get(2) {
                members.push(("bare_flag".to_owned(), flag.clone()));
            }
            let op = if what == "split" {
                "value.split-fields"
            } else {
                "value.join-fields"
            };
            delegate("value-serialization", op, members)
        }
        "year-periods" => {
            let (Some(Json::Text(zone)), Some(Json::Int(start))) = (args.first(), args.get(1))
            else {
                return rejected();
            };
            let end = match args.get(2) {
                Some(Json::Int(e)) => *e,
                _ => *start,
            };
            match period::periods_beginning(zone, Some(*start), end) {
                Ok(list) => reply(Json::List(
                    list.iter()
                        .map(|p| {
                            Json::Text(format!(
                                "{} {} {}",
                                period::shown(p.wall_start()),
                                period::offset_text(p.utoff),
                                p.abbreviation
                            ))
                        })
                        .collect(),
                )),
                Err(_) => reply(Json::List(Vec::new())),
            }
        }
        "zone-lookup" => {
            let answer = zone_session("resolve first matching zone", args);
            match answer.as_ref().and_then(|a| {
                (a.get("kind").and_then(Json::as_text) == Some("first matching zone"))
                    .then(|| a.get("value").cloned())
                    .flatten()
            }) {
                Some(v) => reply(v),
                None => reply(Json::Null),
            }
        }
        "zone-methods" => {
            let first = Json::Object(vec![
                (
                    "operation".to_owned(),
                    Json::Text("discovery methods".to_owned()),
                ),
                ("typed arguments".to_owned(), Json::List(args.to_vec())),
            ]);
            let second = Json::Object(vec![
                (
                    "operation".to_owned(),
                    Json::Text("current zone".to_owned()),
                ),
                ("typed arguments".to_owned(), Json::List(vec![Json::Int(1)])),
            ]);
            let request = Json::Object(vec![(
                "actions".to_owned(),
                Json::List(vec![first, second]),
            )]);
            match crate::table::lookup("zone-names", "zone-names.session").map(|h| h(&request)) {
                Some(Outcome::Value(Json::List(v))) => reply(
                    v.get(1)
                        .and_then(|a| a.get("value").cloned())
                        .unwrap_or(Json::Null),
                ),
                _ => rejected(),
            }
        }
        "period-at" => {
            let (Some(Json::List(fields)), Some(Json::Text(zone))) = (args.first(), args.get(1))
            else {
                return rejected();
            };
            let numbers: Option<Vec<i64>> = fields
                .iter()
                .map(|f| if let Json::Int(n) = f { Some(*n) } else { None })
                .collect();
            let Some(Ok(seconds)) = numbers.map(|n| period::epoch_from_fields(&n)) else {
                return reply(Json::Text(String::new()));
            };
            let wall = matches!(args.get(2), Some(Json::Int(1)));
            let found = if wall {
                period::period_at_wall(zone, seconds, false)
            } else {
                period::period_at_utc(zone, seconds)
            };
            match found {
                Ok(Some(p)) => reply(Json::Text(format!(
                    "{} {}",
                    period::offset_text(p.utoff),
                    p.abbreviation
                ))),
                _ => reply(Json::Text(String::new())),
            }
        }
        "zone-convert" => zone_convert(args),
        "calendar-setting" | "zone-setting" => reply(Json::Text(String::new())),
        _ => rejected(),
    }
}

fn zone_session(operation: &str, args: &[Json]) -> Option<Json> {
    let action = Json::Object(vec![
        ("operation".to_owned(), Json::Text(operation.to_owned())),
        ("typed arguments".to_owned(), Json::List(args.to_vec())),
    ]);
    let request = Json::Object(vec![("actions".to_owned(), Json::List(vec![action]))]);
    match crate::table::lookup("zone-names", "zone-names.session").map(|h| h(&request)) {
        Some(Outcome::Value(Json::List(mut v))) if !v.is_empty() => Some(v.remove(0)),
        _ => None,
    }
}

fn zone_convert(args: &[Json]) -> Json {
    let code = |n: i64| reply(Json::List(vec![Json::Int(n)]));
    let (Some(Json::Text(from)), Some(Json::Text(to))) = (args.get(1), args.get(2)) else {
        return rejected();
    };
    let wall = match args.first() {
        Some(Json::List(fields)) => {
            let n: Option<Vec<i64>> = fields
                .iter()
                .map(|f| if let Json::Int(n) = f { Some(*n) } else { None })
                .collect();
            n.and_then(|n| period::epoch_from_fields(&n).ok())
        }
        Some(Json::Text(t)) => compact_wall(t),
        _ => None,
    };
    let Some(wall) = wall else {
        return code(4);
    };
    match convert::convert_zones(wall, from, to, false) {
        Ok(c) => reply(Json::List(vec![
            Json::Int(0),
            Json::List(
                period::fields_of(c.wall)
                    .iter()
                    .map(|n| Json::Int(*n))
                    .collect(),
            ),
            Json::Text(c.abbreviation.unwrap_or_default()),
        ])),
        Err(f) => code(f.code()),
    }
}

/// Reads a compact date text such as `2041010203:04:05`.
fn compact_wall(text: &str) -> Option<i64> {
    let (day, time) = (text.get(..8)?, text.get(8..)?);
    let year: i64 = day.get(..4)?.parse().ok()?;
    let month: i64 = day.get(4..6)?.parse().ok()?;
    let d: i64 = day.get(6..)?.parse().ok()?;
    let t: Vec<i64> = time
        .split(':')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    let [h, mi, sec] = t.as_slice() else {
        return None;
    };
    period::epoch_from_fields(&[year, month, d, *h, *mi, *sec]).ok()
}

/// A date argument: a text, or the value of a named date. A date without a value gives `error`.
fn date_arg(
    items: &HashMap<String, Item>,
    owner: &ValueItem,
    arg: &Json,
    error: Error,
) -> Result<Civil, Error> {
    match arg {
        Json::Text(t) => owner.read_civil(t),
        Json::Object(_) => {
            let name = arg.get("value").and_then(Json::as_text).ok_or(error)?;
            items
                .get(name)
                .and_then(Item::as_value)
                .ok_or(error)?
                .civil()
                .map_err(|_| error)
        }
        _ => Err(error),
    }
}

fn shown_list(list: &[Civil]) -> Json {
    Json::List(list.iter().map(|c| Json::Text(shown(c))).collect())
}

fn lookup_pair(result: Result<Option<Civil>, Error>) -> Json {
    match result {
        Ok(d) => reply(Json::List(vec![
            d.map_or(Json::Null, |c| Json::Text(shown(&c))),
            Json::Int(0),
        ])),
        Err(e) => reply(Json::List(vec![
            Json::Null,
            Json::Text(e.code().to_owned()),
        ])),
    }
}

/// A step past the last supported year answers "Not found" and keeps no error.
fn step_pair(result: Result<Option<Civil>, Error>) -> Json {
    match result {
        Err(e) if e.code() == "dates/out-of-range" => reply(Json::List(vec![
            Json::Null,
            Json::Text("Not found".to_owned()),
        ])),
        other => lookup_pair(other),
    }
}

/// Actions on a recurrence that need other named values.
fn recurrence_action(
    items: &mut HashMap<String, Item>,
    name: &str,
    what: &str,
    args: &[Json],
) -> Option<Json> {
    let mut item = items.remove(name)?;
    let out = recurrence_on(items, item.as_value_mut()?, what, args);
    items.insert(name.to_owned(), item);
    out
}

fn recurrence_on(
    items: &HashMap<String, Item>,
    value: &mut ValueItem,
    what: &str,
    args: &[Json],
) -> Option<Json> {
    if value.kind() != Kind::Recurrence {
        return None;
    }
    let field = |field, error| {
        let date = date_arg(items, value, args.first()?, error);
        Some((field, date))
    };
    match what {
        "base" | "range-start" | "range-end" => {
            let (f, e) = match what {
                "base" => (Field::Anchor, Error::OccurrenceInvalidBase),
                "range-start" => (Field::Lower, Error::OccurrenceInvalidStart),
                _ => (Field::Upper, Error::OccurrenceInvalidEnd),
            };
            let (f, date) = field(f, e)?;
            Some(status(value.set_date_value(f, date)))
        }
        "occurrences" | "occurrence-ends" => {
            let (low, high) = if args.is_empty() {
                (Ok(None), Some(Ok(None)))
            } else {
                let low = date_arg(items, value, args.first()?, Error::DatesOutOfRange).map(Some);
                let high = args
                    .get(1)
                    .map(|a| date_arg(items, value, a, Error::DatesOutOfRange).map(Some));
                (low, high)
            };
            let before = matches!(args.get(2), Some(Json::Int(1)));
            let (Ok(low), Some(Ok(high))) = (low, high) else {
                return Some(reply(Json::List(Vec::new())));
            };
            let list = value.occurrences(low, high, before).unwrap_or_default();
            if what == "occurrence-ends" {
                let end = |c: Option<&Civil>| c.map_or(Json::Null, |c| Json::Text(shown(c)));
                let count = i64::try_from(list.len()).unwrap_or(i64::MAX);
                return Some(reply(Json::List(vec![
                    Json::Int(count),
                    end(list.first()),
                    end(list.last()),
                ])));
            }
            Some(reply(shown_list(&list)))
        }
        "occurrence" => match args.first() {
            Some(Json::Int(n)) => Some(lookup_pair(value.occurrence(*n))),
            _ => None,
        },
        "following" => Some(step_pair(value.occurrence_step(true))),
        "preceding" => Some(step_pair(value.occurrence_step(false))),
        _ => None,
    }
}

/// The text that stands for a value in a calculation.
fn calc_text(value: &mut ValueItem) -> String {
    match value.kind() {
        Kind::Date => {
            let f = value.fields(None);
            match f.as_slice() {
                [y, mo, d, h, mi, sec] => {
                    format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{sec:02}")
                }
                _ => String::new(),
            }
        }
        _ if !value.input().is_empty() => value.input().to_owned(),
        _ => value.serialized(None),
    }
}

fn member(name: &str, value: Json) -> (String, Json) {
    (name.to_owned(), value)
}

/// Runs a small session of the arithmetic family: two operands and one calculation.
fn calculate(
    items: &mut HashMap<String, Item>,
    left: (&str, &str),
    right: &Json,
    extra: &[Json],
) -> Option<(String, String)> {
    let right_name = right.get("value").and_then(Json::as_text)?;
    let mut texts = Vec::new();
    for (name, slot) in [(left.0, "l"), (right_name, "r")] {
        let value = items.get_mut(name)?.as_value_mut()?;
        let kind = value.kind();
        let text = calc_text(value);
        let action = if kind == Kind::Date {
            vec![
                member("do", Json::Text("date".to_owned())),
                member("name", Json::Text(slot.to_owned())),
                member("text", Json::Text(text)),
            ]
        } else {
            vec![
                member("do", Json::Text("interval".to_owned())),
                member("name", Json::Text(slot.to_owned())),
                member("text", Json::Text(text)),
            ]
        };
        texts.push(Json::Object(action));
    }
    texts.push(Json::Object(vec![
        member("do", Json::Text("calculate".to_owned())),
        member("left", Json::Text("l".to_owned())),
        member("right", Json::Text("r".to_owned())),
        member("name", Json::Text("o".to_owned())),
        member("args", Json::List(extra.to_vec())),
    ]));
    let request = Json::Object(vec![member("actions", Json::List(texts))]);
    let handler = crate::table::lookup("arithmetic", "arithmetic.session")?;
    let Outcome::Value(Json::List(records)) = handler(&request) else {
        return None;
    };
    let last = records.last()?;
    let text = |key: &str| {
        last.get(key)
            .and_then(Json::as_text)
            .unwrap_or("")
            .to_owned()
    };
    Some((text("value"), text("error")))
}

/// Calls a one-call function of another family: the value of its record.
fn one_call(family: &str, op: &str, action: Vec<(String, Json)>) -> Option<Json> {
    let request = Json::Object(vec![member(
        "actions",
        Json::List(vec![Json::Object(action)]),
    )]);
    match crate::table::lookup(family, op).map(|h| h(&request)) {
        Some(Outcome::Value(Json::List(mut v))) if !v.is_empty() => Some(v.remove(0)),
        _ => None,
    }
}

fn function_arg(arg: &Json) -> Json {
    match arg {
        Json::Object(_) => Json::Null,
        other => other.clone(),
    }
}

/// A date made from a text with the default configuration.
fn temporary_date(text: &str) -> Option<[i64; 6]> {
    let mut item = Item::create(
        Via::Constructor,
        Some(ItemKind::Value(Kind::Date)),
        None,
        None,
        &[("numericdateorder".to_owned(), "other".to_owned())],
    )
    .ok()?;
    let value = item.as_value_mut()?;
    value.parse(text).ok()?;
    <[i64; 6]>::try_from(value.fields(None)).ok()
}

/// The one-call functions.
fn function(what: &str, args: &[Json]) -> Json {
    let text_args = |a: &[Json]| -> Option<Vec<String>> {
        a.iter().map(|x| x.as_text().map(str::to_owned)).collect()
    };
    match what {
        "parse" | "parse-text" => match args.first().and_then(Json::as_text) {
            Some(t) => reply(Json::Text(temporary_date(t).map_or_else(
                String::new,
                |f| {
                    format!(
                        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
                        f[0], f[1], f[2], f[3], f[4], f[5]
                    )
                },
            ))),
            None => reply(Json::Text(String::new())),
        },
        "format" => match args.first() {
            None => reply(Json::Null),
            Some(_) => rejected(),
        },
        "compare" => match (
            args.first()
                .and_then(Json::as_text)
                .and_then(temporary_date),
            args.get(1).and_then(Json::as_text).and_then(temporary_date),
        ) {
            (Some(a), Some(b)) => reply(Json::Int(match a.cmp(&b) {
                std::cmp::Ordering::Less => -1,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            })),
            _ => reply(Json::Null),
        },
        "difference" | "duration-format" => {
            let name = if what == "difference" {
                "calculate"
            } else {
                "format interval"
            };
            let action = vec![
                member("do", Json::Text("function".to_owned())),
                member("profile", Json::Text("text".to_owned())),
                member("function", Json::Text(name.to_owned())),
                member("args", Json::List(args.iter().map(function_arg).collect())),
            ];
            let record = one_call("arithmetic", "arithmetic.session", action);
            match (what, record) {
                ("difference", Some(r)) => reply(r.get("value").cloned().unwrap_or(Json::Null)),
                (_, Some(r)) => reply(r.get("list").cloned().unwrap_or(Json::Null)),
                _ => rejected(),
            }
        }
        "change-zone" => {
            let (Some(text), Some(from), Some(to)) = (
                args.first().and_then(Json::as_text),
                args.get(1).and_then(Json::as_text),
                args.get(2).and_then(Json::as_text),
            ) else {
                return reply(Json::Text(String::new()));
            };
            let wall = temporary_date(text).and_then(|f| period::epoch_from_fields(&f).ok());
            let out = wall
                .and_then(|w| convert::convert_zones(w, from, to, false).ok())
                .map_or_else(String::new, |c| period::shown(c.wall));
            reply(Json::Text(out))
        }
        "recurrence" => {
            let Some(list) = text_args(args) else {
                return rejected();
            };
            let action = vec![
                member("do", Json::Text("function".to_owned())),
                member("profile", Json::Text("text".to_owned())),
                member("list", Json::Bool(false)),
                member(
                    "args",
                    Json::List(list.into_iter().map(Json::Text).collect()),
                ),
            ];
            match one_call("recurrence", "recurrence.session", action) {
                Some(r) => reply(r.get("value").cloned().unwrap_or(Json::Null)),
                None => rejected(),
            }
        }
        _ => rejected(),
    }
}

/// The definitions of the script: events and holidays as `(definition, name)` pairs.
#[derive(Default)]
struct Defs {
    events: Vec<(String, String)>,
    holidays: Vec<(String, String)>,
}

impl Defs {
    /// Adds the lines of a configuration text; a line `*Events` or `*Holidays` selects a part.
    fn load(&mut self, text: &str) {
        let mut events = true;
        for line in text.lines() {
            let line = line.trim();
            if let Some(header) = line.strip_prefix('*') {
                events = header.trim().eq_ignore_ascii_case("events");
            } else if let Some((definition, name)) = line.split_once(" = ") {
                let pair = (definition.trim().to_owned(), name.trim().to_owned());
                if events {
                    self.events.push(pair);
                } else {
                    self.holidays.push(pair);
                }
            }
        }
    }

    fn pairs(list: &[(String, String)]) -> Json {
        Json::List(
            list.iter()
                .map(|(d, n)| Json::List(vec![Json::Text(d.clone()), Json::Text(n.clone())]))
                .collect(),
        )
    }

    /// One `events` action of the business calendar family; the value of its record.
    fn ask(&self, members: Vec<(String, Json)>) -> Option<Json> {
        let mut action = vec![member("do", Json::Text("events".to_owned()))];
        action.extend(members);
        let request = Json::Object(vec![
            member("interface", Json::Text("value".to_owned())),
            member("events", Self::pairs(&self.events)),
            member("holidays", Self::pairs(&self.holidays)),
            member("actions", Json::List(vec![Json::Object(action)])),
        ]);
        match crate::table::lookup("zones-business", "calendar.session").map(|h| h(&request)) {
            Some(Outcome::Value(Json::List(v))) => v.first()?.get("value").cloned(),
            _ => None,
        }
    }
}

/// `[time, [names]]` pairs as `[time, names...]`.
fn flatten_states(value: Json) -> Json {
    match value {
        Json::List(states) => Json::List(
            states
                .into_iter()
                .map(|state| match state {
                    Json::List(mut pair) if pair.len() == 2 => {
                        let names = pair.pop();
                        let mut row = pair;
                        if let Some(Json::List(n)) = names {
                            row.extend(n);
                        }
                        Json::List(row)
                    }
                    other => other,
                })
                .collect(),
        ),
        other => other,
    }
}

fn events_action(
    items: &mut HashMap<String, Item>,
    defs: &Defs,
    name: &str,
    args: &[Json],
) -> Json {
    let Some(at) = items
        .get_mut(name)
        .and_then(Item::as_value_mut)
        .map(calc_text)
    else {
        return rejected();
    };
    // A listing form that is not known answers one empty list.
    if args
        .iter()
        .skip(1)
        .any(|a| a.as_text().is_some_and(|t| t != "dates"))
    {
        return reply(Json::List(vec![Json::List(Vec::new())]));
    }
    let dates = args.iter().any(|a| a.as_text() == Some("dates"));
    let mut members = vec![member("at", Json::Text(at))];
    match args.first() {
        Some(Json::Object(_)) => {
            let end = args
                .first()
                .and_then(|a| a.get("value"))
                .and_then(Json::as_text)
                .and_then(|n| items.get_mut(n))
                .and_then(Item::as_value_mut)
                .map(calc_text);
            let Some(end) = end else { return rejected() };
            members.push(member("span", Json::Text("interval".to_owned())));
            members.push(member("end", Json::Text(end)));
        }
        Some(Json::Int(_)) => members.push(member("span", Json::Text("day".to_owned()))),
        _ => members.push(member("span", Json::Text("instant".to_owned()))),
    }
    members.push(member("changes", Json::Bool(dates)));
    match defs.ask(members) {
        Some(v) if dates => reply(flatten_states(v)),
        Some(v) => reply(v),
        None => rejected(),
    }
}

fn event_list(defs: &Defs, args: &[Json]) -> Json {
    let empty = || reply(Json::List(Vec::new()));
    let Some(start) = args.first().and_then(Json::as_text) else {
        return empty();
    };
    let mut members = vec![member("at", Json::Text(start.to_owned()))];
    let form = match (args.get(1), args.get(2)) {
        (Some(Json::Text(end)), form) => {
            members.push(member("span", Json::Text("interval".to_owned())));
            members.push(member("end", Json::Text(end.clone())));
            form.cloned().unwrap_or(Json::Int(0))
        }
        (Some(form @ Json::Int(_)), _) => {
            members.push(member("span", Json::Text("day".to_owned())));
            form.clone()
        }
        _ => return empty(),
    };
    match form {
        Json::Int(0) => members.push(member("changes", Json::Bool(true))),
        Json::Int(n) => members.push(member("total", Json::Int(n))),
        _ => return empty(),
    }
    match defs.ask(members) {
        Some(Json::List(rows)) if args.len() < 4 => reply(Json::List(
            rows.into_iter()
                .flat_map(|r| match r {
                    Json::List(pair) => pair,
                    other => vec![other],
                })
                .collect(),
        )),
        Some(v) => reply(v),
        None => empty(),
    }
}

/// `assign` and `format` of a duration, through the interval session of the arithmetic family.
fn duration_action(
    items: &mut HashMap<String, Item>,
    name: &str,
    what: &str,
    args: &[Json],
) -> Option<Json> {
    let value = items.get_mut(name)?.as_value_mut()?;
    if value.kind() != Kind::Duration {
        return None;
    }
    // A duration that failed to read has no fields to set: its reading error stays.
    if what == "assign"
        && value
            .take_error(false)
            .is_some_and(|e| e.code() == "parse/invalid-duration")
    {
        return Some(reply(Json::Int(1)));
    }
    let text = calc_text(value);
    let mut actions = vec![Json::Object(vec![
        member("do", Json::Text("interval".to_owned())),
        member("name", Json::Text("a".to_owned())),
        member("text", Json::Text(text)),
    ])];
    if what == "assign" {
        actions.push(Json::Object(vec![
            member("do", Json::Text("set".to_owned())),
            member("name", Json::Text("a".to_owned())),
            member("args", Json::List(args.to_vec())),
        ]));
    } else {
        actions.push(Json::Object(vec![
            member("do", Json::Text("render".to_owned())),
            member("name", Json::Text("a".to_owned())),
            member("patterns", Json::List(args.to_vec())),
        ]));
    }
    let request = Json::Object(vec![member("actions", Json::List(actions))]);
    let handler = crate::table::lookup("arithmetic", "arithmetic.session")?;
    let Outcome::Value(Json::List(records)) = handler(&request) else {
        return Some(rejected());
    };
    let last = records.last()?;
    if last.get("rejected").is_some() {
        return Some(rejected());
    }
    if what == "format" {
        return Some(match last.get("list") {
            Some(list) if !args.is_empty() => reply(list.clone()),
            _ => reply(Json::Null),
        });
    }
    let status = last.get("status").cloned().unwrap_or(Json::Int(1));
    if status == Json::Int(0) {
        let shown = last
            .get("value")
            .and_then(Json::as_text)
            .unwrap_or("")
            .to_owned();
        let _ = value.parse(&shown);
    } else if let Some(code) = last.get("error").and_then(Json::as_text) {
        value.store_error_code(code);
    }
    Some(reply(status))
}

/// Runs one action on a named value.
fn act(items: &mut HashMap<String, Item>, defs: &Defs, action: &Json) -> Json {
    let Some(name) = action.get("on").and_then(Json::as_text) else {
        return rejected();
    };
    let what = action.get("do").and_then(Json::as_text).unwrap_or("");
    let args = action.get("args").and_then(Json::as_list).unwrap_or(&[]);
    if name == "functions" {
        if what == "event-list" {
            return event_list(defs, args);
        }
        return function(what, args);
    }
    if name == "root" {
        return match what {
            "configure" | "setting" => {
                let Some(Item::Value(_)) = items.get("") else {
                    return root_setting(items, what, args);
                };
                rejected()
            }
            _ => root(what, args),
        };
    }
    if let Some(done) = recurrence_action(items, name, what, args) {
        return done;
    }
    if matches!(what, "assign" | "format") {
        if let Some(done) = duration_action(items, name, what, args) {
            return done;
        }
    }
    if what == "events" {
        return events_action(items, defs, name, args);
    }
    if what == "undo" {
        // Undoing is the addition with direction 2: the date that the duration moves onto this one.
        let (Some(right), Some(Item::Value(_))) = (args.first(), items.get(name)) else {
            return rejected();
        };
        let Some((value, error)) = calculate(items, (name, ""), right, &[Json::Int(2)]) else {
            return rejected();
        };
        let first = if value.is_empty() {
            Json::Null
        } else {
            Json::Text(value)
        };
        return reply(Json::List(vec![first, Json::Text(error)]));
    }
    if matches!(what, "add" | "difference" | "sum") {
        let Some(right) = args.first() else {
            return rejected();
        };
        let extra: &[Json] = match what {
            "difference" => &args[1..],
            "sum" => &[],
            _ => &args[1..],
        };
        let Some((value, error)) = calculate(items, (name, ""), right, extra) else {
            return rejected();
        };
        let first = if what == "add" && value.is_empty() {
            Json::Null
        } else {
            Json::Text(value)
        };
        return reply(Json::List(vec![first, Json::Text(error)]));
    }
    let Some(item) = items.get_mut(name) else {
        return rejected();
    };
    let text = args.first().and_then(Json::as_text);
    match what {
        "configure" => match (text, args.get(1).and_then(setting_text)) {
            (Some(n), Some(v)) => match item.configure(n, &v) {
                Ok(()) => reply(Json::Text("done".to_owned())),
                Err(_) => rejected(),
            },
            _ => rejected(),
        },
        "setting" => match text.map(|n| item.setting(n)) {
            Some(Ok(ricemath_datelogic::config::Value::Text(t))) => reply(Json::Text(t)),
            Some(Ok(ricemath_datelogic::config::Value::Number(n))) => reply(Json::Int(n)),
            _ => rejected(),
        },
        _ => {
            let limit = match item.setting("repeatsearchlimit") {
                Ok(ricemath_datelogic::config::Value::Number(n)) => n,
                _ => 0,
            };
            let Some(value) = item.as_value_mut() else {
                return rejected();
            };
            match (what, text) {
                ("parse", Some(t)) => status(value.parse(t)),
                ("parse-date", Some(t)) => status(value.parse_date_only(t)),
                ("parse-time", Some(t)) => status(
                    value.parse_time(t, args.get(1).and_then(Json::as_text) == Some("skip-iso")),
                ),
                ("replace", Some(kind)) => {
                    let numbers: Option<Vec<i64>> = match args.get(1) {
                        Some(Json::List(l)) => l
                            .iter()
                            .map(|j| if let Json::Int(n) = j { Some(*n) } else { None })
                            .collect(),
                        _ => None,
                    };
                    match (kind, numbers) {
                        ("date" | "zdate", Some(f)) => status(value.set_date(&f)),
                        ("time", Some(t)) if t.len() == 3 => {
                            let mut f = value.fields(None);
                            if f.len() == 6 {
                                f[3..6].copy_from_slice(&t);
                                status(value.set_date(&f))
                            } else {
                                rejected()
                            }
                        }
                        _ => rejected(),
                    }
                }
                ("change-zone", Some(t)) => status(value.change_zone(t)),
                ("parse-format", Some(t)) => {
                    match args
                        .get(1)
                        .and_then(Json::as_text)
                        .map(|x| value.parse_pattern(t, x))
                    {
                        Some(PatternReply::Done) => reply(Json::Int(0)),
                        Some(PatternReply::Failed) => reply(Json::Int(1)),
                        Some(PatternReply::Code(c)) => reply(Json::Text(c.to_owned())),
                        _ => rejected(),
                    }
                }
                ("error", _) => {
                    let code = value.take_error(false).map_or("", |e| e.code());
                    // With a positive attempt limit the failed search names its attempts.
                    if code == "dates/search-limit" && limit > 0 {
                        return reply(Json::Text(format!(
                            "[_locate_n] Unable to find an interval in {limit} attempts"
                        )));
                    }
                    reply(Json::Text(code.to_owned()))
                }
                ("value", _) => {
                    let f = value.fields(None);
                    match f.as_slice() {
                        [y, mo, d, h, mi, sec] => reply(Json::Text(format!(
                            "{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{sec:02}"
                        ))),
                        _ => reply(Json::Null),
                    }
                }
                ("amount", _) => reply(Json::Text(value.serialized(None))),
                ("frequency", Some(t)) => status(value.set_frequency(t)),
                ("base", Some(t)) => status(value.set_date_field(Field::Anchor, t)),
                ("range-start", Some(t)) => status(value.set_date_field(Field::Lower, t)),
                ("range-end", Some(t)) => status(value.set_date_field(Field::Upper, t)),
                ("modifiers", _) => {
                    let list: Option<Vec<String>> = args
                        .iter()
                        .map(|a| a.as_text().map(str::to_owned))
                        .collect();
                    match list {
                        Some(l) => status(value.set_modifiers(&l)),
                        None => rejected(),
                    }
                }
                _ => rejected(),
            }
        }
    }
}

fn run(request: &Json) -> Outcome {
    let Some(actions) = request.get("actions").and_then(Json::as_list) else {
        return Outcome::Rejected("value/invalid-request".to_owned());
    };
    let mut items: HashMap<String, Item> = HashMap::new();
    let local_zone = request
        .get("zone")
        .and_then(Json::as_text)
        .map(str::to_owned);
    let mut defs = Defs::default();
    let mut links: Vec<(String, String, String)> = Vec::new();
    let mut records = Vec::with_capacity(actions.len());
    for action in actions {
        let record = match action.get("do").and_then(Json::as_text) {
            Some("new") => {
                let made = action
                    .get("on")
                    .and_then(Json::as_text)
                    .zip(
                        action
                            .get("kind")
                            .and_then(Json::as_text)
                            .and_then(ItemKind::from_name),
                    )
                    .and_then(|(n, k)| {
                        Item::create(Via::Constructor, Some(k), None, None, &[])
                            .ok()
                            .map(|i| {
                                if let Some(zone) = &local_zone {
                                    let _ = i.configure("tz", zone);
                                }
                                let _ = i.configure("numericdateorder", "other");
                                for (date, holiday) in &defs.holidays {
                                    i.add_holiday(date, holiday);
                                }
                                (n.to_owned(), i)
                            })
                    });
                match made {
                    Some((n, i)) => {
                        items.insert(n, i);
                        reply(Json::Null)
                    }
                    None => rejected(),
                }
            }
            Some("define") => {
                if let Some(text) = action.get("text").and_then(Json::as_text) {
                    let before = defs.holidays.len();
                    defs.load(text);
                    for item in items.values() {
                        for (date, holiday) in &defs.holidays[before..] {
                            item.add_holiday(date, holiday);
                        }
                    }
                }
                reply(Json::Null)
            }
            Some("functions") => reply(Json::Null),
            Some(what) => {
                let on = action.get("on").and_then(Json::as_text).unwrap_or("");
                let record = act(&mut items, &defs, action);
                // A date given as `{"value": name}` is shared: when it changes later, the
                // recurrence that holds it reads the new state.
                if matches!(what, "base" | "range-start" | "range-end") {
                    let shared = action
                        .get("args")
                        .and_then(Json::as_list)
                        .and_then(|a| a.first())
                        .and_then(|a| a.get("value"))
                        .and_then(Json::as_text);
                    if let Some(date) = shared {
                        links.retain(|l| !(l.0 == on && l.1 == what));
                        links.push((on.to_owned(), what.to_owned(), date.to_owned()));
                    }
                } else if !links.is_empty() {
                    for (rec, field, date) in &links {
                        if date == on && rec != on {
                            let args = [Json::Object(vec![(
                                "value".to_owned(),
                                Json::Text(date.clone()),
                            )])];
                            let _ = recurrence_action(&mut items, rec, field, &args);
                        }
                    }
                }
                record
            }
            None => rejected(),
        };
        records.push(record);
    }
    Outcome::Value(Json::List(records))
}

/// `configure` and `setting` on the context: the setting goes to every named value.
fn root_setting(items: &mut HashMap<String, Item>, what: &str, args: &[Json]) -> Json {
    let Some(name) = args.first().and_then(Json::as_text) else {
        return rejected();
    };
    if what == "setting" {
        return match items.values().next().map(|i| i.setting(name)) {
            Some(Ok(ricemath_datelogic::config::Value::Text(t))) => reply(Json::Text(t)),
            Some(Ok(ricemath_datelogic::config::Value::Number(n))) => reply(Json::Int(n)),
            _ => reply(Json::Text(String::new())),
        };
    }
    let Some(value) = args.get(1).and_then(setting_text) else {
        return rejected();
    };
    for item in items.values() {
        if item.configure(name, &value).is_err() {
            return rejected();
        }
    }
    reply(Json::Text("done".to_owned()))
}

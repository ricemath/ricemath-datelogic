//! Operations of the family `scripted-cases`: a script of actions on named values.
//!
//! The script replays in one fresh process. Actions that the library items support are
//! answered here; the other actions give a rejected record.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::lifecycle::{Item, ItemKind, Via};
use ricemath_datelogic::recurrence::Field;
use ricemath_datelogic::zone::period;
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
        _ => rejected(),
    }
}

/// Runs one action on a named value.
fn act(items: &mut HashMap<String, Item>, action: &Json) -> Json {
    let Some(name) = action.get("on").and_then(Json::as_text) else {
        return rejected();
    };
    let what = action.get("do").and_then(Json::as_text).unwrap_or("");
    let args = action.get("args").and_then(Json::as_list).unwrap_or(&[]);
    if name == "root" {
        return root(what, args);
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
            let Some(value) = item.as_value_mut() else {
                return rejected();
            };
            match (what, text) {
                ("parse", Some(t)) => status(value.parse(t)),
                ("error", _) => reply(Json::Text(
                    value.take_error(false).map_or("", |e| e.code()).to_owned(),
                )),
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
                            .map(|i| (n.to_owned(), i))
                    });
                match made {
                    Some((n, i)) => {
                        items.insert(n, i);
                        reply(Json::Null)
                    }
                    None => rejected(),
                }
            }
            Some("define" | "functions") => reply(Json::Null),
            Some(_) => act(&mut items, action),
            None => rejected(),
        };
        records.push(record);
    }
    Outcome::Value(Json::List(records))
}

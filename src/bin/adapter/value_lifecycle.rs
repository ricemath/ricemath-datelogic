//! Operations of the family `value-lifecycle`: a script of creations and calls on named items.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::Error;
use ricemath_datelogic::config::Value as Setting;
use ricemath_datelogic::lifecycle::{Item, ItemKind, Via};
use ricemath_datelogic::recurrence::Field;
use std::collections::HashMap;

/// The operations of this family.
pub const OPERATIONS: Operations = &[("value.script", script as Handler)];

fn text(value: &str) -> Json {
    Json::Text(value.to_owned())
}

fn flag(value: bool) -> Json {
    Json::Int(i64::from(value))
}

fn record(value: Json) -> Json {
    Json::Object(vec![("value".to_owned(), value)])
}

fn rejected() -> Json {
    Json::Object(vec![("rejected".to_owned(), Json::Bool(true))])
}

fn code(error: Option<Error>) -> Json {
    text(error.map_or("", Error::code))
}

fn status(result: Result<(), Error>) -> Json {
    flag(result.is_err())
}

fn setting_text(json: &Json) -> Option<String> {
    match json {
        Json::Int(n) => Some(n.to_string()),
        Json::Text(t) => Some(t.clone()),
        _ => None,
    }
}

fn setting_json(setting: Setting) -> Json {
    match setting {
        Setting::Text(t) => Json::Text(t),
        Setting::Number(n) => Json::Int(n),
    }
}

/// The `(name, value)` pairs of a `settings` member.
fn settings_of(action: &Json) -> Option<Vec<(String, String)>> {
    let mut pairs = Vec::new();
    for pair in action
        .get("settings")
        .and_then(Json::as_list)
        .unwrap_or(&[])
    {
        let [name, value] = pair.as_list()? else {
            return None;
        };
        pairs.push((name.as_text()?.to_owned(), setting_text(value)?));
    }
    Some(pairs)
}

fn create(items: &mut HashMap<String, Item>, action: &Json) -> Option<()> {
    let name = action.get("as")?.as_text()?;
    let via = Via::from_name(action.get("via")?.as_text()?)?;
    let kind = action
        .get("kind")
        .and_then(Json::as_text)
        .and_then(ItemKind::from_name);
    let source = match action.get("from") {
        Some(Json::Text(n)) => Some(items.get(n)?),
        _ => None,
    };
    let text = action.get("text").and_then(Json::as_text);
    let item = Item::create(via, kind, source, text, &settings_of(action)?).ok()?;
    items.insert(name.to_owned(), item);
    Some(())
}

fn selector(args: &[Json]) -> Option<&str> {
    args.first().and_then(Json::as_text)
}

fn texts(args: &[Json]) -> Option<Vec<String>> {
    args.iter()
        .map(|a| a.as_text().map(str::to_owned))
        .collect()
}

fn call(item: &mut Item, name: &str, args: &[Json]) -> Json {
    let services = item.services();
    match name {
        "services" => {
            return record(Json::Object(vec![
                ("calendar".to_owned(), flag(services[0])),
                ("zones".to_owned(), flag(services[1])),
            ]));
        }
        "has-services" => return record(Json::List(services.map(flag).to_vec())),
        "service-kind" => {
            return match item.item_kind() {
                ItemKind::CalendarService => record(text("calendar-service")),
                ItemKind::ZoneService => record(text("zone-service")),
                ItemKind::Value(_) => rejected(),
            };
        }
        "configure" => {
            let (Some(n), Some(v)) = (
                args.first().and_then(Json::as_text),
                args.get(1).and_then(setting_text),
            ) else {
                return rejected();
            };
            return match item.configure(n, &v) {
                Ok(()) => record(Json::Null),
                Err(_) => rejected(),
            };
        }
        "read-setting" => {
            return match args
                .first()
                .and_then(Json::as_text)
                .map(|n| item.setting(n))
            {
                Some(Ok(s)) => record(setting_json(s)),
                _ => rejected(),
            };
        }
        "read-settings" => {
            let mut values = Vec::new();
            for arg in args {
                match arg.as_text().map(|n| item.setting(n)) {
                    Some(Ok(s)) => values.push(setting_json(s)),
                    _ => return rejected(),
                }
            }
            return record(Json::List(values));
        }
        "setting-names" => {
            return record(Json::List(
                item.setting_names().into_iter().map(text).collect(),
            ));
        }
        _ => {}
    }
    let Some(value) = item.as_value_mut() else {
        return rejected();
    };
    let one = args.first().and_then(Json::as_text);
    match name {
        "kind" => record(text(value.kind().name())),
        "predicates" => record(Json::List(value.predicates().map(flag).to_vec())),
        "parse" => match one {
            Some(t) => record(status(value.parse(t))),
            None => rejected(),
        },
        "set" => match (one, args.get(1)) {
            (Some("date"), Some(Json::List(list))) => {
                let fields: Option<Vec<i64>> = list
                    .iter()
                    .map(|j| if let Json::Int(n) = j { Some(*n) } else { None })
                    .collect();
                match fields {
                    Some(f) => record(status(value.set_date(&f))),
                    None => record(status(value.set_date(&[]))),
                }
            }
            (Some(field), Some(Json::Int(n))) => record(status(value.set_field(field, *n))),
            _ => rejected(),
        },
        "read-serialized" => record(text(&value.serialized(selector(args)))),
        "read-fields" => record(Json::List(
            value
                .fields(selector(args))
                .into_iter()
                .map(Json::Int)
                .collect(),
        )),
        "read-error" => record(code(value.error())),
        "clear-error" => match args.first() {
            Some(Json::Int(0)) | Some(Json::Bool(false)) => record(code(value.take_error(false))),
            Some(Json::Int(_)) | Some(Json::Bool(true)) => {
                value.take_error(true);
                record(Json::Null)
            }
            _ => rejected(),
        },
        "read-input" => record(text(value.input())),
        "set-frequency" => match one {
            Some(t) => record(status(value.set_frequency(t))),
            None => rejected(),
        },
        "set-start" | "set-end" | "set-base" => {
            let field = match name {
                "set-start" => Field::Lower,
                "set-end" => Field::Upper,
                _ => Field::Anchor,
            };
            match one {
                Some(t) => record(status(value.set_date_field(field, t))),
                None => rejected(),
            }
        }
        "set-modifiers" => match texts(args) {
            Some(list) => record(status(value.set_modifiers(&list))),
            None => rejected(),
        },
        "frequency" => record(text(&value.serialized(None))),
        "frequency-list" => {
            let t = value.serialized(None);
            record(Json::List(if t.is_empty() {
                vec![]
            } else {
                vec![Json::Text(t)]
            }))
        }
        "start" | "end" => {
            let field = if name == "start" {
                Field::Lower
            } else {
                Field::Upper
            };
            match value.recurrence_date(field) {
                Ok(d) => record(d.map_or(Json::Null, Json::Text)),
                Err(_) => rejected(),
            }
        }
        "base-dates" => match value.recurrence_date(Field::Anchor) {
            // The effective anchor is the one of the last search; this API has no search.
            Ok(d) => record(Json::List(vec![
                d.map_or(Json::Null, Json::Text),
                Json::Null,
            ])),
            Err(_) => rejected(),
        },
        "modifiers" => match value.modifier_list() {
            Ok(list) => record(Json::List(list.into_iter().map(Json::Text).collect())),
            Err(_) => rejected(),
        },
        _ => rejected(),
    }
}

fn script(request: &Json) -> Outcome {
    let Some(actions) = request.get("actions").and_then(Json::as_list) else {
        return Outcome::Rejected("value/invalid-request".to_owned());
    };
    let mut items: HashMap<String, Item> = HashMap::new();
    let mut records = Vec::with_capacity(actions.len());
    for action in actions {
        match action.get("do").and_then(Json::as_text) {
            Some("create") => {
                if create(&mut items, action).is_none() {
                    return Outcome::Rejected("value/invalid-request".to_owned());
                }
                records.push(Json::Object(Vec::new()));
            }
            Some("call") => {
                let args = action.get("args").and_then(Json::as_list).unwrap_or(&[]);
                let item = action
                    .get("on")
                    .and_then(Json::as_text)
                    .and_then(|n| items.get_mut(n));
                let name = action.get("call").and_then(Json::as_text);
                records.push(match (item, name) {
                    (Some(item), Some(name)) => call(item, name, args),
                    _ => rejected(),
                });
            }
            _ => return Outcome::NotImplemented,
        }
    }
    Outcome::Value(Json::List(records))
}

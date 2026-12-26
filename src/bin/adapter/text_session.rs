//! Operations of the families `edge-parsing`, `edge-format`, `edge-config` and `edge-language`:
//! `text.session`.

use super::configuration::reader_of;
use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::config::Value;
use ricemath_datelogic::text_session::{Read, TextSession};

/// The operations of these families.
pub const OPERATIONS: Operations = &[("text.session", session as Handler)];

fn object(members: Vec<(&str, Json)>) -> Json {
    Json::Object(
        members
            .into_iter()
            .map(|(n, v)| (n.to_owned(), v))
            .collect(),
    )
}

fn read_json(read: Read) -> Json {
    match read {
        Read::Accepted {
            value,
            universal,
            zone,
        } => object(vec![
            ("accepted", Json::Bool(true)),
            ("value", Json::Text(value)),
            ("universal", Json::Text(universal)),
            ("zone", Json::Text(zone)),
        ]),
        Read::Refused(reason) => refused(reason),
    }
}

fn refused(reason: &str) -> Json {
    object(vec![
        ("accepted", Json::Bool(false)),
        ("reason", Json::Text(reason.to_owned())),
    ])
}

fn texts(list: Vec<String>) -> Json {
    object(vec![(
        "texts",
        Json::List(list.into_iter().map(Json::Text).collect()),
    )])
}

fn hex_decode(text: &str) -> Option<Vec<u8>> {
    if text.len() % 2 != 0 || !text.is_ascii() {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok())
        .collect()
}

fn act(state: &mut TextSession, items: &[Json]) -> Json {
    let Some(verb) = items.first().and_then(Json::as_text) else {
        return refused("failure");
    };
    let arg = |i: usize| items.get(i).and_then(Json::as_text).unwrap_or("");
    let rest =
        |from: usize| -> Vec<&str> { items.iter().skip(from).filter_map(Json::as_text).collect() };
    let nofiles = |_: &str| Err(ricemath_datelogic::config::FileError::Missing);
    match verb {
        "read" => read_json(state.read(arg(1), &rest(2))),
        "read-bytes" => match hex_decode(arg(1)) {
            Some(bytes) => read_json(state.read_bytes(&bytes)),
            None => refused("unrecognized"),
        },
        "read-time" => read_json(state.read_onto(arg(1), arg(2), true)),
        "read-date" => read_json(state.read_onto(arg(1), arg(2), false)),
        "read-pattern" => read_json(state.read_pattern(arg(1), arg(2))),
        "kept-read" => read_json(state.kept_read(arg(1), &rest(2))),
        "kept-read-time" => read_json(state.kept_read_onto(arg(1), true)),
        "kept-read-date" => read_json(state.kept_read_onto(arg(1), false)),
        "kept-read-pattern" => read_json(state.kept_read_pattern(arg(1), arg(2))),
        "kept-value" => object(vec![(
            "value",
            state
                .kept_value()
                .map_or(Json::Null, |v| Json::Text(v.to_owned())),
        )]),
        "write" => texts(state.write(arg(1), &rest(2))),
        "write-bytes" => texts(
            state
                .write(arg(1), &rest(2))
                .iter()
                .map(|t| t.bytes().map(|b| format!("{b:02X}")).collect())
                .collect(),
        ),
        "duration" => match state.duration(arg(1), &rest(2)) {
            Some((value, kind)) => object(vec![
                ("accepted", Json::Bool(true)),
                ("value", Json::Text(value)),
                ("kind", Json::Text(kind.to_owned())),
            ]),
            None => object(vec![("accepted", Json::Bool(false))]),
        },
        "duration-write" => texts(state.duration_write(arg(1), &rest(2))),
        "shift" => read_json(state.shift(arg(1), arg(2))),
        "repeat" => match state.repeat(arg(1), arg(2), arg(3), arg(4)) {
            Some(values) => object(vec![
                ("accepted", Json::Bool(true)),
                (
                    "values",
                    Json::List(values.into_iter().map(Json::Text).collect()),
                ),
            ]),
            None => object(vec![("accepted", Json::Bool(false))]),
        },
        "working" => object(vec![(
            "value",
            Json::Bool(state.working(arg(1), matches!(items.get(2), Some(Json::Int(1))))),
        )]),
        "set" => object(vec![(
            "accepted",
            Json::Bool(state.set(arg(1), arg(2), &nofiles)),
        )]),
        "repeat" => match state.repeat(arg(1), arg(3), arg(4)) {
            Some(values) => object(vec![
                ("accepted", Json::Bool(true)),
                (
                    "values",
                    Json::List(values.into_iter().map(Json::Text).collect()),
                ),
            ]),
            None => object(vec![("accepted", Json::Bool(false))]),
        },
        "load" => object(vec![("accepted", Json::Bool(state.load(arg(1), &nofiles)))]),
        "get" => object(vec![(
            "value",
            match state.get(arg(1)) {
                Value::Text(t) => Json::Text(t),
                Value::Number(n) => Json::Int(n),
            },
        )]),
        _ => refused("failure"),
    }
}

fn session(request: &Json) -> Outcome {
    let files = request.get("files").cloned().unwrap_or(Json::Null);
    let _ = reader_of(&files);
    let mut state = TextSession::new();
    let nofiles = |_: &str| Err(ricemath_datelogic::config::FileError::Missing);
    for pair in request
        .get("settings")
        .and_then(Json::as_list)
        .unwrap_or(&[])
    {
        if let Some([Json::Text(name), value]) = pair.as_list() {
            state.set(name, value.as_text().unwrap_or(""), &nofiles);
        }
    }
    let mut results = Vec::new();
    for action in request
        .get("actions")
        .and_then(Json::as_list)
        .unwrap_or(&[])
    {
        results.push(act(&mut state, action.as_list().unwrap_or(&[])));
    }
    Outcome::Value(object(vec![("results", Json::List(results))]))
}

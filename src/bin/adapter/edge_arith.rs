//! Operation `edge.session` of the family `edge-arithmetic`: intervals and steps of dates.
//! The adapter only translates JSON; the logic is in the library.

use super::arithmetic::Session;
use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::zone::period::period_at_utc;

/// The operations of this family.
pub const OPERATIONS: Operations = &[("edge.session", session as Handler)];

fn text(t: &str) -> Json {
    Json::Text(t.to_owned())
}

fn value(v: Json) -> Json {
    Json::Object(vec![("value".to_owned(), v)])
}

fn rejected(reason: &str) -> Json {
    Json::Object(vec![("rejected".to_owned(), text(reason))])
}

fn object(members: Vec<(&str, Json)>) -> Json {
    Json::Object(
        members
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect(),
    )
}

fn s<'a>(action: &'a Json, name: &str) -> &'a str {
    action.get(name).and_then(Json::as_text).unwrap_or("")
}

/// The answer of a record of the arithmetic session: its member `member` or a rejection.
fn answer(record: Option<Json>, member: &str) -> Json {
    let Some(record) = record else {
        return rejected("not-implemented");
    };
    if record.get("rejected").is_some() {
        return rejected("range");
    }
    if record.get("ok") == Some(&Json::Bool(false)) || record.get("kind") == Some(&text("none")) {
        let code = record
            .get("error")
            .and_then(Json::as_text)
            .unwrap_or("none");
        return rejected(code);
    }
    match record.get(member) {
        Some(v) => value(v.clone()),
        None => rejected("none"),
    }
}

fn shown(fields: [i64; 6]) -> String {
    let [y, mo, d, h, mi, sec] = fields;
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{sec:02}")
}

fn act(state: &mut Session, action: &Json) -> Json {
    let name = s(action, "name");
    match s(action, "do") {
        "read" => {
            let inner = object(vec![
                ("do", text("date")),
                ("name", text(name)),
                ("text", text(s(action, "text"))),
            ]);
            answer(state.act(&inner), "value")
        }
        "interval" => {
            let plain = action.get("plain") == Some(&Json::Int(1));
            let args = if plain {
                vec![Json::Null, Json::Int(1)]
            } else {
                Vec::new()
            };
            let inner = object(vec![
                ("do", text("interval")),
                ("name", text(name)),
                ("text", text(s(action, "text"))),
                ("args", Json::List(args)),
            ]);
            answer(state.act(&inner), "value")
        }
        "show interval" => {
            let inner = object(vec![("do", text("read_value")), ("name", text(name))]);
            answer(state.act(&inner), "value")
        }
        "interval kind" => {
            let inner = object(vec![("do", text("read_value")), ("name", text(name))]);
            match state.act(&inner) {
                Some(r) if r.get("ok") == Some(&Json::Bool(true)) => {
                    let mode = r.get("mode").and_then(Json::as_text).unwrap_or("");
                    let kind = r.get("type").and_then(Json::as_text).unwrap_or("");
                    value(Json::Text(format!("{mode} {kind}")))
                }
                _ => rejected("none"),
            }
        }
        "change interval kind" => {
            let inner = object(vec![
                ("do", text("convert")),
                ("name", text(name)),
                ("to", text(s(action, "kind"))),
            ]);
            answer(state.act(&inner), "value")
        }
        "combine intervals" => {
            let direction = i64::from(s(action, "how") == "subtract");
            let inner = object(vec![
                ("do", text("calculate")),
                ("name", text("combined")),
                ("left", text(name)),
                ("right", text(s(action, "other"))),
                ("args", Json::List(vec![Json::Int(direction)])),
            ]);
            answer(state.act(&inner), "value")
        }
        "compare intervals" => {
            let inner = object(vec![
                ("do", text("compare")),
                ("left", text(name)),
                ("right", text(s(action, "other"))),
            ]);
            match state.act(&inner).as_ref().and_then(|r| r.get("result")) {
                Some(Json::Int(n)) => value(text(match n.signum() {
                    -1 => "less",
                    0 => "equal",
                    _ => "greater",
                })),
                _ => rejected("none"),
            }
        }
        "render interval" => {
            let inner = object(vec![
                ("do", text("render")),
                ("name", text(name)),
                ("patterns", Json::List(vec![text(s(action, "pattern"))])),
            ]);
            match state.act(&inner).as_ref().and_then(|r| r.get("joined")) {
                Some(Json::Text(t)) if !t.is_empty() => value(text(t)),
                _ => rejected("none"),
            }
        }
        "move" | "difference" => {
            let how = match s(action, "how") {
                "subtract" => 1,
                "inverse" => 2,
                _ => 0,
            };
            let (into, other, args) = if s(action, "do") == "move" {
                (
                    s(action, "into"),
                    s(action, "interval"),
                    vec![Json::Int(how)],
                )
            } else {
                let into = match s(action, "into") {
                    "" => "difference-result",
                    other => other,
                };
                (
                    into,
                    s(action, "other"),
                    vec![Json::Int(how), text(s(action, "mode"))],
                )
            };
            let saved = state.date_state(into);
            let inner = object(vec![
                ("do", text("calculate")),
                ("name", text(into)),
                ("left", text(name)),
                ("right", text(other)),
                ("args", Json::List(args)),
            ]);
            let record = state.act(&inner);
            let answered = if s(action, "do") == "move" {
                let ok = record
                    .as_ref()
                    .is_some_and(|r| r.get("ok") == Some(&Json::Bool(true)));
                match (ok, state.wall_fields(into)) {
                    (true, Some(fields)) => value(text(&shown(fields))),
                    _ => rejected("range"),
                }
            } else {
                answer(record, "value")
            };
            if answered.get("rejected").is_some() {
                if let Some(old) = saved {
                    if s(action, "do") == "move" {
                        state.restore_date(into, old);
                    }
                }
            }
            answered
        }
        "show" => match state.wall_fields(name) {
            Some(fields) => value(text(&shown(fields))),
            None => rejected("no value"),
        },
        "describe" => {
            let Some((instant, zone)) = state.date_of(name) else {
                return rejected("no value");
            };
            let Some(fields) = state.wall_fields(name) else {
                return rejected("no value");
            };
            let Ok(Some(period)) = period_at_utc(&zone, instant.epoch_seconds()) else {
                return rejected("zone");
            };
            let a = period.utoff.unsigned_abs();
            let sign = if period.utoff < 0 { '-' } else { '+' };
            value(Json::Text(format!(
                "{} {} {sign}{:02}{:02}",
                shown(fields),
                period.abbreviation,
                a / 3600,
                a % 3600 / 60
            )))
        }
        _ => rejected("not-implemented"),
    }
}

fn session(request: &Json) -> Outcome {
    let Some(actions) = request.get("actions").and_then(Json::as_list) else {
        return Outcome::Rejected("value/invalid-request".to_owned());
    };
    let Some(mut state) = Session::standard() else {
        return Outcome::NotImplemented;
    };
    let records = actions.iter().map(|a| act(&mut state, a)).collect();
    Outcome::Value(Json::List(records))
}

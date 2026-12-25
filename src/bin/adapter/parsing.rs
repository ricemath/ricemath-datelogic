//! Operations of the family `parsing`: the session with `date-from-text` actions.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::parse::parse_date_text;
use ricemath_datelogic::settings::{Clock, Context};
use ricemath_datelogic::value::UTC_ZONE;

/// The operations of this family.
pub const OPERATIONS: Operations = &[("session", session as Handler)];

/// The context of a session: the fixed context and the members of `config`.
fn context(config: Option<&Json>) -> Option<Context> {
    let mut context = Context::fixed();
    let Some(Json::Object(members)) = config else {
        return Some(context);
    };
    for (name, value) in members {
        let text = value.as_text()?;
        let (setting, text) = match name.as_str() {
            "zone" => {
                if text != UTC_ZONE {
                    return None;
                }
                continue;
            }
            "clock" => ("fixedclock", text),
            "date_order" => (
                "numericdateorder",
                if text == "month-day" { "US" } else { "other" },
            ),
            "default_time" => ("omittedtime", text),
            "two_digit_year" => ("shortyearrule", text),
            "month_year" if text == "default" => continue,
            "month_year" => ("monthyearorder", text),
            _ => return None,
        };
        context.set(setting, text).ok()?;
    }
    Some(context)
}

/// One session (`spec/PROTOCOL.md`, section 3).
fn session(request: &Json) -> Outcome {
    let Some(context) = context(request.get("config")) else {
        return Outcome::NotImplemented;
    };
    let Some(actions) = request.get("actions").and_then(Json::as_list) else {
        return Outcome::NotImplemented;
    };
    let mut records = Vec::with_capacity(actions.len());
    for action in actions {
        if action.get("do").and_then(Json::as_text) != Some("date-from-text") {
            return Outcome::NotImplemented;
        }
        let Some(record) = date_from_text(&context, action) else {
            return Outcome::NotImplemented;
        };
        records.push(Json::Object(vec![("ret".to_owned(), record)]));
    }
    Outcome::Value(Json::List(records))
}

/// The answer of `date-from-text`, or `None` when this version cannot answer it.
fn date_from_text(context: &Context, action: &Json) -> Option<Json> {
    let (Clock::Fixed(clock) | Clock::Running(clock)) = context.clock() else {
        return None;
    };
    let [year, month, day, hour, minute, second] = clock.fields.map(i64::from);
    let is_value = action.get("profile").and_then(Json::as_text) == Some("value");
    let result = match action.get("text") {
        Some(Json::Text(text)) => {
            parse_date_text(text, [year, month, day], context, &WordTable::english())
        }
        _ => Err(ricemath_datelogic::Error::ParseEmpty),
    };
    let current = context
        .get("omittedtime")
        .ok()?
        .eq_ignore_ascii_case("curr");
    let (time, value, error) = match result {
        Ok(found) => {
            let [y, m, d] = found.date;
            let (h, mi, s) = if found.end_of_day {
                (23, 59, 59)
            } else if current {
                (hour, minute, second)
            } else {
                (0, 0, 0)
            };
            let shown = format!("{y:04}-{m:02}-{d:02} {h:02}:{mi:02}:{s:02}");
            (
                is_value.then(|| UTC_ZONE.to_owned()),
                Json::Text(shown),
                String::new(),
            )
        }
        Err(e) => (None, Json::Null, e.code().to_owned()),
    };
    let error = if is_value {
        Json::Text(error)
    } else {
        Json::Null
    };
    let zone = time.map_or(Json::Null, Json::Text);
    Some(Json::Object(vec![
        ("value".to_owned(), value),
        ("error".to_owned(), error),
        ("zone".to_owned(), zone),
    ]))
}

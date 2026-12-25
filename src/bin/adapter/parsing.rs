//! Operations of the family `parsing`: the session with `date-from-text` actions.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::parse_text::{Options, parse_instant};
use ricemath_datelogic::settings::Context;

/// The operations of this family.
pub const OPERATIONS: Operations = &[("session", session as Handler)];

/// The context of a session: the fixed context and the members of `config`.
pub fn context(config: Option<&Json>) -> Option<Context> {
    let mut context = Context::fixed();
    let Some(Json::Object(members)) = config else {
        return Some(context);
    };
    for (name, value) in members {
        if name == "holidays" {
            for line in value.as_list()? {
                let (date, holiday) = line.as_text()?.split_once('=')?;
                context.add_holiday(date.trim(), holiday.trim());
            }
            continue;
        }
        let text = value.as_text()?;
        let (setting, text) = match name.as_str() {
            "zone" => ("tz", text),
            "clock" => ("fixedclock", text),
            "date_order" => (
                "numericdateorder",
                if text == "month-day" { "US" } else { "other" },
            ),
            "default_time" => ("omittedtime", text),
            "two_digit_year" => ("shortyearrule", text),
            "language" => ("language", text),
            "encoding" => ("encoding", text),
            "period_time_separator" => ("periodtimeseparator", text),
            "month_year" if text == "default" => continue,
            "month_year" => ("monthyearorder", text),
            _ => return None,
        };
        context.set(setting, text).ok()?;
    }
    Some(context)
}

/// The words of the language that the context selects.
pub fn words_of(context: &Context) -> WordTable {
    WordTable::selected(&context.get("language").unwrap_or_default())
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
    let is_value = action.get("profile").and_then(Json::as_text) == Some("value");
    let mut options = Options::default();
    for name in action.get("options").and_then(Json::as_list).unwrap_or(&[]) {
        if !options.skip(name.as_text()?) {
            return None;
        }
    }
    let result = match action.get("text") {
        Some(Json::Text(text)) => parse_instant(text, context, &words_of(context), &options),
        _ => Err(ricemath_datelogic::Error::ParseEmpty),
    };
    let (value, zone, error) = match result {
        Ok(found) => {
            let [y, m, d, h, mi, s] = found.fields;
            (
                Json::Text(format!("{y:04}-{m:02}-{d:02} {h:02}:{mi:02}:{s:02}")),
                Json::Text(found.zone),
                String::new(),
            )
        }
        Err(e) => (Json::Null, Json::Null, e.code().to_owned()),
    };
    let error = if is_value {
        Json::Text(error)
    } else {
        Json::Null
    };
    let zone = if is_value { zone } else { Json::Null };
    Some(Json::Object(vec![
        ("value".to_owned(), value),
        ("error".to_owned(), error),
        ("zone".to_owned(), zone),
    ]))
}

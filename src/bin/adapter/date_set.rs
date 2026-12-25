//! Operations of the family `date-set`: `date.replace` on a date value and `date.replace-field`
//! of the text profile.

use super::parsing::context;
use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::Error;
use ricemath_datelogic::date_set::{Current, DateValue, SetArg, replace};
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::parse_text::{Options, parse_instant};

/// The operations of this family.
pub const OPERATIONS: Operations = &[
    ("date.replace", replace_request as Handler),
    ("date.replace-field", replace_field as Handler),
];

fn arg_of(json: &Json) -> SetArg {
    let value = json.get("value");
    match json.get("type").and_then(Json::as_text) {
        Some("number") => match value {
            Some(Json::Int(n)) => SetArg::Number(*n),
            _ => SetArg::Absent,
        },
        Some("text") => value
            .and_then(Json::as_text)
            .map_or(SetArg::Absent, |t| SetArg::Text(t.to_owned())),
        Some("list") => SetArg::List(
            value
                .and_then(Json::as_list)
                .unwrap_or(&[])
                .iter()
                .map(arg_of)
                .collect(),
        ),
        _ => SetArg::Absent,
    }
}

fn numbers(values: &[i64]) -> Json {
    Json::List(values.iter().map(|n| Json::Int(*n)).collect())
}

fn text(value: &str) -> Json {
    Json::Text(value.to_owned())
}

fn replace_request(request: &Json) -> Outcome {
    let Some(context) = context(None) else {
        return Outcome::NotImplemented;
    };
    let words = WordTable::english();
    let local_zone = context.zone().unwrap_or("Etc/UTC").to_owned();
    let initial = request.get("initial");
    let state = initial.and_then(|i| i.get("state")).and_then(Json::as_text);
    let initial_text = initial.and_then(|i| i.get("text")).and_then(Json::as_text);
    let mut value = None;
    let mut failed = None;
    let mut error_before = String::new();
    if matches!(state, Some("valid" | "error")) {
        let parsed = initial_text
            .ok_or(Error::ParseEmpty)
            .and_then(|t| parse_instant(t, &context, &words, &Options::default()))
            .and_then(|p| DateValue::from_parsed(&p).map_err(|_| Error::ParseUnrecognized));
        match parsed {
            Ok(v) if state == Some("valid") => value = Some(v),
            Ok(_) => {
                failed = Some(Error::ParseUnrecognized);
            }
            Err(_) => return Outcome::NotImplemented,
        }
        if let Some(e) = failed {
            error_before = e.code().to_owned();
        }
    }
    let current = match (&value, failed) {
        (Some(v), _) => Current::Valid(v),
        (None, Some(e)) => Current::Failed(e),
        (None, None) => Current::Unset,
    };
    let args: Vec<SetArg> = request
        .get("arguments")
        .and_then(Json::as_list)
        .unwrap_or(&[])
        .iter()
        .map(arg_of)
        .collect();
    let selector = request.get("selector").and_then(Json::as_text);
    let result = replace(current, selector, &args, &local_zone);
    let (status, error, created) = match result {
        Ok(Some(v)) => (0, String::new(), Some(v)),
        Ok(None) => (1, String::new(), None),
        Err(e) => (1, e.code().to_owned(), None),
    };
    let mut members = vec![
        ("status".to_owned(), Json::Int(status)),
        ("error_before".to_owned(), Json::Text(error_before)),
        ("error".to_owned(), Json::Text(error)),
    ];
    let (stored, fields, local, utc, after) = match &created {
        Some(v) => {
            let local = if v.zone() == local_zone {
                v.fields()
            } else {
                v.fields_in(&local_zone).unwrap_or_default()
            };
            (
                text(&v.compact()),
                numbers(&v.fields()),
                numbers(&local),
                numbers(&v.utc_fields()),
                text(""),
            )
        }
        None => (
            text(""),
            numbers(&[]),
            numbers(&[]),
            numbers(&[]),
            text(Error::ValueNoValue.code()),
        ),
    };
    members.extend([
        ("stored".to_owned(), stored),
        ("fields".to_owned(), fields),
        ("local".to_owned(), local),
        ("utc".to_owned(), utc),
        ("error_after".to_owned(), after),
    ]);
    Outcome::Value(Json::Object(members))
}

fn replace_field(request: &Json) -> Outcome {
    if request.get("profile").and_then(Json::as_text) != Some("text") {
        return Outcome::NotImplemented;
    }
    let (Some(date), Some(field), Some(Json::Int(number))) = (
        request.get("date").and_then(Json::as_text),
        request.get("field").and_then(Json::as_text),
        request.get("value"),
    ) else {
        return Outcome::Rejected(Error::SetInvalidDateArgument.code().to_owned());
    };
    let flag = match request.get("flag") {
        Some(Json::Int(n)) => Some(*n),
        _ => None,
    };
    let Some(context) = context(None) else {
        return Outcome::NotImplemented;
    };
    let words = WordTable::english();
    let empty = || Outcome::Value(text(""));
    let Ok(parsed) = parse_instant(date, &context, &words, &Options::default()) else {
        return empty();
    };
    let Ok(value) = DateValue::from_parsed(&parsed) else {
        return empty();
    };
    match value.with_field_text(field, *number, flag) {
        Ok(changed) => Outcome::Value(text(&changed.compact())),
        Err(Error::SetUnknownField | Error::SetInvalidDate) => empty(),
        Err(e) => Outcome::from_error(e),
    }
}

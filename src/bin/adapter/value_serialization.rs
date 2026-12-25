//! Operations of the family `value-serialization`: split and join of fields, and the readers.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::serialized::{
    BusinessDay, Field, FieldKind, join_fields, read_date, read_duration, split_fields,
};
use ricemath_datelogic::settings::{Context, SerializedForm};

/// The operations of this family.
pub const OPERATIONS: Operations = &[
    ("value.split-fields", split as Handler),
    ("value.join-fields", join as Handler),
    ("value.read", read as Handler),
];

/// The context of a request: the fixed context and the `settings` pairs.
fn context(request: &Json) -> Option<Context> {
    let mut context = Context::fixed();
    for pair in request
        .get("settings")
        .and_then(Json::as_list)
        .unwrap_or(&[])
    {
        let [name, value] = pair.as_list()? else {
            return None;
        };
        let value = match value {
            Json::Int(n) => n.to_string(),
            Json::Text(t) => t.clone(),
            _ => return None,
        };
        context.set(name.as_text()?, &value).ok()?;
    }
    Some(context)
}

/// Whether the request keeps the fields as written.
fn no_normalize(request: &Json) -> bool {
    let flag = |json: Option<&Json>| {
        matches!(json, Some(Json::Int(n)) if *n != 0) || matches!(json, Some(Json::Bool(true)))
    };
    flag(request.get("bare_flag")) || flag(request.get("options").and_then(|o| o.get("nonorm")))
}

fn split(request: &Json) -> Outcome {
    let (Some(kind), Some(Json::Text(text)), Some(context)) = (
        request.get("kind").and_then(Json::as_text),
        request.get("input"),
        context(request),
    ) else {
        return Outcome::Rejected("value/invalid-request".to_owned());
    };
    let Some(kind) = FieldKind::from_name(kind) else {
        return Outcome::Rejected("value/invalid-request".to_owned());
    };
    let day = BusinessDay::from_context(&context);
    Outcome::Value(match split_fields(kind, text, no_normalize(request), day) {
        Some(fields) => Json::List(fields.into_iter().map(Json::Int).collect()),
        None => Json::Null,
    })
}

fn field(json: &Json) -> Field {
    match json {
        Json::Int(n) => Field::Int(*n),
        Json::Float(f) => Field::Float(*f),
        Json::Null => Field::Missing,
        Json::Text(t) => Field::Text(t.clone()),
        _ => Field::Text(String::new()),
    }
}

fn join(request: &Json) -> Outcome {
    let (Some(kind), Some(list), Some(context)) = (
        request.get("kind").and_then(Json::as_text),
        request.get("input").and_then(Json::as_list),
        context(request),
    ) else {
        return Outcome::Rejected("value/invalid-request".to_owned());
    };
    let Some(kind) = FieldKind::from_name(kind) else {
        return Outcome::Rejected("value/invalid-request".to_owned());
    };
    let form = match context.get("serializedform").as_deref() {
        Ok("1") => SerializedForm::Digits,
        Ok("2") => SerializedForm::Dashed,
        _ => SerializedForm::Compact,
    };
    let fields: Vec<Field> = list.iter().map(field).collect();
    let day = BusinessDay::from_context(&context);
    match join_fields(kind, &fields, no_normalize(request), form, day) {
        Ok(Some(text)) => Outcome::Value(Json::Text(text)),
        Ok(None) => Outcome::Value(Json::Null),
        Err(error) => Outcome::from_error(error),
    }
}

fn reading(status: Json, text: String, fields: Vec<i64>, input: &str, error: &str) -> Outcome {
    let member = |name: &str, value: Json| (name.to_owned(), value);
    Outcome::Value(Json::Object(vec![
        member("status", status),
        member("text", Json::Text(text)),
        member(
            "fields",
            Json::List(fields.into_iter().map(Json::Int).collect()),
        ),
        member("input", Json::Text(input.to_owned())),
        member("error", Json::Text(error.to_owned())),
    ]))
}

fn read(request: &Json) -> Outcome {
    let (Some(kind), Some(context)) = (
        request.get("kind").and_then(Json::as_text),
        context(request),
    ) else {
        return Outcome::Rejected("value/invalid-request".to_owned());
    };
    let text = request.get("text").and_then(Json::as_text);
    let selector = request.get("selector").and_then(Json::as_text);
    match (kind, text) {
        ("date", None) => reading(
            Json::Null,
            String::new(),
            Vec::new(),
            "",
            ricemath_datelogic::Error::ValueNoValue.code(),
        ),
        ("date", Some(text)) => match read_date(text, &context, selector) {
            Ok(found) => reading(Json::Int(0), found.text, found.fields.to_vec(), text, ""),
            Err(error) if selector == Some("gmt") => Outcome::from_error(error),
            Err(error) => reading(Json::Int(1), String::new(), Vec::new(), "", error.code()),
        },
        ("duration", None) => reading(Json::Null, "0:0:0:0:0:0:0".to_owned(), vec![0; 7], "", ""),
        ("duration", Some(text)) => {
            match read_duration(text, BusinessDay::from_context(&context)) {
                Ok(found) => reading(Json::Int(0), found.text, found.fields.to_vec(), text, ""),
                Err(error) => reading(Json::Int(1), String::new(), Vec::new(), "", error.code()),
            }
        }
        _ => Outcome::Rejected("value/invalid-request".to_owned()),
    }
}

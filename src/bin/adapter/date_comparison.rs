//! Operations of the family `date-comparison`.

use super::parsing::context;
use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::Error;
use ricemath_datelogic::compare::{compare_durations, compare_fields, compare_texts};
use ricemath_datelogic::interval::{Interval, ParseOptions, Schedule};
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::parse_text::{Options, parse_instant};

/// The operations of this family.
pub const OPERATIONS: Operations = &[
    ("date.compare-values", values as Handler),
    ("date.compare-texts", texts as Handler),
    ("date.compare-fields", fields as Handler),
    ("duration.compare", durations as Handler),
];

fn result_json(result: Result<i32, Error>) -> Json {
    match result {
        Ok(n) => Json::Int(i64::from(n)),
        Err(_) => Json::Null,
    }
}

fn text_or_empty(request: &Json, name: &str) -> Option<String> {
    request.get(name).and_then(Json::as_text).map(str::to_owned)
}

fn values(request: &Json) -> Outcome {
    let Some(context) = context(None) else {
        return Outcome::NotImplemented;
    };
    let words = WordTable::english();
    let options = Options::default();
    let read = |name: &str| match text_or_empty(request, name) {
        Some(text) => parse_instant(&text, &context, &words, &options).map(|p| p.fields),
        None => Err(Error::ParseEmpty),
    };
    let unset = |name: &str| request.get(name).is_none();
    let (a, b) = (read("left"), read("right"));
    // A member that is not in the request is an unset value: no parse, no error.
    let status =
        |r: &Result<[i64; 6], Error>, name: &str| Json::Int(i64::from(r.is_err() && !unset(name)));
    let code = |r: &Result<[i64; 6], Error>, name: &str| match r {
        Err(e) if !unset(name) => Json::Text(e.code().to_owned()),
        _ => Json::Text(String::new()),
    };
    let result = if request.get("other").is_some() {
        Json::Null
    } else {
        match (&a, &b) {
            (Ok(x), Ok(y)) => result_json(compare_fields(x, y)),
            _ => Json::Null,
        }
    };
    let errors = Json::List(vec![code(&a, "left"), code(&b, "right")]);
    Outcome::Value(Json::Object(vec![
        (
            "status".to_owned(),
            Json::List(vec![status(&a, "left"), status(&b, "right")]),
        ),
        ("errors".to_owned(), errors.clone()),
        ("errors_after".to_owned(), errors),
        ("result".to_owned(), result),
    ]))
}

fn texts(request: &Json) -> Outcome {
    if request.get("profile").and_then(Json::as_text) != Some("text") {
        return Outcome::NotImplemented;
    }
    let Some(context) = context(None) else {
        return Outcome::NotImplemented;
    };
    let result = match (
        text_or_empty(request, "left"),
        text_or_empty(request, "right"),
    ) {
        (Some(l), Some(r)) => compare_texts(&l, &r, &context, &WordTable::english()),
        _ => Err(Error::ParseEmpty),
    };
    Outcome::Value(result_json(result))
}

fn fields(request: &Json) -> Outcome {
    let list = |name: &str| -> Option<Vec<i64>> {
        request
            .get(name)?
            .as_list()?
            .iter()
            .map(|j| if let Json::Int(n) = j { Some(*n) } else { None })
            .collect()
    };
    let result = match (list("left"), list("right")) {
        (Some(l), Some(r)) => compare_fields(&l, &r),
        _ => Err(Error::SetInvalidArguments),
    };
    Outcome::Value(Json::Object(vec![
        ("result".to_owned(), result_json(result)),
        ("error_before".to_owned(), Json::Text(String::new())),
        ("error_after".to_owned(), Json::Text(String::new())),
    ]))
}

fn durations(request: &Json) -> Outcome {
    let schedule = Schedule::standard_week();
    let read = |name: &str, business: bool| {
        let text = text_or_empty(request, name).unwrap_or_default();
        let options = ParseOptions {
            mode_word: business.then(|| "business".to_owned()),
            no_normalize: false,
            kind: None,
        };
        Interval::parse(&text, &options, &schedule)
    };
    let a = read("left", false);
    let b = read(
        "right",
        request.get("right_business") == Some(&Json::Bool(true)),
    );
    let status = |r: &Result<Interval, Error>| Json::Int(i64::from(r.is_err()));
    let result = match (&a, &b) {
        _ if request.get("other_date").is_some() => Json::Null,
        (Ok(x), Ok(y)) => result_json(compare_durations(x, y, &schedule)),
        _ => Json::Null,
    };
    Outcome::Value(Json::Object(vec![
        (
            "status".to_owned(),
            Json::List(vec![status(&a), status(&b)]),
        ),
        ("result".to_owned(), result),
    ]))
}

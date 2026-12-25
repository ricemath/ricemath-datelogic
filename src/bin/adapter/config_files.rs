//! Operations of the family `config-files`: `config.load-and-parse`.

use super::configuration::{apply_pairs, parse_shown, reader_of};
use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::config::{Config, Report};
use ricemath_datelogic::settings::Context;

/// The operations of this family.
pub const OPERATIONS: Operations = &[("config.load-and-parse", load_and_parse as Handler)];

fn list_of(texts: &[&'static str]) -> Json {
    Json::List(texts.iter().map(|t| Json::Text((*t).to_owned())).collect())
}

fn load_and_parse(request: &Json) -> Outcome {
    let files = request.get("files").cloned().unwrap_or(Json::Null);
    let reader = reader_of(&files);
    let mut config = Config::new(Context::new());
    let mut ignored = Report::default();
    if let Some(list) = request.get("background") {
        apply_pairs(&mut config, list, &reader, &mut ignored);
    }
    let mut report = Report::default();
    if let Some(list) = request.get("settings") {
        apply_pairs(&mut config, list, &reader, &mut report);
    }
    let text = request.get("text").and_then(Json::as_text).unwrap_or("");
    let (parsed, later) = match parse_shown(&config, text) {
        Ok(shown) => (shown, Vec::new()),
        Err(code) => (String::new(), vec![code]),
    };
    let mut members = vec![
        ("diagnostics".to_owned(), list_of(&report.diagnostics)),
        ("parsed".to_owned(), Json::Text(parsed)),
        (
            "later".to_owned(),
            Json::List(later.into_iter().map(Json::Text).collect()),
        ),
        (
            "date_order".to_owned(),
            Json::Text(config.get_text("numericdateorder").unwrap_or_default()),
        ),
    ];
    if let Some(line) = report.invalid_line {
        members.push((
            "rejected".to_owned(),
            Json::Object(vec![
                (
                    "kind".to_owned(),
                    Json::Text("invalid-configuration-line".to_owned()),
                ),
                ("line".to_owned(), Json::Text(line)),
            ]),
        ));
    }
    Outcome::Value(Json::Object(members))
}

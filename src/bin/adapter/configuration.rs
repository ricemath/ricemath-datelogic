//! Operations of the family `configuration`, and the helpers of the family `config-files`.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::config::{Config, FileError, Report, Value};
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::parse_text::{Options, parse_instant};

/// The operations of this family.
pub const OPERATIONS: Operations = &[("config.apply", apply as Handler)];

/// A reader over the files of a request: name to content, and the member `:unreadable`.
pub fn reader_of(files: &Json) -> impl Fn(&str) -> Result<String, FileError> + '_ {
    move |path: &str| {
        if let Some(Json::List(names)) = files.get(":unreadable") {
            if names.iter().any(|n| n.as_text() == Some(path)) {
                return Err(FileError::Unreadable);
            }
        }
        match files.get(path) {
            Some(Json::Text(text)) => Ok(text.clone()),
            _ => Err(FileError::Missing),
        }
    }
}

/// Apply a list of `[name, value]` pairs in order.
pub fn apply_pairs(
    config: &mut Config,
    list: &Json,
    reader: &dyn Fn(&str) -> Result<String, FileError>,
    report: &mut Report,
) {
    for pair in list.as_list().unwrap_or(&[]) {
        if let Some([Json::Text(name), value]) = pair.as_list() {
            let value = value.as_text().unwrap_or("");
            config.set(name, value, reader, report);
        }
    }
}

/// The words of the language of a configuration.
pub fn words_of(config: &Config) -> WordTable {
    let name = config.get_text("language").unwrap_or_default();
    let full = match name.to_ascii_lowercase().as_str() {
        "fr" => "french",
        "de" => "german",
        "es" => "spanish",
        "nl" => "dutch",
        "sv" => "swedish",
        other => return WordTable::for_language(other).unwrap_or_else(WordTable::english),
    };
    WordTable::for_language(full).unwrap_or_else(WordTable::english)
}

/// The shown date of a text, or the error code.
pub fn parse_shown(config: &Config, text: &str) -> Result<String, String> {
    let words = words_of(config);
    match parse_instant(text, config.context(), &words, &Options::default()) {
        Ok(found) => {
            let [y, m, d, h, mi, s] = found.fields;
            Ok(format!("{y:04}-{m:02}-{d:02} {h:02}:{mi:02}:{s:02}"))
        }
        Err(error) => Err(error.code().to_owned()),
    }
}

fn typed_json(value: Value) -> Json {
    match value {
        Value::Text(t) => Json::Text(t),
        Value::Number(n) => Json::Int(n),
    }
}

/// `config.apply`: the settings of the profile, then the settings of the request.
fn apply(request: &Json) -> Outcome {
    let files = Json::Null;
    let reader = reader_of(&files);
    let mut config = Config::default();
    let mut ignored = Report::default();
    if let Some(profile) = request.get("profile") {
        apply_pairs(&mut config, profile, &reader, &mut ignored);
    }
    let mut report = Report::default();
    if let Some(list) = request.get("settings") {
        apply_pairs(&mut config, list, &reader, &mut report);
    }
    let mut stored = Vec::new();
    for name in request.get("read").and_then(Json::as_list).unwrap_or(&[]) {
        let Some(name) = name.as_text() else { continue };
        let value = match name.to_ascii_lowercase().as_str() {
            "fixedclock" | "runningclock" => config.get_typed(name),
            _ => config.get_text(name).map(Value::Text),
        };
        if let Ok(value) = value {
            stored.push(Json::List(vec![
                Json::Text(name.to_ascii_lowercase()),
                typed_json(value),
            ]));
        }
    }
    Outcome::Value(Json::Object(vec![
        ("applied".to_owned(), Json::Null),
        ("stored".to_owned(), Json::List(stored)),
        (
            "diagnostics".to_owned(),
            Json::List(
                report
                    .diagnostics
                    .iter()
                    .map(|d| Json::Text((*d).to_owned()))
                    .collect(),
            ),
        ),
    ]))
}

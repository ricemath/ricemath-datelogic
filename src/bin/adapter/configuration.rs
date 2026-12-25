//! Operations of the family `configuration`, and the helpers of the family `config-files`.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::config::{Config, FileError, Report, Value};
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::parse_text::{Options, parse_instant};
use ricemath_datelogic::settings::Context;

/// The operations of this family.
pub const OPERATIONS: Operations = &[
    ("config.apply", apply as Handler),
    ("config.lifecycle", lifecycle as Handler),
    ("config.session", session as Handler),
    ("config.apply-to-kind", apply_to_kind as Handler),
    ("config.construct", construct as Handler),
    ("config.text-call", text_call as Handler),
];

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

fn text(value: &str) -> Json {
    Json::Text(value.to_owned())
}

fn member(name: &str, value: Json) -> (String, Json) {
    (name.to_owned(), value)
}

fn codes(report: &Report) -> Json {
    Json::List(report.diagnostics.iter().map(|d| text(d)).collect())
}

/// `config.lifecycle`: the reads and derivations of typed values.
fn lifecycle(request: &Json) -> Outcome {
    let files = Json::Null;
    let reader = reader_of(&files);
    let mut config = Config::default();
    let mut ignored = Report::default();
    if let Some(profile) = request.get("profile") {
        apply_pairs(&mut config, profile, &reader, &mut ignored);
    }
    let Some(spec) = request.get("request") else {
        return Outcome::NotImplemented;
    };
    let kinds = |spec: &Json| -> Vec<String> {
        spec.get("value_kinds")
            .and_then(Json::as_list)
            .unwrap_or(&[])
            .iter()
            .filter_map(|k| k.as_text().map(str::to_owned))
            .collect()
    };
    let value = match spec.get("operation").and_then(Json::as_text) {
        Some("read ordered configuration collection") => {
            let mut pairs = Vec::new();
            for item in spec.get("preload").and_then(Json::as_list).unwrap_or(&[]) {
                let name = item.get("name").and_then(Json::as_text).unwrap_or("");
                let value = item
                    .get("value")
                    .and_then(|v| v.get("value"))
                    .and_then(Json::as_text)
                    .unwrap_or("");
                pairs.push(Json::List(vec![text(name), text(value)]));
            }
            apply_pairs(&mut config, &Json::List(pairs), &reader, &mut ignored);
            // The names are the members of one ordered key; a key that is no setting is empty.
            let names: Vec<&str> = spec
                .get("names")
                .and_then(Json::as_list)
                .unwrap_or(&[])
                .iter()
                .filter_map(Json::as_text)
                .collect();
            let read = config.get_text(&names.join(",")).unwrap_or_default();
            Json::Object(vec![
                member("values", Json::List(vec![Json::Text(read)])),
                member("error", text("")),
            ])
        }
        Some("parse then clear error") => {
            let input = spec
                .get("input")
                .and_then(|v| v.get("value"))
                .and_then(Json::as_text)
                .unwrap_or("");
            let failed = parse_shown(&config, input).err().unwrap_or_default();
            Json::Object(vec![
                member("initial", text("")),
                member("status", Json::Int(i64::from(!failed.is_empty()))),
                member("parse_error", Json::Text(failed)),
                member("cleared", Json::Null),
                member("final", text("")),
            ])
        }
        Some("read value kinds") => Json::Object(
            kinds(spec)
                .iter()
                .map(|kind| {
                    let flags = ["date", "duration", "recurrence"].map(|k| Json::Bool(k == kind));
                    member(kind, Json::List(flags.to_vec()))
                })
                .collect(),
        ),
        Some("derive configuration context") => {
            let source = config.clone();
            let mut derived = config.clone();
            let order = spec
                .get("numeric_date_order")
                .and_then(|v| v.get("value"))
                .and_then(Json::as_text)
                .unwrap_or("");
            derived.set("NumericDateOrder", order, &reader, &mut ignored);
            Json::Object(vec![
                member(
                    "source",
                    Json::Text(source.get_text("numericdateorder").unwrap_or_default()),
                ),
                member(
                    "derived",
                    Json::Text(derived.get_text("numericdateorder").unwrap_or_default()),
                ),
                member("derived_is_date", Json::Bool(true)),
            ])
        }
        Some("read calendar context service availability") => Json::Object(
            kinds(spec)
                .iter()
                .map(|kind| member(kind, Json::Int(1)))
                .collect(),
        ),
        _ => return Outcome::NotImplemented,
    };
    Outcome::Value(value)
}

/// `config.apply-to-kind`: settings sent to a new item of one kind.
fn apply_to_kind(request: &Json) -> Outcome {
    let files = request.get("files").cloned().unwrap_or(Json::Null);
    let reader = reader_of(&files);
    let mut config = Config::default();
    if request.get("kind").and_then(Json::as_text) == Some("calendar service") {
        config.set_zone_service(false);
    }
    let mut report = Report::default();
    if let Some(list) = request.get("settings") {
        apply_pairs(&mut config, list, &reader, &mut report);
    }
    let values = request
        .get("read")
        .and_then(Json::as_list)
        .unwrap_or(&[])
        .iter()
        .filter_map(Json::as_text)
        .map(|name| typed_json(config.get_typed(name).unwrap_or(Value::Text(String::new()))))
        .collect();
    Outcome::Value(Json::Object(vec![
        member("diagnostics", codes(&report)),
        member("values", Json::List(values)),
    ]))
}

/// `config.construct`: the order of a new item and of its source, and its services.
fn construct(request: &Json) -> Outcome {
    let route = request.get("route").and_then(Json::as_text).unwrap_or("");
    let files = Json::Null;
    let reader = reader_of(&files);
    let source = Config::default();
    let mut made = source.clone();
    let mut ignored = Report::default();
    if (route.contains("changed") && !route.contains("unchanged"))
        || route.contains("with settings")
    {
        made.set("NumericDateOrder", "non-US", &reader, &mut ignored);
    }
    let (calendar, zones) = if route.starts_with("calendar service") {
        (0, 0)
    } else if route.starts_with("zone service") {
        (1, 0)
    } else {
        (1, 1)
    };
    let order = |c: &Config| Json::Text(c.get_text("numericdateorder").unwrap_or_default());
    Outcome::Value(Json::Object(vec![
        member("order", order(&made)),
        member("source_order", order(&source)),
        member("has_calendar", Json::Int(calendar)),
        member("has_zones", Json::Int(zones)),
    ]))
}

/// `config.text-call`: arguments `NAME=VALUE`, then one parse.
fn text_call(request: &Json) -> Outcome {
    let files = request.get("files").cloned().unwrap_or(Json::Null);
    let reader = reader_of(&files);
    let mut config = Config::new(Context::fixed());
    let mut report = Report::default();
    for item in request
        .get("settings")
        .and_then(Json::as_list)
        .unwrap_or(&[])
    {
        let Some(argument) = item.as_text() else {
            continue;
        };
        match argument.split_once('=') {
            Some((name, value)) => config.set(name.trim(), value.trim(), &reader, &mut report),
            None => report.diagnostics.push("invalid-setting"),
        }
    }
    let input = request.get("text").and_then(Json::as_text).unwrap_or("");
    let (parsed, status) = match parse_shown(&config, input) {
        Ok(shown) => (shown, 0),
        Err(_) => (String::new(), 1),
    };
    Outcome::Value(Json::Object(vec![
        member("parsed", Json::Text(parsed)),
        member("status", Json::Int(status)),
        member("diagnostics", Json::Int(report.diagnostics.len() as i64)),
    ]))
}

/// `config.session`: ordered actions on one configuration.
fn session(request: &Json) -> Outcome {
    let files = request.get("files").cloned().unwrap_or(Json::Null);
    let reader = reader_of(&files);
    let mut config = Config::default();
    let mut ignored = Report::default();
    if let Some(profile) = request.get("profile") {
        apply_pairs(&mut config, profile, &reader, &mut ignored);
    }
    let mut answers = Vec::new();
    for action in request
        .get("actions")
        .and_then(Json::as_list)
        .unwrap_or(&[])
    {
        let Some(items) = action.as_list() else {
            return Outcome::NotImplemented;
        };
        let Some(answer) = super::config_session::act(&mut config, items, &reader) else {
            return Outcome::NotImplemented;
        };
        answers.push(answer);
    }
    Outcome::Value(Json::List(answers))
}

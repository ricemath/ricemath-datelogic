//! Operations of the family `pattern-parsing`: the session with `parse-pattern` actions.

use super::parsing::context;
use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::pattern::{Failure, PatternValue, parse_with_pattern};
use ricemath_datelogic::settings::Context;
use ricemath_datelogic::zone::period::{fields_of, period_at_utc};

/// The operations of this family.
pub const OPERATIONS: Operations = &[("session", session as Handler)];

/// A stored date value: the last result and its stored error.
#[derive(Default)]
struct Stored {
    name: String,
    value: Option<PatternValue>,
    error: String,
}

fn shown(fields: [i64; 6]) -> String {
    let [y, m, d, h, mi, s] = fields;
    format!("{y:04}-{m:02}-{d:02} {h:02}:{mi:02}:{s:02}")
}

/// The fields of an instant in a zone, or `None` when the zone has no period there.
fn local_fields(ctx: &Context, utc: i64) -> Option<[i64; 6]> {
    let zone = ctx.zone().unwrap_or("Etc/UTC");
    let period = period_at_utc(zone, utc).ok()??;
    Some(fields_of(utc + i64::from(period.utoff)))
}

fn setting_text(value: &Json) -> Option<String> {
    match value {
        Json::Text(text) => Some(text.clone()),
        Json::Int(n) => Some(n.to_string()),
        Json::Bool(b) => Some(if *b { "1" } else { "0" }.to_owned()),
        _ => None,
    }
}

struct Session {
    ctx: Context,
    words: WordTable,
    values: Vec<Stored>,
}

impl Session {
    fn stored(&mut self, action: &Json) -> Option<&mut Stored> {
        let name = action.get("on").and_then(Json::as_text)?;
        self.values.iter_mut().find(|v| v.name == name)
    }

    /// The record of one action, or `None` when this version cannot answer it.
    fn act(&mut self, action: &Json) -> Option<Json> {
        let ret = |value: Json| Some(Json::Object(vec![("ret".to_owned(), value)]));
        let rejected = || {
            Some(Json::Object(vec![(
                "rejected".to_owned(),
                Json::Bool(true),
            )]))
        };
        match action.get("do").and_then(Json::as_text)? {
            "new" => {
                if action.get("text").is_some() {
                    return None;
                }
                let name = action.get("on").and_then(Json::as_text)?.to_owned();
                self.values.retain(|v| v.name != name);
                self.values.push(Stored {
                    name,
                    ..Stored::default()
                });
                ret(Json::Null)
            }
            "parse-pattern" => {
                if matches!(action.get("captures"), Some(Json::Bool(true))) {
                    return None;
                }
                let pattern = action.get("pattern").and_then(Json::as_text)?;
                let text = action.get("text").and_then(Json::as_text)?;
                let result = parse_with_pattern(pattern, text, &self.ctx, &self.words);
                let stored = self.stored(action)?;
                let before = stored.error.clone();
                let answer = match result {
                    Err(Failure::InvalidRegex) => return rejected(),
                    Ok(value) => {
                        stored.value = Some(value);
                        stored.error.clear();
                        Json::Int(0)
                    }
                    Err(Failure::NoMatch) => {
                        stored.value = None;
                        stored.error.clear();
                        Json::Int(1)
                    }
                    Err(Failure::Error(error)) if error.code().starts_with("pattern-error/") => {
                        Json::Text(error.code().to_owned())
                    }
                    Err(Failure::Error(error)) => {
                        stored.value = None;
                        stored.error = error.code().to_owned();
                        Json::Int(1)
                    }
                };
                Some(Json::Object(vec![
                    ("ret".to_owned(), answer),
                    ("error_before".to_owned(), Json::Text(before)),
                    ("error_after".to_owned(), Json::Text(stored.error.clone())),
                ]))
            }
            "date-from-pattern" => {
                let pattern = action.get("pattern").and_then(Json::as_text)?;
                let text = action.get("text").and_then(Json::as_text)?;
                match parse_with_pattern(pattern, text, &self.ctx, &self.words) {
                    Err(Failure::InvalidRegex) => rejected(),
                    Ok(value) => ret(Json::Text(
                        local_fields(&self.ctx, value.utc)
                            .map(shown)
                            .unwrap_or_default(),
                    )),
                    Err(_) => ret(Json::Text(String::new())),
                }
            }
            "read" => {
                let zone = action
                    .get("zone")
                    .and_then(Json::as_text)
                    .unwrap_or("parsed");
                let fields = match action.get("form").and_then(Json::as_text) {
                    None | Some("text" | "fields") => action.get("form").and_then(Json::as_text),
                    Some(_) => return None,
                };
                let value = self.stored(action)?.value;
                let ctx = &self.ctx;
                let read = value.and_then(|v| match zone {
                    "parsed" => Some(fields_of(v.utc + v.offset)),
                    "local" => local_fields(ctx, v.utc),
                    "utc" => Some(fields_of(v.utc)),
                    _ => None,
                });
                ret(match (fields, read) {
                    (Some("fields"), Some(f)) => Json::List(f.into_iter().map(Json::Int).collect()),
                    (Some("fields"), None) => Json::List(Vec::new()),
                    (_, Some(f)) => Json::Text(shown(f)),
                    (_, None) => Json::Text(String::new()),
                })
            }
            "error" => {
                let error = self.stored(action)?.error.clone();
                ret(Json::Text(error))
            }
            "configure" => {
                let Some(Json::Object(settings)) = action.get("settings") else {
                    return None;
                };
                for (name, value) in settings {
                    self.ctx.set(name, &setting_text(value)?).ok()?;
                }
                ret(Json::Null)
            }
            "reconfigure-text" => {
                for setting in action.get("settings").and_then(Json::as_list)? {
                    let (name, value) = setting.as_text()?.split_once('=')?;
                    self.ctx.set(name, value).ok()?;
                }
                ret(Json::Null)
            }
            _ => None,
        }
    }
}

/// The members of `config` that the context does not know, and the words of the language.
fn split_config(config: Option<&Json>) -> Option<(Option<Json>, WordTable)> {
    let Some(Json::Object(members)) = config else {
        return Some((None, WordTable::english()));
    };
    let mut words = WordTable::english();
    let mut rest = Vec::new();
    for (name, value) in members {
        match name.as_str() {
            "language" => words = WordTable::for_language(value.as_text()?)?,
            "encoding" => {}
            _ => rest.push((name.clone(), value.clone())),
        }
    }
    Some((Some(Json::Object(rest)), words))
}

/// One session (`spec/PROTOCOL.md`, section 3).
fn session(request: &Json) -> Outcome {
    let Some((config, words)) = split_config(request.get("config")) else {
        return Outcome::NotImplemented;
    };
    let Some(ctx) = context(config.as_ref()) else {
        return Outcome::NotImplemented;
    };
    let Some(actions) = request.get("actions").and_then(Json::as_list) else {
        return Outcome::NotImplemented;
    };
    let mut state = Session {
        ctx,
        words,
        values: Vec::new(),
    };
    let mut records = Vec::with_capacity(actions.len());
    for action in actions {
        match state.act(action) {
            Some(record) => records.push(record),
            None => return Outcome::NotImplemented,
        }
    }
    Outcome::Value(Json::List(records))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_action_is_not_implemented() {
        let input = Json::parse(r#"{"config": {}, "actions": [{"do": "frobnicate"}]}"#).unwrap();
        assert!(matches!(session(&input), Outcome::NotImplemented));
    }

    #[test]
    fn a_pattern_error_has_its_code_as_the_status() {
        let input = Json::parse(
            r#"{"config": {}, "actions": [{"do": "new", "on": "r"},
            {"do": "parse-pattern", "on": "r", "pattern": "%d", "text": "x"}]}"#,
        )
        .unwrap();
        let Outcome::Value(value) = session(&input) else {
            panic!("no value")
        };
        assert!(value.to_string().contains("pattern-error/date-incomplete"));
    }
}

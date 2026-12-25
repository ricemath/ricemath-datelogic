//! Operations of the families `partial-parsing` and `partial-parsing-edges`: a session of
//! stored values with full, date-only and time-only parsing, and the leading-token read.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::Error;
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::parse_text::partial::{
    Stored, parse_date_only, parse_prefix, parse_time_only,
};
use ricemath_datelogic::parse_text::{Options, parse_instant};
use ricemath_datelogic::settings::Context;

/// The operations of this family.
pub const OPERATIONS: Operations = &[("session", session as Handler)];

/// One stored value: the date, and the stored error text.
#[derive(Default)]
struct Slot {
    value: Option<Stored>,
    error: String,
}

/// The context of a session. The settings `language` and `encoding` are kept only for English.
fn context(config: Option<&Json>) -> Option<Context> {
    let mut kept = Vec::new();
    if let Some(Json::Object(members)) = config {
        for (name, value) in members {
            match (name.as_str(), value.as_text()) {
                ("language", Some("English")) | ("encoding", Some("ascii" | "utf-8")) => {}
                ("language" | "encoding", _) => return None,
                _ => kept.push((name.clone(), value.clone())),
            }
        }
    }
    super::parsing::context(Some(&Json::Object(kept)))
}

fn options_of(action: &Json) -> Option<Options> {
    let mut options = Options::default();
    for name in action.get("options").and_then(Json::as_list).unwrap_or(&[]) {
        if !options.skip(name.as_text()?) {
            return None;
        }
    }
    Some(options)
}

fn text_of(action: &Json) -> Option<&str> {
    action.get("text").and_then(Json::as_text)
}

/// One session (`spec/PROTOCOL.md`, section 3).
pub fn session(request: &Json) -> Outcome {
    let Some(context) = context(request.get("config")) else {
        return Outcome::NotImplemented;
    };
    let Some(actions) = request.get("actions").and_then(Json::as_list) else {
        return Outcome::NotImplemented;
    };
    let words = WordTable::english();
    let mut slots: Vec<(String, Slot)> = Vec::new();
    let mut records = Vec::with_capacity(actions.len());
    for action in actions {
        let Some(record) = run(action, &context, &words, &mut slots) else {
            return Outcome::NotImplemented;
        };
        records.push(record);
    }
    Outcome::Value(Json::List(records))
}

fn run(
    action: &Json,
    context: &Context,
    words: &WordTable,
    slots: &mut Vec<(String, Slot)>,
) -> Option<Json> {
    let operation = action.get("do").and_then(Json::as_text)?;
    if operation == "prefix" {
        return prefix(action, context, words);
    }
    let name = action.get("on").and_then(Json::as_text)?.to_owned();
    let index = match slots.iter().position(|(n, _)| *n == name) {
        Some(i) => i,
        None if operation == "new" => {
            slots.push((name, Slot::default()));
            slots.len() - 1
        }
        None => return None,
    };
    let slot = &mut slots[index].1;
    let before = slot.error.clone();
    let options = options_of(action)?;
    let ret = match operation {
        "new" => {
            *slot = Slot::default();
            if let Some(text) = text_of(action) {
                full(slot, text, context, words, &options);
            }
            Json::Null
        }
        "parse" => status(full(
            slot,
            text_of(action).unwrap_or(""),
            context,
            words,
            &options,
        )),
        "parse-date" => {
            let result = parse_date_only(
                text_of(action),
                slot.value.as_ref(),
                context,
                words,
                &options,
            );
            status(keep(slot, result))
        }
        "parse-time" => {
            let result = parse_time_only(
                text_of(action),
                slot.value.as_ref(),
                context,
                words,
                &options,
            );
            status(keep(slot, result))
        }
        "read" => read(slot, action, context)?,
        "error" => Json::Text(slot.error.clone()),
        "clear-error" => {
            slot.error.clear();
            Json::Null
        }
        "render" => {
            if action.get("pattern").and_then(Json::as_text) != Some("%Z|%z") {
                return None;
            }
            Json::Text(slot.value.as_ref()?.zone_label()?)
        }
        _ => return None,
    };
    Some(Json::Object(vec![
        ("ret".to_owned(), ret),
        ("error_before".to_owned(), Json::Text(before)),
        ("error_after".to_owned(), Json::Text(slot.error.clone())),
    ]))
}

fn status(ok: bool) -> Json {
    Json::Int(i64::from(!ok))
}

/// A complete parse. A failure clears the value.
fn full(
    slot: &mut Slot,
    text: &str,
    context: &Context,
    words: &WordTable,
    options: &Options,
) -> bool {
    match parse_instant(text, context, words, options) {
        Ok(parsed) => {
            slot.value = Some(Stored::from_parsed(&parsed));
            slot.error.clear();
            true
        }
        Err(e) => {
            slot.value = None;
            slot.error = e.code().to_owned();
            false
        }
    }
}

/// A partial parse. A failure keeps the value.
fn keep(slot: &mut Slot, result: Result<Stored, Error>) -> bool {
    match result {
        Ok(value) => {
            slot.value = Some(value);
            slot.error.clear();
            true
        }
        Err(e) => {
            slot.error = e.code().to_owned();
            false
        }
    }
}

fn fields_text(f: [i64; 6]) -> String {
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        f[0], f[1], f[2], f[3], f[4], f[5]
    )
}

fn read(slot: &mut Slot, action: &Json, context: &Context) -> Option<Json> {
    let Some(value) = &slot.value else {
        slot.error = Error::ValueNoValue.code().to_owned();
        return Some(Json::Text(String::new()));
    };
    if !slot.error.is_empty() {
        return Some(Json::Text(String::new()));
    }
    let fields = match action
        .get("zone")
        .and_then(Json::as_text)
        .unwrap_or("parsed")
    {
        "parsed" => value.civil()?,
        "utc" => value.utc_fields(),
        "local" => value
            .local_fields(context.zone().unwrap_or("Etc/UTC"))
            .ok()?,
        _ => return None,
    };
    if action.get("form").and_then(Json::as_text) == Some("fields") {
        return Some(Json::List(fields.iter().map(|n| Json::Int(*n)).collect()));
    }
    Some(Json::Text(fields_text(fields)))
}

fn prefix(action: &Json, context: &Context, words: &WordTable) -> Option<Json> {
    let options = options_of(action)?;
    let value = action.get("value")?;
    let shape = action.get("shape").and_then(Json::as_text)?;
    let (result, rest) = if shape == "tokens" {
        let tokens: Vec<Option<String>> = value
            .as_list()?
            .iter()
            .map(|t| match t {
                Json::Text(s) => Some(Some(s.clone())),
                Json::Int(n) => Some(Some(n.to_string())),
                Json::Null => Some(None),
                _ => None,
            })
            .collect::<Option<_>>()?;
        let (parsed, used) = parse_prefix(&tokens, context, words, &options);
        let rest = value.as_list()?.get(used..)?.to_vec();
        (parsed, Json::List(rest))
    } else {
        let text = value.as_text()?;
        (
            parse_instant(text, context, words, &options).ok(),
            value.clone(),
        )
    };
    let shown = result.map_or(String::new(), |p| fields_text(p.fields));
    Some(Json::Object(vec![(
        "ret".to_owned(),
        Json::Object(vec![
            ("result".to_owned(), Json::Text(shown)),
            ("shape".to_owned(), rest),
        ]),
    )]))
}

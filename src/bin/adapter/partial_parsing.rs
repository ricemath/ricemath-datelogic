//! Operations of the families `partial-parsing` and `partial-parsing-edges`: a session of
//! stored values with full, date-only and time-only parsing, and the leading-token read.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::Error;
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::parse_text::partial::{
    Stored, parse_date_only, parse_prefix, parse_time_only,
};
use ricemath_datelogic::parse_text::supplied::{date_text_flags, parse_pattern, time_text_flags};
use ricemath_datelogic::parse_text::{Options, parse_instant};
use ricemath_datelogic::settings::Context;

/// The operations of this family.
pub const OPERATIONS: Operations = &[("session", session as Handler)];

/// The flags of month, day, hour, minute and second that the last parse supplied.
type Flags = [bool; 5];

/// One stored value: the date, and the stored error text.
#[derive(Default)]
struct Slot {
    value: Option<Stored>,
    error: String,
    /// The text of the last successful complete or pattern parse; empty after another change.
    source: String,
    /// What the text supplied (`complete`).
    supplied: Option<Flags>,
    /// The last complete parse failed with an invalid date: a read keeps that error, and after
    /// the error is cleared a read finds no value and changes nothing.
    invalid_date: bool,
    /// The converted readings (local, UTC) that were read: the fields and a flag. A successful
    /// partial parse flips the flag; a read gives the kept fields while the flag is down.
    snapshots: [Option<([i64; 6], bool)>; 2],
}

/// The context of a session. The settings `language` and `encoding` are kept only for English.
fn context(config: Option<&Json>) -> Option<Context> {
    context_and_words(config).map(|(context, _)| context)
}

/// The context and the word table of the language setting.
fn context_and_words(config: Option<&Json>) -> Option<(Context, WordTable)> {
    let mut words = WordTable::english();
    let mut kept = Vec::new();
    if let Some(Json::Object(members)) = config {
        for (name, value) in members {
            match (name.as_str(), value.as_text()) {
                ("language", Some("English")) | ("encoding", Some("ascii" | "utf-8")) => {}
                ("language", Some("French")) => words = WordTable::french(),
                ("language" | "encoding", _) => return None,
                _ => kept.push((name.clone(), value.clone())),
            }
        }
    }
    let context = super::parsing::context(Some(&Json::Object(kept)))?;
    Some((context, words))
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
    let Some((context, words)) = context_and_words(request.get("config")) else {
        return Outcome::NotImplemented;
    };
    let Some(actions) = request.get("actions").and_then(Json::as_list) else {
        return Outcome::NotImplemented;
    };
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
            let base = if slot.error.is_empty() { slot.value.as_ref() } else { None };
            let result = parse_date_only(
                text_of(action),
                base,
                context,
                words,
                &options,
            );
            let flags = text_of(action).map(date_text_flags);
            let ok = keep(slot, result);
            if ok {
                let [h, mn, sec] = slot.supplied.map_or([true; 3], |f| [f[2], f[3], f[4]]);
                let [m, d] = flags.unwrap_or([true; 2]);
                slot.supplied = Some([m, d, h, mn, sec]);
            }
            status(ok)
        }
        "parse-time" => {
            let base = if slot.error.is_empty() { slot.value.as_ref() } else { None };
            let result = parse_time_only(
                text_of(action),
                base,
                context,
                words,
                &options,
            );
            let flags = text_of(action).map(time_text_flags);
            let ok = keep(slot, result);
            if ok {
                let [m, d] = slot.supplied.map_or([true; 2], |f| [f[0], f[1]]);
                let [h, mn, sec] = flags.unwrap_or([true; 3]);
                slot.supplied = Some([m, d, h, mn, sec]);
            }
            status(ok)
        }
        "parse-pattern" => pattern(slot, action, context, words, &options)?,
        "set-field" => {
            let field = action.get("field").and_then(Json::as_text)?;
            let Some(Json::Int(number)) = action.get("value") else {
                return None;
            };
            let number = *number;
            let result = slot
                .value
                .as_ref()
                .map_or(Err(Error::ValueNoValue), |v| v.with_field(field, number));
            changed(slot, result)
        }
        "convert" => {
            let zone = action.get("zone").and_then(Json::as_text)?;
            let result = slot
                .value
                .as_ref()
                .map_or(Err(Error::ValueNoValue), |v| v.converted(zone));
            changed(slot, result)
        }
        "source" => {
            if action.get("form").and_then(Json::as_text) == Some("list") {
                Json::List(if slot.source.is_empty() {
                    Vec::new()
                } else {
                    vec![Json::Text(slot.source.clone())]
                })
            } else {
                Json::Text(slot.source.clone())
            }
        }
        "complete" => complete(slot, action),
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
    let first = match ret {
        Json::Object(_) if operation == "read" => ("rejected".to_owned(), Json::Bool(true)),
        ret => ("ret".to_owned(), ret),
    };
    Some(Json::Object(vec![
        first,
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
            slot.supplied = Some(parsed.supplied);
            slot.invalid_date = false;
            slot.snapshots = [None; 2];
            slot.source = text.to_owned();
            slot.error.clear();
            true
        }
        Err(e) => {
            slot.value = None;
            slot.supplied = None;
            slot.source.clear();
            slot.error = e.code().to_owned();
            slot.invalid_date = slot.error == "parse/invalid-date";
            slot.snapshots = [None; 2];
            false
        }
    }
}

/// A pattern parse. A failure clears the value; only an empty text leaves an error.
fn pattern(
    slot: &mut Slot,
    action: &Json,
    context: &Context,
    words: &WordTable,
    options: &Options,
) -> Option<Json> {
    let pattern = action.get("pattern").and_then(Json::as_text)?;
    let text = text_of(action).unwrap_or("");
    match parse_pattern(pattern, text, context, words, options) {
        Ok(parsed) => {
            slot.value = Some(Stored::from_parsed(&parsed));
            slot.supplied = Some(parsed.supplied);
            slot.source = text.to_owned();
            slot.snapshots = [None; 2];
            slot.error.clear();
            Some(status(true))
        }
        Err(e) => {
            slot.value = None;
            slot.supplied = None;
            slot.invalid_date = false;
            slot.snapshots = [None; 2];
            slot.source.clear();
            slot.error = if e == Error::PatternEmpty {
                e.code().to_owned()
            } else {
                String::new()
            };
            Some(status(false))
        }
    }
}

/// A change of the stored value (`set-field`, `convert`). It forgets the remembered text.
fn changed(slot: &mut Slot, result: Result<Stored, Error>) -> Json {
    match result {
        Ok(value) => {
            slot.value = Some(value);
            slot.snapshots = [None; 2];
            slot.source.clear();
            slot.error.clear();
            status(true)
        }
        Err(e) => {
            slot.error = e.code().to_owned();
            status(false)
        }
    }
}

/// A completeness query. It never changes the error.
fn complete(slot: &Slot, action: &Json) -> Json {
    let Some(flags) = slot.supplied.filter(|_| slot.value.is_some()) else {
        return Json::Null;
    };
    let index = match action.get("selector") {
        None | Some(Json::Null) => None,
        Some(Json::Text(t)) => match t.as_str() {
            "" => None,
            "m" => Some(0),
            "d" => Some(1),
            "h" => Some(2),
            "mn" => Some(3),
            "s" => Some(4),
            _ => return Json::Int(0),
        },
        Some(Json::Int(0)) => None,
        Some(_) => return Json::Int(0),
    };
    let on = match index {
        Some(i) => flags[i],
        None => flags.iter().all(|f| *f),
    };
    Json::Int(i64::from(on))
}

/// A partial parse. A failure keeps the value.
fn keep(slot: &mut Slot, result: Result<Stored, Error>) -> bool {
    match result {
        Ok(value) => {
            slot.value = Some(value);
            for (_, dirty) in slot.snapshots.iter_mut().flatten() {
                *dirty = !*dirty;
            }
            slot.source.clear();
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
        if slot.invalid_date {
            let zone = action.get("zone").and_then(Json::as_text).unwrap_or("parsed");
            if !slot.error.is_empty() {
                return Some(Json::Text(String::new()));
            }
            if zone == "parsed" {
                return Some(Json::Null);
            }
            return Some(Json::Object(vec![("rejected".to_owned(), Json::Bool(true))]));
        }
        slot.error = Error::ValueNoValue.code().to_owned();
        return Some(Json::Text(String::new()));
    };
    if !slot.error.is_empty() {
        return Some(Json::Text(String::new()));
    }
    let zone = action
        .get("zone")
        .and_then(Json::as_text)
        .unwrap_or("parsed");
    let fields = match zone {
        "parsed" => value.civil()?,
        "utc" | "local" => {
            let at = usize::from(zone == "utc");
            let fresh = if at == 1 {
                value.utc_fields()
            } else {
                value
                    .local_fields(context.zone().unwrap_or("Etc/UTC"))
                    .ok()?
            };
            let kept = match slot.snapshots[at] {
                Some((kept, false)) => kept,
                _ => fresh,
            };
            slot.snapshots[at] = Some((kept, false));
            kept
        }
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

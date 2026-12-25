//! Operations of the family `rendering`: `render.date`, `render.session`, `render.duration` and
//! `render.duration-function`.

use super::parsing::{context, words_of};
use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::format::{Moment, render};
use ricemath_datelogic::interval::{Calc, Interval, ParseOptions, Schedule};
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::parse_text::{Options, parse_instant};
use ricemath_datelogic::settings::Context;

/// The operations of this family.
pub const OPERATIONS: Operations = &[
    ("render.date", render_date as Handler),
    ("render.session", render_session as Handler),
    ("render.duration", render_duration as Handler),
    (
        "render.duration-function",
        render_duration_function as Handler,
    ),
];

fn duration_of(request: &Json) -> Option<Interval> {
    let text = request.get("duration").and_then(Json::as_text)?;
    Interval::parse(text, &ParseOptions::default(), &Schedule::standard_week()).ok()
}

/// The field text with one sign in front when all fields are negative or zero.
fn stored_text(value: &Interval) -> String {
    let fields = value.fields();
    if fields.iter().any(|f| *f < 0) && fields.iter().all(|f| *f <= 0) {
        let parts: Vec<String> = fields
            .iter()
            .map(|f| f.unsigned_abs().to_string())
            .collect();
        format!("-{}", parts.join(":"))
    } else {
        value.field_text()
    }
}

fn render_duration(request: &Json) -> Outcome {
    let Some(patterns) = request.get("patterns").and_then(Json::as_list) else {
        return Outcome::NotImplemented;
    };
    let schedule = Schedule::standard_week();
    let value = duration_of(request);
    let list = patterns
        .iter()
        .map(|p| match (value, p.as_text()) {
            (Some(v), Some(p)) => Json::Text(v.render(p, &schedule)),
            _ => Json::Null,
        })
        .collect();
    let stored = value.map_or(Json::Null, |v| Json::Text(stored_text(&v)));
    Outcome::Value(Json::Object(vec![
        ("status".to_owned(), Json::Int(i64::from(value.is_none()))),
        ("list".to_owned(), Json::List(list)),
        ("stored".to_owned(), stored),
    ]))
}

/// The arguments are an optional mode, an optional number of decimals (or `null`) and patterns.
fn render_duration_function(request: &Json) -> Outcome {
    let Some(args) = request.get("args").and_then(Json::as_list) else {
        return Outcome::NotImplemented;
    };
    let mut rest = args;
    let mut calc = Calc::Exact;
    if let Some(found) = rest
        .first()
        .and_then(Json::as_text)
        .and_then(Calc::from_name)
    {
        calc = found;
        rest = &rest[1..];
    }
    let mut decimals = 0;
    match rest.first() {
        Some(Json::Null) => rest = &rest[1..],
        Some(Json::Int(n)) => {
            decimals = usize::try_from(*n).unwrap_or(0).min(100);
            rest = &rest[1..];
        }
        _ => {}
    }
    let schedule = Schedule::standard_week();
    let list = match duration_of(request) {
        Some(v) => rest
            .iter()
            .filter_map(Json::as_text)
            .map(|p| Json::Text(v.render_with(p, &schedule, calc, decimals)))
            .collect(),
        None => Vec::new(),
    };
    Outcome::Value(Json::Object(vec![("list".to_owned(), Json::List(list))]))
}

/// The context of a request: the fixed context, the zone and the settings.
pub fn request_context(request: &Json) -> Option<Context> {
    let mut ctx = context(None)?;
    if let Some(zone) = request.get("zone").and_then(Json::as_text) {
        ctx.set("tz", zone).ok()?;
    }
    apply_settings(&mut ctx, request.get("settings"))?;
    Some(ctx)
}

pub fn apply_settings(ctx: &mut Context, settings: Option<&Json>) -> Option<()> {
    for pair in settings.and_then(Json::as_list).unwrap_or(&[]) {
        let pair = pair.as_list()?;
        let (name, value) = (pair.first()?.as_text()?, pair.get(1)?.as_text()?);
        ctx.set(name, value).ok()?;
    }
    Some(())
}

/// The moment of a date text, or `None` when the text has no date.
pub fn moment_of(text: &str, ctx: &Context, words: &WordTable) -> Option<Moment> {
    let parsed = parse_instant(text, ctx, words, &Options::default()).ok()?;
    Moment::from_parsed(&parsed).ok()
}

pub fn texts(moment: Option<&Moment>, patterns: &[Json], ctx: &Context, words: &WordTable) -> Json {
    Json::List(
        patterns
            .iter()
            .map(|p| match (moment, p.as_text()) {
                (Some(m), Some(pattern)) => Json::Text(render(pattern, m, ctx, words)),
                _ => Json::Null,
            })
            .collect(),
    )
}

fn render_date(request: &Json) -> Outcome {
    let Some(ctx) = request_context(request) else {
        return Outcome::NotImplemented;
    };
    let words = words_of(&ctx);
    let Some(patterns) = request.get("patterns").and_then(Json::as_list) else {
        return Outcome::NotImplemented;
    };
    let moment = request
        .get("date")
        .and_then(Json::as_text)
        .and_then(|text| moment_of(text, &ctx, &words));
    let list = texts(moment.as_ref(), patterns, &ctx, &words);
    Outcome::Value(Json::Object(vec![("list".to_owned(), list)]))
}

fn render_session(request: &Json) -> Outcome {
    let Some(mut ctx) = request_context(request) else {
        return Outcome::NotImplemented;
    };
    let mut words = words_of(&ctx);
    let Some(actions) = request.get("actions").and_then(Json::as_list) else {
        return Outcome::NotImplemented;
    };
    let mut moment: Option<Moment> = None;
    let mut answers = Vec::with_capacity(actions.len());
    for action in actions {
        let answer = match action.get("do").and_then(Json::as_text) {
            Some("parse") => {
                let text = action.get("date").and_then(Json::as_text).unwrap_or("");
                moment = moment_of(text, &ctx, &words);
                Json::Int(i64::from(moment.is_none()))
            }
            Some("settings") => {
                if apply_settings(&mut ctx, action.get("settings")).is_none() {
                    return Outcome::NotImplemented;
                }
                words = words_of(&ctx);
                Json::Null
            }
            Some("render") => {
                let patterns = action
                    .get("patterns")
                    .and_then(Json::as_list)
                    .unwrap_or(&[]);
                texts(moment.as_ref(), patterns, &ctx, &words)
            }
            _ => return Outcome::NotImplemented,
        };
        answers.push(answer);
    }
    Outcome::Value(Json::List(answers))
}

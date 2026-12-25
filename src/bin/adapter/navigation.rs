//! Operations of the family `navigation`: `nav.stored` and `nav.text`.

use super::parsing::context;
use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::navigation::{
    ClockTarget, Direction, Source, navigate, read_source, utc_seconds, weekday_from_text,
};
use ricemath_datelogic::parse_text::read_time_text;
use ricemath_datelogic::zone::period::fields_of;

/// The operations of this family.
pub const OPERATIONS: Operations = &[
    ("nav.stored", stored as Handler),
    ("nav.text", text as Handler),
];

fn compact(f: [i64; 6]) -> String {
    format!(
        "{:04}{:02}{:02}{:02}:{:02}:{:02}",
        f[0], f[1], f[2], f[3], f[4], f[5]
    )
}

fn direction(request: &Json) -> Option<Direction> {
    match request.get("direction").and_then(Json::as_text)? {
        "next" => Some(Direction::Next),
        "previous" => Some(Direction::Previous),
        _ => None,
    }
}

/// A clock field: `null` or a whole number.
fn field(value: &Json) -> Option<Option<i64>> {
    match value {
        Json::Null => Some(None),
        Json::Int(n) => Some(Some(*n)),
        _ => None,
    }
}

fn fields_of_list(items: &[Json]) -> Option<ClockTarget> {
    if items.len() > 3 {
        return None;
    }
    let mut clock = [None; 3];
    for (slot, item) in clock.iter_mut().zip(items) {
        *slot = field(item)?;
    }
    Some(clock)
}

fn mode_of(args: &[Json]) -> Option<i64> {
    match args.get(1)? {
        Json::Int(n) => Some(*n),
        _ => None,
    }
}

/// The result of reading the weekday argument: `Err` is a rejected request.
fn weekday_stored(value: Option<&Json>) -> Result<Option<i64>, ()> {
    match value {
        None | Some(Json::Null) => Ok(None),
        Some(Json::Int(n)) => Ok(Some(*n)),
        Some(Json::Text(t)) if !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit()) => {
            t.parse().map(Some).map_err(|_| ())
        }
        _ => Err(()),
    }
}

type Parsed = (Option<i64>, i64, Option<ClockTarget>);

fn stored_args(args: &[Json]) -> Result<Parsed, ()> {
    let weekday = weekday_stored(args.first())?;
    let mode = mode_of(args).ok_or(())?;
    let clock = match args.get(2) {
        None | Some(Json::Null) => None,
        Some(Json::List(items)) => {
            let has_weekday = weekday.is_some_and(|w| w != 0);
            if items.is_empty() || (!has_weekday && items.len() != 3) {
                return Err(());
            }
            Some(fields_of_list(items).ok_or(())?)
        }
        Some(_) => return Err(()),
    };
    Ok((weekday, mode, clock))
}

fn text_args(args: &[Json], words: &WordTable) -> Result<Parsed, ()> {
    let weekday = match args.first() {
        None | Some(Json::Null) => None,
        Some(Json::Int(n)) => Some(*n),
        Some(Json::Text(t)) => Some(weekday_from_text(t, words).ok_or(())?),
        _ => return Err(()),
    };
    let mode = mode_of(args).ok_or(())?;
    let rest = args.get(2..).unwrap_or(&[]);
    let clock = match rest {
        [] => None,
        [Json::List(items)] => Some(fields_of_list(items).ok_or(())?),
        [Json::Text(t)]
            if !t.is_empty() && t.len() <= 2 && t.bytes().all(|b| b.is_ascii_digit()) =>
        {
            Some([t.parse().ok(), None, None])
        }
        [Json::Text(t)] => {
            let [h, m, s] = read_time_text(t).map_err(|_| ())?;
            Some([Some(h), Some(m), Some(s)])
        }
        items => Some(fields_of_list(items).ok_or(())?),
    };
    Ok((weekday, mode, clock))
}

fn run(source: &Source, direction: Direction, parsed: Parsed) -> Option<[i64; 6]> {
    let (weekday, mode, clock) = parsed;
    navigate(source.fields, &source.zone, direction, weekday, mode, clock).ok()
}

fn text(request: &Json) -> Outcome {
    if request.get("profile").and_then(Json::as_text) != Some("text") {
        return Outcome::NotImplemented;
    }
    let words = WordTable::english();
    let Some(ctx) = context(None) else {
        return Outcome::NotImplemented;
    };
    let result = (|| {
        let direction = direction(request)?;
        let args = request.get("args").and_then(Json::as_list)?;
        let parsed = text_args(args, &words).ok()?;
        let source =
            read_source(request.get("text").and_then(Json::as_text)?, &ctx, &words).ok()?;
        run(&source, direction, parsed)
    })();
    Outcome::Value(Json::Object(vec![
        ("completed".to_owned(), Json::Int(1)),
        (
            "value".to_owned(),
            Json::Text(result.map(compact).unwrap_or_default()),
        ),
    ]))
}

fn empty_state() -> Json {
    Json::Object(vec![
        ("text".to_owned(), Json::Text(String::new())),
        ("local".to_owned(), Json::Text(String::new())),
        ("utc".to_owned(), Json::Text(String::new())),
        ("fields".to_owned(), Json::List(Vec::new())),
    ])
}

fn state_of(source: &Source) -> Json {
    let shown = compact(source.fields);
    let utc = utc_seconds(&source.zone, source.fields).map(|u| compact(fields_of(u)));
    Json::Object(vec![
        ("text".to_owned(), Json::Text(shown.clone())),
        ("local".to_owned(), Json::Text(shown)),
        ("utc".to_owned(), Json::Text(utc.unwrap_or_default())),
        (
            "fields".to_owned(),
            Json::List(source.fields.iter().map(|n| Json::Int(*n)).collect()),
        ),
    ])
}

fn stored(request: &Json) -> Outcome {
    let words = WordTable::english();
    let Some(ctx) = context(None) else {
        return Outcome::NotImplemented;
    };
    let Some(direction) = direction(request) else {
        return Outcome::NotImplemented;
    };
    let initial = request.get("initial");
    let mut start = initial
        .and_then(|i| i.get("text"))
        .and_then(Json::as_text)
        .and_then(|t| read_source(t, &ctx, &words).ok());
    if let Some(second) = initial
        .and_then(|i| i.get("then_parse"))
        .and_then(Json::as_text)
    {
        start = read_source(second, &ctx, &words).ok();
    }
    let args = request.get("args").and_then(Json::as_list).unwrap_or(&[]);
    let moved = start.as_ref().and_then(|source| {
        let parsed = stored_args(args).ok()?;
        run(source, direction, parsed).map(|fields| Source {
            fields,
            zone: source.zone.clone(),
        })
    });
    let mut members = Vec::new();
    match (&moved, &start) {
        (Some(source), _) => {
            members.push(("status".to_owned(), Json::Int(0)));
            members.push(("has_error".to_owned(), Json::Int(0)));
            members.push(("after".to_owned(), state_of(source)));
        }
        (None, kept) => {
            members.push(("status".to_owned(), Json::Int(1)));
            members.push(("has_error".to_owned(), Json::Int(1)));
            members.push(("after".to_owned(), empty_state()));
            members.push(("clear_return".to_owned(), Json::Null));
            members.push(("cleared_error".to_owned(), Json::Text(String::new())));
            members.push((
                "cleared".to_owned(),
                kept.as_ref().map_or_else(empty_state, state_of),
            ));
        }
    }
    Outcome::Value(Json::Object(members))
}

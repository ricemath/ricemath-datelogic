//! Operations of the family `languages`: `language.session` (`spec/PROTOCOL.md`, section 4.9).

use super::parsing::words_of;
use super::rendering::{moment_of, texts};
use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::interval::{Interval, ParseOptions, Schedule};
<<<<<<< HEAD
use ricemath_datelogic::language::{PhraseKind, WordTable};
=======
use ricemath_datelogic::language::WordTable;
>>>>>>> origin/dev-001
use ricemath_datelogic::parse_text::{Options, parse_instant};
use ricemath_datelogic::recurrence::{Env, Recurrence, shown};
use ricemath_datelogic::settings::{Context, RepeatRange};
use ricemath_datelogic::week::WeekRules;

/// The operations of this family.
pub const OPERATIONS: Operations = &[("language.session", session as Handler)];

fn text(value: &str) -> Json {
    Json::Text(value.to_owned())
}

fn object(members: Vec<(&str, Json)>) -> Json {
    Json::Object(
        members
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect(),
    )
}

fn rejected() -> Json {
    object(vec![("rejected", Json::Int(1))])
}

/// The shown form of parsed date fields.
fn shown_fields([y, m, d, h, mi, s]: [i64; 6]) -> String {
    format!("{y:04}-{m:02}-{d:02} {h:02}:{mi:02}:{s:02}")
}

<<<<<<< HEAD
/// The phrase in English words for the parsers, with the English table; `None` when the
/// language does not know a word of the phrase.
fn english_of(words: &WordTable, input: &str, kind: PhraseKind) -> Option<String> {
    words.translate(input, kind)
=======
/// The phrase as English words when the table is not the English one.
fn english_of(words: &WordTable, input: &str) -> String {
    if words == &WordTable::english() {
        input.to_owned()
    } else {
        words.to_english(input)
    }
>>>>>>> origin/dev-001
}

fn parse(context: &Context, input: &str) -> Json {
    let words = words_of(context);
<<<<<<< HEAD
    let Some(input) = english_of(&words, input, PhraseKind::Date) else {
        return object(vec![
            ("status", Json::Int(1)),
            ("value", text("")),
            ("error", text("parse/unrecognized")),
        ]);
    };
    let words = if words.extra.vocab.is_some() {
        WordTable::english()
    } else {
        words
    };
    match parse_instant(&input, context, &words, &Options::default()) {
=======
    let native = parse_instant(input, context, &words, &Options::default());
    let result = match native {
        Err(_) if words != WordTable::english() => parse_instant(
            &english_of(&words, input),
            context,
            &WordTable::english(),
            &Options::default(),
        ),
        other => other,
    };
    match result {
>>>>>>> origin/dev-001
        Ok(found) => object(vec![
            ("status", Json::Int(0)),
            ("value", text(&shown_fields(found.fields))),
            ("error", text("")),
        ]),
        Err(error) => object(vec![
            ("status", Json::Int(1)),
            ("value", text("")),
            ("error", text(error.code())),
        ]),
    }
}

/// A time of day on the date of the clock.
fn parse_time(context: &Context, input: &str) -> Json {
    let words = words_of(context);
<<<<<<< HEAD
    let Some(input) = english_of(&words, input, PhraseKind::Date) else {
        return rejected();
    };
    let words = if words.extra.vocab.is_some() {
        WordTable::english()
    } else {
        words
    };
    match parse_instant(&input, context, &words, &Options::default()) {
=======
    let english = english_of(&words, input);
    match parse_instant(
        &english,
        context,
        &WordTable::english(),
        &Options::default(),
    ) {
>>>>>>> origin/dev-001
        Ok(found) => object(vec![("value", text(&shown_fields(found.fields)))]),
        Err(_) => rejected(),
    }
}

<<<<<<< HEAD
fn duration(context: &Context, input: &str) -> Json {
    let Some(input) = english_of(&words_of(context), input, PhraseKind::Duration) else {
        return rejected();
    };
    match Interval::parse(&input, &ParseOptions::default(), &Schedule::standard_week()) {
=======
fn duration(words: &WordTable, input: &str) -> Json {
    match Interval::parse(
        &english_of(words, input),
        &ParseOptions::default(),
        &Schedule::standard_week(),
    ) {
>>>>>>> origin/dev-001
        Ok(value) => object(vec![("value", text(&value.field_text()))]),
        Err(_) => rejected(),
    }
}

/// The dates of a frequency phrase in the year 2040.
<<<<<<< HEAD
fn frequency(context: &Context, input: &str) -> Json {
    let Some(input) = english_of(&words_of(context), input, PhraseKind::Date) else {
        return rejected();
    };
=======
fn frequency(words: &WordTable, input: &str) -> Json {
    let input = english_of(words, input);
>>>>>>> origin/dev-001
    let input = input.as_str();
    let env = Env {
        rules: WeekRules::default(),
        now: [2040, 2, 28, 10, 20, 30],
        range: RepeatRange::None,
        zone: None,
        work_week: Env::MONDAY_TO_FRIDAY,
        tomorrow_first: true,
        holidays: None,
    };
    let mut recurrence = Recurrence::new();
    let listed = recurrence.set_frequency(input, &env).and_then(|()| {
        recurrence.dates(
            Some([2040, 1, 1, 0, 0, 0]),
            Some([2040, 12, 31, 23, 59, 59]),
            false,
            &env,
        )
    });
    match listed {
        Ok(dates) => object(vec![(
            "values",
            Json::List(dates.iter().map(|d| text(&shown(d))).collect()),
        )]),
        Err(_) => rejected(),
    }
}

fn format(context: &Context, arguments: &[Json]) -> Option<Json> {
    let words = words_of(context);
    let date = arguments.first()?.as_text()?;
    let moment = moment_of(date, context, &words);
    let list = texts(moment.as_ref(), &arguments[1..], context, &words);
    Some(object(vec![("texts", list)]))
}

fn act(context: &Context, action: &Json) -> Option<Json> {
    let items = action.as_list()?;
    let name = items.first()?.as_text()?;
    let argument = items.get(1).and_then(Json::as_text);
    Some(match name {
        "parse" => parse(context, argument?),
        "parse-time" => parse_time(context, argument?),
<<<<<<< HEAD
        "duration" => duration(context, argument?),
        "frequency" => frequency(context, argument?),
=======
        "duration" => duration(&words_of(context), argument?),
        "frequency" => frequency(&words_of(context), argument?),
>>>>>>> origin/dev-001
        "format" => format(context, &items[1..])?,
        "setting" => object(vec![("value", text(&context.get(argument?).ok()?))]),
        _ => return None,
    })
}

/// One session: the settings first, then the actions in order.
fn session(request: &Json) -> Outcome {
    let mut context = Context::new();
    let Some(settings) = request.get("settings").and_then(Json::as_list) else {
        return Outcome::NotImplemented;
    };
    for pair in settings {
        let Some([name, value]) = pair.as_list().and_then(|p| <&[Json; 2]>::try_from(p).ok())
        else {
            return Outcome::NotImplemented;
        };
        let (Some(name), Some(value)) = (name.as_text(), value.as_text()) else {
            return Outcome::NotImplemented;
        };
        if context.set(name, value).is_err() {
            return Outcome::NotImplemented;
        }
    }
    let Some(actions) = request.get("actions").and_then(Json::as_list) else {
        return Outcome::NotImplemented;
    };
    let mut results = Vec::with_capacity(actions.len());
    for action in actions {
        match act(&context, action) {
            Some(result) => results.push(result),
            None => return Outcome::NotImplemented,
        }
    }
    Outcome::Value(object(vec![("results", Json::List(results))]))
}

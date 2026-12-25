//! Operations of the family `recurrence`: the session (`spec/PROTOCOL.md`, section 4.2).
//! The actions `create`, `frequency`, `field`, `parse`, `read`, `nth`, `next`, `previous` and
//! `dates` have a handler. The others answer `not-implemented`.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::Error;
use ricemath_datelogic::business::Calendar;
use ricemath_datelogic::date_set::DateValue;
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::parse_text::{Options, parse_instant};
use ricemath_datelogic::recurrence::{Arg, Civil, Env, Field, Recurrence, shown};
use ricemath_datelogic::settings::{Context, RepeatRange};
use ricemath_datelogic::week::{WeekOneRule, WeekRules};
use std::collections::HashMap;
use std::rc::Rc;

/// The operations of this family.
pub const OPERATIONS: Operations = &[("recurrence.session", session as Handler)];

fn text(value: &str) -> Json {
    Json::Text(value.to_owned())
}

fn member(name: &str, value: Json) -> (String, Json) {
    (name.to_owned(), value)
}

fn date_json(date: Option<Civil>) -> Json {
    date.map_or(Json::Null, |d| text(&shown(&d)))
}

fn code(error: Option<Error>) -> Json {
    text(error.map_or("", Error::code))
}

/// The settings of a session: the environment of the recurrences and the date reader.
struct Settings {
    env: Env,
    context: Context,
    limit: u32,
}

fn weekday_number(name: &str) -> Option<i64> {
    WordTable::english().weekday_of(&name.to_lowercase())
}

fn read_now(value: &str) -> Option<Civil> {
    let (date, clock) = value.split_once(' ')?;
    let d: Vec<i64> = date
        .split('-')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    let c: Vec<i64> = clock
        .split(':')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    (d.len() == 3 && c.len() == 3).then(|| [d[0], d[1], d[2], c[0], c[1], c[2]])
}

/// Reads a work week such as `Monday-Friday`.
fn read_work_week(value: &str) -> Option<[bool; 7]> {
    let (from, to) = value.split_once('-')?;
    let (from, to) = (weekday_number(from.trim())?, weekday_number(to.trim())?);
    let mut week = [false; 7];
    let mut day = from;
    for _ in 0..7 {
        *week.get_mut(usize::try_from(day - 1).ok()?)? = true;
        if day == to {
            break;
        }
        day = day % 7 + 1;
    }
    Some(week)
}

/// The holiday definitions of the request: a list of [definition, name].
fn holiday_pairs(request: &Json) -> Vec<(String, String)> {
    let rows = request
        .get("holidays")
        .and_then(Json::as_list)
        .unwrap_or(&[]);
    rows.iter()
        .filter_map(|row| match row.as_list()? {
            [definition, label] => Some((
                definition.as_text()?.to_owned(),
                label.as_text()?.to_owned(),
            )),
            _ => None,
        })
        .collect()
}

fn settings(request: &Json) -> Option<Settings> {
    let mut settings = settings_of(request.get("config"))?;
    let pairs = holiday_pairs(request);
    if !pairs.is_empty() {
        let calendar = Calendar::new(
            &pairs,
            &settings.context,
            &WordTable::english(),
            settings.env.clone(),
        );
        settings.env.holidays = Some(Rc::new(calendar));
    }
    Some(settings)
}

fn settings_of(config: Option<&Json>) -> Option<Settings> {
    let mut env = Env {
        rules: WeekRules::default(),
        now: [2040, 2, 28, 10, 20, 30],
        range: RepeatRange::None,
        zone: None,
        work_week: Env::MONDAY_TO_FRIDAY,
        tomorrow_first: true,
        holidays: None,
    };
    let mut context = Context::fixed();
    let mut limit = 100;
    if let Some(Json::Object(members)) = config {
        for (name, value) in members {
            let value = value.as_text()?;
            match name.as_str() {
                "now" => env.now = read_now(value)?,
                "first weekday" => {
                    env.rules =
                        WeekRules::new(weekday_number(value)?, WeekOneRule::January(4)).ok()?;
                }
                "date order" => {
                    context
                        .set(
                            "numericdateorder",
                            if value == "month-day" { "US" } else { "other" },
                        )
                        .ok()?;
                }
                "recurrence range" => {
                    env.range = match value {
                        "none" => RepeatRange::None,
                        "year" => RepeatRange::Year,
                        "month" => RepeatRange::Month,
                        "week" => RepeatRange::Week,
                        "day" => RepeatRange::Day,
                        "all" => RepeatRange::All,
                        _ => return None,
                    };
                }
                "zone" => env.zone = Some(value.to_owned()),
                "work week" => env.work_week = read_work_week(value)?,
                "tomorrow first" => env.tomorrow_first = value == "yes",
                "maximum attempts" => limit = value.parse().ok()?,
                _ => {}
            }
        }
    }
    Some(Settings {
        env,
        context,
        limit,
    })
}

/// Reads a date text with the settings of the session.
fn read_date(settings: &Settings, value: &str) -> Result<Civil, Error> {
    let words = WordTable::english();
    let parsed = parse_instant(value, &settings.context, &words, &Options::default())?;
    let date = DateValue::from_parsed(&parsed)?;
    Ok(date.fields())
}

/// One separate argument of `parse`: null, 0 and an empty text are skipped; a text that starts
/// with `date:` is a date value.
fn parse_arg(settings: &Settings, arg: &Json) -> Arg {
    match arg {
        Json::Int(0) | Json::Null => Arg::Skipped,
        Json::Int(n) => Arg::Text(n.to_string()),
        Json::Text(t) if t.is_empty() => Arg::Skipped,
        Json::Text(t) => match t.strip_prefix("date:") {
            Some(date) => Arg::Date(read_date(settings, date)),
            None => Arg::Text(t.clone()),
        },
        _ => Arg::Skipped,
    }
}

fn state_record(recurrence: &Recurrence, status: Option<i64>) -> Json {
    let mut members = vec![
        member("recurrence", Json::Bool(true)),
        member("error", code(recurrence.error())),
        member("frequency", text(&recurrence.frequency_text())),
        member("modifiers", text(&recurrence.modifier_text())),
        member("start", date_json(recurrence.field(Field::Lower))),
        member("end", date_json(recurrence.field(Field::Upper))),
        member("anchor", date_json(recurrence.field(Field::Anchor))),
        member("effective", date_json(recurrence.effective_anchor())),
    ];
    if let Some(status) = status {
        members.push(member("status", Json::Int(status)));
    }
    Json::Object(members)
}

fn event_record(recurrence: &Recurrence, result: Result<Option<Civil>, Error>) -> Json {
    let (event, lookup) = match result {
        Ok(event) => (event, None),
        Err(error) => (None, Some(error)),
    };
    Json::Object(vec![
        member("event", date_json(event)),
        member("lookup", code(lookup)),
        member("error", code(recurrence.error())),
    ])
}

fn rejected() -> Json {
    Json::Object(vec![member("rejected", Json::Bool(true))])
}

fn field_of(name: &str) -> Option<Field> {
    match name {
        "anchor" => Some(Field::Anchor),
        "lower bound" => Some(Field::Lower),
        "upper bound" => Some(Field::Upper),
        _ => None,
    }
}

/// The one-call function of the profile `text`.
fn function(settings: &Settings, action: &Json) -> Option<Json> {
    let env = &settings.env;
    let reader = |value: &str| read_date(settings, value);
    Some({
            if action.get("profile").and_then(Json::as_text) != Some("text") {
                return None;
            }
            let args: Vec<&str> = action
                .get("args")
                .and_then(Json::as_list)?
                .iter()
                .map(Json::as_text)
                .collect::<Option<_>>()?;
            let list = matches!(action.get("list"), Some(Json::Bool(true)));
            let made = Recurrence::from_function_arguments(&args, env, &reader);
            if list {
                let events = made.and_then(|mut r| r.dates(None, None, false, env));
                let items = match events {
                    Ok(events) => events.iter().map(|e| text(&shown(e))).collect(),
                    Err(_) => vec![text("")],
                };
                Json::Object(vec![member("events", Json::List(items))])
            } else {
                let described = made.map(|r| r.describe()).unwrap_or_default();
                Json::Object(vec![member("value", text(&described))])
            }
        })
}

fn act(
    settings: &Settings,
    values: &mut HashMap<String, Recurrence>,
    action: &Json,
) -> Option<Json> {
    let kind = action.get("do").and_then(Json::as_text)?;
    if kind == "function" {
        return function(settings, action);
    }
    let name = action.get("name").and_then(Json::as_text)?.to_owned();
    let env = &settings.env;
    let reader = |value: &str| read_date(settings, value);
    if kind == "create" {
        let mut recurrence = Recurrence::new();
        if let Some(args) = action.get("args") {
            let [Json::Text(first)] = args.as_list()? else {
                return None;
            };
            let _ = recurrence.parse_serialized(first, env, &reader);
        }
        let record = state_record(&recurrence, None);
        values.insert(name, recurrence);
        return Some(record);
    }
    if kind == "derive" {
        let source = read_date(settings, action.get("date").and_then(Json::as_text)?);
        let mut recurrence = Recurrence::new();
        let _ = recurrence.parse_serialized(action.get("text").and_then(Json::as_text)?, env, &reader);
        let mut record = state_record(&recurrence, None);
        if let Json::Object(members) = &mut record {
            members.push(member("source", date_json(source.ok())));
        }
        values.insert(name, recurrence);
        return Some(record);
    }
    let recurrence = values.entry(name).or_default();
    let argument = |key: &str| action.get(key).and_then(Json::as_text);
    Some(match kind {
        "frequency" => {
            let status = recurrence.set_frequency(argument("text")?, env);
            state_record(recurrence, Some(i64::from(status.is_err())))
        }
        "parse" => {
            let args = action.get("args").and_then(Json::as_list).unwrap_or(&[]);
            let status = if args.is_empty() {
                recurrence.parse_serialized(argument("text")?, env, &reader)
            } else {
                let args: Vec<Arg> = args.iter().map(|a| parse_arg(settings, a)).collect();
                recurrence.parse_arguments(argument("text")?, &args, env, &reader)
            };
            state_record(recurrence, Some(i64::from(status.is_err())))
        }
        "field" => {
            let field = field_of(argument("field")?)?;
            let value = match action.get("shape").and_then(Json::as_text) {
                Some("unusable value") => Err(Error::ParseUnrecognized),
                _ => read_date(settings, argument("value").unwrap_or("")),
            };
            let status = if matches!(action.get("unmodified"), Some(Json::Int(1))) {
                recurrence.set_limit_before_modifiers(field, value)
            } else {
                recurrence.set_field(field, value)
            };
            state_record(recurrence, Some(i64::from(status.is_err())))
        }
        "read" => state_record(recurrence, None),
        "modifiers" => {
            let values: Vec<String> = action
                .get("values")
                .and_then(Json::as_list)?
                .iter()
                .map(|v| v.as_text().map(str::to_owned))
                .collect::<Option<_>>()?;
            let status = recurrence.set_modifiers(&values);
            state_record(recurrence, Some(i64::from(status.is_err())))
        }
        "nth" => {
            let index = match action.get("index") {
                Some(Json::Int(n)) => *n,
                _ => return None,
            };
            match recurrence.nth(index, env) {
                Err(Error::DatesSearchLimit) if recurrence.error().is_none() => rejected(),
                result => event_record(recurrence, result),
            }
        }
        "next" | "previous" => match recurrence.step(kind == "next", env) {
            Err(Error::DatesSearchLimit) => rejected(),
            result => event_record(recurrence, result),
        },
        "dates" => {
            let args = action.get("args").and_then(Json::as_list).unwrap_or(&[]);
            if args.len() > 3 {
                return None;
            }
            let before_modifiers = matches!(args.get(2), Some(Json::Int(1)));
            let shape = action.get("shape").and_then(Json::as_text);
            let mut limits = [None, None];
            for (slot, arg) in limits.iter_mut().zip(args) {
                if let Some(value) = arg.as_text() {
                    let date = if shape == Some("unusable value") {
                        Err(Error::ParseUnrecognized)
                    } else {
                        read_date(settings, value)
                    };
                    match date {
                        Ok(d) => *slot = Some(d),
                        Err(_) => {
                            let events = Json::List(Vec::new());
                            return Some(Json::Object(vec![
                                member("events", events),
                                member("error", text(Error::DatesOutOfRange.code())),
                            ]));
                        }
                    }
                }
            }
            let events = recurrence
                .dates(limits[0], limits[1], before_modifiers, env)
                .unwrap_or_default();
            Json::Object(vec![
                member(
                    "events",
                    Json::List(events.iter().map(|e| text(&shown(e))).collect()),
                ),
                member("error", code(recurrence.error())),
            ])
        }
        _ => return None,
    })
}

/// One session.
fn session(request: &Json) -> Outcome {
    let Some(settings) = settings(request) else {
        return Outcome::NotImplemented;
    };
    let Some(actions) = request.get("actions").and_then(Json::as_list) else {
        return Outcome::NotImplemented;
    };
    let _ = settings.limit;
    let mut values = HashMap::new();
    let mut records = Vec::with_capacity(actions.len());
    for action in actions {
        match act(&settings, &mut values, action) {
            Some(record) => records.push(record),
            None => return Outcome::NotImplemented,
        }
    }
    Outcome::Value(Json::List(records))
}

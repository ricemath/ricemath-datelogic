//! The actions of `config.session`: every action reads the settings of one configuration.

use super::configuration::{parse_shown, words_of};
use crate::json::Json;
use ricemath_datelogic::business::Calendar;
use ricemath_datelogic::calendar;
use ricemath_datelogic::config::{Config, FileError, Report, Value};
use ricemath_datelogic::date_set::DateValue;
use ricemath_datelogic::events::EventSet;
use ricemath_datelogic::format::{Moment, render};
use ricemath_datelogic::parse_text::{Options, parse_instant};
use ricemath_datelogic::recurrence::{Env, Recurrence, shown};
use ricemath_datelogic::serialized::date_text;
use ricemath_datelogic::settings::{Clock, RepeatRange, SerializedForm};
use ricemath_datelogic::week::{WeekOneRule, WeekRules};

type Files<'a> = &'a dyn Fn(&str) -> Result<String, FileError>;

fn text(value: &str) -> Json {
    Json::Text(value.to_owned())
}

fn object(members: Vec<(&str, Json)>) -> Json {
    Json::Object(
        members
            .into_iter()
            .map(|(n, v)| (n.to_owned(), v))
            .collect(),
    )
}

fn rejected() -> Json {
    object(vec![("rejected", Json::Bool(true))])
}

/// The fields of a date text in the configuration.
fn read(config: &Config, value: &str) -> Option<[i64; 6]> {
    let words = words_of(config);
    let parsed = parse_instant(value, config.context(), &words, &Options::default()).ok()?;
    Some(DateValue::from_parsed(&parsed).ok()?.fields())
}

pub fn env_of(config: &Config) -> Env {
    let ctx = config.context();
    let rule = WeekOneRule::parse(&config.get_text("weekonerule").unwrap_or_default())
        .unwrap_or(WeekOneRule::January(4));
    let rules = WeekRules::new(i64::from(ctx.first_weekday()), rule).unwrap_or_default();
    let now = match ctx.clock() {
        Clock::Fixed(c) | Clock::Running(c) => c.fields.map(i64::from),
        _ => [2040, 2, 28, 10, 20, 30],
    };
    let range = match config.get_text("repeatrange").unwrap_or_default().as_str() {
        "year" => RepeatRange::Year,
        "month" => RepeatRange::Month,
        "week" => RepeatRange::Week,
        "day" => RepeatRange::Day,
        "all" => RepeatRange::All,
        _ => RepeatRange::None,
    };
    let (first, last) = ctx.business_week();
    let mut work_week = [false; 7];
    for day in first..=last {
        work_week[usize::from(day) - 1] = true;
    }
    Env {
        rules,
        now,
        range,
        zone: ctx.zone().map(str::to_owned),
        work_week,
        tomorrow_first: ctx.nearest_prefers_later(),
        holidays: None,
        search_limit: 100,
    }
}

fn calendar_of(config: &Config) -> Calendar {
    Calendar::new(
        config.context().holidays(),
        config.context(),
        &words_of(config),
        env_of(config),
    )
}

fn names(list: Vec<String>) -> Json {
    object(vec![(
        "names",
        Json::List(list.iter().map(|n| text(n)).collect()),
    )])
}

fn typed(value: Value) -> Json {
    match value {
        Value::Text(t) => Json::Text(t),
        Value::Number(n) => Json::Int(n),
    }
}

/// One action; `None` when the action is not known.
pub fn act(config: &mut Config, items: &[Json], files: Files<'_>) -> Option<Json> {
    let kind = items.first()?.as_text()?;
    let arg = |i: usize| items.get(i).and_then(Json::as_text);
    Some(match kind {
        "set" => {
            let mut report = Report::default();
            config.set(arg(1)?, arg(2)?, files, &mut report);
            object(vec![
                (
                    "diagnostics",
                    Json::List(report.diagnostics.iter().map(|d| text(d)).collect()),
                ),
                ("rejected", Json::Bool(report.invalid_line.is_some())),
            ])
        }
        "get" => {
            let values = items[1..]
                .iter()
                .filter_map(Json::as_text)
                .map(|n| typed(config.get_typed(n).unwrap_or(Value::Text(String::new()))))
                .collect();
            object(vec![
                ("values", Json::List(values)),
                ("diagnostics", Json::List(Vec::new())),
            ])
        }
        "names" => Json::List(Config::names().iter().map(|n| text(n)).collect()),
        "parse" => match parse_shown(config, arg(1)?) {
            Ok(value) => object(vec![("value", Json::Text(value))]),
            Err(_) => rejected(),
        },
        "format" => {
            let words = words_of(config);
            let parsed = parse_instant(arg(1)?, config.context(), &words, &Options::default());
            let moment = parsed.ok().and_then(|p| Moment::from_parsed(&p).ok());
            let out = moment.map_or(String::new(), |m| {
                render(arg(2).unwrap_or(""), &m, config.context(), &words)
            });
            object(vec![("text", Json::Text(out))])
        }
        "value" => {
            let form = match config.get_text("serializedform").as_deref() {
                Ok("1") => SerializedForm::Digits,
                Ok("2") => SerializedForm::Dashed,
                _ => SerializedForm::Compact,
            };
            let out = read(config, arg(1)?).map_or(String::new(), |f| date_text(f, form));
            object(vec![("text", Json::Text(out))])
        }
        "week" => {
            let [y, m, d, ..] = read(config, arg(1)?)?;
            let env = env_of(config);
            let number = env.rules.week_pair(y, m, d).ok()?.1;
            object(vec![("number", Json::Int(number))])
        }
        "is-business-day" => {
            let fields = read(config, arg(1)?)?;
            let check = matches!(items.get(2), Some(Json::Int(1) | Json::Bool(true)));
            let yes = calendar_of(config)
                .is_working_moment(fields, check)
                .unwrap_or(false);
            object(vec![("answer", Json::Int(i64::from(yes)))])
        }
        "next-business-day" => {
            let fields = read(config, arg(1)?)?;
            let offset = match items.get(2) {
                Some(Json::Int(n)) => u32::try_from(*n).ok()?,
                _ => return None,
            };
            let found = calendar_of(config).next(fields, offset, false).ok()?;
            object(vec![("value", Json::Text(shown(&found)))])
        }
        "nearest-business-day" => {
            let fields = read(config, arg(1)?)?;
            let later = config.context().nearest_prefers_later();
            let found = calendar_of(config).nearest(fields, Some(later)).ok()?;
            object(vec![("value", Json::Text(shown(&found)))])
        }
        "holiday" => {
            let [y, m, d, ..] = read(config, arg(1)?)?;
            names(calendar_of(config).labels_on([y, m, d]))
        }
        "events" => {
            let f = read(config, arg(1)?)?;
            let at = calendar::epoch_seconds(f[0], f[1], f[2], f[3], f[4], f[5]).ok()?;
            let set = EventSet::new(
                config.context().events(),
                config.context(),
                &words_of(config),
                env_of(config),
            );
            let found = set.at_instant(at).unwrap_or_default();
            names(found.into_iter().map(|e| e.name).collect())
        }
        "recurrence" => {
            let env = env_of(config);
            let reader = |value: &str| {
                read(config, value).ok_or(ricemath_datelogic::Error::ParseUnrecognized)
            };
            let args: Vec<&str> = vec![arg(1)?, arg(3).unwrap_or(""), arg(4).unwrap_or("")];
            let listed = Recurrence::from_function_arguments(&args, &env, &reader)
                .and_then(|mut r| r.dates(None, None, false, &env));
            match listed {
                Ok(dates) => object(vec![
                    (
                        "values",
                        Json::List(dates.iter().map(|d| text(&shown(d))).collect()),
                    ),
                    ("error", Json::Int(0)),
                ]),
                Err(ricemath_datelogic::Error::DatesOutOfRange) => object(vec![
                    ("values", Json::List(Vec::new())),
                    ("error", Json::Int(0)),
                ]),
                Err(_) => object(vec![
                    ("values", Json::List(Vec::new())),
                    ("error", Json::Int(1)),
                ]),
            }
        }
        _ => return None,
    })
}

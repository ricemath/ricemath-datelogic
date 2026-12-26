//! Operation `edge.session` of the families `edge-*`: a session of actions on named values.
//! The adapter only translates JSON; the logic is in the library.

use super::configuration::words_of;
use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::Error;
use ricemath_datelogic::arithmetic::{CalcMode, difference, wall_of};
use ricemath_datelogic::business::Calendar;
use ricemath_datelogic::config::{Config, Report};
use ricemath_datelogic::date_set::{Current, DateValue, SetArg, replace};
use ricemath_datelogic::edge_calendar as edge;
use ricemath_datelogic::interval::{Interval, Schedule};
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::navigation::{ClockTarget, Direction, navigate};
use ricemath_datelogic::parse_text::{Options, parse_instant};
use ricemath_datelogic::recurrence::{Civil, Env, Field, Recurrence, shown as civil_shown};
use ricemath_datelogic::settings::Context;
use ricemath_datelogic::settings::RepeatRange;
use ricemath_datelogic::value::Instant;
use ricemath_datelogic::week::{WeekOneRule, WeekRules};
use ricemath_datelogic::zone::context::ZoneContext;
use ricemath_datelogic::zone::convert::{Failure, convert_zones};
use ricemath_datelogic::zone::names::Arg;
use ricemath_datelogic::zone::period::{self, period_at_utc};
use std::collections::HashMap;
use std::rc::Rc;

#[path = "edge_business.rs"]
mod edge_business;

/// The operations of the edge families.
pub const OPERATIONS: Operations = &[("edge.session", session as Handler)];

fn value(v: Json) -> Json {
    Json::Object(vec![("value".to_owned(), v)])
}

fn text(t: &str) -> Json {
    Json::Text(t.to_owned())
}

fn rejected(reason: &str) -> Json {
    Json::Object(vec![("rejected".to_owned(), text(reason))])
}

fn config_name(name: &str) -> Option<&'static str> {
    Some(match name {
        "first weekday" => "firstweekday",
        "week-one rule" => "weekonerule",
        "clock" => "fixedclock",
        "omitted time" => "omittedtime",
        "number order" => "numericdateorder",
        "recurrence range" => "repeatrange",
        "maximum attempts" => "repeatsearchlimit",
        "prefer later day" => "nearestpreferslater",
        "all-day work" => "businessdayallhours",
        _ => return None,
    })
}

fn config_value(name: &str, v: &str) -> String {
    match (name, v) {
        ("number order", "month-day") => "US".to_owned(),
        ("number order", _) => "other".to_owned(),
        ("first weekday", _) => {
            edge::weekday_number(v).map_or_else(|_| v.to_owned(), |n| n.to_string())
        }
        ("prefer later day" | "all-day work", "yes") => "1".to_owned(),
        ("prefer later day" | "all-day work", "no") => "0".to_owned(),
        _ => v.to_owned(),
    }
}

fn apply_setting(config: &mut Config, name: &str, v: &str) -> bool {
    let no_files = |_: &str| Err(ricemath_datelogic::config::FileError::Missing);
    let mut report = Report::default();
    if name == "work week" {
        let Some((a, b)) = v.split_once('-') else {
            return false;
        };
        let number =
            |w: &str| edge::weekday_number(w).map_or_else(|_| w.to_owned(), |n| n.to_string());
        config.set("businessweekstart", &number(a), &no_files, &mut report);
        config.set("businessweekend", &number(b), &no_files, &mut report);
    } else if name == "work hours" {
        let Some((a, b)) = v.split_once('-') else {
            return false;
        };
        config.set("businessdaystart", a, &no_files, &mut report);
        config.set("businessdayend", b, &no_files, &mut report);
    } else if name == "forget holidays" {
        config.set("clearholidays", "1", &no_files, &mut report);
    } else if name == "forget events" {
        config.set("clearevents", "1", &no_files, &mut report);
    } else if let Some(setting) = config_name(name) {
        config.set(setting, &config_value(name, v), &no_files, &mut report);
        // A clock with a zone name also selects the local zone of the session.
        if name == "clock" {
            if let Some(zone) = v.split_whitespace().nth(2) {
                config.set("tz", zone, &no_files, &mut report);
            }
        }
    } else {
        return false;
    }
    report.invalid_line.is_none()
}

fn rules_of(config: &Config) -> WeekRules {
    let rule = WeekOneRule::parse(&config.get_text("weekonerule").unwrap_or_default())
        .unwrap_or(WeekOneRule::January(4));
    WeekRules::new(i64::from(config.context().first_weekday()), rule).unwrap_or_default()
}

fn shown_value(v: &DateValue) -> String {
    edge::shown(v.fields(), true)
}

fn int(json: Option<&Json>) -> Result<i64, Error> {
    match json {
        Some(Json::Int(n)) => Ok(*n),
        _ => Err(Error::SetInvalidArguments),
    }
}

fn str_of<'a>(action: &'a Json, name: &str) -> Result<&'a str, Error> {
    action
        .get(name)
        .and_then(Json::as_text)
        .ok_or(Error::SetInvalidArguments)
}

fn code(error: Error) -> Json {
    rejected(error.code())
}

fn set_arg(json: &Json) -> SetArg {
    match json {
        Json::Int(n) => SetArg::Number(*n),
        Json::Text(t) => SetArg::Text(t.clone()),
        Json::List(l) => SetArg::List(l.iter().map(set_arg).collect()),
        _ => SetArg::Absent,
    }
}

fn clock_target(list: &[Json]) -> Result<ClockTarget, Error> {
    if list.len() > 3 {
        return Err(Error::SetInvalidArguments);
    }
    let mut target = [None; 3];
    for (slot, item) in target.iter_mut().zip(list) {
        *slot = match item {
            Json::Null => None,
            Json::Int(n) => Some(*n),
            _ => return Err(Error::SetInvalidArguments),
        };
    }
    Ok(target)
}

struct State {
    config: Config,
    values: HashMap<String, Option<DateValue>>,
    intervals: HashMap<String, Result<ricemath_datelogic::interval::Interval, Error>>,
    recurrences: HashMap<String, Recurrence>,
    holidays: Vec<(String, String)>,
    /// The setting `prefer later day`; a tie between two workdays goes to the earlier day
    /// until a session asks for the later one.
    prefer_later: bool,
}

impl State {
    fn zone(&self) -> String {
        self.config.context().zone().unwrap_or("Etc/UTC").to_owned()
    }

    fn named(&self, action: &Json) -> Result<&DateValue, Error> {
        let name = str_of(action, "name")?;
        self.values
            .get(name)
            .and_then(Option::as_ref)
            .ok_or(Error::ValueNoValue)
    }

    fn store(&mut self, action: &Json, made: Result<Option<DateValue>, Error>) -> Json {
        let Ok(name) = str_of(action, "name") else {
            return rejected("name");
        };
        match made {
            Ok(Some(v)) => {
                let shown = shown_value(&v);
                self.values.insert(name.to_owned(), Some(v));
                value(Json::Text(shown))
            }
            Ok(None) => {
                self.values.insert(name.to_owned(), None);
                rejected("no value")
            }
            Err(e) => {
                self.values.insert(name.to_owned(), None);
                code(e)
            }
        }
    }

    fn read(&mut self, action: &Json) -> Json {
        let made = (|| {
            let words = words_of(&self.config);
            let parsed = parse_instant(
                str_of(action, "text")?,
                self.config.context(),
                &words,
                &Options::default(),
            )?;
            DateValue::from_parsed(&parsed).map(Some)
        })();
        self.store(action, made)
    }

    fn update(&mut self, action: &Json) -> Json {
        let made = (|| {
            let selector = match str_of(action, "field")? {
                "minute" => "mn",
                "zone and date" => "zdate",
                "year" => "y",
                "month" => "m",
                "day" => "d",
                "hour" => "h",
                "second" => "s",
                other => other,
            }
            .to_owned();
            let mut args: Vec<SetArg> = action
                .get("values")
                .and_then(Json::as_list)
                .ok_or(Error::SetInvalidArguments)?
                .iter()
                .map(set_arg)
                .collect();
            match action.get("daylight").and_then(Json::as_text) {
                Some("yes") => args.push(SetArg::Number(1)),
                Some("no") => args.push(SetArg::Number(0)),
                _ => {}
            }
            let name = str_of(action, "name")?;
            let current = match self.values.get(name) {
                Some(Some(v)) => Current::Valid(v),
                _ => Current::Failed(Error::ValueNoValue),
            };
            replace(current, Some(&selector), &args, &self.zone())
        })();
        self.store(action, made)
    }

    fn seek(&mut self, action: &Json) -> Json {
        let made = (|| {
            let start = self.named(action)?.clone();
            let direction = match str_of(action, "direction")? {
                "forward" => Direction::Next,
                "back" => Direction::Previous,
                _ => return Err(Error::SetInvalidArguments),
            };
            let mode = match str_of(action, "rule")? {
                "strict" => 0,
                "inclusive" => 1,
                "by time" => 2,
                _ => return Err(Error::SetInvalidArguments),
            };
            let weekday = match action.get("weekday").and_then(Json::as_text) {
                Some(w) => Some(edge::weekday_number(w)?),
                None => None,
            };
            let clock = match action.get("time") {
                Some(Json::List(l)) => Some(clock_target(l)?),
                _ => None,
            };
            let found = navigate(
                start.fields(),
                start.zone(),
                direction,
                weekday,
                mode,
                clock,
            )?;
            DateValue::from_civil(start.zone(), found, true).map(Some)
        })();
        self.store(action, made)
    }

    fn change_zone(&mut self, action: &Json) -> Json {
        let made = (|| {
            let zone = str_of(action, "zone")?;
            self.named(action)?.in_zone(zone).map(Some)
        })();
        self.store(action, made)
    }

    fn read_epoch(&mut self, action: &Json) -> Json {
        let made = (|| {
            let seconds = int(action.get("seconds"))?;
            DateValue::from_utc(&self.zone(), seconds).map(Some)
        })();
        self.store(action, made)
    }

    fn difference(&self, action: &Json) -> Result<Json, Error> {
        let first = self.named(action)?;
        let other = str_of(action, "other")?;
        let second = self
            .values
            .get(other)
            .and_then(Option::as_ref)
            .ok_or(Error::ValueNoValue)?;
        let mode =
            CalcMode::from_name(str_of(action, "mode")?).ok_or(Error::CalculateUnusableOperand)?;
        let (a, b) = match str_of(action, "how")? {
            "inverse" => (second, first),
            _ => (first, second),
        };
        let instant = |v: &DateValue| Instant::from_epoch_seconds(v.epoch_seconds());
        let (mut from, mut to) = (instant(a)?, instant(b)?);
        if mode != CalcMode::Exact {
            // Both ends are read on the clock of the first zone; two readings of one repeated
            // hour then have no difference on that clock.
            from = wall_of(a.zone(), from)?;
            to = wall_of(a.zone(), to)?;
        }
        let schedule = Schedule::standard_week();
        let found = difference(from, to, mode, &schedule, 0)?;
        let mut fields = found.fields();
        if str_of(action, "how")? == "subtract" {
            for f in &mut fields {
                *f = -*f;
            }
        }
        Ok(value(text(
            &Interval::new(fields, found.mode(), found.kind())?.field_text(),
        )))
    }

    fn show(&self, action: &Json) -> Result<Json, Error> {
        let v = self.named(action)?;
        let fields = match str_of(action, "as")? {
            "universal" => v.utc_fields(),
            "local" => v.fields_in(&self.zone())?,
            _ => v.fields(),
        };
        Ok(value(text(&edge::shown(fields, true))))
    }

    fn describe(&self, action: &Json) -> Result<Json, Error> {
        let v = self.named(action)?;
        let period = period_at_utc(v.zone(), v.epoch_seconds())?.ok_or(Error::SetInvalidDate)?;
        let offset = period.utoff;
        let sign = if offset < 0 { '-' } else { '+' };
        let a = offset.unsigned_abs();
        let zone = if a % 60 == 0 {
            format!("{sign}{:02}{:02}", a / 3600, a % 3600 / 60)
        } else {
            format!("{sign}{:02}{:02}{:02}", a / 3600, a % 3600 / 60, a % 60)
        };
        Ok(value(Json::Text(format!(
            "{} {} {zone}",
            shown_value(v),
            period.abbreviation
        ))))
    }

    /// The environment that the recurrences of the session read.
    fn env(&self) -> Env {
        let context = self.config.context();
        let now = self
            .config
            .get_text("fixedclock")
            .ok()
            .and_then(|t| read_now(&t))
            .unwrap_or([2040, 2, 28, 10, 20, 30]);
        let (first, last) = context.business_week();
        let mut work_week = [false; 7];
        let mut day = i64::from(first.clamp(1, 7));
        for _ in 0..7 {
            work_week[(day - 1) as usize] = true;
            if day == i64::from(last) {
                break;
            }
            day = day % 7 + 1;
        }
        let range = match self.config.get_text("repeatrange").as_deref() {
            Ok("year") => RepeatRange::Year,
            Ok("month") => RepeatRange::Month,
            Ok("week") => RepeatRange::Week,
            Ok("day") => RepeatRange::Day,
            Ok("all") => RepeatRange::All,
            _ => RepeatRange::None,
        };
        let mut env = Env {
            rules: rules_of(&self.config),
            now,
            range,
            zone: Some(self.zone()),
            work_week,
            tomorrow_first: self.prefer_later,
            holidays: None,
            search_limit: self.config.search_limit(),
        };
        if !self.holidays.is_empty() {
            let calendar =
                Calendar::new(&self.holidays, context, &WordTable::english(), env.clone());
            env.holidays = Some(Rc::new(calendar));
        }
        env
    }

    fn read_civil(&self, text: &str) -> Result<Civil, Error> {
        let words = words_of(&self.config);
        let parsed = parse_instant(text, self.config.context(), &words, &Options::default())?;
        Ok(DateValue::from_parsed(&parsed)?.fields())
    }

    fn recurrence_action(&mut self, what: &str, action: &Json) -> Json {
        let env = self.env();
        let name = str_of(action, "name").unwrap_or("recurrence").to_owned();
        let optional = |key: &str| action.get(key).and_then(Json::as_text);
        let early = matches!(action.get("early"), Some(Json::Int(1)));
        let mut recurrence = self.recurrences.remove(&name).unwrap_or_default();
        let reader = |t: &str| self.read_civil(t);
        let answer = (|| -> Result<Json, Error> {
            match what {
                "recurrence" => {
                    recurrence = Recurrence::new();
                    let rule = str_of(action, "rule")?;
                    // A refusal is kept in the recurrence and shows when it is used.
                    // The rules of a session are in the numeric form; a phrase is refused.
                    let refusal = if rule.contains(':') || rule.starts_with('*') {
                        recurrence.set_frequency(rule, &env).err()
                    } else {
                        let _ = recurrence.set_frequency("", &env);
                        Some(Error::ParseInvalidFrequency)
                    };
                    if let Some(adjust) = optional("adjust") {
                        let _ = recurrence.set_modifiers(&[adjust.to_owned()]);
                    }
                    let fields = [
                        ("anchor", Field::Anchor),
                        ("from", Field::Lower),
                        ("to", Field::Upper),
                    ];
                    for (key, field) in fields {
                        if let Some(t) = optional(key) {
                            let date = reader(t);
                            let _ = if early && field != Field::Anchor {
                                recurrence.set_limit_before_modifiers(field, date)
                            } else {
                                recurrence.set_field(field, date)
                            };
                        }
                    }
                    match refusal {
                        Some(e) => Err(e),
                        None => Ok(value(text(&recurrence.frequency_text()))),
                    }
                }
                "change recurrence" => {
                    let new = str_of(action, "value")?;
                    let status = match str_of(action, "part")? {
                        "rule" => recurrence.set_frequency(new, &env),
                        "adjust" => recurrence.set_modifiers(&[new.to_owned()]),
                        "from" => recurrence.set_field(Field::Lower, reader(new)),
                        "to" => recurrence.set_field(Field::Upper, reader(new)),
                        "anchor" => recurrence.set_field(Field::Anchor, reader(new)),
                        _ => return Err(Error::SetInvalidArguments),
                    };
                    Ok(value(text(if status.is_ok() { "yes" } else { "no" })))
                }
                "occurrences" => {
                    let limit = |key: &str| optional(key).map(reader).transpose();
                    let early = early || matches!(action.get("early"), Some(Json::Int(1)));
                    let (from, to) = (limit("from")?, limit("to")?);
                    // With the range setting "none" a recurrence without limits has no period
                    // to list: the list is empty.
                    let unbounded = from.is_none()
                        && to.is_none()
                        && recurrence.field(Field::Lower).is_none()
                        && recurrence.field(Field::Upper).is_none()
                        && !recurrence.frequency_text().starts_with('*');
                    if unbounded && env.range == RepeatRange::None {
                        return Ok(value(Json::List(Vec::new())));
                    }
                    let events = recurrence.dates(from, to, early, &env)?;
                    Ok(value(Json::List(
                        events.iter().map(|e| text(&civil_shown(e))).collect(),
                    )))
                }
                "occurrence" => {
                    let n = int(action.get("number"))?;
                    Ok(value(
                        recurrence
                            .nth(n, &env)?
                            .map_or(Json::Null, |e| text(&civil_shown(&e))),
                    ))
                }
                _ => Ok(value(
                    recurrence
                        .step(what == "following", &env)?
                        .map_or(Json::Null, |e| text(&civil_shown(&e))),
                )),
            }
        })();
        self.recurrences.insert(name, recurrence);
        answer.unwrap_or_else(code)
    }

    /// A change of settings between two answers; the next answer reads the new values.
    fn configure(&mut self, action: &Json) -> Json {
        let Some(pairs) = action.get("settings").and_then(Json::as_list) else {
            return rejected("value/invalid-request");
        };
        for pair in pairs {
            let Some([Json::Text(name), Json::Text(v)]) = pair.as_list() else {
                return rejected("value/invalid-request");
            };
            if !apply_setting(&mut self.config, name, v) {
                return rejected("value/invalid-request");
            }
            match name.as_str() {
                "prefer later day" => self.prefer_later = v == "yes",
                "forget holidays" if v == "yes" => self.holidays.clear(),
                _ => {}
            }
        }
        value(text("yes"))
    }

    fn act(&mut self, action: &Json) -> Json {
        let Ok(what) = str_of(action, "do") else {
            return rejected("do");
        };
        match what {
            "read" => return self.read(action),
            "update" => return self.update(action),
            "seek" => return self.seek(action),
            "change zone" => return self.change_zone(action),
            "configure" => return self.configure(action),
            "from epoch" => return self.read_epoch(action),
            "recurrence" | "change recurrence" | "occurrences" | "occurrence" | "following"
            | "preceding" => return self.recurrence_action(what, action),
            _ => {}
        }
        if let Some(json) = self.business_action(what, action) {
            return json;
        }
        match self.question(what, action) {
            Ok(json) => json,
            Err(e) => code(e),
        }
    }

    fn question(&self, what: &str, action: &Json) -> Result<Json, Error> {
        let date = || edge::civil_fields(str_of(action, "date")?);
        let rules = rules_of(&self.config);
        Ok(match what {
            "show" => return self.show(action),
            "describe" => return self.describe(action),
            "epoch seconds" => value(Json::Int(self.named(action)?.epoch_seconds())),
            "compare" => {
                let first = self.named(action)?;
                let a = first.epoch_seconds();
                let other = str_of(action, "other")?;
                let second = self
                    .values
                    .get(other)
                    .and_then(Option::as_ref)
                    .ok_or(Error::ValueNoValue)?;
                let b = second.epoch_seconds();
                // Both readings are compared by the local clock of the first zone, so the two
                // readings of a repeated hour are equal. Outside such an hour this is the order
                // of the instants.
                let order = match second.fields_in(first.zone()) {
                    Ok(seen) => first.fields().cmp(&seen),
                    Err(_) => a.cmp(&b),
                };
                value(text(match order {
                    std::cmp::Ordering::Less => "earlier",
                    std::cmp::Ordering::Equal => "equal",
                    std::cmp::Ordering::Greater => "later",
                }))
            }
            "difference" => self.difference(action)?,
            "zone name" => zone_name(action)?,
            "convert" => convert(action)?,
            "period" => period_rule(action)?,
            "changes" => changes(action)?,
            "usable" => value(text(if self.named(action).is_ok() {
                "yes"
            } else {
                "no"
            })),
            "weekday" => {
                let [y, m, d, ..] = date()?;
                value(text(edge::weekday_name(i64::from(
                    ricemath_datelogic::calendar::weekday(y, m, d)?,
                ))?))
            }
            "ordinal" => {
                let [y, m, d, ..] = date()?;
                value(Json::Int(i64::from(
                    ricemath_datelogic::calendar::day_of_year(y, m, d)?,
                )))
            }
            "day number" => {
                let [y, m, d, ..] = date()?;
                value(Json::Int(ricemath_datelogic::calendar::day_number(
                    y, m, d,
                )?))
            }
            "valid date" => {
                let [y, m, d, h, mi, s] = date()?;
                let ok = ricemath_datelogic::calendar::is_valid_date_time(y, m, d, h, mi, s);
                value(text(if ok { "yes" } else { "no" }))
            }
            "ordinal date" => {
                let year = int(action.get("year"))?;
                let day = match action.get("day") {
                    Some(Json::Int(n)) => *n as f64,
                    Some(Json::Float(f)) => *f,
                    _ => return Err(Error::SetInvalidArguments),
                };
                match edge::ordinal_date(year, day)? {
                    Some((fields, clock)) => value(Json::Text(edge::shown(fields, clock))),
                    None => value(Json::Null),
                }
            }
            "numbered day" => match edge::numbered_day(int(action.get("number"))?) {
                Some(f) => value(Json::Text(edge::shown(f, false))),
                None => value(Json::Null),
            },
            "nth weekday" => {
                let weekday = edge::weekday_number(str_of(action, "weekday")?)?;
                let found = edge::numbered_weekday(
                    int(action.get("year"))?,
                    int(action.get("month"))?,
                    weekday,
                    int(action.get("occurrence"))?,
                )?;
                match found {
                    Some(f) => value(Json::Text(edge::shown(f, false))),
                    None => value(Json::Null),
                }
            }
            "weeks in year" => value(Json::Int(rules.weeks_in_year(int(action.get("year"))?)?)),
            "week of" => value(Json::Text(edge::week_text(&rules, date()?)?)),
            "week start" => {
                let f = edge::week_start_fields(
                    &rules,
                    int(action.get("year"))?,
                    int(action.get("week"))?,
                )?;
                value(Json::Text(edge::shown(f, false)))
            }
            "days in month" => value(Json::Int(i64::from(
                ricemath_datelogic::calendar::days_in_month(
                    int(action.get("year"))?,
                    int(action.get("month"))?,
                )?,
            ))),
            _ => rejected("not-implemented"),
        })
    }
}

fn offset_colon(utoff: i32) -> String {
    let sign = if utoff < 0 { '-' } else { '+' };
    let a = utoff.unsigned_abs();
    if a % 60 == 0 {
        format!("{sign}{:02}:{:02}", a / 3600, a % 3600 / 60)
    } else {
        format!("{sign}{:02}:{:02}:{:02}", a / 3600, a % 3600 / 60, a % 60)
    }
}

fn zone_name(action: &Json) -> Result<Json, Error> {
    let hints = action
        .get("hints")
        .and_then(Json::as_list)
        .ok_or(Error::SetInvalidArguments)?;
    let mut args = Vec::with_capacity(hints.len());
    for hint in hints {
        let t = hint.as_text().ok_or(Error::SetInvalidArguments)?;
        args.push(match period::parse_shown(t) {
            Ok(seconds) => Arg::Numbers(period::fields_of(seconds).to_vec()),
            Err(_) if t.len() <= 2 && !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit()) => {
                Arg::Text(format!("+{t:0>2}"))
            }
            Err(_) => Arg::Text(t.to_owned()),
        });
    }
    let context = ZoneContext::new();
    let names = context.names();
    // A bare number is an offset in whole hours; `GMT+5` is a name of the Etc area.
    if let [Arg::Text(t)] = args.as_slice() {
        if let Some(zone) = etc_name(t) {
            return Ok(value(text(&zone)));
        }
    }
    match names.resolve_first(&args) {
        Ok(Some(zone)) => Ok(value(text(&zone))),
        Ok(None) => Err(Error::ParseUnrecognized),
        Err(e) => {
            // An offset in the right form that no zone has used is an absent answer.
            let single = hints.len() == 1;
            let known_form = single
                && hints[0]
                    .as_text()
                    .and_then(ricemath_datelogic::zone::names::parse_offset_text)
                    .is_some_and(|o| o % 900 == 0 && o.abs() <= 14 * 3600);
            if known_form {
                Ok(value(Json::Null))
            } else {
                Err(e)
            }
        }
    }
}

fn etc_name(t: &str) -> Option<String> {
    let rest = t.strip_prefix("GMT")?;
    let candidate = format!("Etc/GMT{rest}");
    ricemath_datelogic::zone::data::load_zone(&candidate)
        .ok()
        .map(|z| z.name)
}

fn flag(action: &Json) -> bool {
    action.get("daylight").and_then(Json::as_text) != Some("no")
}

fn convert(action: &Json) -> Result<Json, Error> {
    let wall = period::parse_shown(str_of(action, "at")?)?;
    let moved = convert_zones(
        wall,
        str_of(action, "from")?,
        str_of(action, "to")?,
        flag(action),
    )
    .map_err(|f| match f {
        Failure::UnknownSource | Failure::UnknownTarget => Error::ConvertUnknownZone,
        Failure::InvalidTime => Error::ConvertInvalidInZone,
    })?;
    let offset = moved.offset.ok_or(Error::ConvertInvalidInZone)?;
    Ok(value(text(&format!(
        "{} {} {}",
        period::shown(moved.wall),
        moved.abbreviation.unwrap_or_default(),
        offset_colon(offset)
    ))))
}

fn period_rule(action: &Json) -> Result<Json, Error> {
    let zone = str_of(action, "zone")?;
    let at = period::parse_shown(str_of(action, "at")?)?;
    let found = if str_of(action, "clock")? == "universal" {
        period::period_at_utc(zone, at)?
    } else {
        period::period_at_wall(zone, at, flag(action))?
    }
    .ok_or(Error::ConvertInvalidInZone)?;
    Ok(value(text(&format!(
        "{} {} daylight {}",
        found.abbreviation,
        offset_colon(found.utoff),
        if found.is_dst { "yes" } else { "no" }
    ))))
}

fn changes(action: &Json) -> Result<Json, Error> {
    let zone = str_of(action, "zone")?;
    let year = int(action.get("year"))?;
    let list = period::periods_beginning(zone, Some(year), year)?;
    let first = period::FIRST_START;
    Ok(value(Json::List(
        list.iter()
            .filter(|p| p.utc_start != first)
            .map(|p| {
                text(&format!(
                    "{} {} {}",
                    period::shown(p.utc_start),
                    p.abbreviation,
                    offset_colon(p.utoff)
                ))
            })
            .collect(),
    )))
}

fn pairs_of(rows: Option<&Json>) -> Vec<(String, String)> {
    rows.and_then(Json::as_list)
        .unwrap_or(&[])
        .iter()
        .filter_map(|row| match row.as_list()? {
            [Json::Text(a), Json::Text(b)] => Some((a.clone(), b.clone())),
            _ => None,
        })
        .collect()
}

/// Reads a clock text such as `2040-02-28 10:20:30 Etc/UTC`.
fn read_now(value: &str) -> Option<Civil> {
    let mut parts = value.split_whitespace();
    let date: Vec<i64> = parts
        .next()?
        .split('-')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    let clock: Vec<i64> = parts
        .next()?
        .split(':')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    (date.len() == 3 && clock.len() == 3)
        .then(|| [date[0], date[1], date[2], clock[0], clock[1], clock[2]])
}

fn session(request: &Json) -> Outcome {
    let Some(actions) = request.get("actions").and_then(Json::as_list) else {
        return Outcome::Rejected("value/invalid-request".to_owned());
    };
    let mut state = State {
        config: Config::new(Context::fixed()),
        values: HashMap::new(),
        intervals: HashMap::new(),
        recurrences: HashMap::new(),
        holidays: pairs_of(request.get("holidays")),
        prefer_later: false,
    };
    for part in ["holidays", "events"] {
        for pair in request.get(part).and_then(Json::as_list).unwrap_or(&[]) {
            if let Some([Json::Text(d), Json::Text(n)]) = pair.as_list() {
                if part == "holidays" {
                    state.config.context_mut().add_holiday(d, n);
                } else {
                    state.config.context_mut().add_event(d, n);
                }
            }
        }
    }
    for pair in request
        .get("settings")
        .and_then(Json::as_list)
        .unwrap_or(&[])
    {
        if let Some([Json::Text(name), Json::Text(v)]) = pair.as_list() {
            if !apply_setting(&mut state.config, name, v) {
                return Outcome::Rejected("value/invalid-request".to_owned());
            }
            if name == "prefer later day" {
                state.prefer_later = v == "yes";
            }
        }
    }
    let records = actions.iter().map(|a| state.act(a)).collect();
    Outcome::Value(Json::List(records))
}

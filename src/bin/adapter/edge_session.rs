//! Operation `edge.session` of the families `edge-*`: a session of actions on named values.
//! The adapter only translates JSON; the logic is in the library.

use super::configuration::words_of;
use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::Error;
use ricemath_datelogic::config::{Config, Report};
use ricemath_datelogic::date_set::{Current, DateValue, SetArg, replace};
use ricemath_datelogic::edge_calendar as edge;
use ricemath_datelogic::navigation::{ClockTarget, Direction, navigate};
use ricemath_datelogic::business::Calendar;
use ricemath_datelogic::parse_text::{Options, parse_instant};
use ricemath_datelogic::recurrence::{Civil, Env, Field, Recurrence, shown as civil_shown};
use ricemath_datelogic::settings::Context;
use ricemath_datelogic::week::{WeekOneRule, WeekRules};
use ricemath_datelogic::zone::period::period_at_utc;
use std::collections::HashMap;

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
        config.set("businessweekstart", a, &no_files, &mut report);
        config.set("businessweekend", b, &no_files, &mut report);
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
    recurrences: HashMap<String, Recurrence>,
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

    /// The environment of the recurrences, with the holidays of the session.
    fn env(&self) -> Env {
        let mut env = super::config_session::env_of(&self.config);
        env.search_limit = self.config.search_limit();
        let holidays = self.config.context().holidays();
        if !holidays.is_empty() {
            let calendar = Calendar::new(
                holidays,
                self.config.context(),
                &words_of(&self.config),
                env.clone(),
            );
            env.holidays = Some(std::rc::Rc::new(calendar));
        }
        env
    }

    fn read_civil(&self, text: &str) -> Result<Civil, Error> {
        let words = words_of(&self.config);
        let parsed = parse_instant(text, self.config.context(), &words, &Options::default())?;
        Ok(DateValue::from_parsed(&parsed)?.fields())
    }

    fn configure(&mut self, action: &Json) -> Json {
        let pairs = action.get("settings").and_then(Json::as_list).unwrap_or(&[]);
        for pair in pairs {
            if let Some([Json::Text(name), Json::Text(v)]) = pair.as_list() {
                if !apply_setting(&mut self.config, name, v) {
                    return rejected("setting");
                }
            }
        }
        value(text("accepted"))
    }

    fn set_rule_part(&mut self, r: &mut Recurrence, part: &str, v: &str, early: bool) -> Result<(), Error> {
        let env = self.env();
        let field = |this: &Self, r: &mut Recurrence, f: Field| {
            let date = this.read_civil(v);
            if early {
                r.set_limit_before_modifiers(f, date)
            } else {
                r.set_field(f, date)
            }
        };
        match part {
            "rule" => r.set_frequency(v, &env),
            "adjust" => r.set_modifiers(&[v.to_owned()]),
            "from" => field(self, r, Field::Lower),
            "to" => field(self, r, Field::Upper),
            "anchor" => field(self, r, Field::Anchor),
            _ => Err(Error::SetInvalidArguments),
        }
    }

    fn recurrence_action(&mut self, what: &str, action: &Json) -> Json {
        let name = match str_of(action, "name") {
            Ok(n) => n.to_owned(),
            Err(e) => return code(e),
        };
        let env = self.env();
        let early = matches!(action.get("early"), Some(Json::Int(1)));
        let opt = |key: &str| action.get(key).and_then(Json::as_text);
        if what == "recurrence" {
            let mut r = Recurrence::new();
            let result = (|| {
                let rule = str_of(action, "rule")?;
                if opt("from").is_none() && opt("to").is_none() {
                    r.parse(rule, &env)?;
                } else {
                    r.set_frequency(rule, &env)?;
                }
                if let Some(adjust) = opt("adjust") {
                    r.set_modifiers(&[adjust.to_owned()])?;
                }
                for (key, part) in [("anchor", "anchor"), ("from", "from"), ("to", "to")] {
                    if let Some(v) = opt(key) {
                        self.set_rule_part(&mut r, part, v, early)?;
                    }
                }
                Ok(())
            })();
            let reply = match result {
                Ok(()) => value(text(&r.frequency_text())),
                Err(e) => code(e),
            };
            self.recurrences.insert(name, r);
            return reply;
        }
        let Some(mut r) = self.recurrences.remove(&name) else {
            return code(Error::ValueNoValue);
        };
        let reply = (|| -> Result<Json, Error> {
            Ok(match what {
                "change recurrence" => {
                    self.set_rule_part(&mut r, str_of(action, "part")?, str_of(action, "value")?, false)?;
                    value(text("accepted"))
                }
                "occurrences" => {
                    let limit = |key: &str| opt(key).map(|t| self.read_civil(t)).transpose();
                    let (low, high) = (limit("from")?, limit("to")?);
                    let events = r.dates(low, high, early, &env)?;
                    value(Json::List(events.iter().map(|e| text(&civil_shown(e))).collect()))
                }
                "occurrence" => {
                    let found = r.nth(int(action.get("number"))?, &env)?;
                    value(found.map_or(Json::Null, |d| text(&civil_shown(&d))))
                }
                _ => {
                    let found = r.step(what == "following", &env)?;
                    value(found.map_or(Json::Null, |d| text(&civil_shown(&d))))
                }
            })
        })();
        self.recurrences.insert(name, r);
        reply.unwrap_or_else(code)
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

    fn act(&mut self, action: &Json) -> Json {
        let Ok(what) = str_of(action, "do") else {
            return rejected("do");
        };
        match what {
            "recurrence" | "change recurrence" | "occurrences" | "occurrence" | "following"
            | "preceding" => return self.recurrence_action(what, action),
            "configure" => return self.configure(action),
            "read" => return self.read(action),
            "update" => return self.update(action),
            "seek" => return self.seek(action),
            _ => {}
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

fn session(request: &Json) -> Outcome {
    let Some(actions) = request.get("actions").and_then(Json::as_list) else {
        return Outcome::Rejected("value/invalid-request".to_owned());
    };
    let mut state = State {
        config: Config::new(Context::fixed()),
        values: HashMap::new(),
        recurrences: HashMap::new(),
    };
    for key in ["holidays", "events"] {
        for pair in request.get(key).and_then(Json::as_list).unwrap_or(&[]) {
            if let Some([Json::Text(date), Json::Text(label)]) = pair.as_list() {
                if key == "holidays" {
                    state.config.context_mut().add_holiday(date, label);
                } else {
                    state.config.context_mut().add_event(date, label);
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
        }
    }
    let records = actions.iter().map(|a| state.act(a)).collect();
    Outcome::Value(Json::List(records))
}

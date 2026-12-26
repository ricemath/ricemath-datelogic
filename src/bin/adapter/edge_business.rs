//! Actions of the edge families on working time, holidays and events. The adapter only
//! translates JSON; the logic is in the library.

use super::{State, code, rejected, shown_value, str_of, text, value};
use crate::json::Json;
use ricemath_datelogic::Error;
use ricemath_datelogic::arithmetic::{
    CalcMode, WorkCounter, add_interval_in_zone, difference_with, instant_of_wall,
    invert_interval_in_zone, wall_of,
};
use ricemath_datelogic::business::Calendar;
use ricemath_datelogic::business_arith::{add_business_in, invert_business_in, working_seconds};
use ricemath_datelogic::calendar::{civil_from_epoch, epoch_seconds};
use ricemath_datelogic::date_set::DateValue;
use ricemath_datelogic::edge_calendar as edge;
use ricemath_datelogic::events::EventSet;
use ricemath_datelogic::interval::{Interval, Mode, ParseOptions, Schedule};
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::parse_text::{Options, parse_instant};
use ricemath_datelogic::recurrence::Env;
use ricemath_datelogic::settings::RepeatRange;
use ricemath_datelogic::value::Instant;

fn names_text(names: &[String]) -> String {
    if names.is_empty() {
        "-".to_owned()
    } else {
        let mut sorted = names.to_vec();
        sorted.sort();
        sorted.join("+")
    }
}

fn shown_seconds(seconds: i64) -> String {
    civil_from_epoch(seconds)
        .map(|c| edge::shown(c, true))
        .unwrap_or_default()
}

fn list(items: Vec<String>) -> Json {
    value(Json::List(items.iter().map(|i| text(i)).collect()))
}

fn wall_instant(fields: [i64; 6]) -> Result<Instant, Error> {
    let [y, m, d, h, mi, s] = fields;
    Instant::from_epoch_seconds(epoch_seconds(y, m, d, h, mi, s)?)
}

impl State {
    fn schedule(&self) -> Result<Schedule, Error> {
        let ctx = self.config.context();
        let (a, b) = ctx.business_week();
        let week = (i64::from(b) - i64::from(a)).rem_euclid(7) + 1;
        Schedule::new(self.day_seconds(), week)
    }

    fn day_seconds(&self) -> i64 {
        let ctx = self.config.context();
        if ctx.all_hours() {
            return 86_400;
        }
        let (s, e) = ctx.business_day();
        let secs = |t: ricemath_datelogic::settings::TimeOfDay| {
            i64::from(t.hour) * 3600 + i64::from(t.minute) * 60 + i64::from(t.second)
        };
        secs(e) - secs(s)
    }

    fn day_start(&self) -> i64 {
        let ctx = self.config.context();
        if ctx.all_hours() {
            return 0;
        }
        let t = ctx.business_day().0;
        i64::from(t.hour) * 3600 + i64::from(t.minute) * 60 + i64::from(t.second)
    }

    fn env(&self) -> Env {
        let words = WordTable::english();
        let now = parse_instant("now", self.config.context(), &words, &Options::default())
            .ok()
            .map_or([2040, 2, 28, 10, 20, 30], |p| p.fields);
        Env {
            rules: super::rules_of(&self.config),
            now,
            range: RepeatRange::None,
            zone: None,
            work_week: Env::MONDAY_TO_FRIDAY,
            tomorrow_first: true,
            holidays: None,
            search_limit: 100,
        }
    }

    fn calendar(&self) -> Calendar {
        Calendar::new(
            self.config.context().holidays(),
            self.config.context(),
            &WordTable::english(),
            self.env(),
        )
    }

    fn interval_of(&self, action: &Json, member: &str) -> Result<Interval, Error> {
        match self.intervals.get(str_of(action, member)?) {
            Some(Ok(i)) => Ok(*i),
            Some(Err(e)) => Err(*e),
            None => Err(Error::ValueNoValue),
        }
    }

    fn store_interval(&mut self, name: &str, made: Result<Interval, Error>) -> Json {
        let json = match &made {
            Ok(i) => value(text(&i.text_carry())),
            Err(e) => code(*e),
        };
        self.intervals.insert(name.to_owned(), made);
        json
    }

    pub(super) fn business_action(&mut self, what: &str, action: &Json) -> Option<Json> {
        Some(match what {
            "interval" => {
                let made = (|| {
                    let options = ParseOptions {
                        no_normalize: matches!(action.get("plain"), Some(Json::Int(1))),
                        ..ParseOptions::default()
                    };
                    Interval::parse(str_of(action, "text")?.trim(), &options, &self.schedule()?)
                })();
                let name = str_of(action, "name").ok()?.to_owned();
                self.store_interval(&name, made)
            }
            "show interval" => match self.interval_of(action, "name") {
                Ok(i) => value(text(&i.text_carry())),
                Err(e) => code(e),
            },
            "configure" => {
                for pair in action
                    .get("settings")
                    .and_then(Json::as_list)
                    .unwrap_or(&[])
                {
                    if let Some([Json::Text(n), Json::Text(v)]) = pair.as_list() {
                        if !super::apply_setting(&mut self.config, n, v) {
                            return Some(rejected("setting"));
                        }
                    }
                }
                value(text("ok"))
            }
            "define" => {
                // Holidays that are already defined are kept: a new list is only read once the
                // list is empty.
                if self.config.context().holidays().is_empty() {
                    for pair in action
                        .get("holidays")
                        .and_then(Json::as_list)
                        .unwrap_or(&[])
                    {
                        if let Some([Json::Text(d), Json::Text(n)]) = pair.as_list() {
                            self.config.context_mut().add_holiday(d, n);
                        }
                    }
                }
                value(text("ok"))
            }
            "move" => self.move_date(action),
            "difference"
                if action.get("into").is_some()
                    || matches!(str_of(action, "mode"), Ok("business" | "bsemi" | "bapprox")) =>
            {
                self.business_difference(action)
            }
            "step workdays" => self.step(action),
            "nearest workday" => self.nearest(action),
            "working" => match self.working(action) {
                Ok(j) | Err(j) => j,
            },
            "holiday names" => match self.named(action) {
                Ok(v) => list(self.calendar().labels_on({
                    let f = v.fields();
                    [f[0], f[1], f[2]]
                })),
                Err(e) => code(e),
            },
            "holidays of" => match int_of(action, "year").and_then(|y| self.calendar().list(y)) {
                Ok(days) => list(
                    days.iter()
                        .map(|d| {
                            let f = [d.date[0], d.date[1], d.date[2], 0, 0, 0];
                            format!("{} {}", edge::shown(f, false), d.labels.join("+"))
                        })
                        .collect(),
                ),
                Err(e) => code(e),
            },
            "events" | "event changes" => match self.events(what == "event changes", action) {
                Ok(j) | Err(j) => j,
            },
            _ => return None,
        })
    }

    fn wall_fields(&self, name: &str, action: &Json) -> Result<(String, [i64; 6]), Error> {
        let v = self
            .values
            .get(str_of(action, name)?)
            .and_then(Option::as_ref)
            .ok_or(Error::ValueNoValue)?;
        Ok((v.zone().to_owned(), v.fields()))
    }

    fn move_date(&mut self, action: &Json) -> Json {
        let made = (|| {
            let interval = self.interval_of(action, "interval")?;
            let (zone, fields) = self.wall_fields("name", action)?;
            let how = str_of(action, "how")?;
            let wall = wall_instant(fields)?;
            let subtract = how == "subtract";
            let moved = if interval.mode() == Mode::Business {
                let calendar = self.calendar();
                let schedule = self.schedule()?;
                let result = if how == "inverse" {
                    invert_business_in(&calendar, wall, &interval, self.day_start(), &schedule)
                } else {
                    add_business_in(
                        &calendar,
                        wall,
                        &interval,
                        subtract,
                        self.day_start(),
                        &schedule,
                    )
                }?;
                // A wall-clock time that the zone skips moves on with the earlier offset.
                let at = instant_of_wall(&zone, result, true, false)?;
                wall_of(&zone, at)?.utc_fields()
            } else {
                let at = instant_of_wall(&zone, wall, true, false)?;
                let result = if how == "inverse" {
                    invert_interval_in_zone(&zone, at, &interval)
                } else {
                    add_interval_in_zone(&zone, at, &interval, subtract)
                }?;
                wall_of(&zone, result)?.utc_fields()
            };
            DateValue::from_civil(&zone, moved, true).map(Some)
        })();
        self.store(action_target(action), made)
    }

    fn business_difference(&mut self, action: &Json) -> Json {
        let made = (|| {
            let (zone, from) = self.wall_fields("name", action)?;
            let (zone2, to) = self.wall_fields("other", action)?;
            let mode = CalcMode::from_name(str_of(action, "mode")?)
                .ok_or(Error::CalculateUnusableOperand)?;
            let how = action.get("how").and_then(Json::as_text).unwrap_or("add");
            let (a, b) = if how == "inverse" {
                (to, from)
            } else {
                (from, to)
            };
            let (a, b) = if zone == zone2 && mode != CalcMode::Exact {
                (wall_instant(a)?, wall_instant(b)?)
            } else if mode == CalcMode::Exact {
                let ia = instant_of_wall(&zone, wall_instant(a)?, true, false)?;
                let ib = instant_of_wall(&zone2, wall_instant(b)?, true, false)?;
                (ia, ib)
            } else {
                return Err(Error::CalculateUnusableOperand);
            };
            let calendar = self.calendar();
            let count = |x: Instant, y: Instant| working_seconds(&calendar, x, y);
            let counter: Option<WorkCounter<'_>> = Some(&count);
            let value = difference_with(a, b, mode, &self.schedule()?, self.day_start(), counter)?;
            if how == "subtract" {
                let mut f = value.fields();
                for x in &mut f {
                    *x = -*x;
                }
                return Interval::new(f, value.mode(), value.kind());
            }
            Ok(value)
        })();
        match action.get("into").and_then(Json::as_text) {
            Some(into) => self.store_interval(into, made),
            None => match made {
                Ok(i) => value(text(&i.text_carry())),
                Err(e) => code(e),
            },
        }
    }

    fn step(&mut self, action: &Json) -> Json {
        let made = (|| {
            let (zone, fields) = self.wall_fields("name", action)?;
            let count =
                u32::try_from(int_of(action, "count")?).map_err(|_| Error::SetInvalidArguments)?;
            let check = matches!(action.get("clock"), Some(Json::Int(1)));
            let calendar = self.calendar();
            let moved = match str_of(action, "direction")? {
                "forward" => calendar.next(fields, count, check)?,
                "back" => calendar.previous(fields, count, check)?,
                _ => return Err(Error::SetInvalidArguments),
            };
            DateValue::from_civil(&zone, moved, true).map(Some)
        })();
        self.store(action_target(action), made)
    }

    fn nearest(&mut self, action: &Json) -> Json {
        let made = (|| {
            let (zone, fields) = self.wall_fields("name", action)?;
            let later = match action.get("prefer").and_then(Json::as_text) {
                Some("later") => Some(true),
                Some("earlier") => Some(false),
                _ => None,
            };
            let moved = self.calendar().nearest(fields, later)?;
            DateValue::from_civil(&zone, moved, true).map(Some)
        })();
        self.store(action_target(action), made)
    }

    fn working(&self, action: &Json) -> Result<Json, Json> {
        let (_, fields) = self.wall_fields("name", action).map_err(code)?;
        let check = matches!(action.get("clock"), Some(Json::Int(1)));
        let yes = self
            .calendar()
            .is_working_moment(fields, check)
            .map_err(code)?;
        Ok(value(text(if yes { "yes" } else { "no" })))
    }

    fn events(&self, changes: bool, action: &Json) -> Result<Json, Json> {
        let (_, at) = self.wall_fields("name", action).map_err(code)?;
        let at = epoch_seconds(at[0], at[1], at[2], at[3], at[4], at[5]).map_err(code)?;
        let (from, to, instant) = match str_of(action, "scope").map_err(code)? {
            "instant" => (at, at, true),
            "day" => {
                let start = at - at.rem_euclid(86_400);
                (start, start + 86_399, false)
            }
            "span" => {
                let (_, other) = self.wall_fields("other", action).map_err(code)?;
                let other =
                    epoch_seconds(other[0], other[1], other[2], other[3], other[4], other[5])
                        .map_err(code)?;
                (at.min(other), at.max(other), false)
            }
            _ => return Err(rejected("scope")),
        };
        let set = EventSet::with_clock_lengths(
            self.config.context().events(),
            self.config.context(),
            &WordTable::english(),
            self.env(),
        );
        if changes {
            let states = if instant {
                set.at_instant(at).map(|found| {
                    let mut names: Vec<String> = Vec::new();
                    for e in found {
                        if !names.contains(&e.name) {
                            names.push(e.name);
                        }
                    }
                    names.sort();
                    vec![(Some(at), names)]
                })
            } else {
                set.states(from, to)
                    .map(|s| s.into_iter().map(|s| (s.time, s.names)).collect())
            };
            let states = states.map_err(code)?;
            return Ok(list(
                states
                    .iter()
                    .filter(|(_, names)| !(instant && names.is_empty()))
                    .map(|(time, names)| {
                        format!(
                            "{} {}",
                            time.map_or_else(String::new, shown_seconds),
                            names_text(names)
                        )
                    })
                    .collect(),
            ));
        }
        let found = if instant {
            set.at_instant(at)
        } else {
            set.events(from, to)
        }
        .map_err(code)?;
        Ok(list(
            found
                .iter()
                .map(|e| {
                    format!(
                        "{} to {} {}",
                        e.start.map_or_else(String::new, shown_seconds),
                        shown_seconds(e.end),
                        e.name
                    )
                })
                .collect(),
        ))
    }
}

fn int_of(action: &Json, name: &str) -> Result<i64, Error> {
    match action.get(name) {
        Some(Json::Int(n)) => Ok(*n),
        _ => Err(Error::SetInvalidArguments),
    }
}

/// The value that an action changes: its own `into`, or its `name`.
fn action_target(action: &Json) -> &Json {
    action
}

#[allow(dead_code)]
fn unused(v: &DateValue) -> String {
    shown_value(v)
}

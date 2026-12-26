//! Operations of the family `arithmetic`: the session with interval and date actions.
//! Only the actions of the interval grammar, changes, conversions, rendering, comparison and the
//! calculation of intervals and dates have a handler; the others answer `not-implemented`.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::Error;
use ricemath_datelogic::arithmetic::{
    CalcMode, add_interval_in_zone_preferring, check_size, civil, difference, instant_of_wall,
    invert_interval_in_zone, range_interrupts, wall_of,
};
use ricemath_datelogic::business::Calendar;
use ricemath_datelogic::business_arith::{add_business_in, invert_business_in};
use ricemath_datelogic::format::Moment;
use ricemath_datelogic::interval::{Calc, Entry, Interval, Kind, Mode, ParseOptions, Schedule};
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::one_call::{
    check_interval_mode, check_operand, convert_named, date_mode, read_interval,
    read_interval_words,
};
use ricemath_datelogic::parse::parse_date_text;
use ricemath_datelogic::parse_text::{Options, parse_instant};
use ricemath_datelogic::recurrence::Env;
use ricemath_datelogic::settings::Context;
use ricemath_datelogic::settings::RepeatRange;
use ricemath_datelogic::value::Instant;
use ricemath_datelogic::week::WeekRules;
use ricemath_datelogic::zone::names::{Arg, Resolution, WELL_KNOWN, ZoneNames};
use ricemath_datelogic::zone::period::period_at_utc;
use std::collections::HashMap;

/// The operations of this family.
pub const OPERATIONS: Operations = &[("arithmetic.session", session as Handler)];

/// A named interval: the value or the error of the last read, and the text of the last parse.
struct IntervalSlot {
    value: Option<Interval>,
    error: Option<Error>,
    input: String,
    /// The value is the result of a calculation and shows the sign of each change.
    carry: bool,
}

const UTC: &str = "Etc/UTC";

/// A named date.
struct DateSlot {
    value: Option<Instant>,
    error: Option<Error>,
    /// The zone in which the date is shown and calculated.
    zone: String,
}

/// One text of a one-call function: a date with its zone, or an interval.
enum Operand {
    Date(Instant, String),
    Interval(Interval),
}

enum Slot {
    Interval(IntervalSlot),
    Date(DateSlot),
}

fn text(value: &str) -> Json {
    Json::Text(value.to_owned())
}

fn member(name: &str, value: Json) -> (String, Json) {
    (name.to_owned(), value)
}

fn none_record() -> Json {
    Json::Object(vec![member("kind", text("none"))])
}

/// The schedule of the configuration members `work week`, `work hours` and `all-day work`.
fn schedule(config: Option<&Json>) -> Option<Schedule> {
    let get = |name: &str| config.and_then(|c| c.get(name)).and_then(Json::as_text);
    let mut day_seconds = 28_800;
    let mut week_days = 5;
    if let Some(hours) = get("work hours") {
        let (a, b) = hours.split_once('-')?;
        let clock = |t: &str| -> Option<i64> {
            let (h, m) = t.split_once(':')?;
            Some(h.parse::<i64>().ok()? * 3600 + m.parse::<i64>().ok()? * 60)
        };
        day_seconds = clock(b)? - clock(a)?;
    }
    if get("all-day work") == Some("yes") {
        day_seconds = 86_400;
    }
    if let Some(week) = get("work week") {
        let words = WordTable::english();
        let (a, b) = week.split_once('-')?;
        let (a, b) = (words.weekday_of(a)?, words.weekday_of(b)?);
        week_days = (b - a).rem_euclid(7) + 1;
    }
    Schedule::new(day_seconds, week_days).ok()
}

/// The start of the work day in seconds after midnight: the first time of `work hours`, or
/// 09:00; an all-day work day starts at midnight.
fn day_start(config: Option<&Json>) -> i64 {
    let get = |name: &str| config.and_then(|c| c.get(name)).and_then(Json::as_text);
    if get("all-day work") == Some("yes") {
        return 0;
    }
    let start = get("work hours")
        .and_then(|hours| hours.split_once('-'))
        .and_then(|(a, _)| a.split_once(':'))
        .and_then(|(h, m)| Some(h.parse::<i64>().ok()? * 3600 + m.parse::<i64>().ok()? * 60));
    start.unwrap_or(28_800)
}

fn interval_record(slot: &IntervalSlot, status: Option<Error>) -> Json {
    let error = status.or(slot.error);
    let ok = error.is_none() && slot.value.is_some();
    let interval = slot.value.unwrap_or_else(Interval::zero);
    let (shown, spoken) = if slot.value.is_some() && ok {
        (
            interval.field_text(),
            if slot.carry {
                interval.text_carry()
            } else {
                interval.text()
            },
        )
    } else {
        (String::new(), String::new())
    };
    let flag = |kind: Kind| Json::Bool(ok && interval.kind() == kind);
    let mode = |m: Mode| Json::Bool(ok && interval.mode() == m);
    let flags = Json::Object(vec![
        member("standard", mode(Mode::Standard)),
        member("business", mode(Mode::Business)),
        member("exact", flag(Kind::Exact)),
        member("semi", flag(Kind::Semi)),
        member("approx", flag(Kind::Approx)),
        member("estimated", flag(Kind::Estimated)),
    ]);
    Json::Object(vec![
        member("kind", text("interval")),
        member("ok", Json::Bool(ok)),
        member("status", Json::Int(i64::from(!ok))),
        member("error", text(error.map_or("", Error::code))),
        member("value", text(&spoken)),
        member("fields", text(&shown)),
        member("input", text(&slot.input)),
        member("type", text(interval.kind().name())),
        member("mode", text(interval.mode().name())),
        member("is", flags),
        member("count", Json::Int(if ok { 7 } else { 0 })),
    ])
}

fn date_record(slot: &DateSlot) -> Json {
    let value = slot.value.map(|i| {
        let shown = wall_of(&slot.zone, i).unwrap_or(i);
        let [y, mo, d, h, mi, s] = shown.utc_fields();
        format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}")
    });
    let ok = value.is_some();
    Json::Object(vec![
        member("kind", text("date")),
        member("ok", Json::Bool(ok)),
        member("status", Json::Int(i64::from(!ok))),
        member("error", text(slot.error.map_or("", Error::code))),
        member("value", text(&value.unwrap_or_default())),
    ])
}

fn entry(json: &Json) -> Entry {
    match json {
        Json::Int(v) => Entry::Int(*v),
        Json::Float(v) => Entry::Float(*v),
        Json::List(items) => Entry::List(items.iter().map(entry).collect()),
        Json::Text(t) => Entry::Text(t.clone()),
        Json::Bool(b) => Entry::Int(i64::from(*b)),
        _ => Entry::Text(String::new()),
    }
}

/// The parse options of positional arguments (a mode word or a business flag, then a flag that
/// keeps the fields as written) or of one option record (`type`, `nonorm`, `mode`).
fn parse_options(args: &[Json]) -> Result<ParseOptions, Error> {
    if args.len() > 2 {
        return Err(Error::ParseInvalidDuration);
    }
    let mut options = ParseOptions::default();
    if let [Json::Object(members)] = args {
        for (key, value) in members {
            match (key.to_ascii_lowercase().as_str(), value) {
                ("type", Json::Text(word)) => {
                    options.kind = Some(Kind::from_name(word).ok_or(Error::ParseInvalidDuration)?);
                }
                ("nonorm" | "nonormalize", Json::Int(flag)) => options.no_normalize = *flag != 0,
                ("mode", Json::Text(word)) => options.mode_word = Some(word.clone()),
                _ => return Err(Error::ParseInvalidDuration),
            }
        }
        return Ok(options);
    }
    for (index, arg) in args.iter().enumerate() {
        match (index, arg) {
            (0, Json::Text(word)) => options.mode_word = Some(word.clone()),
            (0, Json::Int(0)) => options.mode_word = Some("standard".to_owned()),
            (0, Json::Int(1)) => options.mode_word = Some("business".to_owned()),
            (1, Json::Int(flag @ (0 | 1))) => options.no_normalize = *flag == 1,
            (_, Json::Null) => {}
            _ => return Err(Error::ParseInvalidDuration),
        }
    }
    Ok(options)
}

pub(super) struct Session {
    schedule: Schedule,
    day_start: i64,
    slots: HashMap<String, Slot>,
    context: Context,
    holidays: Vec<(String, String)>,
    /// Edge mode: a time shown twice keeps the daylight reading.
    pub(super) edge: bool,
}

impl Session {
    fn parse_interval(&self, input: &str, args: &[Json]) -> IntervalSlot {
        let input = input.trim();
        let result = parse_options(args).and_then(|o| Interval::parse(input, &o, &self.schedule));
        match result {
            Ok(value) => IntervalSlot {
                value: Some(value),
                error: None,
                input: input.to_owned(),
                carry: false,
            },
            Err(error) => IntervalSlot {
                value: None,
                error: Some(error),
                input: input.to_owned(),
                carry: false,
            },
        }
    }

    /// Edge mode: a trailing zone abbreviation names the zone that uses it and chooses the
    /// reading of a repeated hour.
    fn parse_abbreviated(&self, input: &str) -> Option<DateSlot> {
        let (rest, abbr) = input.trim_end().rsplit_once(' ')?;
        if abbr.len() < 2 || !abbr.bytes().all(|b| b.is_ascii_uppercase()) {
            return None;
        }
        // The well-known zones come first, as the ranking of the zone names says.
        let Resolution::Zones(candidates) =
            ZoneNames::new().resolve_all(&[Arg::Text(abbr.to_owned())])
        else {
            return None;
        };
        let words = WordTable::english();
        let zones = WELL_KNOWN
            .iter()
            .map(|z| (*z).to_owned())
            .chain(candidates)
            .collect::<Vec<_>>();
        zones.into_iter().find_map(|zone| {
            let parsed = parse_instant(
                &format!("{rest} {zone}"),
                &self.context,
                &words,
                &Options::default(),
            )
            .ok()?;
            let first = Instant::from_epoch_seconds(parsed.utc).ok()?;
            let wanted = wall_of(&zone, first).ok()?.utc_fields();
            [0, 3600, -3600, 1800, -1800].into_iter().find_map(|delta| {
                let value = Instant::from_epoch_seconds(parsed.utc + delta).ok()?;
                let period = period_at_utc(&zone, value.epoch_seconds()).ok()??;
                let same_wall = wall_of(&zone, value).ok()?.utc_fields() == wanted;
                (same_wall && period.abbreviation.eq_ignore_ascii_case(abbr)).then(|| DateSlot {
                    value: Some(value),
                    error: None,
                    zone: zone.clone(),
                })
            })
        })
    }

    fn parse_date(&self, input: &str) -> DateSlot {
        if self.edge {
            if let Some(slot) = self.parse_abbreviated(input) {
                return slot;
            }
        }
        let words = WordTable::english();
        let with_clock = if input.contains(':') {
            parse_instant(input, &self.context, &words, &Options::default())
                .ok()
                .and_then(|p| Moment::from_parsed(&p).ok().map(|_| p))
        } else {
            None
        };
        if let Some(parsed) = with_clock {
            let zone = parsed.source_zone.clone().unwrap_or(parsed.zone.clone());
            // A wall-clock time that the zone shows twice is the later one.
            let value = Instant::from_epoch_seconds(parsed.utc).ok().and_then(|v| {
                // In edge mode a written abbreviation chooses the reading of a repeated hour.
                let abbreviated = input
                    .split_whitespace()
                    .last()
                    .is_some_and(|w| w.len() <= 5 && w.chars().all(|c| c.is_ascii_alphabetic()));
                if self.edge && abbreviated {
                    return Some(v);
                }
                let w = wall_of(&zone, v).ok()?;
                instant_of_wall(&zone, w, true, false).ok()
            });
            // A wall-clock time that the zone skips is not a date.
            let shown = value.and_then(|v| wall_of(&zone, v).ok());
            let mut local = self.context.clone();
            let _ = local.set("tz", &zone);
            let entered = parse_instant(input, &local, &words, &Options::default())
                .map(|p| p.fields)
                .unwrap_or(parsed.fields);
            let skipped = shown.is_some_and(|w| w.utc_fields() != entered);
            return match (value, skipped) {
                (Some(value), false) => DateSlot {
                    value: Some(value),
                    error: None,
                    zone,
                },
                _ => DateSlot {
                    value: None,
                    error: Some(Error::ParseInvalidInZone),
                    zone,
                },
            };
        }
        let found = parse_date_text(input, [2040, 2, 28], &self.context, &WordTable::english())
            .and_then(|d| {
                let [y, m, day] = d.date;
                let (h, mi, s) = if d.end_of_day {
                    (23, 59, 59)
                } else {
                    (0, 0, 0)
                };
                Instant::from_epoch_seconds(ricemath_datelogic::calendar::epoch_seconds(
                    y, m, day, h, mi, s,
                )?)
            });
        match found {
            Ok(value) => DateSlot {
                value: Some(value),
                error: None,
                zone: UTC.to_owned(),
            },
            Err(error) => DateSlot {
                value: None,
                error: Some(error),
                zone: UTC.to_owned(),
            },
        }
    }

    fn interval(&self, name: &str) -> Option<&IntervalSlot> {
        match self.slots.get(name) {
            Some(Slot::Interval(slot)) => Some(slot),
            _ => None,
        }
    }

    fn store_interval(&mut self, name: &str, slot: IntervalSlot) -> Json {
        let record = interval_record(&slot, None);
        self.slots.insert(name.to_owned(), Slot::Interval(slot));
        record
    }

    /// A session with the standard work week and no holidays.
    pub(super) fn standard() -> Option<Self> {
        Some(Session {
            schedule: schedule(None)?,
            day_start: day_start(None),
            slots: HashMap::new(),
            context: business_context(None),
            holidays: Vec::new(),
            edge: true,
        })
    }

    /// The value and the zone of a named date, to put back after a refused step.
    pub(super) fn date_state(&self, name: &str) -> Option<(Option<Instant>, String)> {
        match self.slots.get(name) {
            Some(Slot::Date(slot)) => Some((slot.value, slot.zone.clone())),
            _ => None,
        }
    }

    /// Puts back a named date saved by `date_state`.
    pub(super) fn restore_date(&mut self, name: &str, state: (Option<Instant>, String)) {
        let slot = DateSlot {
            value: state.0,
            error: None,
            zone: state.1,
        };
        self.slots.insert(name.to_owned(), Slot::Date(slot));
    }

    /// The instant and the zone of a named date.
    pub(super) fn date_of(&self, name: &str) -> Option<(Instant, String)> {
        let (value, zone) = self.date_state(name)?;
        Some((value?, zone))
    }

    /// The wall-clock fields of a named date in its own zone.
    pub(super) fn wall_fields(&self, name: &str) -> Option<[i64; 6]> {
        let (instant, zone) = self.date_of(name)?;
        Some(wall_of(&zone, instant).ok()?.utc_fields())
    }

    pub(super) fn act(&mut self, action: &Json) -> Option<Json> {
        let name = action.get("name").and_then(Json::as_text).unwrap_or("");
        let args = action.get("args").and_then(Json::as_list).unwrap_or(&[]);
        match action.get("do").and_then(Json::as_text)? {
            "date" => {
                let slot = self.parse_date(action.get("text").and_then(Json::as_text)?);
                let record = date_record(&slot);
                self.slots.insert(name.to_owned(), Slot::Date(slot));
                Some(record)
            }
            "interval" => {
                let slot = match action.get("text").and_then(Json::as_text) {
                    Some(input) => self.parse_interval(input, args),
                    None => IntervalSlot {
                        carry: false,
                        value: Some(Interval::zero()),
                        error: None,
                        input: String::new(),
                    },
                };
                Some(self.store_interval(name, slot))
            }
            "construct" => {
                let input = args.first().and_then(Json::as_text)?;
                let slot = self.parse_interval(input, &args[1..]);
                Some(self.store_interval(name, slot))
            }
            "read_value" => match self.slots.get(name)? {
                Slot::Interval(slot) => Some(interval_record(slot, None)),
                Slot::Date(slot) => Some(date_record(slot)),
            },
            "reconfigure" => {
                let slot = self.interval(name)?;
                let key = args.first().and_then(Json::as_text)?;
                let value = args.get(1).and_then(Json::as_text)?;
                let known =
                    key.eq_ignore_ascii_case("language") && value.eq_ignore_ascii_case("english");
                let status = (!known).then_some(Error::SetUnknownOption);
                Some(interval_record(slot, status))
            }
            "set" => self.set(name, args),
            "convert" => {
                let kind = Kind::from_name(action.get("to").and_then(Json::as_text)?)?;
                let slot = self.interval(name)?;
                let converted = IntervalSlot {
                    carry: false,
                    value: slot.value.map(|v| v.convert(kind, &self.schedule)),
                    error: slot.error,
                    input: slot.input.clone(),
                };
                Some(self.store_interval(name, converted))
            }
            "compare" => Some(self.compare(action)),
            "render" => {
                let patterns = action.get("patterns").and_then(Json::as_list)?;
                let slot = self.interval(name)?;
                let list: Vec<Json> = patterns
                    .iter()
                    .map(|p| match (slot.value, p.as_text()) {
                        (Some(v), Some(p)) => Json::Text(v.render(p, &self.schedule)),
                        _ => Json::Null,
                    })
                    .collect();
                let joined: Vec<&str> = list.iter().filter_map(Json::as_text).collect();
                let joined = joined.join(" ");
                Some(Json::Object(vec![
                    member("list", Json::List(list)),
                    member("joined", Json::Text(joined)),
                ]))
            }
            "calculate" => self.calculate(action, name, args),
            "business_check" => Some(self.business_check(action, name)),
            "business_move" => Some(self.business_move(action, name, args)),
            "function" => self.function(action),
            "civil" => {
                let function = action.get("function").and_then(Json::as_text)?;
                let operands = action.get("operands").and_then(Json::as_list)?;
                let left = operands.first().and_then(Json::as_text)?;
                let right = operands.get(1).and_then(Json::as_text)?;
                let subtract = action.get("subtract").and_then(Json::as_text) == Some("yes");
                let shown = civil(function, left, right, subtract).unwrap_or_default();
                Some(Json::Object(vec![member("value", Json::Text(shown))]))
            }
            _ => None,
        }
    }

    /// The one-call functions of the text profile: `calculate` of two dates (the exact length
    /// from the first to the second) and `format interval`.
    fn function(&self, action: &Json) -> Option<Json> {
        let args = action.get("args").and_then(Json::as_list)?;
        match action.get("function").and_then(Json::as_text)? {
            "calculate" => {
                let want = action
                    .get("want_status")
                    .is_some_and(|w| !matches!(w, Json::Bool(false) | Json::Null));
                let (status, shown) = match self.text_calculate(args) {
                    Ok(shown) => (0, shown),
                    Err(status) => (status, String::new()),
                };
                let mut members = vec![member("value", Json::Text(shown))];
                if want {
                    members.push(member("status", Json::Text(status.to_string())));
                }
                Some(Json::Object(members))
            }
            "parse interval" => {
                let text = args.first()?.as_text()?;
                let convert = args.get(1).and_then(Json::as_text);
                let mut members = Vec::new();
                let read = if action.get("shape").and_then(Json::as_text) == Some("word list") {
                    let words: Vec<&str> = text.split_whitespace().collect();
                    read_interval_words(&words, &self.schedule).and_then(|(value, rest)| {
                        members.push(member("rest", Json::Text(rest)));
                        convert_named(value, convert, &self.schedule)
                    })
                } else {
                    read_interval(text, convert, &self.schedule)
                };
                let shown = read.map(|v| v.field_text()).unwrap_or_default();
                members.insert(0, member("value", Json::Text(shown)));
                Some(Json::Object(members))
            }
            "format interval" => {
                let mut rest = args.get(1..)?;
                let mut calc = Calc::Exact;
                let mut decimals = 0;
                if let Some(found) = rest
                    .first()
                    .and_then(Json::as_text)
                    .and_then(Calc::from_name)
                {
                    calc = found;
                    rest = &rest[1..];
                    // A type word always takes the next argument as the precision, also when
                    // that argument is a pattern.
                    if let Some(Json::Int(n)) = rest.first() {
                        decimals = usize::try_from(*n).unwrap_or(0).min(100);
                    }
                    if !rest.is_empty() {
                        rest = &rest[1..];
                    }
                } else {
                    match rest.first() {
                        Some(Json::Null) => rest = &rest[1..],
                        Some(Json::Int(n)) => {
                            decimals = usize::try_from(*n).unwrap_or(0).min(100);
                            rest = &rest[1..];
                        }
                        _ => {}
                    }
                }
                let value = Interval::parse(
                    args.first()?.as_text()?,
                    &ParseOptions::default(),
                    &self.schedule,
                )
                .ok();
                let list: Vec<Json> = match value {
                    Some(v) => rest
                        .iter()
                        .filter_map(Json::as_text)
                        .map(|p| Json::Text(v.render_with(p, &self.schedule, calc, decimals)))
                        .collect(),
                    None => Vec::new(),
                };
                let joined: Vec<&str> = list.iter().filter_map(Json::as_text).collect();
                let joined = joined.join(" ");
                Some(Json::Object(vec![
                    member("list", Json::List(list)),
                    member("joined", Json::Text(joined)),
                ]))
            }
            _ => None,
        }
    }

    /// The text profile `calculate`: two texts, each a date or an interval, and an optional mode.
    /// The error is the status of the function: 1 the first text cannot be used, 2 the second
    /// text cannot be used, 3 the mode or the combination cannot be used.
    fn text_calculate(&self, args: &[Json]) -> Result<String, u8> {
        let first = self
            .operand(args.first().and_then(Json::as_text))
            .ok_or(1_u8)?;
        let second = self
            .operand(args.get(1).and_then(Json::as_text))
            .ok_or(2_u8)?;
        for (operand, status) in [(&first, 1_u8), (&second, 2_u8)] {
            if let Operand::Interval(v) = operand {
                check_operand(v).map_err(|_| status)?;
            }
        }
        let mode: Option<String> = match args.get(2..).unwrap_or_default() {
            [] => None,
            [Json::Int(n)] => Some(n.to_string()),
            [Json::Text(t)] => Some(t.clone()),
            _ => return Err(3),
        };
        let mode = mode.as_deref();
        let zone_error = |_: Error| 3_u8;
        match (first, second) {
            (Operand::Date(a, za), Operand::Date(b, zb)) => {
                let name = match date_mode(mode).map_err(zone_error)? {
                    CalcMode::Exact => "exact",
                    CalcMode::Semi => "semi",
                    CalcMode::Approx => "approx",
                    CalcMode::Business => "business",
                    CalcMode::BusinessSemi => "bsemi",
                    CalcMode::BusinessApprox => "bapprox",
                };
                self.date_difference(a, b, (&za, &zb), &[Json::Text(name.to_owned())])
                    .map(|v| v.text_carry())
                    .map_err(zone_error)
            }
            (Operand::Date(date, zone), Operand::Interval(i))
            | (Operand::Interval(i), Operand::Date(date, zone)) => {
                check_interval_mode(mode, &[i.mode()]).map_err(zone_error)?;
                check_size(&i).map_err(zone_error)?;
                let moved = if i.mode() == Mode::Business {
                    self.calculate_business(&zone, date, &i, 0)
                } else {
                    add_interval_in_zone_preferring(&zone, date, &i, false, false)
                }
                .map_err(zone_error)?;
                let shown = wall_of(&zone, moved).map_err(zone_error)?;
                let [y, mo, d, h, mi, s] = shown.utc_fields();
                Ok(format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}"))
            }
            (Operand::Interval(a), Operand::Interval(b)) => {
                check_interval_mode(mode, &[a.mode(), b.mode()]).map_err(zone_error)?;
                a.combine(&b, false, true, &self.schedule)
                    .map(|v| v.field_text())
                    .map_err(zone_error)
            }
        }
    }

    /// A text of the one-call functions as a date or as an interval.
    fn operand(&self, text: Option<&str>) -> Option<Operand> {
        let text = text?;
        let date = self.parse_date(text);
        if let Some(value) = date.value {
            return Some(Operand::Date(value, date.zone));
        }
        Interval::parse(text, &ParseOptions::default(), &self.schedule)
            .ok()
            .map(Operand::Interval)
    }

    fn zone_of(&self, name: &str) -> &str {
        match self.slots.get(name) {
            Some(Slot::Date(slot)) => &slot.zone,
            _ => UTC,
        }
    }

    fn business_calendar(&self) -> Calendar {
        let env = Env {
            rules: WeekRules::default(),
            now: [2040, 2, 28, 10, 20, 30],
            range: RepeatRange::None,
            zone: None,
            tomorrow_first: true,
            holidays: None,
            search_limit: 100,
            work_week: Env::MONDAY_TO_FRIDAY,
        };
        Calendar::new(&self.holidays, &self.context, &WordTable::english(), env)
    }

    /// Whether a named date is a business day; the answer is `null` for an invalid date.
    fn business_check(&self, action: &Json, name: &str) -> Json {
        let check_time = action.get("check_time") == Some(&Json::Bool(true));
        let answer = match self.slots.get(name) {
            Some(Slot::Date(DateSlot {
                value: Some(instant),
                ..
            })) => self
                .business_calendar()
                .is_working_moment(
                    wall_of(self.zone_of(name), *instant)
                        .unwrap_or(*instant)
                        .utc_fields(),
                    check_time,
                )
                .ok()
                .map(|w| Json::Text(if w { "yes" } else { "no" }.to_owned())),
            _ => None,
        };
        Json::Object(vec![member("answer", answer.unwrap_or(Json::Null))])
    }

    /// Moves a named date to a business day. An invalid date stays invalid and a move that has
    /// no answer leaves the date as it is.
    fn business_move(&mut self, action: &Json, name: &str, args: &[Json]) -> Json {
        let way = action.get("way").and_then(Json::as_text).unwrap_or("");
        let current = match self.slots.get(name) {
            Some(Slot::Date(slot)) => slot.value,
            _ => None,
        };
        let zone = self.zone_of(name).to_owned();
        let moved = current.and_then(|instant| {
            let fields = wall_of(&zone, instant).ok()?.utc_fields();
            let calendar = self.business_calendar();
            let flag = |index: usize| match args.get(index) {
                Some(Json::Int(n)) => Some(*n != 0),
                _ => None,
            };
            let count = match args.first() {
                Some(Json::Int(n)) => u32::try_from(*n).ok(),
                _ => None,
            };
            let result = match way {
                "next" => calendar.next(fields, count?, flag(1)?),
                "previous" => calendar.previous(fields, count?, flag(1)?),
                "nearest" => calendar.nearest(fields, flag(0)),
                _ => return None,
            };
            let [y, mo, d, h, mi, s] = result.ok()?;
            let wall = Instant::from_epoch_seconds(
                ricemath_datelogic::calendar::epoch_seconds(y, mo, d, h, mi, s).ok()?,
            )
            .ok()?;
            instant_of_wall(&zone, wall, true, false).ok()
        });
        let slot = DateSlot {
            value: moved.or(current),
            error: if current.is_some() {
                None
            } else {
                Some(Error::CalculateUnusableOperand)
            },
            zone,
        };
        let mut record = date_record(&slot);
        if let Json::Object(members) = &mut record {
            members.push(member("returned", Json::Int(0)));
        }
        self.slots.insert(name.to_owned(), Slot::Date(slot));
        record
    }

    fn set(&mut self, name: &str, args: &[Json]) -> Option<Json> {
        let slot = self.interval(name)?;
        let current = slot.value;
        let mut no_normalize = false;
        let entries: Vec<(String, Entry)> = match args.first()? {
            Json::Object(members) => members.iter().map(|(k, v)| (k.clone(), entry(v))).collect(),
            Json::Text(field) => {
                no_normalize = args.get(2) == Some(&Json::Int(1));
                vec![(field.clone(), entry(args.get(1)?))]
            }
            _ => return None,
        };
        let input = slot.input.clone();
        let outcome = match current {
            None => Err(Error::SetInvalidArguments),
            Some(value) => value.change(&entries, no_normalize, &self.schedule),
        };
        Some(match outcome {
            Ok(value) => {
                let new = IntervalSlot {
                    carry: false,
                    value: Some(value),
                    error: None,
                    input,
                };
                self.store_interval(name, new)
            }
            Err(error) => {
                let old = IntervalSlot {
                    carry: false,
                    value: current,
                    error: None,
                    input,
                };
                interval_record(&old, Some(error))
            }
        })
    }

    fn compare(&self, action: &Json) -> Json {
        let result = (|| {
            if action.get("raw_right") == Some(&Json::Bool(true)) {
                return None;
            }
            let left = self.interval(action.get("left")?.as_text()?)?.value?;
            let right = self.interval(action.get("right")?.as_text()?)?.value?;
            left.compare(&right, &self.schedule).ok()
        })();
        Json::Object(vec![member(
            "result",
            result.map_or(Json::Null, |r| Json::Int(i64::from(r))),
        )])
    }

    fn calculate(&mut self, action: &Json, name: &str, args: &[Json]) -> Option<Json> {
        let left = action.get("left")?.as_text()?;
        let right = action.get("right")?.as_text()?;
        if action.get("raw_right") == Some(&Json::Bool(true)) {
            return Some(none_record());
        }
        let direction = match args.first() {
            Some(Json::Int(n)) => *n,
            _ => 0,
        };
        let sides = (self.slots.get(left), self.slots.get(right));
        let record = match sides {
            (Some(Slot::Interval(a)), Some(Slot::Interval(b))) => {
                let (Some(a), Some(b)) = (a.value, b.value) else {
                    return Some(none_record());
                };
                let mut normalize = true;
                let mut usable = args.len() <= 2;
                for (index, arg) in args.iter().enumerate() {
                    match arg {
                        Json::Int(1) if index > 0 => normalize = false,
                        Json::Int(_) if index == 0 => {}
                        Json::Text(t) if t.eq_ignore_ascii_case("nonormalize") => {
                            normalize = false;
                        }
                        _ => usable = false,
                    }
                }
                let (first, second) = if direction == 2 { (b, a) } else { (a, b) };
                let result = if usable {
                    first.combine(&second, direction != 0, normalize, &self.schedule)
                } else {
                    Err(Error::CalculateUnusableOperand)
                };
                self.store_result(name, result)
            }
            (Some(Slot::Date(a)), Some(Slot::Date(b))) => {
                let result = match (a.value, b.value) {
                    (Some(x), Some(y)) => self.date_difference(x, y, (&a.zone, &b.zone), args),
                    _ => Err(Error::CalculateUnusableOperand),
                };
                self.store_result(name, result)
            }
            (Some(Slot::Date(d)), Some(Slot::Interval(i)))
            | (Some(Slot::Interval(i)), Some(Slot::Date(d))) => {
                let is_date_first = matches!(sides.0, Some(Slot::Date(_)));
                let (Some(date), Some(interval)) = (d.value, i.value) else {
                    if is_date_first {
                        let slot = DateSlot {
                            value: None,
                            error: Some(Error::CalculateUnusableOperand),
                            zone: d.zone.clone(),
                        };
                        let record = date_record(&slot);
                        self.slots.insert(name.to_owned(), Slot::Date(slot));
                        return Some(record);
                    }
                    return Some(none_record());
                };
                let zone = d.zone.clone();
                if args.len() > 1 {
                    return Some(self.store_date(name, Err(Error::CalculateUnusableOperand), zone));
                }
                if let Err(error) = check_size(&interval) {
                    return Some(self.store_date(name, Err(error), zone));
                }
                let subtract = direction == 1;
                let moved = if interval.mode() == Mode::Business {
                    self.calculate_business(&zone, date, &interval, direction)
                } else if direction == 2 {
                    invert_interval_in_zone(&zone, date, &interval)
                } else {
                    add_interval_in_zone_preferring(&zone, date, &interval, subtract, self.edge)
                };
                if moved.is_err()
                    && direction != 2
                    && interval.mode() == Mode::Standard
                    && range_interrupts(&interval, subtract)
                {
                    return Some(Json::Object(vec![member("rejected", Json::Bool(true))]));
                }
                // No date can be undone out of the range: the operand cannot be used.
                let moved = match moved {
                    Err(Error::DatesOutOfRange) if direction == 2 => {
                        Err(Error::CalculateUnusableOperand)
                    }
                    other => other,
                };
                self.store_date(name, moved, zone)
            }
            _ => none_record(),
        };
        Some(record)
    }

    /// A business interval added to a date: the work time is that of the wall clock in the zone.
    fn calculate_business(
        &self,
        zone: &str,
        date: Instant,
        interval: &Interval,
        direction: i64,
    ) -> Result<Instant, Error> {
        let wall = wall_of(zone, date)?;
        let calendar = self.business_calendar();
        let moved = if direction == 2 {
            invert_business_in(&calendar, wall, interval, self.day_start, &self.schedule)
        } else {
            add_business_in(
                &calendar,
                wall,
                interval,
                direction == 1,
                self.day_start,
                &self.schedule,
            )
        }?;
        instant_of_wall(zone, moved, direction != 1, false)
    }

    fn store_date(&mut self, name: &str, result: Result<Instant, Error>, zone: String) -> Json {
        let slot = match result {
            Ok(value) => DateSlot {
                value: Some(value),
                error: None,
                zone,
            },
            Err(error) => DateSlot {
                value: None,
                error: Some(error),
                zone,
            },
        };
        let record = date_record(&slot);
        self.slots.insert(name.to_owned(), Slot::Date(slot));
        record
    }

    fn store_result(&mut self, name: &str, result: Result<Interval, Error>) -> Json {
        let slot = match result {
            Ok(value) => IntervalSlot {
                carry: true,
                value: Some(value),
                error: None,
                input: String::new(),
            },
            Err(error) => IntervalSlot {
                carry: true,
                value: None,
                error: Some(error),
                input: String::new(),
            },
        };
        self.store_interval(name, slot)
    }

    /// A wall-clock difference that does not lead back to the second date, because the zone
    /// skipped a reading between them, is counted again with the clock change taken out of the
    /// second date. A result that does lead back is kept.
    fn mend_over_change(
        &self,
        zone: &str,
        dates: (Instant, Instant),
        walls: (Instant, Instant),
        mode: CalcMode,
        value: Interval,
    ) -> Result<Interval, Error> {
        let leads_back = |i: &Interval| {
            add_interval_in_zone_preferring(zone, dates.0, i, false, false) == Ok(dates.1)
        };
        if value.mode() != ricemath_datelogic::interval::Mode::Standard || leads_back(&value) {
            return Ok(value);
        }
        let offset = |at: Instant| {
            ricemath_datelogic::zone::period::period_at_utc(zone, at.epoch_seconds())
                .map(|p| p.map_or(0, |p| i64::from(p.utoff)))
        };
        let change = offset(dates.1)? - offset(dates.0)?;
        // Only a calendar part followed by a clock part that holds the skipped time is mended.
        let f = value.fields();
        let clock = f[4] * 3600 + f[5] * 60 + f[6];
        if f[..4].iter().all(|v| *v == 0) || change <= 0 || clock < change {
            return Ok(value);
        }
        let moved = Instant::from_epoch_seconds(walls.1.epoch_seconds() - change)?;
        let mended = difference(walls.0, moved, mode, &self.schedule, self.day_start)?;
        Ok(if leads_back(&mended) { mended } else { value })
    }

    /// The interval from one date to another. The options are an optional direction (0 add, 1
    /// subtract, 2 inverse) and an optional mode name; the inverse needs a mode.
    fn date_difference(
        &self,
        a: Instant,
        b: Instant,
        zones: (&str, &str),
        args: &[Json],
    ) -> Result<Interval, Error> {
        let mut rest = args;
        let mut direction = 0;
        if let Some(Json::Int(n)) = rest.first() {
            direction = *n;
            rest = &rest[1..];
        }
        let mode_text = match rest {
            [] => "",
            [Json::Text(t)] => t.as_str(),
            _ => return Err(Error::CalculateUnusableOperand),
        };
        let mode = match mode_text {
            "" if direction != 2 => CalcMode::Exact,
            "" => return Err(Error::CalculateUnusableOperand),
            other => CalcMode::from_name(other).ok_or(Error::CalculateUnusableOperand)?,
        };
        let (from, to) = if direction == 2 { (b, a) } else { (a, b) };
        let (from, to) = if zones.0 != zones.1 {
            // Business time has one zone; other modes count the elapsed time.
            if matches!(
                mode,
                CalcMode::Business | CalcMode::BusinessSemi | CalcMode::BusinessApprox
            ) {
                return Err(Error::CalculateUnusableOperand);
            }
            (from, to)
        } else if mode == CalcMode::Exact {
            (from, to)
        } else {
            (wall_of(zones.0, from)?, wall_of(zones.0, to)?)
        };
        let mut value = difference(from, to, mode, &self.schedule, self.day_start)?;
        if direction == 0 && mode != CalcMode::Exact && zones.0 == zones.1 {
            value = self.mend_over_change(zones.0, (a, b), (from, to), mode, value)?;
        }
        if direction == 1 {
            let mut fields = value.fields();
            for f in &mut fields {
                *f = -*f;
            }
            return Interval::new(fields, value.mode(), value.kind());
        }
        Ok(value)
    }
}

/// The holiday definitions of a session: a list of [date, name].
fn pairs(list: Option<&Json>) -> Vec<(String, String)> {
    let rows = list.and_then(Json::as_list).unwrap_or(&[]);
    rows.iter()
        .filter_map(|row| match row.as_list()? {
            [date, label] => Some((date.as_text()?.to_owned(), label.as_text()?.to_owned())),
            _ => None,
        })
        .collect()
}

/// The setting text of a `yes` or `no` configuration value.
fn flag_number(word: &str) -> &'static str {
    if word.eq_ignore_ascii_case("yes") {
        "1"
    } else {
        "0"
    }
}

/// The fixed context with the business settings of the configuration.
fn business_context(config: Option<&Json>) -> Context {
    let mut context = Context::fixed();
    let get = |name: &str| config.and_then(|c| c.get(name)).and_then(Json::as_text);
    let _ = context.set("BusinessDayStart", "08:00");
    if let Some((first, last)) = get("work week").and_then(|w| w.split_once('-')) {
        let _ = context.set("BusinessWeekStart", first);
        let _ = context.set("BusinessWeekEnd", last);
    }
    if let Some((start, end)) = get("work hours").and_then(|h| h.split_once('-')) {
        let _ = context.set("BusinessDayStart", start);
        let _ = context.set("BusinessDayEnd", end);
    }
    if let Some(flag) = get("all-day work") {
        let _ = context.set("BusinessDayAllHours", flag_number(flag));
    }
    if let Some(flag) = get("tomorrow first") {
        let _ = context.set("NearestPrefersLater", flag_number(flag));
    }
    context
}

/// One session (`spec/PROTOCOL.md`, section 4.1).
fn session(request: &Json) -> Outcome {
    let Some(schedule) = schedule(request.get("config")) else {
        return Outcome::NotImplemented;
    };
    let Some(actions) = request.get("actions").and_then(Json::as_list) else {
        return Outcome::NotImplemented;
    };
    let mut session = Session {
        schedule,
        day_start: day_start(request.get("config")),
        slots: HashMap::new(),
        context: business_context(request.get("config")),
        holidays: pairs(request.get("holidays")),
        edge: false,
    };
    for (date, label) in &session.holidays {
        session.context.add_holiday(date, label);
    }
    let mut records = Vec::with_capacity(actions.len());
    for action in actions {
        match session.act(action) {
            Some(record) => records.push(record),
            None => return Outcome::NotImplemented,
        }
    }
    Outcome::Value(Json::List(records))
}

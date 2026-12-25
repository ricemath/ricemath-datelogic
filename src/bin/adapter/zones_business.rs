//! Operations of the family `zones-business`: the session of `spec/PROTOCOL.md`, section 4.14.
//! An action that no handler knows is rejected.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::business::Calendar;
use ricemath_datelogic::date_set::DateValue;
use ricemath_datelogic::events::{self, Event};
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::parse_text::{Options, parse_instant};
use ricemath_datelogic::recurrence::{Env, shown};
use ricemath_datelogic::settings::{Context, RepeatRange};
use ricemath_datelogic::week::WeekRules;
use ricemath_datelogic::working::{self, Hours};
use ricemath_datelogic::zone::context::{UNIVERSAL_ZONE, ZoneContext};
use ricemath_datelogic::zone::convert::{self, Place};
use ricemath_datelogic::zone::names::{Arg, Item, SetOutcome};
use ricemath_datelogic::zone::period;

/// The operations of this family.
pub const OPERATIONS: Operations = &[("calendar.session", session as Handler)];

fn text(value: &str) -> Json {
    Json::Text(value.to_owned())
}

fn member(name: &str, value: Json) -> (String, Json) {
    (name.to_owned(), value)
}

fn value_record(value: Json) -> Json {
    Json::Object(vec![member("value", value)])
}

fn rejected() -> Json {
    Json::Object(vec![member("rejected", Json::Bool(true))])
}

fn pairs(request: &Json, name: &str) -> Vec<(String, String)> {
    let rows = request.get(name).and_then(Json::as_list).unwrap_or(&[]);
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

struct Session {
    text_profile: bool,
    zones: ZoneContext,
    events: Vec<Event>,
    context: Context,
    words: WordTable,
    env: Env,
}

impl Session {
    fn new(request: &Json) -> Self {
        let mut context = Context::fixed();
        for row in request
            .get("settings")
            .and_then(Json::as_list)
            .unwrap_or(&[])
        {
            if let Some([name, value]) = row.as_list() {
                if let (Some(name), Some(value)) = (name.as_text(), value.as_text()) {
                    let _ = context.set(name, value);
                }
            }
        }
        let mut zones = ZoneContext::new();
        zones.set_environment("TZ", context.zone().unwrap_or("Etc/UTC"));
        let env = Env {
            rules: WeekRules::default(),
            now: [2040, 2, 28, 10, 20, 30],
            range: RepeatRange::None,
            zone: None,
            work_week: Env::MONDAY_TO_FRIDAY,
        };
        let words = WordTable::english();
        let events = events::load(&pairs(request, "events"), &context, &words);
        Self {
            text_profile: request.get("interface").and_then(Json::as_text) == Some("text"),
            zones,
            events,
            context,
            words,
            env,
        }
    }

    fn read(&self, value: &str) -> Option<[i64; 6]> {
        let parsed = parse_instant(value, &self.context, &self.words, &Options::default()).ok()?;
        Some(DateValue::from_parsed(&parsed).ok()?.fields())
    }

    /// The local zone of the context.
    fn local(&self) -> String {
        self.context.zone().unwrap_or("Etc/UTC").to_owned()
    }

    /// Local seconds of a date text: the shown form, or any form that the parser reads.
    fn wall(&self, value: &str) -> Option<i64> {
        period::parse_shown(value)
            .ok()
            .or_else(|| self.read(value).and_then(events::seconds_of))
    }
}

fn year_argument(session: &Session, action: &Json) -> Option<Result<i64, ()>> {
    let at = action
        .get("at")
        .and_then(Json::as_text)
        .and_then(|a| session.read(a))
        .map(|f| f[0]);
    let stored = at.unwrap_or(session.env.now[0]);
    let first = action
        .get("arguments")
        .and_then(Json::as_list)
        .and_then(|a| a.first());
    match first {
        None | Some(Json::Null) => Some(Ok(stored)),
        Some(Json::Int(0)) => Some(Ok(stored)),
        Some(Json::Int(n)) => Some(Ok(*n)),
        Some(Json::Text(t)) if t.is_empty() => Some(Ok(stored)),
        Some(_) => None,
    }
}

fn labels_json(labels: &[String]) -> Json {
    Json::List(labels.iter().map(|l| text(l)).collect())
}

fn act(session: &mut Session, holidays: &mut Vec<(String, String)>, action: &Json) -> Json {
    let Some(kind) = action.get("do").and_then(Json::as_text) else {
        return rejected();
    };
    let calendar = Calendar::new(
        holidays,
        &session.context,
        &session.words,
        session.env.clone(),
    );
    let at = action
        .get("at")
        .and_then(Json::as_text)
        .and_then(|a| session.read(a));
    match kind {
        "parse" => {
            let source = action.get("at").and_then(Json::as_text).unwrap_or("");
            match session.read(source) {
                Some(f) => value_record(Json::Object(vec![
                    member("result", text(&shown(&f))),
                    member("status", Json::Int(0)),
                ])),
                None => value_record(Json::Object(vec![
                    member("result", Json::Null),
                    member("status", Json::Int(1)),
                ])),
            }
        }
        "holiday" => {
            let Some(f) = at else { return rejected() };
            let labels = calendar.labels_on([f[0], f[1], f[2]]);
            value_record(Json::Object(vec![
                member("first", labels.first().map_or(Json::Null, |l| text(l))),
                member("holiday", Json::Bool(!labels.is_empty())),
                member("labels", labels_json(&labels)),
            ]))
        }
        "list-holidays" => {
            let Some(Ok(year)) = year_argument(session, action) else {
                return rejected();
            };
            let days = calendar.list(year).unwrap_or_default();
            value_record(Json::List(
                days.iter()
                    .map(|d| {
                        Json::Object(vec![
                            member(
                                "date",
                                text(&shown(&[d.date[0], d.date[1], d.date[2], 0, 0, 0])),
                            ),
                            member("labels", labels_json(&d.labels)),
                        ])
                    })
                    .collect(),
            ))
        }
        "erase-holidays" => {
            holidays.clear();
            value_record(Json::Null)
        }
        "working" => {
            let checked = match action.get("check_time") {
                Some(Json::Int(0)) | None => false,
                Some(Json::Int(_)) => true,
                _ => return rejected(),
            };
            let hours = Hours::from_context(&session.context);
            let (working, status) = match at {
                Some(f) if checked => (
                    Json::Int(i64::from(working::is_working_time(&calendar, hours, f))),
                    0,
                ),
                Some(f) => (
                    Json::Int(i64::from(calendar.is_working_day([f[0], f[1], f[2]]))),
                    0,
                ),
                None => (Json::Null, 1),
            };
            if session.text_profile {
                return value_record(Json::Object(vec![member("working", working)]));
            }
            let error = if status == 0 {
                ""
            } else {
                "parse/unrecognized"
            };
            value_record(Json::Object(vec![
                member("error", text(error)),
                member("parse_status", Json::Int(status)),
                member("working", working),
            ]))
        }
        "next" | "previous" => {
            let (Some(f), Some(Json::Int(days)), Some(Json::Int(check))) =
                (at, action.get("offset"), action.get("check_time"))
            else {
                return rejected();
            };
            let hours = Hours::from_context(&session.context);
            let moved = working::step(&calendar, hours, f, *days, kind == "previous", *check != 0);
            value_record(text(&moved.map_or(String::new(), |m| shown(&m))))
        }
        "nearest" => {
            let Some(f) = at else { return rejected() };
            let later = match action.get("later") {
                Some(Json::Int(n)) => *n != 0,
                _ => session
                    .context
                    .get("NearestPrefersLater")
                    .map_or(true, |v| v != "0"),
            };
            let moved = working::nearest(&calendar, f, later);
            value_record(text(&moved.map_or(String::new(), |m| shown(&m))))
        }
        "events" => event_action(session, action),
        "convert" => {
            let (Some(from), Some(to)) = (
                action.get("from").and_then(Json::as_text),
                action.get("to").and_then(Json::as_text),
            ) else {
                return rejected();
            };
            let prefer_dst = matches!(action.get("dst"), Some(Json::Int(1)));
            let at = action.get("at").and_then(Json::as_text).unwrap_or("");
            value_record(conversion(session.wall(at), from, to, prefer_dst))
        }
        "convert-with" => convert_with(session, action),
        "convert-text" => {
            let at = action.get("at").and_then(Json::as_text).unwrap_or("");
            let from = action.get("from").and_then(Json::as_text).unwrap_or("");
            let to = action.get("to").and_then(Json::as_text).unwrap_or("");
            let local = session.local();
            let result = session
                .wall(at)
                .and_then(|w| convert::convert_text(w, from, to, session.zones.names(), &local));
            value_record(text(&result.map_or(String::new(), period::shown)))
        }
        "change-zone" => change_zone(session, action),
        "alias" => {
            let args = name_zone(action);
            let accepted = session.zones.names_mut().define_alias(&args);
            value_record(Json::Int(i64::from(!accepted)))
        }
        "abbrev-preference" | "offset-preference" => {
            let args = name_zone(action);
            let names = session.zones.names_mut();
            let outcome = if kind == "abbrev-preference" {
                names.set_abbreviation_preference(&args)
            } else {
                names.set_offset_preference(&args)
            };
            let mut result = preference_result(outcome);
            // The offset form of this interface answers 0 for a stored preference.
            if kind == "offset-preference" && result.is_empty() {
                result.push(Json::Int(0));
            }
            value_record(Json::List(result))
        }
        "resolve" => {
            let name = action.get("name").and_then(Json::as_text).unwrap_or("");
            let found = session
                .zones
                .names()
                .resolve_first(&[Arg::Text(name.to_owned())]);
            value_record(match found {
                Ok(Some(zone)) => Json::Text(zone),
                _ => Json::Null,
            })
        }
        "period" => {
            let (Some(zone), Some(wall)) = (
                action.get("zone").and_then(Json::as_text),
                action
                    .get("at")
                    .and_then(Json::as_text)
                    .and_then(|a| session.wall(a)),
            ) else {
                return rejected();
            };
            let prefer_dst = matches!(action.get("dst"), Some(Json::Int(1)));
            value_record(match period::period_at_wall(zone, wall, prefer_dst) {
                Ok(Some(p)) => Json::Object(vec![
                    member("abbreviation", text(&p.abbreviation)),
                    member("dst", Json::Int(i64::from(p.is_dst))),
                    member("offset", text(&period::offset_text(p.utoff))),
                ]),
                _ => Json::Null,
            })
        }
        "period-starts" => {
            let (Some(zone), Some(Json::Int(year))) = (
                action.get("zone").and_then(Json::as_text),
                action.get("year"),
            ) else {
                return rejected();
            };
            let list = period::periods_beginning(zone, Some(*year), *year).unwrap_or_default();
            value_record(Json::List(
                list.iter()
                    .map(|p| {
                        Json::List(vec![
                            text(&period::shown(p.utc_start)),
                            text(&p.abbreviation),
                            text(&period::offset_text(p.utoff)),
                        ])
                    })
                    .collect(),
            ))
        }
        "discovery" => {
            let methods: Vec<String> = action
                .get("methods")
                .and_then(Json::as_list)
                .unwrap_or(&[])
                .iter()
                .filter_map(|m| m.as_text().map(str::to_owned))
                .collect();
            let _ = session.zones.set_discovery_methods(&methods);
            value_record(text("applied"))
        }
        "current-zone" => {
            let again = matches!(action.get("rediscover"), Some(Json::Int(n)) if *n != 0);
            value_record(match session.zones.current_zone(again) {
                Some(zone) if session.text_profile => Json::Text(zone.to_ascii_lowercase()),
                Some(zone) => Json::Text(zone),
                None => Json::Null,
            })
        }
        _ => rejected(),
    }
}

/// One session.
fn session(request: &Json) -> Outcome {
    let Some(actions) = request.get("actions").and_then(Json::as_list) else {
        return Outcome::NotImplemented;
    };
    let mut session = Session::new(request);
    let mut holidays = pairs(request, "holidays");
    for (definition, name) in &holidays {
        session.context.add_holiday(definition, name);
    }
    let records = actions
        .iter()
        .map(|action| act(&mut session, &mut holidays, action))
        .collect();
    Outcome::Value(Json::List(records))
}

fn name_zone(action: &Json) -> Vec<Arg> {
    ["name", "zone"]
        .iter()
        .map(|key| match action.get(key) {
            Some(Json::Text(t)) => Arg::Text(t.clone()),
            Some(Json::Null) | None => Arg::Null,
            Some(_) => Arg::Other,
        })
        .collect()
}

fn preference_result(outcome: SetOutcome) -> Vec<Json> {
    match outcome {
        SetOutcome::Accepted => Vec::new(),
        SetOutcome::ResetAccepted => vec![Json::Int(0)],
        SetOutcome::Rejected { code, item, .. } => {
            let mut list = vec![Json::Int(code)];
            match item {
                Item::None => {}
                Item::Text(t) => list.push(Json::Text(t)),
                Item::Null => list.push(Json::Null),
            }
            list
        }
    }
}

fn status_only(code: i64) -> Json {
    Json::Object(vec![member("status", Json::Int(code))])
}

fn conversion(wall: Option<i64>, from: &str, to: &str, prefer_dst: bool) -> Json {
    let Some(wall) = wall else {
        return status_only(4);
    };
    match convert::convert_zones(wall, from, to, prefer_dst) {
        Ok(c) => converted(&c),
        Err(failure) => status_only(failure.code()),
    }
}

fn converted(c: &convert::Converted) -> Json {
    Json::Object(vec![
        member(
            "abbreviation",
            c.abbreviation.as_deref().map_or(Json::Null, text),
        ),
        member("dst", c.dst.map_or(Json::Null, |d| Json::Int(i64::from(d)))),
        member(
            "offset",
            c.offset
                .map_or(Json::Null, |o| text(&period::offset_text(o))),
        ),
        member("result", text(&period::shown(c.wall))),
        member("status", Json::Int(0)),
    ])
}

fn convert_with(session: &Session, action: &Json) -> Json {
    let (Some(route), Some(arguments)) = (
        action.get("route").and_then(Json::as_text),
        action.get("arguments").and_then(Json::as_list),
    ) else {
        return rejected();
    };
    let record = |json: Json| value_record(json);
    if arguments.len() > 2 {
        return record(status_only(1));
    }
    let (mut zone, mut prefer_dst) = (None, false);
    for (index, argument) in arguments.iter().enumerate() {
        match (index, argument) {
            (0, Json::Text(z)) => zone = Some(z.clone()),
            (0 | 1, Json::Int(n)) => prefer_dst = *n == 1,
            _ => return record(status_only(1)),
        }
    }
    if matches!(action.get("as_text"), Some(Json::Bool(true))) {
        return record(status_only(4));
    }
    let Some(wall) = action
        .get("at")
        .and_then(Json::as_text)
        .and_then(|a| session.wall(a))
    else {
        return record(status_only(4));
    };
    let local = session.local();
    let universal = UNIVERSAL_ZONE.to_owned();
    let chosen = |fallback: &String| zone.clone().unwrap_or_else(|| fallback.clone());
    let (from, to) = match route {
        "to-utc" => (chosen(&local), universal),
        "from-utc" => (universal, chosen(&local)),
        "to-local" => (chosen(&local), local.clone()),
        "from-local" => (local.clone(), chosen(&universal)),
        _ => return rejected(),
    };
    record(
        match convert::convert_places(wall, &Place::Zone(from), &Place::Zone(to), prefer_dst) {
            Ok(c) => converted(&c),
            Err(failure) => status_only(failure.code()),
        },
    )
}

fn change_zone(session: &Session, action: &Json) -> Json {
    let fail = |code: &str| {
        value_record(Json::Object(vec![
            member("error", text(code)),
            member("result", Json::Null),
            member("status", Json::Int(1)),
            member("stored", Json::Null),
        ]))
    };
    let at = action.get("at").and_then(Json::as_text).unwrap_or("");
    let to = action.get("to").and_then(Json::as_text).unwrap_or("");
    let parsed = parse_instant(at, &session.context, &session.words, &Options::default())
        .ok()
        .and_then(|p| DateValue::from_parsed(&p).ok());
    let Some(value) = parsed else {
        return fail("parse/unrecognized");
    };
    let zone = session
        .zones
        .names()
        .lookup_name(to)
        .unwrap_or_else(|| to.to_owned());
    match value.fields_in(&zone) {
        Ok(f) => value_record(Json::Object(vec![
            member("error", text("")),
            member("result", text(&shown(&f))),
            member("status", Json::Int(0)),
            member("stored", text(&shown(&f))),
        ])),
        Err(_) => fail("convert/unknown-zone"),
    }
}

fn event_action(session: &Session, action: &Json) -> Json {
    let text_at = |name: &str| action.get(name).and_then(Json::as_text);
    let Some(start) = text_at("at").and_then(|a| session.wall(a)) else {
        return rejected();
    };
    let span = text_at("span").unwrap_or("instant");
    let (from, to) = match span {
        "instant" => (start, start),
        "day" => {
            let day = start.div_euclid(86_400) * 86_400;
            (day, day + 86_399)
        }
        "interval" => match text_at("end").and_then(|e| session.wall(e)) {
            Some(end) => (start, end),
            None => return rejected(),
        },
        _ => return rejected(),
    };
    if action
        .get("total")
        .is_some_and(|t| !matches!(t, Json::Null))
    {
        return rejected();
    }
    let list: Vec<Json> = if matches!(action.get("changes"), Some(Json::Bool(true))) {
        events::changes(&session.events, from, to)
            .into_iter()
            .map(|(time, names)| {
                Json::List(vec![
                    text(&period::shown(time)),
                    Json::List(names.iter().map(|n| text(n)).collect()),
                ])
            })
            .collect()
    } else {
        session
            .events
            .iter()
            .filter(|e| e.start <= to && from < e.end)
            .map(|e| {
                Json::List(vec![
                    text(&period::shown(e.start)),
                    text(&period::shown(e.end - 1)),
                    text(&e.name),
                ])
            })
            .collect()
    };
    value_record(Json::List(list))
}

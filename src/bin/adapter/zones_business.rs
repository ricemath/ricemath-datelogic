//! Operations of the family `zones-business`: the session of `spec/PROTOCOL.md`, section 4.14.
//! The actions `parse`, `holiday`, `list-holidays`, `erase-holidays`, `working`, `next`,
//! `previous` and `nearest` have a
//! handler. The other actions are rejected.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::business::Calendar;
use ricemath_datelogic::calendar;
use ricemath_datelogic::date_set::DateValue;
use ricemath_datelogic::events::{EventSet, State};
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::parse_text::{Options, parse_instant};
use ricemath_datelogic::recurrence::{Env, shown};
use ricemath_datelogic::settings::{Context, RepeatRange};
use ricemath_datelogic::week::WeekRules;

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
        let env = Env {
            rules: WeekRules::default(),
            now: [2040, 2, 28, 10, 20, 30],
            range: RepeatRange::None,
            zone: None,
            work_week: Env::MONDAY_TO_FRIDAY,
            tomorrow_first: true,
            holidays: None,
        };
        Self {
            context,
            words: WordTable::english(),
            env,
        }
    }

    fn read(&self, value: &str) -> Option<[i64; 6]> {
        let parsed = parse_instant(value, &self.context, &self.words, &Options::default()).ok()?;
        Some(DateValue::from_parsed(&parsed).ok()?.fields())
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

fn epoch(fields: [i64; 6]) -> Option<i64> {
    calendar::epoch_seconds(
        fields[0], fields[1], fields[2], fields[3], fields[4], fields[5],
    )
    .ok()
}

fn shown_epoch(seconds: i64) -> Json {
    calendar::civil_from_epoch(seconds).map_or(Json::Null, |c| text(&shown(&c)))
}

fn states_json(states: &[State]) -> Json {
    Json::List(
        states
            .iter()
            .map(|s| {
                Json::List(vec![
                    s.time.map_or(Json::Null, shown_epoch),
                    labels_json(&s.names),
                ])
            })
            .collect(),
    )
}

fn duration_text(seconds: i64) -> String {
    format!(
        "0:0:0:0:{}:{}:{}",
        seconds / 3600,
        seconds % 3600 / 60,
        seconds % 60
    )
}

/// The action `events` of `spec/PROTOCOL.md`, section 4.14. An unreadable date gives `[]`.
fn events_action(
    session: &Session,
    text_interface: bool,
    events: &[(String, String)],
    action: &Json,
) -> Json {
    let empty = || value_record(Json::List(Vec::new()));
    let set = EventSet::new(
        events,
        &session.context,
        &session.words,
        session.env.clone(),
    );
    let read = |name: &str| {
        action
            .get(name)
            .and_then(Json::as_text)
            .and_then(|t| session.read(t))
            .and_then(epoch)
    };
    let Some(at) = read("at") else { return empty() };
    let changes = matches!(action.get("changes"), Some(Json::Bool(true) | Json::Int(1)));
    let (from, to, instant) = match action.get("span").and_then(Json::as_text) {
        Some("instant") => (at, at, true),
        Some("day") => {
            let start = at - at.rem_euclid(86_400);
            (start, start + 86_399, false)
        }
        Some("interval") => {
            let Some(end) = read("end") else {
                return empty();
            };
            (at.min(end), at.max(end), false)
        }
        _ => return rejected(),
    };
    let total = match action.get("total") {
        None | Some(Json::Null) => None,
        Some(Json::Int(n)) => Some(*n),
        Some(_) => return empty(),
    };
    if let Some(selector) = total {
        if selector != 1 && selector != 2 {
            return empty();
        }
        return match set.totals(from, to, selector == 2) {
            Ok(map) => value_record(Json::Object(
                map.iter()
                    .map(|(name, seconds)| member(name, text(&duration_text(*seconds))))
                    .collect(),
            )),
            Err(_) => empty(),
        };
    }
    if !changes && !text_interface {
        return match set.events(from, to) {
            Ok(found) => value_record(Json::List(
                found
                    .iter()
                    .map(|e| {
                        Json::List(vec![
                            e.start.map_or(Json::Null, shown_epoch),
                            shown_epoch(e.end),
                            text(&e.name),
                        ])
                    })
                    .collect(),
            )),
            Err(_) => empty(),
        };
    }
    let states = if instant {
        set.events(at, at).map(|found| {
            let mut names: Vec<String> = Vec::new();
            for e in found {
                if !names.contains(&e.name) {
                    names.push(e.name);
                }
            }
            if names.is_empty() {
                Vec::new()
            } else {
                vec![State {
                    time: Some(at),
                    names,
                }]
            }
        })
    } else {
        set.states(from, to)
    };
    states.map_or_else(|_| empty(), |s| value_record(states_json(&s)))
}

fn act(
    session: &Session,
    text_interface: bool,
    holidays: &mut Vec<(String, String)>,
    events: &[(String, String)],
    action: &Json,
) -> Json {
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
            let labels = at.map_or(Vec::new(), |f| calendar.labels_on([f[0], f[1], f[2]]));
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
            let check_time = match action.get("check_time") {
                Some(Json::Int(0)) => false,
                Some(Json::Int(1)) => true,
                _ => return rejected(),
            };
            let (working, status) = match at {
                Some(f) => match calendar.is_working_moment(f, check_time) {
                    Ok(w) => (Json::Int(i64::from(w)), 0),
                    Err(_) => (Json::Null, 1),
                },
                None => (Json::Null, 1),
            };
            if text_interface {
                let shown_value = if status == 0 { working } else { text("") };
                return value_record(Json::Object(vec![member("working", shown_value)]));
            }
            value_record(Json::Object(vec![
                member("error", text(if status == 0 { "" } else { "present" })),
                member("parse_status", Json::Int(status)),
                member("working", working),
            ]))
        }
        "next" | "previous" => {
            let (Some(Json::Int(offset)), Some(Json::Int(check))) =
                (action.get("offset"), action.get("check_time"))
            else {
                return rejected();
            };
            let (Ok(offset), true) = (u32::try_from(*offset), matches!(check, 0 | 1)) else {
                return rejected();
            };
            let moved = at.and_then(|f| {
                if kind == "next" {
                    calendar.next(f, offset, *check == 1).ok()
                } else {
                    calendar.previous(f, offset, *check == 1).ok()
                }
            });
            value_record(text(&moved.map_or(String::new(), |f| shown(&f))))
        }
        "events" => events_action(session, text_interface, events, action),
        "nearest" => {
            let later = match action.get("later") {
                None | Some(Json::Null) => None,
                Some(Json::Int(n)) => Some(*n != 0),
                Some(_) => return rejected(),
            };
            let moved = at.and_then(|f| calendar.nearest(f, later).ok());
            value_record(text(&moved.map_or(String::new(), |f| shown(&f))))
        }
        _ => rejected(),
    }
}

/// One session.
fn session(request: &Json) -> Outcome {
    let Some(actions) = request.get("actions").and_then(Json::as_list) else {
        return Outcome::NotImplemented;
    };
    let text_interface = request.get("interface").and_then(Json::as_text) == Some("text");
    let mut session = Session::new(request);
    let mut holidays = pairs(request, "holidays");
    for (definition, name) in &holidays {
        session.context.add_holiday(definition, name);
    }
    let events = pairs(request, "events");
    let records = actions
        .iter()
        .map(|action| act(&session, text_interface, &mut holidays, &events, action))
        .collect();
    Outcome::Value(Json::List(records))
}

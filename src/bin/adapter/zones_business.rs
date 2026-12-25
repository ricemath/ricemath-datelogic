//! Operations of the family `zones-business`: the session of `spec/PROTOCOL.md`, section 4.14.
//! An action that no handler knows is rejected.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::business::Calendar;
use ricemath_datelogic::events::{self, Event};
use ricemath_datelogic::working::{self, Hours};
use ricemath_datelogic::zone::context::{UNIVERSAL_ZONE, ZoneContext};
use ricemath_datelogic::zone::convert::{self, Failure, Place};
use ricemath_datelogic::zone::names::{Arg, Item, SetOutcome};
use ricemath_datelogic::zone::period;
use ricemath_datelogic::date_set::DateValue;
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
            zones: ZoneContext::new(),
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

fn act(session: &Session, holidays: &mut Vec<(String, String)>, action: &Json) -> Json {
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
            if !matches!(action.get("check_time"), Some(Json::Int(0))) {
                return rejected();
            }
            let (working, status) = match at {
                Some(f) => (
                    Json::Int(i64::from(calendar.is_working_day([f[0], f[1], f[2]]))),
                    0,
                ),
                None => (Json::Null, 1),
            };
            value_record(Json::Object(vec![
                member("error", text("")),
                member("parse_status", Json::Int(status)),
                member("working", working),
            ]))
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
        .map(|action| act(&session, &mut holidays, action))
        .collect();
    Outcome::Value(Json::List(records))
}

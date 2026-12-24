//! Operations of the family `epoch`: the shared calendar calls and the stored instant.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::value::{Instant, UTC_ZONE};

/// The operations of this family.
pub const OPERATIONS: Operations = &[
    ("calendar.call", super::calendar::call as Handler),
    ("epoch.stored", stored as Handler),
];

/// One date value changed by a list of actions (`spec/PROTOCOL.md`, section 2.3).
fn stored(request: &Json) -> Outcome {
    let Some(actions) = request.get("actions").and_then(Json::as_list) else {
        return Outcome::NotImplemented;
    };
    let mut value: Option<Instant> = None;
    let mut error = "";
    let mut records = Vec::with_capacity(actions.len());
    for action in actions {
        let Some(items) = action.as_list() else {
            return Outcome::NotImplemented;
        };
        let name = items.first().and_then(Json::as_text).unwrap_or("");
        let argument = items.get(1);
        let record = match name {
            "parse" => {
                let parsed = argument.and_then(Json::as_text).map_or_else(
                    || Err(ricemath_datelogic::Error::ParseEmpty),
                    Instant::parse_shown_utc,
                );
                match parsed {
                    Ok(instant) => {
                        value = Some(instant);
                        error = "";
                        Json::Int(0)
                    }
                    Err(e) => {
                        error = e.code();
                        Json::Int(1)
                    }
                }
            }
            "epoch" => value.map_or(Json::Null, |v| Json::Int(v.epoch_seconds())),
            "set-epoch" => match argument
                .and_then(seconds_of)
                .and_then(|s| Instant::from_epoch_seconds(s).ok())
            {
                Some(instant) => {
                    value = Some(instant);
                    Json::Int(0)
                }
                None => Json::Int(1),
            },
            "error" => Json::Text(error.to_owned()),
            "wall" => Json::List(value.map_or_else(Vec::new, |v| {
                v.utc_fields().iter().map(|&n| Json::Int(n)).collect()
            })),
            "zone" => Json::Text(UTC_ZONE.to_owned()),
            _ => return Outcome::NotImplemented,
        };
        records.push(record);
    }
    Outcome::Value(Json::List(records))
}

fn seconds_of(value: &Json) -> Option<i64> {
    match value {
        Json::Int(n) => Some(*n),
        Json::Float(f) if f.is_finite() && f.abs() < 1e15 => Some(f.floor() as i64),
        _ => None,
    }
}

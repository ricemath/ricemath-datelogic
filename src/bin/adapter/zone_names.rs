//! Operations of the family `zone-names` (`spec/PROTOCOL.md`, section 4.11). The adapter turns the
//! typed arguments into library arguments and the library answers into JSON.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::zone::data;
use ricemath_datelogic::zone::names::{Arg, Item, Resolution, SetOutcome, ZoneNames};

/// The operations of this family.
pub const OPERATIONS: Operations = &[("zone-names.session", session as Handler)];

fn member(name: &str, value: Json) -> (String, Json) {
    (name.to_owned(), value)
}

fn arg_of(json: &Json) -> Arg {
    match json {
        Json::Text(t) => Arg::Text(t.clone()),
        Json::Null => Arg::Null,
        Json::List(items) => {
            let numbers: Option<Vec<i64>> = items
                .iter()
                .map(|i| match i {
                    Json::Int(n) => Some(*n),
                    _ => None,
                })
                .collect();
            numbers.map_or(Arg::Other, Arg::Numbers)
        }
        _ => Arg::Other,
    }
}

fn kind_only(kind: &str, value: Json) -> Json {
    Json::Object(vec![
        member("kind", Json::Text(kind.to_owned())),
        member("value", value),
    ])
}

fn resolution(all: bool, result: Resolution) -> Json {
    match result {
        Resolution::Unrecognized => kind_only("unrecognized request", Json::Null),
        Resolution::Zones(zones) if all => Json::Object(vec![
            member("kind", Json::Text("matching zones".to_owned())),
            member(
                "values",
                Json::List(zones.into_iter().map(Json::Text).collect()),
            ),
        ]),
        Resolution::Zones(zones) => match zones.into_iter().next() {
            Some(zone) => kind_only("first matching zone", Json::Text(zone)),
            None => kind_only("no matching zone", Json::Text(String::new())),
        },
    }
}

fn set_outcome(result: SetOutcome) -> Json {
    match result {
        SetOutcome::Accepted => Json::Object(vec![
            member("kind", Json::Text("accepted".to_owned())),
            member("result", Json::List(Vec::new())),
        ]),
        SetOutcome::ResetAccepted => Json::Object(vec![
            member("kind", Json::Text("reset accepted".to_owned())),
            member("result", Json::List(vec![Json::Int(0)])),
        ]),
        SetOutcome::Rejected { code, reason, item } => {
            let mut list = vec![Json::Int(code)];
            match item {
                Item::None => {}
                Item::Text(t) => list.push(Json::Text(t)),
                Item::Null => list.push(Json::Null),
            }
            Json::Object(vec![
                member("kind", Json::Text("rejected".to_owned())),
                member("reason", Json::Text(reason.to_owned())),
                member("result", Json::List(list)),
            ])
        }
    }
}

fn alias_outcome(accepted: bool) -> Json {
    let (kind, status) = if accepted {
        ("accepted", 0)
    } else {
        ("rejected", 1)
    };
    Json::Object(vec![
        member("kind", Json::Text(kind.to_owned())),
        member("status", Json::Int(status)),
    ])
}

fn action(service: &mut ZoneNames, action: &Json) -> Option<Json> {
    let operation = action.get("operation").and_then(Json::as_text)?;
    let args: Vec<Arg> = action
        .get("typed arguments")
        .and_then(Json::as_list)
        .unwrap_or(&[])
        .iter()
        .map(arg_of)
        .collect();
    Some(match operation {
        "data versions" => {
            let version = format!("tzdata{}", data::release());
            Json::Object(vec![
                member("data", Json::Text(version.clone())),
                member("rules", Json::Text(version)),
            ])
        }
        "define zone alias" => alias_outcome(service.define_alias(&args)),
        "set abbreviation zone preference" => {
            set_outcome(service.set_abbreviation_preference(&args))
        }
        "set offset zone preference" => set_outcome(service.set_offset_preference(&args)),
        "resolve first matching zone" => resolution(false, service.resolve_all(&args)),
        "resolve all matching zones" => resolution(true, service.resolve_all(&args)),
        _ => return None,
    })
}

fn session(request: &Json) -> Outcome {
    let Some(actions) = request.get("actions").and_then(Json::as_list) else {
        return Outcome::NotImplemented;
    };
    let mut service = ZoneNames::new();
    let mut answers = Vec::with_capacity(actions.len());
    for a in actions {
        match action(&mut service, a) {
            Some(answer) => answers.push(answer),
            None => return Outcome::NotImplemented,
        }
    }
    Outcome::Value(Json::List(answers))
}

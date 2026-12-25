//! Operations of the family `fixed-offsets` (`spec/PROTOCOL.md`, section 4.13). The adapter turns
//! the request into a library call and the answer into JSON.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::offset_text::parse_offset_datetime;
use ricemath_datelogic::zone::names::{Arg, ZoneNames};

/// The operations of this family.
pub const OPERATIONS: Operations = &[("offset.parse", parse as Handler)];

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

fn compact(f: &[i64; 6]) -> String {
    format!(
        "{:04}{:02}{:02}{:02}:{:02}:{:02}",
        f[0], f[1], f[2], f[3], f[4], f[5]
    )
}

fn text(value: &str) -> Json {
    Json::Text(value.to_owned())
}

fn parse(request: &Json) -> Outcome {
    let mut names = ZoneNames::new();
    for preference in request
        .get("preferences")
        .and_then(Json::as_list)
        .unwrap_or(&[])
    {
        let args: Vec<Arg> = preference
            .as_list()
            .unwrap_or(&[])
            .iter()
            .map(arg_of)
            .collect();
        names.set_offset_preference(&args);
    }
    let Some(input) = request.get("text").and_then(Json::as_text) else {
        return Outcome::NotImplemented;
    };
    let members = match parse_offset_datetime(input, &names) {
        Ok(p) => vec![
            ("status".to_owned(), Json::Int(0)),
            ("error".to_owned(), text("")),
            ("parsed".to_owned(), Json::Text(compact(&p.fields))),
            ("utc".to_owned(), Json::Text(compact(&p.utc_fields))),
            ("zone".to_owned(), Json::Text(p.offset_text())),
            ("formatted".to_owned(), Json::Text(p.formatted())),
        ],
        Err(e) => vec![
            ("status".to_owned(), Json::Int(1)),
            ("error".to_owned(), text(e.code())),
        ],
    };
    Outcome::Value(Json::Object(members))
}

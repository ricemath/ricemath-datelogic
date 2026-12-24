//! Operations of the family `zone-transition-boundaries` (`spec/PROTOCOL.md`, section 4.12).

use super::zone_periods::{int, list_outcome, one_outcome, records};
use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::value::Instant;
use ricemath_datelogic::zone::period;
use ricemath_datelogic::Error;

/// The operations of this family.
pub const OPERATIONS: Operations = &[
    ("boundary.convert-instant", convert_instant as Handler),
    ("boundary.periods", periods as Handler),
    ("boundary.wall-period", wall_period as Handler),
];

fn text<'a>(request: &'a Json, name: &str) -> Option<&'a str> {
    request.get(name).and_then(Json::as_text)
}

fn member(name: &str, value: Json) -> (String, Json) {
    (name.to_owned(), value)
}

fn convert_instant(request: &Json) -> Outcome {
    let (Some(zone), Some(utc)) = (text(request, "zone"), text(request, "utc")) else {
        return Outcome::NotImplemented;
    };
    let failure = |parse: Option<Error>, convert: Option<Error>| {
        let code = |e: Option<Error>| Json::Text(e.map_or("", |e| e.code()).to_owned());
        Outcome::Value(Json::Object(vec![
            member("status", Json::Int(1)),
            member("parse_status", Json::Int(i64::from(parse.is_some()))),
            member("parse_error", code(parse)),
            member("convert_status", Json::Int(i64::from(convert.is_some()))),
            member("convert_error", code(convert)),
        ]))
    };
    let instant = match Instant::parse_shown_utc(utc) {
        Ok(i) => i,
        Err(e) => return failure(Some(e), None),
    };
    let found = match period::period_at_utc(zone, instant.epoch_seconds()) {
        Ok(Some(p)) => p,
        Ok(None) => return failure(None, Some(Error::ConvertInvalidInZone)),
        Err(_) => return failure(None, Some(Error::ConvertUnknownZone)),
    };
    let local = instant.epoch_seconds() + i64::from(found.utoff);
    let offset = period::offset_text(found.utoff);
    let dst = Json::Int(i64::from(found.is_dst));
    let rendered = format!(
        "{} {} {}",
        period::shown(local),
        found.abbreviation,
        period::offset_compact(found.utoff)
    );
    Outcome::Value(Json::Object(vec![
        member("status", Json::Int(0)),
        member("local", Json::Text(period::shown(local))),
        member("offset", Json::Text(offset.clone())),
        member("abbreviation", Json::Text(found.abbreviation.clone())),
        member("dst", dst.clone()),
        member(
            "period",
            Json::Object(vec![
                member("offset", Json::Text(offset)),
                member("abbreviation", Json::Text(found.abbreviation.clone())),
                member("dst", dst),
            ]),
        ),
        member("parse_status", Json::Int(0)),
        member("parse_error", Json::Text(String::new())),
        member("before", Json::Text(period::shown(instant.epoch_seconds()))),
        member("convert_status", Json::Int(0)),
        member("convert_error", Json::Text(String::new())),
        member(
            "fields",
            Json::List(period::fields_of(local).iter().map(|&n| Json::Int(n)).collect()),
        ),
        member("rendered", Json::Text(rendered)),
    ]))
}

fn periods(request: &Json) -> Outcome {
    let (Some(zone), Some(year)) = (text(request, "zone"), int(request, "year")) else {
        return Outcome::NotImplemented;
    };
    let beginning = period::periods_beginning(zone, Some(year), year);
    let intersecting = period::periods_intersecting(zone, year);
    match (beginning, intersecting) {
        (Ok(b), Ok(i)) => Outcome::Value(Json::Object(vec![
            member("beginning", records(&b)),
            member("intersecting", records(&i)),
        ])),
        (Err(Error::ParseUnknownZone), _) | (_, Err(Error::ParseUnknownZone)) => {
            list_outcome(Err(Error::ParseUnknownZone))
        }
        (Err(e), _) | (_, Err(e)) => Outcome::from_error(e),
    }
}

fn wall_period(request: &Json) -> Outcome {
    let (Some(zone), Some(wall), Some(selector)) = (
        text(request, "zone"),
        text(request, "wall"),
        int(request, "selector"),
    ) else {
        return Outcome::NotImplemented;
    };
    let seconds = match Instant::parse_shown_utc(wall) {
        Ok(i) => i.epoch_seconds(),
        Err(e) => return Outcome::from_error(e),
    };
    one_outcome(period::period_at_wall(zone, seconds, selector == 1))
}

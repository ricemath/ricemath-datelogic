//! Operations of the family `zone-periods` (`spec/PROTOCOL.md`, section 4.12). The family
//! `zone-transition-boundaries` shares the record form and some helpers of this module.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::Error;
use ricemath_datelogic::zone::period::{self, Period};

/// The operations of this family.
pub const OPERATIONS: Operations = &[
    ("periods.for-date", for_date as Handler),
    ("periods.all", all as Handler),
    ("periods.list", list as Handler),
    ("periods.copy-check", copy_check as Handler),
];

/// One period as a JSON record.
pub fn record(p: &Period) -> Json {
    Json::Object(vec![
        (
            "utc_start".to_owned(),
            Json::Text(period::shown(p.utc_start)),
        ),
        ("utc_end".to_owned(), Json::Text(period::shown(p.utc_end))),
        (
            "wall_start".to_owned(),
            Json::Text(period::shown(p.wall_start())),
        ),
        (
            "wall_end".to_owned(),
            Json::Text(period::shown(p.wall_end())),
        ),
        (
            "offset".to_owned(),
            Json::Text(period::offset_text(p.utoff)),
        ),
        (
            "abbreviation".to_owned(),
            Json::Text(p.abbreviation.clone()),
        ),
        ("dst".to_owned(), Json::Int(i64::from(p.is_dst))),
    ])
}

/// A list of records.
pub fn records(list: &[Period]) -> Json {
    Json::List(list.iter().map(record).collect())
}

/// A list of records of an answer. An unknown zone gives the empty list.
pub fn list_outcome(result: Result<Vec<Period>, Error>) -> Outcome {
    match result {
        Ok(list) => Outcome::Value(records(&list)),
        Err(Error::ParseUnknownZone) => Outcome::Value(Json::List(Vec::new())),
        Err(e) => Outcome::from_error(e),
    }
}

/// The result of a lookup of one period as a list with 0 or 1 record.
pub fn one_outcome(result: Result<Option<Period>, Error>) -> Outcome {
    list_outcome(result.map(|p| p.into_iter().collect()))
}

/// A number or a flag as a truth value.
pub fn truthy(value: Option<&Json>) -> bool {
    match value {
        Some(Json::Bool(b)) => *b,
        Some(Json::Int(n)) => *n != 0,
        _ => false,
    }
}

/// A whole number member.
pub fn int(request: &Json, name: &str) -> Option<i64> {
    match request.get(name) {
        Some(Json::Int(n)) => Some(*n),
        _ => None,
    }
}

fn zone(request: &Json) -> Option<&str> {
    request.get("zone").and_then(Json::as_text)
}

fn for_date(request: &Json) -> Outcome {
    let (Some(zone), Some(items)) = (zone(request), request.get("date").and_then(Json::as_list))
    else {
        return Outcome::NotImplemented;
    };
    let mut fields = Vec::with_capacity(items.len());
    for item in items {
        let Json::Int(n) = item else {
            return Outcome::from_error(Error::ParseInvalidDate);
        };
        fields.push(*n);
    }
    let seconds = match period::epoch_from_fields(&fields) {
        Ok(s) => s,
        Err(e) => return Outcome::from_error(e),
    };
    if truthy(request.get("wall_clock")) {
        let prefer_dst = truthy(request.get("isdst"));
        one_outcome(period::period_at_wall(zone, seconds, prefer_dst))
    } else {
        one_outcome(period::period_at_utc(zone, seconds))
    }
}

fn all(request: &Json) -> Outcome {
    let (Some(zone), Some(year)) = (zone(request), int(request, "year")) else {
        return Outcome::NotImplemented;
    };
    list_outcome(period::periods_intersecting(zone, year))
}

fn list(request: &Json) -> Outcome {
    let (Some(zone), Some(end)) = (zone(request), int(request, "end_year")) else {
        return Outcome::NotImplemented;
    };
    let start = int(request, "start_year");
    if start.is_none() && request.get("start_year_presence").is_none() {
        return Outcome::NotImplemented;
    }
    list_outcome(period::periods_beginning(zone, start, end))
}

fn copy_check(request: &Json) -> Outcome {
    let (Some(zone), Some(year), Some(selection)) = (
        zone(request),
        int(request, "year"),
        request.get("selection").and_then(Json::as_text),
    ) else {
        return Outcome::NotImplemented;
    };
    // Every call builds a new list, so a change of the first reply cannot reach the second.
    let read = || match selection {
        "beginning" => Some(period::periods_beginning(zone, Some(year), year)),
        "intersecting" => Some(period::periods_intersecting(zone, year)),
        _ => None,
    };
    let (Some(first), Some(second)) = (read(), read()) else {
        return Outcome::NotImplemented;
    };
    let (Ok(first), Ok(second)) = (first, second) else {
        return list_outcome(Err(Error::DatesOutOfRange));
    };
    Outcome::Value(Json::Object(vec![
        ("first".to_owned(), records(&first)),
        ("second".to_owned(), records(&second)),
    ]))
}

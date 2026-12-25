//! Operations of the family `week-rules`, and the week code that the other week families share:
//! `week-counts`, `week-count-edges`, `week-rules-edges` and `week-year-starts`.
//!
//! This file only turns JSON arguments into numbers, calls `ricemath_datelogic::week` and turns
//! the results into JSON.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::Error;
use ricemath_datelogic::week::{WeekOneRule, WeekRules};

/// The operations of this family.
pub const OPERATIONS: Operations = &[
    ("calendar.week-pairs", week_pairs as Handler),
    ("calendar.week-starts", week_starts as Handler),
];

fn int(value: i64) -> Json {
    Json::Int(value)
}

fn done(result: Result<Json, Error>) -> Outcome {
    match result {
        Ok(value) => Outcome::Value(value),
        Err(error) => Outcome::from_error(error),
    }
}

/// The answer `{"rejected": true}` of the edge and sequence operations.
pub fn rejected() -> Json {
    Json::Object(vec![("rejected".to_owned(), Json::Bool(true))])
}

fn object(name: &str, value: Json) -> Json {
    Json::Object(vec![(name.to_owned(), value)])
}

/// A whole number of a request. Only a JSON integer is accepted.
pub fn whole(value: &Json) -> Result<i64, Error> {
    match value {
        Json::Int(n) => Ok(*n),
        _ => Err(Error::SetNonNumericField),
    }
}

/// The first weekday of a setting: an integer 1 to 7.
pub fn weekday_setting(value: &Json) -> Result<i64, Error> {
    match value {
        Json::Int(n @ 1..=7) => Ok(*n),
        _ => Err(Error::SetUnknownOption),
    }
}

/// The week configuration of a request with `first_day` and `rule`.
fn rules_of(request: &Json) -> Result<WeekRules, Error> {
    let first = match request.get("first_day") {
        Some(value) => weekday_setting(value)?,
        None => 1,
    };
    let rule = match request.get("rule") {
        Some(Json::Text(text)) => WeekOneRule::parse(text)?,
        None => WeekOneRule::January(4),
        Some(_) => return Err(Error::SetUnknownOption),
    };
    WeekRules::new(first, rule)
}

/// The list member `name` of a request.
fn list<'a>(request: &'a Json, name: &str) -> Result<&'a [Json], Error> {
    request
        .get(name)
        .and_then(Json::as_list)
        .ok_or(Error::SetInvalidArguments)
}

/// A date of three JSON values in the order year, month, day.
pub fn date_of(fields: &[Json]) -> Result<(i64, i64, i64), Error> {
    let at = |index: usize| fields.get(index).ok_or(Error::SetInvalidArguments);
    Ok((
        super::calendar::year(at(0)?)?,
        whole(at(1)?)?,
        whole(at(2)?)?,
    ))
}

fn date_json((y, m, d): (i64, i64, i64)) -> Json {
    Json::List(vec![int(y), int(m), int(d)])
}

fn pair_json((a, b): (i64, i64)) -> Json {
    Json::List(vec![int(a), int(b)])
}

fn week_pairs(request: &Json) -> Outcome {
    done((|| {
        let rules = rules_of(request)?;
        let mut matrix = Vec::new();
        for year_value in list(request, "years")? {
            let year = super::calendar::year(year_value)?;
            let mut row = Vec::new();
            for date in list(request, "dates")? {
                let (month, day) = match date.as_list() {
                    Some([m, d]) => (whole(m)?, whole(d)?),
                    _ => return Err(Error::SetInvalidArguments),
                };
                row.push(pair_json(rules.week_pair(year, month, day)?));
            }
            matrix.push(Json::List(vec![int(year), Json::List(row)]));
        }
        Ok(Json::List(matrix))
    })())
}

fn week_starts(request: &Json) -> Outcome {
    done((|| {
        let rules = rules_of(request)?;
        let mut matrix = Vec::new();
        for year_value in list(request, "years")? {
            let year = super::calendar::year(year_value)?;
            let mut row = Vec::new();
            for week_value in list(request, "weeks")? {
                let week = whole(week_value)?;
                let (y, m, d) = rules.week_start(year, week)?;
                row.push(Json::List(vec![int(week), int(y), int(m), int(d)]));
            }
            matrix.push(Json::List(vec![int(year), Json::List(row)]));
        }
        Ok(Json::List(matrix))
    })())
}

// ---- shared with week-counts -------------------------------------------------------------

/// `calendar.week-counts`: the weeks of each year, asked two times.
pub fn week_counts(request: &Json) -> Outcome {
    done((|| {
        let rules = rules_of(request)?;
        let mut counts = Vec::new();
        for year_value in list(request, "years")? {
            counts.push(int(rules.weeks_in_year(super::calendar::year(year_value)?)?));
        }
        Ok(Json::Object(vec![
            ("first".to_owned(), Json::List(counts.clone())),
            ("repeated".to_owned(), Json::List(counts)),
        ]))
    })())
}

/// The fields of a date text `YYYY-MM-DD`.
fn parse_iso_date(text: &str) -> Result<(i64, i64, i64), Error> {
    let parts: Vec<&str> = text.split('-').collect();
    let [y, m, d] = parts.as_slice() else {
        return Err(Error::ParseUnrecognized);
    };
    let field = |s: &str| s.parse::<i64>().map_err(|_| Error::ParseUnrecognized);
    Ok((field(y)?, field(m)?, field(d)?))
}

/// `calendar.week-of-date`: the week number of dates inside the year of each date.
pub fn week_of_date(request: &Json) -> Outcome {
    done((|| {
        let rules = rules_of(request)?;
        let mut numbers = Vec::new();
        for date in list(request, "dates")? {
            let text = date.as_text().ok_or(Error::ParseUnrecognized)?;
            let (y, m, d) = parse_iso_date(text)?;
            let n = rules.week_in_calendar_year(y, m, d)?;
            numbers.push(Json::List(vec![int(n), int(n)]));
        }
        Ok(Json::Object(vec![
            ("numbers".to_owned(), Json::List(numbers)),
            ("unset".to_owned(), Json::Null),
        ]))
    })())
}

// ---- sequences ---------------------------------------------------------------------------

/// Applies a setting `[name, value]` to the configuration, or returns the error.
fn apply_setting(rules: &WeekRules, setting: &[Json]) -> Result<WeekRules, Error> {
    let name = match setting.first() {
        Some(Json::Text(name)) => name.to_ascii_lowercase(),
        _ => return Err(Error::SetUnknownOption),
    };
    let value = setting.get(1).ok_or(Error::SetUnknownOption)?;
    match name.as_str() {
        "firstweekday" => rules.with_first_weekday(weekday_setting(value)?),
        "weekonerule" => match value {
            Json::Text(text) => {
                WeekRules::new(i64::from(rules.first_weekday()), WeekOneRule::parse(text)?)
            }
            _ => Err(Error::SetUnknownOption),
        },
        _ => Err(Error::SetUnknownOption),
    }
}

/// The year of a step argument, and the year field of the answer: a number with a fraction is
/// given back as it is (`Some`).
fn step_year(arguments: &[Json]) -> Result<(i64, Option<Json>), Error> {
    let value = arguments.first().ok_or(Error::SetInvalidArguments)?;
    let year = super::calendar::year(value)?;
    match value {
        Json::Float(_) => Ok((year, Some(value.clone()))),
        _ => Ok((year, None)),
    }
}

fn step_answer(rules: &WeekRules, kind: &str, arguments: &[Json]) -> Result<Json, Error> {
    let (year, year_field) = step_year(arguments)?;
    match kind {
        "count" => Ok(object("count", int(rules.weeks_in_year(year)?))),
        _ => {
            let (y, m, d) = rules.week_year_start(year)?;
            Ok(object(
                "fields",
                Json::List(vec![year_field.unwrap_or_else(|| int(y)), int(m), int(d)]),
            ))
        }
    }
}

/// `calendar.week-count-sequence` and `calendar.week-start-sequence`: one service for all steps.
pub fn sequence(request: &Json) -> Outcome {
    done((|| {
        let mut rules = WeekRules::default();
        let mut records = Vec::new();
        for step in list(request, "steps")? {
            let kind = step
                .get("kind")
                .and_then(Json::as_text)
                .ok_or(Error::SetInvalidArguments)?;
            let record = if kind == "configure" {
                let setting = step.get("setting").and_then(Json::as_list).unwrap_or(&[]);
                let accepted = apply_setting(&rules, setting).map(|next| rules = next);
                let outcome = if accepted.is_ok() {
                    "accepted"
                } else {
                    "rejected"
                };
                object("outcome", Json::Text(outcome.to_owned()))
            } else {
                let arguments = step.get("arguments").and_then(Json::as_list).unwrap_or(&[]);
                step_answer(&rules, kind, arguments).unwrap_or_else(|_| rejected())
            };
            records.push(record);
        }
        Ok(Json::List(records))
    })())
}

// ---- edges -------------------------------------------------------------------------------

fn value_of(result: Result<Json, Error>) -> Outcome {
    Outcome::Value(match result {
        Ok(value) => object("value", value),
        Err(_) => rejected(),
    })
}

fn forward(rules: &WeekRules, fields: &[Json]) -> Result<Json, Error> {
    let (y, m, d) = date_of(fields)?;
    Ok(pair_json(rules.week_pair(y, m, d)?))
}

fn inverse(rules: &WeekRules, week_year: &Json, week: &Json) -> Result<Json, Error> {
    let year = super::calendar::year(week_year)?;
    Ok(date_json(rules.week_start(year, whole(week)?)?))
}

/// `calendar.week-edge`: forward and inverse requests with the default rules.
pub fn week_edge(request: &Json) -> Outcome {
    let rules = WeekRules::default();
    let arguments = request
        .get("arguments")
        .and_then(Json::as_list)
        .unwrap_or(&[]);
    let shape = request.get("shape").and_then(Json::as_text).unwrap_or("");
    value_of(match shape {
        "forward" => request
            .get("argument_value")
            .and_then(Json::as_list)
            .ok_or(Error::SetInvalidArguments)
            .and_then(|fields| forward(&rules, fields)),
        "inverse" => match arguments {
            [year, week] => inverse(&rules, year, week),
            _ => Err(Error::SetInvalidArguments),
        },
        _ => match arguments {
            [Json::List(fields)] => forward(&rules, fields),
            [year, week] => inverse(&rules, year, week),
            _ => Err(Error::SetInvalidArguments),
        },
    })
}

/// `calendar.week-setting`: change one setting and report the week of 2040-01-01.
pub fn week_setting(request: &Json) -> Outcome {
    let mut rules = WeekRules::default();
    let mut rule_text = "jan4".to_owned();
    let name = request.get("setting").and_then(Json::as_text).unwrap_or("");
    let shape = request
        .get("value_shape")
        .and_then(Json::as_text)
        .unwrap_or("value");
    if let (Some(value), "value") = (request.get("value"), shape) {
        let setting = [Json::Text(name.to_owned()), value.clone()];
        if let Ok(next) = apply_setting(&rules, &setting) {
            rules = next;
            if let (Json::Text(text), true) = (value, name.eq_ignore_ascii_case("weekonerule")) {
                rule_text.clone_from(text);
            }
        }
    }
    done((|| {
        let control = rules.week_pair(2040, 1, 1)?;
        Ok(Json::Object(vec![
            (
                "after".to_owned(),
                Json::Object(vec![
                    (
                        "first_day".to_owned(),
                        int(i64::from(rules.first_weekday())),
                    ),
                    ("week_one_rule".to_owned(), Json::Text(rule_text)),
                ]),
            ),
            ("control_week".to_owned(), pair_json(control)),
        ]))
    })())
}

/// `calendar.week-number-override`: the week number of a date with an explicit first weekday.
/// An omitted, absent or empty override uses the configured first weekday; an invalid one is
/// rejected.
pub fn week_number_override(request: &Json) -> Outcome {
    done((|| {
        let rule = match request.get("rule") {
            Some(Json::Text(text)) => WeekOneRule::parse(text)?,
            _ => return Err(Error::SetUnknownOption),
        };
        let configured = request
            .get("configured_first")
            .ok_or(Error::SetUnknownOption)
            .and_then(weekday_setting)?;
        // A value that is not 1 to 7 is rejected (decision of 2026-12-25); an omitted or empty
        // override uses the configured first weekday.
        let override_value = match request.get("override_shape").and_then(Json::as_text) {
            Some("value") => match request.get("first_weekday") {
                None | Some(Json::Null) => None,
                Some(Json::Text(text)) if text.is_empty() => None,
                Some(value) => Some(weekday_setting(value)?),
            },
            _ => None,
        };
        let rules = WeekRules::new(override_value.unwrap_or(configured), rule)?;
        let fields = request
            .get("civil_date")
            .and_then(Json::as_list)
            .ok_or(Error::SetInvalidArguments)?;
        let (y, m, d) = date_of(fields)?;
        Ok(int(rules.week_in_calendar_year(y, m, d)?))
    })())
}

//! Operations of the family `calendar` and the shared calendar request code.
//!
//! `calendar.call` (`spec/PROTOCOL.md`, section 2.1) is used by the families `calendar-lengths`,
//! `epoch`, `leap-years` and `weekdays`. This file only turns JSON arguments into numbers, calls
//! the library and turns the result into JSON.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::{Error, calendar};

/// The year of the fixed clock of the protocol (`2040-02-28 10:20:30`).
const CLOCK_YEAR: i64 = 2040;

/// The operations of this family.
pub const OPERATIONS: Operations = &[("calendar.call", call as Handler)];

/// A number of a request: a whole number, a number with a fraction (cut to its whole part), or
/// a decimal text. Any other value is rejected.
fn number(value: &Json) -> Result<i64, Error> {
    match value {
        Json::Int(n) => Ok(*n),
        Json::Float(f) => whole(*f),
        Json::Text(text) => match text.parse::<i64>() {
            Ok(n) => Ok(n),
            Err(_) => text
                .parse::<f64>()
                .map_err(|_| Error::SetNonNumericField)
                .and_then(whole),
        },
        _ => Err(Error::SetNonNumericField),
    }
}

fn whole(value: f64) -> Result<i64, Error> {
    if value.is_finite() && value.abs() < 1e15 {
        Ok(value.trunc() as i64)
    } else {
        Err(Error::SetInvalidArguments)
    }
}

/// A year of a request. A text of exactly two digits is a short year.
pub fn year(value: &Json) -> Result<i64, Error> {
    if let Json::Text(text) = value {
        if text.len() == 2 && text.bytes().all(|b| b.is_ascii_digit()) {
            return calendar::expand_short_year(number(value)?, CLOCK_YEAR);
        }
        if text.is_empty() || text.trim() != text.as_str() {
            return Err(Error::SetNonNumericField);
        }
    }
    number(value)
}

/// Argument `index`, or a rejection when the list is too short.
pub fn argument(args: &[Json], index: usize) -> Result<&Json, Error> {
    args.get(index).ok_or(Error::SetInvalidArguments)
}

/// The fields of one date from three values: year, month, day.
fn date_fields(year_value: &Json, month: &Json, day: &Json) -> Result<(i64, i64, i64), Error> {
    Ok((year(year_value)?, number(month)?, number(day)?))
}

fn done(result: Result<Json, Error>) -> Outcome {
    match result {
        Ok(value) => Outcome::Value(value),
        Err(error) => Outcome::from_error(error),
    }
}

fn int(value: impl Into<i64>) -> Json {
    Json::Int(value.into())
}

/// The date fields of a weekday or day-number request of either profile.
fn civil_args<'a>(profile: &str, args: &'a [Json]) -> Result<[&'a Json; 3], Error> {
    if profile == "calendar" {
        let list = argument(args, 0)?
            .as_list()
            .ok_or(Error::SetInvalidArguments)?;
        Ok([argument(list, 0)?, argument(list, 1)?, argument(list, 2)?])
    } else {
        Ok([argument(args, 2)?, argument(args, 0)?, argument(args, 1)?])
    }
}

/// Six epoch fields from a request: a list for the calendar profile, six values otherwise.
fn clock_args(profile: &str, args: &[Json]) -> Result<[i64; 6], Error> {
    let list: &[Json] = if profile == "calendar" {
        argument(args, 0)?
            .as_list()
            .ok_or(Error::SetInvalidArguments)?
    } else {
        args
    };
    let (y, m, d) = if profile == "calendar" {
        (argument(list, 0)?, argument(list, 1)?, argument(list, 2)?)
    } else {
        (argument(list, 2)?, argument(list, 0)?, argument(list, 1)?)
    };
    let (y, m, d) = date_fields(y, m, d)?;
    Ok([
        y,
        m,
        d,
        number(argument(list, 3)?)?,
        number(argument(list, 4)?)?,
        number(argument(list, 5)?)?,
    ])
}

/// The UTC fields of seconds, with a fraction of a second when the request has one.
fn fields_of_seconds(value: &Json) -> Result<Json, Error> {
    let (whole_seconds, fraction) = match value {
        Json::Float(f) if f.is_finite() && f.abs() < 1e15 => {
            let floor = f.floor();
            (floor as i64, f - floor)
        }
        other => (number(other)?, 0.0),
    };
    let f = calendar::civil_from_epoch(whole_seconds)?;
    let mut out: Vec<Json> = f.iter().map(|&n| Json::Int(n)).collect();
    if fraction != 0.0 {
        out[5] = Json::Float(f[5] as f64 + fraction);
    }
    Ok(Json::List(out))
}

fn run(function: &str, profile: &str, args: &[Json]) -> Result<Json, Error> {
    match function {
        "leap-year" => Ok(int(calendar::is_leap_year(year(argument(args, 0)?)?))),
        "days-in-year" => Ok(int(calendar::days_in_year(year(argument(args, 0)?)?))),
        "days-in-month" => {
            let (y, m) = if profile == "calendar" {
                (0, 1)
            } else {
                (1, 0)
            };
            let y = year(argument(args, y)?)?;
            Ok(int(calendar::days_in_month(
                y,
                number(argument(args, m)?)?,
            )?))
        }
        "days-in-all-months" => {
            let lengths = calendar::days_in_all_months(year(argument(args, 0)?)?);
            Ok(Json::List(lengths.iter().map(|&n| int(n)).collect()))
        }
        "weekday" => {
            let [y, m, d] = civil_args(profile, args)?;
            let (y, m, d) = date_fields(y, m, d)?;
            Ok(int(calendar::weekday(y, m, d)?))
        }
        "epoch-seconds"
            if profile == "calendar" && !matches!(args.first(), Some(Json::List(_))) =>
        {
            fields_of_seconds(argument(args, 0)?)
        }
        "epoch-seconds" | "epoch-seconds-utc" => {
            let [y, m, d, h, i, s] = clock_args(profile, args)?;
            Ok(Json::Int(calendar::epoch_seconds(y, m, d, h, i, s)?))
        }
        _ => Err(Error::SetUnknownOption),
    }
}

/// Answers one `calendar.call` request.
pub fn call(request: &Json) -> Outcome {
    let text = |name: &str| request.get(name).and_then(Json::as_text);
    let (Some(function), Some(profile)) = (text("function"), text("profile")) else {
        return Outcome::NotImplemented;
    };
    let args = request.get("args").and_then(Json::as_list).unwrap_or(&[]);
    if !matches!(
        function,
        "leap-year"
            | "days-in-year"
            | "days-in-month"
            | "days-in-all-months"
            | "weekday"
            | "epoch-seconds"
            | "epoch-seconds-utc"
    ) {
        return Outcome::NotImplemented;
    }
    done(run(function, profile, args))
}

/// The answer of the operation `calendar.is-leap-year`.
pub fn is_leap_year(request: &Json) -> Outcome {
    let profile = request
        .get("profile")
        .and_then(Json::as_text)
        .unwrap_or("calendar");
    let value = request.get("year").cloned().unwrap_or(Json::Null);
    done(run("leap-year", profile, &[value]))
}

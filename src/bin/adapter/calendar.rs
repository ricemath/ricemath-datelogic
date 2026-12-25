//! Operations of the family `calendar` and the shared calendar request code.
//!
//! `calendar.call` (`spec/PROTOCOL.md`, section 2.1) is used by the families `calendar-lengths`,
//! `epoch`, `leap-years` and `weekdays`. This file only turns JSON arguments into numbers, calls
//! the library and turns the result into JSON.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::parse::short_year;
use ricemath_datelogic::settings::{Context, ShortYearRule};
use ricemath_datelogic::week::{WeekOneRule, WeekRules};
use ricemath_datelogic::{Error, calendar};

/// The year of the fixed clock of the protocol (`2040-02-28 10:20:30`).
const CLOCK_YEAR: i64 = 2040;

/// The operations of this family.
pub const OPERATIONS: Operations = &[("calendar.call", call as Handler)];

/// A number of a request: a whole number, a number without a fraction, or a decimal text of a
/// whole number. A fraction is rejected (decision of 2026-12-25), also any other value.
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
    if value.is_finite() && value.abs() < 1e15 && value.fract() == 0.0 {
        Ok(value.trunc() as i64)
    } else {
        Err(Error::SetInvalidArguments)
    }
}

/// A year of a request. A text of exactly two digits is a short year.
pub fn year(value: &Json) -> Result<i64, Error> {
    year_with(value, ShortYearRule::Window(89))
}

/// A year of a request under a short-year rule.
fn year_with(value: &Json, rule: ShortYearRule) -> Result<i64, Error> {
    if let Json::Text(text) = value {
        if text.len() == 2 && text.bytes().all(|b| b.is_ascii_digit()) {
            return Ok(short_year(number(value)?, rule, CLOCK_YEAR));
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

/// A number that may have a fraction: a number or a decimal text.
fn decimal(value: &Json) -> Result<f64, Error> {
    let parsed = match value {
        Json::Int(n) => Some(*n as f64),
        Json::Float(f) => Some(*f),
        Json::Text(text) => text.parse::<f64>().ok(),
        _ => None,
    };
    parsed
        .filter(|f| f.is_finite() && f.abs() < 1e15)
        .ok_or(Error::SetNonNumericField)
}

/// A field of a validation request. A number or a decimal text must be a whole number. With
/// `cut` a fraction is cut off and the text can have white space around it.
fn check_field(value: &Json, cut: bool) -> Option<i64> {
    match value {
        Json::Int(n) => Some(*n),
        Json::Float(f) if f.is_finite() && f.abs() < 1e15 && f.fract() == 0.0 => {
            Some(f.trunc() as i64)
        }
        Json::Text(text) => {
            let text = if cut { text.trim() } else { text.as_str() };
            text.parse::<i64>().ok()
        }
        _ => None,
    }
}

/// The first `count` fields of a validation request as numbers; `None` for a bad field or a
/// list that is too short. Extra fields are ignored.
fn check_fields(args: &[Json], count: usize) -> Option<Vec<i64>> {
    let list = args.first()?.as_list()?;
    if list.len() < count {
        return None;
    }
    list.iter()
        .take(count)
        .enumerate()
        .map(|(index, value)| check_field(value, index == 0 && count == 6))
        .collect()
}

/// 1 or 0 for a validation request.
fn validity(function: &str, args: &[Json]) -> Json {
    let valid = match function {
        "validate-date" => check_fields(args, 6)
            .is_some_and(|f| calendar::is_valid_date_time(f[0], f[1], f[2], f[3], f[4], f[5])),
        _ => check_fields(args, 3).is_some_and(|f| calendar::is_valid_clock(f[0], f[1], f[2])),
    };
    int(i64::from(valid))
}

/// The ordinal within the year, with the fraction of the day when the request has clock fields.
fn day_of_year(profile: &str, args: &[Json]) -> Result<Json, Error> {
    let list: &[Json] = if profile == "calendar" {
        argument(args, 0)?
            .as_list()
            .ok_or(Error::SetInvalidArguments)?
    } else {
        args
    };
    let [y, m, d] = civil_args(profile, args)?;
    let (y, m, d) = date_fields(y, m, d)?;
    let ordinal = calendar::day_of_year(y, m, d)?;
    if list.len() <= 3 {
        return Ok(int(ordinal));
    }
    let (h, i, s) = (
        decimal(argument(list, 3)?)?,
        decimal(argument(list, 4)?)?,
        decimal(argument(list, 5)?)?,
    );
    let clock_ok = (0.0..24.0).contains(&h) && (0.0..60.0).contains(&i) && (0.0..60.0).contains(&s);
    if !clock_ok {
        return Err(Error::SetInvalidTimeArgument);
    }
    Ok(Json::Float(
        f64::from(ordinal) + (h * 3600.0 + i * 60.0 + s) / 86_400.0,
    ))
}

/// The civil fields of an ordinal within a year. A fraction of the day gives clock fields;
/// seconds have two decimal places. The text profile always gives six fields.
fn date_of_ordinal(profile: &str, args: &[Json]) -> Result<Json, Error> {
    let y = year(argument(args, 0)?)?;
    let ordinal = decimal(argument(args, 1)?)?;
    if ordinal < 1.0 {
        return Err(Error::SetInvalidArguments);
    }
    let whole_day = ordinal.floor();
    let (month, day) = calendar::date_of_ordinal(y, whole_day as i64)?;
    let mut fields = vec![int(y), int(month), int(day)];
    let fraction = ordinal - whole_day;
    if fraction != 0.0 || profile != "calendar" {
        // Hundredths of a second since midnight, kept inside the day.
        let hundredths = ((fraction * 8_640_000.0).round() as i64).min(8_639_999);
        let seconds = hundredths / 100;
        let part = hundredths % 100;
        fields.extend([int(seconds / 3600), int(seconds % 3600 / 60)]);
        fields.push(if part == 0 {
            int(seconds % 60)
        } else {
            Json::Float((seconds % 60) as f64 + part as f64 / 100.0)
        });
    }
    Ok(Json::List(fields))
}

/// The date of the nth weekday, or `null`.
fn nth_weekday(args: &[Json]) -> Result<Json, Error> {
    let y = year(argument(args, 0)?)?;
    let n = number(argument(args, 1)?)?;
    let weekday = number(argument(args, 2)?)?;
    let month = match args.get(3) {
        None | Some(Json::Null) => None,
        Some(value) => Some(number(value)?).filter(|&m| m != 0),
    };
    Ok(match calendar::nth_weekday(y, n, weekday, month)? {
        Some((y, m, d)) => Json::List(vec![int(y), int(m), int(d)]),
        None => Json::Null,
    })
}

/// The week rules of the optional members `first_weekday` and `week_one_rule` of a request.
fn week_rules(request: &Json) -> Result<WeekRules, Error> {
    let first = match request.get("first_weekday") {
        None | Some(Json::Null) => 1,
        Some(Json::Int(n @ 1..=7)) => *n,
        Some(_) => return Err(Error::SetUnknownOption),
    };
    let rule = match request.get("week_one_rule") {
        None | Some(Json::Null) => WeekOneRule::January(4),
        Some(Json::Text(text)) => WeekOneRule::parse(text)?,
        Some(_) => return Err(Error::SetUnknownOption),
    };
    WeekRules::new(first, rule)
}

/// The day number of a date, or the date of a day number.
fn day_number(profile: &str, args: &[Json]) -> Result<Json, Error> {
    if profile == "calendar" {
        match argument(args, 0)? {
            Json::List(_) => {
                let [y, m, d] = civil_args(profile, args)?;
                let (y, m, d) = date_fields(y, m, d)?;
                Ok(int(calendar::day_number(y, m, d)?))
            }
            other => {
                let (y, m, d) = calendar::date_of_day_number(number(other)?)?;
                Ok(Json::List(vec![int(y), int(m), int(d)]))
            }
        }
    } else {
        let [y, m, d] = civil_args(profile, args)?;
        let (y, m, d) = date_fields(y, m, d)?;
        Ok(int(calendar::day_number(y, m, d)?))
    }
}

fn run(
    function: &str,
    profile: &str,
    args: &[Json],
    rules: &Result<WeekRules, Error>,
    short: ShortYearRule,
) -> Result<Json, Error> {
    match function {
        "day-number" => day_number(profile, args),
        "week-year-start" => {
            let (y, m, d) = (*rules)?.week_year_start(year(argument(args, 0)?)?)?;
            Ok(Json::List(vec![int(y), int(m), int(d)]))
        }
        "weeks-in-year" => Ok(int((*rules)?.weeks_in_year(year(argument(args, 0)?)?)?)),
        "leap-year" => {
            // A fraction of a leap-year request is cut: a deliberate convention.
            let value = match argument(args, 0)? {
                Json::Float(f) if f.is_finite() => Json::Float(f.trunc()),
                other => other.clone(),
            };
            Ok(int(calendar::is_leap_year(year_with(&value, short)?)))
        }
        "days-in-year" => Ok(int(calendar::days_in_year(year_with(
            argument(args, 0)?,
            short,
        )?))),
        "days-in-month" => {
            let (y, m) = if profile == "calendar" {
                (0, 1)
            } else {
                (1, 0)
            };
            let y = year_with(argument(args, y)?, short)?;
            Ok(int(calendar::days_in_month(
                y,
                number(argument(args, m)?)?,
            )?))
        }
        "days-in-all-months" => {
            let lengths = calendar::days_in_all_months(year_with(argument(args, 0)?, short)?);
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
        "validate-date" | "validate-time" => Ok(validity(function, args)),
        "day-of-year" => day_of_year(profile, args),
        "date-of-ordinal" => date_of_ordinal(profile, args),
        "nth-weekday" => nth_weekday(args),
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
            | "validate-date"
            | "validate-time"
            | "day-of-year"
            | "date-of-ordinal"
            | "nth-weekday"
            | "day-number"
            | "week-year-start"
            | "weeks-in-year"
    ) {
        return Outcome::NotImplemented;
    }
    let result = short_year_rule(request)
        .and_then(|short| run(function, profile, args, &week_rules(request), short));
    if function == "nth-weekday" {
        // The step of the family reads `value` of every answer, also of a rejection.
        if let Err(error) = result {
            return Outcome::RejectedWithEmptyValue(error.code().to_owned());
        }
    }
    done(result)
}

/// The short-year rule of the optional member `short_year` of a request.
fn short_year_rule(request: &Json) -> Result<ShortYearRule, Error> {
    let text = match request.get("short_year") {
        None | Some(Json::Null) => return Ok(ShortYearRule::Window(89)),
        Some(Json::Text(text)) => text.clone(),
        Some(Json::Int(n)) => n.to_string(),
        Some(_) => return Err(Error::SetUnknownOption),
    };
    let mut context = Context::new();
    context.set("shortyearrule", &text)?;
    Ok(context.short_year_rule())
}

/// The answer of the operation `calendar.is-leap-year`.
pub fn is_leap_year(request: &Json) -> Outcome {
    let profile = request
        .get("profile")
        .and_then(Json::as_text)
        .unwrap_or("calendar");
    let value = request.get("year").cloned().unwrap_or(Json::Null);
    done(run(
        "leap-year",
        profile,
        &[value],
        &WeekRules::new(1, WeekOneRule::January(4)),
        ShortYearRule::Window(89),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(function: &str, profile: &str, args: &str) -> String {
        let args = Json::parse(args).unwrap();
        let list = args.as_list().unwrap();
        match run(
            function,
            profile,
            list,
            &WeekRules::new(1, WeekOneRule::January(4)),
            ShortYearRule::Window(89),
        ) {
            Ok(value) => value.to_string(),
            Err(error) => error.code().to_owned(),
        }
    }

    #[test]
    fn bad_inputs_of_the_new_functions_are_rejected_without_a_panic() {
        assert_eq!(
            ask("day-of-year", "calendar", "[[2039,2,29]]"),
            "set/invalid-date"
        );
        assert_eq!(
            ask("date-of-ordinal", "calendar", "[2040,0]"),
            "set/invalid-arguments"
        );
        assert_eq!(
            ask("date-of-ordinal", "calendar", "[2040,1e300]"),
            "set/non-numeric-field"
        );
        assert_eq!(
            ask("nth-weekday", "calendar", "[2041,0,3,5]"),
            "set/invalid-arguments"
        );
        assert_eq!(
            ask("nth-weekday", "calendar", "[]"),
            "set/invalid-arguments"
        );
        assert_eq!(
            ask("nth-weekday", "calendar", "[\"x\",1,1]"),
            "set/non-numeric-field"
        );
        assert_eq!(ask("validate-date", "calendar", "[null]"), "0");
        assert_eq!(ask("validate-time", "calendar", "[[1.5,0,0]]"), "0");
        assert_eq!(
            ask("validate-time", "calendar", "[[\"24\",\"00\",\"00\"]]"),
            "1"
        );
    }

    #[test]
    fn day_numbers_and_week_years_reject_bad_input_without_a_panic() {
        assert_eq!(
            ask("day-number", "calendar", "[[2039,2,29]]"),
            "set/invalid-date"
        );
        assert_eq!(
            ask("day-number", "calendar", "[1e300]"),
            "set/invalid-arguments"
        );
        assert_eq!(
            ask("day-number", "calendar", "[null]"),
            "set/non-numeric-field"
        );
        assert_eq!(ask("day-number", "calendar", "[]"), "set/invalid-arguments");
        assert_eq!(
            ask("week-year-start", "calendar", "[]"),
            "set/invalid-arguments"
        );
        assert_eq!(
            ask("week-year-start", "calendar", "[\"x\"]"),
            "set/non-numeric-field"
        );
        assert_eq!(
            ask("weeks-in-year", "calendar", "[null]"),
            "set/non-numeric-field"
        );
        assert!(ask("week-year-start", "calendar", "[99999999999]").starts_with("set/"));
    }

    #[test]
    fn day_numbers_go_both_ways() {
        assert_eq!(ask("day-number", "calendar", "[[1970,1,1]]"), "719163");
        assert_eq!(ask("day-number", "calendar", "[719163]"), "[1970,1,1]");
        assert_eq!(ask("day-number", "text", "[12,31,9999]"), "3652059");
    }

    #[test]
    fn fractional_ordinals_give_clock_fields() {
        assert_eq!(
            ask("date-of-ordinal", "calendar", "[2040,1.5]"),
            "[2040,1,1,12,0,0]"
        );
        assert_eq!(
            ask("date-of-ordinal", "text", "[2039,365]"),
            "[2039,12,31,0,0,0]"
        );
    }

    #[test]
    fn a_fraction_in_a_length_or_nth_weekday_request_is_rejected() {
        assert_eq!(
            ask("days-in-year", "calendar", "[2040.5]"),
            "set/invalid-arguments"
        );
        assert_eq!(
            ask("days-in-month", "calendar", "[2040,2.5]"),
            "set/invalid-arguments"
        );
        assert_eq!(
            ask("nth-weekday", "calendar", "[2040,1.5,2,4]"),
            "set/invalid-arguments"
        );
        assert_eq!(ask("days-in-year", "calendar", "[2040.0]"), "366");
    }

    #[test]
    fn a_fraction_of_a_leap_year_request_is_cut() {
        assert_eq!(ask("leap-year", "calendar", "[2000.5]"), "1");
    }

    #[test]
    fn the_century_rule_sets_the_year_of_a_short_year_text() {
        let args = Json::parse("[\"00\"]").unwrap();
        let rules = WeekRules::new(1, WeekOneRule::January(4));
        let run_with = |rule| {
            run(
                "days-in-year",
                "calendar",
                args.as_list().unwrap(),
                &rules,
                rule,
            )
        };
        assert_eq!(
            run_with(ShortYearRule::Century(19)).unwrap().to_string(),
            "365"
        );
        assert_eq!(
            run_with(ShortYearRule::Century(20)).unwrap().to_string(),
            "366"
        );
    }
}

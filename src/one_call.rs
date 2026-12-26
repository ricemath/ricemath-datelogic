//! Rules of the one-call functions of the text profile: functions that take text and give text.
//!
//! The functions here hold the decisions that do not depend on a date parser: how interval text
//! is read and converted, which calculation mode a call selects, and which modes an interval
//! accepts. Anything outside the permitted forms gives a typed error and never a panic.

use crate::arithmetic::CalcMode;
use crate::interval::{Interval, Kind, Mode, ParseOptions, Schedule};
use crate::{Error, Result};

/// Reads interval text and converts it to a type. `convert` `None` keeps the type of the text;
/// an empty name converts to the approximate type; a type name is read without regard to letter
/// case.
///
/// # Errors
/// A parse error when the text is no interval, and [`Error::SetInvalidArguments`] for an unknown
/// type name.
///
/// # References
///
/// - Method: `docs/methods/one_call.md#read_interval` (definition).
/// - Sources: none needed; see the method section.
pub fn read_interval(text: &str, convert: Option<&str>, schedule: &Schedule) -> Result<Interval> {
    convert_named(
        Interval::parse(text, &ParseOptions::default(), schedule)?,
        convert,
        schedule,
    )
}

/// Converts an interval to the type of a name, as [`read_interval`] does.
///
/// # Errors
/// [`Error::SetInvalidArguments`] for an unknown type name.
///
/// # References
///
/// - Method: `docs/methods/one_call.md#convert_named` (definition).
/// - Sources: none needed; see the method section.
pub fn convert_named(
    value: Interval,
    convert: Option<&str>,
    schedule: &Schedule,
) -> Result<Interval> {
    let kind = match convert {
        None => return Ok(value),
        Some("") => Kind::Approx,
        Some(name) => Kind::from_name(name).ok_or(Error::SetInvalidArguments)?,
    };
    Ok(value.convert(kind, schedule))
}

/// Reads an interval from the start of a list of words. The longest list of first words that is
/// an interval is used. The second part of the answer is the text of the words that are left.
///
/// # Errors
/// The parse error of the whole list when no first part of it is an interval.
///
/// # References
///
/// - Method: `docs/methods/one_call.md#read_interval_words` (definition).
/// - Sources: none needed; see the method section.
pub fn read_interval_words(words: &[&str], schedule: &Schedule) -> Result<(Interval, String)> {
    let mut first_error = Error::ParseEmpty;
    for used in (1..=words.len()).rev() {
        match Interval::parse(&words[..used].join(" "), &ParseOptions::default(), schedule) {
            Ok(value) => return Ok((value, words[used..].join(" "))),
            Err(error) if used == words.len() => first_error = error,
            Err(_) => {}
        }
    }
    Err(first_error)
}

/// The calculation mode that a call selects for two dates. No argument and `0` select the exact
/// mode, `1` the approximate mode, `2` the business approximate mode and `3` the business mode.
/// A mode name is also accepted.
///
/// # Errors
/// [`Error::CalculateUnusableOperand`] for any other argument.
///
/// # References
///
/// - Method: `docs/methods/one_call.md#date_mode` (definition).
/// - Sources: none needed; see the method section.
pub fn date_mode(argument: Option<&str>) -> Result<CalcMode> {
    match argument {
        None | Some("0") => Ok(CalcMode::Exact),
        Some("1") => Ok(CalcMode::Approx),
        Some("2") => Ok(CalcMode::BusinessApprox),
        Some("3") => Ok(CalcMode::Business),
        Some(name) => {
            CalcMode::from_name(&name.to_ascii_lowercase()).ok_or(Error::CalculateUnusableOperand)
        }
    }
}

/// Checks the mode argument of a call that has intervals. No argument is always accepted. `0`
/// and `1` need intervals of the standard mode, `2` and `3` need intervals of the business mode.
///
/// # Errors
/// [`Error::CalculateUnusableOperand`] when the argument does not agree with the intervals.
///
/// # References
///
/// - Method: `docs/methods/one_call.md#check_interval_mode` (definition).
/// - Sources: none needed; see the method section.
pub fn check_interval_mode(argument: Option<&str>, modes: &[Mode]) -> Result<()> {
    let wanted = match argument {
        None => return Ok(()),
        Some("0" | "1") => Mode::Standard,
        Some("2" | "3") => Mode::Business,
        Some(_) => return Err(Error::CalculateUnusableOperand),
    };
    if modes.iter().all(|m| *m == wanted) {
        Ok(())
    } else {
        Err(Error::CalculateUnusableOperand)
    }
}

/// Checks that an interval can be used in a call. An estimated interval cannot.
///
/// # Errors
/// [`Error::CalculateUnusableOperand`] for an estimated interval.
///
/// # References
///
/// - Method: `docs/methods/one_call.md#check_operand` (definition).
/// - Sources: none needed; see the method section.
pub fn check_operand(interval: &Interval) -> Result<()> {
    if interval.kind() == Kind::Estimated {
        Err(Error::CalculateUnusableOperand)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_type_is_an_error() {
        let s = Schedule::standard_week();
        assert!(read_interval("1 day", Some("bogus"), &s).is_err());
        assert!(read_interval("junk", None, &s).is_err());
        assert!(read_interval_words(&[], &s).is_err());
        assert!(read_interval_words(&["junk"], &s).is_err());
    }

    #[test]
    fn words_keep_the_unused_tail() {
        let s = Schedule::standard_week();
        let (_, rest) = read_interval_words(&["2", "weeks", "ago", "please"], &s).unwrap();
        assert_eq!(rest, "please");
    }

    #[test]
    fn modes_are_checked() {
        assert!(date_mode(Some("9")).is_err());
        assert!(date_mode(Some("odd")).is_err());
        assert!(check_interval_mode(Some("2"), &[Mode::Standard]).is_err());
        assert!(check_interval_mode(Some("2"), &[Mode::Business, Mode::Standard]).is_err());
        assert!(check_interval_mode(Some("x"), &[]).is_err());
        assert!(check_interval_mode(Some("3"), &[Mode::Business]).is_ok());
        assert!(check_interval_mode(None, &[Mode::Standard]).is_ok());
    }
}

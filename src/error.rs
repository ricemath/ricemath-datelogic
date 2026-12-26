//! The error type of the library. Each error has a code `STAGE/REASON`
//! (`spec/PROTOCOL.md`, section 1.6).

use std::fmt;

/// The error of a library function. The variant names the stage and the reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Error {
    /// The code `parse/empty`.
    ParseEmpty,
    /// The code `parse/unrecognized`.
    ParseUnrecognized,
    /// The code `parse/invalid-date`.
    ParseInvalidDate,
    /// The code `parse/invalid-in-zone`.
    ParseInvalidInZone,
    /// The code `parse/unknown-zone`.
    ParseUnknownZone,
    /// The code `parse/wrong-weekday`.
    ParseWrongWeekday,
    /// The code `parse/weekday-not-allowed`.
    ParseWeekdayNotAllowed,
    /// The code `parse/two-times`.
    ParseTwoTimes,
    /// The code `parse/offset-too-large`.
    ParseOffsetTooLarge,
    /// The code `parse/empty-duration`.
    ParseEmptyDuration,
    /// The code `parse/invalid-duration`.
    ParseInvalidDuration,
    /// The code `parse/non-numeric-field`.
    ParseNonNumericField,
    /// The code `parse/invalid-frequency`.
    ParseInvalidFrequency,
    /// The code `date-only/empty`.
    DateOnlyEmpty,
    /// The code `date-only/unrecognized`.
    DateOnlyUnrecognized,
    /// The code `date-only/invalid-date`.
    DateOnlyInvalidDate,
    /// The code `date-only/invalid-in-zone`.
    DateOnlyInvalidInZone,
    /// The code `time-only/empty`.
    TimeOnlyEmpty,
    /// The code `time-only/unrecognized`.
    TimeOnlyUnrecognized,
    /// The code `time-only/invalid-date`.
    TimeOnlyInvalidDate,
    /// The code `time-only/invalid-in-zone`.
    TimeOnlyInvalidInZone,
    /// The code `pattern/empty`.
    PatternEmpty,
    /// The code `pattern/unrecognized`.
    PatternUnrecognized,
    /// The code `pattern/invalid-date`.
    PatternInvalidDate,
    /// The code `pattern/invalid-in-zone`.
    PatternInvalidInZone,
    /// The code `pattern/wrong-weekday`.
    PatternWrongWeekday,
    /// The code `pattern-error/year-twice`.
    PatternErrorYearTwice,
    /// The code `pattern-error/month-twice`.
    PatternErrorMonthTwice,
    /// The code `pattern-error/day-twice`.
    PatternErrorDayTwice,
    /// The code `pattern-error/hour-twice`.
    PatternErrorHourTwice,
    /// The code `pattern-error/minute-twice`.
    PatternErrorMinuteTwice,
    /// The code `pattern-error/second-twice`.
    PatternErrorSecondTwice,
    /// The code `pattern-error/weekday-twice`.
    PatternErrorWeekdayTwice,
    /// The code `pattern-error/meridiem-twice`.
    PatternErrorMeridiemTwice,
    /// The code `pattern-error/zone-twice`.
    PatternErrorZoneTwice,
    /// The code `pattern-error/iso-year-twice`.
    PatternErrorIsoYearTwice,
    /// The code `pattern-error/iso-week-twice`.
    PatternErrorIsoWeekTwice,
    /// The code `pattern-error/sunday-year-twice`.
    PatternErrorSundayYearTwice,
    /// The code `pattern-error/sunday-week-twice`.
    PatternErrorSundayWeekTwice,
    /// The code `pattern-error/date-incomplete`.
    PatternErrorDateIncomplete,
    /// The code `pattern-error/time-incomplete`.
    PatternErrorTimeIncomplete,
    /// The code `pattern-error/iso-week-incomplete`.
    PatternErrorIsoWeekIncomplete,
    /// The code `pattern-error/sunday-week-incomplete`.
    PatternErrorSundayWeekIncomplete,
    /// The code `pattern-error/unknown-zone`.
    PatternErrorUnknownZone,
    /// The code `value/no-value`.
    ValueNoValue,
    /// The code `convert/unknown-zone`.
    ConvertUnknownZone,
    /// The code `convert/invalid-in-zone`.
    ConvertInvalidInZone,
    /// The code `set/invalid-arguments`.
    SetInvalidArguments,
    /// The code `set/invalid-date`.
    SetInvalidDate,
    /// The code `set/invalid-date-argument`.
    SetInvalidDateArgument,
    /// The code `set/invalid-time-argument`.
    SetInvalidTimeArgument,
    /// The code `set/unknown-field`.
    SetUnknownField,
    /// The code `set/unknown-option`.
    SetUnknownOption,
    /// The code `set/unknown-mode`.
    SetUnknownMode,
    /// The code `set/non-numeric-option`.
    SetNonNumericOption,
    /// The code `set/non-numeric-field`.
    SetNonNumericField,
    /// The code `calculate/unusable-operand`.
    CalculateUnusableOperand,
    /// The code `modifiers/unknown-modifier`.
    ModifiersUnknownModifier,
    /// The code `dates/reversed-range`.
    DatesReversedRange,
    /// The code `dates/out-of-range`.
    DatesOutOfRange,
    /// The code `dates/search-limit`.
    DatesSearchLimit,
    /// The code `occurrence/invalid-start`.
    OccurrenceInvalidStart,
    /// The code `occurrence/invalid-end`.
    OccurrenceInvalidEnd,
    /// The code `occurrence/invalid-base`.
    OccurrenceInvalidBase,
}

impl Error {
    /// Every error, in the order of the protocol.
    pub const ALL: &'static [Error] = &[
        Error::ParseEmpty,
        Error::ParseUnrecognized,
        Error::ParseInvalidDate,
        Error::ParseInvalidInZone,
        Error::ParseUnknownZone,
        Error::ParseWrongWeekday,
        Error::ParseWeekdayNotAllowed,
        Error::ParseTwoTimes,
        Error::ParseOffsetTooLarge,
        Error::ParseEmptyDuration,
        Error::ParseInvalidDuration,
        Error::ParseNonNumericField,
        Error::ParseInvalidFrequency,
        Error::DateOnlyEmpty,
        Error::DateOnlyUnrecognized,
        Error::DateOnlyInvalidDate,
        Error::DateOnlyInvalidInZone,
        Error::TimeOnlyEmpty,
        Error::TimeOnlyUnrecognized,
        Error::TimeOnlyInvalidDate,
        Error::TimeOnlyInvalidInZone,
        Error::PatternEmpty,
        Error::PatternUnrecognized,
        Error::PatternInvalidDate,
        Error::PatternInvalidInZone,
        Error::PatternWrongWeekday,
        Error::PatternErrorYearTwice,
        Error::PatternErrorMonthTwice,
        Error::PatternErrorDayTwice,
        Error::PatternErrorHourTwice,
        Error::PatternErrorMinuteTwice,
        Error::PatternErrorSecondTwice,
        Error::PatternErrorWeekdayTwice,
        Error::PatternErrorMeridiemTwice,
        Error::PatternErrorZoneTwice,
        Error::PatternErrorIsoYearTwice,
        Error::PatternErrorIsoWeekTwice,
        Error::PatternErrorSundayYearTwice,
        Error::PatternErrorSundayWeekTwice,
        Error::PatternErrorDateIncomplete,
        Error::PatternErrorTimeIncomplete,
        Error::PatternErrorIsoWeekIncomplete,
        Error::PatternErrorSundayWeekIncomplete,
        Error::PatternErrorUnknownZone,
        Error::ValueNoValue,
        Error::ConvertUnknownZone,
        Error::ConvertInvalidInZone,
        Error::SetInvalidArguments,
        Error::SetInvalidDate,
        Error::SetInvalidDateArgument,
        Error::SetInvalidTimeArgument,
        Error::SetUnknownField,
        Error::SetUnknownOption,
        Error::SetUnknownMode,
        Error::SetNonNumericOption,
        Error::SetNonNumericField,
        Error::CalculateUnusableOperand,
        Error::ModifiersUnknownModifier,
        Error::DatesReversedRange,
        Error::DatesOutOfRange,
        Error::DatesSearchLimit,
        Error::OccurrenceInvalidStart,
        Error::OccurrenceInvalidEnd,
        Error::OccurrenceInvalidBase,
    ];

    /// The code of the error, `STAGE/REASON`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/error.md#error-code` (definition).
    /// - Sources: none needed; see the method section.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Error::ParseEmpty => "parse/empty",
            Error::ParseUnrecognized => "parse/unrecognized",
            Error::ParseInvalidDate => "parse/invalid-date",
            Error::ParseInvalidInZone => "parse/invalid-in-zone",
            Error::ParseUnknownZone => "parse/unknown-zone",
            Error::ParseWrongWeekday => "parse/wrong-weekday",
            Error::ParseWeekdayNotAllowed => "parse/weekday-not-allowed",
            Error::ParseTwoTimes => "parse/two-times",
            Error::ParseOffsetTooLarge => "parse/offset-too-large",
            Error::ParseEmptyDuration => "parse/empty-duration",
            Error::ParseInvalidDuration => "parse/invalid-duration",
            Error::ParseNonNumericField => "parse/non-numeric-field",
            Error::ParseInvalidFrequency => "parse/invalid-frequency",
            Error::DateOnlyEmpty => "date-only/empty",
            Error::DateOnlyUnrecognized => "date-only/unrecognized",
            Error::DateOnlyInvalidDate => "date-only/invalid-date",
            Error::DateOnlyInvalidInZone => "date-only/invalid-in-zone",
            Error::TimeOnlyEmpty => "time-only/empty",
            Error::TimeOnlyUnrecognized => "time-only/unrecognized",
            Error::TimeOnlyInvalidDate => "time-only/invalid-date",
            Error::TimeOnlyInvalidInZone => "time-only/invalid-in-zone",
            Error::PatternEmpty => "pattern/empty",
            Error::PatternUnrecognized => "pattern/unrecognized",
            Error::PatternInvalidDate => "pattern/invalid-date",
            Error::PatternInvalidInZone => "pattern/invalid-in-zone",
            Error::PatternWrongWeekday => "pattern/wrong-weekday",
            Error::PatternErrorYearTwice => "pattern-error/year-twice",
            Error::PatternErrorMonthTwice => "pattern-error/month-twice",
            Error::PatternErrorDayTwice => "pattern-error/day-twice",
            Error::PatternErrorHourTwice => "pattern-error/hour-twice",
            Error::PatternErrorMinuteTwice => "pattern-error/minute-twice",
            Error::PatternErrorSecondTwice => "pattern-error/second-twice",
            Error::PatternErrorWeekdayTwice => "pattern-error/weekday-twice",
            Error::PatternErrorMeridiemTwice => "pattern-error/meridiem-twice",
            Error::PatternErrorZoneTwice => "pattern-error/zone-twice",
            Error::PatternErrorIsoYearTwice => "pattern-error/iso-year-twice",
            Error::PatternErrorIsoWeekTwice => "pattern-error/iso-week-twice",
            Error::PatternErrorSundayYearTwice => "pattern-error/sunday-year-twice",
            Error::PatternErrorSundayWeekTwice => "pattern-error/sunday-week-twice",
            Error::PatternErrorDateIncomplete => "pattern-error/date-incomplete",
            Error::PatternErrorTimeIncomplete => "pattern-error/time-incomplete",
            Error::PatternErrorIsoWeekIncomplete => "pattern-error/iso-week-incomplete",
            Error::PatternErrorSundayWeekIncomplete => "pattern-error/sunday-week-incomplete",
            Error::PatternErrorUnknownZone => "pattern-error/unknown-zone",
            Error::ValueNoValue => "value/no-value",
            Error::ConvertUnknownZone => "convert/unknown-zone",
            Error::ConvertInvalidInZone => "convert/invalid-in-zone",
            Error::SetInvalidArguments => "set/invalid-arguments",
            Error::SetInvalidDate => "set/invalid-date",
            Error::SetInvalidDateArgument => "set/invalid-date-argument",
            Error::SetInvalidTimeArgument => "set/invalid-time-argument",
            Error::SetUnknownField => "set/unknown-field",
            Error::SetUnknownOption => "set/unknown-option",
            Error::SetUnknownMode => "set/unknown-mode",
            Error::SetNonNumericOption => "set/non-numeric-option",
            Error::SetNonNumericField => "set/non-numeric-field",
            Error::CalculateUnusableOperand => "calculate/unusable-operand",
            Error::ModifiersUnknownModifier => "modifiers/unknown-modifier",
            Error::DatesReversedRange => "dates/reversed-range",
            Error::DatesOutOfRange => "dates/out-of-range",
            Error::DatesSearchLimit => "dates/search-limit",
            Error::OccurrenceInvalidStart => "occurrence/invalid-start",
            Error::OccurrenceInvalidEnd => "occurrence/invalid-end",
            Error::OccurrenceInvalidBase => "occurrence/invalid-base",
        }
    }

    /// The error that has this code, or `None` for an unknown code.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/error.md#error-from_code` (definition).
    /// - Sources: none needed; see the method section.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Error> {
        Self::ALL.iter().copied().find(|error| error.code() == code)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for Error {}

/// The result type of the library.
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_round_trips() {
        for &error in Error::ALL {
            assert_eq!(Error::from_code(error.code()), Some(error));
        }
        assert_eq!(Error::from_code("no/such"), None);
        assert_eq!(Error::from_code(""), None);
    }
}

//! Date values and their fields.
//!
//! This version has the instant of a stored date and its shown form in UTC. Time zones, other
//! text forms and the other fields come with later tasks.

use crate::calendar;
use crate::error::{Error, Result};

/// The zone name that this version of the value type accepts.
pub const UTC_ZONE: &str = "Etc/UTC";

/// An instant on the UTC time line, in whole seconds from 1970-01-01 00:00:00 UTC. The year is 1
/// to 9999.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Instant {
    seconds: i64,
}

impl Instant {
    /// The instant of epoch `seconds`.
    ///
    /// # Errors
    /// [`Error::SetInvalidArguments`] when the year would be outside 1 to 9999.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/value.md#instant-from_epoch_seconds` (definition).
    /// - Sources: none needed; see the method section.
    pub fn from_epoch_seconds(seconds: i64) -> Result<Self> {
        calendar::civil_from_epoch(seconds)?;
        Ok(Self { seconds })
    }

    /// Reads the shown form `YYYY-MM-DD HH:MM:SS Etc/UTC`.
    ///
    /// # Errors
    /// [`Error::ParseUnrecognized`] for another form, and [`Error::ParseInvalidDate`] for a date
    /// or time that does not exist.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/value.md#instant-parse_shown_utc` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: shown form set by the scenarios; no published source
    pub fn parse_shown_utc(text: &str) -> Result<Self> {
        let mut parts = text.split(' ');
        let (Some(date), Some(clock), Some(zone), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(Error::ParseUnrecognized);
        };
        if zone != UTC_ZONE {
            return Err(Error::ParseUnrecognized);
        }
        let number = |part: &str| part.parse::<i64>().map_err(|_| Error::ParseUnrecognized);
        let d: Vec<&str> = date.split('-').collect();
        let c: Vec<&str> = clock.split(':').collect();
        if d.len() != 3 || c.len() != 3 {
            return Err(Error::ParseUnrecognized);
        }
        let seconds = calendar::epoch_seconds(
            number(d[0])?,
            number(d[1])?,
            number(d[2])?,
            number(c[0])?,
            number(c[1])?,
            number(c[2])?,
        )
        .map_err(|_| Error::ParseInvalidDate)?;
        Ok(Self { seconds })
    }

    /// Epoch seconds of the instant.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/value.md#instant-epoch_seconds` (definition).
    /// - Sources: none needed; see the method section.
    pub fn epoch_seconds(self) -> i64 {
        self.seconds
    }

    /// The UTC fields `[year, month, day, hour, minute, second]`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/value.md#instant-utc_fields` (definition).
    /// - Sources: none needed; see the method section.
    pub fn utc_fields(self) -> [i64; 6] {
        calendar::civil_from_epoch(self.seconds).unwrap_or([1, 1, 1, 0, 0, 0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shown_text_gives_the_instant() {
        let instant = Instant::parse_shown_utc("1970-01-01 00:00:01 Etc/UTC").unwrap();
        assert_eq!(instant.epoch_seconds(), 1);
        assert_eq!(instant.utc_fields(), [1970, 1, 1, 0, 0, 1]);
    }

    #[test]
    fn bad_text_and_bad_seconds_are_typed_errors() {
        assert_eq!(Instant::parse_shown_utc(""), Err(Error::ParseUnrecognized));
        assert_eq!(
            Instant::parse_shown_utc("2041-02-29 00:00:00 Etc/UTC"),
            Err(Error::ParseInvalidDate)
        );
        assert_eq!(
            Instant::parse_shown_utc("2040-02-29 00:00:00 Mars/Base"),
            Err(Error::ParseUnrecognized)
        );
        assert!(Instant::from_epoch_seconds(253_402_300_800).is_err());
    }
}

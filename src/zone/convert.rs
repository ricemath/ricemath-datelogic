//! Conversion of a wall-clock time from one zone to another.
//!
//! A place is a named zone or a fixed offset. The wall time is counted as seconds as if it were
//! UTC (the same form as [`super::period`]). Decisions where the scenarios are silent: a wall
//! time that a zone shows twice uses the standard (later) reading unless the caller prefers the
//! daylight reading; two equal place texts give the time unchanged.

use super::names::{Arg, Resolution, ZoneNames, parse_offset_text};
use super::period::{period_at_utc, period_at_wall};
use crate::error::Error;

/// The place of a wall-clock time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// A named zone of the zone database.
    Zone(String),
    /// A fixed offset in seconds east of UTC.
    Fixed(i32),
}

/// Why a conversion failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The source zone is unknown.
    UnknownSource,
    /// The target zone is unknown.
    UnknownTarget,
    /// The time does not exist in the source zone, or is out of range.
    InvalidTime,
}

impl Failure {
    /// The numeric code of the protocol: 2, 3 or 4.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_convert.md#failure-code` (definition).
    /// - Sources: none needed; see the method section.
    pub fn code(self) -> i64 {
        match self {
            Failure::UnknownSource => 2,
            Failure::UnknownTarget => 3,
            Failure::InvalidTime => 4,
        }
    }
}

/// The result of a conversion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Converted {
    /// The wall time in the target place.
    pub wall: i64,
    /// Offset of the target in seconds, when known.
    pub offset: Option<i32>,
    /// Daylight flag of the target, when known.
    pub dst: Option<bool>,
    /// Abbreviation of the target, when known.
    pub abbreviation: Option<String>,
}

fn known(zone: &str) -> bool {
    period_at_utc(zone, 0).is_ok()
}

/// Converts a wall time between two named zones.
///
/// Equal texts give the time unchanged, with the period data of the zone when it is known.
///
/// # References
///
/// - Method: `docs/methods/zone_convert.md#convert_zones` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: conversion rule for repeated and skipped times set by the scenarios; no published source
pub fn convert_zones(
    wall: i64,
    from: &str,
    to: &str,
    prefer_dst: bool,
) -> Result<Converted, Failure> {
    if from == to {
        let found = period_at_wall(from, wall, prefer_dst).ok().flatten();
        return Ok(Converted {
            wall,
            offset: found.as_ref().map(|p| p.utoff),
            dst: None,
            abbreviation: found.map(|p| p.abbreviation),
        });
    }
    convert_places(
        wall,
        &Place::Zone(from.to_owned()),
        &Place::Zone(to.to_owned()),
        prefer_dst,
    )
}

/// Converts a wall time between two places.
///
/// # References
///
/// - Method: `docs/methods/zone_convert.md#convert_places` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: conversion rule for repeated and skipped times set by the scenarios; no published source
pub fn convert_places(
    wall: i64,
    from: &Place,
    to: &Place,
    prefer_dst: bool,
) -> Result<Converted, Failure> {
    if let Place::Zone(z) = from {
        if !known(z) {
            return Err(Failure::UnknownSource);
        }
    }
    if let Place::Zone(z) = to {
        if !known(z) {
            return Err(Failure::UnknownTarget);
        }
    }
    let utc = match from {
        Place::Fixed(offset) => wall - i64::from(*offset),
        Place::Zone(z) => {
            let p = period_at_wall(z, wall, prefer_dst)
                .map_err(|_| Failure::UnknownSource)?
                .ok_or(Failure::InvalidTime)?;
            wall - i64::from(p.utoff)
        }
    };
    match to {
        Place::Fixed(offset) => Ok(Converted {
            wall: utc + i64::from(*offset),
            offset: Some(*offset),
            dst: Some(false),
            abbreviation: None,
        }),
        Place::Zone(z) => {
            let p = period_at_utc(z, utc)
                .map_err(|_| Failure::UnknownTarget)?
                .ok_or(Failure::InvalidTime)?;
            Ok(Converted {
                wall: utc + i64::from(p.utoff),
                offset: Some(p.utoff),
                dst: Some(p.is_dst),
                abbreviation: Some(p.abbreviation),
            })
        }
    }
}

/// The place that a text names: empty text is the `local` zone, an offset such as `-0500` is a
/// fixed place, any other text is a zone name, an alias or an abbreviation. `None` when unknown.
///
/// An abbreviation selects the first of its matching zones that uses the abbreviation at the
/// wall time `wall` (for `CST` in July: a zone that has `CST` then). When no zone uses it then
/// (for `EDT` in January), the first matching zone is used.
///
/// # References
///
/// - Method: `docs/methods/zone_convert.md#place_of` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: name and abbreviation choice set by the scenarios; no published source
pub fn place_of(text: &str, names: &ZoneNames, local: &str, wall: i64) -> Option<Place> {
    if text.is_empty() {
        return Some(Place::Zone(local.to_owned()));
    }
    if let Some(offset) = parse_offset_text(text) {
        return Some(Place::Fixed(offset));
    }
    if let Some(zone) = names.lookup_name(text) {
        return Some(Place::Zone(zone));
    }
    let Resolution::Zones(zones) = names.resolve_all(&[Arg::Text(text.to_owned())]) else {
        return None;
    };
    let in_use = zones.iter().find(|z| {
        period_at_wall(z, wall, false)
            .ok()
            .flatten()
            .is_some_and(|p| p.abbreviation == text)
    });
    in_use.or_else(|| zones.first()).cloned().map(Place::Zone)
}

/// Converts a wall time between two place texts. `None` for an unknown place or a time that the
/// source does not have.
///
/// # References
///
/// - Method: `docs/methods/zone_convert.md#convert_text` (definition).
/// - Sources: none needed; see the method section.
pub fn convert_text(
    wall: i64,
    from: &str,
    to: &str,
    names: &ZoneNames,
    local: &str,
) -> Option<i64> {
    let (from, to) = (
        place_of(from, names, local, wall)?,
        place_of(to, names, local, wall)?,
    );
    convert_places(wall, &from, &to, false).ok().map(|c| c.wall)
}

/// The error of a failure, for callers that need a library error.
impl From<Failure> for Error {
    fn from(failure: Failure) -> Self {
        match failure {
            Failure::UnknownSource | Failure::UnknownTarget => Error::ConvertUnknownZone,
            Failure::InvalidTime => Error::ConvertInvalidInZone,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::period::{parse_shown, shown};

    fn go(at: &str, from: &str, to: &str, dst: bool) -> Result<String, Failure> {
        convert_zones(parse_shown(at).unwrap(), from, to, dst).map(|c| shown(c.wall))
    }

    #[test]
    fn a_gap_and_an_unknown_zone_are_typed_failures() {
        assert_eq!(
            go("2040-03-11 02:30:00", "America/New_York", "Etc/UTC", false),
            Err(Failure::InvalidTime)
        );
        assert_eq!(
            go("2040-03-11 12:00:00", "No/Zone", "Etc/UTC", false),
            Err(Failure::UnknownSource)
        );
        assert_eq!(
            go("2040-03-11 12:00:00", "Etc/UTC", "No/Zone", false),
            Err(Failure::UnknownTarget)
        );
        assert_eq!(
            go("2040-03-11 12:00:00", "No/Zone", "No/Zone", false).unwrap(),
            "2040-03-11 12:00:00"
        );
    }

    #[test]
    fn an_overlap_follows_the_preference() {
        let (a, b) = ("2040-11-04 01:30:00", "America/New_York");
        assert_eq!(go(a, b, "Etc/UTC", true).unwrap(), "2040-11-04 05:30:00");
        assert_eq!(go(a, b, "Etc/UTC", false).unwrap(), "2040-11-04 06:30:00");
    }

    #[test]
    fn offsets_convert_without_zone_data() {
        let names = ZoneNames::new();
        let wall = parse_shown("2040-03-10 12:00:00").unwrap();
        let got = convert_text(wall, "-0500", "+0530", &names, "Etc/UTC").map(shown);
        assert_eq!(got.as_deref(), Some("2040-03-10 22:30:00"));
        assert_eq!(
            convert_text(wall, "bogus/zone", "", &names, "Etc/UTC"),
            None
        );
    }
}

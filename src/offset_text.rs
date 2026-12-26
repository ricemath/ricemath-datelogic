//! Civil date-time text with an explicit zone part: a numeric offset, a zone name or an
//! abbreviation.
//!
//! The text is `YYYY-MM-DD HH:MM:SS` followed by one zone part. The civil fields of the text are
//! kept as they are; the instant is the wall time minus the offset.
//!
//! Decisions where the scenarios are silent:
//! * A numeric offset has no seconds (a seconds part other than zero is rejected). It is
//!   supported when some zone has used it, or when it is a multiple of 15 minutes within 14 hours.
//! * Without a zone part the text is rejected.
//! * An abbreviation after a numeric offset (in parentheses or not) must be an abbreviation that a
//!   zone has in use at that instant with that offset; the abbreviation is then the label.
//! * An offset alone is labelled with the abbreviation of the first zone of the preference list
//!   that has the offset at that instant, when that abbreviation, read alone, leads back to the
//!   same offset. Else the label is the numeric form (`+05`, `+0545`). An offset that no zone has
//!   used is labelled `GMT` and the signed hours.
//! * A zone name or a bare abbreviation that is in a repeated local hour takes the later (standard)
//!   reading, unless the abbreviation selects the other one. A local time that the zone skips is
//!   rejected.

use crate::error::{Error, Result};
use crate::zone::data::load_zone;
use crate::zone::names::{Arg, Resolution, ZoneNames, parse_offset_text};
use crate::zone::period::{
    Period, epoch_from_fields, fields_of, offset_compact, offset_text, period_at_utc,
    periods_at_wall_in,
};

/// A date-time read with a zone part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OffsetParsed {
    /// The civil fields of the text: year, month, day, hour, minute, second.
    pub fields: [i64; 6],
    /// The same instant in UTC, as the same six fields.
    pub utc_fields: [i64; 6],
    /// Seconds east of UTC.
    pub offset: i32,
    /// The zone label (abbreviation or numeric form).
    pub label: String,
}

impl OffsetParsed {
    /// The offset as `+HH:MM:SS`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/offset_text.md#offsetparsed-offset_text` (definition).
    /// - Sources: none needed; see the method section.
    #[must_use]
    pub fn offset_text(&self) -> String {
        offset_text(self.offset)
    }

    /// The civil fields as `YYYY-MM-DD HH:MM:SS`, the numeric offset and the label.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/offset_text.md#offsetparsed-formatted` (definition).
    /// - Sources: none needed; see the method section.
    #[must_use]
    pub fn formatted(&self) -> String {
        let [y, m, d, h, mi, s] = self.fields;
        format!(
            "{y:04}-{m:02}-{d:02} {h:02}:{mi:02}:{s:02} {} {}",
            offset_compact(self.offset),
            self.label
        )
    }
}

fn numbers(fields: &[i64; 6]) -> Arg {
    Arg::Numbers(fields.to_vec())
}

fn zones_of(names: &ZoneNames, args: &[Arg]) -> Vec<String> {
    match names.resolve_all(args) {
        Resolution::Zones(z) => z,
        Resolution::Unrecognized => Vec::new(),
    }
}

fn reads(text: &str, width: usize) -> Option<i64> {
    if text.len() == width && text.bytes().all(|b| b.is_ascii_digit()) {
        text.parse().ok()
    } else {
        None
    }
}

fn civil(date: &str, time: &str) -> Result<[i64; 6]> {
    let parts: Vec<&str> = date.split('-').collect();
    let clock: Vec<&str> = time.split(':').collect();
    let (&[y, m, d], &[h, mi, s]) = (parts.as_slice(), clock.as_slice()) else {
        return Err(Error::ParseUnrecognized);
    };
    let number = |t: &str, w| reads(t, w).ok_or(Error::ParseUnrecognized);
    let fields = [
        number(y, 4)?,
        number(m, 2)?,
        number(d, 2)?,
        number(h, 2)?,
        number(mi, 2)?,
        number(s, 2)?,
    ];
    if fields[3] > 23 || fields[4] > 59 || fields[5] > 59 || !(1..=9999).contains(&fields[0]) {
        return Err(Error::ParseInvalidDate);
    }
    let wall = epoch_from_fields(&fields).map_err(|_| Error::ParseInvalidDate)?;
    if fields_of(wall) != fields {
        return Err(Error::ParseInvalidDate);
    }
    Ok(fields)
}

fn numeric_label(offset: i32) -> String {
    let compact = offset_compact(offset);
    if compact.ends_with("00") && compact.len() == 5 {
        compact[..3].to_owned()
    } else {
        compact
    }
}

fn supported(names: &ZoneNames, offset: i32) -> bool {
    let used = !zones_of(names, &[Arg::Text(offset_text(offset))]).is_empty();
    used || (offset % 900 == 0 && offset.abs() <= 14 * 3600)
}

/// An abbreviation counts as a label when, at that instant, every zone that shows it has the same
/// offset.
fn round_trips(names: &ZoneNames, abbr: &str, offset: i32, utc: i64) -> bool {
    zones_of(names, &[Arg::Text(abbr.to_owned())])
        .iter()
        .filter_map(|z| at_instant(z, utc))
        .filter(|p| p.abbreviation.eq_ignore_ascii_case(abbr))
        .all(|p| p.utoff == offset)
}

fn at_instant(zone: &str, utc: i64) -> Option<Period> {
    period_at_utc(zone, utc).ok().flatten()
}

fn with_offset(
    names: &ZoneNames,
    fields: [i64; 6],
    wall: i64,
    offset: i32,
    abbr: Option<&str>,
) -> Result<OffsetParsed> {
    if offset % 60 != 0 || !supported(names, offset) {
        return Err(Error::ParseUnknownZone);
    }
    let utc = wall - i64::from(offset);
    let mut request = vec![Arg::Text(offset_text(offset)), numbers(&fields)];
    if let Some(a) = abbr {
        request.push(Arg::Text(a.to_owned()));
    }
    let found = zones_of(names, &request)
        .into_iter()
        .filter_map(|z| at_instant(&z, utc))
        .find(|p| p.utoff == offset && abbr.is_none_or(|a| p.abbreviation.eq_ignore_ascii_case(a)));
    let label = match (found, abbr) {
        (Some(p), Some(_)) => p.abbreviation,
        (None, Some(_)) => return Err(Error::ParseUnknownZone),
        (Some(p), None)
            if names.has_offset_preference(offset)
                || round_trips(names, &p.abbreviation, offset, utc) =>
        {
            p.abbreviation
        }
        (Some(_), None) => numeric_label(offset),
        (None, None) if zones_of(names, &[Arg::Text(offset_text(offset))]).is_empty() => {
            numeric_label(offset)
        }
        (None, None) => numeric_label(offset),
    };
    Ok(done(fields, utc, offset, label))
}

fn done(fields: [i64; 6], utc: i64, offset: i32, label: String) -> OffsetParsed {
    OffsetParsed {
        fields,
        utc_fields: fields_of(utc),
        offset,
        label,
    }
}

fn in_zone(zone: &str, fields: [i64; 6], wall: i64, abbr: Option<&str>) -> Result<OffsetParsed> {
    let data = load_zone(zone).map_err(|_| Error::ParseUnknownZone)?;
    let found = periods_at_wall_in(&data, wall);
    let chosen = match abbr {
        Some(a) => found
            .iter()
            .find(|p| p.abbreviation.eq_ignore_ascii_case(a)),
        None => found.iter().find(|p| !p.is_dst).or(found.first()),
    };
    let Some(p) = chosen else {
        return Err(if abbr.is_some() {
            Error::ParseUnknownZone
        } else {
            Error::ParseInvalidInZone
        });
    };
    Ok(done(
        fields,
        wall - i64::from(p.utoff),
        p.utoff,
        p.abbreviation.clone(),
    ))
}

/// Reads `YYYY-MM-DD HH:MM:SS` and a zone part, using the zone aliases and preferences of
/// `names`.
///
/// # Errors
/// [`Error::ParseUnrecognized`] for a text of another form, [`Error::ParseInvalidDate`] for a
/// date or time that does not exist, [`Error::ParseUnknownZone`] for an offset, a name or an
/// abbreviation that no zone supports, and [`Error::ParseInvalidInZone`] for a local time that
/// the zone skips.
///
/// # References
///
/// - Method: `docs/methods/offset_text.md#parse_offset_datetime` (definition).
/// - Sources: none needed; see the method section.
pub fn parse_offset_datetime(text: &str, names: &ZoneNames) -> Result<OffsetParsed> {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    if tokens.len() < 3 || tokens.len() > 4 {
        return Err(Error::ParseUnrecognized);
    }
    let fields = civil(tokens[0], tokens[1])?;
    let wall = epoch_from_fields(&fields).map_err(|_| Error::ParseInvalidDate)?;
    let zone = tokens[2];
    let extra = tokens.get(3).map(|t| t.trim_matches(['(', ')']));
    let numeric = zone.starts_with(['+', '-']);
    if numeric {
        let offset = parse_offset_text(zone).ok_or(Error::ParseUnknownZone)?;
        return with_offset(names, fields, wall, offset, extra);
    }
    if extra.is_some() {
        return Err(Error::ParseUnrecognized);
    }
    if zone.eq_ignore_ascii_case("z") {
        return Ok(done(fields, wall, 0, "Z".to_owned()));
    }
    if let Some(name) = names.lookup_name(zone) {
        return in_zone(&name, fields, wall, None);
    }
    if !zone.bytes().all(|b| b.is_ascii_alphabetic()) {
        return Err(Error::ParseUnknownZone);
    }
    let candidates = zones_of(names, &[Arg::Text(zone.to_owned()), numbers(&fields)]);
    candidates
        .iter()
        .find_map(|z| in_zone(z, fields, wall, Some(zone)).ok())
        .ok_or(Error::ParseUnknownZone)
}

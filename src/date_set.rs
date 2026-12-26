//! Changes to parts of a date value: the whole date, the clock, the zone, the zone with a date,
//! and one field.
//!
//! A [`DateValue`] has a zone, the civil fields in that zone and the UTC instant. A change keeps
//! what it does not name. A change that gives no valid instant is a typed [`Error`]; no input
//! panics.
//!
//! Decisions where the scenarios are silent:
//! - A year outside 1 to 9999 in a whole-date argument is `set/invalid-date-argument`.
//! - A flag that is not a number is `set/invalid-arguments`.
//! - For a wall-clock time that the zone shows twice, the whole date, the zone and the zoned
//!   date take the standard-time occurrence unless the flag is 1; the clock and one field take
//!   the daylight-saving occurrence unless the flag is 0.

use crate::error::{Error, Result};
use crate::parse_text::Parsed;
use crate::zone::data;
use crate::zone::period::{FIRST_START, LAST_END, epoch_from_fields, fields_of};
use crate::zone::period::{period_at_utc, period_at_wall};

/// A typed argument of a change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetArg {
    /// A number.
    Number(i64),
    /// A text.
    Text(String),
    /// A list.
    List(Vec<SetArg>),
    /// An argument that is not there.
    Absent,
}

/// A date value: a zone, the civil fields in the zone, and the instant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DateValue {
    zone: String,
    fields: [i64; 6],
    utc: i64,
}

/// The state of the value before a change.
#[derive(Clone, Copy, Debug)]
pub enum Current<'a> {
    /// No value.
    Unset,
    /// A value that holds an error.
    Failed(Error),
    /// A valid value.
    Valid(&'a DateValue),
}

fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn valid_date(y: i64, m: i64, d: i64) -> bool {
    (1..=9999).contains(&y) && (1..=12).contains(&m) && (1..=days_in_month(y, m)).contains(&d)
}

fn valid_clock(h: i64, mi: i64, s: i64, allow_24: bool) -> bool {
    ((0..=23).contains(&h) && (0..=59).contains(&mi) && (0..=59).contains(&s))
        || (allow_24 && (h, mi, s) == (24, 0, 0))
}

/// The zone name of a text: the exact name, or a name that differs in letter case.
fn find_zone(text: &str) -> Option<String> {
    if let Ok(zone) = data::load_zone(text) {
        return Some(zone.name);
    }
    let name = data::names().find(|n| n.eq_ignore_ascii_case(text))?;
    data::load_zone(name).ok().map(|z| z.name)
}

impl DateValue {
    /// The value of civil `fields` in `zone`. The hour can be 24 with minute and second 0. A
    /// wall-clock time that the zone shows twice takes the daylight-saving occurrence when
    /// `prefer_dst` is true.
    ///
    /// # Errors
    /// [`Error::SetInvalidDate`] for fields that do not exist, a zone that is not known, a
    /// wall-clock time that the zone skips, or an instant outside the supported range.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/date_set.md#datevalue-from_civil` (definition).
    /// - Sources: none needed; see the method section.
    pub fn from_civil(zone: &str, fields: [i64; 6], prefer_dst: bool) -> Result<Self> {
        Self::resolve(zone, fields, prefer_dst, false)
    }

    fn resolve(zone: &str, fields: [i64; 6], prefer_dst: bool, loose_24: bool) -> Result<Self> {
        let [y, m, d, h, mi, s] = fields;
        let clock_ok = valid_clock(h, mi, s, true)
            || (loose_24 && h == 24 && (0..=59).contains(&mi) && (0..=59).contains(&s));
        if !valid_date(y, m, d) || !clock_ok {
            return Err(Error::SetInvalidDate);
        }
        let base = epoch_from_fields(&[y, m, d, 0, 0, 0]).map_err(|_| Error::SetInvalidDate)?;
        let wall = base + h * 3600 + mi * 60 + s;
        let period = period_at_wall(zone, wall, prefer_dst)
            .map_err(|_| Error::SetInvalidDate)?
            .ok_or(Error::SetInvalidDate)?;
        let utc = wall - i64::from(period.utoff);
        if !(FIRST_START..=LAST_END).contains(&utc) {
            return Err(Error::SetInvalidDate);
        }
        Ok(Self {
            zone: zone.to_owned(),
            fields,
            utc,
        })
    }

    /// The value of a parsed text: the zone of the text, or else the local zone.
    ///
    /// # Errors
    /// [`Error::SetInvalidDate`] when the parsed fields give no instant.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/date_set.md#datevalue-from_parsed` (definition).
    /// - Sources: none needed; see the method section.
    pub fn from_parsed(parsed: &Parsed) -> Result<Self> {
        if let Some(crate::parse_text::Zone::Offset(offset)) = &parsed.source {
            return Self::from_offset(parsed.utc, *offset);
        }
        let utc = if parsed.source.is_some() {
            // The text named its zone: the parser already chose the reading of a repeated clock.
            parsed.utc
        } else {
            let wall = epoch_from_fields(&parsed.fields).map_err(|_| Error::SetInvalidDate)?;
            let local = period_at_wall(&parsed.zone, wall, true)
                .map_err(|_| Error::SetInvalidDate)?
                .ok_or(Error::SetInvalidDate)?;
            wall - i64::from(local.utoff)
        };
        let zone = parsed.source_zone.clone().unwrap_or(parsed.zone.clone());
        let fields = fields_in(&zone, utc)?;
        Ok(Self { zone, fields, utc })
    }

    /// The value of the instant `utc` (seconds from 1970-01-01 UTC) seen in `zone`.
    ///
    /// # Errors
    /// [`Error::SetInvalidDate`] for an unknown zone or an instant outside the supported range.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/date_set.md#from_utc` (definition).
    /// - Sources: none needed; see the method section.
    pub fn from_utc(zone: &str, utc: i64) -> Result<Self> {
        let zone = find_zone(zone).ok_or(Error::SetInvalidDate)?;
        let fields = fields_in(&zone, utc)?;
        Ok(Self { zone, fields, utc })
    }

    /// The instant `utc` as read with a numeric offset in seconds east of UTC: the zone is the
    /// one that the name service finds for that offset and the local reading of the instant.
    ///
    /// # Errors
    /// [`Error::SetInvalidDate`] when no zone has used the offset at that local time.
    fn from_offset(utc: i64, offset: i64) -> Result<Self> {
        let offset = i32::try_from(offset).map_err(|_| Error::SetInvalidDate)?;
        let local = fields_of(utc + i64::from(offset));
        let names = crate::zone::names::ZoneNames::new();
        let args = [
            crate::zone::names::Arg::Text(crate::zone::period::offset_compact(offset)),
            crate::zone::names::Arg::Numbers(local.to_vec()),
        ];
        let zone = names
            .resolve_first(&args)
            .map_err(|_| Error::SetInvalidDate)?
            .ok_or(Error::SetInvalidDate)?;
        Self::from_utc(&zone, utc)
    }

    /// The same instant seen in another zone.
    ///
    /// # Errors
    /// [`Error::SetInvalidDate`] for an unknown zone or an instant outside the zone data.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/date_set.md#in_zone` (definition).
    /// - Sources: none needed; see the method section.
    pub fn in_zone(&self, zone: &str) -> Result<Self> {
        Self::from_utc(zone, self.utc)
    }

    /// The zone name.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/date_set.md#datevalue-zone` (definition).
    /// - Sources: none needed; see the method section.
    pub fn zone(&self) -> &str {
        &self.zone
    }

    /// The civil fields in the zone of the value.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/date_set.md#datevalue-fields` (definition).
    /// - Sources: none needed; see the method section.
    pub fn fields(&self) -> [i64; 6] {
        self.fields
    }

    /// The instant in UTC seconds from 1970-01-01.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/date_set.md#datevalue-epoch_seconds` (definition).
    /// - Sources: none needed; see the method section.
    pub fn epoch_seconds(&self) -> i64 {
        self.utc
    }

    /// The fields of the instant in `zone`.
    ///
    /// # Errors
    /// [`Error::SetInvalidDate`] for an unknown zone or an instant outside the zone data.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/date_set.md#datevalue-fields_in` (definition).
    /// - Sources: none needed; see the method section.
    pub fn fields_in(&self, zone: &str) -> Result<[i64; 6]> {
        fields_in(zone, self.utc)
    }

    /// The fields of the instant in UTC.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/date_set.md#datevalue-utc_fields` (definition).
    /// - Sources: none needed; see the method section.
    pub fn utc_fields(&self) -> [i64; 6] {
        fields_of(self.utc)
    }

    /// The compact text `YYYYMMDDHH:MM:SS` of the civil fields.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/date_set.md#datevalue-compact` (definition).
    /// - Sources: none needed; see the method section.
    pub fn compact(&self) -> String {
        let [y, m, d, h, mi, s] = self.fields;
        format!("{y:04}{m:02}{d:02}{h:02}:{mi:02}:{s:02}")
    }

    /// Sets one field. `field` is `y`, `m`, `d`, `h`, `mn` or `s`, in any letter case; the
    /// whole-date, clock and zone changes have their own functions. The hour is 0 to 23.
    ///
    /// # Errors
    /// [`Error::SetUnknownField`] for another name; [`Error::SetInvalidDate`] for a value that
    /// makes no date or for a skipped wall-clock time.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/date_set.md#datevalue-with_field` (definition).
    /// - Sources: none needed; see the method section.
    pub fn with_field(&self, field: &str, value: i64, flag: Option<i64>) -> Result<Self> {
        let mut f = fields_in(&self.zone, self.utc)?;
        let index = field_index(field)?;
        f[index] = value;
        if !valid_date(f[0], f[1], f[2]) || !valid_clock(f[3], f[4], f[5], false) {
            return Err(Error::SetInvalidDate);
        }
        Self::from_civil(&self.zone, f, flag != Some(0))
    }

    /// Sets one field and keeps the hour 24 when it is given (used by text requests).
    ///
    /// # Errors
    /// [`Error::SetUnknownField`] for an unknown name; [`Error::SetInvalidDateArgument`] for a
    /// value outside the range of the field; [`Error::SetInvalidDate`] for a skipped time.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/date_set.md#datevalue-with_field_text` (definition).
    /// - Sources: none needed; see the method section.
    pub fn with_field_text(&self, field: &str, value: i64, flag: Option<i64>) -> Result<Self> {
        let mut f = fields_in(&self.zone, self.utc)?;
        let index = field_index(field)?;
        let ok = match index {
            0 => (1..=9999).contains(&value),
            1 => (1..=12).contains(&value),
            2 => (1..=days_in_month(f[0], f[1])).contains(&value),
            3 => (0..=24).contains(&value),
            _ => (0..=59).contains(&value),
        };
        if !ok {
            return Err(Error::SetInvalidDateArgument);
        }
        f[index] = value;
        if !valid_date(f[0], f[1], f[2]) {
            // A year change can leave February 29 in a common year: the text keeps the fields.
            return Ok(Self {
                zone: self.zone.clone(),
                fields: f,
                utc: self.utc,
            });
        }
        Self::resolve(&self.zone, f, flag != Some(0), true)
    }
}

fn field_index(field: &str) -> Result<usize> {
    match field.to_ascii_lowercase().as_str() {
        "y" => Ok(0),
        "m" => Ok(1),
        "d" => Ok(2),
        "h" => Ok(3),
        "mn" => Ok(4),
        "s" => Ok(5),
        _ => Err(Error::SetUnknownField),
    }
}

fn fields_in(zone: &str, utc: i64) -> Result<[i64; 6]> {
    let period = period_at_utc(zone, utc)
        .map_err(|_| Error::SetInvalidDate)?
        .ok_or(Error::SetInvalidDate)?;
    Ok(fields_of(utc + i64::from(period.utoff)))
}

fn flag_of(arg: Option<&SetArg>) -> Result<Option<i64>> {
    match arg {
        None => Ok(None),
        Some(SetArg::Number(n)) => Ok(Some(*n)),
        Some(_) => Err(Error::SetInvalidArguments),
    }
}

fn number_list(arg: &SetArg, count: usize, bad: Error, long: Error) -> Result<Vec<i64>> {
    let SetArg::List(items) = arg else {
        return Err(bad);
    };
    if items.len() < count {
        return Err(bad);
    }
    if items.len() > count {
        return Err(long);
    }
    items
        .iter()
        .map(|i| match i {
            SetArg::Number(n) => Ok(*n),
            _ => Err(bad),
        })
        .collect()
}

fn date_list(arg: &SetArg) -> Result<[i64; 6]> {
    let n = number_list(arg, 6, Error::SetInvalidDateArgument, Error::SetInvalidDate)?;
    let f = [n[0], n[1], n[2], n[3], n[4], n[5]];
    if !valid_date(f[0], f[1], f[2]) || !valid_clock(f[3], f[4], f[5], true) {
        return Err(Error::SetInvalidDateArgument);
    }
    Ok(f)
}

/// Applies one change request to a value.
///
/// `selector` is `date`, `time`, `zone`, `zdate` or a field name, in any letter case. `local_zone`
/// is the zone of the settings. The result is `Ok(None)` for a change that needs a value when
/// there is none.
///
/// # Errors
/// The error of the value when it holds one; otherwise [`Error::SetInvalidArguments`],
/// [`Error::SetInvalidDate`], [`Error::SetInvalidDateArgument`],
/// [`Error::SetInvalidTimeArgument`] or [`Error::SetUnknownField`].
///
/// # References
///
/// - Method: `docs/methods/date_set.md#replace` (definition).
/// - Sources: none needed; see the method section.
pub fn replace(
    current: Current<'_>,
    selector: Option<&str>,
    args: &[SetArg],
    local_zone: &str,
) -> Result<Option<DateValue>> {
    let Some(selector) = selector else {
        return Err(Error::SetUnknownField);
    };
    let lower = selector.to_ascii_lowercase();
    if !matches!(lower.as_str(), "date" | "zdate") {
        if field_index(&lower).is_err() && !matches!(lower.as_str(), "time" | "zone") {
            return Err(Error::SetUnknownField);
        }
        match current {
            Current::Unset => return Ok(None),
            Current::Failed(e) => return Err(e),
            Current::Valid(_) => {}
        }
    }
    let value = match current {
        Current::Valid(v) => Some(v),
        _ => None,
    };
    let created = match (lower.as_str(), value) {
        ("date", _) => set_date(value, args, local_zone)?,
        ("zdate", _) => set_zdate(args, local_zone)?,
        ("time", Some(v)) => set_time(v, args)?,
        ("zone", Some(v)) => set_zone(v, args, local_zone)?,
        (_, Some(v)) => {
            if args.is_empty() || args.len() > 2 {
                return Err(Error::SetInvalidArguments);
            }
            let SetArg::Number(n) = args[0] else {
                return Err(Error::SetInvalidDate);
            };
            v.with_field(&lower, n, flag_of(args.get(1))?)?
        }
        _ => return Ok(None),
    };
    Ok(Some(created))
}

fn set_date(current: Option<&DateValue>, args: &[SetArg], local_zone: &str) -> Result<DateValue> {
    if args.is_empty() || args.len() > 2 {
        return Err(Error::SetInvalidArguments);
    }
    let fields = date_list(&args[0])?;
    let flag = flag_of(args.get(1))?;
    let zone = current.map_or(local_zone, |v| v.zone.as_str());
    DateValue::from_civil(zone, fields, flag == Some(1))
}

fn set_zdate(args: &[SetArg], local_zone: &str) -> Result<DateValue> {
    if args.is_empty() || args.len() > 3 {
        return Err(Error::SetInvalidArguments);
    }
    let has_zone = matches!(args[0], SetArg::Text(_))
        || (matches!(args[0], SetArg::List(_)) && matches!(args.get(1), Some(SetArg::List(_))));
    let rest = if has_zone { &args[1..] } else { args };
    if rest.is_empty() || rest.len() > 2 {
        return Err(Error::SetInvalidArguments);
    }
    let fields = date_list(&rest[0])?;
    let flag = flag_of(rest.get(1))?;
    let zone = if has_zone {
        zone_of(&args[0], local_zone)?
    } else {
        local_zone.to_owned()
    };
    DateValue::from_civil(&zone, fields, flag == Some(1))
}

fn zone_of(arg: &SetArg, local_zone: &str) -> Result<String> {
    match arg {
        SetArg::Text(t) if t.is_empty() => Ok(local_zone.to_owned()),
        SetArg::Text(t) => find_zone(t).ok_or(Error::SetInvalidDate),
        _ => Err(Error::SetInvalidDate),
    }
}

fn set_time(value: &DateValue, args: &[SetArg]) -> Result<DateValue> {
    if args.is_empty() || args.len() > 2 {
        return Err(Error::SetInvalidArguments);
    }
    let flag = flag_of(args.get(1))?;
    let current = fields_in(&value.zone, value.utc)?;
    let clock = match &args[0] {
        SetArg::List(_) => {
            let n = number_list(
                &args[0],
                3,
                Error::SetInvalidTimeArgument,
                Error::SetInvalidTimeArgument,
            )?;
            if !valid_clock(n[0], n[1], n[2], true) {
                return Err(Error::SetInvalidTimeArgument);
            }
            [n[0], n[1], n[2]]
        }
        _ => return Err(Error::SetInvalidTimeArgument),
    };
    let fields = [
        current[0], current[1], current[2], clock[0], clock[1], clock[2],
    ];
    DateValue::from_civil(&value.zone, fields, flag != Some(0))
}

fn set_zone(value: &DateValue, args: &[SetArg], local_zone: &str) -> Result<DateValue> {
    if args.len() > 2 {
        return Err(Error::SetInvalidArguments);
    }
    let (zone, flag) = match args.first() {
        None => (local_zone.to_owned(), None),
        Some(SetArg::Number(n @ (0 | 1))) => (local_zone.to_owned(), Some(*n)),
        Some(arg @ SetArg::Text(_)) => (zone_of(arg, local_zone)?, flag_of(args.get(1))?),
        Some(_) => return Err(Error::SetInvalidDate),
    };
    let current = fields_in(&value.zone, value.utc)?;
    DateValue::from_civil(&zone, current, flag == Some(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(v: i64) -> SetArg {
        SetArg::Number(v)
    }

    fn date(v: [i64; 6]) -> SetArg {
        SetArg::List(v.iter().map(|x| n(*x)).collect())
    }

    #[test]
    fn whole_date_keeps_the_zone() {
        let base = DateValue::from_civil("America/Chicago", [2040, 2, 29, 16, 5, 9], true).unwrap();
        let out = replace(
            Current::Valid(&base),
            Some("date"),
            &[date([2041, 1, 2, 3, 4, 5])],
            "Etc/UTC",
        )
        .unwrap()
        .unwrap();
        assert_eq!(out.compact(), "2041010203:04:05");
        assert_eq!(out.utc_fields(), [2041, 1, 2, 9, 4, 5]);
    }

    #[test]
    fn bad_input_is_a_typed_error_and_no_panic() {
        let base = DateValue::from_civil("Etc/UTC", [2040, 2, 29, 16, 5, 9], true).unwrap();
        let go = |sel: Option<&str>, args: &[SetArg]| {
            replace(Current::Valid(&base), sel, args, "Etc/UTC")
        };
        assert_eq!(go(None, &[]), Err(Error::SetUnknownField));
        assert_eq!(go(Some("bogus"), &[n(1)]), Err(Error::SetUnknownField));
        assert_eq!(go(Some("d"), &[]), Err(Error::SetInvalidArguments));
        assert_eq!(go(Some("d"), &[n(32)]), Err(Error::SetInvalidDate));
        assert_eq!(go(Some("d"), &[n(i64::MIN)]), Err(Error::SetInvalidDate));
        assert_eq!(go(Some("d"), &[SetArg::Absent]), Err(Error::SetInvalidDate));
        assert_eq!(
            go(Some("date"), &[date([2041, 2, 29, 0, 0, 0])]),
            Err(Error::SetInvalidDateArgument)
        );
        assert_eq!(
            go(Some("time"), &[SetArg::List(vec![n(1), n(2)])]),
            Err(Error::SetInvalidTimeArgument)
        );
        assert_eq!(
            go(Some("zone"), &[SetArg::Text("Not/A_Zone".into())]),
            Err(Error::SetInvalidDate)
        );
        assert_eq!(go(Some("zdate"), &[]), Err(Error::SetInvalidArguments));
    }

    #[test]
    fn state_without_a_value() {
        assert_eq!(
            replace(Current::Unset, Some("d"), &[n(1)], "Etc/UTC"),
            Ok(None)
        );
        assert_eq!(
            replace(
                Current::Failed(Error::ParseUnrecognized),
                Some("h"),
                &[n(1)],
                "Etc/UTC"
            ),
            Err(Error::ParseUnrecognized)
        );
    }

    #[test]
    fn overlap_flags() {
        let v = DateValue::from_civil("America/New_York", [2024, 11, 3, 0, 30, 0], true).unwrap();
        let hour = |flag: Option<i64>| v.with_field("h", 1, flag).unwrap().utc_fields()[3];
        assert_eq!((hour(None), hour(Some(0)), hour(Some(1))), (5, 6, 5));
    }
}

#[cfg(test)]
mod text_tests {
    use super::*;

    #[test]
    fn text_field_ranges_and_hour_24() {
        let v = DateValue::from_civil("Etc/UTC", [2040, 2, 29, 16, 5, 9], true).unwrap();
        assert_eq!(
            v.with_field_text("h", 24, None).unwrap().compact(),
            "2040022924:05:09"
        );
        assert_eq!(
            v.with_field_text("y", 2041, None).unwrap().compact(),
            "2041022916:05:09"
        );
        assert_eq!(
            v.with_field_text("d", 31, None),
            Err(Error::SetInvalidDateArgument)
        );
        assert_eq!(
            v.with_field_text("m", 13, None),
            Err(Error::SetInvalidDateArgument)
        );
        assert_eq!(
            v.with_field_text("mn", i64::MAX, None),
            Err(Error::SetInvalidDateArgument)
        );
        assert_eq!(
            v.with_field_text("zz", 1, None),
            Err(Error::SetUnknownField)
        );
    }
}

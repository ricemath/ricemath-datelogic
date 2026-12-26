//! Date-only and time-only parsing of a stored value, and a date at the start of a list of words.
//!
//! A stored value is an instant and the zone of its text. Date-only parsing keeps the clock of the
//! value (midnight when there is no value) and moves it to the local zone. Time-only parsing keeps
//! the date of the value (the date of the fixed clock when there is no value). The ISO 8601 time
//! forms with a decimal fraction (`16,5`, `1605,5`, `-0509`, `--09`) are read here; a fraction of
//! hours or minutes gives whole seconds, rounded down.
//!
//! Decisions where the scenarios are silent: a date-only text with a zone, a time, a duration or a
//! holiday name is `date-only/unrecognized`. A time-only text with a date, or a truncated time with a
//! zone, is `time-only/unrecognized`. A time that falls in a gap of the zone is `invalid-in-zone`; a
//! repeated time takes the later instant, unless the text names the abbreviation. The time
//! `24:00:00` is `00:00:00` of the same date.

use super::{
    Context, Error, Options, Parsed, Part, Result, WordTable, Zone, digits, epoch_from_fields,
    fields_of, load_zone, local_of, normalize, number, parse_instant, periods_at_wall_in,
    state_for, valid_time,
};
use crate::zone::period::{offset_compact, period_at_utc};

/// A stored date: an instant, and the zone of the text that gave it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stored {
    /// Seconds from 1970-01-01 00:00:00 UTC.
    pub utc: i64,
    /// The zone of the text, or the local zone.
    pub zone: Zone,
}

impl Stored {
    /// The value of a complete parse.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/partial.md#stored-from_parsed` (definition).
    /// - Sources: none needed; see the method section.
    pub fn from_parsed(parsed: &Parsed) -> Self {
        Self {
            utc: parsed.utc,
            zone: parsed
                .source
                .clone()
                .unwrap_or_else(|| local_named(&parsed.zone)),
        }
    }

    /// The offset in seconds and the abbreviation of the zone at the instant.
    fn period(&self) -> Option<(i64, String)> {
        match &self.zone {
            Zone::Offset(o) => {
                let a = o.abs();
                let sign = if *o < 0 { '-' } else { '+' };
                let label = if a % 3600 == 0 {
                    format!("{sign}{:02}", a / 3600)
                } else {
                    format!("{sign}{:02}{:02}", a / 3600, a % 3600 / 60)
                };
                Some((*o, label))
            }
            Zone::Named { name, .. } => {
                let p = period_at_utc(name, self.utc).ok()??;
                Some((i64::from(p.utoff), p.abbreviation))
            }
        }
    }

    /// The civil fields in the zone of the value, or `None` when the zone has no period.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/partial.md#stored-civil` (definition).
    /// - Sources: none needed; see the method section.
    pub fn civil(&self) -> Option<[i64; 6]> {
        let (offset, _) = self.period()?;
        Some(fields_of(self.utc + offset))
    }

    /// The value with one civil field replaced, in the zone of the value. The fields are `y`, `m`,
    /// `d`, `h`, `mn` and `s`.
    ///
    /// # Errors
    /// [`Error::SetUnknownField`] for another name, [`Error::ValueNoValue`] when the zone has no
    /// period, [`Error::SetInvalidDate`] for a date or time that does not exist or that the zone
    /// skips.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/partial.md#stored-with_field` (definition).
    /// - Sources: none needed; see the method section.
    pub fn with_field(&self, field: &str, value: i64) -> Result<Stored> {
        let index = match field {
            "y" => 0,
            "m" => 1,
            "d" => 2,
            "h" => 3,
            "mn" => 4,
            "s" => 5,
            _ => return Err(Error::SetUnknownField),
        };
        let mut fields = self.civil().ok_or(Error::ValueNoValue)?;
        fields[index] = value;
        let wall = epoch_from_fields(&fields).map_err(|_| Error::SetInvalidDate)?;
        if fields_of(wall) != fields {
            return Err(Error::SetInvalidDate);
        }
        let utc = resolve(&self.zone, wall).map_err(|_| Error::SetInvalidDate)?;
        Ok(Stored {
            utc,
            zone: self.zone.clone(),
        })
    }

    /// The same instant, shown in the zone `zone`.
    ///
    /// # Errors
    /// [`Error::ConvertUnknownZone`] for a zone without data.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/partial.md#stored-converted` (definition).
    /// - Sources: none needed; see the method section.
    pub fn converted(&self, zone: &str) -> Result<Stored> {
        load_zone(zone).map_err(|_| Error::ConvertUnknownZone)?;
        Ok(Stored {
            utc: self.utc,
            zone: local_named(zone),
        })
    }

    /// The civil fields in UTC.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/partial.md#stored-utc_fields` (definition).
    /// - Sources: none needed; see the method section.
    pub fn utc_fields(&self) -> [i64; 6] {
        fields_of(self.utc)
    }

    /// The civil fields in `zone`.
    ///
    /// # Errors
    /// [`Error::ParseInvalidInZone`] when the zone has no period at the instant.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/partial.md#stored-local_fields` (definition).
    /// - Sources: none needed; see the method section.
    pub fn local_fields(&self, zone: &str) -> Result<[i64; 6]> {
        local_of(zone, self.utc)
    }

    /// The abbreviation and the compact offset of the zone at the instant, as `ABBR|+HHMM`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/partial.md#stored-zone_label` (definition).
    /// - Sources: none needed; see the method section.
    pub fn zone_label(&self) -> Option<String> {
        let (offset, abbr) = self.period()?;
        let offset = i32::try_from(offset).ok()?;
        Some(format!("{abbr}|{}", offset_compact(offset)))
    }
}

fn local_named(name: &str) -> Zone {
    Zone::Named {
        name: name.to_owned(),
        abbr: None,
    }
}

enum Wall {
    Gap,
    Unknown,
}

/// The instant of a wall clock reading in a zone.
fn resolve(zone: &Zone, wall: i64) -> std::result::Result<i64, Wall> {
    let (name, abbr) = match zone {
        Zone::Offset(o) => return Ok(wall - o),
        Zone::Named { name, abbr } => (name, abbr),
    };
    let data = load_zone(name).map_err(|_| Wall::Unknown)?;
    let found = periods_at_wall_in(&data, wall);
    let chosen = match abbr {
        Some(a) => found
            .iter()
            .find(|p| p.abbreviation.eq_ignore_ascii_case(a)),
        None => found.iter().min_by_key(|p| p.utoff),
    };
    match chosen {
        Some(p) => Ok(wall - i64::from(p.utoff)),
        None if found.is_empty() => Err(Wall::Gap),
        None => Err(Wall::Unknown),
    }
}

fn wall_of(date: [i64; 3], time: (i64, i64, i64)) -> Option<i64> {
    let wall = epoch_from_fields(&[date[0], date[1], date[2], 0, 0, 0]).ok()?
        + time.0 * 3600
        + time.1 * 60
        + time.2;
    (1..=9999).contains(&fields_of(wall)[0]).then_some(wall)
}

/// Reads a date from `text` and keeps the clock of `current` (midnight without a value). The
/// zone of the result is the local zone of `ctx`.
///
/// # Errors
/// The `date-only/...` errors of `spec/PROTOCOL.md`, section 1.6. A text of `None`, `""` or `0`
/// is [`Error::DateOnlyEmpty`].
///
/// # References
///
/// - Method: `docs/methods/partial.md#parse_date_only` (definition).
/// - Sources: none needed; see the method section.
pub fn parse_date_only(
    text: Option<&str>,
    current: Option<&Stored>,
    ctx: &Context,
    words: &WordTable,
    opts: &Options,
) -> Result<Stored> {
    let text = text.unwrap_or("");
    if text.is_empty() || text == "0" {
        return Err(Error::DateOnlyEmpty);
    }
    let forced = Options {
        duration: true,
        holidays: true,
        ..*opts
    };
    let unrecognized = |_| Error::DateOnlyUnrecognized;
    let state = state_for(ctx, words, &forced).map_err(unrecognized)?;
    let mut chunks: Vec<String> = normalize(text)
        .split_whitespace()
        .map(|c| match c.strip_suffix('.') {
            Some(day) if words.extra.ordinal_dot && digits(day) && day.len() <= 2 => day.to_owned(),
            _ => c.to_owned(),
        })
        .collect();
    if chunks.is_empty() {
        return Err(Error::DateOnlyUnrecognized);
    }
    if state
        .extract_zone(&mut chunks)
        .map_err(unrecognized)?
        .is_some()
    {
        return Err(Error::DateOnlyUnrecognized);
    }
    let (rest, time) = state.extract_time(chunks).map_err(unrecognized)?;
    if time.is_some() || rest.is_empty() {
        return Err(Error::DateOnlyUnrecognized);
    }
    let date = match state.date_part(&rest) {
        Ok(Part::Date(d, _) | Part::Iso(d) | Part::Keep(d)) => d,
        Ok(_) => return Err(Error::DateOnlyUnrecognized),
        Err(Error::ParseInvalidDate) => return Err(Error::DateOnlyInvalidDate),
        Err(_) => return Err(Error::DateOnlyUnrecognized),
    };
    let clock = current
        .and_then(Stored::civil)
        .map_or((0, 0, 0), |c| (c[3], c[4], c[5]));
    let zone = local_named(&state.zone);
    let wall = wall_of(date, clock).ok_or(Error::DateOnlyInvalidDate)?;
    let utc = resolve(&zone, wall).map_err(|w| match w {
        Wall::Gap => Error::DateOnlyInvalidInZone,
        Wall::Unknown => Error::DateOnlyUnrecognized,
    })?;
    Ok(Stored { utc, zone })
}

/// Reads a time from `text` and keeps the date of `current` (the date of the fixed clock without a
/// value). The zone of the result is the zone of the text, or the local zone.
///
/// # Errors
/// The `time-only/...` errors of `spec/PROTOCOL.md`, section 1.6. A text of `None`, `""` or `0`
/// is [`Error::TimeOnlyEmpty`].
///
/// # References
///
/// - Method: `docs/methods/partial.md#parse_time_only` (definition).
/// - Sources: none needed; see the method section.
pub fn parse_time_only(
    text: Option<&str>,
    current: Option<&Stored>,
    ctx: &Context,
    words: &WordTable,
    opts: &Options,
) -> Result<Stored> {
    let text = text.unwrap_or("");
    if text.is_empty() || text == "0" {
        return Err(Error::TimeOnlyEmpty);
    }
    let unrecognized = |_| Error::TimeOnlyUnrecognized;
    let state = state_for(ctx, words, opts).map_err(unrecognized)?;
    let mut chunks: Vec<String> = normalize(text)
        .split_whitespace()
        .map(|c| match c.to_lowercase().as_str() {
            "a.m." => "am".to_owned(),
            "p.m." => "pm".to_owned(),
            _ => c.to_owned(),
        })
        .collect();
    if chunks.is_empty() {
        return Err(Error::TimeOnlyUnrecognized);
    }
    if opts.other
        && chunks
            .iter()
            .any(|c| matches!(c.to_lowercase().as_str(), "noon" | "midnight"))
    {
        return Err(Error::TimeOnlyUnrecognized);
    }
    let zone = state.extract_zone(&mut chunks).map_err(unrecognized)?;
    let single = if let [one] = chunks.as_slice() {
        Some(one.clone())
    } else {
        None
    };
    if zone.is_some() && single.as_ref().is_some_and(|c| digits(c) && c.len() <= 2) {
        return Err(Error::TimeOnlyUnrecognized);
    }
    let now = (state.now_local[3], state.now_local[4]);
    let time = match single
        .as_deref()
        .filter(|_| !opts.iso)
        .and_then(|c| iso_time(c, now))
    {
        Some(t) => t,
        None => {
            if single.as_ref().is_some_and(|c| digits(c)) {
                return Err(Error::TimeOnlyUnrecognized);
            }
            let chunks = chunks.iter().map(|c| minute_fraction(c)).collect();
            match state.extract_time(chunks).map_err(unrecognized)? {
                (rest, Some(t)) if rest.is_empty() => valid_time(t).map_err(unrecognized)?,
                _ => return Err(Error::TimeOnlyUnrecognized),
            }
        }
    };
    let time = if time == (24, 0, 0) { (0, 0, 0) } else { time };
    let date = match current {
        Some(c) => {
            let f = c.civil().ok_or(Error::TimeOnlyUnrecognized)?;
            [f[0], f[1], f[2]]
        }
        None => state.today(),
    };
    let zone = zone.unwrap_or_else(|| local_named(&state.zone));
    let wall = wall_of(date, time).ok_or(Error::TimeOnlyInvalidDate)?;
    let utc = resolve(&zone, wall).map_err(|w| match w {
        Wall::Gap => Error::TimeOnlyInvalidInZone,
        Wall::Unknown => Error::TimeOnlyUnrecognized,
    })?;
    Ok(Stored { utc, zone })
}

/// `H:MM.f` as `H:MM:SS`: a fraction of a minute, rounded down to whole seconds.
fn minute_fraction(chunk: &str) -> String {
    if let Some((body, fraction)) = chunk.split_once('.') {
        if body.matches(':').count() == 1 && digits(fraction) {
            let seconds = scaled(fraction, 60);
            return format!("{body}:{seconds:02}");
        }
    }
    chunk.to_owned()
}

/// `fraction` (digits after the point) times `unit`, rounded down.
fn scaled(fraction: &str, unit: i64) -> i64 {
    let mut six: String = fraction.chars().take(6).collect();
    while six.len() < 6 {
        six.push('0');
    }
    number(&six) * unit / 1_000_000
}

/// The ISO 8601 time forms: `hh`, `hhmm`, `hhmmss`, with colons, a decimal fraction of the last
/// field, and the forms with an omitted leading field (`-mmss`, `-mm`, `--ss`). Omitted hours
/// and minutes come from `now`.
fn iso_time(text: &str, now: (i64, i64)) -> Option<(i64, i64, i64)> {
    let minus = text.bytes().take_while(|b| *b == b'-').count();
    if minus > 2 {
        return None;
    }
    let body = &text[minus..];
    let (main, fraction) = match body.split_once('.') {
        Some((m, f)) if digits(f) => (m, Some(f)),
        Some(_) => return None,
        None => (body, None),
    };
    let parts: Vec<i64> = if main.contains(':') {
        let p: Vec<&str> = main.split(':').collect();
        if !p.iter().all(|x| digits(x) && x.len() == 2) {
            return None;
        }
        p.iter().map(|x| number(x)).collect()
    } else if digits(main) && matches!(main.len(), 2 | 4 | 6) {
        (0..main.len() / 2)
            .map(|i| number(&main[2 * i..2 * i + 2]))
            .collect()
    } else {
        return None;
    };
    let (h, mut m, mut s);
    let unit = match (minus, parts.len()) {
        (0, 1) => {
            (h, m, s) = (parts[0], 0, 0);
            Some(3600)
        }
        (0, 2) => {
            (h, m, s) = (parts[0], parts[1], 0);
            Some(60)
        }
        (0, 3) => {
            (h, m, s) = (parts[0], parts[1], parts[2]);
            None
        }
        (1, 1) => {
            (h, m, s) = (now.0, parts[0], 0);
            Some(60)
        }
        (1, 2) => {
            (h, m, s) = (now.0, parts[0], parts[1]);
            None
        }
        (2, 1) => {
            (h, m, s) = (now.0, now.1, parts[0]);
            None
        }
        _ => return None,
    };
    if let (Some(unit), Some(f)) = (unit, fraction) {
        let seconds = scaled(f, unit);
        if unit == 3600 {
            m = seconds / 60;
            s = seconds % 60;
        } else {
            s = seconds;
        }
    }
    valid_time((h, m, s)).ok()
}

/// A date from the start of a list of words. Tries all tokens joined with blanks, then one token
/// fewer, and so on. An absent token reads as empty text. Gives the parse and the number of
/// tokens that it used, or `None` and 0.
///
/// # References
///
/// - Method: `docs/methods/partial.md#parse_prefix` (definition).
/// - Sources: none needed; see the method section.
pub fn parse_prefix(
    tokens: &[Option<String>],
    ctx: &Context,
    words: &WordTable,
    opts: &Options,
) -> (Option<Parsed>, usize) {
    for count in (1..=tokens.len()).rev() {
        let joined: Vec<&str> = tokens[..count]
            .iter()
            .map(|t| t.as_deref().unwrap_or(""))
            .collect();
        if let Ok(parsed) = parse_instant(&joined.join(" "), ctx, words, opts) {
            return (Some(parsed), count);
        }
        if let Some(offset) = joined.first().and_then(|t| letter_zone(t)) {
            if count >= 2 {
                let text = format!("{} {offset}", joined[1..].join(" "));
                if let Ok(parsed) = parse_instant(&text, ctx, words, opts) {
                    return (Some(parsed), count);
                }
            }
        }
    }
    (None, 0)
}

/// A first token of one letter, read as a zone with the table of military zone letters of
/// RFC 822, section 5.1 (signs as in `docs/DIFFERENCES.md`: `x` is +11:00). The offset as text.
fn letter_zone(token: &str) -> Option<String> {
    let mut chars = token.chars();
    let (Some(letter), None) = (chars.next(), chars.next()) else {
        return None;
    };
    let hours = match letter.to_ascii_uppercase() {
        b @ 'A'..='I' => -i64::from(b as u8 - b'A' + 1),
        b @ 'K'..='M' => -i64::from(b as u8 - b'K' + 10),
        b @ 'N'..='Y' => i64::from(b as u8 - b'N' + 1),
        'Z' => 0,
        _ => return None,
    };
    let sign = if hours < 0 { '-' } else { '+' };
    Some(format!("{sign}{:02}:00", hours.abs()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context() -> Context {
        Context::fixed()
    }

    fn time(text: Option<&str>) -> Result<Stored> {
        parse_time_only(
            text,
            None,
            &context(),
            &WordTable::english(),
            &Options::default(),
        )
    }

    #[test]
    fn fractions_stop_below_the_next_unit() {
        assert_eq!(iso_time("23:59.016666", (0, 0)), Some((23, 59, 0)));
        assert_eq!(iso_time("23.999999", (0, 0)), Some((23, 59, 59)));
        assert_eq!(iso_time("--09", (10, 20)), Some((10, 20, 9)));
        assert_eq!(iso_time("24:00.1", (0, 0)), None);
    }

    #[test]
    fn bad_input_is_a_typed_error_never_a_panic() {
        for text in [
            None,
            Some(""),
            Some("0"),
            Some("x"),
            Some("\u{0}"),
            Some("99:99"),
            Some("---1"),
        ] {
            assert!(time(text).is_err(), "{text:?}");
            let date = parse_date_only(
                text,
                None,
                &context(),
                &WordTable::english(),
                &Options::default(),
            );
            if !matches!(text, Some("99:99" | "---1")) {
                assert!(date.is_err(), "{text:?}");
            }
        }
        assert_eq!(time(None), Err(Error::TimeOnlyEmpty));
        assert_eq!(
            parse_date_only(
                Some("2040-02-30"),
                None,
                &context(),
                &WordTable::english(),
                &Options::default()
            ),
            Err(Error::DateOnlyInvalidDate)
        );
    }

    #[test]
    fn prefix_without_tokens_uses_none() {
        let r = parse_prefix(&[], &context(), &WordTable::english(), &Options::default());
        assert_eq!(r, (None, 0));
    }
}

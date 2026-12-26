//! Serialized values: split and join of dates, times, offsets and durations in compact text, and
//! the readings of a date in local time and in UTC.
//!
//! Decisions where the scenarios are silent: a text that does not have the exact form is absent
//! (`None`), never guessed; a field outside the range of its form is absent; the join of a date
//! with a field that is not a number is rejected with a typed error.

use crate::error::{Error, Result};
use crate::interval::{Interval, ParseOptions, Schedule};
use crate::language::WordTable;
use crate::parse_text::{Options, parse_instant};
use crate::settings::{Context, SerializedForm};
use crate::zone::period::{epoch_from_fields, fields_of, period_at_utc, period_at_wall};

const MAX_WHOLE: i64 = 1_000_000_000_000_000;

/// The kind of a serialized value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
    /// Six fields: year, month, day, hour, minute, second.
    Date,
    /// Three fields of a length of time, not limited to one day.
    Time,
    /// Three fields of a time of day.
    Hms,
    /// Three fields of an offset from UTC.
    Offset,
    /// Seven fields of a duration.
    Delta,
    /// Seven fields of a business duration.
    Business,
}

impl FieldKind {
    /// The kind of a name, or `None` for an unknown name.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/serialized.md#fieldkind-from_name` (definition).
    /// - Sources: none needed; see the method section.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "date" => Self::Date,
            "time" => Self::Time,
            "hms" => Self::Hms,
            "offset" => Self::Offset,
            "delta" => Self::Delta,
            "business" => Self::Business,
            _ => return None,
        })
    }
}

/// One field of a list that is joined.
#[derive(Clone, Debug, PartialEq)]
pub enum Field {
    /// A whole number.
    Int(i64),
    /// A number with a fraction.
    Float(f64),
    /// A text.
    Text(String),
    /// No value.
    Missing,
}

/// The length of a business day in hours and of a business week in days.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BusinessDay {
    /// Hours of a business day, at least 1.
    pub day_hours: i64,
    /// Days of a business week, 1 to 7.
    pub week_days: i64,
}

impl BusinessDay {
    /// The business day of the settings of a context. Unreadable settings give 8 hours and 5 days.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/serialized.md#businessday-from_context` (definition).
    /// - Sources: none needed; see the method section.
    pub fn from_context(ctx: &Context) -> Self {
        let clock = |name: &str| -> Option<i64> {
            let text = ctx.get(name).ok()?;
            let mut parts = text.split(':').map(|p| p.parse::<i64>().ok());
            let (h, m) = (parts.next()??, parts.next().flatten().unwrap_or(0));
            Some(h * 60 + m)
        };
        let day = if ctx.get("businessdayallhours").is_ok_and(|v| v == "1") {
            Some(24)
        } else {
            clock("businessdaystart")
                .zip(clock("businessdayend"))
                .map(|(a, b)| (b - a) / 60)
        };
        let number = |name: &str| ctx.get(name).ok()?.parse::<i64>().ok();
        let week = number("businessweekstart")
            .zip(number("businessweekend"))
            .map(|(a, b)| (b - a).rem_euclid(7) + 1);
        Self {
            day_hours: day.filter(|d| *d >= 1).unwrap_or(8),
            week_days: week.unwrap_or(5),
        }
    }
}

fn digits(text: &str) -> Option<i64> {
    if text.is_empty() || text.len() > 15 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

/// A number of a field text: sign if written, whole part, fraction.
struct Num {
    sign: Option<bool>,
    whole: i64,
    frac: f64,
}

fn read_num(part: &str, allow_frac: bool) -> Option<Num> {
    let (sign, rest) = match part.as_bytes().first()? {
        b'-' => (Some(true), &part[1..]),
        b'+' => (Some(false), &part[1..]),
        _ => (None, part),
    };
    let (whole, frac) = match rest.split_once('.') {
        Some((w, f)) if allow_frac => {
            let digits_of_frac = digits(f)?;
            let _ = digits_of_frac;
            (digits(w)?, format!("0.{f}").parse::<f64>().ok()?)
        }
        Some(_) => return None,
        None => (digits(rest)?, 0.0),
    };
    Some(Num { sign, whole, frac })
}

/// Reads colon fields into `slots` places, aligned to the right. A sign carries to the later
/// fields until another sign. `None` for an empty or non-numeric field or too many fields.
fn read_colons(text: &str, slots: usize, allow_frac: bool) -> Option<(Vec<i64>, Vec<f64>)> {
    let parts: Vec<&str> = text.split(':').collect();
    if parts.len() > slots {
        return None;
    }
    let mut whole = vec![0_i64; slots];
    let mut frac = vec![0.0_f64; slots];
    let offset = slots - parts.len();
    let mut negative = false;
    for (index, part) in parts.iter().enumerate() {
        let number = read_num(part, allow_frac)?;
        if let Some(sign) = number.sign {
            negative = sign;
        }
        let sign = if negative { -1 } else { 1 };
        whole[offset + index] = sign * number.whole;
        frac[offset + index] = f64::from(sign as i32) * number.frac;
    }
    Some((whole, frac))
}

/// Text of fields where a sign carries to the later fields: `-1:30` is minus one and minus
/// thirty. A positive field after a negative one has an explicit plus.
fn carry_text(fields: &[i64]) -> String {
    let mut negative = false;
    let parts: Vec<String> = fields
        .iter()
        .map(|&v| {
            let size = v.unsigned_abs();
            if v < 0 && !negative {
                negative = true;
                format!("-{size}")
            } else if v < 0 {
                size.to_string()
            } else if v > 0 && negative {
                format!("+{size}")
            } else {
                size.to_string()
            }
        })
        .collect();
    parts.join(":")
}

fn narrow(value: i128) -> Option<i64> {
    i64::try_from(value).ok().filter(|v| v.abs() <= MAX_WHOLE)
}

/// How far the fields of a duration are carried to larger units.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Carry {
    /// Months to years, seconds to minutes to hours.
    Clock,
    /// Also hours to days and days to weeks.
    Days,
}

/// Moves the fractions of the fields to the smaller units. A fraction of a second is cut off.
fn spread(whole: &mut [i64], frac: &mut [f64], day_hours: i64) -> Option<()> {
    let ratio = [12.0, 30.436_875, 7.0, day_hours as f64, 60.0, 60.0, 1.0];
    let target = [1_usize, 3, 3, 4, 5, 6, 6];
    for i in 0..7 {
        let f = frac[i];
        if f == 0.0 {
            continue;
        }
        let moved = f * ratio[i];
        let step = moved.trunc();
        let t = target[i];
        whole[t] = whole[t].checked_add(step as i64)?;
        if i != 6 {
            frac[t] += moved - step;
        }
    }
    Some(())
}

fn normalize(f: &[i64], business: bool, day: BusinessDay, carry: Carry) -> Option<[i64; 7]> {
    let mut v: Vec<i128> = f.iter().map(|&x| i128::from(x)).collect();
    let months = v[0] * 12 + v[1];
    v[0] = months / 12;
    v[1] = months % 12;
    let seconds = v[4] * 3600 + v[5] * 60 + v[6];
    let hours = seconds / 3600;
    v[5] = seconds % 3600 / 60;
    v[6] = seconds % 60;
    v[4] = hours;
    if carry == Carry::Days {
        let day_hours = i128::from(if business { day.day_hours } else { 24 }.max(1));
        v[3] += hours / day_hours;
        v[4] = hours % day_hours;
        let week_days = i128::from(if business { day.week_days } else { 7 }.max(1));
        if !business || v[2] != 0 {
            v[2] += v[3] / week_days;
            v[3] %= week_days;
        }
    }
    let mut out = [0_i64; 7];
    for (slot, value) in out.iter_mut().zip(v) {
        *slot = narrow(value)?;
    }
    Some(out)
}

fn split_date(text: &str) -> Option<Vec<i64>> {
    let b = text.as_bytes();
    let shape = match b.len() {
        16 => "NNNNNNNNNN:NN:NN",
        14 => "NNNNNNNNNNNNNN",
        19 => "NNNN-NN-NN-NN:NN:NN",
        _ => return None,
    };
    let mut numbers = Vec::new();
    let mut run = String::new();
    for (&c, s) in b.iter().zip(shape.bytes()) {
        if s == b'N' && c.is_ascii_digit() {
            run.push(char::from(c));
        } else if s == c {
            numbers.push(std::mem::take(&mut run));
        } else {
            return None;
        }
    }
    numbers.push(run);
    let joined: String = numbers.concat();
    let widths = [4, 2, 2, 2, 2, 2];
    let mut at = 0;
    let mut out = Vec::new();
    for w in widths {
        out.push(digits(joined.get(at..at + w)?)?);
        at += w;
    }
    Some(out)
}

fn split_clock(text: &str, offset: bool) -> Option<Vec<i64>> {
    let (negative, body) = match (offset, text.as_bytes().first()) {
        (true, Some(b'-')) => (true, &text[1..]),
        (true, Some(b'+')) => (false, &text[1..]),
        _ => (false, text),
    };
    let fields: [i64; 3] = if body.contains(':') {
        let parts: Vec<&str> = body.split(':').collect();
        if !(2..=3).contains(&parts.len()) || parts[0].len() > 2 {
            return None;
        }
        if parts[1..].iter().any(|p| p.len() != 2) {
            return None;
        }
        let mut f = [0; 3];
        for (slot, part) in f.iter_mut().zip(&parts) {
            *slot = digits(part)?;
        }
        f
    } else {
        let pair = |at: usize| digits(body.get(at..at + 2)?);
        match body.len() {
            1 | 2 => [digits(body)?, 0, 0],
            4 => [pair(0)?, pair(2)?, 0],
            6 => [pair(0)?, pair(2)?, pair(4)?],
            _ => return None,
        }
    };
    let ok = if offset {
        fields[0] <= 23 && fields[1] <= 59 && fields[2] <= 59
    } else {
        fields[1] <= 59
            && fields[2] <= 59
            && (fields[0] < 24 || (fields[0] == 24 && fields[1] + fields[2] == 0))
    };
    if !ok {
        return None;
    }
    let sign = if negative { -1 } else { 1 };
    Some(fields.iter().map(|f| f * sign).collect())
}

fn split_time(text: &str, no_normalize: bool) -> Option<Vec<i64>> {
    let (whole, _) = read_colons(text, 3, false)?;
    if no_normalize {
        return Some(whole);
    }
    Some(clock_of(whole[0] * 3600 + whole[1] * 60 + whole[2]).to_vec())
}

fn clock_of(seconds: i64) -> [i64; 3] {
    [seconds / 3600, seconds % 3600 / 60, seconds % 60]
}

fn split_delta(
    text: &str,
    business: bool,
    no_normalize: bool,
    day: BusinessDay,
) -> Option<Vec<i64>> {
    let (mut whole, mut frac) = if text.is_empty() {
        (vec![0; 7], vec![0.0; 7])
    } else {
        read_colons(text, 7, true)?
    };
    spread(
        &mut whole,
        &mut frac,
        if business { day.day_hours } else { 24 },
    )?;
    if no_normalize {
        return Some(whole);
    }
    Some(normalize(&whole, business, day, Carry::Days)?.to_vec())
}

/// Splits the text of a value into its ordered fields. `None` is an absent value: the text is
/// not valid for the kind. `no_normalize` keeps the fields of a time or a duration as written.
///
/// # References
///
/// - Method: `docs/methods/serialized.md#split_fields` (definition).
/// - Sources: none needed; see the method section.
pub fn split_fields(
    kind: FieldKind,
    text: &str,
    no_normalize: bool,
    day: BusinessDay,
) -> Option<Vec<i64>> {
    match kind {
        FieldKind::Date => split_date(text),
        FieldKind::Hms => split_clock(text, false),
        FieldKind::Offset => split_clock(text, true),
        FieldKind::Time => split_time(text, no_normalize),
        FieldKind::Delta => split_delta(text, false, no_normalize, day),
        FieldKind::Business => split_delta(text, true, no_normalize, day),
    }
}

fn whole_of(field: &Field) -> Option<i64> {
    match field {
        Field::Int(v) if v.unsigned_abs() <= MAX_WHOLE as u64 => Some(*v),
        Field::Missing => Some(0),
        _ => None,
    }
}

fn join_date(fields: &[Field], form: SerializedForm) -> Result<Option<String>> {
    if fields.len() != 6 {
        return Ok(None);
    }
    if fields
        .iter()
        .any(|f| matches!(f, Field::Text(_) | Field::Float(_)))
    {
        return Err(Error::SetNonNumericField);
    }
    let mut v = [0_i64; 6];
    for (slot, field) in v.iter_mut().zip(fields) {
        match field {
            Field::Int(n) if *n >= 0 => *slot = *n,
            _ => return Ok(None),
        }
    }
    if v[0] > 9999 || v[1..].iter().any(|&n| n > 99) {
        return Ok(None);
    }
    Ok(Some(date_text(v, form)))
}

/// The text of date fields in the form of the setting `SerializedForm`.
///
/// # References
///
/// - Method: `docs/methods/serialized.md#date_text` (definition).
/// - Sources: none needed; see the method section.
pub fn date_text(v: [i64; 6], form: SerializedForm) -> String {
    let [y, mo, d, h, mi, s] = v;
    match form {
        SerializedForm::Compact => format!("{y:04}{mo:02}{d:02}{h:02}:{mi:02}:{s:02}"),
        SerializedForm::Digits => format!("{y:04}{mo:02}{d:02}{h:02}{mi:02}{s:02}"),
        SerializedForm::Dashed => format!("{y:04}-{mo:02}-{d:02}-{h:02}:{mi:02}:{s:02}"),
    }
}

fn join_clock(fields: &[Field], offset: bool) -> Option<String> {
    if fields.len() > 3 {
        return None;
    }
    let mut v = [0_i64; 3];
    for (slot, field) in v.iter_mut().zip(fields) {
        *slot = whole_of(field)?;
    }
    if offset {
        let negative = v.iter().any(|&n| n < 0);
        let positive = v.iter().any(|&n| n > 0);
        if negative && positive {
            return None;
        }
        if v[0].abs() > 23 || v[1].abs() > 59 || v[2].abs() > 59 {
            return None;
        }
        let sign = if negative { '-' } else { '+' };
        Some(format!(
            "{sign}{:02}:{:02}:{:02}",
            v[0].abs(),
            v[1].abs(),
            v[2].abs()
        ))
    } else {
        let ok = v.iter().all(|&n| n >= 0)
            && v[1] <= 59
            && v[2] <= 59
            && (v[0] < 24 || (v[0] == 24 && v[1] + v[2] == 0));
        ok.then(|| format!("{:02}:{:02}:{:02}", v[0], v[1], v[2]))
    }
}

fn join_time(fields: &[Field], no_normalize: bool) -> Option<String> {
    if fields.len() > 3 {
        return None;
    }
    let mut v = [0_i64; 3];
    let offset = 3 - fields.len();
    for (index, field) in fields.iter().enumerate() {
        v[offset + index] = whole_of(field)?;
    }
    if !no_normalize {
        v = clock_of(v[0] * 3600 + v[1] * 60 + v[2]);
    }
    Some(carry_text(&v))
}

fn join_delta(
    fields: &[Field],
    business: bool,
    no_normalize: bool,
    day: BusinessDay,
) -> Option<String> {
    if fields.len() > 7 {
        return None;
    }
    let mut whole = vec![0_i64; 7];
    let mut frac = vec![0.0_f64; 7];
    let offset = 7 - fields.len();
    for (index, field) in fields.iter().enumerate() {
        let at = offset + index;
        match field {
            Field::Float(value) if value.is_finite() && value.abs() <= MAX_WHOLE as f64 => {
                whole[at] = value.trunc() as i64;
                frac[at] = value.fract();
            }
            other => whole[at] = whole_of(other)?,
        }
    }
    spread(
        &mut whole,
        &mut frac,
        if business { day.day_hours } else { 24 },
    )?;
    if no_normalize {
        return Some(carry_text(&whole));
    }
    Some(carry_text(&normalize(&whole, business, day, Carry::Days)?))
}

/// Joins ordered fields into the text of a value. `Ok(None)` is an absent value: the list is not
/// valid for the kind.
///
/// # Errors
/// [`Error::SetNonNumericField`] when a date has a field that is not a whole number.
///
/// # References
///
/// - Method: `docs/methods/serialized.md#join_fields` (definition).
/// - Sources: none needed; see the method section.
pub fn join_fields(
    kind: FieldKind,
    fields: &[Field],
    no_normalize: bool,
    form: SerializedForm,
    day: BusinessDay,
) -> Result<Option<String>> {
    Ok(match kind {
        FieldKind::Date => return join_date(fields, form),
        FieldKind::Hms => join_clock(fields, false),
        FieldKind::Offset => join_clock(fields, true),
        FieldKind::Time => join_time(fields, no_normalize),
        FieldKind::Delta => join_delta(fields, false, no_normalize, day),
        FieldKind::Business => join_delta(fields, true, no_normalize, day),
    })
}

/// The reading of a date: the fields and the text of the stored form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DateReading {
    /// Year, month, day, hour, minute, second.
    pub fields: [i64; 6],
    /// The stored text in the form of the context.
    pub text: String,
}

/// Reads date text and gives its fields. Without a selector, or with an unknown one, the fields
/// are those of the zone of the text (the zone of the context when the text has none); the
/// selector `local` gives the fields in the zone of the context, and `gmt` the fields in UTC.
///
/// # Errors
/// The `parse` error of the text. An unrecognised or empty text is [`Error::ValueNoValue`].
///
/// # References
///
/// - Method: `docs/methods/serialized.md#read_date` (definition).
/// - Sources: none needed; see the method section.
pub fn read_date(text: &str, ctx: &Context, selector: Option<&str>) -> Result<DateReading> {
    let parsed = parse_instant(text, ctx, &WordTable::english(), &Options::default()).map_err(
        |e| match e {
            Error::ParseUnrecognized | Error::ParseEmpty => Error::ValueNoValue,
            other => other,
        },
    )?;
    let wall = epoch_from_fields(&parsed.fields)?;
    let period = period_at_wall(&parsed.zone, wall, false)?.ok_or(Error::ParseInvalidInZone)?;
    let utc = wall - i64::from(period.utoff);
    let fields = match selector {
        Some("local") => parsed.fields,
        Some("gmt") => fields_of(utc),
        _ => match (&parsed.source, parsed.source_zone.as_deref()) {
            (Some(crate::parse_text::Zone::Offset(o)), _) => fields_of(utc + *o),
            (_, Some(z)) => match period_at_utc(z, utc) {
                Ok(Some(p)) => fields_of(utc + i64::from(p.utoff)),
                _ => parsed.fields,
            },
            _ => parsed.fields,
        },
    };
    let form = match ctx.get("serializedform").as_deref() {
        Ok("1") => SerializedForm::Digits,
        Ok("2") => SerializedForm::Dashed,
        _ => SerializedForm::Compact,
    };
    Ok(DateReading {
        fields,
        text: date_text(fields, form),
    })
}

/// The reading of a duration: seven fields and their text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DurationReading {
    /// Year, month, week, day, hour, minute, second.
    pub fields: [i64; 7],
    /// The fields as text.
    pub text: String,
}

/// Reads duration text: colon fields (with fractions and a carried sign) or the words of the
/// interval grammar. Hours do not carry to days.
///
/// # Errors
/// [`Error::ParseEmptyDuration`] for an empty text, [`Error::ParseNonNumericField`] for an empty
/// field between colons, [`Error::ParseInvalidDuration`] for other text that is not a duration.
///
/// # References
///
/// - Method: `docs/methods/serialized.md#read_duration` (definition).
/// - Sources: none needed; see the method section.
pub fn read_duration(text: &str, day: BusinessDay) -> Result<DurationReading> {
    let lower = text.to_lowercase();
    let mut tokens: Vec<&str> = lower.split_whitespace().collect();
    let business = tokens.contains(&"business");
    tokens.retain(|t| *t != "business");
    let numeric = tokens.len() == 1
        && tokens[0]
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b':' | b'.' | b'+' | b'-'));
    let fields = if numeric {
        let token = tokens[0];
        if token.contains(':') && token.split(':').any(str::is_empty) {
            return Err(Error::ParseNonNumericField);
        }
        let (mut whole, mut frac) =
            read_colons(token, 7, true).ok_or(Error::ParseInvalidDuration)?;
        spread(
            &mut whole,
            &mut frac,
            if business { day.day_hours } else { 24 },
        )
        .ok_or(Error::ParseInvalidDuration)?;
        normalize(&whole, business, day, Carry::Clock).ok_or(Error::ParseInvalidDuration)?
    } else {
        let seconds = day.day_hours.saturating_mul(3600);
        let schedule = Schedule::new(seconds, day.week_days)?;
        Interval::parse(text, &ParseOptions::default(), &schedule)?.fields()
    };
    Ok(DurationReading {
        fields,
        text: carry_text(&fields),
    })
}

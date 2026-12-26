//! Which fields a text supplied (completeness), and the pattern reading of a text.
//!
//! Completeness is a property of the form of the text. A form that fills a field from the clock
//! or from a default that the text implies (`noon`, `02/29`, `in 2 hours`) counts as supplying it.
//! An ISO 8601 date form supplies only the parts that it writes, and no time of day.
//! Decisions where the scenarios are silent: the ISO forms with six or eight digits supply month
//! and day; a time of day with a name (`noon`) or a fraction supplies hour, minute and second.

use super::{
    Clock, Context, Error, Options, Parsed, Part, Result, WordTable, epoch_from_fields, fields_of,
    state_for,
};

fn all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// Month and day flags of a date text.
///
/// # References
///
/// - Method: `docs/methods/supplied.md#date_text_flags` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: flag rules set by the scenarios; no published source
#[must_use]
pub fn date_text_flags(text: &str) -> [bool; 2] {
    let t = text.trim();
    if t.contains(['W', 'w']) {
        return [true, true];
    }
    if t.starts_with("---") {
        return [true, true];
    }
    if let Some(rest) = t.strip_prefix("--") {
        return if rest.contains('-') {
            [true, true]
        } else {
            [true, false]
        };
    }
    if t.bytes().all(|b| b.is_ascii_digit() || b == b'-') && !t.is_empty() {
        let parts: Vec<&str> = t.split('-').collect();
        return match parts.as_slice() {
            [one] if one.len() == 4 => [false, false],
            [_] => [true, true],
            [_, second] if second.len() == 3 => [true, true],
            [_, _] => [true, false],
            _ => [true, true],
        };
    }
    [true, true]
}

/// Hour, minute and second flags of a text that has a time of day.
///
/// # References
///
/// - Method: `docs/methods/supplied.md#time_text_flags` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: flag rules set by the scenarios; no published source
#[must_use]
pub fn time_text_flags(text: &str) -> [bool; 3] {
    let chunks: Vec<&str> = text.split_whitespace().collect();
    for chunk in &chunks {
        let lower = chunk.to_lowercase();
        if lower == "noon" || lower == "midnight" {
            return [true; 3];
        }
        let clock = match chunk.find('T') {
            Some(at) if chunk.contains(':') => &chunk[at + 1..],
            _ => chunk,
        };
        if clock.contains(':') {
            let end = clock
                .find(|c: char| !(c.is_ascii_digit() || c == ':'))
                .unwrap_or(clock.len());
            let parts = clock[..end].split(':').count();
            if clock[end..].starts_with(['.', ',']) {
                return [true; 3];
            }
            return [true, true, parts >= 3];
        }
    }
    for chunk in &chunks {
        let lower = chunk.to_lowercase();
        let digits = lower.trim_end_matches("am").trim_end_matches("pm");
        if all_digits(digits)
            && digits.len() <= 2
            && (digits.len() != lower.len() || chunks.len() > 1)
        {
            return [true, false, false];
        }
    }
    if chunks.len() == 1 && all_digits(chunks[0]) {
        return match chunks[0].len() {
            2 => [true, false, false],
            4 => [true, true, false],
            _ => [true; 3],
        };
    }
    [true; 3]
}

fn read_number(rest: &mut &str, most: usize) -> Option<i64> {
    let n = rest
        .bytes()
        .take(most)
        .take_while(u8::is_ascii_digit)
        .count();
    if n == 0 {
        return None;
    }
    let (digits, tail) = rest.split_at(n);
    *rest = tail;
    digits.parse().ok()
}

/// Reads `text` with a pattern of the directives `%Y`, `%m`, `%d`, `%H`, `%M`, `%S` and `%%`.
///
/// A missing date part is the date of the clock when the pattern has no date directive; with a
/// date directive a missing month or day is 1. A missing time part is 0 when the pattern has a time
/// directive, and the omitted-time setting of `ctx` otherwise.
///
/// # Errors
/// [`Error::PatternEmpty`] for an empty text, [`Error::PatternUnrecognized`] when the text does not
/// fit or the pattern has another directive, [`Error::PatternInvalidDate`] for a date that does not
/// exist, and [`Error::PatternInvalidInZone`] for a time that the local zone skips.
///
/// # References
///
/// - Method: `docs/methods/supplied.md#parse_pattern` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
pub fn parse_pattern(
    pattern: &str,
    text: &str,
    ctx: &Context,
    words: &WordTable,
    opts: &Options,
) -> Result<Parsed> {
    if text.is_empty() {
        return Err(Error::PatternEmpty);
    }
    let state = state_for(ctx, words, opts).map_err(|_| Error::PatternUnrecognized)?;
    let mut found: [Option<i64>; 6] = [None; 6];
    let mut rest = text;
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        if c == '%' {
            let (slot, most) = match chars.next() {
                Some('Y') => (0, 4),
                Some('m') => (1, 2),
                Some('d') => (2, 2),
                Some('H') => (3, 2),
                Some('M') => (4, 2),
                Some('S') => (5, 2),
                Some('%') => {
                    rest = rest.strip_prefix('%').ok_or(Error::PatternUnrecognized)?;
                    continue;
                }
                _ => return Err(Error::PatternUnrecognized),
            };
            if found[slot].is_some() {
                return Err(Error::PatternUnrecognized);
            }
            found[slot] = Some(read_number(&mut rest, most).ok_or(Error::PatternUnrecognized)?);
        } else {
            rest = rest.strip_prefix(c).ok_or(Error::PatternUnrecognized)?;
        }
    }
    if !rest.is_empty() {
        return Err(Error::PatternUnrecognized);
    }
    let has_date = found[..3].iter().any(Option::is_some);
    let has_time = found[3..].iter().any(Option::is_some);
    let today = state.today();
    let date = if has_date {
        [
            found[0].unwrap_or(today[0]),
            found[1].unwrap_or(1),
            found[2].unwrap_or(1),
        ]
    } else {
        today
    };
    let curr = matches!(ctx.clock(), Clock::Fixed(_) | Clock::Running(_))
        && ctx
            .get("omittedtime")
            .is_ok_and(|v| v.eq_ignore_ascii_case("curr"));
    let time = if has_time || !curr {
        [
            found[3].unwrap_or(0),
            found[4].unwrap_or(0),
            found[5].unwrap_or(0),
        ]
    } else {
        [state.now_local[3], state.now_local[4], state.now_local[5]]
    };
    let fields = [date[0], date[1], date[2], time[0], time[1], time[2]];
    let valid = epoch_from_fields(&fields).is_ok_and(|e| fields_of(e) == fields)
        && (1..=9999).contains(&date[0])
        && time[0] < 24
        && time[1] < 60
        && time[2] < 60;
    if !valid {
        return Err(Error::PatternInvalidDate);
    }
    let supplied = [
        true,
        true,
        !has_time || found[3].is_some(),
        !has_time || found[4].is_some(),
        !has_time || found[5].is_some(),
    ];
    state
        .compose(Part::Full(fields), None, &None, supplied)
        .map_err(|e| match e {
            Error::ParseInvalidInZone => Error::PatternInvalidInZone,
            _ => Error::PatternInvalidDate,
        })
}

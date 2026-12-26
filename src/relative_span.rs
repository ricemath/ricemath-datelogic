//! Spans of time written as text: `in 3 days`, `2 hours ago`, `-3 days`, `3 weeks, 2 days ago`,
//! `in 1.5 hours`, `in 2 business days`.
//!
//! This module reads the words only; the calendar work is in `parse_text`.
//!
//! Decisions where the scenarios are silent:
//! * A single-letter unit is refused (`in 3 d`), except `s`, and `d` glued to the number (`3d`).
//! * A fraction is allowed for minutes, hours, days and weeks, and only when the result is a
//!   whole number of seconds. The decimal comma is never read as a point.
//! * A sign before the number turns the direction; the two signs multiply.
//! * Two direction words (`in 3 days ago`) are refused.

/// The unit of one term.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// Seconds (also the result of a fraction).
    Second,
    /// Minutes.
    Minute,
    /// Hours.
    Hour,
    /// Days.
    Day,
    /// Weeks.
    Week,
    /// Months.
    Month,
    /// Years.
    Year,
}

/// A span of time: terms with a count and a unit, a direction and the business flag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Span {
    /// Each term has its signed count (the sign of the number only) and its unit.
    pub terms: Vec<(i64, Kind)>,
    /// `1` for later, `-1` for earlier.
    pub direction: i64,
    /// The units count working days and working hours.
    pub business: bool,
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// A number word up to ninety-nine (`ten`, `twenty`, `thirty-one`).
pub(crate) fn number_word(w: &str) -> Option<i64> {
    const ONES: [&str; 20] = [
        "zero",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
    ];
    const TENS: [&str; 8] = [
        "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
    ];
    if let Some(i) = ONES.iter().position(|n| *n == w) {
        return i64::try_from(i).ok();
    }
    let (head, tail) = match w.split_once('-') {
        Some((h, t)) => (h, Some(t)),
        None => (w, None),
    };
    let tens = i64::try_from(TENS.iter().position(|n| *n == head)?).ok()? * 10 + 20;
    match tail {
        None => Some(tens),
        Some(t) => {
            let one = ONES.iter().position(|n| *n == t)?;
            (1..=9)
                .contains(&one)
                .then(|| tens + i64::try_from(one).unwrap_or(0))
        }
    }
}

fn unit(word: &str, glued: bool) -> Option<Kind> {
    Some(match word {
        "second" | "seconds" | "sec" | "secs" | "s" => Kind::Second,
        "minute" | "minutes" | "min" | "mins" | "mn" => Kind::Minute,
        "hour" | "hours" | "hr" | "hrs" => Kind::Hour,
        "day" | "days" => Kind::Day,
        "d" if glued => Kind::Day,
        "week" | "weeks" | "wk" | "wks" => Kind::Week,
        "month" | "months" => Kind::Month,
        "year" | "years" | "yr" | "yrs" => Kind::Year,
        _ => return None,
    })
}

fn seconds_per(kind: Kind) -> Option<i64> {
    match kind {
        Kind::Minute => Some(60),
        Kind::Hour => Some(3600),
        Kind::Day => Some(86_400),
        Kind::Week => Some(604_800),
        _ => None,
    }
}

/// A count: sign, digits with an optional fraction, or a number word.
fn count(word: &str, kind: Kind) -> Option<(i64, Kind)> {
    let (negative, body) = match word.as_bytes().first()? {
        b'+' => (false, &word[1..]),
        b'-' => (true, &word[1..]),
        _ => (false, word),
    };
    let sign = if negative { -1 } else { 1 };
    if let Some((whole, fraction)) = body.split_once('.') {
        if !digits(whole) || !digits(fraction) || fraction.len() > 6 || whole.len() > 12 {
            return None;
        }
        let scale = 10_i64.pow(u32::try_from(fraction.len()).ok()?);
        let scaled = whole.parse::<i64>().ok()? * scale + fraction.parse::<i64>().ok()?;
        let total = scaled.checked_mul(seconds_per(kind)?)?;
        if total % scale != 0 {
            return None;
        }
        return Some((sign * (total / scale), Kind::Second));
    }
    let n = if digits(body) && body.len() <= 12 {
        body.parse::<i64>().ok()?
    } else {
        number_word(body)?
    };
    Some((sign * n, kind))
}

/// Reads lower-case words as a span, or `None` when they are no span.
pub(crate) fn read_span(words: &[&str]) -> Option<Span> {
    let mut items: Vec<String> = Vec::new();
    for w in words {
        // `3d`: a count with the letter `d` glued to it.
        match w.strip_suffix('d') {
            Some(n) if digits(n) => {
                items.push(n.to_owned());
                items.push("d!".to_owned());
            }
            _ => items.push((*w).to_owned()),
        }
    }
    let business = items.iter().any(|w| w == "business");
    items.retain(|w| w != "business");
    if items.first().is_some_and(|w| w == "exactly") {
        items.remove(0);
    }
    let mut direction = 0;
    let set = |d: i64, current: &mut i64| {
        if *current != 0 {
            return false;
        }
        *current = d;
        true
    };
    match items.first().map(String::as_str) {
        Some("in") => {
            set(1, &mut direction);
            items.remove(0);
        }
        Some("ago") => {
            set(-1, &mut direction);
            items.remove(0);
        }
        _ => {}
    }
    let n = items.len();
    let tail = |k: usize, a: &str, b: &str| {
        n >= k
            && items[n - k..]
                .iter()
                .map(String::as_str)
                .eq([a, b][2 - k..].iter().copied())
    };
    let trailing: Option<(usize, i64)> = if tail(2, "from", "now") {
        Some((2, 1))
    } else if tail(2, "before", "now") {
        Some((2, -1))
    } else {
        match items.last().map(String::as_str) {
            Some("ago") => Some((1, -1)),
            Some("later" | "hence" | "in") => Some((1, 1)),
            _ => None,
        }
    };
    if let Some((k, d)) = trailing {
        if !set(d, &mut direction) {
            return None;
        }
        items.truncate(n - k);
    }
    if items.is_empty() || items.len() % 2 != 0 {
        return None;
    }
    let mut terms = Vec::new();
    for pair in items.chunks(2) {
        let glued = pair[1] == "d!";
        let kind = unit(pair[1].trim_end_matches('!'), glued)?;
        terms.push(count(&pair[0], kind)?);
    }
    Some(Span {
        terms,
        direction: if direction == 0 { 1 } else { direction },
        business,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_are_read_with_direction_and_units() {
        let s = read_span(&["3", "weeks", "2", "days", "ago"]).unwrap();
        assert_eq!(s.direction, -1);
        assert_eq!(s.terms, vec![(3, Kind::Week), (2, Kind::Day)]);
        assert_eq!(
            read_span(&["in", "1.5", "hours"]).unwrap().terms,
            vec![(5400, Kind::Second)]
        );
        assert!(read_span(&["in", "3", "d"]).is_none());
        assert!(read_span(&["in", "3d"]).is_some());
        assert!(read_span(&["in", "3", "days", "ago"]).is_none());
    }

    #[test]
    fn bad_spans_give_none_and_never_panic() {
        for text in [
            vec![],
            vec!["in"],
            vec!["ago"],
            vec!["+"],
            vec!["in", "1.", "day"],
            vec!["-"],
        ] {
            assert!(read_span(&text).is_none());
        }
        assert_eq!(number_word("thirty-one"), Some(31));
        assert_eq!(number_word("thirty-zero"), None);
    }
}

//! The duration value: seven fields, a mode and a type, with its text forms, changes,
//! conversions and render patterns.
//!
//! Fields are in the order year, month, week, day, hour, minute, second. A year has 31 556 952
//! seconds and a month 2 629 746 seconds (the average Gregorian year of 365.2425 days). A business
//! interval measures the same average lengths in business time: a business day is the length of
//! the working day, a business week is the number of working days of a week, and a business year
//! and a business month have the share of working days of the average calendar.

use crate::error::{Error, Result};

/// The names of the seven fields, in order.
pub const FIELD_LETTERS: [char; 7] = ['y', 'M', 'w', 'd', 'h', 'm', 's'];

/// The largest absolute value of one field that the library accepts.
pub const MAX_FIELD: i64 = 1_000_000_000_000_000;

const STANDARD_SECONDS: [i128; 7] = [31_556_952, 2_629_746, 604_800, 86_400, 3_600, 60, 1];
const WEEK_SECONDS: i128 = 604_800;

/// Which fields of a duration count together in the one-call rendering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Calc {
    /// Only units of a fixed length: years with months, weeks with days, hours with minutes and
    /// seconds.
    Exact,
    /// Also days with hours.
    Semi,
    /// All units, with the mean length of a year.
    Approx,
}

impl Calc {
    /// The calculation of a name: `exact`, `semi` or `approx`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#calc-from_name` (definition).
    /// - Sources: none needed; see the method section.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "exact" => Some(Self::Exact),
            "semi" => Some(Self::Semi),
            "approx" => Some(Self::Approx),
            _ => None,
        }
    }
}

/// The mode of an interval.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Calendar time.
    Standard,
    /// Business time.
    Business,
}

impl Mode {
    /// The name of the mode: `standard` or `business`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#mode-name` (definition).
    /// - Sources: none needed; see the method section.
    pub fn name(self) -> &'static str {
        match self {
            Mode::Standard => "standard",
            Mode::Business => "business",
        }
    }
}

/// The type of an interval, from the most exact to the most open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Only fixed lengths (hours, minutes, seconds; in business mode also days and weeks).
    Exact,
    /// Weeks and days with a clock part.
    Semi,
    /// Years and months are possible.
    Approx,
    /// Like approximate, with estimated lengths when it is converted.
    Estimated,
}

impl Kind {
    /// The name of the type.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#kind-name` (definition).
    /// - Sources: none needed; see the method section.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Exact => "exact",
            Kind::Semi => "semi",
            Kind::Approx => "approx",
            Kind::Estimated => "estimated",
        }
    }

    /// The type of a name, ignoring letter case.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#kind-from_name` (definition).
    /// - Sources: none needed; see the method section.
    pub fn from_name(name: &str) -> Option<Kind> {
        match name.to_ascii_lowercase().as_str() {
            "exact" => Some(Kind::Exact),
            "semi" => Some(Kind::Semi),
            "approx" => Some(Kind::Approx),
            "estimated" => Some(Kind::Estimated),
            _ => None,
        }
    }
}

/// The business time of the settings: the length of a working day and the working days of a week.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Schedule {
    day_seconds: i64,
    week_days: i64,
}

impl Schedule {
    /// A schedule.
    ///
    /// # Errors
    /// [`Error::SetInvalidArguments`] when the day is not 1 to 86 400 seconds or the week has not
    /// 1 to 7 working days.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#schedule-new` (definition).
    /// - Sources: none needed; see the method section.
    pub fn new(day_seconds: i64, week_days: i64) -> Result<Self> {
        if !(1..=86_400).contains(&day_seconds) || !(1..=7).contains(&week_days) {
            return Err(Error::SetInvalidArguments);
        }
        Ok(Self {
            day_seconds,
            week_days,
        })
    }

    /// Monday to Friday, 09:00 to 17:00.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#schedule-standard_week` (definition).
    /// - Sources: none needed; see the method section.
    pub fn standard_week() -> Self {
        Self {
            day_seconds: 28_800,
            week_days: 5,
        }
    }

    /// The seconds of one business day.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#schedule-day_seconds` (definition).
    /// - Sources: none needed; see the method section.
    pub fn day_seconds(self) -> i64 {
        self.day_seconds
    }

    /// The number of work days of a business week.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#schedule-week_days` (definition).
    /// - Sources: none needed; see the method section.
    pub fn week_days(self) -> i64 {
        self.week_days
    }

    /// The numerators of the unit lengths and their common denominator.
    fn units(self, mode: Mode) -> ([i128; 7], i128) {
        match mode {
            Mode::Standard => (STANDARD_SECONDS, 1),
            Mode::Business => {
                let ds = i128::from(self.day_seconds);
                let wd = i128::from(self.week_days);
                (
                    [
                        STANDARD_SECONDS[0] * wd * ds,
                        STANDARD_SECONDS[1] * wd * ds,
                        wd * ds * WEEK_SECONDS,
                        ds * WEEK_SECONDS,
                        3_600 * WEEK_SECONDS,
                        60 * WEEK_SECONDS,
                        WEEK_SECONDS,
                    ],
                    WEEK_SECONDS,
                )
            }
        }
    }

    fn day_hours(self, mode: Mode) -> i64 {
        match mode {
            Mode::Standard => 24,
            Mode::Business => (self.day_seconds / 3600).max(1),
        }
    }
}

/// The options of reading interval text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParseOptions {
    /// The mode word of the older positional argument: `standard`, an empty text or
    /// `nonormalize` select the standard mode, any other word the business mode.
    pub mode_word: Option<String>,
    /// Keep the fields as written.
    pub no_normalize: bool,
    /// A type that the caller selects, instead of the type that the text has.
    pub kind: Option<Kind>,
}

/// One entry of a change of an interval.
#[derive(Clone, Debug, PartialEq)]
pub enum Entry {
    /// A whole number.
    Int(i64),
    /// Another number.
    Float(f64),
    /// A text.
    Text(String),
    /// A list.
    List(Vec<Entry>),
}

/// An interval value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interval {
    fields: [i64; 7],
    mode: Mode,
    kind: Kind,
}

fn unit_index(letter: char) -> Option<usize> {
    FIELD_LETTERS.iter().position(|&c| c == letter)
}

fn default_kind(fields: &[i64; 7], mode: Mode) -> Kind {
    match fields.iter().position(|&f| f != 0) {
        None => Kind::Exact,
        Some(0 | 1) => Kind::Approx,
        Some(index) => match mode {
            Mode::Business => Kind::Exact,
            Mode::Standard if index <= 3 => Kind::Semi,
            Mode::Standard => Kind::Exact,
        },
    }
}

fn within(fields: &[i64; 7]) -> Result<()> {
    if fields.iter().all(|f| f.abs() <= MAX_FIELD) {
        Ok(())
    } else {
        Err(Error::SetInvalidArguments)
    }
}

fn to_i64(value: i128) -> Result<i64> {
    i64::try_from(value)
        .ok()
        .filter(|v| v.abs() <= MAX_FIELD)
        .ok_or(Error::SetInvalidArguments)
}

const NUMBER_WORDS: [&str; 20] = [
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
const TENS_WORDS: [&str; 8] = [
    "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];

/// The English ordinal words that stand for a count, as in `first day`.
const ORDINAL_WORDS: [&str; 10] = [
    "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth",
];

fn word_number(word: &str) -> Option<i64> {
    if let Some(n) = ORDINAL_WORDS.iter().position(|&w| w == word) {
        return i64::try_from(n + 1).ok();
    }
    if let Some(n) = NUMBER_WORDS.iter().position(|&w| w == word) {
        return i64::try_from(n).ok();
    }
    let (tens, ones) = match word.split_once('-') {
        Some((t, o)) => (t, Some(o)),
        None => (word, None),
    };
    let t = TENS_WORDS.iter().position(|&w| w == tens)?;
    let base = i64::try_from(t + 2).ok()? * 10;
    match ones {
        None => Some(base),
        Some(o) => {
            let n = NUMBER_WORDS.iter().position(|&w| w == o)?;
            (1..10)
                .contains(&n)
                .then(|| base + i64::try_from(n).unwrap_or(0))
        }
    }
}

fn unit_of_word(word: &str) -> Option<usize> {
    Some(match word {
        "year" | "years" | "yr" | "yrs" | "y" => 0,
        "month" | "months" | "mon" | "m" => 1,
        "week" | "weeks" | "wk" | "wks" | "w" => 2,
        "day" | "days" | "d" => 3,
        "hour" | "hours" | "hr" | "hrs" | "h" => 4,
        "minute" | "minutes" | "min" | "mins" | "mn" => 5,
        "second" | "seconds" | "sec" | "secs" | "s" => 6,
        _ => return None,
    })
}

/// The words of a duration text: a sign alone joins the number after it (`+ 4 hours`), and a
/// number written with a short unit (`2m`, `4h`) is two words. `1year2months` stays one word.
fn split_unit_tokens(text: &str) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut out: Vec<String> = Vec::with_capacity(words.len());
    let mut at = 0;
    while at < words.len() {
        let word = words[at];
        let next_is_number = words
            .get(at + 1)
            .is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit() || c == '.'));
        if (word == "+" || word == "-") && next_is_number {
            out.push(format!("{word}{}", words[at + 1]));
            at += 2;
            continue;
        }
        let digits = word
            .trim_start_matches(['+', '-'])
            .find(|c: char| !(c.is_ascii_digit() || c == '.'));
        let sign = word.len() - word.trim_start_matches(['+', '-']).len();
        match digits {
            Some(i) if i > 0 && sign <= 1 => {
                let (number, unit) = word.split_at(sign + i);
                if matches!(unit, "y" | "m" | "w" | "d" | "h" | "s" | "mn" | "mon") {
                    out.push(number.to_owned());
                    out.push(unit.to_owned());
                } else {
                    out.push(word.to_owned());
                }
            }
            _ => out.push(word.to_owned()),
        }
        at += 1;
    }
    out
}

/// A number of a text: the explicit sign, the whole part and the fraction.
struct Number {
    sign: Option<bool>,
    whole: i64,
    frac: f64,
}

fn read_number(token: &str) -> Option<Number> {
    let (sign, rest) = match token.strip_prefix('-') {
        Some(r) => (Some(true), r),
        None => match token.strip_prefix('+') {
            Some(r) => (Some(false), r),
            None => (None, token),
        },
    };
    if rest.is_empty() {
        return None;
    }
    if rest.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
        let (whole, frac) = match rest.split_once('.') {
            Some((w, f)) => (w, Some(f)),
            None => (rest, None),
        };
        // `.5` and `5.` are numbers; a point alone is not.
        if rest == "." || whole.len() > 12 || !whole.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let whole: i64 = if whole.is_empty() {
            0
        } else {
            whole.parse().ok()?
        };
        let frac = match frac {
            None | Some("") => 0.0,
            Some(f) => {
                if f.len() > 12 || !f.chars().all(|c| c.is_ascii_digit()) {
                    return None;
                }
                format!("0.{f}").parse::<f64>().ok()?
            }
        };
        return Some(Number { sign, whole, frac });
    }
    Some(Number {
        sign,
        whole: word_number(rest)?,
        frac: 0.0,
    })
}

impl Interval {
    /// The interval of zero length: standard mode, exact.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#interval-zero` (definition).
    /// - Sources: none needed; see the method section.
    pub fn zero() -> Self {
        Self {
            fields: [0; 7],
            mode: Mode::Standard,
            kind: Kind::Exact,
        }
    }

    /// An interval of fields, mode and type.
    ///
    /// # Errors
    /// [`Error::SetInvalidArguments`] when a field is too large, or when the type is exact or semi
    /// and a year or month is not zero.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#interval-new` (definition).
    /// - Sources: none needed; see the method section.
    pub fn new(fields: [i64; 7], mode: Mode, kind: Kind) -> Result<Self> {
        within(&fields)?;
        if matches!(kind, Kind::Exact | Kind::Semi) && (fields[0] != 0 || fields[1] != 0) {
            return Err(Error::SetInvalidArguments);
        }
        Ok(Self { fields, mode, kind })
    }

    /// The fields: year, month, week, day, hour, minute, second.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#interval-fields` (definition).
    /// - Sources: none needed; see the method section.
    pub fn fields(&self) -> [i64; 7] {
        self.fields
    }

    /// The mode.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#interval-mode` (definition).
    /// - Sources: none needed; see the method section.
    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// The type.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#interval-kind` (definition).
    /// - Sources: none needed; see the method section.
    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// The fields as text `y:M:w:d:h:m:s`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#interval-field_text` (definition).
    /// - Sources: none needed; see the method section.
    pub fn field_text(&self) -> String {
        let f = self.fields;
        format!(
            "{}:{}:{}:{}:{}:{}:{}",
            f[0], f[1], f[2], f[3], f[4], f[5], f[6]
        )
    }

    /// The fields as text, as `set` and the readers show them: the sign of the first field that
    /// is not zero stands on that field only, and a later field with the same sign has no sign.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#interval-text` (definition).
    /// - Sources: none needed; see the method section.
    pub fn text(&self) -> String {
        let mut shown = Vec::with_capacity(7);
        let mut previous: Option<bool> = None;
        for f in self.fields {
            let same = f != 0 && previous == Some(f < 0);
            shown.push(if same { f.abs() } else { f }.to_string());
            if f != 0 {
                previous = Some(f < 0);
            }
        }
        shown.join(":")
    }

    /// The fields as text of a calculation: a sign stands on a field when it differs from the
    /// sign of the field before (zero fields keep the sign), and a change to plus is shown.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#interval-text_carry` (definition).
    /// - Sources: none needed; see the method section.
    pub fn text_carry(&self) -> String {
        let mut negative = false;
        let mut shown = Vec::with_capacity(7);
        for f in self.fields {
            if f != 0 && (f < 0) != negative {
                negative = f < 0;
                shown.push(if negative {
                    f.to_string()
                } else {
                    format!("+{f}")
                });
            } else {
                shown.push(f.abs().to_string());
            }
        }
        shown.join(":")
    }

    /// Reads interval text. Forms: colon fields (`1:2:3` is hours, minutes, seconds, filled from
    /// the right, an empty field is zero, a sign carries to the later fields), and words (`1 year
    /// 2 days`, `two hours`, `1.5 days`, `2 days ago`, `in 3 hours`, `1 minute 30`) with the word
    /// `business` for the business mode. A number of words has its units in falling order, each
    /// once. A sign carries to the next unit only when that unit is the next one in the order.
    /// Colon fields and words cannot be mixed. The qualifiers `exactly` and `approximately` are
    /// allowed in the standard mode.
    ///
    /// Decisions where the scenarios are silent: all other text is rejected; a field larger than
    /// 10^15 is rejected.
    ///
    /// # Errors
    /// [`Error::ParseEmptyDuration`] for a text with no content, [`Error::ParseInvalidDuration`]
    /// for all other text that is not an interval.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#interval-parse` (definition).
    /// - Sources: none needed; see the method section.
    pub fn parse(text: &str, options: &ParseOptions, schedule: &Schedule) -> Result<Self> {
        Self::parse_words(
            text,
            options,
            schedule,
            &crate::language::WordTable::english(),
        )
    }

    /// Reads interval text in the language of the word table; see [`Interval::parse`].
    ///
    /// # Errors
    /// The errors of [`Interval::parse`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#interval-parse_words` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn parse_words(
        text: &str,
        options: &ParseOptions,
        schedule: &Schedule,
        words: &crate::language::WordTable,
    ) -> Result<Self> {
        let tokens: Vec<String> = text.split_whitespace().map(str::to_owned).collect();
        let english = words
            .words_to_english(&tokens, crate::language::Phrase::Duration)
            .join(" ");
        let text = if tokens.is_empty() {
            text
        } else {
            english.as_str()
        };
        let lower = text.to_lowercase();
        let spaced = lower.replace(',', " ");
        let split = split_unit_tokens(&spaced);
        let mut tokens: Vec<&str> = split.iter().map(String::as_str).collect();
        if tokens.is_empty() {
            return Err(Error::ParseEmptyDuration);
        }
        let bad = Error::ParseInvalidDuration;
        let mut negate = false;
        let mut direction = false;
        if tokens.len() >= 2 && tokens[tokens.len() - 2..] == ["from", "now"] {
            tokens.truncate(tokens.len() - 2);
            direction = true;
        } else if tokens.len() >= 2 && matches!(tokens.last(), Some(&("later" | "hence"))) {
            tokens.pop();
            direction = true;
        } else if tokens.len() >= 2 && matches!(tokens.last(), Some(&("earlier" | "past"))) {
            // The marker is read once; the sign is the one of the words `earlier` and `past`.
            negate = true;
            tokens.pop();
            direction = true;
        } else if tokens.last() == Some(&"ago") {
            negate = true;
            tokens.pop();
            direction = true;
        }
        if tokens.first() == Some(&"in") {
            // `in` and a word after the span say the direction twice.
            if direction {
                return Err(bad);
            }
            tokens.remove(0);
            direction = true;
        }
        let mut qualified = false;
        if matches!(tokens.first(), Some(&"exactly" | &"approximately")) {
            qualified = true;
            tokens.remove(0);
        }
        let mut business = false;
        tokens.retain(|t| {
            if *t == "business" {
                business = true;
                false
            } else {
                true
            }
        });
        if tokens.is_empty() || (qualified && business) {
            return Err(bad);
        }
        let mut whole = [0_i64; 7];
        let mut frac = [0.0_f64; 7];
        if tokens.iter().any(|t| t.contains(':')) {
            if tokens.len() != 1 || direction {
                return Err(bad);
            }
            Self::read_colons(tokens[0], &mut whole, &mut frac)?;
        } else if tokens.len() == 1
            && read_number(tokens[0]).is_some_and(|n| n.frac == 0.0)
            && !(ORDINAL_WORDS.contains(&tokens[0]))
        {
            if tokens[0].chars().any(|c| c.is_ascii_digit()) {
                Self::read_colons(tokens[0], &mut whole, &mut frac)?;
            } else if let Some(n) =
                read_number(tokens[0]).filter(|_| !ORDINAL_WORDS.contains(&tokens[0]))
            {
                // A lone number word counts seconds.
                whole[6] = if n.sign == Some(true) {
                    -n.whole
                } else {
                    n.whole
                };
            }
        } else {
            Self::read_words(&tokens, &mut whole, &mut frac)?;
        }
        if business && options.mode_word.as_deref() == Some("standard") {
            return Err(bad);
        }
        let mode = if business {
            Mode::Business
        } else {
            match options.mode_word.as_deref() {
                None | Some("" | "standard" | "nonormalize") => Mode::Standard,
                Some(_) => Mode::Business,
            }
        };
        let no_normalize =
            options.no_normalize || options.mode_word.as_deref() == Some("nonormalize");
        let mut fields = Self::spread_fractions(whole, frac, mode, schedule)?;
        if negate {
            for f in &mut fields {
                *f = -*f;
            }
        }
        within(&fields)?;
        let mut kind = default_kind(&fields, mode);
        if frac.iter().any(|f| *f != 0.0) {
            kind = Kind::Estimated;
        }
        if let Some(chosen) = options.kind {
            kind = chosen;
        }
        let mut interval = Self { fields, mode, kind };
        if !no_normalize {
            interval = interval.normalized(schedule)?;
        }
        Ok(interval)
    }

    fn read_colons(token: &str, whole: &mut [i64; 7], frac: &mut [f64; 7]) -> Result<()> {
        let parts: Vec<&str> = token.split(':').collect();
        // Decision: seven fields must all be written; an empty field needs a shorter form.
        if parts.len() > 7 || (parts.len() == 7 && parts.iter().any(|p| p.is_empty())) {
            return Err(Error::ParseInvalidDuration);
        }
        let mut negative = false;
        let mut any = false;
        let offset = 7 - parts.len();
        for (index, part) in parts.iter().enumerate() {
            if part.is_empty() {
                continue;
            }
            let number = read_number(part).filter(|_| part.chars().any(|c| c.is_ascii_digit()));
            let Some(number) = number else {
                return Err(Error::ParseInvalidDuration);
            };
            if part.chars().any(|c| c.is_alphabetic()) {
                return Err(Error::ParseInvalidDuration);
            }
            if let Some(sign) = number.sign {
                negative = sign;
            }
            whole[offset + index] = if negative {
                -number.whole
            } else {
                number.whole
            };
            frac[offset + index] = if negative { -number.frac } else { number.frac };
            any = true;
        }
        if any {
            Ok(())
        } else {
            Err(Error::ParseInvalidDuration)
        }
    }

    fn read_words(tokens: &[&str], whole: &mut [i64; 7], frac: &mut [f64; 7]) -> Result<()> {
        let bad = Error::ParseInvalidDuration;
        let mut seen: Option<usize> = None;
        let mut previous_negative = false;
        let mut at = 0;
        while at < tokens.len() {
            let number = read_number(tokens[at]).ok_or(bad)?;
            let unit = match tokens.get(at + 1) {
                Some(word) => Some(unit_of_word(word).ok_or(bad)?),
                None => None,
            };
            let index = match (unit, seen) {
                (Some(u), _) => u,
                (None, Some(s)) if s < 6 => s + 1,
                _ => return Err(bad),
            };
            if seen.is_some_and(|s| index <= s) {
                return Err(bad);
            }
            let negative = match number.sign {
                Some(sign) => sign,
                None => previous_negative && seen.is_some(),
            };
            let (w, f) = if negative {
                (-number.whole, -number.frac)
            } else {
                (number.whole, number.frac)
            };
            whole[index] = w;
            frac[index] = f;
            previous_negative = negative;
            seen = Some(index);
            at += if unit.is_some() { 2 } else { 1 };
        }
        Ok(())
    }

    /// Moves the fractions of the fields to the smaller units.
    fn spread_fractions(
        mut whole: [i64; 7],
        mut frac: [f64; 7],
        mode: Mode,
        schedule: &Schedule,
    ) -> Result<[i64; 7]> {
        let day_hours = f64::from(i32::try_from(schedule.day_hours(mode)).unwrap_or(24));
        let (month_days, week_days) = match mode {
            Mode::Standard => (30.436_875, 7.0),
            Mode::Business => {
                let wd = schedule.week_days as f64;
                (365.2425 * wd / 7.0 / 12.0, wd)
            }
        };
        let ratio = [12.0, month_days, week_days, day_hours, 60.0, 60.0, 1.0];
        let target = [1, 3, 3, 4, 5, 6, 6];
        let written_seconds = frac[6];
        for i in 0..7 {
            let f = frac[i];
            if f == 0.0 {
                continue;
            }
            // Rounding to nine places keeps `0.29 hours` at 17 minutes 24 seconds.
            let moved = (f * ratio[i] * 1e9).round() / 1e9;
            if i == 6 {
                // A fraction written on the seconds is cut; a fraction that spilled over from a
                // larger unit is rounded.
                whole[6] += if (f - written_seconds).abs() < 1e-12 {
                    moved.trunc()
                } else {
                    moved.round()
                } as i64;
                continue;
            }
            let t = target[i];
            let step = moved.trunc();
            whole[t] = whole[t]
                .checked_add(step as i64)
                .ok_or(Error::ParseInvalidDuration)?;
            frac[t] += moved - step;
        }
        Ok(whole)
    }

    /// The fields in the usual form: months go to years, and hours, minutes and seconds go to
    /// whole days. Days do not go to weeks.
    ///
    /// # Errors
    /// [`Error::SetInvalidArguments`] when a field becomes too large.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#interval-normalized` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn normalized(&self, schedule: &Schedule) -> Result<Self> {
        let mut f = self.fields.map(i128::from);
        let months = f[0] * 12 + f[1];
        f[0] = months / 12;
        f[1] = months % 12;
        let clock = f[4] * 3600 + f[5] * 60 + f[6];
        // The part below the weeks is one signed total of seconds, so that mixed signs merge.
        // An exact standard interval keeps its days and weeks and has no carry from hours.
        let (day, week, total) = match (self.mode, self.kind) {
            (Mode::Standard, Kind::Exact) => (0, 0, clock),
            (Mode::Standard, _) => (86_400, 7 * 86_400, (f[2] * 7 + f[3]) * 86_400 + clock),
            (Mode::Business, _) => {
                let day = i128::from(schedule.day_seconds()).max(1);
                (day, 0, f[3] * day + clock)
            }
        };
        let mut rest = total;
        if week > 0 {
            f[2] = rest / week;
            rest %= week;
        }
        if day > 0 {
            f[3] = rest / day;
            rest %= day;
        }
        f[4] = rest / 3600;
        f[5] = rest % 3600 / 60;
        f[6] = rest % 60;
        let mut fields = [0_i64; 7];
        for (slot, value) in fields.iter_mut().zip(f) {
            *slot = to_i64(value)?;
        }
        Ok(Self {
            fields,
            mode: self.mode,
            kind: self.kind,
        })
    }

    /// The length in seconds, truncated toward zero. A business interval counts in working
    /// seconds of the schedule.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#interval-length_seconds` (definition).
    /// - Sources: none needed; see the method section.
    pub fn length_seconds(&self, schedule: &Schedule) -> i128 {
        self.total_seconds(schedule)
    }

    /// The length in seconds, truncated toward zero.
    fn total_seconds(&self, schedule: &Schedule) -> i128 {
        let (units, den) = schedule.units(self.mode);
        let sum: i128 = self
            .fields
            .iter()
            .zip(units)
            .map(|(f, u)| i128::from(*f) * u)
            .sum();
        sum / den
    }

    /// The type that the fields have without a choice.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#interval-with_default_kind` (definition).
    /// - Sources: none needed; see the method section.
    pub fn with_default_kind(mut self) -> Self {
        self.kind = default_kind(&self.fields, self.mode);
        self
    }

    /// This interval with other fields, a new default type.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#interval-with_fields` (definition).
    /// - Sources: none needed; see the method section.
    pub fn with_fields(&self, fields: [i64; 7]) -> Result<Self> {
        within(&fields)?;
        Ok(Self {
            fields,
            mode: self.mode,
            kind: default_kind(&fields, self.mode),
        })
    }

    /// Changes the interval by entries (name and value), as `set` of the specification.
    ///
    /// Names (letter case ignored): the fields `year`, `month`, `week`, `day`, `hour`, `minute`,
    /// `second` (also `y M w d h mn s`, also plural); `delta` and `normal` (a list of seven
    /// numbers, mode stays); `business` and `standard` (a list of seven numbers, mode changes);
    /// `mode`; `type`; `nonorm` (1 keeps the fields as given).
    ///
    /// # Errors
    /// [`Error::SetInvalidArguments`] for a name twice, a full list with a field or with another
    /// full list, a mode twice, and an exact or semi type for years or months;
    /// [`Error::SetUnknownField`] for an unknown name; [`Error::SetUnknownMode`] for an unknown
    /// mode or type; [`Error::SetNonNumericField`] for a field that is not a number or a list
    /// with an item that is not a number; [`Error::SetNonNumericOption`] for `nonorm` that is not
    /// a number.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#interval-change` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn change(
        &self,
        entries: &[(String, Entry)],
        no_normalize: bool,
        schedule: &Schedule,
    ) -> Result<Self> {
        let mut names: Vec<String> = Vec::new();
        for (name, _) in entries {
            let lower = name.to_ascii_lowercase();
            if names.contains(&lower) {
                return Err(Error::SetInvalidArguments);
            }
            names.push(lower);
        }
        let mut fields = self.fields;
        let mut mode = self.mode;
        let mut kind: Option<Kind> = None;
        let mut mode_named = false;
        let mut list_named: Option<&str> = None;
        let mut field_named = false;
        let mut skip_normalize = no_normalize;
        let mut changed_list = false;
        let mut frac = [0.0_f64; 7];
        for (name, (_, entry)) in names.iter().zip(entries) {
            match name.as_str() {
                "delta" | "normal" | "business" | "standard" => {
                    if list_named.is_some() || field_named {
                        return Err(Error::SetInvalidArguments);
                    }
                    let Entry::List(items) = entry else {
                        return Err(Error::SetInvalidArguments);
                    };
                    if items.len() != 7 {
                        return Err(Error::SetInvalidArguments);
                    }
                    for (index, (slot, item)) in fields.iter_mut().zip(items).enumerate() {
                        *slot = match item {
                            Entry::Int(v) => *v,
                            Entry::Float(v) if v.is_finite() && v.abs() < 1e15 => {
                                frac[index] = v.fract();
                                v.trunc() as i64
                            }
                            _ => return Err(Error::SetNonNumericField),
                        };
                    }
                    list_named = Some(match name.as_str() {
                        "business" => "business",
                        "standard" => "standard",
                        _ => "keep",
                    });
                    changed_list = true;
                }
                "mode" => {
                    let Entry::Text(word) = entry else {
                        return Err(Error::SetUnknownMode);
                    };
                    mode = match word.to_ascii_lowercase().as_str() {
                        "standard" => Mode::Standard,
                        "business" => Mode::Business,
                        _ => return Err(Error::SetUnknownMode),
                    };
                    mode_named = true;
                }
                "type" => {
                    let Entry::Text(word) = entry else {
                        return Err(Error::SetUnknownMode);
                    };
                    kind = Some(Kind::from_name(word).ok_or(Error::SetUnknownMode)?);
                }
                "nonorm" | "nonormalize" => match entry {
                    Entry::Int(v) => skip_normalize = skip_normalize || *v != 0,
                    _ => return Err(Error::SetNonNumericOption),
                },
                other => {
                    let index = field_of_name(other).ok_or(Error::SetUnknownField)?;
                    if list_named.is_some() {
                        return Err(Error::SetInvalidArguments);
                    }
                    field_named = true;
                    fields[index] = match entry {
                        Entry::Int(v) => *v,
                        Entry::Float(v) if v.is_finite() && v.abs() < 1e15 => {
                            frac[index] = v.fract();
                            v.trunc() as i64
                        }
                        _ => return Err(Error::SetNonNumericOption),
                    };
                }
            }
        }
        if let Some(word @ ("business" | "standard")) = list_named {
            if mode_named {
                return Err(Error::SetInvalidArguments);
            }
            mode = if word == "business" {
                Mode::Business
            } else {
                Mode::Standard
            };
        }
        within(&fields)?;
        let fractional = frac.iter().any(|f| *f != 0.0);
        if fractional {
            fields = Self::spread_fractions(fields, frac, mode, schedule)?;
            within(&fields)?;
        }
        let mut result = Self {
            fields,
            mode,
            kind: if fractional {
                Kind::Estimated
            } else {
                self.kind
            },
        };
        if changed_list {
            result.kind = default_kind(&fields, mode);
        }
        if !skip_normalize {
            result = result.normalized(schedule)?;
        }
        if let Some(k) = kind {
            result.kind = k;
        } else if matches!(result.kind, Kind::Exact | Kind::Semi)
            && (result.fields[0] != 0 || result.fields[1] != 0)
        {
            result.kind = Kind::Approx;
        }
        if matches!(result.kind, Kind::Exact | Kind::Semi)
            && (result.fields[0] != 0 || result.fields[1] != 0)
        {
            return Err(Error::SetInvalidArguments);
        }
        // A standard exact interval has a clock only; weeks and days are calendar units.
        if kind.is_some()
            && result.kind == Kind::Exact
            && result.mode == Mode::Standard
            && (result.fields[2] != 0 || result.fields[3] != 0)
        {
            return Err(Error::SetInvalidArguments);
        }
        Ok(result)
    }

    /// Converts to a type. Exact gives hours, minutes and seconds (business: days first); semi
    /// gives weeks, days and the clock; the average year and month lengths are used. Approximate
    /// and estimated keep the fields; the estimated type re-reads them through floating point
    /// lengths.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#interval-convert` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn convert(&self, kind: Kind, schedule: &Schedule) -> Self {
        let total = self.total_seconds(schedule);
        let (day, week_days) = match self.mode {
            Mode::Standard => (86_400_i128, 7_i128),
            Mode::Business => (
                i128::from(schedule.day_seconds),
                i128::from(schedule.week_days),
            ),
        };
        let clock = |rest: i128| [rest / 3600, rest % 3600 / 60, rest % 60];
        let mut f = [0_i128; 7];
        match kind {
            Kind::Exact => match self.mode {
                Mode::Standard => f[4..].copy_from_slice(&clock(total)),
                Mode::Business => {
                    f[3] = total / day;
                    f[4..].copy_from_slice(&clock(total % day));
                }
            },
            Kind::Approx if self.kind != Kind::Estimated => {
                return Self { kind, ..*self }.normalized(schedule).unwrap_or(*self);
            }
            Kind::Approx => {
                // An estimated interval is read through lengths in floating point, and the
                // result is cut toward zero.
                let seconds = self.float_seconds(schedule).trunc() as i128;
                let days = seconds / day;
                f[2] = days / week_days;
                f[3] = days % week_days;
                f[4..].copy_from_slice(&clock(seconds % day));
            }
            Kind::Semi => {
                let days = total / day;
                f[2] = days / week_days;
                f[3] = days % week_days;
                f[4..].copy_from_slice(&clock(total % day));
            }
            Kind::Estimated => return self.estimated(schedule),
        }
        let mut fields = [0_i64; 7];
        for (slot, value) in fields.iter_mut().zip(f) {
            *slot = i64::try_from(value).unwrap_or(0);
        }
        Self {
            fields,
            mode: self.mode,
            kind,
        }
    }

    /// The length of the fields in seconds, in floating point.
    fn float_seconds(&self, schedule: &Schedule) -> f64 {
        let (lengths, _) = self.lengths(schedule);
        self.fields
            .iter()
            .zip(lengths)
            .map(|(f, l)| *f as f64 * l)
            .sum()
    }

    /// The lengths of the seven units in seconds, and the length of the day.
    fn lengths(&self, schedule: &Schedule) -> ([f64; 7], f64) {
        let ds = schedule.day_seconds as f64;
        let wd = schedule.week_days as f64;
        let (year, month, week, day) = match self.mode {
            Mode::Standard => (31_556_952.0, 2_629_746.0, 604_800.0, 86_400.0),
            Mode::Business => {
                let year_days = 365.2425 * wd / 7.0;
                (year_days * ds, year_days / 12.0 * ds, wd * ds, ds)
            }
        };
        ([year, month, week, day, 3600.0, 60.0, 1.0], day)
    }

    /// Reads the fields through lengths in floating point days, then splits them again.
    fn estimated(&self, schedule: &Schedule) -> Self {
        let ds = schedule.day_seconds as f64;
        let wd = schedule.week_days as f64;
        let (year, month, week, day) = match self.mode {
            Mode::Standard => (31_556_952.0, 2_629_746.0, 604_800.0, 86_400.0),
            Mode::Business => {
                let year_days = 365.2425 * wd / 7.0;
                (year_days * ds, year_days / 12.0 * ds, wd * ds, ds)
            }
        };
        let lengths = [year, month, week, day, 3600.0, 60.0, 1.0];
        let mut rest: f64 = self
            .fields
            .iter()
            .zip(lengths)
            .map(|(f, l)| *f as f64 * l)
            .sum();
        let mut fields = [0_i64; 7];
        for (slot, length) in fields.iter_mut().zip(lengths) {
            let part = (rest / length).trunc();
            rest -= part * length;
            *slot = part as i64;
        }
        Self {
            fields,
            mode: self.mode,
            kind: Kind::Estimated,
        }
    }

    /// The sum of two intervals, or the difference.
    ///
    /// # Errors
    /// [`Error::CalculateUnusableOperand`] when the modes differ;
    /// [`Error::SetInvalidArguments`] when a field becomes too large.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#interval-combine` (definition).
    /// - Sources: none needed; see the method section.
    pub fn combine(
        &self,
        other: &Self,
        subtract: bool,
        normalize: bool,
        schedule: &Schedule,
    ) -> Result<Self> {
        if self.mode != other.mode {
            return Err(Error::CalculateUnusableOperand);
        }
        let mut fields = [0_i64; 7];
        for (i, slot) in fields.iter_mut().enumerate() {
            let value = if subtract {
                i128::from(self.fields[i]) - i128::from(other.fields[i])
            } else {
                i128::from(self.fields[i]) + i128::from(other.fields[i])
            };
            *slot = to_i64(value)?;
        }
        let mut result = Self {
            fields,
            mode: self.mode,
            kind: default_kind(&fields, self.mode),
        };
        if normalize {
            result = result.normalized(schedule)?;
        }
        Ok(result)
    }

    /// Compares the lengths of two intervals of the same mode: -1, 0 or 1.
    ///
    /// # Errors
    /// [`Error::CalculateUnusableOperand`] when the modes differ.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#interval-compare` (definition).
    /// - Sources: none needed; see the method section.
    pub fn compare(&self, other: &Self, schedule: &Schedule) -> Result<i32> {
        if self.mode != other.mode {
            return Err(Error::CalculateUnusableOperand);
        }
        let a = self.total_seconds(schedule);
        let b = other.total_seconds(schedule);
        Ok(match a.cmp(&b) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        })
    }

    /// Renders a pattern. `%yv` gives one field; `%` unit range, for example `%dhs`, gives the
    /// length of the fields of the range in the unit; `%Dt` and `%D` range give the fields as a
    /// list with colons; `%%` is a percent sign. Flags: `+`, `<`, `>`, `0`, a width and
    /// `.` precision. Text that is not a directive is kept.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#interval-render` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn render(&self, pattern: &str, schedule: &Schedule) -> String {
        self.render_inner(pattern, schedule, None)
    }

    /// Renders a pattern like [`Interval::render`] and also reads the two-letter forms of the
    /// one-call function: `%` unit and one of `v` (the field), `d` (the field and the lower
    /// fields), `h` (the higher fields and the field) or `t` (all fields) in the unit of the
    /// first letter. Which fields count together depends on `calc`. `decimals` is the number of
    /// decimals of the forms `d`, `h` and `t`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/interval.md#interval-render_with` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn render_with(
        &self,
        pattern: &str,
        schedule: &Schedule,
        calc: Calc,
        decimals: usize,
    ) -> String {
        self.render_inner(pattern, schedule, Some((calc, decimals)))
    }

    fn render_inner(
        &self,
        pattern: &str,
        schedule: &Schedule,
        extra: Option<(Calc, usize)>,
    ) -> String {
        let chars: Vec<char> = pattern.chars().collect();
        let mut out = String::new();
        let mut at = 0;
        while at < chars.len() {
            if chars[at] != '%' {
                out.push(chars[at]);
                at += 1;
            } else if chars.get(at + 1) == Some(&'%') {
                out.push('%');
                at += 2;
            } else if let Some((text, next)) = self.directive(&chars, at + 1, schedule, extra) {
                out.push_str(&text);
                at = next;
            } else {
                out.push('%');
                at += 1;
            }
        }
        out
    }

    fn directive(
        &self,
        chars: &[char],
        start: usize,
        schedule: &Schedule,
        extra: Option<(Calc, usize)>,
    ) -> Option<(String, usize)> {
        let mut at = start;
        let mut plus = false;
        let mut side = None;
        while let Some(&c) = chars.get(at) {
            match c {
                '+' => plus = true,
                '<' | '>' => side = Some(c),
                _ => break,
            }
            at += 1;
        }
        let zero = chars.get(at) == Some(&'0');
        if zero {
            at += 1;
        }
        let digits = |at: &mut usize| -> Option<Option<usize>> {
            let begin = *at;
            while chars.get(*at).is_some_and(|c| c.is_ascii_digit()) {
                *at += 1;
            }
            if *at == begin {
                return Some(None);
            }
            if *at - begin > 3 {
                return None;
            }
            let text: String = chars[begin..*at].iter().collect();
            Some(text.parse().ok())
        };
        let width = digits(&mut at)?;
        let mut precision = None;
        if chars.get(at) == Some(&'.') {
            at += 1;
            precision = Some(digits(&mut at)??);
        }
        let unit = |offset: usize| chars.get(at + offset).and_then(|&c| unit_index(c));
        let style = Style {
            plus,
            side,
            zero,
            width,
        };
        if chars.get(at) == Some(&'D') {
            if precision.is_some() {
                return None;
            }
            let (from, to, used) = if chars.get(at + 1) == Some(&'t') {
                (0, 6, 2)
            } else {
                (unit(1)?, unit(2)?, 3)
            };
            if from > to {
                return None;
            }
            return Some((self.list(from, to, &style), at + used));
        }
        let first = unit(0)?;
        if chars.get(at + 1) == Some(&'v') {
            if precision.is_some() {
                return None;
            }
            let value = self.fields[first];
            let sign = if value < 0 {
                "-"
            } else if plus {
                "+"
            } else {
                ""
            };
            return Some((
                style.finish(sign, &value.unsigned_abs().to_string(), true),
                at + 2,
            ));
        }
        let (units, _) = schedule.units(self.mode);
        let Some((from, to)) = unit(1).zip(unit(2)) else {
            let (calc, decimals) = extra?;
            let kind = chars.get(at + 1).copied().filter(|c| "dht".contains(*c))?;
            let value = self.grouped(first, kind, calc, &units);
            let sign = if value < 0.0 {
                "-"
            } else if plus {
                "+"
            } else {
                ""
            };
            let body = format!("{:.*}", precision.unwrap_or(decimals), value.abs());
            return Some((style.finish(sign, &body, true), at + 2));
        };
        if from > to {
            return None;
        }
        let sum: i128 = (from..=to)
            .map(|i| i128::from(self.fields[i]) * units[i])
            .sum();
        let value = sum as f64 / units[first] as f64;
        let sign = if value < 0.0 {
            "-"
        } else if plus {
            "+"
        } else {
            ""
        };
        let body = number_body(value.abs(), precision, width, sign.len());
        Some((style.finish(sign, &body, true), at + 3))
    }

    /// The fields that count together with field `first`, in the unit of that field.
    fn grouped(&self, first: usize, kind: char, calc: Calc, units: &[i128; 7]) -> f64 {
        let groups: &[&[usize]] = match (calc, self.mode) {
            (Calc::Approx, _) => &[&[0, 1, 2, 3, 4, 5, 6]],
            (Calc::Exact, Mode::Standard) => &[&[0, 1], &[2, 3], &[4, 5, 6]],
            (Calc::Semi, Mode::Standard) => &[&[0, 1], &[2, 3, 4, 5, 6]],
            (Calc::Exact, Mode::Business) => &[&[0, 1], &[2], &[3, 4, 5, 6]],
            (Calc::Semi, Mode::Business) => &[&[0, 1], &[2, 3, 4, 5, 6]],
        };
        let group = groups
            .iter()
            .find(|g| g.contains(&first))
            .copied()
            .unwrap_or(&[]);
        let sum: i128 = group
            .iter()
            .filter(|&&i| match kind {
                'd' => i >= first,
                'h' => i <= first,
                _ => true,
            })
            .map(|&i| i128::from(self.fields[i]) * units[i])
            .sum();
        sum as f64 / units[first] as f64
    }

    fn list(&self, from: usize, to: usize, style: &Style) -> String {
        let leaders: [bool; 7] = match self.mode {
            Mode::Standard => [true, false, true, false, true, false, false],
            Mode::Business => [true, false, true, true, false, false, false],
        };
        let mut negative = false;
        let mut parts = Vec::new();
        for i in 0..7 {
            if self.fields[i] != 0 {
                negative = self.fields[i] < 0;
            }
            if i < from || i > to {
                continue;
            }
            let digits = self.fields[i].unsigned_abs().to_string();
            if style.plus || i == from || leaders[i] {
                let sign = if negative { '-' } else { '+' };
                parts.push(format!("{sign}{digits}"));
            } else {
                parts.push(digits);
            }
        }
        let joined = parts.join(":");
        style.finish("", &joined, false)
    }
}

fn field_of_name(name: &str) -> Option<usize> {
    Some(match name {
        "y" | "year" | "years" => 0,
        "m" | "month" | "months" => 1,
        "w" | "week" | "weeks" => 2,
        "d" | "day" | "days" => 3,
        "h" | "hour" | "hours" => 4,
        "mn" | "min" | "minute" | "minutes" => 5,
        "s" | "sec" | "second" | "seconds" => 6,
        _ => return None,
    })
}

struct Style {
    plus: bool,
    side: Option<char>,
    zero: bool,
    width: Option<usize>,
}

impl Style {
    fn finish(&self, sign: &str, body: &str, zero_allowed: bool) -> String {
        let length = sign.chars().count() + body.chars().count();
        let Some(width) = self.width.filter(|w| *w > length) else {
            return format!("{sign}{body}");
        };
        let fill = width - length;
        if self.zero && zero_allowed {
            format!("{sign}{}{body}", "0".repeat(fill))
        } else if self.side == Some('>') {
            format!("{sign}{body}{}", " ".repeat(fill))
        } else {
            format!("{}{sign}{body}", " ".repeat(fill))
        }
    }
}

/// The digits of a non-negative number for a range pattern.
fn number_body(
    value: f64,
    precision: Option<usize>,
    width: Option<usize>,
    sign_length: usize,
) -> String {
    if let Some(p) = precision {
        return format!("{value:.p$}");
    }
    if let Some(w) = width {
        let integer_digits = format!("{:.0}", value.trunc()).len();
        let room = w.saturating_sub(sign_length + integer_digits + 1);
        let room = room.min(15_usize.saturating_sub(integer_digits));
        if room >= 1 {
            return format!("{value:.room$}");
        }
    }
    general(value)
}

/// 15 significant digits without trailing zeros (the form of `%.15g`).
fn general(value: f64) -> String {
    if value == 0.0 || !value.is_finite() {
        return "0".to_owned();
    }
    let scientific = format!("{value:.14e}");
    let Some((mantissa, exponent)) = scientific.split_once('e') else {
        return scientific;
    };
    let exponent: i32 = exponent.parse().unwrap_or(0);
    if !(-5..15).contains(&exponent) {
        let mantissa = trim_zeros(mantissa);
        let sign = if exponent < 0 { '-' } else { '+' };
        return format!("{mantissa}e{sign}{:02}", exponent.abs());
    }
    let places = usize::try_from(14 - exponent).unwrap_or(0);
    trim_zeros(&format!("{value:.places$}"))
}

fn trim_zeros(text: &str) -> String {
    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        text.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Result<Interval> {
        Interval::parse(text, &ParseOptions::default(), &Schedule::standard_week())
    }

    #[test]
    fn colon_fields_fill_from_the_right() {
        assert_eq!(parse("1:2:3").unwrap().field_text(), "0:0:0:0:1:2:3");
        assert_eq!(parse("1::3").unwrap().field_text(), "0:0:0:0:1:0:3");
        assert_eq!(parse("1:-2:3").unwrap().field_text(), "0:0:0:0:0:57:57");
    }

    #[test]
    fn words_and_signs() {
        assert_eq!(parse("two days").unwrap().field_text(), "0:0:0:2:0:0:0");
        assert_eq!(parse("2 days ago").unwrap().field_text(), "0:0:0:-2:0:0:0");
        assert_eq!(
            parse("-1 year 2 days").unwrap().field_text(),
            "-1:0:0:-2:0:0:0"
        );
        assert_eq!(parse("1.5 days").unwrap().field_text(), "0:0:0:1:12:0:0");
    }

    #[test]
    fn bad_text_is_a_typed_error() {
        for text in [
            "",
            "junk",
            "+",
            "1:2:3:4:5:6:7:8",
            "1 day 2 day",
            "1 year 2:3",
            "x",
        ] {
            assert!(parse(text).is_err(), "{text}");
        }
        assert_eq!(parse(""), Err(Error::ParseEmptyDuration));
        assert!(parse("99999999999999999999 days").is_err());
        assert!(parse("1:\u{e9}").is_err());
    }

    #[test]
    fn conversions_and_patterns() {
        let a = parse("1:2:3:4:5:6:7").unwrap();
        let schedule = Schedule::standard_week();
        assert_eq!(
            a.convert(Kind::Exact, &schedule).field_text(),
            "0:0:0:0:10831:53:31"
        );
        assert_eq!(
            a.render("%syy|%Dt|%.2sym", &schedule),
            "31556952|+1:2:+3:4:+5:6:7|38994804.00"
        );
        assert_eq!(a.render("%q %hsy %", &schedule), "%q %hsy %");
    }

    #[test]
    fn changes_are_checked() {
        let schedule = Schedule::standard_week();
        let a = parse("1:2:3:4:5:6:7").unwrap();
        let bad = [("type".to_owned(), Entry::Text("exact".to_owned()))];
        assert_eq!(
            a.change(&bad, false, &schedule),
            Err(Error::SetInvalidArguments)
        );
        let twice = [
            ("year".to_owned(), Entry::Int(1)),
            ("Year".to_owned(), Entry::Int(2)),
        ];
        assert!(a.change(&twice, false, &schedule).is_err());
        let text = [("year".to_owned(), Entry::Text("x".to_owned()))];
        assert_eq!(
            a.change(&text, false, &schedule),
            Err(Error::SetNonNumericOption)
        );
    }

    #[test]
    fn too_large_fields_are_refused() {
        assert!(
            Interval::new(
                [MAX_FIELD + 1, 0, 0, 0, 0, 0, 0],
                Mode::Standard,
                Kind::Approx
            )
            .is_err()
        );
        assert!(Schedule::new(0, 5).is_err());
    }
}

#[cfg(test)]
mod compare_fraction_tests {
    use super::*;

    #[test]
    fn a_fraction_in_a_colon_text_spreads_into_the_next_fields() {
        let schedule = Schedule::standard_week();
        let a = Interval::parse("1.5:0:0:0:0:0:0", &ParseOptions::default(), &schedule).unwrap();
        assert_eq!(a.fields()[0..2], [1, 6]);
        let b = Interval::parse("1:0:0:0:0:0:0", &ParseOptions::default(), &schedule).unwrap();
        assert_eq!(a.compare(&b, &schedule), Ok(1));
    }
}

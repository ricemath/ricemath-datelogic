//! Text sessions: reading and writing dates and durations over one configuration.
//!
//! A [`TextSession`] holds one configuration and one *kept* date value. Every method is one verb
//! of the session protocol. No method panics: a bad input gives a refusal or an error value.
//! Decision: a date text that cannot be read gives empty texts when it is written.

use crate::arithmetic::{add_interval_in_zone, instant_of_wall, wall_of};
use crate::business::Calendar;
use crate::business_arith::add_business_in;
use crate::config::{Config, FileError, Report, Value};
use crate::error::Error;
use crate::format::{Moment, render};
use crate::interval::{Interval, Mode, ParseOptions, Schedule};
use crate::language::{PhraseKind, WordTable};
use crate::parse_text::{Options, Parsed, Zone, parse_instant, read_clock_only};
use crate::pattern::{Failure, parse_with_pattern};
use crate::recurrence::{Env, Recurrence};
use crate::settings::{Clock, Context, RepeatRange};
use crate::value::Instant;
use crate::week::{WeekOneRule, WeekRules};
use crate::zone::period::{fields_of, period_at_utc};

/// The forms that a text session requires of a setting value, before the configuration reads
/// it. Decision: a session is strict where a looser form could hide a typing error: the search
/// limit is a whole number of 1 or more; a minute of the working hours has two digits; a week
/// rule and a language name have no blank around them; a language name has no hyphen and is not
/// the ambiguous code `no`; a fixed clock is `now`, `zone` or a stored date form with seconds
/// (`YYYY-MM-DD-hh:mm:ss`, `YYYYMMDDhh:mm:ss`), then the optional parts.
fn strict_value_ok(name: &str, value: &str) -> bool {
    let digits = |t: &str, n: usize| t.len() == n && t.bytes().all(|b| b.is_ascii_digit());
    match name.trim().to_ascii_lowercase().as_str() {
        "repeatsearchlimit" => {
            !value.is_empty()
                && value.len() <= 9
                && value.bytes().all(|b| b.is_ascii_digit())
                && value.bytes().any(|b| b != b'0')
        }
        "businessdaystart" | "businessdayend" => {
            let parts: Vec<&str> = value.trim().split(':').collect();
            parts.len() < 2
                || (parts.len() <= 3
                    && (1..=2).contains(&parts[0].len())
                    && parts[1..].iter().all(|p| digits(p, 2)))
        }
        "weekonerule" => value == value.trim(),
        "language" => {
            value == value.trim() && !value.contains('-') && !value.eq_ignore_ascii_case("no")
        }
        "fixedclock" => {
            let first = value.split(',').next().unwrap_or("");
            let lower = first.trim().to_ascii_lowercase();
            if lower == "now" || lower == "zone" || first.is_empty() {
                return true;
            }
            let dashed = first.len() == 19
                && digits(&first[0..4], 4)
                && first.as_bytes()[4] == b'-'
                && digits(&first[5..7], 2)
                && first.as_bytes()[7] == b'-'
                && digits(&first[8..10], 2)
                && first.as_bytes()[10] == b'-'
                && first.is_char_boundary(19)
                && digits(&first[11..13], 2)
                && first.as_bytes()[13] == b':'
                && digits(&first[14..16], 2)
                && first.as_bytes()[16] == b':'
                && digits(&first[17..19], 2);
            let packed = first.len() == 16
                && first.is_ascii()
                && digits(&first[0..10], 10)
                && first.as_bytes()[10] == b':'
                && digits(&first[11..13], 2)
                && first.as_bytes()[13] == b':'
                && digits(&first[14..16], 2);
            first.is_ascii() && (dashed || packed)
        }
        _ => true,
    }
}

/// The result of one read verb.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Read {
    /// The text gave a date.
    Accepted {
        /// The shown local date.
        value: String,
        /// The shown date in universal time.
        universal: String,
        /// The zone abbreviation.
        zone: String,
    },
    /// The text was refused for the reason (a code of the protocol).
    Refused(&'static str),
}

/// One text session.
pub struct TextSession {
    /// The encoding for bytes: set by `Encoding`, taken away by every setting of `Language`.
    bytes_encoding: Option<String>,
    config: Config,
    kept: Option<String>,
}

/// The shown form of fields: `YYYY-MM-DD hh:mm:ss`.
///
/// # References
///
/// - Method: `docs/methods/text_session.md#shown` (definition).
/// - Sources: none needed; see the method section.
pub fn shown(fields: [i64; 6]) -> String {
    let [y, m, d, h, mi, s] = fields;
    format!("{y:04}-{m:02}-{d:02} {h:02}:{mi:02}:{s:02}")
}

fn reason(error: &Error) -> &'static str {
    match error {
        Error::ParseEmpty => "empty",
        Error::ParseWrongWeekday => "wrong-weekday",
        Error::ParseWeekdayNotAllowed => "weekday-not-allowed",
        Error::ParseTwoTimes => "two-times",
        Error::ParseOffsetTooLarge => "offset-too-large",
        Error::ParseUnknownZone => "unknown-zone",
        Error::ParseInvalidInZone => "invalid-in-zone",
        Error::ParseInvalidDate => "invalid-date",
        Error::ParseUnrecognized => "unrecognized",
        _ => "failure",
    }
}

/// Letters with a separate combining mark (canonical equivalence of Unicode): base, mark, letter.
const COMPOSED: &[(char, char, char)] = &[
    ('a', '\u{0308}', 'ä'),
    ('e', '\u{0308}', 'ë'),
    ('i', '\u{0308}', 'ï'),
    ('o', '\u{0308}', 'ö'),
    ('u', '\u{0308}', 'ü'),
    ('y', '\u{0308}', 'ÿ'),
    ('A', '\u{0308}', 'Ä'),
    ('E', '\u{0308}', 'Ë'),
    ('I', '\u{0308}', 'Ï'),
    ('O', '\u{0308}', 'Ö'),
    ('U', '\u{0308}', 'Ü'),
    ('Y', '\u{0308}', 'Ÿ'),
    ('a', '\u{0301}', 'á'),
    ('e', '\u{0301}', 'é'),
    ('i', '\u{0301}', 'í'),
    ('o', '\u{0301}', 'ó'),
    ('u', '\u{0301}', 'ú'),
    ('y', '\u{0301}', 'ý'),
    ('A', '\u{0301}', 'Á'),
    ('E', '\u{0301}', 'É'),
    ('I', '\u{0301}', 'Í'),
    ('O', '\u{0301}', 'Ó'),
    ('U', '\u{0301}', 'Ú'),
    ('Y', '\u{0301}', 'Ý'),
    ('c', '\u{0301}', 'ć'),
    ('C', '\u{0301}', 'Ć'),
    ('n', '\u{0301}', 'ń'),
    ('N', '\u{0301}', 'Ń'),
    ('s', '\u{0301}', 'ś'),
    ('S', '\u{0301}', 'Ś'),
    ('z', '\u{0301}', 'ź'),
    ('Z', '\u{0301}', 'Ź'),
    ('a', '\u{0300}', 'à'),
    ('e', '\u{0300}', 'è'),
    ('i', '\u{0300}', 'ì'),
    ('o', '\u{0300}', 'ò'),
    ('u', '\u{0300}', 'ù'),
    ('y', '\u{0300}', 'ỳ'),
    ('A', '\u{0300}', 'À'),
    ('E', '\u{0300}', 'È'),
    ('I', '\u{0300}', 'Ì'),
    ('O', '\u{0300}', 'Ò'),
    ('U', '\u{0300}', 'Ù'),
    ('Y', '\u{0300}', 'Ỳ'),
    ('n', '\u{0300}', 'ǹ'),
    ('N', '\u{0300}', 'Ǹ'),
    ('a', '\u{0302}', 'â'),
    ('e', '\u{0302}', 'ê'),
    ('i', '\u{0302}', 'î'),
    ('o', '\u{0302}', 'ô'),
    ('u', '\u{0302}', 'û'),
    ('y', '\u{0302}', 'ŷ'),
    ('A', '\u{0302}', 'Â'),
    ('E', '\u{0302}', 'Ê'),
    ('I', '\u{0302}', 'Î'),
    ('O', '\u{0302}', 'Ô'),
    ('U', '\u{0302}', 'Û'),
    ('Y', '\u{0302}', 'Ŷ'),
    ('c', '\u{0302}', 'ĉ'),
    ('C', '\u{0302}', 'Ĉ'),
    ('s', '\u{0302}', 'ŝ'),
    ('S', '\u{0302}', 'Ŝ'),
    ('z', '\u{0302}', 'ẑ'),
    ('Z', '\u{0302}', 'Ẑ'),
    ('a', '\u{030a}', 'å'),
    ('u', '\u{030a}', 'ů'),
    ('y', '\u{030a}', 'ẙ'),
    ('A', '\u{030a}', 'Å'),
    ('U', '\u{030a}', 'Ů'),
    ('a', '\u{0303}', 'ã'),
    ('e', '\u{0303}', 'ẽ'),
    ('i', '\u{0303}', 'ĩ'),
    ('o', '\u{0303}', 'õ'),
    ('u', '\u{0303}', 'ũ'),
    ('y', '\u{0303}', 'ỹ'),
    ('A', '\u{0303}', 'Ã'),
    ('E', '\u{0303}', 'Ẽ'),
    ('I', '\u{0303}', 'Ĩ'),
    ('O', '\u{0303}', 'Õ'),
    ('U', '\u{0303}', 'Ũ'),
    ('Y', '\u{0303}', 'Ỹ'),
    ('n', '\u{0303}', 'ñ'),
    ('N', '\u{0303}', 'Ñ'),
    ('e', '\u{0327}', 'ȩ'),
    ('E', '\u{0327}', 'Ȩ'),
    ('c', '\u{0327}', 'ç'),
    ('C', '\u{0327}', 'Ç'),
    ('n', '\u{0327}', 'ņ'),
    ('N', '\u{0327}', 'Ņ'),
    ('s', '\u{0327}', 'ş'),
    ('S', '\u{0327}', 'Ş'),
    ('a', '\u{030c}', 'ǎ'),
    ('e', '\u{030c}', 'ě'),
    ('i', '\u{030c}', 'ǐ'),
    ('o', '\u{030c}', 'ǒ'),
    ('u', '\u{030c}', 'ǔ'),
    ('A', '\u{030c}', 'Ǎ'),
    ('E', '\u{030c}', 'Ě'),
    ('I', '\u{030c}', 'Ǐ'),
    ('O', '\u{030c}', 'Ǒ'),
    ('U', '\u{030c}', 'Ǔ'),
    ('c', '\u{030c}', 'č'),
    ('C', '\u{030c}', 'Č'),
    ('n', '\u{030c}', 'ň'),
    ('N', '\u{030c}', 'Ň'),
    ('s', '\u{030c}', 'š'),
    ('S', '\u{030c}', 'Š'),
    ('z', '\u{030c}', 'ž'),
    ('Z', '\u{030c}', 'Ž'),
];

/// The text with each letter and following combining mark read as the composed letter.
fn compose(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let joined = chars.peek().and_then(|m| {
            COMPOSED
                .iter()
                .find(|(b, mark, _)| *b == c && mark == m)
                .map(|(_, _, letter)| *letter)
        });
        if let Some(letter) = joined {
            chars.next();
            out.push(letter);
        } else {
            out.push(c);
        }
    }
    out
}

/// The table is the English one; the `native` flag is not a difference of language.
fn is_english(words: &WordTable) -> bool {
    let mut table = words.clone();
    table.extra.native = false;
    table == WordTable::english()
}

/// True when the encoding is ASCII and the text has other letters.
fn ascii_rejects(ctx: &Context, text: &str) -> bool {
    !text.is_ascii()
        && ctx
            .get("encoding")
            .is_ok_and(|e| e.eq_ignore_ascii_case("ascii"))
}

/// The phrase as English words: by the vocabulary of the language when it has one, else by
/// `to_english`. `None` when a word is not known.
fn english_of(
    ctx: &Context,
    words: &WordTable,
    text: &str,
    kind: PhraseKind,
    names: bool,
) -> Option<String> {
    let composed = compose(text);
    let text = composed.as_str();
    if words.extra.vocab.is_some() {
        if ascii_rejects(ctx, text) {
            return None;
        }
        words.translate(text, kind)
    } else if is_english(words)
        || !words.extra.words.is_empty()
        || !words.extra.date_words.is_empty()
    {
        Some(text.to_owned())
    } else {
        words.to_english(text, names).ok()
    }
}

/// Read a date text in the language of the table. A text that the table does not read is tried
/// again as English words; when both fail, the error of the first reading is the answer.
fn parse_in(
    text: &str,
    ctx: &Context,
    words: &WordTable,
    options: &Options,
) -> Result<Parsed, Error> {
    let composed = compose(text);
    let text = composed.as_str();
    let english = WordTable::english();
    if words.extra.vocab.is_some() {
        return match english_of(ctx, words, text, PhraseKind::Date, false) {
            Some(translated) => parse_instant(&translated, ctx, &english, options),
            None => Err(Error::ParseUnrecognized),
        };
    }
    match parse_instant(text, ctx, words, options) {
        Err(first)
            if !is_english(words)
                && words.extra.words.is_empty()
                && words.extra.date_words.is_empty()
                && !ascii_rejects(ctx, text) =>
        {
            // A text with no word of the language in it is not read as English.
            let phrase = words.to_english_phrase(text);
            if phrase == text {
                return Err(first);
            }
            parse_instant(&phrase, ctx, &english, options).map_err(|_| first)
        }
        other => other,
    }
}

/// The words of the language that the configuration selects.
fn words_of(config: &Config) -> WordTable {
    let mut table = selected_words(config);
    table.extra.native = true;
    table
}

fn selected_words(config: &Config) -> WordTable {
    let name = config.get_text("language").unwrap_or_default();
    let full = match name.to_ascii_lowercase().as_str() {
        "fr" => "french",
        "de" => "german",
        "es" => "spanish",
        "nl" => "dutch",
        "sv" => "swedish",
        other => {
            let mut table = WordTable::for_language(other).unwrap_or_else(WordTable::english);
            table.extra.day_phrases = crate::language::DayPhrases(config.language_named());
            return table;
        }
    };
    let mut table = WordTable::for_language(full).unwrap_or_else(WordTable::english);
    table.extra.day_phrases = crate::language::DayPhrases(config.language_named());
    table
}

fn accepted(moment: &Moment) -> Read {
    Read::Accepted {
        value: shown(moment.fields),
        universal: shown(fields_of(moment.utc)),
        zone: moment.abbreviation.clone(),
    }
}

/// A short offset text: `+hhmm`, or `+hhmmss` when seconds are not zero.
fn offset_name(offset: i64) -> String {
    let sign = if offset < 0 { '-' } else { '+' };
    let a = offset.abs();
    if a % 60 == 0 {
        format!("{sign}{:02}{:02}", a / 3600, a % 3600 / 60)
    } else {
        format!("{sign}{:02}{:02}{:02}", a / 3600, a % 3600 / 60, a % 60)
    }
}

/// The moment of a parsed date, shown in the zone that the text names when it names one.
fn moment_in_text_zone(parsed: &Parsed) -> Option<Moment> {
    let base = Moment::from_parsed(parsed).ok()?;
    let (utoff, is_dst, abbreviation) = match parsed.source.as_ref() {
        None => return Some(base),
        Some(Zone::Offset(0)) => (0, false, "Z".to_owned()),
        Some(Zone::Offset(o)) => (i32::try_from(*o).ok()?, false, offset_name(*o)),
        Some(Zone::Named { name, abbr }) => {
            let mut found = period_at_utc(name, parsed.utc).ok().flatten()?;
            if let Some(wanted) = abbr {
                if &found.abbreviation != wanted {
                    // The text names the abbreviation of another period of the zone.
                    for step in (-9..=9_i64).filter(|k| *k != 0) {
                        let other = period_at_utc(name, parsed.utc + step * 2_592_000)
                            .ok()
                            .flatten();
                        if let Some(p) = other.filter(|p| &p.abbreviation == wanted) {
                            found = p;
                            break;
                        }
                    }
                }
            }
            (found.utoff, found.is_dst, found.abbreviation)
        }
    };
    Some(Moment {
        fields: fields_of(parsed.utc + i64::from(utoff)),
        utc: parsed.utc,
        utoff,
        is_dst,
        abbreviation,
        current_standard: None,
    })
}

/// A word `am` or `pm` in the text, alone or after a clock (`5:06pm`), in any letter case.
fn has_english_ampm(text: &str) -> bool {
    text.split_whitespace().any(|token| {
        let mark = token.trim_start_matches(|c: char| c.is_ascii_digit() || c == ':');
        mark.eq_ignore_ascii_case("am") || mark.eq_ignore_ascii_case("pm")
    })
}

impl Default for TextSession {
    fn default() -> Self {
        Self::new()
    }
}

impl TextSession {
    /// A session over the default configuration with no kept value.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#textsession-new` (definition).
    /// - Sources: none needed; see the method section.
    pub fn new() -> Self {
        Self {
            bytes_encoding: None,
            config: Config::default(),
            kept: None,
        }
    }

    /// Apply one setting. `false` when the setting reports a diagnostic.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#textsession-set` (definition).
    /// - Sources: none needed; see the method section.
    pub fn set(
        &mut self,
        name: &str,
        value: &str,
        files: &dyn Fn(&str) -> Result<String, FileError>,
    ) -> bool {
        if !strict_value_ok(name, value) {
            return false;
        }
        let mut report = Report::default();
        self.config.set(name, value, files, &mut report);
        let ok = report.invalid_line.is_none() && report.diagnostics.is_empty();
        if ok && name.eq_ignore_ascii_case("language") {
            self.bytes_encoding = None;
        } else if ok && name.eq_ignore_ascii_case("encoding") {
            let first = value.split(',').next().unwrap_or("").trim();
            self.bytes_encoding = (!first.is_empty()).then(|| first.to_string());
        }
        ok
    }

    /// Apply the lines of a configuration file. `false` when a line gives a diagnostic.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#textsession-load` (definition).
    /// - Sources: none needed; see the method section.
    pub fn load(&mut self, text: &str, files: &dyn Fn(&str) -> Result<String, FileError>) -> bool {
        let mut report = Report::default();
        self.config.load_text(text, files, &mut report);
        report.invalid_line.is_none() && report.diagnostics.is_empty()
    }

    /// The value of a setting as text.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#textsession-get` (definition).
    /// - Sources: none needed; see the method section.
    pub fn get(&self, name: &str) -> Value {
        self.config
            .get_typed(name)
            .unwrap_or(Value::Text(String::new()))
    }

    /// Read a date text.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#textsession-read` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn read(&self, text: &str, options: &[&str]) -> Read {
        let mut chosen = Options::default();
        for name in options {
            if !chosen.skip(name) {
                return Read::Refused("failure");
            }
        }
        let ctx = self.config.context();
        match parse_in(text, ctx, &words_of(&self.config), &chosen) {
            Ok(parsed) => Self::from_parsed(&parsed),
            Err(error) => Read::Refused(reason(&error)),
        }
    }

    /// Read date text given as raw bytes. The input encoding is the first part of the setting
    /// `Encoding`. When it is empty, UTF-8 is tried and then the encodings of the language
    /// (see `encoding::auto_candidates`). A setting of `Language` takes the named encoding away for bytes, though the setting still shows its name; the first reading that gives a date wins. An unknown
    /// encoding or bytes that are not valid in it are refused as `unrecognized`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#textsession-read_bytes` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn read_bytes(&self, bytes: &[u8]) -> Read {
        if let Some(named) = self.bytes_encoding.as_deref() {
            return match crate::encoding::decode(named, bytes) {
                Some(text) => self.read(&text, &[]),
                None => Read::Refused("unrecognized"),
            };
        }
        let language = match self.get("language") {
            Value::Text(t) => t,
            _ => String::new(),
        };
        let mut first = Read::Refused("unrecognized");
        let tries = std::iter::once("utf-8")
            .chain(crate::encoding::auto_candidates(&language).iter().copied());
        for (i, name) in tries.enumerate() {
            if let Some(text) = crate::encoding::decode(name, bytes) {
                let r = self.read(&text, &[]);
                if matches!(r, Read::Accepted { .. }) {
                    return r;
                }
                if i == 0 {
                    first = r;
                }
            }
        }
        first
    }

    fn from_parsed(parsed: &Parsed) -> Read {
        match moment_in_text_zone(parsed) {
            Some(m) => accepted(&m),
            None => match Moment::from_parsed(parsed) {
                Ok(m) => accepted(&m),
                Err(error) => Read::Refused(reason(&error)),
            },
        }
    }

    /// Read a text with a pattern.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#textsession-read_pattern` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn read_pattern(&self, pattern: &str, text: &str) -> Read {
        let ctx = self.config.context();
        match parse_with_pattern(pattern, text, ctx, &words_of(&self.config)) {
            Ok(value) => {
                let zone = ctx.zone().unwrap_or("Etc/UTC");
                match period_at_utc(zone, value.utc) {
                    Ok(Some(p)) => Read::Accepted {
                        value: shown(fields_of(value.utc + i64::from(p.utoff))),
                        universal: shown(fields_of(value.utc)),
                        zone: p.abbreviation,
                    },
                    _ => Read::Refused("invalid-in-zone"),
                }
            }
            Err(Failure::NoMatch | Failure::InvalidRegex) => Read::Refused("unrecognized"),
            Err(Failure::Error(error)) => Read::Refused(match error {
                Error::PatternEmpty => "empty",
                Error::PatternWrongWeekday => "wrong-weekday",
                _ => "unrecognized",
            }),
        }
    }

    /// Read a text onto a base: only the time (`time` true) or only the date of the base changes.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#textsession-read_onto` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn read_onto(&self, base: &str, text: &str, time: bool) -> Read {
        let ctx = self.config.context();
        let words = words_of(&self.config);
        let options = Options::default();
        let Ok(b) = parse_in(base, ctx, &words, &options) else {
            return Read::Refused("failure");
        };
        if time {
            let (clock_text, clock_words) = if words.extra.vocab.is_some() {
                let Some(english) = english_of(ctx, &words, text, PhraseKind::Date, false) else {
                    return Read::Refused("unrecognized");
                };
                (english, WordTable::english())
            } else {
                (text.to_owned(), words.clone())
            };
            // English `am` and `pm` are not words of some languages (Russian, Turkish).
            if clock_words.extra.refuse_english_ampm && has_english_ampm(&clock_text) {
                return Read::Refused("unrecognized");
            }
            let now = parse_instant("now", ctx, &clock_words, &options).map(|n| n.fields);
            if let Some(found) = now.ok().and_then(|n| read_clock_only(&clock_text, n)) {
                return match found {
                    Ok((h, m, s)) => {
                        let combined = Parsed {
                            fields: [b.fields[0], b.fields[1], b.fields[2], h, m, s],
                            source_zone: None,
                            source: None,
                            ..b.clone()
                        };
                        Self::from_parsed(&combined)
                    }
                    Err(error) => Read::Refused(reason(&error)),
                };
            }
        }
        let t = match parse_in(text, ctx, &words, &options) {
            Ok(t) => t,
            Err(error) => return Read::Refused(reason(&error)),
        };
        let (d, c) = if time { (&b, &t) } else { (&t, &b) };
        let fields = [
            d.fields[0],
            d.fields[1],
            d.fields[2],
            c.fields[3],
            c.fields[4],
            c.fields[5],
        ];
        let combined = Parsed {
            fields,
            source_zone: None,
            source: None,
            ..b.clone()
        };
        Self::from_parsed(&combined)
    }

    fn keep(&mut self, record: Read) -> Read {
        if let Read::Accepted { value, .. } = &record {
            self.kept = Some(value.clone());
        }
        record
    }

    /// Read a text and keep the value when it is accepted.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#textsession-kept_read` (definition).
    /// - Sources: none needed; see the method section.
    pub fn kept_read(&mut self, text: &str, options: &[&str]) -> Read {
        let record = self.read(text, options);
        self.keep(record)
    }

    /// Read a text with a pattern and keep the value when it is accepted.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#textsession-kept_read_pattern` (definition).
    /// - Sources: none needed; see the method section.
    pub fn kept_read_pattern(&mut self, pattern: &str, text: &str) -> Read {
        let record = self.read_pattern(pattern, text);
        self.keep(record)
    }

    /// Read a time or a date onto the kept value (an unset kept value reads onto the clock).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#textsession-kept_read_onto` (definition).
    /// - Sources: none needed; see the method section.
    pub fn kept_read_onto(&mut self, text: &str, time: bool) -> Read {
        let base = self.kept.clone().unwrap_or_else(|| "now".to_owned());
        let record = self.read_onto(&base, text, time);
        self.keep(record)
    }

    /// The kept value, if any.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#textsession-kept_value` (definition).
    /// - Sources: none needed; see the method section.
    pub fn kept_value(&self) -> Option<&str> {
        self.kept.as_deref()
    }

    /// Write a date text with each pattern.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#textsession-write` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn write(&self, date: &str, patterns: &[&str]) -> Vec<String> {
        let ctx = self.config.context();
        let words = words_of(&self.config);
        let moment = parse_in(date, ctx, &words, &Options::default())
            .ok()
            .and_then(|p| moment_in_text_zone(&p));
        patterns
            .iter()
            .map(|p| {
                moment
                    .as_ref()
                    .map_or(String::new(), |m| render(p, m, ctx, &words))
            })
            .collect()
    }

    /// The recurrence environment of the settings.
    fn env(&self) -> Env {
        let ctx = self.config.context();
        let rule = WeekOneRule::parse(&self.config.get_text("weekonerule").unwrap_or_default())
            .unwrap_or(WeekOneRule::January(4));
        let rules = WeekRules::new(i64::from(ctx.first_weekday()), rule).unwrap_or_default();
        let now = match ctx.clock() {
            Clock::Fixed(c) | Clock::Running(c) => c.fields.map(i64::from),
            _ => [2040, 2, 28, 10, 20, 30],
        };
        let range = match self
            .config
            .get_text("repeatrange")
            .unwrap_or_default()
            .as_str()
        {
            "year" => RepeatRange::Year,
            "month" => RepeatRange::Month,
            "week" => RepeatRange::Week,
            "day" => RepeatRange::Day,
            "all" => RepeatRange::All,
            _ => RepeatRange::None,
        };
        let (first, last) = ctx.business_week();
        let mut work_week = [false; 7];
        for day in first..=last {
            if let Some(slot) = work_week.get_mut(usize::from(day).wrapping_sub(1)) {
                *slot = true;
            }
        }
        Env {
            rules,
            now,
            range,
            zone: ctx.zone().map(str::to_owned),
            work_week,
            tomorrow_first: ctx.nearest_prefers_later(),
            holidays: None,
            search_limit: 100,
        }
    }

    /// The business schedule of the settings: the working day and the working days of a week.
    fn schedule(&self) -> Schedule {
        let ctx = self.config.context();
        let (start, end) = ctx.business_day();
        let clock = |t: crate::settings::TimeOfDay| {
            i64::from(t.hour) * 3600 + i64::from(t.minute) * 60 + i64::from(t.second)
        };
        let mut seconds = clock(end) - clock(start);
        if ctx.all_hours() {
            seconds = 86_400;
        }
        let (first, last) = ctx.business_week();
        let days = i64::from(last) - i64::from(first) + 1;
        Schedule::new(seconds, days).unwrap_or_else(|_| Schedule::standard_week())
    }

    /// A duration text in the language of the settings.
    fn parse_duration(
        &self,
        text: &str,
        parse: &ParseOptions,
        schedule: &Schedule,
    ) -> Option<Interval> {
        let ctx = self.config.context();
        let words = words_of(&self.config);
        let english = english_of(ctx, &words, text, PhraseKind::Duration, false)?;
        let table = if words.extra.vocab.is_some() {
            WordTable::english()
        } else {
            words
        };
        Interval::parse_words(&english, parse, schedule, &table).ok()
    }

    /// Read a duration: its field text and kind name.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#textsession-duration` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn duration(&self, text: &str, options: &[&str]) -> Option<(String, &'static str)> {
        let mut parse = ParseOptions::default();
        for name in options {
            if *name == "nonormalize" {
                parse.no_normalize = true;
            } else {
                parse.mode_word = Some((*name).to_owned());
            }
        }
        // The word `and` only joins the parts of a duration (`2 days and 3 hours`).
        let joined: Vec<&str> = text
            .split_whitespace()
            .filter(|w| !w.eq_ignore_ascii_case("and"))
            .collect();
        let value = self.parse_duration(&joined.join(" "), &parse, &self.schedule())?;
        Some((value.field_text(), value.mode().name()))
    }

    /// Write a duration with each pattern; empty texts when the duration is not valid.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#textsession-duration_write` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn duration_write(&self, text: &str, patterns: &[&str]) -> Vec<String> {
        let schedule = self.schedule();
        let value = self.parse_duration(text, &ParseOptions::default(), &schedule);
        patterns
            .iter()
            .map(|p| {
                value
                    .as_ref()
                    .map_or(String::new(), |v| v.render(p, &schedule))
            })
            .collect()
    }

    /// The dates of a repetition text from `start` to `end` (both days included). `None` when
    /// the text, a limit or the search is refused.
    ///
    /// Decision: the base of the repetition is the first limit.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#textsession-repeat` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn repeat(&self, text: &str, base: &str, start: &str, end: &str) -> Option<Vec<String>> {
        let ctx = self.config.context();
        let own = words_of(&self.config);
        let translated = english_of(ctx, &own, text, PhraseKind::Date, true).and_then(|english| {
            let table = if own.extra.vocab.is_some() {
                WordTable::english()
            } else {
                own.clone()
            };
            self.repeat_with(&english, &table, base, start, end)
        });
        if translated.is_some() || own.extra.vocab.is_some() {
            return translated;
        }
        self.repeat_with(text, &own, base, start, end)
    }

    fn repeat_with(
        &self,
        english: &str,
        words: &WordTable,
        base: &str,
        start: &str,
        end: &str,
    ) -> Option<Vec<String>> {
        let ctx = self.config.context();
        let own = words_of(&self.config);
        let day = |t: &str| -> Option<[i64; 6]> {
            if let Ok(p) = parse_in(t, ctx, &own, &Options::default()) {
                return Some(p.fields);
            }
            // A plain `yyyy-mm-dd` limit is the start of that day.
            let parts: Vec<i64> = t
                .split('-')
                .map(|p| p.parse().ok())
                .collect::<Option<_>>()?;
            let [y, m, d] = <[i64; 3]>::try_from(parts).ok()?;
            Some([y, m, d, 0, 0, 0])
        };
        // A limit that is empty is the stored bound: the range of the setting `RepeatRange`.
        let limit = |t: &str| -> Option<Option<crate::recurrence::Civil>> {
            if t.is_empty() {
                return Some(None);
            }
            Some(Some(day(t)?))
        };
        let low = limit(start)?;
        let high = limit(end)?;
        let _ = base;
        let env = self.env();
        let mut recurrence = Recurrence::new();
        recurrence.set_frequency_words(english, &env, words).ok()?;
        let dates = match recurrence.dates(
            low,
            high.map(|h| [h[0], h[1], h[2], 23, 59, 59]),
            false,
            &env,
        ) {
            Ok(dates) => dates,
            // No limit and a range of `none`: nothing bounds the search, so no date is listed.
            Err(crate::Error::DatesOutOfRange) if low.is_none() && high.is_none() => Vec::new(),
            Err(_) => return None,
        };
        Some(dates.iter().map(crate::recurrence::shown).collect())
    }

    /// The business calendar of the settings and the holidays now in force.
    fn calendar(&self) -> Calendar {
        let ctx = self.config.context();
        Calendar::new(ctx.holidays(), ctx, &words_of(&self.config), self.env())
    }

    /// Add a duration text to a date text; the sum is a read record. A business duration moves
    /// in working time under the settings of the moment of the call.
    ///
    /// Decision: a date or duration that cannot be read, or a sum that no working time reaches,
    /// is refused with the reason `failure`; a date that cannot be read gives its own reason.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#shift` (definition).
    /// - Sources: none needed; see the method section.
    pub fn shift(&self, date: &str, amount: &str) -> Read {
        let ctx = self.config.context();
        let own = words_of(&self.config);
        let parsed = match parse_in(date, ctx, &own, &Options::default()) {
            Ok(parsed) => parsed,
            Err(error) => return Read::Refused(reason(&error)),
        };
        let schedule = self.schedule();
        let Some(interval) = english_of(ctx, &own, amount, PhraseKind::Duration, false).and_then(
            |text| {
                let words = if own.extra.vocab.is_some() {
                    WordTable::english()
                } else {
                    own.clone()
                };
                Interval::parse_words(&text, &ParseOptions::default(), &schedule, &words).ok()
            },
        ) else {
            return Read::Refused("failure");
        };
        let zone = ctx.zone().unwrap_or("Etc/UTC");
        let calendar = self.calendar();
        let moved = Instant::from_epoch_seconds(parsed.utc).and_then(|start| {
            if interval.mode() == Mode::Business {
                let wall = wall_of(zone, start)?;
                let day_start = calendar.hours().0;
                let moved =
                    add_business_in(&calendar, wall, &interval, false, day_start, &schedule)?;
                instant_of_wall(zone, moved, true, false)
            } else {
                add_interval_in_zone(zone, start, &interval, false)
            }
        });
        let Ok(end) = moved else {
            return Read::Refused("failure");
        };
        match wall_of(zone, end) {
            Ok(wall) => self.read(&shown(fields_of(wall.epoch_seconds())), &[]),
            Err(_) => Read::Refused("failure"),
        }
    }

    /// Whether a date text is a working moment (`with_clock`) or a working day (otherwise)
    /// under the working week, the working hours and the holidays now in force. `None` when
    /// the date cannot be read or the calendar cannot answer.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#working` (definition).
    /// - Sources: none needed; see the method section.
    pub fn working(&self, date: &str, with_clock: bool) -> Option<bool> {
        let ctx = self.config.context();
        let own = words_of(&self.config);
        let parsed = parse_in(date, ctx, &own, &Options::default()).ok()?;
        self.calendar()
            .is_working_moment(parsed.fields, with_clock)
            .ok()
    }
}

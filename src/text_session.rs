//! Text sessions: reading and writing dates and durations over one configuration.
//!
//! A [`TextSession`] holds one configuration and one *kept* date value. Every method is one verb
//! of the session protocol. No method panics: a bad input gives a refusal or an error value.
//! Decision: a date text that cannot be read gives empty texts when it is written.

use crate::config::{Config, FileError, Report, Value};
use crate::error::Error;
use crate::format::{Moment, render};
use crate::interval::{Interval, ParseOptions, Schedule};
use crate::language::WordTable;
use crate::parse_text::{Options, Parsed, Zone, parse_instant, read_clock_only};
use crate::pattern::{Failure, parse_with_pattern};
use crate::zone::period::{fields_of, period_at_utc};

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

/// The words of the language that the configuration selects.
fn words_of(config: &Config) -> WordTable {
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

impl Default for TextSession {
    fn default() -> Self {
        Self::new()
    }
}

impl TextSession {
    /// A session over the default configuration with no kept value.
    pub fn new() -> Self {
        Self {
            bytes_encoding: None,
            config: Config::default(),
            kept: None,
        }
    }

    /// Apply one setting. `false` when the setting reports a diagnostic.
    pub fn set(
        &mut self,
        name: &str,
        value: &str,
        files: &dyn Fn(&str) -> Result<String, FileError>,
    ) -> bool {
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
    pub fn load(&mut self, text: &str, files: &dyn Fn(&str) -> Result<String, FileError>) -> bool {
        let mut report = Report::default();
        self.config.load_text(text, files, &mut report);
        report.invalid_line.is_none() && report.diagnostics.is_empty()
    }

    /// The value of a setting as text.
    pub fn get(&self, name: &str) -> Value {
        self.config
            .get_typed(name)
            .unwrap_or(Value::Text(String::new()))
    }

    /// Read a date text.
    pub fn read(&self, text: &str, options: &[&str]) -> Read {
        let mut chosen = Options::default();
        for name in options {
            // A name that is no option switches nothing off.
            chosen.skip(name);
        }
        let ctx = self.config.context();
        match parse_instant(text, ctx, &words_of(&self.config), &chosen) {
            Ok(parsed) => Self::from_parsed(&parsed),
            Err(error) => Read::Refused(reason(&error)),
        }
    }

    /// Read date text given as raw bytes. The input encoding is the first part of the setting
    /// `Encoding`. When it is empty, UTF-8 is tried and then the encodings of the language
    /// (see `encoding::auto_candidates`). A setting of `Language` takes the named encoding away for bytes, though the setting still shows its name; the first reading that gives a date wins. An unknown
    /// encoding or bytes that are not valid in it are refused as `unrecognized`.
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
        match Moment::from_parsed(parsed) {
            // A text that names a zone is shown in the wall time of that zone.
            Ok(m) => accepted(&moment_in_text_zone(parsed).unwrap_or(m)),
            Err(error) => Read::Refused(reason(&error)),
        }
    }

    /// Read a text with a pattern.
    pub fn read_pattern(&self, pattern: &str, text: &str) -> Read {
        let ctx = self.config.context();
        match parse_with_pattern(pattern, text, ctx, &words_of(&self.config)) {
            Ok(value) => {
                let zone = ctx.zone().unwrap_or("Etc/UTC");
                match period_at_utc(zone, value.utc) {
                    Ok(Some(p)) => Read::Accepted {
                        value: shown(fields_of(value.utc.saturating_add(value.offset))),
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
    pub fn read_onto(&self, base: &str, text: &str, time: bool) -> Read {
        let ctx = self.config.context();
        let words = words_of(&self.config);
        let options = Options::default();
        let Ok(b) = parse_instant(base, ctx, &words, &options) else {
            return Read::Refused("failure");
        };
        if time {
            let now = parse_instant("now", ctx, &words, &options).map(|n| n.fields);
            if let Some(found) = now.ok().and_then(|n| read_clock_only(text, n)) {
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
        let t = match parse_instant(text, ctx, &words, &options) {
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
        // A refused text clears the kept value, so later text starts clean.
        self.kept = match &record {
            Read::Accepted { value, .. } => Some(value.clone()),
            Read::Refused(_) => None,
        };
        record
    }

    /// Read a text and keep the value when it is accepted.
    pub fn kept_read(&mut self, text: &str, options: &[&str]) -> Read {
        let record = self.read(text, options);
        self.keep(record)
    }

    /// Read a text with a pattern and keep the value when it is accepted.
    pub fn kept_read_pattern(&mut self, pattern: &str, text: &str) -> Read {
        let record = self.read_pattern(pattern, text);
        self.keep(record)
    }

    /// Read a time or a date onto the kept value (an unset kept value reads onto the clock).
    pub fn kept_read_onto(&mut self, text: &str, time: bool) -> Read {
        // With no kept value a date is read as it is: the time of day is the usual one.
        let record = match self.kept.clone() {
            None if !time => self.read(text, &[]),
            kept => self.read_onto(&kept.unwrap_or_else(|| "now".to_owned()), text, time),
        };
        self.keep(record)
    }

    /// The kept value, if any.
    pub fn kept_value(&self) -> Option<&str> {
        self.kept.as_deref()
    }

    /// Write a date text with each pattern.
    pub fn write(&self, date: &str, patterns: &[&str]) -> Vec<String> {
        let ctx = self.config.context();
        let words = words_of(&self.config);
        let moment = parse_instant(date, ctx, &words, &Options::default())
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

    /// List the dates of a repetition text from `start` to `end` (date texts of this session).
    /// `None` when a limit or the repetition is not read. The words follow the language.
    pub fn repeat(&self, text: &str, start: &str, end: &str) -> Option<Vec<String>> {
        use crate::recurrence::{Env, Recurrence, shown as civil_shown};
        let civil = |t: &str| -> Option<[i64; 6]> {
            match self.read(t, &[]) {
                Read::Accepted { value, .. } => {
                    let nums: Vec<i64> = value
                        .split(['-', ' ', ':'])
                        .filter_map(|p| p.parse().ok())
                        .collect();
                    <[i64; 6]>::try_from(nums).ok()
                }
                Read::Refused(_) => None,
            }
        };
        let (low, high) = (civil(start)?, civil(end)?);
        let env = Env {
            rules: crate::week::WeekRules::default(),
            now: civil("now")?,
            range: crate::settings::RepeatRange::None,
            zone: None,
            work_week: Env::MONDAY_TO_FRIDAY,
            tomorrow_first: true,
            holidays: None,
            search_limit: 100,
        };
        let mut recurrence = Recurrence::new();
        let english = words_of(&self.config).to_english_phrase(text);
        recurrence
            .set_frequency_words(&english, &env, &WordTable::english())
            .ok()?;
        let dates = recurrence.dates(Some(low), Some(high), false, &env).ok()?;
        Some(dates.iter().map(civil_shown).collect())
    }

    /// Read a duration: its field text and kind name.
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
        // Only a named language allows it.
        let named = self.config.language_named();
        let joined: Vec<&str> = text
            .split_whitespace()
            .filter(|w| !(named && w.eq_ignore_ascii_case("and")))
            .collect();
        // A decimal number (`5.`, `1.25`) is no ordinal and no clock time: hide its point from
        // the word translation.
        let hidden: Vec<String> = joined
            .iter()
            .map(|w| {
                let number = w.contains('.')
                    && w.trim_start_matches(['+', '-'])
                        .bytes()
                        .all(|b| b.is_ascii_digit() || b == b'.');
                if number {
                    w.replace('.', "_")
                } else {
                    (*w).to_owned()
                }
            })
            .collect();
        let english = words_of(&self.config)
            .to_english_phrase(&hidden.join(" "))
            .replace('_', ".");
        let value = Interval::parse(&english, &parse, &self.schedule()).ok()?;
        Some((value.text(), value.mode().name()))
    }

    /// Write a duration with each pattern; empty texts when the duration is not valid.
    pub fn duration_write(&self, text: &str, patterns: &[&str]) -> Vec<String> {
        let schedule = self.schedule();
        let value = Interval::parse(text, &ParseOptions::default(), &schedule).ok();
        patterns
            .iter()
            .map(|p| {
                value
                    .as_ref()
                    .map_or(String::new(), |v| v.render(p, &schedule))
            })
            .collect()
    }
}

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
use crate::parse_text::{Options, Parsed, Zone, parse_instant};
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

/// The words of the language that the configuration selects.
fn words_of(config: &Config) -> WordTable {
    let name = config.get_text("language").unwrap_or_default();
    let full = match name.to_ascii_lowercase().as_str() {
        "fr" => "french",
        "de" => "german",
        "es" => "spanish",
        "nl" => "dutch",
        "sv" => "swedish",
        other => return WordTable::for_language(other).unwrap_or_else(WordTable::english),
    };
    WordTable::for_language(full).unwrap_or_else(WordTable::english)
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
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#new` (definition).
    /// - Sources: none needed; see the method section.
    pub fn new() -> Self {
        Self {
            config: Config::default(),
            kept: None,
        }
    }

    /// Apply one setting. `false` when the setting reports a diagnostic.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#set` (definition).
    /// - Sources: none needed; see the method section.
    pub fn set(
        &mut self,
        name: &str,
        value: &str,
        files: &dyn Fn(&str) -> Result<String, FileError>,
    ) -> bool {
        let mut report = Report::default();
        self.config.set(name, value, files, &mut report);
        report.invalid_line.is_none() && report.diagnostics.is_empty()
    }

    /// Apply the lines of a configuration file. `false` when a line gives a diagnostic.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#load` (definition).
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
    /// - Method: `docs/methods/text_session.md#get` (definition).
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
    /// - Method: `docs/methods/text_session.md#read` (definition).
    /// - Sources: none needed; see the method section.
    pub fn read(&self, text: &str, options: &[&str]) -> Read {
        let mut chosen = Options::default();
        for name in options {
            if !chosen.skip(name) {
                return Read::Refused("failure");
            }
        }
        let ctx = self.config.context();
        match parse_instant(text, ctx, &words_of(&self.config), &chosen) {
            Ok(parsed) => Self::from_parsed(&parsed),
            Err(error) => Read::Refused(reason(&error)),
        }
    }

    fn from_parsed(parsed: &Parsed) -> Read {
        match Moment::from_parsed(parsed) {
            Ok(m) => accepted(&m),
            Err(error) => Read::Refused(reason(&error)),
        }
    }

    /// Read a text with a pattern.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#read_pattern` (definition).
    /// - Sources: none needed; see the method section.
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
    /// - Method: `docs/methods/text_session.md#read_onto` (definition).
    /// - Sources: none needed; see the method section.
    pub fn read_onto(&self, base: &str, text: &str, time: bool) -> Read {
        let ctx = self.config.context();
        let words = words_of(&self.config);
        let options = Options::default();
        let Ok(b) = parse_instant(base, ctx, &words, &options) else {
            return Read::Refused("failure");
        };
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
        if let Read::Accepted { value, .. } = &record {
            self.kept = Some(value.clone());
        }
        record
    }

    /// Read a text and keep the value when it is accepted.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#kept_read` (definition).
    /// - Sources: none needed; see the method section.
    pub fn kept_read(&mut self, text: &str, options: &[&str]) -> Read {
        let record = self.read(text, options);
        self.keep(record)
    }

    /// Read a text with a pattern and keep the value when it is accepted.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#kept_read_pattern` (definition).
    /// - Sources: none needed; see the method section.
    pub fn kept_read_pattern(&mut self, pattern: &str, text: &str) -> Read {
        let record = self.read_pattern(pattern, text);
        self.keep(record)
    }

    /// Read a time or a date onto the kept value (an unset kept value reads onto the clock).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#kept_read_onto` (definition).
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
    /// - Method: `docs/methods/text_session.md#kept_value` (definition).
    /// - Sources: none needed; see the method section.
    pub fn kept_value(&self) -> Option<&str> {
        self.kept.as_deref()
    }

    /// Write a date text with each pattern.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#write` (definition).
    /// - Sources: none needed; see the method section.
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

    /// Read a duration: its field text and kind name.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#duration` (definition).
    /// - Sources: none needed; see the method section.
    pub fn duration(&self, text: &str, options: &[&str]) -> Option<(String, &'static str)> {
        let mut parse = ParseOptions::default();
        for name in options {
            if *name == "nonormalize" {
                parse.no_normalize = true;
            } else {
                parse.mode_word = Some((*name).to_owned());
            }
        }
        let value = Interval::parse(text, &parse, &self.schedule()).ok()?;
        Some((value.field_text(), value.kind().name()))
    }

    /// Write a duration with each pattern; empty texts when the duration is not valid.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/text_session.md#duration_write` (definition).
    /// - Sources: none needed; see the method section.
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

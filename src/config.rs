//! Settings with their diagnostics, and configuration files with sections.
//!
//! A [`Config`] wraps a [`Context`]. [`Config::set`] applies one setting by name and reports the
//! diagnostics of `spec/PROTOCOL.md`, section 4.7. A file is read through a function that the
//! caller gives, so the library does no hidden file access; [`read_from_disk`] is the
//! ready-made reader of the working folder.
//!
//! Decisions where the scenarios are silent: a file nested more than 16 deep is reported as
//! `missing-file`; a line without `=` in a section of holidays or events is an invalid line like
//! one in the section `Conf`; the number of lines is not limited.

use crate::Error;
use crate::settings::{Clock, ClockSetting, Context, DstMode, Outcome};
use crate::zone::data::load_zone;
use crate::zone::period::{epoch_from_fields, period_at_wall};

/// Why a file could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileError {
    /// There is no such file, or it is not a file.
    Missing,
    /// The file exists and cannot be read.
    Unreadable,
}

/// A function that gives the text of a file by its path.
pub type Reader<'a> = &'a dyn Fn(&str) -> Result<String, FileError>;

/// The reader of the working folder.
///
/// # References
///
/// - Method: `docs/methods/config.md#read_from_disk` (definition).
/// - Sources: none needed; see the method section.
pub fn read_from_disk(path: &str) -> Result<String, FileError> {
    let p = std::path::Path::new(path);
    if !p.is_file() {
        return Err(FileError::Missing);
    }
    std::fs::read_to_string(p).map_err(|_| FileError::Unreadable)
}

/// A value of a setting as the interfaces show it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// A text.
    Text(String),
    /// A number.
    Number(i64),
}

/// The diagnostics of one request, and the invalid line that stopped a file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// The diagnostic codes, in the order found.
    pub diagnostics: Vec<&'static str>,
    /// The text of the first invalid line; loading stops there.
    pub invalid_line: Option<String>,
}

const MAX_DEPTH: usize = 16;

/// A context with the texts that the settings show.
#[derive(Clone, Debug)]
pub struct Config {
    ctx: Context,
    order_text: String,
    language_text: String,
    language_named: bool,
    encoding_text: String,
    limit_text: String,
    range_text: String,
    all_hours_text: Option<String>,
    explicit: Vec<String>,
    raw: Vec<(String, String)>,
    zone_service: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config::new(Context::new())
    }
}

fn parse_time(v: &str) -> Option<String> {
    let v = v.trim();
    if v.contains(':') {
        return Some(v.to_string());
    }
    if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let pair = |i: usize| &v[i..i + 2];
    match v.len() {
        1 => Some(format!("0{v}:00:00")),
        2 => Some(format!("{v}:00:00")),
        4 => Some(format!("{}:{}:00", pair(0), pair(2))),
        6 => Some(format!("{}:{}:{}", pair(0), pair(2), pair(4))),
        _ => None,
    }
}

fn seconds(t: crate::settings::TimeOfDay) -> u32 {
    u32::from(t.hour) * 3600 + u32::from(t.minute) * 60 + u32::from(t.second)
}

fn language_known(name: &str) -> bool {
    let lower = name.trim().to_ascii_lowercase();
    let full = match lower.as_str() {
        "en" => "english",
        "fr" => "french",
        "de" => "german",
        "es" => "spanish",
        "nl" => "dutch",
        "sv" => "swedish",
        other => other,
    };
    crate::language::WordTable::for_language(full).is_some()
}

fn zone_known(name: &str) -> bool {
    load_zone(name.trim()).is_ok()
}

impl Config {
    /// A configuration over a context.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/config.md#config-new` (definition).
    /// - Sources: none needed; see the method section.
    pub fn new(ctx: Context) -> Config {
        let get = |n: &str| ctx.get(n).unwrap_or_default();
        Config {
            order_text: get("numericdateorder"),
            language_text: get("language"),
            language_named: false,
            encoding_text: get("encoding"),
            limit_text: get("repeatsearchlimit"),
            range_text: get("repeatrange"),
            all_hours_text: None,
            explicit: Vec::new(),
            raw: Vec::new(),
            zone_service: true,
            ctx,
        }
    }

    fn remember(&mut self, key: &str, value: &str) {
        self.raw.retain(|(k, _)| k != key);
        self.raw.push((key.to_string(), value.to_string()));
    }

    /// Say whether the configuration has a zone service. Without one, the settings `FixedClock`,
    /// `RunningClock` and `TZ` give the diagnostic `needs-zone-service` and change nothing.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/config.md#config-set_zone_service` (definition).
    /// - Sources: none needed; see the method section.
    pub fn set_zone_service(&mut self, available: bool) {
        self.zone_service = available;
    }

    /// The names of all settings, sorted.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/config.md#config-names` (definition).
    /// - Sources: none needed; see the method section.
    pub fn names() -> Vec<&'static str> {
        // `Encoding` and `SettingsFile` are not in the list of names that a context reports.
        let mut names: Vec<&'static str> = crate::settings::SETTING_NAMES
            .iter()
            .copied()
            .filter(|n| !matches!(*n, "encoding" | "settingsfile"))
            .collect();
        names.sort_unstable();
        names
    }

    /// The context with the settings.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/config.md#config-context` (definition).
    /// - Sources: none needed; see the method section.
    pub fn context(&self) -> &Context {
        &self.ctx
    }

    /// The context, to change it directly.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/config.md#config-context_mut` (definition).
    /// - Sources: none needed; see the method section.
    pub fn context_mut(&mut self) -> &mut Context {
        &mut self.ctx
    }

    fn check_clock(&self, c: &ClockSetting) -> bool {
        let zone = c.zone.as_deref().unwrap_or("Etc/UTC");
        if !zone_known(zone) {
            return false;
        }
        let Ok(wall) = epoch_from_fields(&c.fields.map(i64::from)) else {
            return false;
        };
        let prefer = matches!(c.dst, Some(DstMode::Dst | DstMode::DstOnly));
        match period_at_wall(zone.trim(), wall, prefer) {
            Ok(Some(p)) => match c.dst {
                Some(DstMode::StdOnly) => !p.is_dst,
                Some(DstMode::DstOnly) => p.is_dst,
                _ => true,
            },
            _ => false,
        }
    }

    /// Apply one setting. The diagnostics go to the report. A setting that is not accepted
    /// changes nothing.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/config.md#config-set` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn set(&mut self, name: &str, value: &str, reader: Reader<'_>, report: &mut Report) {
        self.set_at(name, value, reader, report, 0);
    }

    fn set_at(
        &mut self,
        name: &str,
        value: &str,
        reader: Reader<'_>,
        report: &mut Report,
        depth: usize,
    ) {
        let key = name.trim().to_ascii_lowercase();
        let invalid = |r: &mut Report| r.diagnostics.push("invalid-setting");
        if !self.zone_service && matches!(key.as_str(), "fixedclock" | "runningclock" | "tz") {
            report.diagnostics.push("needs-zone-service");
            return;
        }
        match key.as_str() {
            "ignore" => {}
            "restoredefaults" => {
                let zone_service = self.zone_service;
                let clock = self.ctx.clock().clone();
                *self = Config::new(Context::new());
                self.zone_service = zone_service;
                self.ctx.keep_clock(clock);
                self.language_text = "english".to_string();
            }
            "settingsfile" => {
                let path = value.trim();
                if path.is_empty() {
                    return;
                }
                if depth >= MAX_DEPTH {
                    report.diagnostics.push("missing-file");
                    return;
                }
                match reader(path) {
                    Ok(text) => self.load_at(&text, reader, report, depth + 1),
                    Err(FileError::Missing) => report.diagnostics.push("missing-file"),
                    Err(FileError::Unreadable) => report.diagnostics.push("unreadable-file"),
                }
            }
            "numericdateorder" => {
                let v = value.trim();
                let _ = self
                    .ctx
                    .set("numericdateorder", if v == "US" { "US" } else { "other" });
                self.order_text = v.to_string();
            }
            "language" => {
                let v = value.trim();
                if language_known(v) && self.ctx.set("language", v).is_ok() {
                    self.language_text = v.to_string();
                    self.language_named = true;
                } else {
                    report.diagnostics.push("invalid-language");
                }
            }
            "encoding" => {
                let v = value.trim();
                let parts: Vec<&str> = v.split(',').collect();
                let ok = parts.len() <= 2
                    && parts.iter().all(|p| {
                        let p = p.trim();
                        p.is_empty() || crate::encoding::is_known(p)
                    });
                if ok {
                    self.encoding_text = v.to_string();
                } else {
                    invalid(report);
                }
            }
            "serializedform" => {
                let v = value.trim();
                if matches!(v, "0" | "1" | "2") {
                    let _ = self.ctx.set("serializedform", v);
                } else {
                    report.diagnostics.push("invalid-value");
                }
            }
            "repeatsearchlimit" => {
                let v = value.trim();
                let _ = self.ctx.set("repeatsearchlimit", v);
                self.limit_text = v.to_string();
            }
            "repeatrange" => {
                let v = value.trim();
                let lower = v.to_ascii_lowercase();
                if self.ctx.set("repeatrange", &lower).is_err() {
                    invalid(report);
                    return;
                }
                if lower != v {
                    let _ = self.ctx.set("repeatrange", "none");
                }
                self.range_text = v.to_string();
            }
            "januaryfirstrule" => match self.ctx.set(&key, value) {
                Ok(_) => report.diagnostics.push("deprecated-setting"),
                Err(_) => invalid(report),
            },
            "tz" => {
                if !zone_known(value) {
                    report.diagnostics.push("invalid-zone");
                } else if self.ctx.set("tz", value).is_ok() {
                    report.diagnostics.push("deprecated-setting");
                } else {
                    invalid(report);
                }
            }
            "fixedclock" | "runningclock" => {
                if key == "fixedclock" && value.trim().eq_ignore_ascii_case("now") {
                    self.ctx.use_system_clock();
                    return;
                }
                let mut next = self.ctx.clone();
                // `now,zone` and `zone,zone` read the system clock: they act as a running clock.
                let first = value
                    .split(',')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_ascii_lowercase();
                let kind = if key == "fixedclock"
                    && value.contains(',')
                    && (first == "now" || first == "zone")
                {
                    "runningclock"
                } else {
                    key.as_str()
                };
                if next.set(kind, value).is_err() {
                    invalid(report);
                    return;
                }
                let ok = match next.clock() {
                    Clock::Fixed(c) | Clock::Running(c) => self.check_clock(c),
                    Clock::RunningNow(z) => zone_known(z),
                    Clock::RunningZones(a, b) => (a == "zone" || zone_known(a)) && zone_known(b),
                    Clock::System => true,
                };
                if ok {
                    self.ctx = next;
                } else {
                    report.diagnostics.push("invalid-zone");
                }
            }
            "businessweekstart" | "businessweekend" => {
                let v = value.trim().trim_start_matches('+');
                let (start, end) = self.ctx.business_week();
                let mut next = self.ctx.clone();
                if next.set(&key, v).is_err() {
                    return invalid(report);
                }
                let (s, e) = next.business_week();
                if s >= e {
                    let _ = (start, end);
                    return invalid(report);
                }
                self.ctx = next;
                self.remember(&key, value.trim());
                self.explicit.push(key);
            }
            "businessdaystart" | "businessdayend" => {
                let Some(t) = parse_time(value) else {
                    return invalid(report);
                };
                let mut next = self.ctx.clone();
                if next.set(&key, &t).is_err() {
                    return invalid(report);
                }
                let (s, e) = next.business_day();
                if seconds(s) >= seconds(e) {
                    return invalid(report);
                }
                // Working hours that are set replace the 24-hour working day.
                let _ = next.set("businessdayallhours", "0");
                self.ctx = next;
                self.all_hours_text = None;
            }
            "businessdayallhours" => {
                if self.ctx.set(&key, value).is_err() {
                    return invalid(report);
                }
                if value.trim() == "1" {
                    let _ = self.ctx.set("businessdaystart", "00:00:00");
                    let _ = self.ctx.set("businessdayend", "24:00:00");
                }
                self.all_hours_text = Some(value.trim().to_string());
            }
            _ => match self.ctx.set(&key, value) {
                Ok(Outcome::Stored | Outcome::Deprecated | Outcome::FileRequested(_)) => {
                    if key == "weekonerule" {
                        self.remember(&key, value.trim());
                    }
                    self.explicit.push(key);
                }
                Err(Error::SetUnknownOption) => report.diagnostics.push("unknown-setting"),
                Err(_) => invalid(report),
            },
        }
    }

    /// Read the text of a configuration file and apply it (sections `Conf`, `Holidays` and
    /// `Events`).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/config.md#config-load_text` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn load_text(&mut self, text: &str, reader: Reader<'_>, report: &mut Report) {
        self.load_at(text, reader, report, 0);
    }

    fn load_at(&mut self, text: &str, reader: Reader<'_>, report: &mut Report, depth: usize) {
        #[derive(PartialEq)]
        enum Section {
            Conf,
            Holidays,
            Events,
            Unknown,
        }
        let mut section = Section::Conf;
        for raw in text.lines() {
            if report.invalid_line.is_some() {
                return;
            }
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(name) = line.strip_prefix('*') {
                section = match name.trim().to_ascii_lowercase().as_str() {
                    "conf" => Section::Conf,
                    "holidays" => Section::Holidays,
                    "events" => Section::Events,
                    _ => {
                        report.diagnostics.push("unknown-section");
                        Section::Unknown
                    }
                };
                continue;
            }
            if section == Section::Unknown {
                continue;
            }
            let Some((left, right)) = line.split_once('=') else {
                report.invalid_line = Some(line.to_string());
                return;
            };
            let (left, right) = (left.trim(), right.trim());
            match section {
                Section::Conf => self.set_at(left, right, reader, report, depth),
                Section::Holidays => self.ctx.add_holiday(left, right),
                Section::Events => self.ctx.add_event(left, right),
                Section::Unknown => {}
            }
        }
    }

    /// The attempt limit: the stored text as a number; 100 when it is no number.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/config.md#config-search_limit` (definition).
    /// - Sources: none needed; see the method section.
    pub fn search_limit(&self) -> i64 {
        self.limit_text.trim().parse().unwrap_or(100)
    }

    /// `true` when a setting of `Language` named the language.
    pub(crate) fn language_named(&self) -> bool {
        self.language_named
    }

    /// A setting as text, as the interfaces show it. Names that only act read as an empty text.
    ///
    /// # Errors
    ///
    /// [`Error::SetUnknownOption`] for a name that is not a setting.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/config.md#config-get_text` (definition).
    /// - Sources: none needed; see the method section.
    pub fn get_text(&self, name: &str) -> crate::Result<String> {
        let key = name.trim().to_ascii_lowercase();
        if let Some((_, text)) = self.raw.iter().find(|(k, _)| *k == key) {
            return Ok(text.clone());
        }
        Ok(match key.as_str() {
            "numericdateorder" => self.order_text.clone(),
            "language" => self.language_text.clone(),
            "encoding" => self.encoding_text.clone(),
            "repeatsearchlimit" => self.limit_text.clone(),
            "repeatrange" => self.range_text.clone(),
            "businessdayallhours" => self
                .all_hours_text
                .clone()
                .unwrap_or_else(|| self.ctx.get(&key).unwrap_or_default()),
            "fixedclock" | "runningclock" => self.flag_of(&key).to_string(),
            "settingsfile" | "clearholidays" | "clearevents" | "januaryfirstrule"
            | "restoredefaults" | "ignore" => String::new(),
            _ => self.ctx.get(&key)?,
        })
    }

    fn flag_of(&self, key: &str) -> i64 {
        let running = matches!(
            self.ctx.clock(),
            Clock::Running(_) | Clock::RunningNow(_) | Clock::RunningZones(..)
        );
        let fixed = running || matches!(self.ctx.clock(), Clock::Fixed(_));
        i64::from(if key == "fixedclock" { fixed } else { running })
    }

    /// A setting as a typed value: numbers for the weekdays, the clock flags and the 24-hour
    /// flag, texts for the others.
    ///
    /// # Errors
    ///
    /// [`Error::SetUnknownOption`] for a name that is not a setting.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/config.md#config-get_typed` (definition).
    /// - Sources: none needed; see the method section.
    pub fn get_typed(&self, name: &str) -> crate::Result<Value> {
        let key = name.trim().to_ascii_lowercase();
        match key.as_str() {
            "fixedclock" | "runningclock" => Ok(Value::Number(self.flag_of(&key))),
            "firstweekday" | "businessweekstart" | "businessweekend"
                if !self.explicit.contains(&key) =>
            {
                Ok(Value::Number(self.get_text(&key)?.parse().unwrap_or(0)))
            }
            "businessdayallhours" if self.all_hours_text.is_none() => {
                Ok(Value::Number(self.get_text(&key)?.parse().unwrap_or(0)))
            }
            _ => self.get_text(&key).map(Value::Text),
        }
    }
}

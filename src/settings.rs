//! Settings store and context (`spec/PROTOCOL.md`, sections 1.4 and 1.5).
//!
//! A [`Context`] holds every setting. [`Context::new`] gives the defaults of section 1.5.
//! [`Context::fixed`] gives the fixed context of section 1.4. [`Context::set`] checks a value
//! and changes nothing when the value is not permitted.
//!
//! Decisions where the protocol is silent: a value that is not permitted is rejected
//! (`AGENTS.md`, 2.4); names ignore letter case; the zone of a clock is kept as text because the
//! zone data is a later task. Settings that read files (`SettingsFile`) or that only exist as
//! actions (`RestoreDefaults`, `ClearHolidays`, `ClearEvents`) are handled by [`Context::set`]
//! without a file access: `SettingsFile` answers [`Outcome::FileRequested`].
//!
//! Rules for copies: a [`Clone`] of a context is an independent copy. A change in the copy
//! never changes the original, and the other way round. A "child" that shares a configuration
//! in the protocol is the same value passed by reference; a copy is always independent.

use crate::error::{Error, Result};

/// The rule for a two-digit year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortYearRule {
    /// A window that starts this many years before this year (`0` to `99`).
    Window(u8),
    /// The present century (`C`).
    PresentCentury,
    /// The century with this number of hundreds, for example `Cnn` (`0` to `99`).
    Century(u8),
    /// The hundred years that start in this year (`Cnnnn`).
    StartYear(u16),
}

/// The time of a date text without a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OmittedTime {
    /// 00:00:00.
    Midnight,
    /// The current time of the clock.
    Current,
}

/// The rule that selects week one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeekOneRule {
    /// Week one contains January N (1 to 7).
    Jan(u8),
    /// Week one contains the first weekday N (1 to 7) of January.
    Dow(u8),
    /// Week one starts on the first `FirstWeekday` of January.
    FirstWeekday,
}

/// The default range of a recurrence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepeatRange {
    /// No range.
    None,
    /// The year.
    Year,
    /// The month.
    Month,
    /// The week.
    Week,
    /// The day.
    Day,
    /// All.
    All,
}

/// The form of the stored date text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SerializedForm {
    /// `YYYYMMDDHH:MM:SS`.
    Compact,
    /// `YYYYMMDDHHMMSS`.
    Digits,
    /// `YYYY-MM-DD-HH:MM:SS`.
    Dashed,
}

/// A time of day in the working hours.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TimeOfDay {
    /// Hour, 0 to 24.
    pub hour: u8,
    /// Minute, 0 to 59.
    pub minute: u8,
    /// Second, 0 to 59.
    pub second: u8,
}

/// The preference or condition for a time in a clock setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DstMode {
    /// Prefer standard time.
    Std,
    /// Prefer daylight saving time.
    Dst,
    /// Only standard time.
    StdOnly,
    /// Only daylight saving time.
    DstOnly,
}

/// A clock instant: civil date and time, and an optional preference and zone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClockSetting {
    /// Year, month, day, hour, minute, second.
    pub fields: [i32; 6],
    /// The `dst` part, if given.
    pub dst: Option<DstMode>,
    /// The zone name, if given. The name is not checked here.
    pub zone: Option<String>,
}

/// What the "now" of a context is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Clock {
    /// The system clock is read by the caller. No setting.
    System,
    /// "Now" is this instant and does not move.
    Fixed(ClockSetting),
    /// "Now" starts at this instant and moves.
    Running(ClockSetting),
    /// "Now" is the system time, read in a zone (`now,zone`).
    RunningNow(String),
    /// "Now" is the system time of one zone shown in another (`zone,zone`).
    RunningZones(String, String),
}

/// The result of a setting change that was accepted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The value is stored.
    Stored,
    /// The setting is deprecated; the value is stored and the diagnostic `deprecated-setting`
    /// applies.
    Deprecated,
    /// A configuration file must be read by the caller (`SettingsFile`).
    FileRequested(String),
}

/// All settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    language: String,
    encoding: Option<String>,
    us_order: bool,
    month_year_order: Option<bool>,
    short_year: ShortYearRule,
    omitted_time: OmittedTime,
    period_separator: bool,
    first_weekday: u8,
    week_one: WeekOneRule,
    business_week: (u8, u8),
    business_day: (TimeOfDay, TimeOfDay),
    all_hours: bool,
    nearest_later: bool,
    holidays: Vec<(String, String)>,
    events: Vec<(String, String)>,
    repeat_range: RepeatRange,
    search_limit: u32,
    serialized: SerializedForm,
    posix: bool,
    clock: Clock,
    zone: Option<String>,
}

/// All setting names of section 1.5 that hold a value, in lower case and sorted.
pub const SETTING_NAMES: &[&str] = &[
    "businessdayallhours",
    "businessdayend",
    "businessdaystart",
    "businessweekend",
    "businessweekstart",
    "clearevents",
    "clearholidays",
    "encoding",
    "firstweekday",
    "fixedclock",
    "januaryfirstrule",
    "language",
    "monthyearorder",
    "nearestpreferslater",
    "numericdateorder",
    "omittedtime",
    "periodtimeseparator",
    "posixdirectives",
    "repeatrange",
    "repeatsearchlimit",
    "restoredefaults",
    "runningclock",
    "serializedform",
    "settingsfile",
    "shortyearrule",
    "tz",
    "weekonerule",
];

fn bad() -> Error {
    Error::SetInvalidArguments
}

fn flag(v: &str) -> Result<bool> {
    match v.trim() {
        "0" => Ok(false),
        "1" => Ok(true),
        _ => Err(bad()),
    }
}

fn digits(v: &str) -> Option<u32> {
    if v.is_empty() || v.len() > 9 || !v.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    v.parse().ok()
}

fn weekday(v: &str) -> Result<u8> {
    match digits(v.trim()) {
        Some(n @ 1..=7) => Ok(n as u8),
        _ => Err(bad()),
    }
}

/// Parse `H:MM`, `HH:MM` or `HH:MM:SS`; `24:00:00` is the largest.
fn time_of_day(v: &str) -> Result<TimeOfDay> {
    let parts: Vec<&str> = v.trim().split(':').collect();
    if parts.len() < 2 || parts.len() > 3 {
        return Err(bad());
    }
    let mut n = [0u32; 3];
    for (i, p) in parts.iter().enumerate() {
        if p.len() > 2 {
            return Err(bad());
        }
        n[i] = digits(p).ok_or_else(bad)?;
    }
    if n[1] > 59 || n[2] > 59 || n[0] > 24 || (n[0] == 24 && (n[1] > 0 || n[2] > 0)) {
        return Err(bad());
    }
    Ok(TimeOfDay {
        hour: n[0] as u8,
        minute: n[1] as u8,
        second: n[2] as u8,
    })
}

fn short_year(v: &str) -> Result<ShortYearRule> {
    let v = v.trim();
    if let Some(rest) = v.strip_prefix(['C', 'c']) {
        return match rest.len() {
            0 => Ok(ShortYearRule::PresentCentury),
            2 => Ok(ShortYearRule::Century(digits(rest).ok_or_else(bad)? as u8)),
            4 => Ok(ShortYearRule::StartYear(
                digits(rest).ok_or_else(bad)? as u16
            )),
            _ => Err(bad()),
        };
    }
    match digits(v) {
        Some(n @ 0..=99) if v.len() <= 2 => Ok(ShortYearRule::Window(n as u8)),
        Some(100) if v == "100" => Ok(ShortYearRule::Window(100)),
        _ => Err(bad()),
    }
}

fn week_one(v: &str) -> Result<WeekOneRule> {
    let v = v.trim().to_ascii_lowercase();
    if v == "firstweekday" {
        return Ok(WeekOneRule::FirstWeekday);
    }
    let day = |rest: &str| match digits(rest) {
        Some(n @ 1..=7) if rest.len() == 1 => Ok(n as u8),
        _ => Err(bad()),
    };
    if let Some(r) = v.strip_prefix("jan") {
        return Ok(WeekOneRule::Jan(day(r)?));
    }
    if let Some(r) = v.strip_prefix("dow") {
        return Ok(WeekOneRule::Dow(day(r)?));
    }
    Err(bad())
}

fn days_in_month(y: i32, m: i32) -> i32 {
    match m {
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn zone_text(v: &str) -> Result<String> {
    let v = v.trim();
    if v.is_empty() || v.chars().any(|c| c.is_control() || c == ',') {
        return Err(bad());
    }
    Ok(v.to_string())
}

/// Parse `YYYY-MM-DD[ HH:MM[:SS]]` (also with `T`).
fn clock_date(v: &str) -> Result<[i32; 6]> {
    let v = v.trim();
    // `YYYY-MM-DD-HH:MM:SS` and `YYYYMMDDHH:MM:SS` are the stored forms of a date.
    let owned;
    let v = if v.len() >= 11
        && v.is_char_boundary(10)
        && v.as_bytes()[10] == b'-'
        && v.as_bytes()[4] == b'-'
    {
        owned = format!("{} {}", &v[..10], &v[11..]);
        owned.as_str()
    } else if v.len() >= 10
        && v.is_char_boundary(8)
        && v.bytes().take(8).all(|b| b.is_ascii_digit())
    {
        owned = format!("{}-{}-{} {}", &v[..4], &v[4..6], &v[6..8], &v[8..]);
        owned.as_str()
    } else {
        v
    };
    let (d, t) = match v.find([' ', 'T']) {
        Some(i) => (&v[..i], Some(v[i + 1..].trim())),
        None => (v, None),
    };
    let dp: Vec<&str> = d.split('-').collect();
    if dp.len() != 3 || dp[0].len() != 4 || dp[1].len() != 2 || dp[2].len() != 2 {
        return Err(bad());
    }
    let y = digits(dp[0]).ok_or_else(bad)? as i32;
    let m = digits(dp[1]).ok_or_else(bad)? as i32;
    let day = digits(dp[2]).ok_or_else(bad)? as i32;
    if !(1..=12).contains(&m) || day < 1 || day > days_in_month(y, m) || y < 1 {
        return Err(bad());
    }
    let t = match t {
        Some(t) => time_of_day(t)?,
        None => TimeOfDay {
            hour: 0,
            minute: 0,
            second: 0,
        },
    };
    if t.hour == 24 {
        // 24:00:00 is the end of the day: the clock shows midnight of the next day.
        if t.minute != 0 || t.second != 0 {
            return Err(bad());
        }
        let (ny, nm, nd) = if day < days_in_month(y, m) {
            (y, m, day + 1)
        } else if m < 12 {
            (y, m + 1, 1)
        } else {
            (y + 1, 1, 1)
        };
        if ny > 9999 {
            return Err(bad());
        }
        return Ok([ny, nm, nd, 0, 0, 0]);
    }
    Ok([y, m, day, t.hour as i32, t.minute as i32, t.second as i32])
}

fn clock_setting(v: &str) -> Result<ClockSetting> {
    let parts: Vec<&str> = v.split(',').collect();
    if parts.len() > 3 {
        return Err(bad());
    }
    let fields = clock_date(parts[0])?;
    let mut dst = None;
    let mut zone = None;
    for p in &parts[1..] {
        let m = match p.trim().to_ascii_lowercase().as_str() {
            "std" => Some(DstMode::Std),
            "dst" => Some(DstMode::Dst),
            "stdonly" => Some(DstMode::StdOnly),
            "dstonly" => Some(DstMode::DstOnly),
            _ => None,
        };
        match m {
            Some(m) if dst.is_none() && zone.is_none() => dst = Some(m),
            Some(_) => return Err(bad()),
            None if zone.is_none() => zone = Some(zone_text(p)?),
            None => return Err(bad()),
        }
    }
    Ok(ClockSetting { fields, dst, zone })
}

fn running_clock(v: &str) -> Result<Clock> {
    let mut parts: Vec<&str> = v.split(',').collect();
    // `now,std,Zone` and `zone,dst,Zone`: the preference does not change a running clock.
    if parts.len() == 3
        && matches!(
            parts[0].trim().to_ascii_lowercase().as_str(),
            "now" | "zone"
        )
        && matches!(parts[1].trim().to_ascii_lowercase().as_str(), "std" | "dst")
    {
        parts.remove(1);
    }
    if parts.len() == 2 && parts[0].trim().eq_ignore_ascii_case("now") {
        return Ok(Clock::RunningNow(zone_text(parts[1])?));
    }
    if parts.len() == 2 && clock_date(parts[0]).is_err() && !parts[0].trim().is_empty() {
        return Ok(Clock::RunningZones(
            zone_text(parts[0])?,
            zone_text(parts[1])?,
        ));
    }
    Ok(Clock::Running(clock_setting(v)?))
}

impl Default for Context {
    fn default() -> Self {
        Context::new()
    }
}

impl Context {
    /// A context with the defaults of section 1.5.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#context-new` (definition).
    /// - Sources: none needed; see the method section.
    pub fn new() -> Context {
        Context {
            language: "English".to_string(),
            encoding: None,
            us_order: true,
            month_year_order: None,
            short_year: ShortYearRule::Window(89),
            omitted_time: OmittedTime::Midnight,
            period_separator: false,
            first_weekday: 1,
            week_one: WeekOneRule::Jan(4),
            business_week: (1, 5),
            business_day: (
                TimeOfDay {
                    hour: 8,
                    minute: 0,
                    second: 0,
                },
                TimeOfDay {
                    hour: 17,
                    minute: 0,
                    second: 0,
                },
            ),
            all_hours: false,
            nearest_later: true,
            holidays: Vec::new(),
            events: Vec::new(),
            repeat_range: RepeatRange::None,
            search_limit: 100,
            serialized: SerializedForm::Compact,
            posix: false,
            clock: Clock::System,
            zone: None,
        }
    }

    /// The fixed context of section 1.4: English, `Etc/UTC`, fixed clock
    /// `2040-02-28 10:20:30`, working day from 09:00 to 17:00.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#context-fixed` (definition).
    /// - Sources: none needed; see the method section.
    pub fn fixed() -> Context {
        let mut c = Context::new();
        c.zone = Some("Etc/UTC".to_string());
        c.clock = Clock::Fixed(ClockSetting {
            fields: [2040, 2, 28, 10, 20, 30],
            dst: None,
            zone: None,
        });
        c.business_day.0 = TimeOfDay {
            hour: 9,
            minute: 0,
            second: 0,
        };
        c
    }

    /// Set a setting by name (letter case ignored). On an error nothing changes.
    ///
    /// Errors: [`Error::SetUnknownOption`] for an unknown name, [`Error::SetInvalidArguments`]
    /// for a value that the setting does not permit.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#context-set` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: settings table set by the scenarios; no published source; method section describes the code only
    pub fn set(&mut self, name: &str, value: &str) -> Result<Outcome> {
        let key = name.trim().to_ascii_lowercase();
        let mut next = self.clone();
        let mut outcome = Outcome::Stored;
        match key.as_str() {
            "restoredefaults" => {
                *self = Context::new();
                return Ok(Outcome::Stored);
            }
            "settingsfile" => {
                let p = value.trim();
                if p.is_empty() || p.contains('\0') {
                    return Err(bad());
                }
                return Ok(Outcome::FileRequested(p.to_string()));
            }
            "language" => {
                let v = value.trim();
                if v.is_empty() || v.chars().any(char::is_control) {
                    return Err(bad());
                }
                next.language = v.to_string();
            }
            "encoding" => {
                let v = value.trim();
                if v.is_empty() || v.split(',').count() > 2 || v.chars().any(char::is_control) {
                    return Err(bad());
                }
                next.encoding = Some(v.to_string());
            }
            "numericdateorder" => {
                let v = value.trim();
                if v.is_empty() {
                    return Err(bad());
                }
                next.us_order = v.eq_ignore_ascii_case("us");
            }
            "monthyearorder" => {
                next.month_year_order = match value.trim().to_ascii_lowercase().as_str() {
                    "" => None,
                    "first" => Some(true),
                    "last" => Some(false),
                    _ => return Err(bad()),
                }
            }
            "shortyearrule" => next.short_year = short_year(value)?,
            "omittedtime" => {
                next.omitted_time = match value.trim().to_ascii_lowercase().as_str() {
                    "midnight" => OmittedTime::Midnight,
                    "curr" => OmittedTime::Current,
                    _ => return Err(bad()),
                }
            }
            "periodtimeseparator" => next.period_separator = flag(value)?,
            "firstweekday" => next.first_weekday = weekday(value)?,
            "weekonerule" => next.week_one = week_one(value)?,
            "januaryfirstrule" => {
                next.week_one = if flag(value)? {
                    WeekOneRule::Jan(1)
                } else {
                    WeekOneRule::Jan(4)
                };
                outcome = Outcome::Deprecated;
            }
            "businessweekstart" => next.business_week.0 = weekday(value)?,
            "businessweekend" => next.business_week.1 = weekday(value)?,
            "businessdaystart" => next.business_day.0 = time_of_day(value)?,
            "businessdayend" => next.business_day.1 = time_of_day(value)?,
            "businessdayallhours" => next.all_hours = flag(value)?,
            "nearestpreferslater" => next.nearest_later = flag(value)?,
            "clearholidays" => next.holidays.clear(),
            "clearevents" => next.events.clear(),
            "repeatrange" => {
                next.repeat_range = match value.trim().to_ascii_lowercase().as_str() {
                    "none" => RepeatRange::None,
                    "year" => RepeatRange::Year,
                    "month" => RepeatRange::Month,
                    "week" => RepeatRange::Week,
                    "day" => RepeatRange::Day,
                    "all" => RepeatRange::All,
                    _ => return Err(bad()),
                }
            }
            "repeatsearchlimit" => next.search_limit = digits(value.trim()).ok_or_else(bad)?,
            "serializedform" => {
                next.serialized = match value.trim() {
                    "0" => SerializedForm::Compact,
                    "1" => SerializedForm::Digits,
                    "2" => SerializedForm::Dashed,
                    _ => return Err(bad()),
                }
            }
            "posixdirectives" => next.posix = flag(value)?,
            "fixedclock" => next.clock = Clock::Fixed(clock_setting(value)?),
            "runningclock" => next.clock = running_clock(value)?,
            "tz" => next.zone = Some(zone_text(value)?),
            _ => return Err(Error::SetUnknownOption),
        }
        *self = next;
        Ok(outcome)
    }

    /// Set the clock as it was (used when the settings go back to their defaults).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#context-keep_clock` (definition).
    /// - Sources: none needed; see the method section.
    pub fn keep_clock(&mut self, clock: Clock) {
        self.clock = clock;
    }

    /// Go back to the system clock (no fixed or running clock).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#context-use_system_clock` (definition).
    /// - Sources: none needed; see the method section.
    pub fn use_system_clock(&mut self) {
        self.clock = Clock::System;
    }

    /// Add a holiday (date text and name). Dates are checked by a later task.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#context-add_holiday` (definition).
    /// - Sources: none needed; see the method section.
    pub fn add_holiday(&mut self, date: &str, name: &str) {
        self.holidays.push((date.to_string(), name.to_string()));
    }

    /// Add an event (date text and name).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#context-add_event` (definition).
    /// - Sources: none needed; see the method section.
    pub fn add_event(&mut self, date: &str, name: &str) {
        self.events.push((date.to_string(), name.to_string()));
    }

    /// The holidays, in the order added.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#context-holidays` (definition).
    /// - Sources: none needed; see the method section.
    pub fn holidays(&self) -> &[(String, String)] {
        &self.holidays
    }

    /// The events, in the order added.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#context-events` (definition).
    /// - Sources: none needed; see the method section.
    pub fn events(&self) -> &[(String, String)] {
        &self.events
    }

    /// Read a setting as text, by name (letter case ignored). The name of a setting that
    /// only acts (`RestoreDefaults`, `SettingsFile`, `Clear*`, `JanuaryFirstRule`) answers
    /// [`Error::SetUnknownOption`]. An unset value answers an empty text.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#context-get` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: settings table set by the scenarios; no published source; method section describes the code only
    pub fn get(&self, name: &str) -> Result<String> {
        let key = name.trim().to_ascii_lowercase();
        let t = |t: TimeOfDay| format!("{:02}:{:02}:{:02}", t.hour, t.minute, t.second);
        let b = |v: bool| if v { "1" } else { "0" }.to_string();
        Ok(match key.as_str() {
            "language" => self.language.clone(),
            "encoding" => self.encoding.clone().unwrap_or_default(),
            "numericdateorder" => if self.us_order { "US" } else { "other" }.to_string(),
            "monthyearorder" => match self.month_year_order {
                None => "",
                Some(true) => "first",
                Some(false) => "last",
            }
            .to_string(),
            "shortyearrule" => match self.short_year {
                ShortYearRule::Window(n) => n.to_string(),
                ShortYearRule::PresentCentury => "C".to_string(),
                ShortYearRule::Century(n) => format!("C{n:02}"),
                ShortYearRule::StartYear(n) => format!("C{n:04}"),
            },
            "omittedtime" => match self.omitted_time {
                OmittedTime::Midnight => "midnight",
                OmittedTime::Current => "curr",
            }
            .to_string(),
            "periodtimeseparator" => b(self.period_separator),
            "firstweekday" => self.first_weekday.to_string(),
            "weekonerule" => match self.week_one {
                WeekOneRule::Jan(n) => format!("jan{n}"),
                WeekOneRule::Dow(n) => format!("dow{n}"),
                WeekOneRule::FirstWeekday => "firstweekday".to_string(),
            },
            "businessweekstart" => self.business_week.0.to_string(),
            "businessweekend" => self.business_week.1.to_string(),
            "businessdaystart" => t(self.business_day.0),
            "businessdayend" => t(self.business_day.1),
            "businessdayallhours" => b(self.all_hours),
            "nearestpreferslater" => b(self.nearest_later),
            "repeatrange" => match self.repeat_range {
                RepeatRange::None => "none",
                RepeatRange::Year => "year",
                RepeatRange::Month => "month",
                RepeatRange::Week => "week",
                RepeatRange::Day => "day",
                RepeatRange::All => "all",
            }
            .to_string(),
            "repeatsearchlimit" => self.search_limit.to_string(),
            "serializedform" => match self.serialized {
                SerializedForm::Compact => "0",
                SerializedForm::Digits => "1",
                SerializedForm::Dashed => "2",
            }
            .to_string(),
            "posixdirectives" => b(self.posix),
            "tz" => self.zone.clone().unwrap_or_default(),
            _ => return Err(Error::SetUnknownOption),
        })
    }

    /// The clock of the context.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#context-clock` (definition).
    /// - Sources: none needed; see the method section.
    pub fn clock(&self) -> &Clock {
        &self.clock
    }

    /// The zone of the context, if one is set.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#context-zone` (definition).
    /// - Sources: none needed; see the method section.
    pub fn zone(&self) -> Option<&str> {
        self.zone.as_deref()
    }

    /// The first and the last day of the work week, 1 (Monday) to 7 (Sunday).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#context-business_week` (definition).
    /// - Sources: none needed; see the method section.
    pub fn business_week(&self) -> (u8, u8) {
        self.business_week
    }

    /// The start and the end of the working day.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#context-business_day` (definition).
    /// - Sources: none needed; see the method section.
    pub fn business_day(&self) -> (TimeOfDay, TimeOfDay) {
        self.business_day
    }

    /// Whether every hour of a working day is a working hour.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#context-all_hours` (definition).
    /// - Sources: none needed; see the method section.
    pub fn all_hours(&self) -> bool {
        self.all_hours
    }

    /// Whether the nearest working day looks at the later day first in a tie.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#context-nearest_prefers_later` (definition).
    /// - Sources: none needed; see the method section.
    pub fn nearest_prefers_later(&self) -> bool {
        self.nearest_later
    }

    /// The first weekday, 1 (Monday) to 7 (Sunday).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#context-first_weekday` (definition).
    /// - Sources: none needed; see the method section.
    pub fn first_weekday(&self) -> u8 {
        self.first_weekday
    }

    /// The rule for week one.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#context-week_one_rule` (definition).
    /// - Sources: none needed; see the method section.
    pub fn week_one_rule(&self) -> WeekOneRule {
        self.week_one
    }

    /// `true` when `1/2/2040` reads month first (the setting `NumericDateOrder` is `US`).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#context-us_order` (definition).
    /// - Sources: none needed; see the method section.
    pub fn us_order(&self) -> bool {
        self.us_order
    }

    /// How to read a month with a four-digit number: `None` (not allowed), `Some(true)` first
    /// day of the month, `Some(false)` last moment of the month.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#context-month_year_order` (definition).
    /// - Sources: none needed; see the method section.
    pub fn month_year_order(&self) -> Option<bool> {
        self.month_year_order
    }

    /// The rule for a two-digit year.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/settings.md#context-short_year_rule` (definition).
    /// - Sources: none needed; see the method section.
    pub fn short_year_rule(&self) -> ShortYearRule {
        self.short_year
    }
}

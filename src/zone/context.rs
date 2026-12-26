//! Zone settings and discovery of the local zone.
//!
//! A [`ZoneContext`] is a [`ZoneNames`] service with the settings that fix the clock and the zone
//! (`FixedClock`, `RunningClock`, `TZ`), an environment that is an argument of the service (the
//! process environment is never read), and an ordered list of discovery methods.
//!
//! Decisions where the scenarios are silent:
//! * A clock setting is `date[,flag][,zone]`; flag and zone can come in any order, each at most
//!   once. `date` is `YYYY-MM-DD-HH:MM:SS`, `YYYYMMDDHH:MM:SS`, `now` or `zone`. A setting that
//!   the service cannot use (unknown zone, bad date, skipped local time, a flag condition that
//!   is not met) changes nothing and gives an error.
//! * `now` and `zone` mean the base instant of the service (an argument of
//!   [`ZoneContext::with_now`]). A running clock does not move: the service has no real clock.
//! * A clock setting with a zone selects that zone. Without a zone, a date uses the configured
//!   zone, and `now` or `zone` uses the zone that discovery found last.
//! * Discovery methods are tried in order. A method that finds nothing usable is skipped. An
//!   offset result (seconds or offset text) never selects a zone: discovery ends with `Etc/GMT`,
//!   like a list in which no method finds a zone. A missing command field ends discovery and
//!   keeps the configured zone.
//! * A method list that is incomplete or has an unknown method is stored as refused; a later
//!   discovery then has no result (`None`).
//! * A file that the program has no permission to read is skipped.

use super::names::{Arg, ZoneNames, parse_offset_text};
use super::period::{self, Period};
use crate::error::{Error, Result};
use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The zone that discovery leaves when no method selects a zone.
pub const UNIVERSAL_ZONE: &str = "Etc/GMT";

/// Seconds that a command of a discovery method can run.
const COMMAND_SECONDS: u64 = 10;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Method {
    EnvZone(String),
    EnvOffset(String),
    File(String),
    Command(String),
    CmdField(String, usize),
    GmtOff,
    Tzdata(String, String),
}

#[derive(Clone, Debug)]
enum Methods {
    /// No list was set: discovery keeps the configured zone.
    Unset,
    /// The last list was incomplete or had an unknown method.
    Refused,
    List(Vec<Method>),
}

enum Found {
    Zone(String),
    Offset,
    Nothing,
}

enum Step {
    Skip,
    Select(String),
    Universal,
    Abort,
}

/// A zone service with clock settings, an environment and discovery methods.
#[derive(Clone, Debug)]
pub struct ZoneContext {
    names: ZoneNames,
    env: HashMap<String, String>,
    methods: Methods,
    system_zone: String,
    now: i64,
    instant: i64,
    clock_zone: String,
}

impl Default for ZoneContext {
    fn default() -> Self {
        Self::new()
    }
}

fn is_clock_setting(name: &str) -> bool {
    name.eq_ignore_ascii_case("FixedClock") || name.eq_ignore_ascii_case("RunningClock")
}

/// The wall-clock seconds of `YYYY-MM-DD-HH:MM:SS` or `YYYYMMDDHH:MM:SS`.
fn parse_clock_date(text: &str) -> Option<i64> {
    if !text.is_ascii() {
        return None;
    }
    let mut parts: Vec<&str> = Vec::with_capacity(6);
    match text.len() {
        19 => {
            parts.extend(text[..10].split('-'));
            parts.extend(text[11..].split(':'));
        }
        16 => {
            parts.extend([&text[0..4], &text[4..6], &text[6..8], &text[8..10]]);
            parts.extend(text[11..].split(':'));
        }
        _ => return None,
    }
    if parts.len() != 6 || (text.len() == 19 && text.as_bytes()[10] != b'-') {
        return None;
    }
    let mut fields = Vec::with_capacity(6);
    for p in parts {
        if p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        fields.push(p.parse::<i64>().ok()?);
    }
    period::epoch_from_fields(&fields).ok()
}

fn readable(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if meta.permissions().mode() & 0o444 == 0 {
            return false;
        }
    }
    meta.is_file()
}

fn read_text(path: &str) -> Option<String> {
    let p = Path::new(path);
    if !readable(p) {
        return None;
    }
    fs::read_to_string(p).ok()
}

fn unquote(text: &str) -> &str {
    let t = text.trim();
    for q in ['\'', '"'] {
        if let Some(inner) = t.strip_prefix(q) {
            return inner.strip_suffix(q).unwrap_or(inner).trim();
        }
    }
    t
}

/// The text of a zone setting in a file: an assignment of `TZ`, `ZONE` or `TIMEZONE` decides
/// alone (an empty value gives nothing); otherwise the first line without an assignment.
fn zone_text_of_file(content: &str) -> Option<String> {
    let mut bare: Option<String> = None;
    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            let key = key.trim().to_ascii_lowercase();
            if matches!(key.as_str(), "tz" | "zone" | "timezone") {
                let value = value.trim();
                let quoted = value.starts_with('\'') || value.starts_with('"');
                let text = if quoted {
                    unquote(value.split('#').next().unwrap_or(value)).to_owned()
                } else {
                    let before = value.split('#').next().unwrap_or(value);
                    before.split_whitespace().next().unwrap_or("").to_owned()
                };
                return if text.is_empty() { None } else { Some(text) };
            }
        } else if bare.is_none() {
            bare = Some(line.to_owned());
        }
    }
    bare
}

fn run_command(command: &str, env: &HashMap<String, String>) -> Option<String> {
    let mut child = Command::new("sh")
        .arg("-c")
        .arg(command)
        .envs(env)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut out = child.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = out.read_to_end(&mut bytes);
        bytes
    });
    let deadline = Instant::now() + Duration::from_secs(COMMAND_SECONDS);
    loop {
        match child.try_wait() {
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(5));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
            _ => break,
        }
    }
    let bytes = reader.join().ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// The relative names of the files under `root` with this content, sorted.
fn files_with_content(root: &Path, content: &[u8]) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
    let mut seen = 0usize;
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            seen += 1;
            if seen > 50_000 {
                break;
            }
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.is_dir() {
                stack.push(path);
            } else if meta.is_file()
                && meta.len() == content.len() as u64
                && readable(&path)
                && fs::read(&path).is_ok_and(|b| b == content)
                && let Ok(rel) = path.strip_prefix(root)
            {
                let name: Vec<String> = rel
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect();
                found.push(name.join("/"));
            }
        }
    }
    found.sort();
    found
}

/// The seconds east of UTC of a POSIX `TZ` text such as `XXX-5:45` (the sign is inverted).
fn posix_offset(text: &str) -> Option<i64> {
    let rest = text
        .trim()
        .trim_start_matches(|c: char| c.is_ascii_alphabetic());
    let (sign, digits) = match rest.as_bytes().first()? {
        b'-' => (1, &rest[1..]),
        b'+' => (-1, &rest[1..]),
        _ => (-1, rest),
    };
    let mut total = 0i64;
    for (i, part) in digits.split(':').enumerate().take(3) {
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        total += part.parse::<i64>().ok()? * [3600, 60, 1][i];
    }
    Some(sign * total)
}

impl ZoneContext {
    /// A service whose base instant is `2040-02-28 10:20:30` UTC, in zone `Etc/UTC`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_context.md#zonecontext-new` (definition).
    /// - Sources: none needed; see the method section.
    pub fn new() -> Self {
        let now = period::epoch_from_fields(&[2040, 2, 28, 10, 20, 30]).unwrap_or(0);
        Self::with_now(now)
    }

    /// A service with this base instant (seconds from 1970-01-01 00:00:00 UTC).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_context.md#zonecontext-with_now` (definition).
    /// - Sources: none needed; see the method section.
    pub fn with_now(now: i64) -> Self {
        let names = ZoneNames::new();
        let zone = names.configured_zone().to_owned();
        Self {
            names,
            env: HashMap::new(),
            methods: Methods::Unset,
            system_zone: zone.clone(),
            now,
            instant: now,
            clock_zone: zone,
        }
    }

    /// The zone-name service (aliases, preferences, resolution).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_context.md#zonecontext-names` (definition).
    /// - Sources: none needed; see the method section.
    pub fn names(&self) -> &ZoneNames {
        &self.names
    }

    /// The zone-name service, to change.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_context.md#zonecontext-names_mut` (definition).
    /// - Sources: none needed; see the method section.
    pub fn names_mut(&mut self) -> &mut ZoneNames {
        &mut self.names
    }

    /// Set a variable of the environment that discovery reads.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_context.md#zonecontext-set_environment` (definition).
    /// - Sources: none needed; see the method section.
    pub fn set_environment(&mut self, name: &str, value: &str) {
        self.env.insert(name.to_owned(), value.to_owned());
    }

    /// Apply a date setting: `FixedClock`, `RunningClock` or `TZ` (names ignore letter case).
    ///
    /// A setting that cannot be used changes nothing: an unknown name or zone gives
    /// `Error::ParseUnknownZone`, a date that is not valid or a time that the zone skips gives
    /// `Error::ParseInvalidDate`, and another form gives `Error::ParseUnrecognized`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_context.md#zonecontext-set_date_setting` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: settings of the zone service set by the scenarios; no published source; method section describes the code only
    pub fn set_date_setting(&mut self, name: &str, value: &str) -> Result<()> {
        if name.eq_ignore_ascii_case("TZ") {
            let zone = self.known_zone(value.trim())?;
            self.names.set_configured_zone(&zone);
            self.clock_zone = zone;
            Ok(())
        } else if is_clock_setting(name) {
            self.set_clock(value)
        } else {
            Err(Error::ParseUnrecognized)
        }
    }

    fn known_zone(&self, text: &str) -> Result<String> {
        match self.names.lookup_name(text) {
            Some(z) if z != "Z" => Ok(z),
            _ => Err(Error::ParseUnknownZone),
        }
    }

    fn set_clock(&mut self, value: &str) -> Result<()> {
        let mut parts = value.split(',').map(str::trim);
        let date = parts.next().unwrap_or("");
        let (mut zone, mut flag): (Option<String>, Option<String>) = (None, None);
        for token in parts {
            let lower = token.to_ascii_lowercase();
            if matches!(lower.as_str(), "std" | "dst" | "stdonly" | "dstonly") {
                if flag.replace(lower).is_some() {
                    return Err(Error::ParseUnrecognized);
                }
            } else if zone.replace(self.known_zone(token)?).is_some() {
                return Err(Error::ParseUnrecognized);
            }
        }
        let flag = flag.unwrap_or_default();
        let prefer_dst = flag.starts_with("dst");
        let only = match flag.as_str() {
            "stdonly" => Some(false),
            "dstonly" => Some(true),
            _ => None,
        };
        let keyword = date.eq_ignore_ascii_case("now") || date.eq_ignore_ascii_case("zone");
        let use_zone = zone.clone().unwrap_or_else(|| {
            if keyword {
                self.system_zone.clone()
            } else {
                self.names.configured_zone().to_owned()
            }
        });
        let (instant, found): (i64, Option<Period>) = if keyword {
            (self.now, period::period_at_utc(&use_zone, self.now)?)
        } else {
            let wall = parse_clock_date(date).ok_or(Error::ParseInvalidDate)?;
            let p = period::period_at_wall(&use_zone, wall, prefer_dst)?
                .ok_or(Error::ParseInvalidDate)?;
            (wall - i64::from(p.utoff), Some(p))
        };
        let p = found.ok_or(Error::ParseInvalidDate)?;
        if only.is_some_and(|dst| dst != p.is_dst) {
            return Err(Error::ParseInvalidDate);
        }
        self.instant = instant;
        self.clock_zone = use_zone.clone();
        self.names.set_configured_zone(&use_zone);
        Ok(())
    }

    /// The current instant rendered with a pattern: `%Y %m %d %H %M %S %Z %z %%`; another
    /// directive stays as it is. The local time is in the zone of the clock.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_context.md#zonecontext-read_current_instant` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: directive set by the scenarios; no published source; method section describes the code only
    pub fn read_current_instant(&self, pattern: &str) -> String {
        let Ok(Some(p)) = period::period_at_utc(&self.clock_zone, self.instant) else {
            return String::new();
        };
        let f = period::fields_of(self.instant + i64::from(p.utoff));
        let mut out = String::new();
        let mut chars = pattern.chars();
        while let Some(c) = chars.next() {
            if c != '%' {
                out.push(c);
                continue;
            }
            match chars.next() {
                Some('Y') => out.push_str(&format!("{:04}", f[0])),
                Some('m') => out.push_str(&format!("{:02}", f[1])),
                Some('d') => out.push_str(&format!("{:02}", f[2])),
                Some('H') => out.push_str(&format!("{:02}", f[3])),
                Some('M') => out.push_str(&format!("{:02}", f[4])),
                Some('S') => out.push_str(&format!("{:02}", f[5])),
                Some('Z') => out.push_str(&p.abbreviation),
                Some('z') => out.push_str(&period::offset_compact(p.utoff)),
                Some('%') => out.push('%'),
                Some(other) => {
                    out.push('%');
                    out.push(other);
                }
                None => out.push('%'),
            }
        }
        out
    }

    /// Set the discovery methods. Words: `env zone NAME`, `env offset NAME`, `file PATH`,
    /// `command LINE`, `cmdfield LINE N`, `gmtoff`, `tzdata PATH FOLDER`. An incomplete list or
    /// an unknown word gives `Error::ParseUnrecognized`; the list is then refused and a later
    /// discovery has no result.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_context.md#zonecontext-set_discovery_methods` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: method words set by the scenarios; no published source; method section describes the code only
    pub fn set_discovery_methods(&mut self, words: &[String]) -> Result<()> {
        let mut methods = Vec::new();
        let mut i = 0;
        let mut ok = true;
        while i < words.len() && ok {
            let rest = &words[i + 1..];
            let (method, used) = match words[i].as_str() {
                "env" if rest.len() >= 2 && rest[0] == "zone" => {
                    (Method::EnvZone(rest[1].clone()), 3)
                }
                "env" if rest.len() >= 2 && rest[0] == "offset" => {
                    (Method::EnvOffset(rest[1].clone()), 3)
                }
                "file" if !rest.is_empty() => (Method::File(rest[0].clone()), 2),
                "command" if !rest.is_empty() => (Method::Command(rest[0].clone()), 2),
                "cmdfield" if rest.len() >= 2 => match rest[1].trim().parse::<usize>() {
                    Ok(n) => (Method::CmdField(rest[0].clone(), n), 3),
                    Err(_) => {
                        ok = false;
                        break;
                    }
                },
                "gmtoff" => (Method::GmtOff, 1),
                "tzdata" if rest.len() >= 2 => {
                    (Method::Tzdata(rest[0].clone(), rest[1].clone()), 3)
                }
                _ => {
                    ok = false;
                    break;
                }
            };
            methods.push(method);
            i += used;
        }
        if ok {
            self.methods = Methods::List(methods);
            Ok(())
        } else {
            self.methods = Methods::Refused;
            Err(Error::ParseUnrecognized)
        }
    }

    /// The current zone. Without `rediscover` it is the configured zone. With it, the discovery
    /// methods run again; `None` when the method list was refused.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_context.md#zonecontext-current_zone` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: discovery order set by the scenarios; no published source; method section describes the code only
    pub fn current_zone(&mut self, rediscover: bool) -> Option<String> {
        if !rediscover {
            return Some(self.names.configured_zone().to_owned());
        }
        let methods = match &self.methods {
            Methods::Unset => return Some(self.names.configured_zone().to_owned()),
            Methods::Refused => return None,
            Methods::List(list) => list.clone(),
        };
        let mut chosen = Some(UNIVERSAL_ZONE.to_owned());
        for method in &methods {
            match self.step(method) {
                Step::Skip => {}
                Step::Select(zone) => {
                    chosen = Some(zone);
                    break;
                }
                Step::Universal => break,
                Step::Abort => {
                    chosen = None;
                    break;
                }
            }
        }
        if let Some(zone) = chosen
            && self.names.set_configured_zone(&zone)
        {
            self.system_zone = self.names.configured_zone().to_owned();
        }
        Some(self.names.configured_zone().to_owned())
    }

    /// The zone, or an offset, that a text names.
    fn found_of_text(&self, raw: &str) -> Found {
        let text = unquote(raw.trim().strip_prefix(':').unwrap_or(raw.trim()));
        if text.is_empty() {
            return Found::Nothing;
        }
        if parse_offset_text(text).is_some() {
            return Found::Offset;
        }
        if let Some(zone) = self.names.lookup_name(&text.replace(' ', "_"))
            && zone != "Z"
        {
            return Found::Zone(zone);
        }
        if text.bytes().all(|b| b.is_ascii_alphabetic())
            && let Ok(Some(zone)) = self.names.resolve_first(&[Arg::Text(text.to_owned())])
        {
            return Found::Zone(zone);
        }
        Found::Nothing
    }

    fn step_of(found: Found) -> Step {
        match found {
            Found::Zone(z) => Step::Select(z),
            Found::Offset => Step::Universal,
            Found::Nothing => Step::Skip,
        }
    }

    fn step(&self, method: &Method) -> Step {
        match method {
            Method::EnvZone(name) => match self.env.get(name) {
                Some(v) => Self::step_of(self.found_of_text(v)),
                None => Step::Skip,
            },
            Method::EnvOffset(name) => match self.env.get(name) {
                Some(v) if v.trim().parse::<i64>().is_ok_and(|n| n.abs() <= 86_400) => {
                    Step::Universal
                }
                _ => Step::Skip,
            },
            Method::File(path) => match read_text(path).and_then(|c| zone_text_of_file(&c)) {
                Some(text) => Self::step_of(self.found_of_text(&text)),
                None => Step::Skip,
            },
            Method::Command(line) => {
                let out = run_command(line, &self.env).unwrap_or_default();
                match out.lines().map(str::trim).find(|l| !l.is_empty()) {
                    Some(l) => Self::step_of(self.found_of_text(l)),
                    None => Step::Skip,
                }
            }
            Method::CmdField(line, n) => {
                let out = run_command(line, &self.env).unwrap_or_default();
                match out.split_whitespace().nth(*n) {
                    Some(field) => Self::step_of(self.found_of_text(field)),
                    None => Step::Abort,
                }
            }
            Method::GmtOff => match self.env.get("TZ").and_then(|t| posix_offset(t)) {
                Some(_) => Step::Universal,
                None => Step::Skip,
            },
            Method::Tzdata(path, folder) => self.tzdata(path, folder),
        }
    }

    fn zone_of_relative(&self, rel: &Path) -> Option<String> {
        let parts: Vec<String> = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect();
        self.names
            .lookup_name(&parts.join("/"))
            .filter(|z| z != "Z")
    }

    fn tzdata(&self, path: &str, folder: &str) -> Step {
        let p = Path::new(path);
        let (Ok(meta), Ok(root)) = (fs::symlink_metadata(p), fs::canonicalize(folder)) else {
            return Step::Skip;
        };
        let zone = if meta.file_type().is_symlink() {
            fs::canonicalize(p)
                .ok()
                .and_then(|real| self.zone_of_relative(real.strip_prefix(&root).ok()?))
        } else if readable(p) {
            fs::read(p).ok().and_then(|bytes| {
                files_with_content(&root, &bytes)
                    .iter()
                    .find_map(|n| self.zone_of_relative(Path::new(n)))
            })
        } else {
            None
        };
        zone.map_or(Step::Skip, Step::Select)
    }
}

//! Zone names: names, links, aliases, abbreviations and offsets that lead to a zone, and the
//! preference lists.
//!
//! A [`ZoneNames`] value is one service. It owns its aliases and preferences; nothing is global.
//! Letter case never matters. A name is first a user alias, then a zone or link name of the IANA
//! data; the text `Z` is the ISO 8601 designator of UTC and names itself.
//!
//! Decisions where the scenarios are silent:
//! * An abbreviation is a text of ASCII letters that some zone has used. `LMT` is not an
//!   abbreviation.
//! * An offset text has a sign and is `HH`, `HH:MM`, `HHMM`, `HH:MM:SS` or `HHMMSS`; hours up to
//!   23. A list of three numbers is the same offset; all non-zero numbers need the same sign.
//! * Without a preference, the zones of an abbreviation or an offset come in this order: the
//!   zones that still use the type today, then the zones of [`WELL_KNOWN`], then the zones with more periods of that kind, then by name.
//!   An offset without a kind lists standard time before daylight time; with a civil date,
//!   daylight time comes first.
//! * An alias in a request decides alone: the other criteria are not checked.

use super::data::{self, ZoneData};
use super::period::{self, Period};
use std::collections::HashMap;

/// Zones that come first when an abbreviation or an offset selects several zones. This is a
/// ranking of well-known zones, not a table of answers.
pub const WELL_KNOWN: &[&str] = &[
    "America/New_York",
    "America/Puerto_Rico",
    "America/Chicago",
    "Europe/Brussels",
    "Europe/Lisbon",
    "Europe/London",
    "Australia/Melbourne",
    "Asia/Colombo",
    "Asia/Kolkata",
    "Asia/Almaty",
    "Asia/Taipei",
    "Pacific/Kiritimati",
];

/// The zone that a request without a name uses.
pub const DEFAULT_ZONE: &str = "Etc/UTC";

/// The kind of time of a preference or a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Standard and daylight time.
    Any,
    /// Standard time only.
    Std,
    /// Daylight time only.
    Dst,
}

impl Kind {
    fn allows(self, is_dst: bool) -> bool {
        match self {
            Kind::Any => true,
            Kind::Std => !is_dst,
            Kind::Dst => is_dst,
        }
    }
}

/// One typed argument of a request.
#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    /// A text.
    Text(String),
    /// A list of whole numbers: an offset (3) or a civil date (6).
    Numbers(Vec<i64>),
    /// No value.
    Null,
    /// Any other value.
    Other,
}

/// The item of a rejection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    /// No item.
    None,
    /// The text of the argument.
    Text(String),
    /// The argument was no text.
    Null,
}

/// The answer to a request to set a preference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetOutcome {
    /// Done.
    Accepted,
    /// A reset is done.
    ResetAccepted,
    /// Not done: code, reason and item.
    Rejected {
        /// The numeric code.
        code: i64,
        /// The reason text.
        reason: &'static str,
        /// The item that caused it.
        item: Item,
    },
}

/// The answer to a resolution request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolution {
    /// The request is understood; the zones in order (maybe none).
    Zones(Vec<String>),
    /// The request is not accepted.
    Unrecognized,
}

/// The offset of a text such as `+05:45`, `-0330` or `+00:00:01`, in seconds. `None` when the text
/// has another form or is out of range.
///
/// # References
///
/// - Method: `docs/methods/zone_names.md#parse_offset_text` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: offset text forms set by the scenarios; no published source
pub fn parse_offset_text(text: &str) -> Option<i32> {
    let b = text.as_bytes();
    let sign = match b.first()? {
        b'+' => 1,
        b'-' => -1,
        _ => return None,
    };
    let rest = &text[1..];
    let digits: Vec<&str> = if rest.contains(':') {
        rest.split(':').collect()
    } else if rest.len() == 2 || rest.len() == 4 || rest.len() == 6 {
        (0..rest.len())
            .step_by(2)
            .map(|i| &rest[i..i + 2])
            .collect()
    } else {
        return None;
    };
    if digits.is_empty() || digits.len() > 3 {
        return None;
    }
    let mut parts = [0i32; 3];
    for (i, d) in digits.iter().enumerate() {
        if d.len() != 2 || !d.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        parts[i] = d.parse().ok()?;
    }
    if parts[0] > 23 || parts[1] > 59 || parts[2] > 59 {
        return None;
    }
    Some(sign * (parts[0] * 3600 + parts[1] * 60 + parts[2]))
}

/// The offset of a list of three numbers (hours, minutes, seconds), in seconds.
///
/// # References
///
/// - Method: `docs/methods/zone_names.md#offset_of_numbers` (definition).
/// - Sources: none needed; see the method section.
pub fn offset_of_numbers(n: &[i64]) -> Option<i32> {
    let [h, m, s] = *n else { return None };
    let all = [h, m, s];
    if all.iter().any(|&x| x > 0) && all.iter().any(|&x| x < 0) {
        return None;
    }
    if h.abs() > 23 || m.abs() > 59 || s.abs() > 59 {
        return None;
    }
    i32::try_from(h * 3600 + m * 60 + s).ok()
}

fn kind_word(text: &str) -> Option<Kind> {
    match text.to_ascii_lowercase().as_str() {
        "std" | "dst" => Some(Kind::Any),
        "stdonly" => Some(Kind::Std),
        "dstonly" => Some(Kind::Dst),
        _ => None,
    }
}

fn is_reset(arg: Option<&Arg>) -> bool {
    matches!(arg, Some(Arg::Text(t)) if t.eq_ignore_ascii_case("reset"))
}

/// The types in force over time: the first type and then the type of each change.
fn type_sequence(z: &ZoneData) -> impl Iterator<Item = &super::data::ZoneType> {
    std::iter::once(0)
        .chain(z.changes.iter().map(|&(_, i)| i))
        .map(move |i| &z.types[i])
}

enum Class {
    Name(String, bool),
    Abbr(String),
    Offset(i32),
    Flag(Kind),
    Date(i64),
}

/// A zone-name service: the zone data, the aliases and the preferences.
#[derive(Clone, Debug)]
pub struct ZoneNames {
    zones: Vec<ZoneData>,
    z_zone: ZoneData,
    by_lower: HashMap<String, String>,
    aliases: HashMap<String, String>,
    abbreviations: HashMap<String, String>,
    abbr_prefs: HashMap<String, Vec<String>>,
    offset_prefs: HashMap<(i32, Kind), Vec<String>>,
    configured: String,
}

impl Default for ZoneNames {
    fn default() -> Self {
        Self::new()
    }
}

impl ZoneNames {
    /// A fresh service with the zone data and no aliases and preferences.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_names.md#zonenames-new` (definition).
    /// - Sources: none needed; see the method section.
    pub fn new() -> Self {
        let zones = data::all_zones();
        let mut by_lower = HashMap::new();
        for z in &zones {
            by_lower.insert(z.name.to_ascii_lowercase(), z.name.clone());
        }
        for name in data::names() {
            if let Ok(z) = data::load_zone(name) {
                by_lower.entry(name.to_ascii_lowercase()).or_insert(z.name);
            }
        }
        by_lower.insert("z".to_owned(), "Z".to_owned());
        let mut abbreviations = HashMap::new();
        for z in &zones {
            for t in &z.types {
                if t.abbr != "LMT"
                    && !t.abbr.is_empty()
                    && t.abbr.bytes().all(|b| b.is_ascii_alphabetic())
                {
                    abbreviations.insert(t.abbr.to_ascii_lowercase(), t.abbr.clone());
                }
            }
        }
        let z_zone = ZoneData {
            name: "Z".to_owned(),
            types: vec![super::data::ZoneType {
                utoff: 0,
                is_dst: false,
                abbr: "Z".to_owned(),
            }],
            changes: Vec::new(),
            footer: None,
        };
        Self {
            zones,
            z_zone,
            by_lower,
            aliases: HashMap::new(),
            abbreviations,
            abbr_prefs: HashMap::new(),
            offset_prefs: HashMap::new(),
            configured: DEFAULT_ZONE.to_owned(),
        }
    }

    /// The zone that a request without a name selects.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_names.md#zonenames-configured_zone` (definition).
    /// - Sources: none needed; see the method section.
    pub fn configured_zone(&self) -> &str {
        &self.configured
    }

    /// Select the zone that a request without a name uses. The name is looked up like any zone
    /// name (alias, zone or link). Returns false, and changes nothing, for an unknown name.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_names.md#zonenames-set_configured_zone` (definition).
    /// - Sources: none needed; see the method section.
    pub fn set_configured_zone(&mut self, name: &str) -> bool {
        match self.lookup_name(name) {
            Some(zone) if zone != "Z" => {
                self.configured = zone;
                true
            }
            _ => false,
        }
    }

    fn zone(&self, name: &str) -> Option<&ZoneData> {
        if name == "Z" {
            return Some(&self.z_zone);
        }
        self.zones.iter().find(|z| z.name == name)
    }

    /// True when a preference list exists for the offset (any kind).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_names.md#zonenames-has_offset_preference` (definition).
    /// - Sources: none needed; see the method section.
    #[must_use]
    pub fn has_offset_preference(&self, offset: i32) -> bool {
        self.offset_prefs.keys().any(|&(o, _)| o == offset)
    }

    /// The zone of a name: first an alias, then a zone or link name. `None` when unknown.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_names.md#zonenames-lookup_name` (definition).
    /// - Sources: none needed; see the method section.
    pub fn lookup_name(&self, text: &str) -> Option<String> {
        let lower = text.to_ascii_lowercase();
        self.aliases
            .get(&lower)
            .or_else(|| self.by_lower.get(&lower))
            .cloned()
    }

    fn canonical_zone(&self, text: &str) -> Option<&ZoneData> {
        self.zones
            .iter()
            .find(|z| z.name.eq_ignore_ascii_case(text))
    }

    /// Define, replace or remove an alias. The arguments are the alias and the zone; the zone
    /// `reset` removes the alias and the alias `reset` removes all aliases. Returns true when
    /// the request is accepted; a rejected request changes nothing.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_names.md#zonenames-define_alias` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: alias rules set by the scenarios; no published source; method section describes the code only
    pub fn define_alias(&mut self, args: &[Arg]) -> bool {
        let Some(Arg::Text(name)) = args.first() else {
            return false;
        };
        let key = name.to_ascii_lowercase();
        if key == "reset" {
            self.aliases.clear();
            return true;
        }
        if is_reset(args.get(1)) {
            self.aliases.remove(&key);
            return true;
        }
        let Some(Arg::Text(target)) = args.get(1) else {
            return false;
        };
        match self.lookup_name(target) {
            Some(zone) => {
                self.aliases.insert(key, zone);
                true
            }
            None => false,
        }
    }

    fn reject(code: i64, reason: &'static str, item: Item) -> SetOutcome {
        SetOutcome::Rejected { code, reason, item }
    }

    /// Set the zones that an abbreviation selects, in order. `reset` as the abbreviation clears
    /// all of them; `reset` as the first zone clears the one abbreviation.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_names.md#zonenames-set_abbreviation_preference` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: preference rules set by the scenarios; no published source; method section describes the code only
    pub fn set_abbreviation_preference(&mut self, args: &[Arg]) -> SetOutcome {
        let unknown = || Self::reject(1, "unknown abbreviation", Item::None);
        let Some(Arg::Text(abbr)) = args.first() else {
            return unknown();
        };
        if abbr.eq_ignore_ascii_case("reset") {
            self.abbr_prefs.clear();
            return SetOutcome::ResetAccepted;
        }
        let Some(real) = self.abbreviations.get(&abbr.to_ascii_lowercase()).cloned() else {
            return unknown();
        };
        if is_reset(args.get(1)) {
            self.abbr_prefs.remove(&real.to_ascii_lowercase());
            return SetOutcome::ResetAccepted;
        }
        let mut list: Vec<String> = Vec::new();
        for arg in &args[1..] {
            let (text, item) = match arg {
                Arg::Text(t) => (Some(t), Item::Text(t.clone())),
                _ => (None, Item::Null),
            };
            let Some(zone) = text.and_then(|t| self.lookup_name(t)) else {
                return Self::reject(2, "unknown zone", item);
            };
            let used = self
                .zone(&zone)
                .is_some_and(|z| type_sequence(z).any(|t| t.abbr == real));
            if !used {
                return Self::reject(3, "zone has not used abbreviation", item);
            }
            if !list.contains(&zone) {
                list.push(zone);
            }
        }
        self.abbr_prefs.insert(real.to_ascii_lowercase(), list);
        SetOutcome::Accepted
    }

    /// Set the zones that an offset selects, in order. The arguments are the offset, an optional
    /// kind word (`std`, `dst`, `stdonly`, `dstonly`) and the zones. `reset` as the offset clears
    /// all preferences; `reset` after the offset clears the preferences of that offset.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_names.md#zonenames-set_offset_preference` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: preference rules set by the scenarios; no published source; method section describes the code only
    pub fn set_offset_preference(&mut self, args: &[Arg]) -> SetOutcome {
        let invalid = || Self::reject(9, "invalid offset", Item::None);
        if is_reset(args.first()) {
            self.offset_prefs.clear();
            return SetOutcome::ResetAccepted;
        }
        let offset = match args.first() {
            Some(Arg::Text(t)) => parse_offset_text(t),
            Some(Arg::Numbers(n)) => offset_of_numbers(n),
            _ => None,
        };
        let Some(offset) = offset else {
            return invalid();
        };
        if is_reset(args.get(1)) {
            self.offset_prefs.retain(|&(o, _), _| o != offset);
            return SetOutcome::ResetAccepted;
        }
        let (kind, only, rest) = match args.get(1) {
            Some(Arg::Text(t)) if kind_word(t).is_some() => {
                let k = kind_word(t).unwrap_or(Kind::Any);
                (k, k, &args[2..])
            }
            _ => (Kind::Any, Kind::Any, args.get(1..).unwrap_or(&[])),
        };
        let used_by = |z: &ZoneData, k: Kind| {
            type_sequence(z).any(|t| t.utoff == offset && k.allows(t.is_dst))
        };
        if !self.zones.iter().any(|z| used_by(z, Kind::Any)) {
            return Self::reject(1, "offset used by no zone", Item::None);
        }
        if !self.zones.iter().any(|z| used_by(z, only)) {
            return Self::reject(2, "offset has no zone of that kind", Item::None);
        }
        let mut list: Vec<String> = Vec::new();
        for arg in rest {
            let (text, item) = match arg {
                Arg::Text(t) => (Some(t), Item::Text(t.clone())),
                _ => (None, Item::Null),
            };
            let Some(zone) = text.and_then(|t| self.canonical_zone(t)) else {
                return Self::reject(3, "unknown zone", item);
            };
            if !used_by(zone, Kind::Any) {
                return Self::reject(4, "zone has not used offset", item);
            }
            if !used_by(zone, only) {
                return Self::reject(5, "zone has not used offset with that kind", item);
            }
            if !list.contains(&zone.name) {
                list.push(zone.name.clone());
            }
        }
        self.offset_prefs.insert((offset, kind), list);
        SetOutcome::Accepted
    }

    fn classify(&self, arg: &Arg) -> Option<Class> {
        match arg {
            Arg::Text(t) => {
                let lower = t.to_ascii_lowercase();
                if let Some(zone) = self.aliases.get(&lower) {
                    return Some(Class::Name(zone.clone(), true));
                }
                if let Some(k) = kind_word(t) {
                    return Some(Class::Flag(k));
                }
                if let Some(o) = parse_offset_text(t) {
                    return Some(Class::Offset(o));
                }
                if let Some(zone) = self.by_lower.get(&lower) {
                    return Some(Class::Name(zone.clone(), false));
                }
                self.abbreviations
                    .get(&lower)
                    .map(|a| Class::Abbr(a.clone()))
            }
            Arg::Numbers(n) if n.len() == 3 => offset_of_numbers(n).map(Class::Offset),
            Arg::Numbers(n) => period::epoch_from_fields(n).ok().map(Class::Date),
            _ => None,
        }
    }

    /// The zones that match the criteria, in order. The criteria are in any order: a name, an
    /// abbreviation, an offset, a kind word and a civil date (six numbers); each of them at most
    /// once, except abbreviations. No criteria select the configured zone.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_names.md#zonenames-resolve_all` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: resolution rules set by the scenarios; no published source; method section describes the code only
    pub fn resolve_all(&self, args: &[Arg]) -> Resolution {
        let mut name: Option<(String, bool)> = None;
        let mut abbrs: Vec<String> = Vec::new();
        let (mut offset, mut flag, mut date) = (None, None, None);
        // `std` or `dst` is a preference for the order, not a condition.
        let mut dst_first: Option<bool> = None;
        for arg in args {
            if let Arg::Text(t) = arg {
                if t.eq_ignore_ascii_case("dst") {
                    dst_first = Some(true);
                } else if t.eq_ignore_ascii_case("std") {
                    dst_first = Some(false);
                }
            }
            let ok = match self.classify(arg) {
                Some(Class::Name(z, alias)) => name.replace((z, alias)).is_none(),
                Some(Class::Abbr(a)) => {
                    abbrs.push(a);
                    true
                }
                Some(Class::Offset(o)) => offset.replace(o).is_none(),
                Some(Class::Flag(k)) => flag.replace(k).is_none(),
                Some(Class::Date(d)) => date.replace(d).is_none(),
                None => false,
            };
            if !ok {
                return Resolution::Unrecognized;
            }
        }
        if abbrs.len() > 1 {
            return Resolution::Unrecognized;
        }
        if let Some(o) = offset {
            // An offset that no zone has used is not a request.
            if !self
                .zones
                .iter()
                .any(|z| type_sequence(z).any(|t| t.utoff == o))
            {
                return Resolution::Unrecognized;
            }
        }
        if let Some((zone, true)) = name {
            return Resolution::Zones(vec![zone]);
        }
        let kind = flag.unwrap_or(Kind::Any);
        let candidates: Vec<String> = if let Some((zone, _)) = &name {
            vec![zone.clone()]
        } else if let Some(first) = abbrs.first() {
            self.abbreviation_candidates(first, kind)
        } else if let Some(o) = offset {
            self.offset_candidates(o, kind, dst_first.unwrap_or(date.is_some()))
        } else {
            vec![self.configured.clone()]
        };
        let found = candidates
            .into_iter()
            .filter(|z| {
                self.zone(z)
                    .is_some_and(|d| self.zone_matches(d, &abbrs, offset, kind, date))
            })
            .collect();
        Resolution::Zones(found)
    }

    /// Whether a zone other than a link of that name shows `abbr` in some period.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_names.md#zonenames-uses_abbreviation` (definition).
    /// - Sources: none needed; see the method section.
    pub fn uses_abbreviation(&self, abbr: &str) -> bool {
        self.zones
            .iter()
            .any(|z| !z.name.eq_ignore_ascii_case(abbr) && type_sequence(z).any(|t| t.abbr == abbr))
    }

    /// Whether a zone that shows `abbr` in some period also has a period with the offset
    /// `offset` (in seconds), in standard or daylight time.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_names.md#zonenames-abbreviation_fits_offset` (definition).
    /// - Sources: none needed; see the method section.
    pub fn abbreviation_fits_offset(&self, abbr: &str, offset: i64) -> bool {
        self.zones.iter().any(|z| {
            !z.name.eq_ignore_ascii_case(abbr)
                && type_sequence(z).any(|t| t.abbr == abbr)
                && type_sequence(z).any(|t| i64::from(t.utoff) == offset)
        })
    }

    /// The zones that show `abbr` at the instant `utc`, in the default order. A zone that is
    /// only a backward link under the name of the abbreviation (`CET`) is not listed.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_names.md#zonenames-zones_showing` (definition).
    /// - Sources: none needed; see the method section.
    pub fn zones_showing(&self, abbr: &str, utc: i64) -> Vec<String> {
        let order = self.ranked(&|_, _, _| true);
        order
            .into_iter()
            .filter(|n| !n.eq_ignore_ascii_case(abbr))
            .filter(|n| {
                period::period_at_utc(n, utc)
                    .ok()
                    .flatten()
                    .is_some_and(|p| p.abbreviation == abbr)
            })
            .collect()
    }

    /// The first zone that matches, or `None` when no zone matches. An unaccepted request is
    /// `Error::ParseUnrecognized`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_names.md#zonenames-resolve_first` (definition).
    /// - Sources: none needed; see the method section.
    pub fn resolve_first(&self, args: &[Arg]) -> crate::Result<Option<String>> {
        match self.resolve_all(args) {
            Resolution::Zones(mut z) => Ok(if z.is_empty() {
                None
            } else {
                Some(z.remove(0))
            }),
            Resolution::Unrecognized => Err(crate::Error::ParseUnrecognized),
        }
    }

    fn zone_matches(
        &self,
        zone: &ZoneData,
        abbrs: &[String],
        offset: Option<i32>,
        kind: Kind,
        date: Option<i64>,
    ) -> bool {
        let fits = |utoff: i32, is_dst: bool, abbr: &str| {
            abbrs.iter().all(|a| a == abbr)
                && offset.is_none_or(|o| o == utoff)
                && kind.allows(is_dst)
        };
        if let Some(wall) = date {
            let periods: Vec<Period> = period::periods_at_wall_in(zone, wall);
            periods
                .iter()
                .any(|p| fits(p.utoff, p.is_dst, &p.abbreviation))
        } else if abbrs.is_empty() && offset.is_none() {
            true
        } else {
            type_sequence(zone).any(|t| fits(t.utoff, t.is_dst, &t.abbr))
        }
    }

    /// Zones in the default order for a selector over the periods of every zone.
    fn ranked(&self, select: &dyn Fn(i32, bool, &str) -> bool) -> Vec<String> {
        let mut list: Vec<(usize, usize, usize, &str)> = Vec::new();
        for z in &self.zones {
            let count = type_sequence(z)
                .filter(|t| select(t.utoff, t.is_dst, &t.abbr))
                .count();
            if count > 0 {
                let well_known = WELL_KNOWN
                    .iter()
                    .position(|w| *w == z.name)
                    .unwrap_or(WELL_KNOWN.len());
                // A zone that still uses the type today comes before a zone that only did.
                let seq: Vec<_> = type_sequence(z).collect();
                // A footer with rules means the zone still changes between two types.
                let live = z.footer.as_deref().is_some_and(|f| f.contains(','));
                let today = seq
                    .iter()
                    .rev()
                    .take(if live { 2 } else { 1 })
                    .any(|t| select(t.utoff, t.is_dst, &t.abbr));
                list.push((usize::from(!today), well_known, usize::MAX - count, &z.name));
            }
        }
        list.sort();
        list.into_iter().map(|(_, _, _, n)| n.to_owned()).collect()
    }

    fn abbreviation_candidates(&self, abbr: &str, kind: Kind) -> Vec<String> {
        match self.abbr_prefs.get(&abbr.to_ascii_lowercase()) {
            Some(list) => list.clone(),
            None => self.ranked(&|_, d, a| a == abbr && kind.allows(d)),
        }
    }

    fn offset_list(&self, offset: i32, kind: Kind) -> Vec<String> {
        if let Some(list) = self.offset_prefs.get(&(offset, kind)) {
            return list.clone();
        }
        if let Some(list) = self.offset_prefs.get(&(offset, Kind::Any)) {
            return list.clone();
        }
        self.ranked(&|o, d, _| o == offset && kind.allows(d))
    }

    fn offset_candidates(&self, offset: i32, kind: Kind, with_date: bool) -> Vec<String> {
        if kind != Kind::Any || self.offset_prefs.contains_key(&(offset, Kind::Any)) {
            return self.offset_list(offset, kind);
        }
        let std = self.offset_list(offset, Kind::Std);
        let dst = self.offset_list(offset, Kind::Dst);
        let (first, second) = if with_date { (dst, std) } else { (std, dst) };
        let mut list = first;
        for z in second {
            if !list.contains(&z) {
                list.push(z);
            }
        }
        list
    }
}

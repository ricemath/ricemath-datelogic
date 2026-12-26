//! Reader for the generated zone data (`src/zone/generated/zones.txt`).
//!
//! The file comes from the IANA release in `data/tzdb-2026c/` through `tools/gen_zone_data.py`.
//! Nobody edits it by hand. The reader finds one record by its name and decodes only that record,
//! so a new process that needs one zone does not decode the other zones.

use crate::error::{Error, Result};

const DATA: &str = include_str!("generated/zones.txt");
/// The longest chain of links that the reader follows.
const MAX_LINK_DEPTH: usize = 4;

/// One local time type: the offset, the daylight saving flag and the abbreviation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZoneType {
    /// Seconds east of UTC.
    pub utoff: i32,
    /// True when the type is a daylight saving type (the saving can be negative).
    pub is_dst: bool,
    /// The abbreviation, for example `EST` or `+0530`.
    pub abbr: String,
}

/// The data of one zone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZoneData {
    /// The canonical name of the zone (the target when the request was a link).
    pub name: String,
    /// The local time types. The first one is in force before the first change.
    pub types: Vec<ZoneType>,
    /// The explicit changes: UTC second and index in `types`, in rising order of time.
    pub changes: Vec<(i64, usize)>,
    /// The POSIX TZ text for the time after the last explicit change, if the data has one.
    pub footer: Option<String>,
}

/// The IANA release of the data, for example `2026c`.
///
/// # References
///
/// - Method: `docs/methods/zone_data.md#release` (definition).
/// - Sources: none needed; see the method section.
pub fn release() -> &'static str {
    field_of("V\t").unwrap_or("")
}

/// The SHA-256 of the source files of the release, as the generator recorded it.
///
/// # References
///
/// - Method: `docs/methods/zone_data.md#source_checksum` (definition).
/// - Sources: none needed; see the method section.
pub fn source_checksum() -> &'static str {
    field_of("S\t").unwrap_or("")
}

fn field_of(prefix: &str) -> Option<&'static str> {
    DATA.lines().find_map(|l| l.strip_prefix(prefix))
}

/// The target of a link name, or `None` when the name is not a link.
///
/// # References
///
/// - Method: `docs/methods/zone_data.md#link_target` (definition).
/// - Sources: none needed; see the method section.
pub fn link_target(name: &str) -> Option<&'static str> {
    if !plain_name(name) {
        return None;
    }
    DATA.lines().find_map(|l| {
        let rest = l.strip_prefix("L\t")?;
        let (alias, target) = rest.split_once('\t')?;
        (alias == name).then_some(target)
    })
}

/// All zone names and link names in the data, in order of the file.
///
/// # References
///
/// - Method: `docs/methods/zone_data.md#names` (definition).
/// - Sources: none needed; see the method section.
pub fn names() -> impl Iterator<Item = &'static str> {
    DATA.lines().filter_map(|l| {
        let rest = l.strip_prefix("Z\t").or_else(|| l.strip_prefix("L\t"))?;
        rest.split('\t').next()
    })
}

fn plain_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'_' | b'+' | b'-'))
}

/// Load a zone or a link by name. The name is case sensitive.
///
/// A name that is not in the data, empty, too long or with other characters than letters, digits
/// and `/ _ + -` gives `Error::ParseUnknownZone`. Damaged data gives the same error.
///
/// # References
///
/// - Method: `docs/methods/zone_data.md#load_zone` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: data comes from the IANA tz database through the generator; the database documentation was not read for this entry
pub fn load_zone(name: &str) -> Result<ZoneData> {
    load_zone_shared(name).map(|data| (*data).clone())
}

thread_local! {
    static ZONE_CACHE: std::cell::RefCell<std::collections::HashMap<String, std::rc::Rc<ZoneData>>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

/// The data of a zone, read one time for each thread and shared after that.
///
/// # Errors
/// The errors of [`load_zone`].
///
/// # References
///
/// - Method: `docs/methods/zone_data.md#load_zone_shared` (definition).
/// - Sources: none needed; see the method section.
pub(crate) fn load_zone_shared(name: &str) -> Result<std::rc::Rc<ZoneData>> {
    if let Some(found) = ZONE_CACHE.with(|c| c.borrow().get(name).cloned()) {
        return Ok(found);
    }
    let data = std::rc::Rc::new(load_zone_uncached(name)?);
    ZONE_CACHE.with(|c| c.borrow_mut().insert(name.to_string(), data.clone()));
    Ok(data)
}

fn load_zone_uncached(name: &str) -> Result<ZoneData> {
    if !plain_name(name) {
        return Err(Error::ParseUnknownZone);
    }
    let mut current = name;
    for _ in 0..=MAX_LINK_DEPTH {
        if let Some(rec) = DATA.lines().find(|l| {
            l.strip_prefix("Z\t")
                .is_some_and(|r| r.split('\t').next() == Some(current))
        }) {
            return decode(rec).ok_or(Error::ParseUnknownZone);
        }
        current = link_target(current).ok_or(Error::ParseUnknownZone)?;
    }
    Err(Error::ParseUnknownZone)
}

fn decode(record: &str) -> Option<ZoneData> {
    let mut f = record.split('\t');
    f.next()?;
    let name = f.next()?.to_string();
    let footer = match f.next()? {
        "-" => None,
        text => Some(text.to_string()),
    };
    let mut types = Vec::new();
    for t in f.next()?.split(';') {
        let mut p = t.splitn(3, ',');
        let utoff = p.next()?.parse().ok()?;
        let is_dst = match p.next()? {
            "0" => false,
            "1" => true,
            _ => return None,
        };
        types.push(ZoneType {
            utoff,
            is_dst,
            abbr: p.next()?.to_string(),
        });
    }
    let mut changes = Vec::new();
    let list = f.next()?;
    if !list.is_empty() {
        for c in list.split(';') {
            let (at, idx) = c.split_once(',')?;
            let idx: usize = idx.parse().ok()?;
            if idx >= types.len() {
                return None;
            }
            changes.push((at.parse().ok()?, idx));
        }
    }
    if types.is_empty() || f.next().is_some() {
        return None;
    }
    Some(ZoneData {
        name,
        types,
        changes,
        footer,
    })
}

impl ZoneData {
    /// The local time type in force at a UTC second. For a time after the last explicit change
    /// the last type is returned; the footer rule is for a later task.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/zone_data.md#zonedata-type_at` (definition).
    /// - Sources: none needed; see the method section.
    pub fn type_at(&self, utc: i64) -> &ZoneType {
        let n = self.changes.partition_point(|&(t, _)| t <= utc);
        let idx = if n == 0 { 0 } else { self.changes[n - 1].1 };
        &self.types[idx]
    }
}

/// All canonical zones of the data (not the links), in order of the file. A damaged record is
/// left out.
///
/// # References
///
/// - Method: `docs/methods/zone_data.md#all_zones` (definition).
/// - Sources: none needed; see the method section.
pub fn all_zones() -> Vec<ZoneData> {
    DATA.lines()
        .filter(|l| l.starts_with("Z\t"))
        .filter_map(decode)
        .collect()
}

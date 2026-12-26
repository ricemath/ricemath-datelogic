//! Life cycle of values: construction, copies, services, errors and settings.
//!
//! A value (a date, a duration or a recurrence) keeps its own state and a handle to a
//! configuration. A child or a shortcut value shares the handle of its source, so a setting
//! change through one shows in the other. An independent value, and a value made with new
//! settings, gets a copy. A calendar service and a zone service hold a configuration too; the
//! zone service also offers the zone settings. Where the scenarios are silent the rule is strict:
//! an unknown name, a wrong kind or a wrong form is a typed error.

use crate::calendar;
use crate::config::{Config, FileError, Report, Value as Setting};
use crate::date_set::DateValue;
use crate::error::{Error, Result};
use crate::language::WordTable;
use crate::parse_text::{Options, parse_instant};
use crate::recurrence::{Civil, Env, Field, Recurrence, shown};
use crate::serialized::{BusinessDay, date_text, read_date, read_duration};
use crate::settings::{RepeatRange, SerializedForm};
use crate::week::WeekRules;
use std::cell::RefCell;
use std::rc::Rc;

/// A handle to a configuration that several items can share.
pub type Shared = Rc<RefCell<Config>>;

/// The kind of a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A date.
    Date,
    /// A duration.
    Duration,
    /// A recurrence.
    Recurrence,
}

impl Kind {
    /// The name of the kind.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#kind-name` (definition).
    /// - Sources: none needed; see the method section.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Date => "date",
            Kind::Duration => "duration",
            Kind::Recurrence => "recurrence",
        }
    }

    /// The kind of a name.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#kind-from_name` (definition).
    /// - Sources: none needed; see the method section.
    pub fn from_name(name: &str) -> Option<Kind> {
        match name {
            "date" => Some(Kind::Date),
            "duration" => Some(Kind::Duration),
            "recurrence" => Some(Kind::Recurrence),
            _ => None,
        }
    }
}

/// What an item is: a value of a kind, or a service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    /// A value.
    Value(Kind),
    /// A calendar service.
    CalendarService,
    /// A zone service.
    ZoneService,
}

impl ItemKind {
    /// The kind of a name such as `date` or `zone-service`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#itemkind-from_name` (definition).
    /// - Sources: none needed; see the method section.
    pub fn from_name(name: &str) -> Option<ItemKind> {
        match name {
            "calendar-service" => Some(ItemKind::CalendarService),
            "zone-service" => Some(ItemKind::ZoneService),
            other => Kind::from_name(other).map(ItemKind::Value),
        }
    }
}

/// The way a new item is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Via {
    /// A value of the given kind; with a source it uses the configuration of the source.
    Constructor,
    /// A value of the kind of the source, with the same configuration.
    Child,
    /// A value of the given kind, with the configuration of the source.
    Shortcut,
    /// A value of the kind of the source, with a copy of its configuration.
    Independent,
    /// The service of the source.
    Service,
    /// A service, or a value on a service.
    ServiceConstructor,
}

impl Via {
    /// The way of a name.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#via-from_name` (definition).
    /// - Sources: none needed; see the method section.
    pub fn from_name(name: &str) -> Option<Via> {
        Some(match name {
            "constructor" => Via::Constructor,
            "child" => Via::Child,
            "shortcut" => Via::Shortcut,
            "independent" => Via::Independent,
            "service" => Via::Service,
            "service-constructor" => Via::ServiceConstructor,
            _ => return None,
        })
    }
}

/// The answer of a pattern parse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternReply {
    /// The text was read.
    Done,
    /// The text was not read.
    Failed,
    /// The pattern is wrong: the code of the pattern error.
    Code(&'static str),
    /// The request is refused.
    Rejected,
}

/// A date: the fields as read without a selector, in the zone of the context and in UTC.
#[derive(Clone, Debug, Default)]
struct DateState {
    readings: Option<[[i64; 6]; 3]>,
}

/// A duration with seven fields.
#[derive(Clone, Debug)]
struct DurationState {
    fields: Option<[i64; 7]>,
}

#[derive(Clone, Debug)]
enum Body {
    Date(DateState),
    Duration(DurationState),
    Recurrence(Box<Recurrence>),
}

/// A date, a duration or a recurrence with its error, its text and its configuration.
#[derive(Debug)]
pub struct ValueItem {
    config: Shared,
    body: Body,
    input: String,
    error: Option<Error>,
}

/// A service that holds a configuration.
#[derive(Debug)]
pub struct Service {
    config: Shared,
    zones: bool,
}

/// An item that a script names: a value or a service.
#[derive(Debug)]
pub enum Item {
    /// A value.
    Value(ValueItem),
    /// A service.
    Service(Service),
}

fn quiet_reader(_: &str) -> std::result::Result<String, FileError> {
    Err(FileError::Missing)
}

fn apply(config: &Shared, settings: &[(String, String)]) -> Result<()> {
    for (name, value) in settings {
        configure(config, name, value)?;
    }
    Ok(())
}

fn configure(config: &Shared, name: &str, value: &str) -> Result<()> {
    let mut report = Report::default();
    config
        .try_borrow_mut()
        .map_err(|_| Error::SetInvalidArguments)?
        .set(name, value, &quiet_reader, &mut report);
    if report.diagnostics.is_empty() && report.invalid_line.is_none() {
        Ok(())
    } else {
        Err(Error::SetInvalidArguments)
    }
}

fn fresh(zones: bool) -> Shared {
    let mut config = Config::new(crate::settings::Context::fixed());
    config.set_zone_service(zones);
    Rc::new(RefCell::new(config))
}

fn copy_of(config: &Shared) -> Result<Shared> {
    let copy = config
        .try_borrow()
        .map_err(|_| Error::SetInvalidArguments)?
        .clone();
    Ok(Rc::new(RefCell::new(copy)))
}

fn config_of(item: &Item) -> &Shared {
    match item {
        Item::Value(v) => &v.config,
        Item::Service(s) => &s.config,
    }
}

impl Item {
    /// Makes a new item.
    ///
    /// `kind` is required for every way except `Child`, `Independent` and `Service` (which take
    /// the kind from the source, or from the service name). `settings` are `(name, value)` pairs
    /// that the new item applies.
    ///
    /// # Errors
    /// [`Error::SetInvalidArguments`] when a needed source or kind is missing, when the kind does
    /// not fit the way, or when a setting is refused.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#item-create` (definition).
    /// - Sources: none needed; see the method section.
    pub fn create(
        via: Via,
        kind: Option<ItemKind>,
        source: Option<&Item>,
        text: Option<&str>,
        settings: &[(String, String)],
    ) -> Result<Item> {
        let bad = Error::SetInvalidArguments;
        let (kind, config) = match via {
            Via::Constructor => {
                let kind = kind.ok_or(bad)?;
                let config = match source {
                    Some(s) => config_of(s).clone(),
                    None if settings.is_empty() => fresh(true),
                    None => fresh(true),
                };
                (kind, config)
            }
            Via::Child | Via::Shortcut => {
                let source = source.ok_or(bad)?;
                let kind = if via == Via::Child {
                    source.item_kind()
                } else {
                    kind.ok_or(bad)?
                };
                (kind, config_of(source).clone())
            }
            Via::Independent => {
                let source = source.ok_or(bad)?;
                (source.item_kind(), copy_of(config_of(source))?)
            }
            Via::Service => {
                let source = source.ok_or(bad)?;
                match kind {
                    Some(k @ (ItemKind::CalendarService | ItemKind::ZoneService)) => {
                        return Ok(Item::Service(Service {
                            config: config_of(source).clone(),
                            zones: k == ItemKind::ZoneService,
                        }));
                    }
                    _ => return Err(bad),
                }
            }
            Via::ServiceConstructor => {
                let kind = kind.ok_or(bad)?;
                let config = match source {
                    None => fresh(kind != ItemKind::CalendarService),
                    Some(s) => {
                        let shares = settings.is_empty() && kind != ItemKind::CalendarService;
                        if shares {
                            config_of(s).clone()
                        } else {
                            copy_of(config_of(s))?
                        }
                    }
                };
                (kind, config)
            }
        };
        if !settings.is_empty() {
            apply(&config, settings)?;
        }
        match kind {
            ItemKind::CalendarService | ItemKind::ZoneService => Ok(Item::Service(Service {
                config,
                zones: kind == ItemKind::ZoneService,
            })),
            ItemKind::Value(k) => {
                let mut value = ValueItem::empty(k, config);
                if let Some(text) = text {
                    // A text that does not parse leaves the error in the value.
                    let _ = value.parse(text);
                }
                Ok(Item::Value(value))
            }
        }
    }

    /// The kind of the item.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#item-item_kind` (definition).
    /// - Sources: none needed; see the method section.
    pub fn item_kind(&self) -> ItemKind {
        match self {
            Item::Value(v) => ItemKind::Value(v.kind()),
            Item::Service(s) if s.zones => ItemKind::ZoneService,
            Item::Service(_) => ItemKind::CalendarService,
        }
    }

    /// The value, if the item is a value.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#item-as_value` (definition).
    /// - Sources: none needed; see the method section.
    pub fn as_value(&self) -> Option<&ValueItem> {
        match self {
            Item::Value(v) => Some(v),
            Item::Service(_) => None,
        }
    }

    /// The value, if the item is a value, to change it.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#item-as_value_mut` (definition).
    /// - Sources: none needed; see the method section.
    pub fn as_value_mut(&mut self) -> Option<&mut ValueItem> {
        match self {
            Item::Value(v) => Some(v),
            Item::Service(_) => None,
        }
    }

    /// Whether the item offers a calendar service and a zone service. A calendar service offers
    /// neither, a zone service offers the calendar service, a value offers both.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#item-services` (definition).
    /// - Sources: none needed; see the method section.
    pub fn services(&self) -> [bool; 2] {
        match self {
            Item::Value(_) => [true, true],
            Item::Service(s) => [s.zones, false],
        }
    }

    /// Adds a holiday (date text and name) to the configuration of the item.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#item-add_holiday` (definition).
    /// - Sources: none needed; see the method section.
    pub fn add_holiday(&self, date: &str, name: &str) {
        if let Ok(mut config) = config_of(self).try_borrow_mut() {
            config.context_mut().add_holiday(date, name);
        }
    }

    /// Changes a setting of the shared configuration.
    ///
    /// # Errors
    /// [`Error::SetInvalidArguments`] for a name or value that the configuration refuses.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#item-configure` (definition).
    /// - Sources: none needed; see the method section.
    pub fn configure(&self, name: &str, value: &str) -> Result<()> {
        configure(config_of(self), name, value)
    }

    /// Reads a setting.
    ///
    /// # Errors
    /// The error of the configuration for an unknown name.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#item-setting` (definition).
    /// - Sources: none needed; see the method section.
    pub fn setting(&self, name: &str) -> Result<Setting> {
        const NUMBERS: &[&str] = &[
            "serializedform",
            "periodtimeseparator",
            "repeatsearchlimit",
            "posixdirectives",
            "nearestpreferslater",
            "januaryfirstrule",
        ];
        let value = config_of(self)
            .try_borrow()
            .map_err(|_| Error::SetInvalidArguments)?
            .get_typed(name)?;
        let key = name.trim().to_ascii_lowercase();
        Ok(match value {
            Setting::Text(t) if NUMBERS.contains(&key.as_str()) => {
                t.parse().map_or(Setting::Text(t), Setting::Number)
            }
            other => other,
        })
    }

    /// The names of all settings.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#item-setting_names` (definition).
    /// - Sources: none needed; see the method section.
    pub fn setting_names(&self) -> Vec<&'static str> {
        Config::names()
    }
}

fn read_form(config: &Shared) -> SerializedForm {
    match config
        .try_borrow()
        .ok()
        .and_then(|c| c.context().get("serializedform").ok())
        .as_deref()
    {
        Some("1") => SerializedForm::Digits,
        Some("2") => SerializedForm::Dashed,
        _ => SerializedForm::Compact,
    }
}

fn civil_of(config: &Shared, text: &str) -> Result<Civil> {
    let config = config
        .try_borrow()
        .map_err(|_| Error::SetInvalidArguments)?;
    let parsed = parse_instant(
        text,
        config.context(),
        &WordTable::english(),
        &Options::default(),
    )?;
    Ok(DateValue::from_parsed(&parsed)?.fields())
}

fn env_of(config: &Shared) -> Env {
    let zone = config
        .try_borrow()
        .ok()
        .and_then(|c| c.context().zone().map(str::to_owned));
    let search_limit = config.try_borrow().map_or(100, |c| c.search_limit());
    Env {
        rules: WeekRules::default(),
        now: [2040, 2, 28, 10, 20, 30],
        range: RepeatRange::None,
        zone,
        work_week: Env::MONDAY_TO_FRIDAY,
        tomorrow_first: true,
        holidays: None,
        search_limit,
    }
}

fn day_of(config: &Shared) -> Result<BusinessDay> {
    let config = config
        .try_borrow()
        .map_err(|_| Error::SetInvalidArguments)?;
    Ok(BusinessDay::from_context(config.context()))
}

fn int_list(values: &[i64]) -> String {
    let texts: Vec<String> = values.iter().map(i64::to_string).collect();
    texts.join(":")
}

impl ValueItem {
    fn empty(kind: Kind, config: Shared) -> Self {
        let body = match kind {
            Kind::Date => Body::Date(DateState::default()),
            Kind::Duration => Body::Duration(DurationState {
                fields: Some([0; 7]),
            }),
            Kind::Recurrence => Body::Recurrence(Box::default()),
        };
        Self {
            config,
            body,
            input: String::new(),
            error: None,
        }
    }

    /// The kind of the value.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-kind` (definition).
    /// - Sources: none needed; see the method section.
    pub fn kind(&self) -> Kind {
        match self.body {
            Body::Date(_) => Kind::Date,
            Body::Duration(_) => Kind::Duration,
            Body::Recurrence(_) => Kind::Recurrence,
        }
    }

    /// Three flags: is a date, is a duration, is a recurrence.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-predicates` (definition).
    /// - Sources: none needed; see the method section.
    pub fn predicates(&self) -> [bool; 3] {
        let k = self.kind();
        [k == Kind::Date, k == Kind::Duration, k == Kind::Recurrence]
    }

    /// The text that the value was last given to parse.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-input` (definition).
    /// - Sources: none needed; see the method section.
    pub fn input(&self) -> &str {
        &self.input
    }

    /// The stored error, `None` when there is none.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-error` (definition).
    /// - Sources: none needed; see the method section.
    pub fn error(&self) -> Option<Error> {
        match &self.body {
            Body::Recurrence(r) => r.error().or(self.error),
            _ => self.error,
        }
    }

    /// The error; with `clear` it is also cleared and `None` is given.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-take_error` (definition).
    /// - Sources: none needed; see the method section.
    pub fn take_error(&mut self, clear: bool) -> Option<Error> {
        let error = self.error();
        if clear {
            self.error = None;
            if let Body::Recurrence(r) = &mut self.body {
                r.clear_error();
            }
            return None;
        }
        error
    }

    /// Reads text into the value. A failure empties the value and stores the error.
    ///
    /// # Errors
    /// The parse error of the kind.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-parse` (definition).
    /// - Sources: none needed; see the method section.
    pub fn parse(&mut self, text: &str) -> Result<()> {
        self.input = text.to_owned();
        let result = match self.body {
            Body::Date(_) => self.parse_date(text),
            Body::Duration(_) => self.parse_duration(text),
            Body::Recurrence(_) => self.parse_recurrence(text),
        };
        if let Err(e) = result {
            self.error = Some(e);
            self.clear_value();
            if let Body::Recurrence(r) = &mut self.body {
                let _ = r.set_frequency("", &env_of(&self.config));
            }
        } else {
            self.error = None;
        }
        result
    }

    /// A read of a date without a value stores `value/no-value`, but keeps the earlier refusal
    /// `parse/invalid-in-zone` of the text that left the date without a value.
    fn note_no_value(&mut self) {
        if self.error != Some(Error::ParseInvalidInZone) {
            self.error = Some(Error::ValueNoValue);
        }
    }

    fn clear_value(&mut self) {
        match &mut self.body {
            Body::Date(d) => d.readings = None,
            Body::Duration(d) => d.fields = None,
            Body::Recurrence(_) => {}
        }
    }

    fn parse_date(&mut self, text: &str) -> Result<()> {
        if text.trim().is_empty() {
            return Err(Error::ParseEmpty);
        }
        let config = self
            .config
            .try_borrow()
            .map_err(|_| Error::ParseUnrecognized)?;
        let ctx = config.context();
        let read = |selector: Option<&str>| {
            read_date(text, ctx, selector).map_err(|e| match e {
                Error::ValueNoValue => Error::ParseUnrecognized,
                other => other,
            })
        };
        let readings = [
            read(None)?.fields,
            read(Some("local"))?.fields,
            read(Some("gmt"))?.fields,
        ];
        drop(config);
        if let Body::Date(d) = &mut self.body {
            d.readings = Some(readings);
        }
        Ok(())
    }

    fn parse_duration(&mut self, text: &str) -> Result<()> {
        let reading = read_duration(text, day_of(&self.config)?)?;
        if let Body::Duration(d) = &mut self.body {
            d.fields = Some(reading.fields);
        }
        Ok(())
    }

    fn parse_recurrence(&mut self, text: &str) -> Result<()> {
        let env = env_of(&self.config);
        match &mut self.body {
            Body::Recurrence(r) => r.parse(text, &env),
            _ => Err(Error::SetInvalidArguments),
        }
    }

    /// Replaces one field by name. A date has `y`, `m`, `d`, `h`, `mi`, `s`; a duration has
    /// `y`, `mo`, `w`, `d`, `h`, `mi`, `s` (long names also work). A failure empties the value and
    /// stores the error.
    ///
    /// # Errors
    /// [`Error::SetUnknownField`] (date) or [`Error::SetUnknownOption`] (duration) for an unknown
    /// name, [`Error::SetInvalidDate`] for a day that does not exist,
    /// [`Error::SetInvalidArguments`] for a value that is not a number or a recurrence.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-set_field` (definition).
    /// - Sources: none needed; see the method section.
    pub fn set_field(&mut self, name: &str, value: i64) -> Result<()> {
        let result = match &mut self.body {
            Body::Date(d) => set_date_field(d, name, value),
            Body::Duration(d) => set_duration_field(d, name, value),
            Body::Recurrence(_) => Err(Error::SetInvalidArguments),
        };
        self.after_set(result)
    }

    /// Replaces the whole date with six fields.
    ///
    /// # Errors
    /// [`Error::SetInvalidArguments`] for a wrong count or a value on another kind, and
    /// [`Error::SetInvalidDateArgument`] for fields that are no date.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-set_date` (definition).
    /// - Sources: none needed; see the method section.
    pub fn set_date(&mut self, fields: &[i64]) -> Result<()> {
        let result = match &mut self.body {
            Body::Date(d) => match <[i64; 6]>::try_from(fields) {
                Ok(f) => check_date(f, Error::SetInvalidDateArgument).map(|f| {
                    d.readings = Some([f; 3]);
                }),
                Err(_) => Err(Error::SetInvalidArguments),
            },
            _ => Err(Error::SetInvalidArguments),
        };
        self.after_set(result)
    }

    /// Replaces the time of a date with `HH`, `HH:MM` or `HH:MM:SS` text and keeps its date.
    /// `24:00:00` is the start of the same day; with `keep_end_of_day` it is the start of the
    /// next day.
    ///
    /// # Errors
    /// [`Error::ParseUnrecognized`] for other text or a value without a date, and
    /// [`Error::SetInvalidArguments`] for a value that is not a date.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-parse_time` (definition).
    /// - Sources: none needed; see the method section.
    pub fn parse_time(&mut self, text: &str, keep_end_of_day: bool) -> Result<()> {
        // A date with no value takes the day of the fixed clock.
        if matches!(&self.body, Body::Date(d) if d.readings.is_none()) {
            let _ = self.parse_date("today");
        }
        let result = match &self.body {
            Body::Date(d) => match (d.readings, crate::parse_text::read_time_text(text)) {
                (Some(r), Ok(t)) => {
                    let mut f = r[0];
                    let mut day = (f[0], f[1], f[2]);
                    if t == [24, 0, 0] && keep_end_of_day {
                        let next = calendar::day_number(day.0, day.1, day.2)
                            .and_then(|n| calendar::date_of_day_number(n + 1));
                        match next {
                            Ok(v) => day = v,
                            Err(e) => return self.after_set(Err(e)),
                        }
                    }
                    let t = if t == [24, 0, 0] { [0, 0, 0] } else { t };
                    f = [day.0, day.1, day.2, t[0], t[1], t[2]];
                    check_date(f, Error::ParseUnrecognized).map(|f| {
                        if let Body::Date(d) = &mut self.body {
                            d.readings = Some([f; 3]);
                        }
                    })
                }
                _ => Err(Error::ParseUnrecognized),
            },
            _ => Err(Error::SetInvalidArguments),
        };
        self.after_set(result)
    }

    /// Reads a date from `text` and keeps the clock of the value (midnight without a value).
    ///
    /// # Errors
    /// The `date-only/...` errors of the partial reader, and [`Error::SetInvalidArguments`] for a
    /// value that is not a date.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#parse_date_only` (definition).
    /// - Sources: none needed; see the method section.
    pub fn parse_date_only(&mut self, text: &str) -> Result<()> {
        use crate::zone::period::{fields_of, period_at_utc};
        let Body::Date(d) = &self.body else {
            return self.after_set(Err(Error::SetInvalidArguments));
        };
        let clock = d.readings.map(|r| [r[0][3], r[0][4], r[0][5]]);
        let read = match self.config.try_borrow() {
            Ok(config) => {
                let ctx = config.context();
                crate::parse_text::partial::parse_date_only(
                    Some(text),
                    None,
                    ctx,
                    &WordTable::english(),
                    &Options::default(),
                )
                .map(|v| {
                    let local = ctx
                        .zone()
                        .or(Some("Etc/UTC"))
                        .and_then(|z| period_at_utc(z, v.utc).ok().flatten())
                        .map_or_else(
                            || fields_of(v.utc),
                            |p| fields_of(v.utc + i64::from(p.utoff)),
                        );
                    [local, local, fields_of(v.utc)]
                })
            }
            Err(_) => Err(Error::SetInvalidArguments),
        };
        let result = read.and_then(|mut r| {
            if let Some([h, mi, s]) = clock {
                for slot in &mut r[..2] {
                    *slot = [slot[0], slot[1], slot[2], h, mi, s];
                }
            }
            check_date(r[0], Error::ParseUnrecognized)?;
            if let Body::Date(d) = &mut self.body {
                d.readings = Some(r);
            }
            Ok(())
        });
        self.after_set(result)
    }

    fn after_set(&mut self, result: Result<()>) -> Result<()> {
        match result {
            Ok(()) => self.error = None,
            Err(e) => {
                self.error = Some(e);
                self.clear_value();
            }
        }
        result
    }

    /// The stored text of a date or a duration, or a frequency: `""` without a value. A date
    /// without a value stores the error `value/no-value`. `selector` is `local` or `gmt`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-serialized` (definition).
    /// - Sources: none needed; see the method section.
    pub fn serialized(&mut self, selector: Option<&str>) -> String {
        match &self.body {
            Body::Date(d) => match d.readings {
                Some(r) => date_text(r[slot(selector)], read_form(&self.config)),
                None => {
                    self.note_no_value();
                    String::new()
                }
            },
            Body::Duration(d) => d.fields.map_or_else(String::new, |f| int_list(&f)),
            Body::Recurrence(r) => r.frequency_text(),
        }
    }

    /// The ordered fields, or an empty list without a value (and then the date error is
    /// `value/no-value`).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-fields` (definition).
    /// - Sources: none needed; see the method section.
    pub fn fields(&mut self, selector: Option<&str>) -> Vec<i64> {
        match &self.body {
            Body::Date(d) => match d.readings {
                Some(r) => r[slot(selector)].to_vec(),
                None => {
                    self.note_no_value();
                    Vec::new()
                }
            },
            Body::Duration(d) => d.fields.map_or_else(Vec::new, |f| f.to_vec()),
            Body::Recurrence(_) => Vec::new(),
        }
    }

    /// Changes a setting of the shared configuration.
    ///
    /// # Errors
    /// [`Error::SetInvalidArguments`] for a refused setting.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-configure` (definition).
    /// - Sources: none needed; see the method section.
    pub fn configure(&self, name: &str, value: &str) -> Result<()> {
        configure(&self.config, name, value)
    }

    fn recurrence_mut(&mut self) -> Result<&mut Recurrence> {
        match &mut self.body {
            Body::Recurrence(r) => Ok(r),
            _ => Err(Error::SetInvalidArguments),
        }
    }

    fn recurrence(&self) -> Result<&Recurrence> {
        match &self.body {
            Body::Recurrence(r) => Ok(r),
            _ => Err(Error::SetInvalidArguments),
        }
    }

    /// Sets the frequency of a recurrence. A new frequency clears the bounds, the base and the
    /// modifiers.
    ///
    /// # Errors
    /// [`Error::ParseInvalidFrequency`] and [`Error::SetInvalidArguments`] (not a recurrence).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-set_frequency` (definition).
    /// - Sources: none needed; see the method section.
    pub fn set_frequency(&mut self, text: &str) -> Result<()> {
        let env = env_of(&self.config);
        self.input = text.to_owned();
        self.recurrence_mut()?.set_frequency(text, &env)
    }

    /// Sets the start (`Field::Lower`), the end (`Field::Upper`) or the base (`Field::Anchor`).
    ///
    /// # Errors
    /// The parse error of the date text, and [`Error::SetInvalidArguments`] (not a recurrence).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-set_date_field` (definition).
    /// - Sources: none needed; see the method section.
    pub fn set_date_field(&mut self, field: Field, text: &str) -> Result<()> {
        let date = civil_of(&self.config, text);
        self.recurrence_mut()?.set_field(field, date)
    }

    /// Stores an error that a calculation of another module found, by its code. An unknown code
    /// is not stored.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-store_error_code` (definition).
    /// - Sources: none needed; see the method section.
    pub fn store_error_code(&mut self, code: &str) {
        if let Some(e) = Error::ALL.iter().find(|e| e.code() == code) {
            self.error = Some(*e);
        }
    }

    /// Shows the value in another zone: the first reading becomes the wall time there.
    ///
    /// # Errors
    /// [`Error::ValueNoValue`] without a value, [`Error::ConvertUnknownZone`] for an unknown
    /// zone, [`Error::ConvertInvalidInZone`] when the instant has no period in the zone.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#change_zone` (definition).
    /// - Sources: none needed; see the method section.
    pub fn change_zone(&mut self, zone: &str) -> Result<()> {
        use crate::zone::period::{epoch_from_fields, fields_of, period_at_utc};
        let Body::Date(d) = &mut self.body else {
            return Err(Error::ValueNoValue);
        };
        let readings = d.readings.ok_or(Error::ValueNoValue)?;
        let name = crate::zone::names::ZoneNames::new()
            .lookup_name(zone)
            .ok_or(Error::ConvertUnknownZone)?;
        let utc = epoch_from_fields(&readings[2]).map_err(|_| Error::ValueNoValue)?;
        let period = period_at_utc(&name, utc)
            .map_err(|_| Error::ConvertUnknownZone)?
            .ok_or(Error::ConvertInvalidInZone)?;
        let wall = fields_of(utc + i64::from(period.utoff));
        d.readings = Some([wall, readings[1], readings[2]]);
        Ok(())
    }

    /// Reads a date with a pattern (see [`crate::pattern::parse_with_pattern`]).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-parse_pattern` (definition).
    /// - Sources: none needed; see the method section.
    pub fn parse_pattern(&mut self, pattern: &str, text: &str) -> PatternReply {
        use crate::pattern::{Failure, parse_with_pattern};
        use crate::zone::period::{fields_of, period_at_utc};
        if !matches!(self.body, Body::Date(_)) {
            return PatternReply::Rejected;
        }
        let read = {
            let Ok(config) = self.config.try_borrow() else {
                return PatternReply::Rejected;
            };
            let ctx = config.context();
            parse_with_pattern(pattern, text, ctx, &WordTable::english()).map(|v| {
                let local = ctx
                    .zone()
                    .or(Some("Etc/UTC"))
                    .and_then(|z| period_at_utc(z, v.utc).ok().flatten())
                    .map_or_else(
                        || fields_of(v.utc),
                        |p| fields_of(v.utc + i64::from(p.utoff)),
                    );
                [fields_of(v.utc + v.offset), local, fields_of(v.utc)]
            })
        };
        match read {
            Ok(readings) => {
                if let Body::Date(d) = &mut self.body {
                    d.readings = Some(readings);
                }
                PatternReply::Done
            }
            Err(Failure::InvalidRegex) => PatternReply::Rejected,
            Err(Failure::NoMatch) => {
                self.clear_value();
                PatternReply::Failed
            }
            Err(Failure::Error(e)) if e.code().starts_with("pattern-error/") => {
                PatternReply::Code(e.code())
            }
            Err(Failure::Error(e)) => {
                self.error = Some(e);
                self.clear_value();
                PatternReply::Failed
            }
        }
    }

    /// Sets the start, the end or the base from a date that is already read; a failed read
    /// stores its error in the recurrence.
    ///
    /// # Errors
    /// The error of the date, and [`Error::SetInvalidArguments`] (not a recurrence).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-set_date_value` (definition).
    /// - Sources: none needed; see the method section.
    pub fn set_date_value(&mut self, field: Field, date: Result<Civil>) -> Result<()> {
        self.recurrence_mut()?.set_field(field, date)
    }

    /// The date of a date value as read fields, or the error of the value.
    ///
    /// # Errors
    /// [`Error::ValueNoValue`] when the date has no value.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-civil` (definition).
    /// - Sources: none needed; see the method section.
    pub fn civil(&self) -> Result<Civil> {
        match &self.body {
            Body::Date(d) => d.readings.map(|r| r[0]).ok_or(Error::ValueNoValue),
            _ => Err(Error::SetInvalidArguments),
        }
    }

    /// Reads a date text with the configuration of the value.
    ///
    /// # Errors
    /// The parse error of the text.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-read_civil` (definition).
    /// - Sources: none needed; see the method section.
    pub fn read_civil(&self, text: &str) -> Result<Civil> {
        civil_of(&self.config, text)
    }

    /// The dates of a recurrence between two limits (see [`Recurrence::dates`]). The stored
    /// error of the search stays in the recurrence.
    ///
    /// # Errors
    /// The error of the search.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-occurrences` (definition).
    /// - Sources: none needed; see the method section.
    pub fn occurrences(
        &mut self,
        low: Option<Civil>,
        high: Option<Civil>,
        before_modifiers: bool,
    ) -> Result<Vec<Civil>> {
        let env = env_of(&self.config);
        self.recurrence_mut()?
            .dates(low, high, before_modifiers, &env)
    }

    /// The event with an index (see [`Recurrence::nth`]).
    ///
    /// # Errors
    /// The error of the search.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-occurrence` (definition).
    /// - Sources: none needed; see the method section.
    pub fn occurrence(&self, n: i64) -> Result<Option<Civil>> {
        let env = env_of(&self.config);
        self.recurrence()?.nth(n, &env)
    }

    /// The next or the previous event (see [`Recurrence::step`]).
    ///
    /// # Errors
    /// The error of the search.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-occurrence_step` (definition).
    /// - Sources: none needed; see the method section.
    pub fn occurrence_step(&mut self, forward: bool) -> Result<Option<Civil>> {
        let env = env_of(&self.config);
        self.recurrence_mut()?.step(forward, &env)
    }

    /// Sets the modifiers.
    ///
    /// # Errors
    /// [`Error::ModifiersUnknownModifier`] and [`Error::SetInvalidArguments`] (not a recurrence).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-set_modifiers` (definition).
    /// - Sources: none needed; see the method section.
    pub fn set_modifiers(&mut self, values: &[String]) -> Result<()> {
        let joined = [values.join(",")];
        self.recurrence_mut()?.set_modifiers(&joined)
    }

    /// A date field of a recurrence as shown text.
    ///
    /// # Errors
    /// [`Error::SetInvalidArguments`] when the value is no recurrence.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-recurrence_date` (definition).
    /// - Sources: none needed; see the method section.
    pub fn recurrence_date(&self, field: Field) -> Result<Option<String>> {
        Ok(self.recurrence()?.field(field).map(|c| shown(&c)))
    }

    /// The modifiers as a list.
    ///
    /// # Errors
    /// [`Error::SetInvalidArguments`] when the value is no recurrence.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/lifecycle.md#valueitem-modifier_list` (definition).
    /// - Sources: none needed; see the method section.
    pub fn modifier_list(&self) -> Result<Vec<String>> {
        let text = self.recurrence()?.modifier_text();
        Ok(text
            .split(',')
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
            .collect())
    }
}

fn slot(selector: Option<&str>) -> usize {
    match selector {
        Some("local") => 1,
        Some("gmt") => 2,
        _ => 0,
    }
}

fn check_date(f: [i64; 6], error: Error) -> Result<[i64; 6]> {
    calendar::epoch_seconds(f[0], f[1], f[2], f[3], f[4], f[5]).map_err(|_| error)?;
    Ok(f)
}

fn set_date_field(d: &mut DateState, name: &str, value: i64) -> Result<()> {
    let index = match name.to_ascii_lowercase().as_str() {
        "y" | "year" => 0,
        "m" | "mo" | "month" => 1,
        "d" | "day" => 2,
        "h" | "hour" => 3,
        "mi" | "min" | "minute" => 4,
        "s" | "sec" | "second" => 5,
        _ => return Err(Error::SetUnknownField),
    };
    let mut fields = d.readings.ok_or(Error::ValueNoValue)?[0];
    fields[index] = value;
    let fields = check_date(fields, Error::SetInvalidDate)?;
    d.readings = Some([fields; 3]);
    Ok(())
}

fn set_duration_field(d: &mut DurationState, name: &str, value: i64) -> Result<()> {
    let index = match name.to_ascii_lowercase().as_str() {
        "y" | "year" => 0,
        "mo" | "m" | "month" => 1,
        "w" | "week" => 2,
        "d" | "day" => 3,
        "h" | "hour" => 4,
        "mi" | "min" | "minute" => 5,
        "s" | "sec" | "second" => 6,
        _ => return Err(Error::SetUnknownOption),
    };
    let mut fields = d.fields.ok_or(Error::ValueNoValue)?;
    fields[index] = value;
    d.fields = Some(fields);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(text: &str) -> Item {
        Item::create(
            Via::Constructor,
            Some(ItemKind::Value(Kind::Date)),
            None,
            Some(text),
            &[],
        )
        .unwrap()
    }

    #[test]
    fn a_bad_text_is_a_typed_error_and_no_panic() {
        let mut item = date("not a date");
        let value = item.as_value_mut().unwrap();
        assert_eq!(value.error(), Some(Error::ParseUnrecognized));
        assert_eq!(value.serialized(None), "");
        assert_eq!(value.error(), Some(Error::ValueNoValue));
    }

    #[test]
    fn wrong_sources_and_kinds_are_typed_errors() {
        assert_eq!(
            Item::create(Via::Child, None, None, None, &[]).err(),
            Some(Error::SetInvalidArguments)
        );
        assert!(
            Item::create(
                Via::Service,
                Some(ItemKind::Value(Kind::Date)),
                Some(&date("x")),
                None,
                &[]
            )
            .is_err()
        );
        let d = date("2040-02-29 16:05:09");
        assert!(d.configure("nosuchsetting", "1").is_err());
    }

    #[test]
    fn set_field_checks_the_day_and_the_name() {
        let mut item = date("2040-02-29 16:05:09");
        let v = item.as_value_mut().unwrap();
        assert_eq!(v.set_field("d", 31), Err(Error::SetInvalidDate));
        assert_eq!(
            v.set_date(&[2040, 2, 31, 0, 0, 0]),
            Err(Error::SetInvalidDateArgument)
        );
        assert_eq!(v.set_date(&[1]), Err(Error::SetInvalidArguments));
        assert_eq!(v.set_field("bogus", 1), Err(Error::SetUnknownField));
    }
}

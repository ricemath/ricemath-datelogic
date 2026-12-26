//! Date logic: values, calendar, parsing, formatting, arithmetic, recurrences, time zones and
//! business days.
//!
//! This version is a skeleton. The behaviour of the library is described by the executable
//! specification in the folder `spec/` of the repository.
pub mod arithmetic;
pub mod business;
pub mod business_arith;
pub mod calendar;
pub mod compare;
pub mod config;
pub mod date_set;
pub mod edge_calendar;
pub mod encoding;
mod encoding_tables;
pub mod error;
pub mod events;
pub mod format;
pub mod interval;
pub mod language;
pub mod lifecycle;
pub mod navigation;
pub mod offset_text;
pub mod one_call;
pub mod parse;
pub mod parse_text;
pub mod pattern;
pub mod recurrence;
pub(crate) mod relative_span;
pub mod serialized;
pub mod settings;
pub mod text_session;
pub mod value;
pub mod week;
pub mod working;
pub mod zone;
pub mod zone_events;
pub use error::{Error, Result};

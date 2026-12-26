//! The table from family and operation name to handler.

use crate::outcome::{Handler, Operations};

#[path = "arithmetic.rs"]
mod arithmetic;
#[path = "calendar.rs"]
mod calendar;
#[path = "calendar_checks.rs"]
mod calendar_checks;
#[path = "calendar_lengths.rs"]
mod calendar_lengths;
#[path = "completeness.rs"]
mod completeness;
#[path = "config_files.rs"]
mod config_files;
#[path = "config_session.rs"]
mod config_session;
#[path = "configuration.rs"]
mod configuration;
#[path = "date_comparison.rs"]
mod date_comparison;
#[path = "date_set.rs"]
mod date_set;
#[path = "day_ordinal.rs"]
mod day_ordinal;
#[path = "edge_arith.rs"]
mod edge_arith;
#[path = "edge_session.rs"]
mod edge_session;
#[path = "epoch.rs"]
mod epoch;
#[path = "fixed_offsets.rs"]
mod fixed_offsets;
#[path = "input_history.rs"]
mod input_history;
#[path = "languages.rs"]
mod languages;
#[path = "leap_years.rs"]
mod leap_years;
#[path = "navigation.rs"]
mod navigation;
#[path = "nth_weekdays.rs"]
mod nth_weekdays;
#[path = "parse_cache.rs"]
mod parse_cache;
#[path = "parsing.rs"]
mod parsing;
#[path = "partial_parsing.rs"]
mod partial_parsing;
#[path = "partial_parsing_edges.rs"]
mod partial_parsing_edges;
#[path = "pattern_parsing.rs"]
mod pattern_parsing;
#[path = "recurrence.rs"]
mod recurrence;
#[path = "rendering.rs"]
mod rendering;
#[path = "replace_time.rs"]
mod replace_time;
#[path = "scripted_cases.rs"]
mod scripted_cases;
#[path = "text_session.rs"]
mod text_session;
#[path = "value_lifecycle.rs"]
mod value_lifecycle;
#[path = "value_serialization.rs"]
mod value_serialization;
#[path = "week_count_edges.rs"]
mod week_count_edges;
#[path = "week_counts.rs"]
mod week_counts;
#[path = "week_rules.rs"]
mod week_rules;
#[path = "week_rules_edges.rs"]
mod week_rules_edges;
#[path = "week_year_starts.rs"]
mod week_year_starts;
#[path = "weekdays.rs"]
mod weekdays;
#[path = "year_day_conversions.rs"]
mod year_day_conversions;
#[path = "zone_names.rs"]
mod zone_names;
#[path = "zone_periods.rs"]
mod zone_periods;
#[path = "zone_transition_boundaries.rs"]
mod zone_transition_boundaries;
#[path = "zones_business.rs"]
mod zones_business;

/// A family whose operations no task has written yet: each request answers `not-implemented`.
const NOT_WRITTEN: Operations = &[];

/// Every family and its operations.
pub const FAMILIES: &[(&str, Operations)] = &[
    ("arithmetic", arithmetic::OPERATIONS),
    ("calendar", calendar::OPERATIONS),
    ("calendar-checks", calendar_checks::OPERATIONS),
    ("calendar-lengths", calendar_lengths::OPERATIONS),
    ("completeness", completeness::OPERATIONS),
    ("config-files", config_files::OPERATIONS),
    ("configuration", configuration::OPERATIONS),
    ("date-comparison", date_comparison::OPERATIONS),
    ("date-set", date_set::OPERATIONS),
    ("day-ordinal", day_ordinal::OPERATIONS),
    ("edge-arithmetic", edge_arith::OPERATIONS),
    ("edge-business", edge_session::OPERATIONS),
    ("edge-calendar", edge_session::OPERATIONS),
    ("edge-config", text_session::OPERATIONS),
    ("edge-format", text_session::OPERATIONS),
    ("edge-language", text_session::OPERATIONS),
    ("edge-parsing", text_session::OPERATIONS),
    ("edge-recurrence", edge_session::OPERATIONS),
    ("edge-zones", edge_session::OPERATIONS),
    ("epoch", epoch::OPERATIONS),
    ("fixed-offsets", fixed_offsets::OPERATIONS),
    ("input-history", input_history::OPERATIONS),
    ("languages", languages::OPERATIONS),
    ("leap-years", leap_years::OPERATIONS),
    ("navigation", navigation::OPERATIONS),
    ("nth-weekdays", nth_weekdays::OPERATIONS),
    ("parse-cache", parse_cache::OPERATIONS),
    ("parsing", parsing::OPERATIONS),
    ("partial-parsing", partial_parsing::OPERATIONS),
    ("partial-parsing-edges", partial_parsing_edges::OPERATIONS),
    ("pattern-parsing", pattern_parsing::OPERATIONS),
    ("recurrence", recurrence::OPERATIONS),
    ("rendering", rendering::OPERATIONS),
    ("reading-more", scripted_cases::OPERATIONS),
    ("replace-time", replace_time::OPERATIONS),
    ("scripted-cases", scripted_cases::OPERATIONS),
    ("value-lifecycle", value_lifecycle::OPERATIONS),
    ("value-serialization", value_serialization::OPERATIONS),
    ("week-count-edges", week_count_edges::OPERATIONS),
    ("week-counts", week_counts::OPERATIONS),
    ("week-rules", week_rules::OPERATIONS),
    ("week-rules-edges", week_rules_edges::OPERATIONS),
    ("week-year-starts", week_year_starts::OPERATIONS),
    ("weekdays", weekdays::OPERATIONS),
    ("year-day-conversions", year_day_conversions::OPERATIONS),
    ("zone-names", zone_names::OPERATIONS),
    ("zone-periods", zone_periods::OPERATIONS),
    (
        "zone-transition-boundaries",
        zone_transition_boundaries::OPERATIONS,
    ),
    ("zones-business", zones_business::OPERATIONS),
];

/// The handler of an operation, or `None` when the family or the operation is not known.
pub fn lookup(family: &str, operation: &str) -> Option<Handler> {
    FAMILIES
        .iter()
        .find(|(name, _)| *name == family)
        .and_then(|(_, operations)| operations.iter().find(|(name, _)| *name == operation))
        .map(|(_, handler)| *handler)
}

/// Whether the table has the family.
#[allow(dead_code)] // Used in the tests.
pub fn has_family(family: &str) -> bool {
    FAMILIES.iter().any(|(name, _)| *name == family)
}

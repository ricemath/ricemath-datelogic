/* Exports for Excel. Written by tools/gen_xll.py; do not edit. */
#include "xll.h"

XLL_EXPORT LPXLOPER12 XLL_CALL dl_arithmetic_calcmode_from_name(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("arithmetic_calcmode_from_name", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_arithmetic_civil(LPXLOPER12 a0, LPXLOPER12 a1, LPXLOPER12 a2, LPXLOPER12 a3) {
    LPXLOPER12 v[4] = {a0, a1, a2, a3};
    return xll_run("arithmetic_civil", 4, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_calendar_is_leap_year(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("calendar_is_leap_year", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_calendar_days_in_year(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("calendar_days_in_year", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_calendar_days_in_month(LPXLOPER12 a0, LPXLOPER12 a1) {
    LPXLOPER12 v[2] = {a0, a1};
    return xll_run("calendar_days_in_month", 2, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_calendar_expand_short_year(LPXLOPER12 a0, LPXLOPER12 a1) {
    LPXLOPER12 v[2] = {a0, a1};
    return xll_run("calendar_expand_short_year", 2, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_calendar_day_number(LPXLOPER12 a0, LPXLOPER12 a1, LPXLOPER12 a2) {
    LPXLOPER12 v[3] = {a0, a1, a2};
    return xll_run("calendar_day_number", 3, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_calendar_date_of_day_number(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("calendar_date_of_day_number", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_calendar_weekday(LPXLOPER12 a0, LPXLOPER12 a1, LPXLOPER12 a2) {
    LPXLOPER12 v[3] = {a0, a1, a2};
    return xll_run("calendar_weekday", 3, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_calendar_epoch_seconds(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("calendar_epoch_seconds", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_calendar_civil_from_epoch(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("calendar_civil_from_epoch", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_calendar_is_valid_date_time(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("calendar_is_valid_date_time", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_calendar_is_valid_clock(LPXLOPER12 a0, LPXLOPER12 a1, LPXLOPER12 a2) {
    LPXLOPER12 v[3] = {a0, a1, a2};
    return xll_run("calendar_is_valid_clock", 3, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_calendar_day_of_year(LPXLOPER12 a0, LPXLOPER12 a1, LPXLOPER12 a2) {
    LPXLOPER12 v[3] = {a0, a1, a2};
    return xll_run("calendar_day_of_year", 3, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_error_error_from_code(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("error_error_from_code", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_interval_calc_from_name(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("interval_calc_from_name", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_interval_mode_name(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("interval_mode_name", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_interval_kind_name(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("interval_kind_name", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_interval_kind_from_name(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("interval_kind_from_name", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_language_wordtable_to_english(LPXLOPER12 a0, LPXLOPER12 a1, LPXLOPER12 a2) {
    LPXLOPER12 v[3] = {a0, a1, a2};
    return xll_run("language_wordtable_to_english", 3, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_language_wordtable_ordinal(LPXLOPER12 a0, LPXLOPER12 a1) {
    LPXLOPER12 v[2] = {a0, a1};
    return xll_run("language_wordtable_ordinal", 2, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_language_wordtable_month_of(LPXLOPER12 a0, LPXLOPER12 a1) {
    LPXLOPER12 v[2] = {a0, a1};
    return xll_run("language_wordtable_month_of", 2, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_language_wordtable_weekday_of(LPXLOPER12 a0, LPXLOPER12 a1) {
    LPXLOPER12 v[2] = {a0, a1};
    return xll_run("language_wordtable_weekday_of", 2, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_navigation_utc_seconds(LPXLOPER12 a0, LPXLOPER12 a1) {
    LPXLOPER12 v[2] = {a0, a1};
    return xll_run("navigation_utc_seconds", 2, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_parse_short_year(LPXLOPER12 a0, LPXLOPER12 a1, LPXLOPER12 a2, LPXLOPER12 a3) {
    LPXLOPER12 v[4] = {a0, a1, a2, a3};
    return xll_run("parse_short_year", 4, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_parse_parse_iso_date(LPXLOPER12 a0, LPXLOPER12 a1, LPXLOPER12 a2, LPXLOPER12 a3) {
    LPXLOPER12 v[4] = {a0, a1, a2, a3};
    return xll_run("parse_parse_iso_date", 4, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_parse_text_read_time_text(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("parse_text_read_time_text", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_recurrence_shown(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("recurrence_shown", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_recurrence_frequency_parse(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("recurrence_frequency_parse", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_recurrence_frequency_text(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("recurrence_frequency_text", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_recurrence_frequency_is_fixed_date(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("recurrence_frequency_is_fixed_date", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_supplied_date_text_flags(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("supplied_date_text_flags", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_supplied_time_text_flags(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("supplied_time_text_flags", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_instant_parse_shown_utc(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("instant_parse_shown_utc", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_week_weekrules_week_year_start_number(LPXLOPER12 a0, LPXLOPER12 a1, LPXLOPER12 a2, LPXLOPER12 a3) {
    LPXLOPER12 v[4] = {a0, a1, a2, a3};
    return xll_run("week_weekrules_week_year_start_number", 4, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_week_weekrules_week_year_start(LPXLOPER12 a0, LPXLOPER12 a1, LPXLOPER12 a2, LPXLOPER12 a3) {
    LPXLOPER12 v[4] = {a0, a1, a2, a3};
    return xll_run("week_weekrules_week_year_start", 4, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_week_weeks_in_year(LPXLOPER12 a0, LPXLOPER12 a1, LPXLOPER12 a2, LPXLOPER12 a3) {
    LPXLOPER12 v[4] = {a0, a1, a2, a3};
    return xll_run("week_weeks_in_year", 4, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_week_weekrules_week_in_calendar_year(LPXLOPER12 a0, LPXLOPER12 a1, LPXLOPER12 a2, LPXLOPER12 a3, LPXLOPER12 a4, LPXLOPER12 a5) {
    LPXLOPER12 v[6] = {a0, a1, a2, a3, a4, a5};
    return xll_run("week_weekrules_week_in_calendar_year", 6, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_week_week_start(LPXLOPER12 a0, LPXLOPER12 a1, LPXLOPER12 a2, LPXLOPER12 a3, LPXLOPER12 a4) {
    LPXLOPER12 v[5] = {a0, a1, a2, a3, a4};
    return xll_run("week_week_start", 5, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_zone_events_seconds_of(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("zone_events_seconds_of", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_zone_events_fields_from(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("zone_events_fields_from", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_edge_calendar_civil_fields(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("edge_calendar_civil_fields", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_edge_calendar_weekday_name(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("edge_calendar_weekday_name", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_edge_calendar_weekday_number(LPXLOPER12 a0) {
    LPXLOPER12 v[1] = {a0};
    return xll_run("edge_calendar_weekday_number", 1, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_edge_calendar_shown(LPXLOPER12 a0, LPXLOPER12 a1) {
    LPXLOPER12 v[2] = {a0, a1};
    return xll_run("edge_calendar_shown", 2, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_edge_calendar_week_text(LPXLOPER12 a0, LPXLOPER12 a1, LPXLOPER12 a2, LPXLOPER12 a3) {
    LPXLOPER12 v[4] = {a0, a1, a2, a3};
    return xll_run("edge_calendar_week_text", 4, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_edge_calendar_week_start_fields(LPXLOPER12 a0, LPXLOPER12 a1, LPXLOPER12 a2, LPXLOPER12 a3, LPXLOPER12 a4) {
    LPXLOPER12 v[5] = {a0, a1, a2, a3, a4};
    return xll_run("edge_calendar_week_start_fields", 5, v);
}

XLL_EXPORT LPXLOPER12 XLL_CALL dl_last_error(void) {
    LPXLOPER12 v[1] = {NULL};
    return xll_run("last_error", 0, v);
}

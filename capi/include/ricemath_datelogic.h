/* ricemath_datelogic.h: C API of ricemath-datelogic. Written by tools/gen_capi.py; do not edit. */
#ifndef RICEMATH_DATELOGIC_H
#define RICEMATH_DATELOGIC_H

#include <stddef.h>
#include <stdint.h>

/* Threads: _new, _free and every setter need exclusive access to the handle. Every other
   function only reads its handles, so many threads may call them on the same handles at the
   same time while no thread calls a setter or _free. */

#ifdef __cplusplus
extern "C" {
#endif

/* The call worked. */
#define RM_DATELOGIC_OK 0
/* A pointer argument was null. */
#define RM_DATELOGIC_NULL_POINTER 1
/* Text in is not UTF-8. */
#define RM_DATELOGIC_INVALID_UTF8 2
/* The buffer of the caller is too small; the necessary length is written. */
#define RM_DATELOGIC_BUFFER_TOO_SMALL 3
/* The library gave a typed error; `reason` is the number of the error. */
#define RM_DATELOGIC_ERROR 4
/* A panic was caught inside the library. */
#define RM_DATELOGIC_PANIC 5

/* Detail of a status: `kind` is the status, `argument` the number (from 0) of the argument that */
/* caused it or -1, `reason` the number of the typed error or 0. */
typedef struct {
    int32_t kind;
    int32_t argument;
    int32_t reason;
} rm_datelogic_detail;

/* A date-time value. `offset_seconds` is 0 and `zone_index` is 0 for UTC. */
typedef struct {
    int64_t year;
    int32_t month;
    int32_t day;
    int32_t hour;
    int32_t minute;
    int32_t second;
    int32_t offset_seconds;
    int32_t zone_index;
} rm_datelogic_datetime;

/* A difference: the seven fields of the Rust interval (year, month, week, day, hour, minute, */
/* second). */
typedef struct {
    int64_t years;
    int64_t months;
    int64_t weeks;
    int64_t days;
    int64_t hours;
    int64_t minutes;
    int64_t seconds;
} rm_datelogic_difference;

/* Opaque settings: language, date order, holidays and working day. */
typedef struct rm_datelogic_settings rm_datelogic_settings;

/* Opaque recurrence: a frequency, an anchor and bounds. */
typedef struct rm_datelogic_recurrence rm_datelogic_recurrence;

/* Opaque date value: a zone and an instant. */
typedef struct rm_datelogic_datevalue rm_datelogic_datevalue;

/* Opaque business calendar: the holidays and working week of the settings at a given time. */
typedef struct rm_datelogic_business_calendar rm_datelogic_business_calendar;

/* `calendar::is_leap_year`: writes 1 or 0. */
int32_t rm_datelogic_calendar_is_leap_year(int64_t year, int32_t *out, rm_datelogic_detail *detail);

/* `calendar::days_in_year`. */
int32_t rm_datelogic_calendar_days_in_year(int64_t year, int64_t *out, rm_datelogic_detail *detail);

/* `calendar::days_in_month`. */
int32_t rm_datelogic_calendar_days_in_month(int64_t year, int64_t month, int64_t *out, rm_datelogic_detail *detail);

/* `calendar::day_number`. */
int32_t rm_datelogic_calendar_day_number(int64_t year, int64_t month, int64_t day, int64_t *out, rm_datelogic_detail *detail);

/* `calendar::date_of_day_number`: writes year, month and day to `out` (a date-time at 00:00:00). */
int32_t rm_datelogic_calendar_date_of_day_number(int64_t number, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `calendar::days_in_all_months`: writes 12 lengths to `out` (an array of 12 `uint32_t`). */
int32_t rm_datelogic_calendar_days_in_all_months(int64_t year, uint32_t *out, rm_datelogic_detail *detail);

/* `calendar::expand_short_year`. */
int32_t rm_datelogic_calendar_expand_short_year(int64_t two_digits, int64_t current_year, int64_t *out, rm_datelogic_detail *detail);

/* `calendar::date_of_ordinal`: writes month and day. */
int32_t rm_datelogic_calendar_date_of_ordinal(int64_t year, int64_t ordinal, int64_t *out_month, int64_t *out_day, rm_datelogic_detail *detail);

/* `calendar::nth_weekday`: `month` 0 means no month (the whole year). Writes `out_found` 1 and */
/* the date, or `out_found` 0 when the weekday does not exist. */
int32_t rm_datelogic_calendar_nth_weekday(int64_t year, int64_t n, int64_t weekday_number, int64_t month, int32_t *out_found, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `calendar::weekday`: 1 (Monday) to 7 (Sunday). */
int32_t rm_datelogic_calendar_weekday(int64_t year, int64_t month, int64_t day, int64_t *out, rm_datelogic_detail *detail);

/* `calendar::epoch_seconds` (and `Instant::epoch_seconds`): the value must be in UTC. */
int32_t rm_datelogic_calendar_epoch_seconds(const rm_datelogic_datetime *value, int64_t *out, rm_datelogic_detail *detail);

/* `calendar::civil_from_epoch` (and `Instant::from_epoch_seconds`, `Instant::utc_fields`). */
int32_t rm_datelogic_calendar_civil_from_epoch(int64_t seconds, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `calendar::is_valid_date_time`: writes 1 or 0. */
int32_t rm_datelogic_calendar_is_valid_date_time(const rm_datelogic_datetime *value, int32_t *out, rm_datelogic_detail *detail);

/* `calendar::is_valid_clock`: writes 1 or 0. */
int32_t rm_datelogic_calendar_is_valid_clock(int64_t hour, int64_t minute, int64_t second, int32_t *out, rm_datelogic_detail *detail);

/* `calendar::day_of_year`. */
int32_t rm_datelogic_calendar_day_of_year(int64_t year, int64_t month, int64_t day, int64_t *out, rm_datelogic_detail *detail);

/* `compare::compare_fields`: each side is `length` values of year, month, day, hour, minute, */
/* second. Writes -1, 0 or 1. */
int32_t rm_datelogic_compare_compare_fields(const int64_t *left, size_t left_length, const int64_t *right, size_t right_length, int32_t *out, rm_datelogic_detail *detail);

/* `WeekRules::weeks_in_year`. `rule_kind` is 0 (January N), 1 (weekday N of January) or 2 (first */
/* weekday); `rule_n` is the N. */
int32_t rm_datelogic_week_weeks_in_year(int32_t first_weekday, int32_t rule_kind, int32_t rule_n, int64_t year, int64_t *out, rm_datelogic_detail *detail);

/* `WeekRules::week_pair`: writes week year and week. */
int32_t rm_datelogic_week_week_pair(int32_t first_weekday, int32_t rule_kind, int32_t rule_n, int64_t year, int64_t month, int64_t day, int64_t *out_week_year, int64_t *out_week, rm_datelogic_detail *detail);

/* `WeekRules::week_start`: writes the date of the first day of the week (at 00:00:00). */
int32_t rm_datelogic_week_week_start(int32_t first_weekday, int32_t rule_kind, int32_t rule_n, int64_t week_year, int64_t week, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `arithmetic::add_fields`: adds (or, with `subtract` not 0, subtracts) a difference. */
int32_t rm_datelogic_arithmetic_add_fields(const rm_datelogic_datetime *value, const rm_datelogic_difference *difference, int32_t subtract, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `Instant::parse_shown_utc`: reads `YYYY-MM-DD HH:MM:SS Etc/UTC`. */
int32_t rm_datelogic_instant_parse_shown_utc(const uint8_t *text, size_t text_length, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* Writes the shown form `YYYY-MM-DD HH:MM:SS Etc/UTC` of a value (a helper of the C library). */
int32_t rm_datelogic_instant_format_shown_utc(const rm_datelogic_datetime *value, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* Makes a settings handle (fixed defaults: English, UTC, working day 09:00 to 17:00). Free it */
/* with `rm_datelogic_settings_context_free`. */
int32_t rm_datelogic_settings_context_new(rm_datelogic_settings * *out, rm_datelogic_detail *detail);

/* Frees a settings handle. */
int32_t rm_datelogic_settings_context_free(rm_datelogic_settings *handle, rm_datelogic_detail *detail);

/* Sets the language (English name or code, for example `French`). */
int32_t rm_datelogic_settings_set_language(rm_datelogic_settings *handle, const uint8_t *text, size_t text_length, rm_datelogic_detail *detail);

/* Sets the numeric date order: not 0 for month first (US), 0 for day first. */
int32_t rm_datelogic_settings_set_date_order(rm_datelogic_settings *handle, int32_t us_order, rm_datelogic_detail *detail);

/* Adds a holiday: a date text and a name. */
int32_t rm_datelogic_settings_context_add_holiday(rm_datelogic_settings *handle, const uint8_t *date, size_t date_length, const uint8_t *name, size_t name_length, rm_datelogic_detail *detail);

/* Sets the working day, in seconds from midnight (0 to 86399, start before end). */
int32_t rm_datelogic_settings_set_working_day(rm_datelogic_settings *handle, int32_t start_seconds, int32_t end_seconds, rm_datelogic_detail *detail);

/* `parse::parse_date_text`: reads a date text (also relative words) in the language and date */
/* order of the settings. `today` is the present date, an argument. Writes the date at 00:00:00, */
/* or at 23:59:59 for a text that means the end of the day. */
int32_t rm_datelogic_parse_parse_date_text(const rm_datelogic_settings *handle, const uint8_t *text, size_t text_length, const rm_datelogic_datetime *today, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `format::render`: writes a date-time (in UTC) by a pattern, in the language of the settings. */
int32_t rm_datelogic_format_render(const rm_datelogic_settings *handle, const rm_datelogic_datetime *value, const uint8_t *pattern, size_t pattern_length, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `working::step`: moves a date-time by `days` working days (the working week and holidays of */
/* the settings), forward or, with `backward` not 0, backward. */
int32_t rm_datelogic_working_step(const rm_datelogic_settings *handle, const rm_datelogic_datetime *value, int64_t days, int32_t backward, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* Makes an empty recurrence handle. Free it with `rm_datelogic_recurrence_recurrence_free`. */
int32_t rm_datelogic_recurrence_recurrence_new(rm_datelogic_recurrence * *out, rm_datelogic_detail *detail);

/* Frees a recurrence handle. */
int32_t rm_datelogic_recurrence_recurrence_free(rm_datelogic_recurrence *handle, rm_datelogic_detail *detail);

/* `Recurrence::set_frequency`: sets the frequency text. `now` is the present time, an argument. */
int32_t rm_datelogic_recurrence_recurrence_set_frequency(rm_datelogic_recurrence *handle, const rm_datelogic_settings *settings, const rm_datelogic_datetime *now, const uint8_t *text, size_t text_length, rm_datelogic_detail *detail);

/* `Recurrence::set_field` for the anchor. */
int32_t rm_datelogic_recurrence_set_anchor(rm_datelogic_recurrence *handle, const rm_datelogic_datetime *value, rm_datelogic_detail *detail);

/* `Recurrence::set_field` for the lower bound. */
int32_t rm_datelogic_recurrence_set_lower(rm_datelogic_recurrence *handle, const rm_datelogic_datetime *value, rm_datelogic_detail *detail);

/* `Recurrence::set_field` for the upper bound. */
int32_t rm_datelogic_recurrence_set_upper(rm_datelogic_recurrence *handle, const rm_datelogic_datetime *value, rm_datelogic_detail *detail);

/* `Recurrence::dates` between `low` and `high`. Writes the dates to `out` (`capacity` values) */
/* and their number to `needed`; with too small a capacity nothing is written. */
int32_t rm_datelogic_recurrence_recurrence_dates(const rm_datelogic_recurrence *handle, const rm_datelogic_settings *settings, const rm_datelogic_datetime *now, const rm_datelogic_datetime *low, const rm_datelogic_datetime *high, rm_datelogic_datetime *out, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `working::is_working_time`: writes 1 when the date-time is in the working week and the working */
/* hours of the settings and no holiday. The calendar is built for the date-time. */
int32_t rm_datelogic_working_is_working_time(const rm_datelogic_settings *handle, const rm_datelogic_datetime *value, int32_t *out, rm_datelogic_detail *detail);

/* `working::nearest`: writes the nearest working day; `later` not 0 prefers the later day. */
int32_t rm_datelogic_working_nearest(const rm_datelogic_settings *handle, const rm_datelogic_datetime *value, int32_t later, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `business_arith::add_business_in`: like `rm_datelogic_arithmetic_add_business`, with the */
/* holidays and the working week of the settings. */
int32_t rm_datelogic_business_arith_add_business_in(const rm_datelogic_settings *handle, const rm_datelogic_datetime *value, const rm_datelogic_difference *difference, int32_t kind, int32_t subtract, int64_t day_start, int64_t day_seconds, int64_t week_days, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `business_arith::invert_business_in`: the inverse of `add_business_in`. */
int32_t rm_datelogic_business_arith_invert_business_in(const rm_datelogic_settings *handle, const rm_datelogic_datetime *value, const rm_datelogic_difference *difference, int32_t kind, int64_t day_start, int64_t day_seconds, int64_t week_days, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `edge_calendar::civil_fields`: reads `Y-M-D` or `Y-M-D h:m:s`. */
int32_t rm_datelogic_edge_calendar_civil_fields(const uint8_t *text, size_t text_length, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `edge_calendar::weekday_name`: writes the English name of the weekday 1 to 7. */
int32_t rm_datelogic_edge_calendar_weekday_name(int64_t number, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `edge_calendar::weekday_number`: writes the number 1 to 7 of a weekday name. */
int32_t rm_datelogic_edge_calendar_weekday_number(const uint8_t *name, size_t name_length, int64_t *out, rm_datelogic_detail *detail);

/* `edge_calendar::shown`: writes the date, and with `with_clock` not 0 the clock. */
int32_t rm_datelogic_edge_calendar_shown(const rm_datelogic_datetime *value, int32_t with_clock, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `edge_calendar::ordinal_date`: `found` is 0 when there is no such day; `has_fraction` is 1 */
/* when the day number has a fraction. */
int32_t rm_datelogic_edge_calendar_ordinal_date(int64_t year, f64 day, rm_datelogic_datetime *out, int32_t *found, int32_t *has_fraction, rm_datelogic_detail *detail);

/* `edge_calendar::numbered_day`: `found` is 0 when the number has no date. */
int32_t rm_datelogic_edge_calendar_numbered_day(int64_t number, rm_datelogic_datetime *out, int32_t *found, rm_datelogic_detail *detail);

/* `edge_calendar::numbered_weekday`: `found` is 0 when there is no such day. */
int32_t rm_datelogic_edge_calendar_numbered_weekday(int64_t year, int64_t month, int64_t weekday, int64_t occurrence, rm_datelogic_datetime *out, int32_t *found, rm_datelogic_detail *detail);

/* `edge_calendar::week_text`: writes `<week year> week <week>`. */
int32_t rm_datelogic_edge_calendar_week_text(int32_t first_weekday, int32_t rule_kind, int32_t rule_n, const rm_datelogic_datetime *value, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `edge_calendar::week_start_fields`: writes the first day of a week at 00:00:00. */
int32_t rm_datelogic_edge_calendar_week_start_fields(int32_t first_weekday, int32_t rule_kind, int32_t rule_n, int64_t year, int64_t week, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `WeekOneRule::parse`: writes the `rule_kind` (0, 1 or 2) and `rule_n` of a rule name. */
int32_t rm_datelogic_week_weekonerule_parse(const uint8_t *text, size_t text_length, int32_t *out_kind, int32_t *out_n, rm_datelogic_detail *detail);

/* `WeekRules::week_year_start_number`: writes the day number of the first day of week one. */
int32_t rm_datelogic_week_weekrules_week_year_start_number(int32_t first_weekday, int32_t rule_kind, int32_t rule_n, int64_t year, int64_t *out, rm_datelogic_detail *detail);

/* `WeekRules::week_year_start`: writes the date of the first day of week one. */
int32_t rm_datelogic_week_weekrules_week_year_start(int32_t first_weekday, int32_t rule_kind, int32_t rule_n, int64_t year, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `WeekRules::week_in_calendar_year`: writes the week number in the calendar year. */
int32_t rm_datelogic_week_weekrules_week_in_calendar_year(int32_t first_weekday, int32_t rule_kind, int32_t rule_n, int64_t year, int64_t month, int64_t day, int64_t *out, rm_datelogic_detail *detail);

/* `arithmetic::add_interval`: the interval has the standard mode and the type `kind`. */
int32_t rm_datelogic_arithmetic_add_interval(const rm_datelogic_datetime *value, const rm_datelogic_difference *difference, int32_t kind, int32_t subtract, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `arithmetic::invert_interval`: the date that, with the interval added, gives `value`. */
int32_t rm_datelogic_arithmetic_invert_interval(const rm_datelogic_datetime *value, const rm_datelogic_difference *difference, int32_t kind, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `arithmetic::add_business`: the interval has the business mode. */
int32_t rm_datelogic_arithmetic_add_business(const rm_datelogic_datetime *value, const rm_datelogic_difference *difference, int32_t kind, int32_t subtract, int64_t day_start, int64_t day_seconds, int64_t week_days, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `arithmetic::invert_business`: the business-time inverse of `add_business`. */
int32_t rm_datelogic_arithmetic_invert_business(const rm_datelogic_datetime *value, const rm_datelogic_difference *difference, int32_t kind, int64_t day_start, int64_t day_seconds, int64_t week_days, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `CalcMode::from_name`: writes 0 exact, 1 semi, 2 approx, 3 business, 4 bsemi, 5 bapprox, or */
/* -1 for an unknown name. */
int32_t rm_datelogic_arithmetic_calcmode_from_name(const uint8_t *name, size_t name_length, int32_t *out, rm_datelogic_detail *detail);

/* `arithmetic::difference`: `calc_mode` is the number of `CalcMode::from_name`. Writes the */
/* fields and the mode (0 or 1) of the interval. */
int32_t rm_datelogic_arithmetic_difference(const rm_datelogic_datetime *from, const rm_datelogic_datetime *to, int32_t calc_mode, int64_t day_start, int64_t day_seconds, int64_t week_days, rm_datelogic_difference *out, int32_t *out_mode, rm_datelogic_detail *detail);

/* `arithmetic::check_size`: status OK when no field is too large. */
int32_t rm_datelogic_arithmetic_check_size(const rm_datelogic_difference *difference, int32_t kind, rm_datelogic_detail *detail);

/* `arithmetic::range_interrupts`: writes 1 or 0. */
int32_t rm_datelogic_arithmetic_range_interrupts(const rm_datelogic_difference *difference, int32_t kind, int32_t subtract, int32_t *out, rm_datelogic_detail *detail);

/* `arithmetic::civil`: the calculation of a function name on two texts; writes the text. */
int32_t rm_datelogic_arithmetic_civil(const uint8_t *function, size_t function_length, const uint8_t *left, size_t left_length, const uint8_t *right, size_t right_length, int32_t subtract, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `compare::compare_durations`: writes -1, 0 or 1. */
int32_t rm_datelogic_compare_compare_durations(const rm_datelogic_difference *left, const rm_datelogic_difference *right, int32_t mode, int32_t kind, int64_t day_seconds, int64_t week_days, int32_t *out, rm_datelogic_detail *detail);

/* `compare::compare_texts`: reads both texts with the settings and its language; writes -1, 0 */
/* or 1. */
int32_t rm_datelogic_compare_compare_texts(const uint8_t *left, size_t left_length, const uint8_t *right, size_t right_length, const rm_datelogic_settings *settings, int32_t *out, rm_datelogic_detail *detail);

/* `Calc::from_name`: writes 0 exact, 1 semi, 2 approx, or -1 for an unknown name. */
int32_t rm_datelogic_interval_calc_from_name(const uint8_t *name, size_t name_length, int32_t *out, rm_datelogic_detail *detail);

/* `Mode::name`: writes `standard` or `business`. */
int32_t rm_datelogic_interval_mode_name(int32_t mode, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `Kind::name`: writes the name of the type 0 to 3. */
int32_t rm_datelogic_interval_kind_name(int32_t kind, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `Kind::from_name`: writes the type 0 to 3 of a name, or -1 for an unknown name. */
int32_t rm_datelogic_interval_kind_from_name(const uint8_t *name, size_t name_length, int32_t *out, rm_datelogic_detail *detail);

/* `Interval::field_text`: writes the seven fields as text. */
int32_t rm_datelogic_interval_interval_field_text(const rm_datelogic_difference *difference, int32_t mode, int32_t kind, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `Interval::text`: writes the text of the interval. */
int32_t rm_datelogic_interval_interval_text(const rm_datelogic_difference *difference, int32_t mode, int32_t kind, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `Interval::text_carry`: writes the text of the interval with a carried sign. */
int32_t rm_datelogic_interval_interval_text_carry(const rm_datelogic_difference *difference, int32_t mode, int32_t kind, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `Interval::normalized`: writes the normalized fields. */
int32_t rm_datelogic_interval_interval_normalized(const rm_datelogic_difference *difference, int32_t mode, int32_t kind, int64_t day_seconds, int64_t week_days, rm_datelogic_difference *out, rm_datelogic_detail *detail);

/* `Interval::length_seconds`: writes the length; a length that does not fit in 64 bits gives a */
/* typed error. */
int32_t rm_datelogic_interval_interval_length_seconds(const rm_datelogic_difference *difference, int32_t mode, int32_t kind, int64_t day_seconds, int64_t week_days, int64_t *out, rm_datelogic_detail *detail);

/* `Interval::convert`: writes the fields and the type of the converted interval. */
int32_t rm_datelogic_interval_interval_convert(const rm_datelogic_difference *difference, int32_t mode, int32_t kind, int32_t to_kind, int64_t day_seconds, int64_t week_days, rm_datelogic_difference *out, int32_t *out_kind, rm_datelogic_detail *detail);

/* `Interval::combine`: both intervals have the same mode and type; writes the fields. */
int32_t rm_datelogic_interval_interval_combine(const rm_datelogic_difference *left, const rm_datelogic_difference *right, int32_t mode, int32_t kind, int32_t subtract, int32_t normalize, int64_t day_seconds, int64_t week_days, rm_datelogic_difference *out, rm_datelogic_detail *detail);

/* `Interval::compare`: writes -1, 0 or 1. */
int32_t rm_datelogic_interval_interval_compare(const rm_datelogic_difference *left, const rm_datelogic_difference *right, int32_t mode, int32_t kind, int64_t day_seconds, int64_t week_days, int32_t *out, rm_datelogic_detail *detail);

/* `Interval::render`: writes the interval in a pattern. */
int32_t rm_datelogic_interval_interval_render(const rm_datelogic_difference *difference, int32_t mode, int32_t kind, const uint8_t *pattern, size_t pattern_length, int64_t day_seconds, int64_t week_days, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `Interval::render_with`: like `render`, with `calc` (0 exact, 1 semi, 2 approx) and `decimals`. */
int32_t rm_datelogic_interval_interval_render_with(const rm_datelogic_difference *difference, int32_t mode, int32_t kind, const uint8_t *pattern, size_t pattern_length, int64_t day_seconds, int64_t week_days, int32_t calc, size_t decimals, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `Interval::parse`: `mode_word` is the older mode word (empty for none); `kind` is -1 or a */
/* type to select. Writes the fields, the mode and the type. */
int32_t rm_datelogic_interval_interval_parse(const uint8_t *text, size_t text_length, const uint8_t *mode_word, size_t mode_word_length, int32_t no_normalize, int32_t kind, int64_t day_seconds, int64_t week_days, rm_datelogic_difference *out, int32_t *out_mode, int32_t *out_kind, rm_datelogic_detail *detail);

/* `Interval::parse_words`: like `parse`, with the words of the language of the settings. */
int32_t rm_datelogic_interval_interval_parse_words(const uint8_t *text, size_t text_length, const uint8_t *mode_word, size_t mode_word_length, int32_t no_normalize, int32_t kind, int64_t day_seconds, int64_t week_days, const rm_datelogic_settings *settings, rm_datelogic_difference *out, int32_t *out_mode, int32_t *out_kind, rm_datelogic_detail *detail);

/* `DateValue::from_civil`: makes a date value. `prefer_dst` not 0 takes the daylight-saving */
/* occurrence of a repeated wall-clock time. Free it with `rm_datelogic_date_set_datevalue_free`. */
int32_t rm_datelogic_date_set_datevalue_from_civil(const uint8_t *zone, size_t zone_length, const rm_datelogic_datetime *fields, int32_t prefer_dst, rm_datelogic_datevalue * *out, rm_datelogic_detail *detail);

/* `DateValue::from_utc`: makes a date value from seconds since 1970-01-01 00:00:00 UTC. */
int32_t rm_datelogic_date_set_datevalue_from_utc(const uint8_t *zone, size_t zone_length, int64_t utc, rm_datelogic_datevalue * *out, rm_datelogic_detail *detail);

/* `DateValue::in_zone`: makes the same instant in another zone. */
int32_t rm_datelogic_date_set_datevalue_in_zone(const rm_datelogic_datevalue *handle, const uint8_t *zone, size_t zone_length, rm_datelogic_datevalue * *out, rm_datelogic_detail *detail);

/* `DateValue::with_field`: makes a copy with one field changed. `has_flag` 0 means no flag. */
int32_t rm_datelogic_date_set_datevalue_with_field(const rm_datelogic_datevalue *handle, const uint8_t *field, size_t field_length, int64_t value, int32_t has_flag, int64_t flag, rm_datelogic_datevalue * *out, rm_datelogic_detail *detail);

/* `DateValue::with_field_text`: like `rm_datelogic_date_set_datevalue_with_field`, with the */
/* field read as text. */
int32_t rm_datelogic_date_set_datevalue_with_field_text(const rm_datelogic_datevalue *handle, const uint8_t *field, size_t field_length, int64_t value, int32_t has_flag, int64_t flag, rm_datelogic_datevalue * *out, rm_datelogic_detail *detail);

/* Frees a date value handle. */
int32_t rm_datelogic_date_set_datevalue_free(rm_datelogic_datevalue *handle, rm_datelogic_detail *detail);

/* `DateValue::zone`: writes the zone name. */
int32_t rm_datelogic_date_set_datevalue_zone(const rm_datelogic_datevalue *handle, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `DateValue::compact`: writes the compact text. */
int32_t rm_datelogic_date_set_datevalue_compact(const rm_datelogic_datevalue *handle, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `DateValue::fields`: writes the civil fields in the zone of the value. */
int32_t rm_datelogic_date_set_datevalue_fields(const rm_datelogic_datevalue *handle, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `DateValue::utc_fields`: writes the civil fields in UTC. */
int32_t rm_datelogic_date_set_datevalue_utc_fields(const rm_datelogic_datevalue *handle, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `DateValue::epoch_seconds`: writes seconds since 1970-01-01 00:00:00 UTC. */
int32_t rm_datelogic_date_set_datevalue_epoch_seconds(const rm_datelogic_datevalue *handle, int64_t *out, rm_datelogic_detail *detail);

/* `DateValue::fields_in`: writes the civil fields of the instant in another zone. */
int32_t rm_datelogic_date_set_datevalue_fields_in(const rm_datelogic_datevalue *handle, const uint8_t *zone, size_t zone_length, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* Makes a calendar handle from a copy of the settings. `now` is the present time, an argument. */
/* Free it with `rm_datelogic_business_calendar_free`. */
int32_t rm_datelogic_business_calendar_new(const handles::rm_datelogic_settings *settings, const rm_datelogic_datetime *now, rm_datelogic_business_calendar * *out, rm_datelogic_detail *detail);

/* Frees a calendar handle. */
int32_t rm_datelogic_business_calendar_free(rm_datelogic_business_calendar *handle, rm_datelogic_detail *detail);

/* `Calendar::hours`: writes the start and the end of the working day in seconds after midnight. */
int32_t rm_datelogic_business_calendar_hours(const rm_datelogic_business_calendar *handle, int64_t *start, int64_t *end, rm_datelogic_detail *detail);

/* `Calendar::len`: writes the number of usable holiday definitions. */
int32_t rm_datelogic_business_calendar_len(const rm_datelogic_business_calendar *handle, int64_t *out, rm_datelogic_detail *detail);

/* `Calendar::is_empty`: writes 1 or 0. */
int32_t rm_datelogic_business_calendar_is_empty(const rm_datelogic_business_calendar *handle, int32_t *out, rm_datelogic_detail *detail);

/* `Calendar::list`: writes the holidays of a year as text. One line per day: `YYYY-MM-DD`, then */
/* a tab and the names of the holidays, each after a tab. Lines end with a line feed. */
int32_t rm_datelogic_business_calendar_list(const rm_datelogic_business_calendar *handle, int64_t year, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `Calendar::labels_on`: writes the holiday names of a day (the date part of `value`), each */
/* followed by a line feed. */
int32_t rm_datelogic_business_calendar_labels_on(const rm_datelogic_business_calendar *handle, const rm_datelogic_datetime *value, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `Calendar::is_working_day`: writes 1 or 0 for the date part of `value`. */
int32_t rm_datelogic_business_calendar_is_working_day(const rm_datelogic_business_calendar *handle, const rm_datelogic_datetime *value, int32_t *out, rm_datelogic_detail *detail);

/* `Calendar::is_working_moment`: writes 1 or 0. `check_time` not 0 also checks the hours. */
int32_t rm_datelogic_business_calendar_is_working_moment(const rm_datelogic_business_calendar *handle, const rm_datelogic_datetime *value, int32_t check_time, int32_t *out, rm_datelogic_detail *detail);

/* `Calendar::next`: writes the working moment `offset` steps later. */
int32_t rm_datelogic_business_calendar_next(const rm_datelogic_business_calendar *handle, const rm_datelogic_datetime *value, uint32_t offset, int32_t check_time, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `Calendar::previous`: writes the working moment `offset` steps earlier. */
int32_t rm_datelogic_business_calendar_previous(const rm_datelogic_business_calendar *handle, const rm_datelogic_datetime *value, uint32_t offset, int32_t check_time, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `Calendar::nearest`: writes the nearest working moment. `later` is 1 for the later one, 0 for */
/* the earlier one and -1 for the setting of the calendar. */
int32_t rm_datelogic_business_calendar_nearest(const rm_datelogic_business_calendar *handle, const rm_datelogic_datetime *value, int32_t later, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `error::Error::from_code`: writes the number of the error that has this code. An unknown */
/* code gives `RM_DATELOGIC_ERROR` with reason 0. */
int32_t rm_datelogic_error_error_from_code(const uint8_t *code, size_t code_length, int32_t *out, rm_datelogic_detail *detail);

/* `encoding::is_known`: writes 1 or 0. */
int32_t rm_datelogic_encoding_is_known(const uint8_t *name, size_t name_length, int32_t *out, rm_datelogic_detail *detail);

/* `encoding::decode`: writes the UTF-8 text of the bytes. A name that is not known, or bytes */
/* that the encoding cannot decode, give `RM_DATELOGIC_INVALID_UTF8`. */
int32_t rm_datelogic_encoding_decode(const uint8_t *name, size_t name_length, const uint8_t *bytes, size_t bytes_length, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `encoding::auto_candidates`: writes the names of the candidates for a language, one per line. */
int32_t rm_datelogic_encoding_auto_candidates(const uint8_t *language, size_t language_length, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `language::WordTable::month_of` on the table of a language: writes 1 to 12, or 0 when the */
/* word is no month name. */
int32_t rm_datelogic_language_wordtable_month_of(const uint8_t *language, size_t language_length, const uint8_t *word, size_t word_length, int64_t *out, rm_datelogic_detail *detail);

/* `language::WordTable::weekday_of` on the table of a language: writes 1 (Monday) to 7, or 0. */
int32_t rm_datelogic_language_wordtable_weekday_of(const uint8_t *language, size_t language_length, const uint8_t *word, size_t word_length, int64_t *out, rm_datelogic_detail *detail);

/* `language::WordTable::ordinal` on the table of a language: writes the day number as the */
/* language writes it. */
int32_t rm_datelogic_language_wordtable_ordinal(const uint8_t *language, size_t language_length, int64_t number, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `language::WordTable::to_english` on the table of a language: writes the text as English */
/* words. `names` is 1 to change the month and weekday names too, 0 for the words only. */
int32_t rm_datelogic_language_wordtable_to_english(const uint8_t *language, size_t language_length, const uint8_t *text, size_t text_length, int32_t names, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `navigation::weekday_from_text` on the table of a language: writes 1 to 7, or 0 when the */
/* text names no weekday. */
int32_t rm_datelogic_navigation_weekday_from_text(const uint8_t *language, size_t language_length, const uint8_t *text, size_t text_length, int64_t *out, rm_datelogic_detail *detail);

/* `navigation::utc_seconds`: writes the seconds from 1970-01-01 00:00:00 UTC of a local */
/* date-time (the fields of `local`) in the named zone. */
int32_t rm_datelogic_navigation_utc_seconds(const uint8_t *zone, size_t zone_length, const rm_datelogic_datetime *local, int64_t *out, rm_datelogic_detail *detail);

/* `supplied::date_text_flags`: writes 2 flags (1 or 0) to `out`, an array of 2 `int32_t`. */
int32_t rm_datelogic_supplied_date_text_flags(const uint8_t *text, size_t text_length, int32_t *out, rm_datelogic_detail *detail);

/* `supplied::time_text_flags`: writes 3 flags (1 or 0) to `out`, an array of 3 `int32_t`. */
int32_t rm_datelogic_supplied_time_text_flags(const uint8_t *text, size_t text_length, int32_t *out, rm_datelogic_detail *detail);

/* `parse::short_year`: `rule_kind` 0 window of `rule_n` years, 1 present century, 2 century */
/* `rule_n`, 3 hundred years from year `rule_n`. */
int32_t rm_datelogic_parse_short_year(int64_t two_digits, int32_t rule_kind, int32_t rule_n, int64_t current_year, int64_t *out, rm_datelogic_detail *detail);

/* `parse::parse_iso_date`: writes the date at 00:00:00. `today` is the present date. */
int32_t rm_datelogic_parse_parse_iso_date(const uint8_t *text, size_t text_length, const rm_datelogic_datetime *today, int32_t rule_kind, int32_t rule_n, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `parse_text::read_time_text`: writes hour, minute and second to `out`, an array of 3 `int64_t`. */
int32_t rm_datelogic_parse_text_read_time_text(const uint8_t *text, size_t text_length, int64_t *out, rm_datelogic_detail *detail);

/* `pattern::parse_with_pattern`: writes the UTC seconds and the offset in seconds of the zone of */
/* the text. A pattern that is no regular expression gives `RM_DATELOGIC_ERROR` with reason */
/* `RM_DATELOGIC_PATTERN_INVALID_REGEX`; a text that does not match gives reason */
/* `RM_DATELOGIC_PATTERN_NO_MATCH`; any other error gives the number of the error. */
int32_t rm_datelogic_pattern_parse_with_pattern(const rm_datelogic_settings *handle, const uint8_t *pattern, size_t pattern_length, const uint8_t *text, size_t text_length, int64_t *out_utc, int64_t *out_offset, rm_datelogic_detail *detail);

/* `Recurrence::frequency_text`: the frequency text of the handle (empty when none is set). */
int32_t rm_datelogic_recurrence_recurrence_frequency_text(const rm_datelogic_recurrence *handle, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `Recurrence::describe`: the description of the recurrence. */
int32_t rm_datelogic_recurrence_recurrence_describe(const rm_datelogic_recurrence *handle, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `Recurrence::modifier_text`: the modifiers, joined with a comma. */
int32_t rm_datelogic_recurrence_recurrence_modifier_text(const rm_datelogic_recurrence *handle, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `Recurrence::nth`: the date number `n`. `found` is 1 and `out` is written, or `found` is 0 */
/* when there is no such date. `now` is the present time, an argument. */
int32_t rm_datelogic_recurrence_recurrence_nth(const rm_datelogic_recurrence *handle, const rm_datelogic_settings *settings, const rm_datelogic_datetime *now, int64_t n, rm_datelogic_datetime *out, int32_t *found, rm_datelogic_detail *detail);

/* `Frequency::parse`: returns status 0 when the text is a frequency, and the error otherwise. */
int32_t rm_datelogic_recurrence_frequency_parse(const uint8_t *text, size_t text_length, rm_datelogic_detail *detail);

/* `Frequency::text`: the standard form of a frequency text. */
int32_t rm_datelogic_recurrence_frequency_text(const uint8_t *text, size_t text_length, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `Frequency::is_fixed_date`: writes 1 or 0 for a frequency text. */
int32_t rm_datelogic_recurrence_frequency_is_fixed_date(const uint8_t *text, size_t text_length, int32_t *out, rm_datelogic_detail *detail);

/* `recurrence::shown`: the text `YYYY-MM-DD HH:MM:SS` of a date-time struct. */
int32_t rm_datelogic_recurrence_shown(const rm_datelogic_datetime *value, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `settings::Context::get`: the text of a setting by its name. */
int32_t rm_datelogic_settings_context_get(const rm_datelogic_settings *handle, const uint8_t *name, size_t name_length, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

/* `settings::Context::first_weekday`: writes the number 1 to 7. */
int32_t rm_datelogic_settings_context_first_weekday(const rm_datelogic_settings *handle, int32_t *out, rm_datelogic_detail *detail);

/* `settings::Context::us_order`: writes 1 or 0. */
int32_t rm_datelogic_settings_context_us_order(const rm_datelogic_settings *handle, int32_t *out, rm_datelogic_detail *detail);

/* `settings::Context::all_hours`: writes 1 or 0. */
int32_t rm_datelogic_settings_context_all_hours(const rm_datelogic_settings *handle, int32_t *out, rm_datelogic_detail *detail);

/* `settings::Context::nearest_prefers_later`: writes 1 or 0. */
int32_t rm_datelogic_settings_context_nearest_prefers_later(const rm_datelogic_settings *handle, int32_t *out, rm_datelogic_detail *detail);

/* `zone_events::seconds_of`: the local seconds of a date-time struct. */
int32_t rm_datelogic_zone_events_seconds_of(const rm_datelogic_datetime *value, int64_t *out, rm_datelogic_detail *detail);

/* `zone_events::fields_from`: the date-time struct of local seconds. */
int32_t rm_datelogic_zone_events_fields_from(int64_t seconds, rm_datelogic_datetime *out, rm_datelogic_detail *detail);

/* `text_session::shown`: the text `YYYY-MM-DD hh:mm:ss` of a date-time struct. */
int32_t rm_datelogic_text_session_shown(const rm_datelogic_datetime *value, uint8_t *buffer, size_t capacity, size_t *needed, rm_datelogic_detail *detail);

#ifdef __cplusplus
}
#endif

#endif

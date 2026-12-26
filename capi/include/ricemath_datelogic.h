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

#ifdef __cplusplus
}
#endif

#endif

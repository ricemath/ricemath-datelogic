# The C library

`ricemath-datelogic` has a C library. It is the workspace crate `ricemath-datelogic-capi` in `capi/`.
The header is `capi/include/ricemath_datelogic.h`. The tool `tools/gen_capi.py` writes it; do not edit it.

## What it does

- Each function name starts with `rm_datelogic_`. Each function gives an `int32_t` status and writes a detail struct.
- Text in is a pointer and a length. It is UTF-8. A zero byte is not necessary.
- Text out is a buffer of the caller, its length, and the necessary length. A buffer that is too small gives the status `RM_DATELOGIC_BUFFER_TOO_SMALL`. The function writes nothing past the end.
- No function gives memory that the caller must free, except the opaque handles. Free each handle with its `_free` function.
- A date-time value is the plain struct `rm_datelogic_datetime`. A difference is the plain struct `rm_datelogic_difference`.
- Settings, a recurrence, a date value and a business calendar are opaque handles with `_new`, `_free` and setters.
- A null pointer gives a status, never a crash. No panic goes across the boundary.
- The present time is an argument. The library does not read a clock, a file or the environment.
- Many threads may read the same handle. A setter or `_free` needs exclusive access.

## Build

```sh
cargo build -p ricemath-datelogic-capi
cc -Wall -Wextra -Werror -Icapi/include example.c \
   target/debug/libricemath_datelogic_capi.a -lpthread -ldl -lm -o example
```

Use `--release` and `target/release` for an optimized library. The crate also builds a shared library.
The gate (`tools/check_c_api.sh`) compiles, links and runs the example, and compares its output with the block below.

## Example

The code of this block is `capi/tests/example.c`. The gate compares the two texts.

```c
/* The complete example of docs/c-api.md. The gate compiles, runs and compares it. */
#include <stdio.h>
#include <string.h>

#include "ricemath_datelogic.h"

int main(void) {
    rm_datelogic_detail detail;
    int64_t number = 0;
    int64_t weekday = 0;
    int64_t epoch = 0;
    rm_datelogic_datetime value;
    uint8_t text[64];
    size_t needed = 0;
    int32_t status;

    /* A plain function: the day number and the weekday of 2040-02-29. */
    status = rm_datelogic_calendar_day_number(2040, 2, 29, &number, &detail);
    printf("day_number status=%d value=%lld\n", (int)status, (long long)number);
    status = rm_datelogic_calendar_weekday(2040, 2, 29, &weekday, &detail);
    printf("weekday status=%d value=%lld\n", (int)status, (long long)weekday);

    /* A date-time value: seconds since 1970 in, a plain struct, text out. */
    epoch = 2214749109LL;
    status = rm_datelogic_calendar_civil_from_epoch(epoch, &value, &detail);
    printf("civil status=%d %04lld-%02d-%02d %02d:%02d:%02d\n", (int)status, (long long)value.year,
           (int)value.month, (int)value.day, (int)value.hour, (int)value.minute, (int)value.second);
    status = rm_datelogic_instant_format_shown_utc(&value, text, sizeof text, &needed, &detail);
    printf("format status=%d needed=%zu text=%.*s\n", (int)status, needed, (int)needed, (const char *)text);

    /* Text in: the bytes and the length, no zero byte. */
    status = rm_datelogic_edge_calendar_weekday_number((const uint8_t *)"Friday", 6, &number, &detail);
    printf("weekday_number status=%d value=%lld\n", (int)status, (long long)number);

    /* A null pointer gives a status and the number of the argument. */
    status = rm_datelogic_calendar_day_number(2040, 2, 29, NULL, &detail);
    printf("null status=%d kind=%d argument=%d\n", (int)status, (int)detail.kind, (int)detail.argument);

    /* Bad UTF-8 gives its own status. */
    status = rm_datelogic_edge_calendar_weekday_number((const uint8_t *)"\xff\xfe", 2, &number, &detail);
    printf("bad_utf8 status=%d kind=%d argument=%d\n", (int)status, (int)detail.kind, (int)detail.argument);

    /* A short buffer gives its own status, the necessary length, and no write past the end. */
    {
        uint8_t small[8];
        memset(small, 'x', sizeof small);
        needed = 0;
        status = rm_datelogic_edge_calendar_weekday_name(5, small, 3, &needed, &detail);
        printf("short status=%d needed=%zu guard=%c%c%c%c%c\n", (int)status, needed, small[3], small[4],
               small[5], small[6], small[7]);
    }

    /* An opaque handle: new, use, free. */
    {
        rm_datelogic_settings *settings = NULL;
        status = rm_datelogic_settings_context_new(&settings, &detail);
        printf("settings_new status=%d handle=%s\n", (int)status, settings != NULL ? "yes" : "no");
        status = rm_datelogic_settings_context_free(settings, &detail);
        printf("settings_free status=%d\n", (int)status);
    }
    return 0;
}
```

## Output

```text
day_number status=0 value=744789
weekday status=0 value=3
civil status=0 2040-03-07 16:05:09
format status=0 needed=27 text=2040-03-07 16:05:09 Etc/UTC
weekday_number status=0 value=5
null status=1 kind=1 argument=3
bad_utf8 status=2 kind=2 argument=0
short status=3 needed=6 guard=xxxxx
settings_new status=0 handle=yes
settings_free status=0
```

## How to read an error

A function gives one of these statuses. It writes the same number to `detail->kind`.

| Status | Value | Meaning |
| --- | --- | --- |
| `RM_DATELOGIC_OK` | 0 | The call worked. |
| `RM_DATELOGIC_NULL_POINTER` | 1 | A pointer argument was null. `detail->argument` is the number of the argument, from 0. |
| `RM_DATELOGIC_INVALID_UTF8` | 2 | Text in is not UTF-8. `detail->argument` is the number of the text argument. |
| `RM_DATELOGIC_BUFFER_TOO_SMALL` | 3 | The buffer is too small. `*needed` is the necessary length. Nothing is written past the end. |
| `RM_DATELOGIC_ERROR` | 4 | The library gave a typed error. `detail->reason` is the number of the error. |
| `RM_DATELOGIC_PANIC` | 5 | A panic was caught inside the library. |

`argument` is -1 and `reason` is 0 when they do not apply.

## Functions

Each function is in `capi/include/ricemath_datelogic.h` with its full signature.
The gate fails when a function of the header is not in this list.

- `rm_datelogic_calendar_is_leap_year`: `calendar::is_leap_year`: writes 1 or 0.
- `rm_datelogic_calendar_days_in_year`: `calendar::days_in_year`.
- `rm_datelogic_calendar_days_in_month`: `calendar::days_in_month`.
- `rm_datelogic_calendar_day_number`: `calendar::day_number`.
- `rm_datelogic_calendar_date_of_day_number`: `calendar::date_of_day_number`: writes year, month and day to `out` (a date-time at 00:00:00).
- `rm_datelogic_calendar_days_in_all_months`: `calendar::days_in_all_months`: writes 12 lengths to `out` (an array of 12 `uint32_t`).
- `rm_datelogic_calendar_expand_short_year`: `calendar::expand_short_year`.
- `rm_datelogic_calendar_date_of_ordinal`: `calendar::date_of_ordinal`: writes month and day.
- `rm_datelogic_calendar_nth_weekday`: `calendar::nth_weekday`: `month` 0 means no month (the whole year). Writes `out_found` 1 and the date, or `out_found` 0 when the weekday does not exist.
- `rm_datelogic_calendar_weekday`: `calendar::weekday`: 1 (Monday) to 7 (Sunday).
- `rm_datelogic_calendar_epoch_seconds`: `calendar::epoch_seconds` (and `Instant::epoch_seconds`): the value must be in UTC.
- `rm_datelogic_calendar_civil_from_epoch`: `calendar::civil_from_epoch` (and `Instant::from_epoch_seconds`, `Instant::utc_fields`).
- `rm_datelogic_calendar_is_valid_date_time`: `calendar::is_valid_date_time`: writes 1 or 0.
- `rm_datelogic_calendar_is_valid_clock`: `calendar::is_valid_clock`: writes 1 or 0.
- `rm_datelogic_calendar_day_of_year`: `calendar::day_of_year`.
- `rm_datelogic_compare_compare_fields`: `compare::compare_fields`: each side is `length` values of year, month, day, hour, minute, second. Writes -1, 0 or 1.
- `rm_datelogic_week_weeks_in_year`: `WeekRules::weeks_in_year`. `rule_kind` is 0 (January N), 1 (weekday N of January) or 2 (first weekday); `rule_n` is the N.
- `rm_datelogic_week_week_pair`: `WeekRules::week_pair`: writes week year and week.
- `rm_datelogic_week_week_start`: `WeekRules::week_start`: writes the date of the first day of the week (at 00:00:00).
- `rm_datelogic_arithmetic_add_fields`: `arithmetic::add_fields`: adds (or, with `subtract` not 0, subtracts) a difference.
- `rm_datelogic_instant_parse_shown_utc`: `Instant::parse_shown_utc`: reads `YYYY-MM-DD HH:MM:SS Etc/UTC`.
- `rm_datelogic_instant_format_shown_utc`: Writes the shown form `YYYY-MM-DD HH:MM:SS Etc/UTC` of a value (a helper of the C library).
- `rm_datelogic_settings_context_new`: Makes a settings handle (fixed defaults: English, UTC, working day 09:00 to 17:00). Free it with `rm_datelogic_settings_context_free`.
- `rm_datelogic_settings_context_free`: Frees a settings handle.
- `rm_datelogic_settings_set_language`: Sets the language (English name or code, for example `French`).
- `rm_datelogic_settings_set_date_order`: Sets the numeric date order: not 0 for month first (US), 0 for day first.
- `rm_datelogic_settings_context_add_holiday`: Adds a holiday: a date text and a name.
- `rm_datelogic_settings_set_working_day`: Sets the working day, in seconds from midnight (0 to 86399, start before end).
- `rm_datelogic_parse_parse_date_text`: `parse::parse_date_text`: reads a date text (also relative words) in the language and date order of the settings. `today` is the present date, an argument. Writes the date at 00:00:00, or at 23:59:59 for a text that means the end of the day.
- `rm_datelogic_format_render`: `format::render`: writes a date-time (in UTC) by a pattern, in the language of the settings.
- `rm_datelogic_working_step`: `working::step`: moves a date-time by `days` working days (the working week and holidays of the settings), forward or, with `backward` not 0, backward.
- `rm_datelogic_recurrence_recurrence_new`: Makes an empty recurrence handle. Free it with `rm_datelogic_recurrence_recurrence_free`.
- `rm_datelogic_recurrence_recurrence_free`: Frees a recurrence handle.
- `rm_datelogic_recurrence_recurrence_set_frequency`: `Recurrence::set_frequency`: sets the frequency text. `now` is the present time, an argument.
- `rm_datelogic_recurrence_set_anchor`: `Recurrence::set_field` for the anchor.
- `rm_datelogic_recurrence_set_lower`: `Recurrence::set_field` for the lower bound.
- `rm_datelogic_recurrence_set_upper`: `Recurrence::set_field` for the upper bound.
- `rm_datelogic_recurrence_recurrence_dates`: `Recurrence::dates` between `low` and `high`. Writes the dates to `out` (`capacity` values) and their number to `needed`; with too small a capacity nothing is written.
- `rm_datelogic_working_is_working_time`: `working::is_working_time`: writes 1 when the date-time is in the working week and the working hours of the settings and no holiday. The calendar is built for the date-time.
- `rm_datelogic_working_nearest`: `working::nearest`: writes the nearest working day; `later` not 0 prefers the later day.
- `rm_datelogic_business_arith_add_business_in`: `business_arith::add_business_in`: like `rm_datelogic_arithmetic_add_business`, with the holidays and the working week of the settings.
- `rm_datelogic_business_arith_invert_business_in`: `business_arith::invert_business_in`: the inverse of `add_business_in`.
- `rm_datelogic_edge_calendar_civil_fields`: `edge_calendar::civil_fields`: reads `Y-M-D` or `Y-M-D h:m:s`.
- `rm_datelogic_edge_calendar_weekday_name`: `edge_calendar::weekday_name`: writes the English name of the weekday 1 to 7.
- `rm_datelogic_edge_calendar_weekday_number`: `edge_calendar::weekday_number`: writes the number 1 to 7 of a weekday name.
- `rm_datelogic_edge_calendar_shown`: `edge_calendar::shown`: writes the date, and with `with_clock` not 0 the clock.
- `rm_datelogic_edge_calendar_ordinal_date`: `edge_calendar::ordinal_date`: `found` is 0 when there is no such day; `has_fraction` is 1 when the day number has a fraction.
- `rm_datelogic_edge_calendar_numbered_day`: `edge_calendar::numbered_day`: `found` is 0 when the number has no date.
- `rm_datelogic_edge_calendar_numbered_weekday`: `edge_calendar::numbered_weekday`: `found` is 0 when there is no such day.
- `rm_datelogic_edge_calendar_week_text`: `edge_calendar::week_text`: writes `<week year> week <week>`.
- `rm_datelogic_edge_calendar_week_start_fields`: `edge_calendar::week_start_fields`: writes the first day of a week at 00:00:00.
- `rm_datelogic_week_weekonerule_parse`: `WeekOneRule::parse`: writes the `rule_kind` (0, 1 or 2) and `rule_n` of a rule name.
- `rm_datelogic_week_weekrules_week_year_start_number`: `WeekRules::week_year_start_number`: writes the day number of the first day of week one.
- `rm_datelogic_week_weekrules_week_year_start`: `WeekRules::week_year_start`: writes the date of the first day of week one.
- `rm_datelogic_week_weekrules_week_in_calendar_year`: `WeekRules::week_in_calendar_year`: writes the week number in the calendar year.
- `rm_datelogic_arithmetic_add_interval`: `arithmetic::add_interval`: the interval has the standard mode and the type `kind`.
- `rm_datelogic_arithmetic_invert_interval`: `arithmetic::invert_interval`: the date that, with the interval added, gives `value`.
- `rm_datelogic_arithmetic_add_business`: `arithmetic::add_business`: the interval has the business mode.
- `rm_datelogic_arithmetic_invert_business`: `arithmetic::invert_business`: the business-time inverse of `add_business`.
- `rm_datelogic_arithmetic_calcmode_from_name`: `CalcMode::from_name`: writes 0 exact, 1 semi, 2 approx, 3 business, 4 bsemi, 5 bapprox, or -1 for an unknown name.
- `rm_datelogic_arithmetic_difference`: `arithmetic::difference`: `calc_mode` is the number of `CalcMode::from_name`. Writes the fields and the mode (0 or 1) of the interval.
- `rm_datelogic_arithmetic_check_size`: `arithmetic::check_size`: status OK when no field is too large.
- `rm_datelogic_arithmetic_range_interrupts`: `arithmetic::range_interrupts`: writes 1 or 0.
- `rm_datelogic_arithmetic_civil`: `arithmetic::civil`: the calculation of a function name on two texts; writes the text.
- `rm_datelogic_compare_compare_durations`: `compare::compare_durations`: writes -1, 0 or 1.
- `rm_datelogic_compare_compare_texts`: `compare::compare_texts`: reads both texts with the settings and its language; writes -1, 0 or 1.
- `rm_datelogic_interval_calc_from_name`: `Calc::from_name`: writes 0 exact, 1 semi, 2 approx, or -1 for an unknown name.
- `rm_datelogic_interval_mode_name`: `Mode::name`: writes `standard` or `business`.
- `rm_datelogic_interval_kind_name`: `Kind::name`: writes the name of the type 0 to 3.
- `rm_datelogic_interval_kind_from_name`: `Kind::from_name`: writes the type 0 to 3 of a name, or -1 for an unknown name.
- `rm_datelogic_interval_interval_field_text`: `Interval::field_text`: writes the seven fields as text.
- `rm_datelogic_interval_interval_text`: `Interval::text`: writes the text of the interval.
- `rm_datelogic_interval_interval_text_carry`: `Interval::text_carry`: writes the text of the interval with a carried sign.
- `rm_datelogic_interval_interval_normalized`: `Interval::normalized`: writes the normalized fields.
- `rm_datelogic_interval_interval_length_seconds`: `Interval::length_seconds`: writes the length; a length that does not fit in 64 bits gives a typed error.
- `rm_datelogic_interval_interval_convert`: `Interval::convert`: writes the fields and the type of the converted interval.
- `rm_datelogic_interval_interval_combine`: `Interval::combine`: both intervals have the same mode and type; writes the fields.
- `rm_datelogic_interval_interval_compare`: `Interval::compare`: writes -1, 0 or 1.
- `rm_datelogic_interval_interval_render`: `Interval::render`: writes the interval in a pattern.
- `rm_datelogic_interval_interval_render_with`: `Interval::render_with`: like `render`, with `calc` (0 exact, 1 semi, 2 approx) and `decimals`.
- `rm_datelogic_interval_interval_parse`: `Interval::parse`: `mode_word` is the older mode word (empty for none); `kind` is -1 or a type to select. Writes the fields, the mode and the type.
- `rm_datelogic_interval_interval_parse_words`: `Interval::parse_words`: like `parse`, with the words of the language of the settings.
- `rm_datelogic_date_set_datevalue_from_civil`: `DateValue::from_civil`: makes a date value. `prefer_dst` not 0 takes the daylight-saving occurrence of a repeated wall-clock time. Free it with `rm_datelogic_date_set_datevalue_free`.
- `rm_datelogic_date_set_datevalue_from_utc`: `DateValue::from_utc`: makes a date value from seconds since 1970-01-01 00:00:00 UTC.
- `rm_datelogic_date_set_datevalue_in_zone`: `DateValue::in_zone`: makes the same instant in another zone.
- `rm_datelogic_date_set_datevalue_with_field`: `DateValue::with_field`: makes a copy with one field changed. `has_flag` 0 means no flag.
- `rm_datelogic_date_set_datevalue_with_field_text`: `DateValue::with_field_text`: like `rm_datelogic_date_set_datevalue_with_field`, with the field read as text.
- `rm_datelogic_date_set_datevalue_free`: Frees a date value handle.
- `rm_datelogic_date_set_datevalue_zone`: `DateValue::zone`: writes the zone name.
- `rm_datelogic_date_set_datevalue_compact`: `DateValue::compact`: writes the compact text.
- `rm_datelogic_date_set_datevalue_fields`: `DateValue::fields`: writes the civil fields in the zone of the value.
- `rm_datelogic_date_set_datevalue_utc_fields`: `DateValue::utc_fields`: writes the civil fields in UTC.
- `rm_datelogic_date_set_datevalue_epoch_seconds`: `DateValue::epoch_seconds`: writes seconds since 1970-01-01 00:00:00 UTC.
- `rm_datelogic_date_set_datevalue_fields_in`: `DateValue::fields_in`: writes the civil fields of the instant in another zone.
- `rm_datelogic_business_calendar_new`: Makes a calendar handle from a copy of the settings. `now` is the present time, an argument. Free it with `rm_datelogic_business_calendar_free`.
- `rm_datelogic_business_calendar_free`: Frees a calendar handle.
- `rm_datelogic_business_calendar_hours`: `Calendar::hours`: writes the start and the end of the working day in seconds after midnight.
- `rm_datelogic_business_calendar_len`: `Calendar::len`: writes the number of usable holiday definitions.
- `rm_datelogic_business_calendar_is_empty`: `Calendar::is_empty`: writes 1 or 0.
- `rm_datelogic_business_calendar_list`: `Calendar::list`: writes the holidays of a year as text. One line per day: `YYYY-MM-DD`, then a tab and the names of the holidays, each after a tab. Lines end with a line feed.
- `rm_datelogic_business_calendar_labels_on`: `Calendar::labels_on`: writes the holiday names of a day (the date part of `value`), each followed by a line feed.
- `rm_datelogic_business_calendar_is_working_day`: `Calendar::is_working_day`: writes 1 or 0 for the date part of `value`.
- `rm_datelogic_business_calendar_is_working_moment`: `Calendar::is_working_moment`: writes 1 or 0. `check_time` not 0 also checks the hours.
- `rm_datelogic_business_calendar_next`: `Calendar::next`: writes the working moment `offset` steps later.
- `rm_datelogic_business_calendar_previous`: `Calendar::previous`: writes the working moment `offset` steps earlier.
- `rm_datelogic_business_calendar_nearest`: `Calendar::nearest`: writes the nearest working moment. `later` is 1 for the later one, 0 for the earlier one and -1 for the setting of the calendar.
- `rm_datelogic_error_error_from_code`: `error::Error::from_code`: writes the number of the error that has this code. An unknown code gives `RM_DATELOGIC_ERROR` with reason 0.
- `rm_datelogic_encoding_is_known`: `encoding::is_known`: writes 1 or 0.
- `rm_datelogic_encoding_decode`: `encoding::decode`: writes the UTF-8 text of the bytes. A name that is not known, or bytes that the encoding cannot decode, give `RM_DATELOGIC_INVALID_UTF8`.
- `rm_datelogic_encoding_auto_candidates`: `encoding::auto_candidates`: writes the names of the candidates for a language, one per line.
- `rm_datelogic_language_wordtable_month_of`: `language::WordTable::month_of` on the table of a language: writes 1 to 12, or 0 when the word is no month name.
- `rm_datelogic_language_wordtable_weekday_of`: `language::WordTable::weekday_of` on the table of a language: writes 1 (Monday) to 7, or 0.
- `rm_datelogic_language_wordtable_ordinal`: `language::WordTable::ordinal` on the table of a language: writes the day number as the language writes it.
- `rm_datelogic_language_wordtable_to_english`: `language::WordTable::to_english` on the table of a language: writes the text as English words. `names` is 1 to change the month and weekday names too, 0 for the words only.
- `rm_datelogic_navigation_weekday_from_text`: `navigation::weekday_from_text` on the table of a language: writes 1 to 7, or 0 when the text names no weekday.
- `rm_datelogic_navigation_utc_seconds`: `navigation::utc_seconds`: writes the seconds from 1970-01-01 00:00:00 UTC of a local date-time (the fields of `local`) in the named zone.
- `rm_datelogic_supplied_date_text_flags`: `supplied::date_text_flags`: writes 2 flags (1 or 0) to `out`, an array of 2 `int32_t`.
- `rm_datelogic_supplied_time_text_flags`: `supplied::time_text_flags`: writes 3 flags (1 or 0) to `out`, an array of 3 `int32_t`.
- `rm_datelogic_parse_short_year`: `parse::short_year`: `rule_kind` 0 window of `rule_n` years, 1 present century, 2 century `rule_n`, 3 hundred years from year `rule_n`.
- `rm_datelogic_parse_parse_iso_date`: `parse::parse_iso_date`: writes the date at 00:00:00. `today` is the present date.
- `rm_datelogic_parse_text_read_time_text`: `parse_text::read_time_text`: writes hour, minute and second to `out`, an array of 3 `int64_t`.
- `rm_datelogic_pattern_parse_with_pattern`: `pattern::parse_with_pattern`: writes the UTC seconds and the offset in seconds of the zone of the text. A pattern that is no regular expression gives `RM_DATELOGIC_ERROR` with reason `RM_DATELOGIC_PATTERN_INVALID_REGEX`; a text that does not match gives reason `RM_DATELOGIC_PATTERN_NO_MATCH`; any other error gives the number of the error.
- `rm_datelogic_recurrence_recurrence_frequency_text`: `Recurrence::frequency_text`: the frequency text of the handle (empty when none is set).
- `rm_datelogic_recurrence_recurrence_describe`: `Recurrence::describe`: the description of the recurrence.
- `rm_datelogic_recurrence_recurrence_modifier_text`: `Recurrence::modifier_text`: the modifiers, joined with a comma.
- `rm_datelogic_recurrence_recurrence_nth`: `Recurrence::nth`: the date number `n`. `found` is 1 and `out` is written, or `found` is 0 when there is no such date. `now` is the present time, an argument.
- `rm_datelogic_recurrence_frequency_parse`: `Frequency::parse`: returns status 0 when the text is a frequency, and the error otherwise.
- `rm_datelogic_recurrence_frequency_text`: `Frequency::text`: the standard form of a frequency text.
- `rm_datelogic_recurrence_frequency_is_fixed_date`: `Frequency::is_fixed_date`: writes 1 or 0 for a frequency text.
- `rm_datelogic_recurrence_shown`: `recurrence::shown`: the text `YYYY-MM-DD HH:MM:SS` of a date-time struct.
- `rm_datelogic_settings_context_get`: `settings::Context::get`: the text of a setting by its name.
- `rm_datelogic_settings_context_first_weekday`: `settings::Context::first_weekday`: writes the number 1 to 7.
- `rm_datelogic_settings_context_us_order`: `settings::Context::us_order`: writes 1 or 0.
- `rm_datelogic_settings_context_all_hours`: `settings::Context::all_hours`: writes 1 or 0.
- `rm_datelogic_settings_context_nearest_prefers_later`: `settings::Context::nearest_prefers_later`: writes 1 or 0.
- `rm_datelogic_zone_events_seconds_of`: `zone_events::seconds_of`: the local seconds of a date-time struct.
- `rm_datelogic_zone_events_fields_from`: `zone_events::fields_from`: the date-time struct of local seconds.
- `rm_datelogic_text_session_shown`: `text_session::shown`: the text `YYYY-MM-DD hh:mm:ss` of a date-time struct.

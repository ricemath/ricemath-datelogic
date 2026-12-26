# COBOL package for date logic

This package lets a COBOL program do date logic. It reads dates written in many forms and
languages, adds and subtracts intervals, finds the weekday of a date, counts business days, and
lists dates that repeat. A COBOL program calls the functions of the C library of ricemath-datelogic
directly with `CALL "rm_datelogic_..."`. The package has the copybooks that give the C structs and
the codes to COBOL. It has no date logic of its own and no wrapper function.

## Install from the source folder

You need GnuCOBOL 3.2 or newer (`cobc`), a Rust toolchain, and a C linker. Run these commands in the
repository.

```sh
cargo build --release -p ricemath-datelogic-capi
cobc -x -Wall -fstatic-call -I cobol/copy -o myprogram myprogram.cob \
    target/release/libricemath_datelogic_capi.a -lpthread -ldl -lm
```

Put the folder `cobol/copy` in the copybook path (`-I`) and use `COPY name.` in the program.
The option `-fstatic-call` links each `CALL "rm_datelogic_..."` to the library at link time.

## Example

The code of this block is `cobol/tests/example.cob`. The gate compiles and runs it, and compares the
output with the block below.

```cobol
      * The complete example of cobol/README.md. The gate compiles, runs
      * and compares it.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY rmstatus.
       COPY rmargs.
       COPY rmdetail REPLACING ==:P:== BY ==DET==.
       COPY rmdtime REPLACING ==:P:== BY ==TODAY==.
       COPY rmdtime REPLACING ==:P:== BY ==DATE1==.
       COPY rmdtime REPLACING ==:P:== BY ==DATE2==.
       COPY rmdiff REPLACING ==:P:== BY ==STEP==.
       COPY rmtext REPLACING ==:P:== BY ==SHOWN==.
       01  SETTINGS-HANDLE   USAGE POINTER.
       01  WS-WEEKDAY        BINARY-DOUBLE SIGNED.
       01  WS-TEXT           PIC X(12) VALUE "March 7 2040".
       01  WS-LANG           PIC X(2) VALUE "en".
       01  WS-KIND           BINARY-LONG VALUE 2.
       01  WS-SUBTRACT       BINARY-LONG VALUE 0.
       01  WS-LEN            BINARY-C-LONG UNSIGNED.
       PROCEDURE DIVISION.
       MAIN-PARA.
      * The present time is an argument: here 2040-02-29 12:00:00 UTC.
           MOVE 2040 TO TODAY-YEAR
           MOVE 2 TO TODAY-MONTH
           MOVE 29 TO TODAY-DAY
           MOVE 12 TO TODAY-HOUR
           CALL "rm_datelogic_settings_context_new" USING
               BY REFERENCE SETTINGS-HANDLE BY REFERENCE DET
               RETURNING RM-STATUS
           PERFORM CHECK
           MOVE 2 TO WS-LEN
           CALL "rm_datelogic_settings_set_language" USING
               BY VALUE SETTINGS-HANDLE BY REFERENCE WS-LANG
               BY VALUE WS-LEN BY REFERENCE DET RETURNING RM-STATUS
           PERFORM CHECK
           MOVE 12 TO WS-LEN
           CALL "rm_datelogic_parse_parse_date_text" USING
               BY VALUE SETTINGS-HANDLE BY REFERENCE WS-TEXT
               BY VALUE WS-LEN BY REFERENCE TODAY
               BY REFERENCE DATE1 BY REFERENCE DET RETURNING RM-STATUS
           PERFORM CHECK
           PERFORM SHOW-DATE1
           MOVE 1 TO STEP-MONTHS
           CALL "rm_datelogic_arithmetic_add_interval" USING
               BY REFERENCE DATE1 BY REFERENCE STEP
               BY VALUE WS-KIND BY VALUE WS-SUBTRACT
               BY REFERENCE DATE2 BY REFERENCE DET RETURNING RM-STATUS
           PERFORM CHECK
           PERFORM SHOW-DATE2
           CALL "rm_datelogic_calendar_weekday" USING
               BY VALUE TODAY-YEAR BY VALUE 2 BY VALUE 29
               BY REFERENCE WS-WEEKDAY BY REFERENCE DET
               RETURNING RM-STATUS
           PERFORM CHECK
           DISPLAY WS-WEEKDAY
      * An input that the library rejects: month 13.
           CALL "rm_datelogic_calendar_days_in_month" USING
               BY VALUE 2040 BY VALUE 13 BY REFERENCE RM-RESULT
               BY REFERENCE DET RETURNING RM-STATUS
           DISPLAY "status " RM-STATUS " kind " DET-KIND
               " argument " DET-ARG
           CALL "rm_datelogic_settings_context_free" USING
               BY VALUE SETTINGS-HANDLE BY REFERENCE DET
               RETURNING RM-STATUS
           STOP RUN.
       SHOW-DATE1.
           CALL "rm_datelogic_instant_format_shown_utc" USING
               BY REFERENCE DATE1 BY REFERENCE SHOWN-TEXT
               BY VALUE SHOWN-CAP BY REFERENCE SHOWN-NEEDED
               BY REFERENCE DET RETURNING RM-STATUS
           PERFORM CHECK
           DISPLAY SHOWN-TEXT (1:SHOWN-NEEDED).
       SHOW-DATE2.
           CALL "rm_datelogic_instant_format_shown_utc" USING
               BY REFERENCE DATE2 BY REFERENCE SHOWN-TEXT
               BY VALUE SHOWN-CAP BY REFERENCE SHOWN-NEEDED
               BY REFERENCE DET RETURNING RM-STATUS
           PERFORM CHECK
           DISPLAY SHOWN-TEXT (1:SHOWN-NEEDED).
       CHECK.
           IF RM-STATUS NOT = RM-OK
               DISPLAY "error: status " RM-STATUS " argument " DET-ARG
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF.
```

## Output

```text
2040-03-07 00:00:00 Etc/UTC
2040-04-07 00:00:00 Etc/UTC
+00000000000000000003
status +0000000004 kind +0000000004 argument -0000000001
```

## Copybooks

| Copybook | What it gives |
| --- | --- |
| `rmstatus.cpy` | The status codes `RM-OK`, `RM-NULL-POINTER`, `RM-INVALID-UTF8`, `RM-BUFFER-TOO-SMALL`, `RM-ERROR` and `RM-PANIC` |
| `rmdetail.cpy` | The detail struct: kind, argument and reason |
| `rmdtime.cpy` | The date-time struct: year, month, day, hour, minute, second, offset in seconds and zone index |
| `rmdiff.cpy` | The difference struct: years, months, weeks, days, hours, minutes and seconds |
| `rmtext.cpy` | A text buffer with its length fields: `TEXT`, `LEN`, `CAP` and `NEEDED` |
| `rmargs.cpy` | Working storage for the arguments of the calendar functions |

Use `COPY rmdtime REPLACING ==:P:== BY ==MYDATE==.` to name the group. The names of its fields start
with `MYDATE-`. The same holds for `rmdetail`, `rmdiff` and `rmtext`.

## Types

- A C `int64_t` is `BINARY-DOUBLE SIGNED`. A C `int32_t` is `BINARY-LONG SIGNED`.
- A C `size_t` is `BINARY-C-LONG UNSIGNED`. A C `double` is `COMP-2`.
- A number that the function reads is passed `BY VALUE`. A struct, a text and each output is passed
  `BY REFERENCE`.
- A handle (settings, recurrence, date value, business calendar) is a `USAGE POINTER`. Pass it
  `BY VALUE` to a function that reads it. Pass it `BY REFERENCE` to the `_new` function that makes
  it. Free it with its `_free` function.
- Text in is a field and its length: `BY REFERENCE TEXT BY VALUE LEN`. The text is UTF-8. It needs
  no zero byte.
- Text out is a field, its capacity (`BY VALUE`) and the necessary length (`BY REFERENCE`). Read
  the text with `FIELD (1:NEEDED)`.
- Use `CALL ... RETURNING` with a `BINARY-LONG` item to get the status of each call.

## Present time and settings

The present time is an argument of each function that needs it (`now` or `today`): give a date-time
group. A COBOL call has no argument that you can leave out, so the package never reads the clock of
the system. To use the clock of the system, read it with `FUNCTION CURRENT-DATE` and move its parts
to the date-time group.

Settings are a handle. Make it with `rm_datelogic_settings_context_new`. Set the language with
`rm_datelogic_settings_set_language` (for example `en` or `de`), the date order with
`rm_datelogic_settings_set_date_order`, holidays with `rm_datelogic_settings_context_add_holiday`
and the working day with `rm_datelogic_settings_set_working_day`.

## Errors

Each function gives a status in `RETURNING` and writes the detail struct. The process does not stop:
you can read the detail and call the next function.

- The status is `RM-OK` (0) when the call worked. Any other status is an error.
- `kind` of the detail is the status. `RM-NULL-POINTER` is a pointer that is null.
  `RM-INVALID-UTF8` is a text that is not UTF-8. `RM-BUFFER-TOO-SMALL` is a buffer that is too small;
  `NEEDED` has the necessary length. `RM-ERROR` is an error of the library. `RM-PANIC` is a failure
  that the library caught inside.
- `argument` is the number (from 0) of the argument that caused the error, or -1 when no one
  argument did. The list of functions below gives the name of each argument with its number.
- `reason` is the number of the typed error when `kind` is `RM-ERROR`. The list of numbers is below.

<!-- reasons:start -->
- 0: `parse/empty`
- 1: `parse/unrecognized`
- 2: `parse/invalid-date`
- 3: `parse/invalid-in-zone`
- 4: `parse/unknown-zone`
- 5: `parse/wrong-weekday`
- 6: `parse/weekday-not-allowed`
- 7: `parse/two-times`
- 8: `parse/offset-too-large`
- 9: `parse/empty-duration`
- 10: `parse/invalid-duration`
- 11: `parse/non-numeric-field`
- 12: `parse/invalid-frequency`
- 13: `date-only/empty`
- 14: `date-only/unrecognized`
- 15: `date-only/invalid-date`
- 16: `date-only/invalid-in-zone`
- 17: `time-only/empty`
- 18: `time-only/unrecognized`
- 19: `time-only/invalid-date`
- 20: `time-only/invalid-in-zone`
- 21: `pattern/empty`
- 22: `pattern/unrecognized`
- 23: `pattern/invalid-date`
- 24: `pattern/invalid-in-zone`
- 25: `pattern/wrong-weekday`
- 26: `pattern-error/year-twice`
- 27: `pattern-error/month-twice`
- 28: `pattern-error/day-twice`
- 29: `pattern-error/hour-twice`
- 30: `pattern-error/minute-twice`
- 31: `pattern-error/second-twice`
- 32: `pattern-error/weekday-twice`
- 33: `pattern-error/meridiem-twice`
- 34: `pattern-error/zone-twice`
- 35: `pattern-error/iso-year-twice`
- 36: `pattern-error/iso-week-twice`
- 37: `pattern-error/sunday-year-twice`
- 38: `pattern-error/sunday-week-twice`
- 39: `pattern-error/date-incomplete`
- 40: `pattern-error/time-incomplete`
- 41: `pattern-error/iso-week-incomplete`
- 42: `pattern-error/sunday-week-incomplete`
- 43: `pattern-error/unknown-zone`
- 44: `value/no-value`
- 45: `convert/unknown-zone`
- 46: `convert/invalid-in-zone`
- 47: `set/invalid-arguments`
- 48: `set/invalid-date`
- 49: `set/invalid-date-argument`
- 50: `set/invalid-time-argument`
- 51: `set/unknown-field`
- 52: `set/unknown-option`
- 53: `set/unknown-mode`
- 54: `set/non-numeric-option`
- 55: `set/non-numeric-field`
- 56: `calculate/unusable-operand`
- 57: `modifiers/unknown-modifier`
- 58: `dates/reversed-range`
- 59: `dates/out-of-range`
- 60: `dates/search-limit`
- 61: `occurrence/invalid-start`
- 62: `occurrence/invalid-end`
- 63: `occurrence/invalid-base`
<!-- reasons:end -->

## Functions

Each function has the C name, in a `CALL` with the same name. The arguments are in the order of
the call. The last argument of each function is the detail struct.

<!-- functions:start -->
- `rm_datelogic_calendar_is_leap_year`: `calendar::is_leap_year`: writes 1 or 0.
  Arguments: 0 `year` (value int64_t), 1 `out` (reference int32_t), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_calendar_days_in_year`: `calendar::days_in_year`.
  Arguments: 0 `year` (value int64_t), 1 `out` (reference int64_t), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_calendar_days_in_month`: `calendar::days_in_month`.
  Arguments: 0 `year` (value int64_t), 1 `month` (value int64_t), 2 `out` (reference int64_t), 3 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_calendar_day_number`: `calendar::day_number`.
  Arguments: 0 `year` (value int64_t), 1 `month` (value int64_t), 2 `day` (value int64_t), 3 `out` (reference int64_t), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_calendar_date_of_day_number`: `calendar::date_of_day_number`: writes year, month and day to `out` (a date-time at 00:00:00).
  Arguments: 0 `number` (value int64_t), 1 `out` (reference rm_datelogic_datetime), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_calendar_days_in_all_months`: `calendar::days_in_all_months`: writes 12 lengths to `out` (an array of 12 `uint32_t`).
  Arguments: 0 `year` (value int64_t), 1 `out` (reference uint32_t), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_calendar_expand_short_year`: `calendar::expand_short_year`.
  Arguments: 0 `two_digits` (value int64_t), 1 `current_year` (value int64_t), 2 `out` (reference int64_t), 3 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_calendar_date_of_ordinal`: `calendar::date_of_ordinal`: writes month and day.
  Arguments: 0 `year` (value int64_t), 1 `ordinal` (value int64_t), 2 `out_month` (reference int64_t), 3 `out_day` (reference int64_t), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_calendar_nth_weekday`: `calendar::nth_weekday`: `month` 0 means no month (the whole year). Writes `out_found` 1 and the date, or `out_found` 0 when the weekday does not exist.
  Arguments: 0 `year` (value int64_t), 1 `n` (value int64_t), 2 `weekday_number` (value int64_t), 3 `month` (value int64_t), 4 `out_found` (reference int32_t), 5 `out` (reference rm_datelogic_datetime), 6 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_calendar_weekday`: `calendar::weekday`: 1 (Monday) to 7 (Sunday).
  Arguments: 0 `year` (value int64_t), 1 `month` (value int64_t), 2 `day` (value int64_t), 3 `out` (reference int64_t), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_calendar_epoch_seconds`: `calendar::epoch_seconds` (and `Instant::epoch_seconds`): the value must be in UTC.
  Arguments: 0 `value` (reference rm_datelogic_datetime), 1 `out` (reference int64_t), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_calendar_civil_from_epoch`: `calendar::civil_from_epoch` (and `Instant::from_epoch_seconds`, `Instant::utc_fields`).
  Arguments: 0 `seconds` (value int64_t), 1 `out` (reference rm_datelogic_datetime), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_calendar_is_valid_date_time`: `calendar::is_valid_date_time`: writes 1 or 0.
  Arguments: 0 `value` (reference rm_datelogic_datetime), 1 `out` (reference int32_t), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_calendar_is_valid_clock`: `calendar::is_valid_clock`: writes 1 or 0.
  Arguments: 0 `hour` (value int64_t), 1 `minute` (value int64_t), 2 `second` (value int64_t), 3 `out` (reference int32_t), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_calendar_day_of_year`: `calendar::day_of_year`.
  Arguments: 0 `year` (value int64_t), 1 `month` (value int64_t), 2 `day` (value int64_t), 3 `out` (reference int64_t), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_compare_compare_fields`: `compare::compare_fields`: each side is `length` values of year, month, day, hour, minute, second. Writes -1, 0 or 1.
  Arguments: 0 `left` (reference int64_t), 1 `left_length` (value size_t), 2 `right` (reference int64_t), 3 `right_length` (value size_t), 4 `out` (reference int32_t), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_week_weeks_in_year`: `WeekRules::weeks_in_year`. `rule_kind` is 0 (January N), 1 (weekday N of January) or 2 (first weekday); `rule_n` is the N.
  Arguments: 0 `first_weekday` (value int32_t), 1 `rule_kind` (value int32_t), 2 `rule_n` (value int32_t), 3 `year` (value int64_t), 4 `out` (reference int64_t), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_week_week_pair`: `WeekRules::week_pair`: writes week year and week.
  Arguments: 0 `first_weekday` (value int32_t), 1 `rule_kind` (value int32_t), 2 `rule_n` (value int32_t), 3 `year` (value int64_t), 4 `month` (value int64_t), 5 `day` (value int64_t), 6 `out_week_year` (reference int64_t), 7 `out_week` (reference int64_t), 8 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_week_week_start`: `WeekRules::week_start`: writes the date of the first day of the week (at 00:00:00).
  Arguments: 0 `first_weekday` (value int32_t), 1 `rule_kind` (value int32_t), 2 `rule_n` (value int32_t), 3 `week_year` (value int64_t), 4 `week` (value int64_t), 5 `out` (reference rm_datelogic_datetime), 6 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_arithmetic_add_fields`: `arithmetic::add_fields`: adds (or, with `subtract` not 0, subtracts) a difference.
  Arguments: 0 `value` (reference rm_datelogic_datetime), 1 `difference` (reference rm_datelogic_difference), 2 `subtract` (value int32_t), 3 `out` (reference rm_datelogic_datetime), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_instant_parse_shown_utc`: `Instant::parse_shown_utc`: reads `YYYY-MM-DD HH:MM:SS Etc/UTC`.
  Arguments: 0 `text` (reference uint8_t), 1 `text_length` (value size_t), 2 `out` (reference rm_datelogic_datetime), 3 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_instant_format_shown_utc`: Writes the shown form `YYYY-MM-DD HH:MM:SS Etc/UTC` of a value (a helper of the C library).
  Arguments: 0 `value` (reference rm_datelogic_datetime), 1 `buffer` (reference uint8_t), 2 `capacity` (value size_t), 3 `needed` (reference size_t), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_settings_context_new`: Makes a settings handle (fixed defaults: English, UTC, working day 09:00 to 17:00). Free it with `rm_datelogic_settings_context_free`.
  Arguments: 0 `out` (handle rm_datelogic_settings), 1 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_settings_context_free`: Frees a settings handle.
  Arguments: 0 `handle` (handle rm_datelogic_settings), 1 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_settings_set_language`: Sets the language (English name or code, for example `French`).
  Arguments: 0 `handle` (handle rm_datelogic_settings), 1 `text` (reference uint8_t), 2 `text_length` (value size_t), 3 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_settings_set_date_order`: Sets the numeric date order: not 0 for month first (US), 0 for day first.
  Arguments: 0 `handle` (handle rm_datelogic_settings), 1 `us_order` (value int32_t), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_settings_context_add_holiday`: Adds a holiday: a date text and a name.
  Arguments: 0 `handle` (handle rm_datelogic_settings), 1 `date` (reference uint8_t), 2 `date_length` (value size_t), 3 `name` (reference uint8_t), 4 `name_length` (value size_t), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_settings_set_working_day`: Sets the working day, in seconds from midnight (0 to 86399, start before end).
  Arguments: 0 `handle` (handle rm_datelogic_settings), 1 `start_seconds` (value int32_t), 2 `end_seconds` (value int32_t), 3 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_parse_parse_date_text`: `parse::parse_date_text`: reads a date text (also relative words) in the language and date order of the settings. `today` is the present date, an argument. Writes the date at 00:00:00, or at 23:59:59 for a text that means the end of the day.
  Arguments: 0 `handle` (handle rm_datelogic_settings), 1 `text` (reference uint8_t), 2 `text_length` (value size_t), 3 `today` (reference rm_datelogic_datetime), 4 `out` (reference rm_datelogic_datetime), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_format_render`: `format::render`: writes a date-time (in UTC) by a pattern, in the language of the settings.
  Arguments: 0 `handle` (handle rm_datelogic_settings), 1 `value` (reference rm_datelogic_datetime), 2 `pattern` (reference uint8_t), 3 `pattern_length` (value size_t), 4 `buffer` (reference uint8_t), 5 `capacity` (value size_t), 6 `needed` (reference size_t), 7 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_working_step`: `working::step`: moves a date-time by `days` working days (the working week and holidays of the settings), forward or, with `backward` not 0, backward.
  Arguments: 0 `handle` (handle rm_datelogic_settings), 1 `value` (reference rm_datelogic_datetime), 2 `days` (value int64_t), 3 `backward` (value int32_t), 4 `out` (reference rm_datelogic_datetime), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_recurrence_recurrence_new`: Makes an empty recurrence handle. Free it with `rm_datelogic_recurrence_recurrence_free`.
  Arguments: 0 `out` (handle rm_datelogic_recurrence), 1 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_recurrence_recurrence_free`: Frees a recurrence handle.
  Arguments: 0 `handle` (handle rm_datelogic_recurrence), 1 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_recurrence_recurrence_set_frequency`: `Recurrence::set_frequency`: sets the frequency text. `now` is the present time, an argument.
  Arguments: 0 `handle` (handle rm_datelogic_recurrence), 1 `settings` (handle rm_datelogic_settings), 2 `now` (reference rm_datelogic_datetime), 3 `text` (reference uint8_t), 4 `text_length` (value size_t), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_recurrence_set_anchor`: `Recurrence::set_field` for the anchor.
  Arguments: 0 `handle` (handle rm_datelogic_recurrence), 1 `value` (reference rm_datelogic_datetime), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_recurrence_set_lower`: `Recurrence::set_field` for the lower bound.
  Arguments: 0 `handle` (handle rm_datelogic_recurrence), 1 `value` (reference rm_datelogic_datetime), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_recurrence_set_upper`: `Recurrence::set_field` for the upper bound.
  Arguments: 0 `handle` (handle rm_datelogic_recurrence), 1 `value` (reference rm_datelogic_datetime), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_recurrence_recurrence_dates`: `Recurrence::dates` between `low` and `high`. Writes the dates to `out` (`capacity` values) and their number to `needed`; with too small a capacity nothing is written.
  Arguments: 0 `handle` (handle rm_datelogic_recurrence), 1 `settings` (handle rm_datelogic_settings), 2 `now` (reference rm_datelogic_datetime), 3 `low` (reference rm_datelogic_datetime), 4 `high` (reference rm_datelogic_datetime), 5 `out` (reference rm_datelogic_datetime), 6 `capacity` (value size_t), 7 `needed` (reference size_t), 8 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_working_is_working_time`: `working::is_working_time`: writes 1 when the date-time is in the working week and the working hours of the settings and no holiday. The calendar is built for the date-time.
  Arguments: 0 `handle` (handle rm_datelogic_settings), 1 `value` (reference rm_datelogic_datetime), 2 `out` (reference int32_t), 3 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_working_nearest`: `working::nearest`: writes the nearest working day; `later` not 0 prefers the later day.
  Arguments: 0 `handle` (handle rm_datelogic_settings), 1 `value` (reference rm_datelogic_datetime), 2 `later` (value int32_t), 3 `out` (reference rm_datelogic_datetime), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_business_arith_add_business_in`: `business_arith::add_business_in`: like `rm_datelogic_arithmetic_add_business`, with the holidays and the working week of the settings.
  Arguments: 0 `handle` (handle rm_datelogic_settings), 1 `value` (reference rm_datelogic_datetime), 2 `difference` (reference rm_datelogic_difference), 3 `kind` (value int32_t), 4 `subtract` (value int32_t), 5 `day_start` (value int64_t), 6 `day_seconds` (value int64_t), 7 `week_days` (value int64_t), 8 `out` (reference rm_datelogic_datetime), 9 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_business_arith_invert_business_in`: `business_arith::invert_business_in`: the inverse of `add_business_in`.
  Arguments: 0 `handle` (handle rm_datelogic_settings), 1 `value` (reference rm_datelogic_datetime), 2 `difference` (reference rm_datelogic_difference), 3 `kind` (value int32_t), 4 `day_start` (value int64_t), 5 `day_seconds` (value int64_t), 6 `week_days` (value int64_t), 7 `out` (reference rm_datelogic_datetime), 8 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_edge_calendar_civil_fields`: `edge_calendar::civil_fields`: reads `Y-M-D` or `Y-M-D h:m:s`.
  Arguments: 0 `text` (reference uint8_t), 1 `text_length` (value size_t), 2 `out` (reference rm_datelogic_datetime), 3 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_edge_calendar_weekday_name`: `edge_calendar::weekday_name`: writes the English name of the weekday 1 to 7.
  Arguments: 0 `number` (value int64_t), 1 `buffer` (reference uint8_t), 2 `capacity` (value size_t), 3 `needed` (reference size_t), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_edge_calendar_weekday_number`: `edge_calendar::weekday_number`: writes the number 1 to 7 of a weekday name.
  Arguments: 0 `name` (reference uint8_t), 1 `name_length` (value size_t), 2 `out` (reference int64_t), 3 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_edge_calendar_shown`: `edge_calendar::shown`: writes the date, and with `with_clock` not 0 the clock.
  Arguments: 0 `value` (reference rm_datelogic_datetime), 1 `with_clock` (value int32_t), 2 `buffer` (reference uint8_t), 3 `capacity` (value size_t), 4 `needed` (reference size_t), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_edge_calendar_ordinal_date`: `edge_calendar::ordinal_date`: `found` is 0 when there is no such day; `has_fraction` is 1 when the day number has a fraction.
  Arguments: 0 `year` (value int64_t), 1 `day` (value double), 2 `out` (reference rm_datelogic_datetime), 3 `found` (reference int32_t), 4 `has_fraction` (reference int32_t), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_edge_calendar_numbered_day`: `edge_calendar::numbered_day`: `found` is 0 when the number has no date.
  Arguments: 0 `number` (value int64_t), 1 `out` (reference rm_datelogic_datetime), 2 `found` (reference int32_t), 3 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_edge_calendar_numbered_weekday`: `edge_calendar::numbered_weekday`: `found` is 0 when there is no such day.
  Arguments: 0 `year` (value int64_t), 1 `month` (value int64_t), 2 `weekday` (value int64_t), 3 `occurrence` (value int64_t), 4 `out` (reference rm_datelogic_datetime), 5 `found` (reference int32_t), 6 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_edge_calendar_week_text`: `edge_calendar::week_text`: writes `<week year> week <week>`.
  Arguments: 0 `first_weekday` (value int32_t), 1 `rule_kind` (value int32_t), 2 `rule_n` (value int32_t), 3 `value` (reference rm_datelogic_datetime), 4 `buffer` (reference uint8_t), 5 `capacity` (value size_t), 6 `needed` (reference size_t), 7 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_edge_calendar_week_start_fields`: `edge_calendar::week_start_fields`: writes the first day of a week at 00:00:00.
  Arguments: 0 `first_weekday` (value int32_t), 1 `rule_kind` (value int32_t), 2 `rule_n` (value int32_t), 3 `year` (value int64_t), 4 `week` (value int64_t), 5 `out` (reference rm_datelogic_datetime), 6 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_week_weekonerule_parse`: `WeekOneRule::parse`: writes the `rule_kind` (0, 1 or 2) and `rule_n` of a rule name.
  Arguments: 0 `text` (reference uint8_t), 1 `text_length` (value size_t), 2 `out_kind` (reference int32_t), 3 `out_n` (reference int32_t), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_week_weekrules_week_year_start_number`: `WeekRules::week_year_start_number`: writes the day number of the first day of week one.
  Arguments: 0 `first_weekday` (value int32_t), 1 `rule_kind` (value int32_t), 2 `rule_n` (value int32_t), 3 `year` (value int64_t), 4 `out` (reference int64_t), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_week_weekrules_week_year_start`: `WeekRules::week_year_start`: writes the date of the first day of week one.
  Arguments: 0 `first_weekday` (value int32_t), 1 `rule_kind` (value int32_t), 2 `rule_n` (value int32_t), 3 `year` (value int64_t), 4 `out` (reference rm_datelogic_datetime), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_week_weekrules_week_in_calendar_year`: `WeekRules::week_in_calendar_year`: writes the week number in the calendar year.
  Arguments: 0 `first_weekday` (value int32_t), 1 `rule_kind` (value int32_t), 2 `rule_n` (value int32_t), 3 `year` (value int64_t), 4 `month` (value int64_t), 5 `day` (value int64_t), 6 `out` (reference int64_t), 7 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_arithmetic_add_interval`: `arithmetic::add_interval`: the interval has the standard mode and the type `kind`.
  Arguments: 0 `value` (reference rm_datelogic_datetime), 1 `difference` (reference rm_datelogic_difference), 2 `kind` (value int32_t), 3 `subtract` (value int32_t), 4 `out` (reference rm_datelogic_datetime), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_arithmetic_invert_interval`: `arithmetic::invert_interval`: the date that, with the interval added, gives `value`.
  Arguments: 0 `value` (reference rm_datelogic_datetime), 1 `difference` (reference rm_datelogic_difference), 2 `kind` (value int32_t), 3 `out` (reference rm_datelogic_datetime), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_arithmetic_add_business`: `arithmetic::add_business`: the interval has the business mode.
  Arguments: 0 `value` (reference rm_datelogic_datetime), 1 `difference` (reference rm_datelogic_difference), 2 `kind` (value int32_t), 3 `subtract` (value int32_t), 4 `day_start` (value int64_t), 5 `day_seconds` (value int64_t), 6 `week_days` (value int64_t), 7 `out` (reference rm_datelogic_datetime), 8 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_arithmetic_invert_business`: `arithmetic::invert_business`: the business-time inverse of `add_business`.
  Arguments: 0 `value` (reference rm_datelogic_datetime), 1 `difference` (reference rm_datelogic_difference), 2 `kind` (value int32_t), 3 `day_start` (value int64_t), 4 `day_seconds` (value int64_t), 5 `week_days` (value int64_t), 6 `out` (reference rm_datelogic_datetime), 7 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_arithmetic_calcmode_from_name`: `CalcMode::from_name`: writes 0 exact, 1 semi, 2 approx, 3 business, 4 bsemi, 5 bapprox, or -1 for an unknown name.
  Arguments: 0 `name` (reference uint8_t), 1 `name_length` (value size_t), 2 `out` (reference int32_t), 3 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_arithmetic_difference`: `arithmetic::difference`: `calc_mode` is the number of `CalcMode::from_name`. Writes the fields and the mode (0 or 1) of the interval.
  Arguments: 0 `from` (reference rm_datelogic_datetime), 1 `to` (reference rm_datelogic_datetime), 2 `calc_mode` (value int32_t), 3 `day_start` (value int64_t), 4 `day_seconds` (value int64_t), 5 `week_days` (value int64_t), 6 `out` (reference rm_datelogic_difference), 7 `out_mode` (reference int32_t), 8 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_arithmetic_check_size`: `arithmetic::check_size`: status OK when no field is too large.
  Arguments: 0 `difference` (reference rm_datelogic_difference), 1 `kind` (value int32_t), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_arithmetic_range_interrupts`: `arithmetic::range_interrupts`: writes 1 or 0.
  Arguments: 0 `difference` (reference rm_datelogic_difference), 1 `kind` (value int32_t), 2 `subtract` (value int32_t), 3 `out` (reference int32_t), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_arithmetic_civil`: `arithmetic::civil`: the calculation of a function name on two texts; writes the text.
  Arguments: 0 `function` (reference uint8_t), 1 `function_length` (value size_t), 2 `left` (reference uint8_t), 3 `left_length` (value size_t), 4 `right` (reference uint8_t), 5 `right_length` (value size_t), 6 `subtract` (value int32_t), 7 `buffer` (reference uint8_t), 8 `capacity` (value size_t), 9 `needed` (reference size_t), 10 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_compare_compare_durations`: `compare::compare_durations`: writes -1, 0 or 1.
  Arguments: 0 `left` (reference rm_datelogic_difference), 1 `right` (reference rm_datelogic_difference), 2 `mode` (value int32_t), 3 `kind` (value int32_t), 4 `day_seconds` (value int64_t), 5 `week_days` (value int64_t), 6 `out` (reference int32_t), 7 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_compare_compare_texts`: `compare::compare_texts`: reads both texts with the settings and its language; writes -1, 0 or 1.
  Arguments: 0 `left` (reference uint8_t), 1 `left_length` (value size_t), 2 `right` (reference uint8_t), 3 `right_length` (value size_t), 4 `settings` (handle rm_datelogic_settings), 5 `out` (reference int32_t), 6 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_interval_calc_from_name`: `Calc::from_name`: writes 0 exact, 1 semi, 2 approx, or -1 for an unknown name.
  Arguments: 0 `name` (reference uint8_t), 1 `name_length` (value size_t), 2 `out` (reference int32_t), 3 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_interval_mode_name`: `Mode::name`: writes `standard` or `business`.
  Arguments: 0 `mode` (value int32_t), 1 `buffer` (reference uint8_t), 2 `capacity` (value size_t), 3 `needed` (reference size_t), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_interval_kind_name`: `Kind::name`: writes the name of the type 0 to 3.
  Arguments: 0 `kind` (value int32_t), 1 `buffer` (reference uint8_t), 2 `capacity` (value size_t), 3 `needed` (reference size_t), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_interval_kind_from_name`: `Kind::from_name`: writes the type 0 to 3 of a name, or -1 for an unknown name.
  Arguments: 0 `name` (reference uint8_t), 1 `name_length` (value size_t), 2 `out` (reference int32_t), 3 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_interval_interval_field_text`: `Interval::field_text`: writes the seven fields as text.
  Arguments: 0 `difference` (reference rm_datelogic_difference), 1 `mode` (value int32_t), 2 `kind` (value int32_t), 3 `buffer` (reference uint8_t), 4 `capacity` (value size_t), 5 `needed` (reference size_t), 6 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_interval_interval_text`: `Interval::text`: writes the text of the interval.
  Arguments: 0 `difference` (reference rm_datelogic_difference), 1 `mode` (value int32_t), 2 `kind` (value int32_t), 3 `buffer` (reference uint8_t), 4 `capacity` (value size_t), 5 `needed` (reference size_t), 6 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_interval_interval_text_carry`: `Interval::text_carry`: writes the text of the interval with a carried sign.
  Arguments: 0 `difference` (reference rm_datelogic_difference), 1 `mode` (value int32_t), 2 `kind` (value int32_t), 3 `buffer` (reference uint8_t), 4 `capacity` (value size_t), 5 `needed` (reference size_t), 6 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_interval_interval_normalized`: `Interval::normalized`: writes the normalized fields.
  Arguments: 0 `difference` (reference rm_datelogic_difference), 1 `mode` (value int32_t), 2 `kind` (value int32_t), 3 `day_seconds` (value int64_t), 4 `week_days` (value int64_t), 5 `out` (reference rm_datelogic_difference), 6 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_interval_interval_length_seconds`: `Interval::length_seconds`: writes the length; a length that does not fit in 64 bits gives a typed error.
  Arguments: 0 `difference` (reference rm_datelogic_difference), 1 `mode` (value int32_t), 2 `kind` (value int32_t), 3 `day_seconds` (value int64_t), 4 `week_days` (value int64_t), 5 `out` (reference int64_t), 6 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_interval_interval_convert`: `Interval::convert`: writes the fields and the type of the converted interval.
  Arguments: 0 `difference` (reference rm_datelogic_difference), 1 `mode` (value int32_t), 2 `kind` (value int32_t), 3 `to_kind` (value int32_t), 4 `day_seconds` (value int64_t), 5 `week_days` (value int64_t), 6 `out` (reference rm_datelogic_difference), 7 `out_kind` (reference int32_t), 8 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_interval_interval_combine`: `Interval::combine`: both intervals have the same mode and type; writes the fields.
  Arguments: 0 `left` (reference rm_datelogic_difference), 1 `right` (reference rm_datelogic_difference), 2 `mode` (value int32_t), 3 `kind` (value int32_t), 4 `subtract` (value int32_t), 5 `normalize` (value int32_t), 6 `day_seconds` (value int64_t), 7 `week_days` (value int64_t), 8 `out` (reference rm_datelogic_difference), 9 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_interval_interval_compare`: `Interval::compare`: writes -1, 0 or 1.
  Arguments: 0 `left` (reference rm_datelogic_difference), 1 `right` (reference rm_datelogic_difference), 2 `mode` (value int32_t), 3 `kind` (value int32_t), 4 `day_seconds` (value int64_t), 5 `week_days` (value int64_t), 6 `out` (reference int32_t), 7 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_interval_interval_render`: `Interval::render`: writes the interval in a pattern.
  Arguments: 0 `difference` (reference rm_datelogic_difference), 1 `mode` (value int32_t), 2 `kind` (value int32_t), 3 `pattern` (reference uint8_t), 4 `pattern_length` (value size_t), 5 `day_seconds` (value int64_t), 6 `week_days` (value int64_t), 7 `buffer` (reference uint8_t), 8 `capacity` (value size_t), 9 `needed` (reference size_t), 10 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_interval_interval_render_with`: `Interval::render_with`: like `render`, with `calc` (0 exact, 1 semi, 2 approx) and `decimals`.
  Arguments: 0 `difference` (reference rm_datelogic_difference), 1 `mode` (value int32_t), 2 `kind` (value int32_t), 3 `pattern` (reference uint8_t), 4 `pattern_length` (value size_t), 5 `day_seconds` (value int64_t), 6 `week_days` (value int64_t), 7 `calc` (value int32_t), 8 `decimals` (value size_t), 9 `buffer` (reference uint8_t), 10 `capacity` (value size_t), 11 `needed` (reference size_t), 12 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_interval_interval_parse`: `Interval::parse`: `mode_word` is the older mode word (empty for none); `kind` is -1 or a type to select. Writes the fields, the mode and the type.
  Arguments: 0 `text` (reference uint8_t), 1 `text_length` (value size_t), 2 `mode_word` (reference uint8_t), 3 `mode_word_length` (value size_t), 4 `no_normalize` (value int32_t), 5 `kind` (value int32_t), 6 `day_seconds` (value int64_t), 7 `week_days` (value int64_t), 8 `out` (reference rm_datelogic_difference), 9 `out_mode` (reference int32_t), 10 `out_kind` (reference int32_t), 11 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_interval_interval_parse_words`: `Interval::parse_words`: like `parse`, with the words of the language of the settings.
  Arguments: 0 `text` (reference uint8_t), 1 `text_length` (value size_t), 2 `mode_word` (reference uint8_t), 3 `mode_word_length` (value size_t), 4 `no_normalize` (value int32_t), 5 `kind` (value int32_t), 6 `day_seconds` (value int64_t), 7 `week_days` (value int64_t), 8 `settings` (handle rm_datelogic_settings), 9 `out` (reference rm_datelogic_difference), 10 `out_mode` (reference int32_t), 11 `out_kind` (reference int32_t), 12 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_date_set_datevalue_from_civil`: `DateValue::from_civil`: makes a date value. `prefer_dst` not 0 takes the daylight-saving occurrence of a repeated wall-clock time. Free it with `rm_datelogic_date_set_datevalue_free`.
  Arguments: 0 `zone` (reference uint8_t), 1 `zone_length` (value size_t), 2 `fields` (reference rm_datelogic_datetime), 3 `prefer_dst` (value int32_t), 4 `out` (handle rm_datelogic_datevalue), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_date_set_datevalue_from_utc`: `DateValue::from_utc`: makes a date value from seconds since 1970-01-01 00:00:00 UTC.
  Arguments: 0 `zone` (reference uint8_t), 1 `zone_length` (value size_t), 2 `utc` (value int64_t), 3 `out` (handle rm_datelogic_datevalue), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_date_set_datevalue_in_zone`: `DateValue::in_zone`: makes the same instant in another zone.
  Arguments: 0 `handle` (handle rm_datelogic_datevalue), 1 `zone` (reference uint8_t), 2 `zone_length` (value size_t), 3 `out` (handle rm_datelogic_datevalue), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_date_set_datevalue_with_field`: `DateValue::with_field`: makes a copy with one field changed. `has_flag` 0 means no flag.
  Arguments: 0 `handle` (handle rm_datelogic_datevalue), 1 `field` (reference uint8_t), 2 `field_length` (value size_t), 3 `value` (value int64_t), 4 `has_flag` (value int32_t), 5 `flag` (value int64_t), 6 `out` (handle rm_datelogic_datevalue), 7 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_date_set_datevalue_with_field_text`: `DateValue::with_field_text`: like `rm_datelogic_date_set_datevalue_with_field`, with the field read as text.
  Arguments: 0 `handle` (handle rm_datelogic_datevalue), 1 `field` (reference uint8_t), 2 `field_length` (value size_t), 3 `value` (value int64_t), 4 `has_flag` (value int32_t), 5 `flag` (value int64_t), 6 `out` (handle rm_datelogic_datevalue), 7 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_date_set_datevalue_free`: Frees a date value handle.
  Arguments: 0 `handle` (handle rm_datelogic_datevalue), 1 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_date_set_datevalue_zone`: `DateValue::zone`: writes the zone name.
  Arguments: 0 `handle` (handle rm_datelogic_datevalue), 1 `buffer` (reference uint8_t), 2 `capacity` (value size_t), 3 `needed` (reference size_t), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_date_set_datevalue_compact`: `DateValue::compact`: writes the compact text.
  Arguments: 0 `handle` (handle rm_datelogic_datevalue), 1 `buffer` (reference uint8_t), 2 `capacity` (value size_t), 3 `needed` (reference size_t), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_date_set_datevalue_fields`: `DateValue::fields`: writes the civil fields in the zone of the value.
  Arguments: 0 `handle` (handle rm_datelogic_datevalue), 1 `out` (reference rm_datelogic_datetime), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_date_set_datevalue_utc_fields`: `DateValue::utc_fields`: writes the civil fields in UTC.
  Arguments: 0 `handle` (handle rm_datelogic_datevalue), 1 `out` (reference rm_datelogic_datetime), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_date_set_datevalue_epoch_seconds`: `DateValue::epoch_seconds`: writes seconds since 1970-01-01 00:00:00 UTC.
  Arguments: 0 `handle` (handle rm_datelogic_datevalue), 1 `out` (reference int64_t), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_date_set_datevalue_fields_in`: `DateValue::fields_in`: writes the civil fields of the instant in another zone.
  Arguments: 0 `handle` (handle rm_datelogic_datevalue), 1 `zone` (reference uint8_t), 2 `zone_length` (value size_t), 3 `out` (reference rm_datelogic_datetime), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_business_calendar_new`: Makes a calendar handle from a copy of the settings. `now` is the present time, an argument. Free it with `rm_datelogic_business_calendar_free`.
  Arguments: 0 `settings` (handle rm_datelogic_settings), 1 `now` (reference rm_datelogic_datetime), 2 `out` (handle rm_datelogic_business_calendar), 3 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_business_calendar_free`: Frees a calendar handle.
  Arguments: 0 `handle` (handle rm_datelogic_business_calendar), 1 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_business_calendar_hours`: `Calendar::hours`: writes the start and the end of the working day in seconds after midnight.
  Arguments: 0 `handle` (handle rm_datelogic_business_calendar), 1 `start` (reference int64_t), 2 `end` (reference int64_t), 3 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_business_calendar_len`: `Calendar::len`: writes the number of usable holiday definitions.
  Arguments: 0 `handle` (handle rm_datelogic_business_calendar), 1 `out` (reference int64_t), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_business_calendar_is_empty`: `Calendar::is_empty`: writes 1 or 0.
  Arguments: 0 `handle` (handle rm_datelogic_business_calendar), 1 `out` (reference int32_t), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_business_calendar_list`: `Calendar::list`: writes the holidays of a year as text. One line per day: `YYYY-MM-DD`, then a tab and the names of the holidays, each after a tab. Lines end with a line feed.
  Arguments: 0 `handle` (handle rm_datelogic_business_calendar), 1 `year` (value int64_t), 2 `buffer` (reference uint8_t), 3 `capacity` (value size_t), 4 `needed` (reference size_t), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_business_calendar_labels_on`: `Calendar::labels_on`: writes the holiday names of a day (the date part of `value`), each followed by a line feed.
  Arguments: 0 `handle` (handle rm_datelogic_business_calendar), 1 `value` (reference rm_datelogic_datetime), 2 `buffer` (reference uint8_t), 3 `capacity` (value size_t), 4 `needed` (reference size_t), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_business_calendar_is_working_day`: `Calendar::is_working_day`: writes 1 or 0 for the date part of `value`.
  Arguments: 0 `handle` (handle rm_datelogic_business_calendar), 1 `value` (reference rm_datelogic_datetime), 2 `out` (reference int32_t), 3 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_business_calendar_is_working_moment`: `Calendar::is_working_moment`: writes 1 or 0. `check_time` not 0 also checks the hours.
  Arguments: 0 `handle` (handle rm_datelogic_business_calendar), 1 `value` (reference rm_datelogic_datetime), 2 `check_time` (value int32_t), 3 `out` (reference int32_t), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_business_calendar_next`: `Calendar::next`: writes the working moment `offset` steps later.
  Arguments: 0 `handle` (handle rm_datelogic_business_calendar), 1 `value` (reference rm_datelogic_datetime), 2 `offset` (value uint32_t), 3 `check_time` (value int32_t), 4 `out` (reference rm_datelogic_datetime), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_business_calendar_previous`: `Calendar::previous`: writes the working moment `offset` steps earlier.
  Arguments: 0 `handle` (handle rm_datelogic_business_calendar), 1 `value` (reference rm_datelogic_datetime), 2 `offset` (value uint32_t), 3 `check_time` (value int32_t), 4 `out` (reference rm_datelogic_datetime), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_business_calendar_nearest`: `Calendar::nearest`: writes the nearest working moment. `later` is 1 for the later one, 0 for the earlier one and -1 for the setting of the calendar.
  Arguments: 0 `handle` (handle rm_datelogic_business_calendar), 1 `value` (reference rm_datelogic_datetime), 2 `later` (value int32_t), 3 `out` (reference rm_datelogic_datetime), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_error_error_from_code`: `error::Error::from_code`: writes the number of the error that has this code. An unknown code gives `RM_DATELOGIC_ERROR` with reason 0.
  Arguments: 0 `code` (reference uint8_t), 1 `code_length` (value size_t), 2 `out` (reference int32_t), 3 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_encoding_is_known`: `encoding::is_known`: writes 1 or 0.
  Arguments: 0 `name` (reference uint8_t), 1 `name_length` (value size_t), 2 `out` (reference int32_t), 3 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_encoding_decode`: `encoding::decode`: writes the UTF-8 text of the bytes. A name that is not known, or bytes that the encoding cannot decode, give `RM_DATELOGIC_INVALID_UTF8`.
  Arguments: 0 `name` (reference uint8_t), 1 `name_length` (value size_t), 2 `bytes` (reference uint8_t), 3 `bytes_length` (value size_t), 4 `buffer` (reference uint8_t), 5 `capacity` (value size_t), 6 `needed` (reference size_t), 7 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_encoding_auto_candidates`: `encoding::auto_candidates`: writes the names of the candidates for a language, one per line.
  Arguments: 0 `language` (reference uint8_t), 1 `language_length` (value size_t), 2 `buffer` (reference uint8_t), 3 `capacity` (value size_t), 4 `needed` (reference size_t), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_language_wordtable_month_of`: `language::WordTable::month_of` on the table of a language: writes 1 to 12, or 0 when the word is no month name.
  Arguments: 0 `language` (reference uint8_t), 1 `language_length` (value size_t), 2 `word` (reference uint8_t), 3 `word_length` (value size_t), 4 `out` (reference int64_t), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_language_wordtable_weekday_of`: `language::WordTable::weekday_of` on the table of a language: writes 1 (Monday) to 7, or 0.
  Arguments: 0 `language` (reference uint8_t), 1 `language_length` (value size_t), 2 `word` (reference uint8_t), 3 `word_length` (value size_t), 4 `out` (reference int64_t), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_language_wordtable_ordinal`: `language::WordTable::ordinal` on the table of a language: writes the day number as the language writes it.
  Arguments: 0 `language` (reference uint8_t), 1 `language_length` (value size_t), 2 `number` (value int64_t), 3 `buffer` (reference uint8_t), 4 `capacity` (value size_t), 5 `needed` (reference size_t), 6 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_language_wordtable_to_english`: `language::WordTable::to_english` on the table of a language: writes the text as English words. `names` is 1 to change the month and weekday names too, 0 for the words only.
  Arguments: 0 `language` (reference uint8_t), 1 `language_length` (value size_t), 2 `text` (reference uint8_t), 3 `text_length` (value size_t), 4 `names` (value int32_t), 5 `buffer` (reference uint8_t), 6 `capacity` (value size_t), 7 `needed` (reference size_t), 8 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_navigation_weekday_from_text`: `navigation::weekday_from_text` on the table of a language: writes 1 to 7, or 0 when the text names no weekday.
  Arguments: 0 `language` (reference uint8_t), 1 `language_length` (value size_t), 2 `text` (reference uint8_t), 3 `text_length` (value size_t), 4 `out` (reference int64_t), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_navigation_utc_seconds`: `navigation::utc_seconds`: writes the seconds from 1970-01-01 00:00:00 UTC of a local date-time (the fields of `local`) in the named zone.
  Arguments: 0 `zone` (reference uint8_t), 1 `zone_length` (value size_t), 2 `local` (reference rm_datelogic_datetime), 3 `out` (reference int64_t), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_supplied_date_text_flags`: `supplied::date_text_flags`: writes 2 flags (1 or 0) to `out`, an array of 2 `int32_t`.
  Arguments: 0 `text` (reference uint8_t), 1 `text_length` (value size_t), 2 `out` (reference int32_t), 3 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_supplied_time_text_flags`: `supplied::time_text_flags`: writes 3 flags (1 or 0) to `out`, an array of 3 `int32_t`.
  Arguments: 0 `text` (reference uint8_t), 1 `text_length` (value size_t), 2 `out` (reference int32_t), 3 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_parse_short_year`: `parse::short_year`: `rule_kind` 0 window of `rule_n` years, 1 present century, 2 century `rule_n`, 3 hundred years from year `rule_n`.
  Arguments: 0 `two_digits` (value int64_t), 1 `rule_kind` (value int32_t), 2 `rule_n` (value int32_t), 3 `current_year` (value int64_t), 4 `out` (reference int64_t), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_parse_parse_iso_date`: `parse::parse_iso_date`: writes the date at 00:00:00. `today` is the present date.
  Arguments: 0 `text` (reference uint8_t), 1 `text_length` (value size_t), 2 `today` (reference rm_datelogic_datetime), 3 `rule_kind` (value int32_t), 4 `rule_n` (value int32_t), 5 `out` (reference rm_datelogic_datetime), 6 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_parse_text_read_time_text`: `parse_text::read_time_text`: writes hour, minute and second to `out`, an array of 3 `int64_t`.
  Arguments: 0 `text` (reference uint8_t), 1 `text_length` (value size_t), 2 `out` (reference int64_t), 3 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_pattern_parse_with_pattern`: `pattern::parse_with_pattern`: writes the UTC seconds and the offset in seconds of the zone of the text. A pattern that is no regular expression gives `RM_DATELOGIC_ERROR` with reason `RM_DATELOGIC_PATTERN_INVALID_REGEX`; a text that does not match gives reason `RM_DATELOGIC_PATTERN_NO_MATCH`; any other error gives the number of the error.
  Arguments: 0 `handle` (handle rm_datelogic_settings), 1 `pattern` (reference uint8_t), 2 `pattern_length` (value size_t), 3 `text` (reference uint8_t), 4 `text_length` (value size_t), 5 `out_utc` (reference int64_t), 6 `out_offset` (reference int64_t), 7 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_recurrence_recurrence_frequency_text`: `Recurrence::frequency_text`: the frequency text of the handle (empty when none is set).
  Arguments: 0 `handle` (handle rm_datelogic_recurrence), 1 `buffer` (reference uint8_t), 2 `capacity` (value size_t), 3 `needed` (reference size_t), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_recurrence_recurrence_describe`: `Recurrence::describe`: the description of the recurrence.
  Arguments: 0 `handle` (handle rm_datelogic_recurrence), 1 `buffer` (reference uint8_t), 2 `capacity` (value size_t), 3 `needed` (reference size_t), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_recurrence_recurrence_modifier_text`: `Recurrence::modifier_text`: the modifiers, joined with a comma.
  Arguments: 0 `handle` (handle rm_datelogic_recurrence), 1 `buffer` (reference uint8_t), 2 `capacity` (value size_t), 3 `needed` (reference size_t), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_recurrence_recurrence_nth`: `Recurrence::nth`: the date number `n`. `found` is 1 and `out` is written, or `found` is 0 when there is no such date. `now` is the present time, an argument.
  Arguments: 0 `handle` (handle rm_datelogic_recurrence), 1 `settings` (handle rm_datelogic_settings), 2 `now` (reference rm_datelogic_datetime), 3 `n` (value int64_t), 4 `out` (reference rm_datelogic_datetime), 5 `found` (reference int32_t), 6 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_recurrence_frequency_parse`: `Frequency::parse`: returns status 0 when the text is a frequency, and the error otherwise.
  Arguments: 0 `text` (reference uint8_t), 1 `text_length` (value size_t), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_recurrence_frequency_text`: `Frequency::text`: the standard form of a frequency text.
  Arguments: 0 `text` (reference uint8_t), 1 `text_length` (value size_t), 2 `buffer` (reference uint8_t), 3 `capacity` (value size_t), 4 `needed` (reference size_t), 5 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_recurrence_frequency_is_fixed_date`: `Frequency::is_fixed_date`: writes 1 or 0 for a frequency text.
  Arguments: 0 `text` (reference uint8_t), 1 `text_length` (value size_t), 2 `out` (reference int32_t), 3 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_recurrence_shown`: `recurrence::shown`: the text `YYYY-MM-DD HH:MM:SS` of a date-time struct.
  Arguments: 0 `value` (reference rm_datelogic_datetime), 1 `buffer` (reference uint8_t), 2 `capacity` (value size_t), 3 `needed` (reference size_t), 4 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_settings_context_get`: `settings::Context::get`: the text of a setting by its name.
  Arguments: 0 `handle` (handle rm_datelogic_settings), 1 `name` (reference uint8_t), 2 `name_length` (value size_t), 3 `buffer` (reference uint8_t), 4 `capacity` (value size_t), 5 `needed` (reference size_t), 6 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_settings_context_first_weekday`: `settings::Context::first_weekday`: writes the number 1 to 7.
  Arguments: 0 `handle` (handle rm_datelogic_settings), 1 `out` (reference int32_t), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_settings_context_us_order`: `settings::Context::us_order`: writes 1 or 0.
  Arguments: 0 `handle` (handle rm_datelogic_settings), 1 `out` (reference int32_t), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_settings_context_all_hours`: `settings::Context::all_hours`: writes 1 or 0.
  Arguments: 0 `handle` (handle rm_datelogic_settings), 1 `out` (reference int32_t), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_settings_context_nearest_prefers_later`: `settings::Context::nearest_prefers_later`: writes 1 or 0.
  Arguments: 0 `handle` (handle rm_datelogic_settings), 1 `out` (reference int32_t), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_zone_events_seconds_of`: `zone_events::seconds_of`: the local seconds of a date-time struct.
  Arguments: 0 `value` (reference rm_datelogic_datetime), 1 `out` (reference int64_t), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_zone_events_fields_from`: `zone_events::fields_from`: the date-time struct of local seconds.
  Arguments: 0 `seconds` (value int64_t), 1 `out` (reference rm_datelogic_datetime), 2 `detail` (reference rm_datelogic_detail).
- `rm_datelogic_text_session_shown`: `text_session::shown`: the text `YYYY-MM-DD hh:mm:ss` of a date-time struct.
  Arguments: 0 `value` (reference rm_datelogic_datetime), 1 `buffer` (reference uint8_t), 2 `capacity` (value size_t), 3 `needed` (reference size_t), 4 `detail` (reference rm_datelogic_detail).
<!-- functions:end -->

## Release notes

- First release: all functions of the C library are available with copybooks. The package has the
  scenario replay of the gate (more than 300 scenarios, each result equal to the Rust result), one
  rejected input for each function, and this page with its example.

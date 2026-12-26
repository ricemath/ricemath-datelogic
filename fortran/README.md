# ricemath_datelogic for Fortran

`ricemath_datelogic` is a Fortran module for date logic. It reads dates written in many forms and
languages, adds and subtracts intervals, finds the weekday of a date, counts business days, and lists
dates that repeat. It calls the C library of ricemath-datelogic through `iso_c_binding`. The module has
no date logic of its own: it only changes the arguments and the results.

## Install from the source folder

You need `gfortran` (version 11 or later), `fpm` (the Fortran package manager) and `cargo`.

1. Build the C library in the folder of the repository: `cargo build --release -p ricemath-datelogic-capi`.
2. In your own `fpm.toml`, add the module as a dependency by path:
   `[dependencies]` and `ricemath_datelogic = { path = "/path/to/repository/fortran" }`.
3. Build with the library folder as a link flag:
   `fpm build --flag "-std=f2018" --link-flag "-L/path/to/repository/target/release -Wl,-rpath,/path/to/repository/target/release"`.

The module `ricemath_datelogic` has `use` access to all functions on this page.

## Example

```fortran
program example
  use ricemath_datelogic
  implicit none
  integer(rm_int64) :: days
  call calendar_days_in_month(2040_rm_int64, 2_rm_int64, days)
  print '(a, i0)', 'days: ', days
end program example
```

## Output

```text
days: 29
```

## Types

- `rm_datetime`: a date-time with the integer fields `year`, `month`, `day`, `hour`, `minute`, `second`,
  `offset_seconds` and `zone_index`. A UTC value has `offset_seconds` 0 and `zone_index` 0.
- `rm_difference`: an interval with the fields `years`, `months`, `weeks`, `days`, `hours`, `minutes` and `seconds`.
- `rm_settings`, `rm_recurrence`, `rm_datevalue`, `rm_business_calendar`: handles. A handle that you get from a
  `_new` function (or a similar function) must go to the `_free` function of its kind when you are done.

Text in is `character(len=*)`. Text out is an allocatable `character(len=:)`: you do not give a buffer.
The names of the arguments of the subroutines are the names of the C arguments. The result of a function is
an argument named `result`, or a name of the C function when a function has more than one result.

## Settings and the present time

Settings (language, date order, holidays and working day) are in a `rm_settings` handle. You make it with
`settings_context_new` and change it with `settings_set_language`, `settings_set_date_order`,
`settings_context_add_holiday` and `settings_set_working_day`.

Functions that need the present time have the optional argument `now` or `today`. When you do not give it,
the module takes the clock of the system (the date and the time of your computer, as UTC). Give the argument
when you need a result that does not change from day to day.

## How to read an error

Each subroutine has the optional arguments `stat` and `errmsg`. When the call works, `stat` is 0. When the
library rejects the call, `stat` is not 0, `errmsg` has the text, and the program goes on. If you do not give
`stat`, a rejected call stops the program with the same text (as `allocate` does).

The value of `stat` is the kind: `rm_null_pointer` (1), `rm_invalid_utf8` (2), `rm_buffer_too_small` (3),
`rm_error` (4) or `rm_panic` (5). The text of `errmsg` has the form `kind: argument NAME: reason`. `NAME` is
the name of the argument that the library rejected (`none` when it is not one argument). `reason` is the
error code of the library, for example `parse/invalid-date`, and it is empty for kinds other than `error`.

```fortran
call calendar_days_in_month(2040_rm_int64, 13_rm_int64, days, stat=status, errmsg=message)
! status is rm_error and message begins with "error: argument none: "
```

## Functions

Each line is one subroutine with its inputs and its result. Each subroutine also has the optional
arguments `stat` and `errmsg`. A name with `[...]` in a line is optional.

<!-- functions:start -->
- `call calendar_is_leap_year(year, result, [stat], [errmsg])`. Inputs: `year` integer(c_int64_t). Result: `result` logical.
- `call calendar_days_in_year(year, result, [stat], [errmsg])`. Inputs: `year` integer(c_int64_t). Result: `result` integer(c_int64_t).
- `call calendar_days_in_month(year, month, result, [stat], [errmsg])`. Inputs: `year` integer(c_int64_t); `month` integer(c_int64_t). Result: `result` integer(c_int64_t).
- `call calendar_day_number(year, month, day, result, [stat], [errmsg])`. Inputs: `year` integer(c_int64_t); `month` integer(c_int64_t); `day` integer(c_int64_t). Result: `result` integer(c_int64_t).
- `call calendar_date_of_day_number(number, result, [stat], [errmsg])`. Inputs: `number` integer(c_int64_t). Result: `result` type(rm_datetime).
- `call calendar_days_in_all_months(year, result, [stat], [errmsg])`. Inputs: `year` integer(c_int64_t). Result: `result` integer(c_int32_t).
- `call calendar_expand_short_year(two_digits, current_year, result, [stat], [errmsg])`. Inputs: `two_digits` integer(c_int64_t); `current_year` integer(c_int64_t). Result: `result` integer(c_int64_t).
- `call calendar_date_of_ordinal(year, ordinal, out_month, out_day, [stat], [errmsg])`. Inputs: `year` integer(c_int64_t); `ordinal` integer(c_int64_t). Result: `out_month` integer(c_int64_t); `out_day` integer(c_int64_t).
- `call calendar_nth_weekday(year, n, weekday_number, month, out_found, result, [stat], [errmsg])`. Inputs: `year` integer(c_int64_t); `n` integer(c_int64_t); `weekday_number` integer(c_int64_t); `month` integer(c_int64_t). Result: `out_found` logical; `result` type(rm_datetime).
- `call calendar_weekday(year, month, day, result, [stat], [errmsg])`. Inputs: `year` integer(c_int64_t); `month` integer(c_int64_t); `day` integer(c_int64_t). Result: `result` integer(c_int64_t).
- `call calendar_epoch_seconds(value, result, [stat], [errmsg])`. Inputs: `value` type(rm_datetime). Result: `result` integer(c_int64_t).
- `call calendar_civil_from_epoch(seconds, result, [stat], [errmsg])`. Inputs: `seconds` integer(c_int64_t). Result: `result` type(rm_datetime).
- `call calendar_is_valid_date_time(value, result, [stat], [errmsg])`. Inputs: `value` type(rm_datetime). Result: `result` logical.
- `call calendar_is_valid_clock(hour, minute, second, result, [stat], [errmsg])`. Inputs: `hour` integer(c_int64_t); `minute` integer(c_int64_t); `second` integer(c_int64_t). Result: `result` logical.
- `call calendar_day_of_year(year, month, day, result, [stat], [errmsg])`. Inputs: `year` integer(c_int64_t); `month` integer(c_int64_t); `day` integer(c_int64_t). Result: `result` integer(c_int64_t).
- `call compare_compare_fields(left, right, result, [stat], [errmsg])`. Inputs: `left` integer(c_int64_t); `right` integer(c_int64_t). Result: `result` integer(c_int32_t).
- `call week_weeks_in_year(first_weekday, rule_kind, rule_n, year, result, [stat], [errmsg])`. Inputs: `first_weekday` integer(c_int32_t); `rule_kind` integer(c_int32_t); `rule_n` integer(c_int32_t); `year` integer(c_int64_t). Result: `result` integer(c_int64_t).
- `call week_week_pair(first_weekday, rule_kind, rule_n, year, month, day, out_week_year, out_week, [stat], [errmsg])`. Inputs: `first_weekday` integer(c_int32_t); `rule_kind` integer(c_int32_t); `rule_n` integer(c_int32_t); `year` integer(c_int64_t); `month` integer(c_int64_t); `day` integer(c_int64_t). Result: `out_week_year` integer(c_int64_t); `out_week` integer(c_int64_t).
- `call week_week_start(first_weekday, rule_kind, rule_n, week_year, week, result, [stat], [errmsg])`. Inputs: `first_weekday` integer(c_int32_t); `rule_kind` integer(c_int32_t); `rule_n` integer(c_int32_t); `week_year` integer(c_int64_t); `week` integer(c_int64_t). Result: `result` type(rm_datetime).
- `call arithmetic_add_fields(value, difference, subtract, result, [stat], [errmsg])`. Inputs: `value` type(rm_datetime); `difference` type(rm_difference); `subtract` logical. Result: `result` type(rm_datetime).
- `call instant_parse_shown_utc(text, result, [stat], [errmsg])`. Inputs: `text` character(len=*). Result: `result` type(rm_datetime).
- `call instant_format_shown_utc(value, result, [stat], [errmsg])`. Inputs: `value` type(rm_datetime). Result: `result` character(len=:), allocatable.
- `call settings_context_new(result, [stat], [errmsg])`. Inputs: none. Result: `result` type(rm_settings).
- `call settings_context_free(handle, [stat], [errmsg])`. Inputs: `handle` type(rm_settings). Result: none.
- `call settings_set_language(handle, text, [stat], [errmsg])`. Inputs: `handle` type(rm_settings); `text` character(len=*). Result: none.
- `call settings_set_date_order(handle, us_order, [stat], [errmsg])`. Inputs: `handle` type(rm_settings); `us_order` logical. Result: none.
- `call settings_context_add_holiday(handle, date, name, [stat], [errmsg])`. Inputs: `handle` type(rm_settings); `date` character(len=*); `name` character(len=*). Result: none.
- `call settings_set_working_day(handle, start_seconds, end_seconds, [stat], [errmsg])`. Inputs: `handle` type(rm_settings); `start_seconds` integer(c_int32_t); `end_seconds` integer(c_int32_t). Result: none.
- `call parse_parse_date_text(handle, text, result, today, [stat], [errmsg])`. Inputs: `handle` type(rm_settings); `text` character(len=*); `today` type(rm_datetime) (optional: the clock of the system). Result: `result` type(rm_datetime).
- `call format_render(handle, value, pattern, result, [stat], [errmsg])`. Inputs: `handle` type(rm_settings); `value` type(rm_datetime); `pattern` character(len=*). Result: `result` character(len=:), allocatable.
- `call working_step(handle, value, days, backward, result, [stat], [errmsg])`. Inputs: `handle` type(rm_settings); `value` type(rm_datetime); `days` integer(c_int64_t); `backward` logical. Result: `result` type(rm_datetime).
- `call recurrence_recurrence_new(result, [stat], [errmsg])`. Inputs: none. Result: `result` type(rm_recurrence).
- `call recurrence_recurrence_free(handle, [stat], [errmsg])`. Inputs: `handle` type(rm_recurrence). Result: none.
- `call recurrence_recurrence_set_frequency(handle, settings, text, now, [stat], [errmsg])`. Inputs: `handle` type(rm_recurrence); `settings` type(rm_settings); `text` character(len=*); `now` type(rm_datetime) (optional: the clock of the system). Result: none.
- `call recurrence_set_anchor(handle, value, [stat], [errmsg])`. Inputs: `handle` type(rm_recurrence); `value` type(rm_datetime). Result: none.
- `call recurrence_set_lower(handle, value, [stat], [errmsg])`. Inputs: `handle` type(rm_recurrence); `value` type(rm_datetime). Result: none.
- `call recurrence_set_upper(handle, value, [stat], [errmsg])`. Inputs: `handle` type(rm_recurrence); `value` type(rm_datetime). Result: none.
- `call recurrence_recurrence_dates(handle, settings, low, high, dates, now, [stat], [errmsg])`. Inputs: `handle` type(rm_recurrence); `settings` type(rm_settings); `low` type(rm_datetime); `high` type(rm_datetime); `now` type(rm_datetime) (optional: the clock of the system). Result: `dates` type(rm_datetime), allocatable.
- `call working_is_working_time(handle, value, result, [stat], [errmsg])`. Inputs: `handle` type(rm_settings); `value` type(rm_datetime). Result: `result` logical.
- `call working_nearest(handle, value, later, result, [stat], [errmsg])`. Inputs: `handle` type(rm_settings); `value` type(rm_datetime); `later` logical. Result: `result` type(rm_datetime).
- `call business_arith_add_business_in(handle, value, difference, kind_code, subtract, day_start, day_seconds, week_days, result, [stat], [errmsg])`. Inputs: `handle` type(rm_settings); `value` type(rm_datetime); `difference` type(rm_difference); `kind_code` integer(c_int32_t); `subtract` logical; `day_start` integer(c_int64_t); `day_seconds` integer(c_int64_t); `week_days` integer(c_int64_t). Result: `result` type(rm_datetime).
- `call business_arith_invert_business_in(handle, value, difference, kind_code, day_start, day_seconds, week_days, result, [stat], [errmsg])`. Inputs: `handle` type(rm_settings); `value` type(rm_datetime); `difference` type(rm_difference); `kind_code` integer(c_int32_t); `day_start` integer(c_int64_t); `day_seconds` integer(c_int64_t); `week_days` integer(c_int64_t). Result: `result` type(rm_datetime).
- `call edge_calendar_civil_fields(text, result, [stat], [errmsg])`. Inputs: `text` character(len=*). Result: `result` type(rm_datetime).
- `call edge_calendar_weekday_name(number, result, [stat], [errmsg])`. Inputs: `number` integer(c_int64_t). Result: `result` character(len=:), allocatable.
- `call edge_calendar_weekday_number(name, result, [stat], [errmsg])`. Inputs: `name` character(len=*). Result: `result` integer(c_int64_t).
- `call edge_calendar_shown(value, with_clock, result, [stat], [errmsg])`. Inputs: `value` type(rm_datetime); `with_clock` logical. Result: `result` character(len=:), allocatable.
- `call edge_calendar_ordinal_date(year, day, result, found, has_fraction, [stat], [errmsg])`. Inputs: `year` integer(c_int64_t); `day` real(c_double). Result: `result` type(rm_datetime); `found` logical; `has_fraction` logical.
- `call edge_calendar_numbered_day(number, result, found, [stat], [errmsg])`. Inputs: `number` integer(c_int64_t). Result: `result` type(rm_datetime); `found` logical.
- `call edge_calendar_numbered_weekday(year, month, weekday, occurrence, result, found, [stat], [errmsg])`. Inputs: `year` integer(c_int64_t); `month` integer(c_int64_t); `weekday` integer(c_int64_t); `occurrence` integer(c_int64_t). Result: `result` type(rm_datetime); `found` logical.
- `call edge_calendar_week_text(first_weekday, rule_kind, rule_n, value, result, [stat], [errmsg])`. Inputs: `first_weekday` integer(c_int32_t); `rule_kind` integer(c_int32_t); `rule_n` integer(c_int32_t); `value` type(rm_datetime). Result: `result` character(len=:), allocatable.
- `call edge_calendar_week_start_fields(first_weekday, rule_kind, rule_n, year, week, result, [stat], [errmsg])`. Inputs: `first_weekday` integer(c_int32_t); `rule_kind` integer(c_int32_t); `rule_n` integer(c_int32_t); `year` integer(c_int64_t); `week` integer(c_int64_t). Result: `result` type(rm_datetime).
- `call week_weekonerule_parse(text, out_kind, out_n, [stat], [errmsg])`. Inputs: `text` character(len=*). Result: `out_kind` integer(c_int32_t); `out_n` integer(c_int32_t).
- `call week_weekrules_week_year_start_number(first_weekday, rule_kind, rule_n, year, result, [stat], [errmsg])`. Inputs: `first_weekday` integer(c_int32_t); `rule_kind` integer(c_int32_t); `rule_n` integer(c_int32_t); `year` integer(c_int64_t). Result: `result` integer(c_int64_t).
- `call week_weekrules_week_year_start(first_weekday, rule_kind, rule_n, year, result, [stat], [errmsg])`. Inputs: `first_weekday` integer(c_int32_t); `rule_kind` integer(c_int32_t); `rule_n` integer(c_int32_t); `year` integer(c_int64_t). Result: `result` type(rm_datetime).
- `call week_weekrules_week_in_calendar_year(first_weekday, rule_kind, rule_n, year, month, day, result, [stat], [errmsg])`. Inputs: `first_weekday` integer(c_int32_t); `rule_kind` integer(c_int32_t); `rule_n` integer(c_int32_t); `year` integer(c_int64_t); `month` integer(c_int64_t); `day` integer(c_int64_t). Result: `result` integer(c_int64_t).
- `call arithmetic_add_interval(value, difference, kind_code, subtract, result, [stat], [errmsg])`. Inputs: `value` type(rm_datetime); `difference` type(rm_difference); `kind_code` integer(c_int32_t); `subtract` logical. Result: `result` type(rm_datetime).
- `call arithmetic_invert_interval(value, difference, kind_code, result, [stat], [errmsg])`. Inputs: `value` type(rm_datetime); `difference` type(rm_difference); `kind_code` integer(c_int32_t). Result: `result` type(rm_datetime).
- `call arithmetic_add_business(value, difference, kind_code, subtract, day_start, day_seconds, week_days, result, [stat], [errmsg])`. Inputs: `value` type(rm_datetime); `difference` type(rm_difference); `kind_code` integer(c_int32_t); `subtract` logical; `day_start` integer(c_int64_t); `day_seconds` integer(c_int64_t); `week_days` integer(c_int64_t). Result: `result` type(rm_datetime).
- `call arithmetic_invert_business(value, difference, kind_code, day_start, day_seconds, week_days, result, [stat], [errmsg])`. Inputs: `value` type(rm_datetime); `difference` type(rm_difference); `kind_code` integer(c_int32_t); `day_start` integer(c_int64_t); `day_seconds` integer(c_int64_t); `week_days` integer(c_int64_t). Result: `result` type(rm_datetime).
- `call arithmetic_calcmode_from_name(name, result, [stat], [errmsg])`. Inputs: `name` character(len=*). Result: `result` integer(c_int32_t).
- `call arithmetic_difference(from_value, to_value, calc_mode, day_start, day_seconds, week_days, result, out_mode, [stat], [errmsg])`. Inputs: `from_value` type(rm_datetime); `to_value` type(rm_datetime); `calc_mode` integer(c_int32_t); `day_start` integer(c_int64_t); `day_seconds` integer(c_int64_t); `week_days` integer(c_int64_t). Result: `result` type(rm_difference); `out_mode` integer(c_int32_t).
- `call arithmetic_check_size(difference, kind_code, [stat], [errmsg])`. Inputs: `difference` type(rm_difference); `kind_code` integer(c_int32_t). Result: none.
- `call arithmetic_range_interrupts(difference, kind_code, subtract, result, [stat], [errmsg])`. Inputs: `difference` type(rm_difference); `kind_code` integer(c_int32_t); `subtract` logical. Result: `result` logical.
- `call arithmetic_civil(function_name, left, right, subtract, result, [stat], [errmsg])`. Inputs: `function_name` character(len=*); `left` character(len=*); `right` character(len=*); `subtract` logical. Result: `result` character(len=:), allocatable.
- `call compare_compare_durations(left, right, mode, kind_code, day_seconds, week_days, result, [stat], [errmsg])`. Inputs: `left` type(rm_difference); `right` type(rm_difference); `mode` integer(c_int32_t); `kind_code` integer(c_int32_t); `day_seconds` integer(c_int64_t); `week_days` integer(c_int64_t). Result: `result` integer(c_int32_t).
- `call compare_compare_texts(left, right, settings, result, [stat], [errmsg])`. Inputs: `left` character(len=*); `right` character(len=*); `settings` type(rm_settings). Result: `result` integer(c_int32_t).
- `call interval_calc_from_name(name, result, [stat], [errmsg])`. Inputs: `name` character(len=*). Result: `result` integer(c_int32_t).
- `call interval_mode_name(mode, result, [stat], [errmsg])`. Inputs: `mode` integer(c_int32_t). Result: `result` character(len=:), allocatable.
- `call interval_kind_name(kind_code, result, [stat], [errmsg])`. Inputs: `kind_code` integer(c_int32_t). Result: `result` character(len=:), allocatable.
- `call interval_kind_from_name(name, result, [stat], [errmsg])`. Inputs: `name` character(len=*). Result: `result` integer(c_int32_t).
- `call interval_interval_field_text(difference, mode, kind_code, result, [stat], [errmsg])`. Inputs: `difference` type(rm_difference); `mode` integer(c_int32_t); `kind_code` integer(c_int32_t). Result: `result` character(len=:), allocatable.
- `call interval_interval_text(difference, mode, kind_code, result, [stat], [errmsg])`. Inputs: `difference` type(rm_difference); `mode` integer(c_int32_t); `kind_code` integer(c_int32_t). Result: `result` character(len=:), allocatable.
- `call interval_interval_text_carry(difference, mode, kind_code, result, [stat], [errmsg])`. Inputs: `difference` type(rm_difference); `mode` integer(c_int32_t); `kind_code` integer(c_int32_t). Result: `result` character(len=:), allocatable.
- `call interval_interval_normalized(difference, mode, kind_code, day_seconds, week_days, result, [stat], [errmsg])`. Inputs: `difference` type(rm_difference); `mode` integer(c_int32_t); `kind_code` integer(c_int32_t); `day_seconds` integer(c_int64_t); `week_days` integer(c_int64_t). Result: `result` type(rm_difference).
- `call interval_interval_length_seconds(difference, mode, kind_code, day_seconds, week_days, result, [stat], [errmsg])`. Inputs: `difference` type(rm_difference); `mode` integer(c_int32_t); `kind_code` integer(c_int32_t); `day_seconds` integer(c_int64_t); `week_days` integer(c_int64_t). Result: `result` integer(c_int64_t).
- `call interval_interval_convert(difference, mode, kind_code, to_kind, day_seconds, week_days, result, out_kind, [stat], [errmsg])`. Inputs: `difference` type(rm_difference); `mode` integer(c_int32_t); `kind_code` integer(c_int32_t); `to_kind` integer(c_int32_t); `day_seconds` integer(c_int64_t); `week_days` integer(c_int64_t). Result: `result` type(rm_difference); `out_kind` integer(c_int32_t).
- `call interval_interval_combine(left, right, mode, kind_code, subtract, normalize, day_seconds, week_days, result, [stat], [errmsg])`. Inputs: `left` type(rm_difference); `right` type(rm_difference); `mode` integer(c_int32_t); `kind_code` integer(c_int32_t); `subtract` logical; `normalize` logical; `day_seconds` integer(c_int64_t); `week_days` integer(c_int64_t). Result: `result` type(rm_difference).
- `call interval_interval_compare(left, right, mode, kind_code, day_seconds, week_days, result, [stat], [errmsg])`. Inputs: `left` type(rm_difference); `right` type(rm_difference); `mode` integer(c_int32_t); `kind_code` integer(c_int32_t); `day_seconds` integer(c_int64_t); `week_days` integer(c_int64_t). Result: `result` integer(c_int32_t).
- `call interval_interval_render(difference, mode, kind_code, pattern, day_seconds, week_days, result, [stat], [errmsg])`. Inputs: `difference` type(rm_difference); `mode` integer(c_int32_t); `kind_code` integer(c_int32_t); `pattern` character(len=*); `day_seconds` integer(c_int64_t); `week_days` integer(c_int64_t). Result: `result` character(len=:), allocatable.
- `call interval_interval_render_with(difference, mode, kind_code, pattern, day_seconds, week_days, calc, decimals, result, [stat], [errmsg])`. Inputs: `difference` type(rm_difference); `mode` integer(c_int32_t); `kind_code` integer(c_int32_t); `pattern` character(len=*); `day_seconds` integer(c_int64_t); `week_days` integer(c_int64_t); `calc` integer(c_int32_t); `decimals` integer(c_int64_t). Result: `result` character(len=:), allocatable.
- `call interval_interval_parse(text, mode_word, no_normalize, kind_code, day_seconds, week_days, result, out_mode, out_kind, [stat], [errmsg])`. Inputs: `text` character(len=*); `mode_word` character(len=*); `no_normalize` logical; `kind_code` integer(c_int32_t); `day_seconds` integer(c_int64_t); `week_days` integer(c_int64_t). Result: `result` type(rm_difference); `out_mode` integer(c_int32_t); `out_kind` integer(c_int32_t).
- `call interval_interval_parse_words(text, mode_word, no_normalize, kind_code, day_seconds, week_days, settings, result, out_mode, out_kind, [stat], [errmsg])`. Inputs: `text` character(len=*); `mode_word` character(len=*); `no_normalize` logical; `kind_code` integer(c_int32_t); `day_seconds` integer(c_int64_t); `week_days` integer(c_int64_t); `settings` type(rm_settings). Result: `result` type(rm_difference); `out_mode` integer(c_int32_t); `out_kind` integer(c_int32_t).
- `call date_set_datevalue_from_civil(zone, fields, prefer_dst, result, [stat], [errmsg])`. Inputs: `zone` character(len=*); `fields` type(rm_datetime); `prefer_dst` logical. Result: `result` type(rm_datevalue).
- `call date_set_datevalue_from_utc(zone, utc, result, [stat], [errmsg])`. Inputs: `zone` character(len=*); `utc` integer(c_int64_t). Result: `result` type(rm_datevalue).
- `call date_set_datevalue_in_zone(handle, zone, result, [stat], [errmsg])`. Inputs: `handle` type(rm_datevalue); `zone` character(len=*). Result: `result` type(rm_datevalue).
- `call date_set_datevalue_with_field(handle, field, value, has_flag, flag, result, [stat], [errmsg])`. Inputs: `handle` type(rm_datevalue); `field` character(len=*); `value` integer(c_int64_t); `has_flag` logical; `flag` integer(c_int64_t). Result: `result` type(rm_datevalue).
- `call date_set_datevalue_with_field_text(handle, field, value, has_flag, flag, result, [stat], [errmsg])`. Inputs: `handle` type(rm_datevalue); `field` character(len=*); `value` integer(c_int64_t); `has_flag` logical; `flag` integer(c_int64_t). Result: `result` type(rm_datevalue).
- `call date_set_datevalue_free(handle, [stat], [errmsg])`. Inputs: `handle` type(rm_datevalue). Result: none.
- `call date_set_datevalue_zone(handle, result, [stat], [errmsg])`. Inputs: `handle` type(rm_datevalue). Result: `result` character(len=:), allocatable.
- `call date_set_datevalue_compact(handle, result, [stat], [errmsg])`. Inputs: `handle` type(rm_datevalue). Result: `result` character(len=:), allocatable.
- `call date_set_datevalue_fields(handle, result, [stat], [errmsg])`. Inputs: `handle` type(rm_datevalue). Result: `result` type(rm_datetime).
- `call date_set_datevalue_utc_fields(handle, result, [stat], [errmsg])`. Inputs: `handle` type(rm_datevalue). Result: `result` type(rm_datetime).
- `call date_set_datevalue_epoch_seconds(handle, result, [stat], [errmsg])`. Inputs: `handle` type(rm_datevalue). Result: `result` integer(c_int64_t).
- `call date_set_datevalue_fields_in(handle, zone, result, [stat], [errmsg])`. Inputs: `handle` type(rm_datevalue); `zone` character(len=*). Result: `result` type(rm_datetime).
- `call business_calendar_new(settings, result, now, [stat], [errmsg])`. Inputs: `settings` type(rm_settings); `now` type(rm_datetime) (optional: the clock of the system). Result: `result` type(rm_business_calendar).
- `call business_calendar_free(handle, [stat], [errmsg])`. Inputs: `handle` type(rm_business_calendar). Result: none.
- `call business_calendar_hours(handle, start_seconds, end_seconds, [stat], [errmsg])`. Inputs: `handle` type(rm_business_calendar). Result: `start_seconds` integer(c_int64_t); `end_seconds` integer(c_int64_t).
- `call business_calendar_len(handle, result, [stat], [errmsg])`. Inputs: `handle` type(rm_business_calendar). Result: `result` integer(c_int64_t).
- `call business_calendar_is_empty(handle, result, [stat], [errmsg])`. Inputs: `handle` type(rm_business_calendar). Result: `result` logical.
- `call business_calendar_list(handle, year, result, [stat], [errmsg])`. Inputs: `handle` type(rm_business_calendar); `year` integer(c_int64_t). Result: `result` character(len=:), allocatable.
- `call business_calendar_labels_on(handle, value, result, [stat], [errmsg])`. Inputs: `handle` type(rm_business_calendar); `value` type(rm_datetime). Result: `result` character(len=:), allocatable.
- `call business_calendar_is_working_day(handle, value, result, [stat], [errmsg])`. Inputs: `handle` type(rm_business_calendar); `value` type(rm_datetime). Result: `result` logical.
- `call business_calendar_is_working_moment(handle, value, check_time, result, [stat], [errmsg])`. Inputs: `handle` type(rm_business_calendar); `value` type(rm_datetime); `check_time` logical. Result: `result` logical.
- `call business_calendar_next(handle, value, offset, check_time, result, [stat], [errmsg])`. Inputs: `handle` type(rm_business_calendar); `value` type(rm_datetime); `offset` integer(c_int64_t); `check_time` logical. Result: `result` type(rm_datetime).
- `call business_calendar_previous(handle, value, offset, check_time, result, [stat], [errmsg])`. Inputs: `handle` type(rm_business_calendar); `value` type(rm_datetime); `offset` integer(c_int64_t); `check_time` logical. Result: `result` type(rm_datetime).
- `call business_calendar_nearest(handle, value, later, result, [stat], [errmsg])`. Inputs: `handle` type(rm_business_calendar); `value` type(rm_datetime); `later` logical. Result: `result` type(rm_datetime).
- `call error_error_from_code(code, result, [stat], [errmsg])`. Inputs: `code` character(len=*). Result: `result` integer(c_int32_t).
- `call encoding_is_known(name, result, [stat], [errmsg])`. Inputs: `name` character(len=*). Result: `result` logical.
- `call encoding_decode(name, bytes, result, [stat], [errmsg])`. Inputs: `name` character(len=*); `bytes` character(len=*). Result: `result` character(len=:), allocatable.
- `call encoding_auto_candidates(language, result, [stat], [errmsg])`. Inputs: `language` character(len=*). Result: `result` character(len=:), allocatable.
- `call language_wordtable_month_of(language, word, result, [stat], [errmsg])`. Inputs: `language` character(len=*); `word` character(len=*). Result: `result` integer(c_int64_t).
- `call language_wordtable_weekday_of(language, word, result, [stat], [errmsg])`. Inputs: `language` character(len=*); `word` character(len=*). Result: `result` integer(c_int64_t).
- `call language_wordtable_ordinal(language, number, result, [stat], [errmsg])`. Inputs: `language` character(len=*); `number` integer(c_int64_t). Result: `result` character(len=:), allocatable.
- `call language_wordtable_to_english(language, text, names, result, [stat], [errmsg])`. Inputs: `language` character(len=*); `text` character(len=*); `names` logical. Result: `result` character(len=:), allocatable.
- `call navigation_weekday_from_text(language, text, result, [stat], [errmsg])`. Inputs: `language` character(len=*); `text` character(len=*). Result: `result` integer(c_int64_t).
- `call navigation_utc_seconds(zone, local, result, [stat], [errmsg])`. Inputs: `zone` character(len=*); `local` type(rm_datetime). Result: `result` integer(c_int64_t).
- `call supplied_date_text_flags(text, result, [stat], [errmsg])`. Inputs: `text` character(len=*). Result: `result` integer(c_int32_t).
- `call supplied_time_text_flags(text, result, [stat], [errmsg])`. Inputs: `text` character(len=*). Result: `result` integer(c_int32_t).
- `call parse_short_year(two_digits, rule_kind, rule_n, current_year, result, [stat], [errmsg])`. Inputs: `two_digits` integer(c_int64_t); `rule_kind` integer(c_int32_t); `rule_n` integer(c_int32_t); `current_year` integer(c_int64_t). Result: `result` integer(c_int64_t).
- `call parse_parse_iso_date(text, rule_kind, rule_n, result, today, [stat], [errmsg])`. Inputs: `text` character(len=*); `rule_kind` integer(c_int32_t); `rule_n` integer(c_int32_t); `today` type(rm_datetime) (optional: the clock of the system). Result: `result` type(rm_datetime).
- `call parse_text_read_time_text(text, result, [stat], [errmsg])`. Inputs: `text` character(len=*). Result: `result` integer(c_int64_t).
- `call pattern_parse_with_pattern(handle, pattern, text, out_utc, out_offset, [stat], [errmsg])`. Inputs: `handle` type(rm_settings); `pattern` character(len=*); `text` character(len=*). Result: `out_utc` integer(c_int64_t); `out_offset` integer(c_int64_t).
- `call recurrence_recurrence_frequency_text(handle, result, [stat], [errmsg])`. Inputs: `handle` type(rm_recurrence). Result: `result` character(len=:), allocatable.
- `call recurrence_recurrence_describe(handle, result, [stat], [errmsg])`. Inputs: `handle` type(rm_recurrence). Result: `result` character(len=:), allocatable.
- `call recurrence_recurrence_modifier_text(handle, result, [stat], [errmsg])`. Inputs: `handle` type(rm_recurrence). Result: `result` character(len=:), allocatable.
- `call recurrence_recurrence_nth(handle, settings, n, result, found, now, [stat], [errmsg])`. Inputs: `handle` type(rm_recurrence); `settings` type(rm_settings); `n` integer(c_int64_t); `now` type(rm_datetime) (optional: the clock of the system). Result: `result` type(rm_datetime); `found` logical.
- `call recurrence_frequency_parse(text, [stat], [errmsg])`. Inputs: `text` character(len=*). Result: none.
- `call recurrence_frequency_text(text, result, [stat], [errmsg])`. Inputs: `text` character(len=*). Result: `result` character(len=:), allocatable.
- `call recurrence_frequency_is_fixed_date(text, result, [stat], [errmsg])`. Inputs: `text` character(len=*). Result: `result` logical.
- `call recurrence_shown(value, result, [stat], [errmsg])`. Inputs: `value` type(rm_datetime). Result: `result` character(len=:), allocatable.
- `call settings_context_get(handle, name, result, [stat], [errmsg])`. Inputs: `handle` type(rm_settings); `name` character(len=*). Result: `result` character(len=:), allocatable.
- `call settings_context_first_weekday(handle, result, [stat], [errmsg])`. Inputs: `handle` type(rm_settings). Result: `result` integer(c_int32_t).
- `call settings_context_us_order(handle, result, [stat], [errmsg])`. Inputs: `handle` type(rm_settings). Result: `result` logical.
- `call settings_context_all_hours(handle, result, [stat], [errmsg])`. Inputs: `handle` type(rm_settings). Result: `result` logical.
- `call settings_context_nearest_prefers_later(handle, result, [stat], [errmsg])`. Inputs: `handle` type(rm_settings). Result: `result` logical.
- `call zone_events_seconds_of(value, result, [stat], [errmsg])`. Inputs: `value` type(rm_datetime). Result: `result` integer(c_int64_t).
- `call zone_events_fields_from(seconds, result, [stat], [errmsg])`. Inputs: `seconds` integer(c_int64_t). Result: `result` type(rm_datetime).
- `call text_session_shown(value, result, [stat], [errmsg])`. Inputs: `value` type(rm_datetime). Result: `result` character(len=:), allocatable.
<!-- functions:end -->

## Functions that are not here

A function of the Rust library that has no C function has no Fortran function. The reason of each one is in
the section `Rust only` of `docs/language-surface.md` in the source folder.

## Release notes

- 0.1.0: first version. All functions of the C library, handles, optional `stat` and `errmsg`, and the clock of the system.

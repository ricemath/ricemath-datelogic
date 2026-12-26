# ricemathdatelogic

`ricemathdatelogic` is an R package for date logic. It reads dates written in many forms and
languages, adds and subtracts intervals, finds the weekday of a date, counts business days, and
lists dates that repeat. It uses the C library of ricemath-datelogic. The package has no other
dependency.

## Install from the source folder

You need R 4.0 or newer, a C compiler and a Rust toolchain. Run these commands in the repository.

```sh
cargo build --release -p ricemath-datelogic-capi
cp target/release/libricemath_datelogic_capi.a capi/include/ricemath_datelogic.h r/src/
R CMD INSTALL r
```

The first `cp` puts the C library and its header in the folder `r/src/`. The install links the
library into the package.

## Example

```r
library(ricemathdatelogic)

today <- as.POSIXct("2040-02-29 12:00:00", tz = "UTC")
s <- settings(language = "en")
date <- parse_parse_date_text(s, "March 7 2040", today = today)
print(date)
print(arithmetic_add_interval(date, difference(months = 1), 2, 0))
print(calendar_days_in_month(2040, 1:3))
print(calendar_weekday(2040, 2, 29))
settings_context_free(s)
result <- tryCatch(calendar_days_in_month(2040, 13), ricemath_datelogic_error = function(e) e)
cat(result$kind, if (is.null(result$argument)) "none" else result$argument, result$reason, "\n")
```

## Output

```text
[1] "2040-03-07 UTC"
[1] "2040-04-07 UTC"
[1] 31 29 31
[1] 3
error none set/invalid-arguments 
```

## Values

- Each function takes vectors. A vector of length 1 is used again for each element of a longer
  vector. Vectors of other lengths are an error. A result for many inputs is a vector, or a list when
  a result is not one number, one text or one time.
- A date-time goes in as `POSIXct` or `Date`. A value with a part of a second is not valid: the
  library works in whole seconds. A date-time comes out as `POSIXct` in UTC. A value that `POSIXct`
  cannot hold (an offset, a second 60, a time zone of the library) comes out as a list of class
  `ricemath_datetime`. Make one with `datetime(year, month, day, hour, minute, second)`; it is also
  valid as input.
- An interval is a list of class `ricemath_difference`. Make one with
  `difference(years, months, weeks, days, hours, minutes, seconds)`.
- A whole number is an R number with no fraction. `TRUE` and `FALSE` are valid for a flag.
- A function that needs the present time has the argument `now` or `today`. When you leave it out,
  the package uses the clock of your system (UTC, whole seconds).
- Settings (language, date order, holidays and working day) are made with
  `settings(language = "en", us_order = TRUE, holidays = c("2040-12-25" = "Christmas"), working_day = c("08:00", "16:00"))`.
  A settings value, a recurrence, a date value and a business calendar are handles. Free one with
  its `_free` function. A handle that you do not free is freed when R collects it.

## Errors

A call that the library rejects is a condition of class `ricemath_datelogic_error`. It has three
fields:

- `kind`: the type of the error, for example `error`, `invalid-argument` or `closed`.
- `argument`: the name of the argument that caused it, or `NULL` when the library gives none.
- `reason`: the code of the error, for example `set/invalid-arguments`.

Catch it with `tryCatch(..., ricemath_datelogic_error = function(e) ...)`. The R process goes on.

## Functions

Each function calls the C function of the same name with the prefix `rm_datelogic_`. The inputs
are the arguments in the list. The result is the output of the C function.

<!-- functions:start -->
- `calendar_is_leap_year(year)`
- `calendar_days_in_year(year)`
- `calendar_days_in_month(year, month)`
- `calendar_day_number(year, month, day)`
- `calendar_date_of_day_number(number)`
- `calendar_days_in_all_months(year)`
- `calendar_expand_short_year(two_digits, current_year)`
- `calendar_date_of_ordinal(year, ordinal)`
- `calendar_nth_weekday(year, n, weekday_number, month)`
- `calendar_weekday(year, month, day)`
- `calendar_epoch_seconds(value)`
- `calendar_civil_from_epoch(seconds)`
- `calendar_is_valid_date_time(value)`
- `calendar_is_valid_clock(hour, minute, second)`
- `calendar_day_of_year(year, month, day)`
- `compare_compare_fields(left, right)`
- `week_weeks_in_year(first_weekday, rule_kind, rule_n, year)`
- `week_week_pair(first_weekday, rule_kind, rule_n, year, month, day)`
- `week_week_start(first_weekday, rule_kind, rule_n, week_year, week)`
- `arithmetic_add_fields(value, difference, subtract)`
- `instant_parse_shown_utc(text)`
- `instant_format_shown_utc(value)`
- `settings_context_new()`
- `settings_context_free(handle)`
- `settings_set_language(handle, text)`
- `settings_set_date_order(handle, us_order)`
- `settings_context_add_holiday(handle, date, name)`
- `settings_set_working_day(handle, start_seconds, end_seconds)`
- `parse_parse_date_text(handle, text, today = NULL)`
- `format_render(handle, value, pattern)`
- `working_step(handle, value, days, backward)`
- `recurrence_recurrence_new()`
- `recurrence_recurrence_free(handle)`
- `recurrence_recurrence_set_frequency(handle, settings, now = NULL, text)`
- `recurrence_set_anchor(handle, value)`
- `recurrence_set_lower(handle, value)`
- `recurrence_set_upper(handle, value)`
- `recurrence_recurrence_dates(handle, settings, now = NULL, low, high)`
- `working_is_working_time(handle, value)`
- `working_nearest(handle, value, later)`
- `business_arith_add_business_in(handle, value, difference, kind, subtract, day_start, day_seconds, week_days)`
- `business_arith_invert_business_in(handle, value, difference, kind, day_start, day_seconds, week_days)`
- `edge_calendar_civil_fields(text)`
- `edge_calendar_weekday_name(number)`
- `edge_calendar_weekday_number(name)`
- `edge_calendar_shown(value, with_clock)`
- `edge_calendar_ordinal_date(year, day)`
- `edge_calendar_numbered_day(number)`
- `edge_calendar_numbered_weekday(year, month, weekday, occurrence)`
- `edge_calendar_week_text(first_weekday, rule_kind, rule_n, value)`
- `edge_calendar_week_start_fields(first_weekday, rule_kind, rule_n, year, week)`
- `week_weekonerule_parse(text)`
- `week_weekrules_week_year_start_number(first_weekday, rule_kind, rule_n, year)`
- `week_weekrules_week_year_start(first_weekday, rule_kind, rule_n, year)`
- `week_weekrules_week_in_calendar_year(first_weekday, rule_kind, rule_n, year, month, day)`
- `arithmetic_add_interval(value, difference, kind, subtract)`
- `arithmetic_invert_interval(value, difference, kind)`
- `arithmetic_add_business(value, difference, kind, subtract, day_start, day_seconds, week_days)`
- `arithmetic_invert_business(value, difference, kind, day_start, day_seconds, week_days)`
- `arithmetic_calcmode_from_name(name)`
- `arithmetic_difference(from, to, calc_mode, day_start, day_seconds, week_days)`
- `arithmetic_check_size(difference, kind)`
- `arithmetic_range_interrupts(difference, kind, subtract)`
- `arithmetic_civil(function_name, left, right, subtract)`
- `compare_compare_durations(left, right, mode, kind, day_seconds, week_days)`
- `compare_compare_texts(left, right, settings)`
- `interval_calc_from_name(name)`
- `interval_mode_name(mode)`
- `interval_kind_name(kind)`
- `interval_kind_from_name(name)`
- `interval_interval_field_text(difference, mode, kind)`
- `interval_interval_text(difference, mode, kind)`
- `interval_interval_text_carry(difference, mode, kind)`
- `interval_interval_normalized(difference, mode, kind, day_seconds, week_days)`
- `interval_interval_length_seconds(difference, mode, kind, day_seconds, week_days)`
- `interval_interval_convert(difference, mode, kind, to_kind, day_seconds, week_days)`
- `interval_interval_combine(left, right, mode, kind, subtract, normalize, day_seconds, week_days)`
- `interval_interval_compare(left, right, mode, kind, day_seconds, week_days)`
- `interval_interval_render(difference, mode, kind, pattern, day_seconds, week_days)`
- `interval_interval_render_with(difference, mode, kind, pattern, day_seconds, week_days, calc, decimals)`
- `interval_interval_parse(text, mode_word, no_normalize, kind, day_seconds, week_days)`
- `interval_interval_parse_words(text, mode_word, no_normalize, kind, day_seconds, week_days, settings)`
- `date_set_datevalue_from_civil(zone, fields, prefer_dst)`
- `date_set_datevalue_from_utc(zone, utc)`
- `date_set_datevalue_in_zone(handle, zone)`
- `date_set_datevalue_with_field(handle, field, value, has_flag, flag)`
- `date_set_datevalue_with_field_text(handle, field, value, has_flag, flag)`
- `date_set_datevalue_free(handle)`
- `date_set_datevalue_zone(handle)`
- `date_set_datevalue_compact(handle)`
- `date_set_datevalue_fields(handle)`
- `date_set_datevalue_utc_fields(handle)`
- `date_set_datevalue_epoch_seconds(handle)`
- `date_set_datevalue_fields_in(handle, zone)`
- `business_calendar_new(settings, now = NULL)`
- `business_calendar_free(handle)`
- `business_calendar_hours(handle)`
- `business_calendar_len(handle)`
- `business_calendar_is_empty(handle)`
- `business_calendar_list(handle, year)`
- `business_calendar_labels_on(handle, value)`
- `business_calendar_is_working_day(handle, value)`
- `business_calendar_is_working_moment(handle, value, check_time)`
- `business_calendar_next(handle, value, offset, check_time)`
- `business_calendar_previous(handle, value, offset, check_time)`
- `business_calendar_nearest(handle, value, later)`
- `error_error_from_code(code)`
- `encoding_is_known(name)`
- `encoding_decode(name, bytes)`
- `encoding_auto_candidates(language)`
- `language_wordtable_month_of(language, word)`
- `language_wordtable_weekday_of(language, word)`
- `language_wordtable_ordinal(language, number)`
- `language_wordtable_to_english(language, text, names)`
- `navigation_weekday_from_text(language, text)`
- `navigation_utc_seconds(zone, local)`
- `supplied_date_text_flags(text)`
- `supplied_time_text_flags(text)`
- `parse_short_year(two_digits, rule_kind, rule_n, current_year)`
- `parse_parse_iso_date(text, today = NULL, rule_kind, rule_n)`
- `parse_text_read_time_text(text)`
- `pattern_parse_with_pattern(handle, pattern, text)`
- `recurrence_recurrence_frequency_text(handle)`
- `recurrence_recurrence_describe(handle)`
- `recurrence_recurrence_modifier_text(handle)`
- `recurrence_recurrence_nth(handle, settings, now = NULL, n)`
- `recurrence_frequency_parse(text)`
- `recurrence_frequency_text(text)`
- `recurrence_frequency_is_fixed_date(text)`
- `recurrence_shown(value)`
- `settings_context_get(handle, name)`
- `settings_context_first_weekday(handle)`
- `settings_context_us_order(handle)`
- `settings_context_all_hours(handle)`
- `settings_context_nearest_prefers_later(handle)`
- `zone_events_seconds_of(value)`
- `zone_events_fields_from(seconds)`
- `text_session_shown(value)`
<!-- functions:end -->

## Functions that this package does not have

<!-- unavailable:start -->
- `interval::Schedule::new`: a schedule is the two numbers `day_seconds` and `week_days` in each C function; the function checks them
- `interval::Schedule::standard_week`: the schedule 28800 and 5 is two plain numbers in the C call
- `interval::Schedule::day_seconds`: a schedule is two plain numbers; the caller has them
- `interval::Schedule::week_days`: a schedule is two plain numbers; the caller has them
- `interval::Interval::zero`: an interval is the plain struct `rm_datelogic_difference`; the zero struct is the zero interval
- `interval::Interval::new`: the struct with mode and type is the interval; every C function checks it
- `interval::Interval::fields`: the fields are the members of the struct
- `interval::Interval::mode`: the mode is an argument of each C function
- `interval::Interval::kind`: the type is an argument of each C function
- `interval::Interval::with_default_kind`: the C caller gives the type; `rm_datelogic_interval_interval_parse` gives the default type
- `interval::Interval::with_fields`: the caller writes the members of the struct
- `interval::Interval::change`: takes a list of Rust enum entries; the C caller sets the struct members and calls `rm_datelogic_interval_interval_normalized`
- `date_set::DateValue::from_parsed`: `Parsed` has no C form; a C program calls `rm_datelogic_parse_parse_date_text`, then `rm_datelogic_date_set_datevalue_from_civil` with the fields and the zone
- `date_set::replace`: takes a borrowed `Current` and a tree of `SetArg` enums, which have no C form; `rm_datelogic_date_set_datevalue_with_field` and `_with_field_text` cover the change of one field
- `week::WeekRules::new`: a week configuration is the three numbers `first_weekday`, `rule_kind`, `rule_n` in each C function, which checks them
- `week::WeekRules::first_weekday`: the number is an argument of each C function
- `week::WeekRules::rule`: the rule is an argument of each C function
- `week::WeekRules::with_first_weekday`: the caller changes the number `first_weekday`
- `working::Hours::from_context`: the C functions of working time build the hours from the settings handle inside
- `format::Moment::from_parsed`: `Moment` is an inner Rust value; `rm_datelogic_format_render` takes the date-time struct
- `language::OrdinalStyle::text`: the ordinal style is inside the word table; `rm_datelogic_language_wordtable_ordinal` writes the text
- `language::WordTable::english`: a word table is chosen by the language name in each C language function; this call returns or takes a Rust table, or another C function covers it
- `language::WordTable::selected`: a word table is chosen by the language name in each C language function; this call returns or takes a Rust table, or another C function covers it
- `language::WordTable::for_language`: a word table is chosen by the language name in each C language function; this call returns or takes a Rust table, or another C function covers it
- `language::WordTable::french`: a word table is chosen by the language name in each C language function; this call returns or takes a Rust table, or another C function covers it
- `language::WordTable::relative_day`: a word table is chosen by the language name in each C language function; this call returns or takes a Rust table, or another C function covers it
- `language::WordTable::phrases_to_english`: a word table is chosen by the language name in each C language function; this call returns or takes a Rust table, or another C function covers it
- `language::WordTable::english_names`: a word table is chosen by the language name in each C language function; this call returns or takes a Rust table, or another C function covers it
- `language::WordTable::words_to_english`: a word table is chosen by the language name in each C language function; this call returns or takes a Rust table, or another C function covers it
- `language::WordTable::to_english_phrase`: a word table is chosen by the language name in each C language function; this call returns or takes a Rust table, or another C function covers it
- `navigation::read_source`: takes a `Source`, a `Context` with a `WordTable`, or a Rust enum; the C program uses `rm_datelogic_navigation_utc_seconds` and the date_set functions
- `navigation::navigate`: takes a `Source`, a `Context` with a `WordTable`, or a Rust enum; the C program uses `rm_datelogic_navigation_utc_seconds` and the date_set functions
- `offset_text::OffsetParsed::offset_text`: takes `ZoneNames` or returns `OffsetParsed`, inner Rust values; the text of a zone offset is covered by the date_set and zone functions
- `offset_text::OffsetParsed::formatted`: takes `ZoneNames` or returns `OffsetParsed`, inner Rust values; the text of a zone offset is covered by the date_set and zone functions
- `offset_text::parse_offset_datetime`: takes `ZoneNames` or returns `OffsetParsed`, inner Rust values; the text of a zone offset is covered by the date_set and zone functions
- `one_call::read_interval`: takes a borrowed `Schedule`, an `Interval` with `Option` text or a slice of words, which a C program cannot build; the interval functions take the plain structs
- `one_call::convert_named`: takes a borrowed `Schedule`, an `Interval` with `Option` text or a slice of words, which a C program cannot build; the interval functions take the plain structs
- `one_call::read_interval_words`: takes a borrowed `Schedule`, an `Interval` with `Option` text or a slice of words, which a C program cannot build; the interval functions take the plain structs
- `one_call::date_mode`: takes a borrowed `Schedule`, an `Interval` with `Option` text or a slice of words, which a C program cannot build; the interval functions take the plain structs
- `one_call::check_interval_mode`: takes a borrowed `Schedule`, an `Interval` with `Option` text or a slice of words, which a C program cannot build; the interval functions take the plain structs
- `one_call::check_operand`: takes a borrowed `Schedule`, an `Interval` with `Option` text or a slice of words, which a C program cannot build; the interval functions take the plain structs
- `parse::parse_iso_date_with`: takes a Rust `Options`, `Parsed` or `ShortYearRule` with `WeekRules` objects, which have no C form; `rm_datelogic_parse_parse_date_text` and `rm_datelogic_parse_parse_iso_date` cover the text
- `parse::parse_date_text_with`: takes a Rust `Options`, `Parsed` or `ShortYearRule` with `WeekRules` objects, which have no C form; `rm_datelogic_parse_parse_date_text` and `rm_datelogic_parse_parse_iso_date` cover the text
- `parse_text::Options::skip`: mutates a Rust `Options` object, which has no C form
- `parse_text::parse_instant`: takes a Rust `Options`, `Parsed` or `ShortYearRule` with `WeekRules` objects, which have no C form; `rm_datelogic_parse_parse_date_text` and `rm_datelogic_parse_parse_iso_date` cover the text
- `parse_text::replace_time`: takes a Rust `Options`, `Parsed` or `ShortYearRule` with `WeekRules` objects, which have no C form; `rm_datelogic_parse_parse_date_text` and `rm_datelogic_parse_parse_iso_date` cover the text
- `partial::Stored::from_parsed`: `Stored` is an inner Rust value with a borrowed zone label; the C program keeps the date-time struct and the zone name and calls the date_set functions
- `partial::Stored::civil`: `Stored` is an inner Rust value with a borrowed zone label; the C program keeps the date-time struct and the zone name and calls the date_set functions
- `partial::Stored::with_field`: `Stored` is an inner Rust value with a borrowed zone label; the C program keeps the date-time struct and the zone name and calls the date_set functions
- `partial::Stored::converted`: `Stored` is an inner Rust value with a borrowed zone label; the C program keeps the date-time struct and the zone name and calls the date_set functions
- `partial::Stored::utc_fields`: `Stored` is an inner Rust value with a borrowed zone label; the C program keeps the date-time struct and the zone name and calls the date_set functions
- `partial::Stored::local_fields`: `Stored` is an inner Rust value with a borrowed zone label; the C program keeps the date-time struct and the zone name and calls the date_set functions
- `partial::Stored::zone_label`: `Stored` is an inner Rust value with a borrowed zone label; the C program keeps the date-time struct and the zone name and calls the date_set functions
- `partial::parse_date_only`: takes `Stored`, a Rust `Options` and an `Option` list of tokens; a C program calls `rm_datelogic_parse_parse_date_text` and the date_set functions
- `partial::parse_time_only`: takes `Stored`, a Rust `Options` and an `Option` list of tokens; a C program calls `rm_datelogic_parse_parse_date_text` and the date_set functions
- `partial::parse_prefix`: takes `Stored`, a Rust `Options` and an `Option` list of tokens; a C program calls `rm_datelogic_parse_parse_date_text` and the date_set functions
- `serialized::FieldKind::from_name`: works on the `Context` settings, `SerializedForm` or the reading structs of the sheet add-in, which have no C form; `rm_datelogic_parse_parse_date_text` and the interval parse cover the text
- `serialized::BusinessDay::from_context`: works on the `Context` settings, `SerializedForm` or the reading structs of the sheet add-in, which have no C form; `rm_datelogic_parse_parse_date_text` and the interval parse cover the text
- `serialized::split_fields`: works on the `Context` settings, `SerializedForm` or the reading structs of the sheet add-in, which have no C form; `rm_datelogic_parse_parse_date_text` and the interval parse cover the text
- `serialized::date_text`: works on the `Context` settings, `SerializedForm` or the reading structs of the sheet add-in, which have no C form; `rm_datelogic_parse_parse_date_text` and the interval parse cover the text
- `serialized::join_fields`: works on the `Context` settings, `SerializedForm` or the reading structs of the sheet add-in, which have no C form; `rm_datelogic_parse_parse_date_text` and the interval parse cover the text
- `serialized::read_date`: works on the `Context` settings, `SerializedForm` or the reading structs of the sheet add-in, which have no C form; `rm_datelogic_parse_parse_date_text` and the interval parse cover the text
- `serialized::read_duration`: works on the `Context` settings, `SerializedForm` or the reading structs of the sheet add-in, which have no C form; `rm_datelogic_parse_parse_date_text` and the interval parse cover the text
- `supplied::parse_pattern`: takes the Rust `Options` and the `Parsed` result; a C program calls `rm_datelogic_pattern_parse_with_pattern`
- `config::read_from_disk`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `config::Config::new`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `config::Config::set_zone_service`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `config::Config::names`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `config::Config::context`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `config::Config::context_mut`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `config::Config::set`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `config::Config::load_text`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `config::Config::search_limit`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `config::Config::get_text`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `config::Config::get_typed`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `events::EventSet::new`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the settings events with the recurrence functions
- `events::EventSet::len`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the settings events with the recurrence functions
- `events::EventSet::is_empty`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the settings events with the recurrence functions
- `events::EventSet::events`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the settings events with the recurrence functions
- `events::EventSet::at_instant`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the settings events with the recurrence functions
- `events::EventSet::states`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the settings events with the recurrence functions
- `events::EventSet::totals`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the settings events with the recurrence functions
- `lifecycle::Kind::name`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Kind::from_name`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ItemKind::from_name`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Via::from_name`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Item::create`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Item::item_kind`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Item::as_value`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Item::as_value_mut`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Item::services`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Item::add_holiday`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Item::configure`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Item::setting`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Item::setting_names`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::kind`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::predicates`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::input`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::error`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::take_error`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::parse`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::set_field`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::set_date`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::parse_time`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::parse_date_only`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::change_zone`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::serialized`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::fields`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::configure`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::set_frequency`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::set_date_field`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::store_error_code`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::parse_pattern`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::set_date_value`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::civil`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::read_civil`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::occurrences`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::occurrence`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::occurrence_step`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::set_modifiers`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::recurrence_date`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::modifier_list`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `recurrence::parse_words`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::error`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::clear_error`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::field`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::effective_anchor`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::set_frequency_words`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::parse`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::parse_serialized`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::parse_arguments`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::from_function_arguments`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::set_field`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::set_limit_before_modifiers`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::set_modifiers`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::step`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `settings::Context::fixed`: the settings handle is made by `rm_datelogic_settings_context_new`; the C handle has the fixed defaults
- `settings::Context::set`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::keep_clock`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::use_system_clock`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::add_event`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::holidays`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::events`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::clock`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::zone`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::business_week`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::business_day`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::week_one_rule`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::month_year_order`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::short_year_rule`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `zone_events::load`: takes or returns Rust `Event` lists with the `Context` and `WordTable`; `rm_datelogic_zone_events_seconds_of` and `_fields_from` cover the plain conversions
- `zone_events::active_at`: takes or returns Rust `Event` lists with the `Context` and `WordTable`; `rm_datelogic_zone_events_seconds_of` and `_fields_from` cover the plain conversions
- `zone_events::changes`: takes or returns Rust `Event` lists with the `Context` and `WordTable`; `rm_datelogic_zone_events_seconds_of` and `_fields_from` cover the plain conversions
- `text_session::TextSession::new`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::set`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::load`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::get`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::read`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::read_pattern`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::read_onto`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::kept_read`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::kept_read_pattern`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::kept_read_onto`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::kept_value`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::write`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::duration`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::duration_write`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::read_bytes`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::repeat`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
<!-- unavailable:end -->

## Release notes

- 0.1.0: first version. All functions of the C library, vectors, `POSIXct` and `Date`, settings in
  the way of R, errors as conditions.

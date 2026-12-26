# ricemath.datelogic for MATLAB and GNU Octave

This package gives the calendar and date functions of the ricemath datelogic library to MATLAB and
GNU Octave. The package has no date logic of its own. Each function sends its arguments to the
library and gives the result back.

## Install from the source folder

You need the source folder, a C compiler, and the Rust toolchain to build the C library.

1. Build the C library in the main folder: `cargo build --release -p ricemath-datelogic-capi`.
2. Build the gateway. In GNU Octave, run this in the folder `matlab/`:
   `mkoctfile --mex -I../capi/include -Igenerated -L../target/release -lricemath_datelogic_capi -Wl,-rpath,$PWD/../target/release -o ricemath_datelogic_mex src/ricemath_datelogic_mex.c`.
   In MATLAB, run `build_mex('<folder of the library>', '<folder capi/include>')`.
3. Add the folder `matlab/` to the path: `addpath('matlab')`.

The package folder is `+ricemath/+datelogic/`. Call a function with its full name, for example
`ricemath.datelogic.calendar_weekday(2040, 2, 29)`.

## Example

```matlab
w = ricemath.datelogic.calendar_weekday(2040, 2, 29);
printf('%d\n', w);
n = ricemath.datelogic.calendar_day_number(2040, 3, 7);
d = ricemath.datelogic.calendar_date_of_day_number(n);
printf('%d-%02d-%02d\n', d(1), d(2), d(3));
s = ricemath.datelogic.calendar_epoch_seconds('2040-03-07 12:00:00');
printf('%d\n', s);
r = ricemath.datelogic.encoding_is_known({'utf-8', 'no-such-encoding'});
printf('%d %d\n', r{1}, r{2});
try
  ricemath.datelogic.calendar_days_in_month(2040, 13);
catch err
  disp(err.identifier);
  disp(err.message);
end
```

## Output

```text
3
2040-03-07
2204236800
1 0
ricemath:datelogic:error
error: argument none: set/invalid-arguments
```

## Values

- A number is a real number with a whole value. A value that is not whole, not a number, or too large is an error.
- A date is a date vector `[year month day]` or `[year month day hour minute second]`, ISO text
  `YYYY-MM-DD` or `YYYY-MM-DD HH:MM:SS`, or a `datetime` object when your MATLAB has `datetime`.
  GNU Octave has no `datetime`: use a date vector or ISO text there. A date result is a date vector of 6 numbers.
- A text is a character row.
- A cell array of texts, numbers or dates works element by element. The result is a cell array of the same size.
  All cell arrays in one call must have the same size.
- A function with more than one result gives them in the order of the list of the function.
- A result that is true or false is the number 1 or 0.

## The present time

The present time is an argument of the function (`now` or `today`). When you leave it out, or give an
empty value (`[]`), the package takes the clock of the system (UTC) at the moment of the call. Give
the argument yourself when you need the same result on each run.

## Settings

The library has settings: language, date order, holidays and working day. In the way of MATLAB,
they are arguments of the function. In this version, only the functions with no settings handle are
in the package (see the list below).

## Errors

A call that the library rejects gives a MATLAB error with the identifier `ricemath:datelogic:<kind>`.
The message has this form: `<kind>: argument <name>: <reason>`. Catch it with `try` and `catch`;
the process does not stop.

- `error`: the library gives a typed error. The reason is its code, for example `set/invalid-arguments`. The argument is `none` when no one argument caused the error.
- `invalid_argument`: MATLAB cannot give the value to the library, for example a text where a number is needed. The message names the argument.
- `invalid_utf8`, `null_pointer`, `buffer_too_small`, `panic`: the status of the C library.

## Functions

Each function has the name of its C function without the prefix `rm_datelogic_`.

<!-- functions:start -->
- `calendar_is_leap_year(year: int)` returns out: number
- `calendar_days_in_year(year: int)` returns out: number
- `calendar_days_in_month(year: int, month: int)` returns out: number
- `calendar_day_number(year: int, month: int, day: int)` returns out: number
- `calendar_date_of_day_number(number: int)` returns out: date vector
- `calendar_days_in_all_months(year: int)` returns out: 1x12 vector
- `calendar_expand_short_year(two_digits: int, current_year: int)` returns out: number
- `calendar_date_of_ordinal(year: int, ordinal: int)` returns out_month: number, out_day: number
- `calendar_nth_weekday(year: int, n: int, weekday_number: int, month: int)` returns out_found: number, out: date vector
- `calendar_weekday(year: int, month: int, day: int)` returns out: number
- `calendar_epoch_seconds(value: date)` returns out: number
- `calendar_civil_from_epoch(seconds: int)` returns out: date vector
- `calendar_is_valid_date_time(value: date)` returns out: number
- `calendar_is_valid_clock(hour: int, minute: int, second: int)` returns out: number
- `calendar_day_of_year(year: int, month: int, day: int)` returns out: number
- `compare_compare_fields(left: vector, right: vector)` returns out: number
- `week_weeks_in_year(first_weekday: int, rule_kind: int, rule_n: int, year: int)` returns out: number
- `week_week_pair(first_weekday: int, rule_kind: int, rule_n: int, year: int, month: int, day: int)` returns out_week_year: number, out_week: number
- `week_week_start(first_weekday: int, rule_kind: int, rule_n: int, week_year: int, week: int)` returns out: date vector
- `instant_parse_shown_utc(text: text)` returns out: date vector
- `instant_format_shown_utc(value: date)` returns buffer: text
- `edge_calendar_civil_fields(text: text)` returns out: date vector
- `edge_calendar_weekday_name(number: int)` returns buffer: text
- `edge_calendar_weekday_number(name: text)` returns out: number
- `edge_calendar_shown(value: date, with_clock: int)` returns buffer: text
- `edge_calendar_ordinal_date(year: int, day: number)` returns out: date vector, found: number, has_fraction: number
- `edge_calendar_numbered_day(number: int)` returns out: date vector, found: number
- `edge_calendar_numbered_weekday(year: int, month: int, weekday: int, occurrence: int)` returns out: date vector, found: number
- `edge_calendar_week_text(first_weekday: int, rule_kind: int, rule_n: int, value: date)` returns buffer: text
- `edge_calendar_week_start_fields(first_weekday: int, rule_kind: int, rule_n: int, year: int, week: int)` returns out: date vector
- `week_weekonerule_parse(text: text)` returns out_kind: number, out_n: number
- `week_weekrules_week_year_start_number(first_weekday: int, rule_kind: int, rule_n: int, year: int)` returns out: number
- `week_weekrules_week_year_start(first_weekday: int, rule_kind: int, rule_n: int, year: int)` returns out: date vector
- `week_weekrules_week_in_calendar_year(first_weekday: int, rule_kind: int, rule_n: int, year: int, month: int, day: int)` returns out: number
- `arithmetic_calcmode_from_name(name: text)` returns out: number
- `arithmetic_civil(function: text, left: text, right: text, subtract: int)` returns buffer: text
- `interval_calc_from_name(name: text)` returns out: number
- `interval_mode_name(mode: int)` returns buffer: text
- `interval_kind_name(kind: int)` returns buffer: text
- `interval_kind_from_name(name: text)` returns out: number
- `error_error_from_code(code: text)` returns out: number
- `encoding_is_known(name: text)` returns out: number
- `encoding_decode(name: text, bytes: text)` returns buffer: text
- `encoding_auto_candidates(language: text)` returns buffer: text
- `language_wordtable_month_of(language: text, word: text)` returns out: number
- `language_wordtable_weekday_of(language: text, word: text)` returns out: number
- `language_wordtable_ordinal(language: text, number: int)` returns buffer: text
- `language_wordtable_to_english(language: text, text: text, names: int)` returns buffer: text
- `navigation_weekday_from_text(language: text, text: text)` returns out: number
- `navigation_utc_seconds(zone: text, local: date)` returns out: number
- `supplied_date_text_flags(text: text)` returns out: number
- `supplied_time_text_flags(text: text)` returns out: number
- `parse_short_year(two_digits: int, rule_kind: int, rule_n: int, current_year: int)` returns out: number
- `parse_parse_iso_date(text: text, today: date, rule_kind: int, rule_n: int)` returns out: date vector
- `parse_text_read_time_text(text: text)` returns out: number
- `recurrence_frequency_parse(text: text)` returns 
- `recurrence_frequency_text(text: text)` returns buffer: text
- `recurrence_frequency_is_fixed_date(text: text)` returns out: number
- `recurrence_shown(value: date)` returns buffer: text
- `zone_events_seconds_of(value: date)` returns out: number
- `zone_events_fields_from(seconds: int)` returns out: date vector
- `text_session_shown(value: date)` returns buffer: text
<!-- functions:end -->

## Functions that this package does not have

Each line gives the reason.

<!-- open:start -->
- `arithmetic_add_fields`: takes a difference struct of seven fields, which this package does not convert
- `settings_context_new`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
- `settings_context_free`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
- `settings_set_language`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
- `settings_set_date_order`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
- `settings_context_add_holiday`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
- `settings_set_working_day`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
- `parse_parse_date_text`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
- `format_render`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
- `working_step`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
- `recurrence_recurrence_new`: takes a recurrence handle, an opaque pointer that this package has no MATLAB object for
- `recurrence_recurrence_free`: takes a recurrence handle, an opaque pointer that this package has no MATLAB object for
- `recurrence_recurrence_set_frequency`: takes a recurrence handle, an opaque pointer that this package has no MATLAB object for
- `recurrence_set_anchor`: takes a recurrence handle, an opaque pointer that this package has no MATLAB object for
- `recurrence_set_lower`: takes a recurrence handle, an opaque pointer that this package has no MATLAB object for
- `recurrence_set_upper`: takes a recurrence handle, an opaque pointer that this package has no MATLAB object for
- `recurrence_recurrence_dates`: takes a recurrence handle, an opaque pointer that this package has no MATLAB object for
- `working_is_working_time`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
- `working_nearest`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
- `business_arith_add_business_in`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
- `business_arith_invert_business_in`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
- `arithmetic_add_interval`: takes a difference struct of seven fields, which this package does not convert
- `arithmetic_invert_interval`: takes a difference struct of seven fields, which this package does not convert
- `arithmetic_add_business`: takes a difference struct of seven fields, which this package does not convert
- `arithmetic_invert_business`: takes a difference struct of seven fields, which this package does not convert
- `arithmetic_difference`: takes a difference struct of seven fields, which this package does not convert
- `arithmetic_check_size`: takes a difference struct of seven fields, which this package does not convert
- `arithmetic_range_interrupts`: takes a difference struct of seven fields, which this package does not convert
- `compare_compare_durations`: takes a difference struct of seven fields, which this package does not convert
- `compare_compare_texts`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
- `interval_interval_field_text`: takes a difference struct of seven fields, which this package does not convert
- `interval_interval_text`: takes a difference struct of seven fields, which this package does not convert
- `interval_interval_text_carry`: takes a difference struct of seven fields, which this package does not convert
- `interval_interval_normalized`: takes a difference struct of seven fields, which this package does not convert
- `interval_interval_length_seconds`: takes a difference struct of seven fields, which this package does not convert
- `interval_interval_convert`: takes a difference struct of seven fields, which this package does not convert
- `interval_interval_combine`: takes a difference struct of seven fields, which this package does not convert
- `interval_interval_compare`: takes a difference struct of seven fields, which this package does not convert
- `interval_interval_render`: takes a difference struct of seven fields, which this package does not convert
- `interval_interval_render_with`: takes a difference struct of seven fields, which this package does not convert
- `interval_interval_parse`: takes a difference struct of seven fields, which this package does not convert
- `interval_interval_parse_words`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
- `date_set_datevalue_from_civil`: takes a date value handle, an opaque pointer that this package has no MATLAB object for
- `date_set_datevalue_from_utc`: takes a date value handle, an opaque pointer that this package has no MATLAB object for
- `date_set_datevalue_in_zone`: takes a date value handle, an opaque pointer that this package has no MATLAB object for
- `date_set_datevalue_with_field`: takes a date value handle, an opaque pointer that this package has no MATLAB object for
- `date_set_datevalue_with_field_text`: takes a date value handle, an opaque pointer that this package has no MATLAB object for
- `date_set_datevalue_free`: takes a date value handle, an opaque pointer that this package has no MATLAB object for
- `date_set_datevalue_zone`: takes a date value handle, an opaque pointer that this package has no MATLAB object for
- `date_set_datevalue_compact`: takes a date value handle, an opaque pointer that this package has no MATLAB object for
- `date_set_datevalue_fields`: takes a date value handle, an opaque pointer that this package has no MATLAB object for
- `date_set_datevalue_utc_fields`: takes a date value handle, an opaque pointer that this package has no MATLAB object for
- `date_set_datevalue_epoch_seconds`: takes a date value handle, an opaque pointer that this package has no MATLAB object for
- `date_set_datevalue_fields_in`: takes a date value handle, an opaque pointer that this package has no MATLAB object for
- `business_calendar_new`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
- `business_calendar_free`: takes a business calendar handle, an opaque pointer that this package has no MATLAB object for
- `business_calendar_hours`: takes a business calendar handle, an opaque pointer that this package has no MATLAB object for
- `business_calendar_len`: takes a business calendar handle, an opaque pointer that this package has no MATLAB object for
- `business_calendar_is_empty`: takes a business calendar handle, an opaque pointer that this package has no MATLAB object for
- `business_calendar_list`: takes a business calendar handle, an opaque pointer that this package has no MATLAB object for
- `business_calendar_labels_on`: takes a business calendar handle, an opaque pointer that this package has no MATLAB object for
- `business_calendar_is_working_day`: takes a business calendar handle, an opaque pointer that this package has no MATLAB object for
- `business_calendar_is_working_moment`: takes a business calendar handle, an opaque pointer that this package has no MATLAB object for
- `business_calendar_next`: takes a business calendar handle, an opaque pointer that this package has no MATLAB object for
- `business_calendar_previous`: takes a business calendar handle, an opaque pointer that this package has no MATLAB object for
- `business_calendar_nearest`: takes a business calendar handle, an opaque pointer that this package has no MATLAB object for
- `pattern_parse_with_pattern`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
- `recurrence_recurrence_frequency_text`: takes a recurrence handle, an opaque pointer that this package has no MATLAB object for
- `recurrence_recurrence_describe`: takes a recurrence handle, an opaque pointer that this package has no MATLAB object for
- `recurrence_recurrence_modifier_text`: takes a recurrence handle, an opaque pointer that this package has no MATLAB object for
- `recurrence_recurrence_nth`: takes a recurrence handle, an opaque pointer that this package has no MATLAB object for
- `settings_context_get`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
- `settings_context_first_weekday`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
- `settings_context_us_order`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
- `settings_context_all_hours`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
- `settings_context_nearest_prefers_later`: takes a settings handle, an opaque pointer that this package has no MATLAB object for
<!-- open:end -->

These names have no C function. Each line gives the reason.

<!-- rust:start -->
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
<!-- rust:end -->

## Release notes

- 0.1.0: first version. The calendar, text, and interval-free functions that take numbers, texts and
  dates; scenario replay and tests in GNU Octave. The functions with a handle or a difference
  struct are not in this version, and the list above gives the reason for each one.

# pyrmathdatelogic

`pyrmathdatelogic` is a Python package for date logic. It reads dates written in many forms and
languages, adds and subtracts intervals, finds the weekday of a date, counts business days, and
lists dates that repeat. It uses the C library of ricemath-datelogic through `ctypes`. The package
has no other dependency. It has type annotations and the marker file `py.typed`.

## Install from the source folder

You need Python 3.9 or newer, a Rust toolchain, and `pip`. Run these commands in the repository.

```sh
cargo build --release -p ricemath-datelogic-capi
cp target/release/libricemath_datelogic_capi.so python/src/pyrmathdatelogic/
pip install ./python
```

On macOS the library is `libricemath_datelogic_capi.dylib`. On Windows it is
`ricemath_datelogic_capi.dll`. Copy the file that your system makes.

## Example

```python
import datetime

import pyrmathdatelogic as dl

today = datetime.datetime(2040, 2, 29, 12, 0, 0, tzinfo=datetime.timezone.utc)
with dl.Settings(language="en") as settings:
    date = dl.parse_parse_date_text(settings, "March 7 2040", today=today)
    print(date)
    print(dl.arithmetic_add_interval(date, dl.Difference(months=1), 2, 0))
    print(dl.arithmetic_add_interval(date, datetime.timedelta(days=30), 0, 0))
print(dl.calendar_weekday(2040, 2, 29))
try:
    dl.calendar_days_in_month(2040, 13)
except dl.DatelogicError as error:
    print(error.kind, error.argument, error.reason)
```

## Output

```text
2040-03-07 00:00:00+00:00
2040-04-07 00:00:00+00:00
2040-04-06 00:00:00+00:00
3
error None set/invalid-arguments
```

## Values

- Each date-time goes in and out as `datetime.datetime`. A value without a time zone is read as
  offset 0. A value with microseconds is not valid: the library works in whole seconds.
- Each interval goes in and out as `datetime.timedelta` when it has no years and no months.
  A `timedelta` that is negative is not valid; use the argument `subtract`.
- A year or an offset that Python cannot hold (year 0, a year above 9999, an offset of a day or
  more) comes back as `pyrmathdatelogic.DateTime`. An interval with years or months comes back as
  `pyrmathdatelogic.Difference`. Both types are also valid as input.
- A function that needs the present time has the keyword argument `now` or `today`. When you leave
  it out, the package reads the clock of the system and uses it in UTC with whole seconds. Give the
  argument when you need the same result at each run.
- The argument `kind` of an interval is a number: 0 exact, 1 semi, 2 approximate, 3 estimated. The
  argument `subtract` is 0 to add and 1 to subtract. Use `interval_kind_from_name` and
  `arithmetic_calcmode_from_name` to get a number from a name.

## Settings

`Settings(language=None, us_order=None, holidays=None, working_day=None)` makes the settings.
`language` is a language name, for example `"de"`. `us_order` is `True` for month before day in a
number date. `holidays` is a mapping from a `datetime.date` (or an ISO text) to the name of the
holiday. `working_day` is a pair of `datetime.time` values, or of seconds after midnight. Use the
object in a `with` block, or call `close()`. The classes `Recurrence`, `DateValue` and
`BusinessCalendar` work the same way: each one frees its C handle with `close()`.

## Errors

A call that the library rejects raises `pyrmathdatelogic.DatelogicError`. It has three members:

- `kind`: `error` when the library gives a typed error, `invalid-argument` when Python cannot give
  the value to the library, and also `null-pointer`, `invalid-utf8`, `buffer-too-small`, `panic`
  and `closed` (a handle that you freed).
- `argument`: the name of the argument that caused the error, or `None` when no one argument did.
- `reason`: the code of the typed error, for example `parse/empty`, or a short word.

The process does not stop. You can catch the error and call the next function.

## Functions

Each function has the name of its C function without the prefix `rm_datelogic_`. The result of a
function with more than one output is a tuple. The arguments of a text are `str`.

<!-- functions:start -->
- `calendar_is_leap_year(year: int) -> bool`
- `calendar_days_in_year(year: int) -> int`
- `calendar_days_in_month(year: int, month: int) -> int`
- `calendar_day_number(year: int, month: int, day: int) -> int`
- `calendar_date_of_day_number(number: int) -> datetime.datetime | DateTime`
- `calendar_days_in_all_months(year: int) -> int`
- `calendar_expand_short_year(two_digits: int, current_year: int) -> int`
- `calendar_date_of_ordinal(year: int, ordinal: int) -> tuple[int, int]`
- `calendar_nth_weekday(year: int, n: int, weekday_number: int, month: int) -> tuple[bool, datetime.datetime | DateTime]`
- `calendar_weekday(year: int, month: int, day: int) -> int`
- `calendar_epoch_seconds(value: DateTimeLike) -> int`
- `calendar_civil_from_epoch(seconds: int) -> datetime.datetime | DateTime`
- `calendar_is_valid_date_time(value: DateTimeLike) -> bool`
- `calendar_is_valid_clock(hour: int, minute: int, second: int) -> bool`
- `calendar_day_of_year(year: int, month: int, day: int) -> int`
- `compare_compare_fields(left: Sequence[int], right: Sequence[int]) -> int`
- `week_weeks_in_year(first_weekday: int, rule_kind: int, rule_n: int, year: int) -> int`
- `week_week_pair(first_weekday: int, rule_kind: int, rule_n: int, year: int, month: int, day: int) -> tuple[int, int]`
- `week_week_start(first_weekday: int, rule_kind: int, rule_n: int, week_year: int, week: int) -> datetime.datetime | DateTime`
- `arithmetic_add_fields(value: DateTimeLike, difference: DifferenceLike, subtract: int) -> datetime.datetime | DateTime`
- `instant_parse_shown_utc(text: str) -> datetime.datetime | DateTime`
- `instant_format_shown_utc(value: DateTimeLike) -> str`
- `settings_context_new() -> Settings`
- `settings_context_free(handle: Settings) -> None`
- `settings_set_language(handle: Settings, text: str) -> None`
- `settings_set_date_order(handle: Settings, us_order: int) -> None`
- `settings_context_add_holiday(handle: Settings, date: str, name: str) -> None`
- `settings_set_working_day(handle: Settings, start_seconds: int, end_seconds: int) -> None`
- `parse_parse_date_text(handle: Settings, text: str, *, today: DateTimeLike | None = None) -> datetime.datetime | DateTime`
- `format_render(handle: Settings, value: DateTimeLike, pattern: str) -> str`
- `working_step(handle: Settings, value: DateTimeLike, days: int, backward: int) -> datetime.datetime | DateTime`
- `recurrence_recurrence_new() -> Recurrence`
- `recurrence_recurrence_free(handle: Recurrence) -> None`
- `recurrence_recurrence_set_frequency(handle: Recurrence, settings: Settings, text: str, *, now: DateTimeLike | None = None) -> None`
- `recurrence_set_anchor(handle: Recurrence, value: DateTimeLike) -> None`
- `recurrence_set_lower(handle: Recurrence, value: DateTimeLike) -> None`
- `recurrence_set_upper(handle: Recurrence, value: DateTimeLike) -> None`
- `recurrence_recurrence_dates(handle: Recurrence, settings: Settings, low: DateTimeLike, high: DateTimeLike, *, now: DateTimeLike | None = None) -> list[datetime.datetime | DateTime]`
- `working_is_working_time(handle: Settings, value: DateTimeLike) -> bool`
- `working_nearest(handle: Settings, value: DateTimeLike, later: int) -> datetime.datetime | DateTime`
- `business_arith_add_business_in(handle: Settings, value: DateTimeLike, difference: DifferenceLike, kind: int, subtract: int, day_start: int, day_seconds: int, week_days: int) -> datetime.datetime | DateTime`
- `business_arith_invert_business_in(handle: Settings, value: DateTimeLike, difference: DifferenceLike, kind: int, day_start: int, day_seconds: int, week_days: int) -> datetime.datetime | DateTime`
- `edge_calendar_civil_fields(text: str) -> datetime.datetime | DateTime`
- `edge_calendar_weekday_name(number: int) -> str`
- `edge_calendar_weekday_number(name: str) -> int`
- `edge_calendar_shown(value: DateTimeLike, with_clock: int) -> str`
- `edge_calendar_ordinal_date(year: int, day: float) -> tuple[datetime.datetime | DateTime, bool, bool]`
- `edge_calendar_numbered_day(number: int) -> tuple[datetime.datetime | DateTime, bool]`
- `edge_calendar_numbered_weekday(year: int, month: int, weekday: int, occurrence: int) -> tuple[datetime.datetime | DateTime, bool]`
- `edge_calendar_week_text(first_weekday: int, rule_kind: int, rule_n: int, value: DateTimeLike) -> str`
- `edge_calendar_week_start_fields(first_weekday: int, rule_kind: int, rule_n: int, year: int, week: int) -> datetime.datetime | DateTime`
- `week_weekonerule_parse(text: str) -> tuple[int, int]`
- `week_weekrules_week_year_start_number(first_weekday: int, rule_kind: int, rule_n: int, year: int) -> int`
- `week_weekrules_week_year_start(first_weekday: int, rule_kind: int, rule_n: int, year: int) -> datetime.datetime | DateTime`
- `week_weekrules_week_in_calendar_year(first_weekday: int, rule_kind: int, rule_n: int, year: int, month: int, day: int) -> int`
- `arithmetic_add_interval(value: DateTimeLike, difference: DifferenceLike, kind: int, subtract: int) -> datetime.datetime | DateTime`
- `arithmetic_invert_interval(value: DateTimeLike, difference: DifferenceLike, kind: int) -> datetime.datetime | DateTime`
- `arithmetic_add_business(value: DateTimeLike, difference: DifferenceLike, kind: int, subtract: int, day_start: int, day_seconds: int, week_days: int) -> datetime.datetime | DateTime`
- `arithmetic_invert_business(value: DateTimeLike, difference: DifferenceLike, kind: int, day_start: int, day_seconds: int, week_days: int) -> datetime.datetime | DateTime`
- `arithmetic_calcmode_from_name(name: str) -> int`
- `arithmetic_difference(from_: DateTimeLike, to: DateTimeLike, calc_mode: int, day_start: int, day_seconds: int, week_days: int) -> tuple[datetime.timedelta | Difference, int]`
- `arithmetic_check_size(difference: DifferenceLike, kind: int) -> None`
- `arithmetic_range_interrupts(difference: DifferenceLike, kind: int, subtract: int) -> bool`
- `arithmetic_civil(function_name: str, left: str, right: str, subtract: int) -> str`
- `compare_compare_durations(left: DifferenceLike, right: DifferenceLike, mode: int, kind: int, day_seconds: int, week_days: int) -> int`
- `compare_compare_texts(left: str, right: str, settings: Settings) -> int`
- `interval_calc_from_name(name: str) -> int`
- `interval_mode_name(mode: int) -> str`
- `interval_kind_name(kind: int) -> str`
- `interval_kind_from_name(name: str) -> int`
- `interval_interval_field_text(difference: DifferenceLike, mode: int, kind: int) -> str`
- `interval_interval_text(difference: DifferenceLike, mode: int, kind: int) -> str`
- `interval_interval_text_carry(difference: DifferenceLike, mode: int, kind: int) -> str`
- `interval_interval_normalized(difference: DifferenceLike, mode: int, kind: int, day_seconds: int, week_days: int) -> datetime.timedelta | Difference`
- `interval_interval_length_seconds(difference: DifferenceLike, mode: int, kind: int, day_seconds: int, week_days: int) -> int`
- `interval_interval_convert(difference: DifferenceLike, mode: int, kind: int, to_kind: int, day_seconds: int, week_days: int) -> tuple[datetime.timedelta | Difference, int]`
- `interval_interval_combine(left: DifferenceLike, right: DifferenceLike, mode: int, kind: int, subtract: int, normalize: int, day_seconds: int, week_days: int) -> datetime.timedelta | Difference`
- `interval_interval_compare(left: DifferenceLike, right: DifferenceLike, mode: int, kind: int, day_seconds: int, week_days: int) -> int`
- `interval_interval_render(difference: DifferenceLike, mode: int, kind: int, pattern: str, day_seconds: int, week_days: int) -> str`
- `interval_interval_render_with(difference: DifferenceLike, mode: int, kind: int, pattern: str, day_seconds: int, week_days: int, calc: int, decimals: int) -> str`
- `interval_interval_parse(text: str, mode_word: str, no_normalize: int, kind: int, day_seconds: int, week_days: int) -> tuple[datetime.timedelta | Difference, int, int]`
- `interval_interval_parse_words(text: str, mode_word: str, no_normalize: int, kind: int, day_seconds: int, week_days: int, settings: Settings) -> tuple[datetime.timedelta | Difference, int, int]`
- `date_set_datevalue_from_civil(zone: str, fields: DateTimeLike, prefer_dst: int) -> DateValue`
- `date_set_datevalue_from_utc(zone: str, utc: int) -> DateValue`
- `date_set_datevalue_in_zone(handle: DateValue, zone: str) -> DateValue`
- `date_set_datevalue_with_field(handle: DateValue, field: str, value: int, has_flag: int, flag: int) -> DateValue`
- `date_set_datevalue_with_field_text(handle: DateValue, field: str, value: int, has_flag: int, flag: int) -> DateValue`
- `date_set_datevalue_free(handle: DateValue) -> None`
- `date_set_datevalue_zone(handle: DateValue) -> str`
- `date_set_datevalue_compact(handle: DateValue) -> str`
- `date_set_datevalue_fields(handle: DateValue) -> datetime.datetime | DateTime`
- `date_set_datevalue_utc_fields(handle: DateValue) -> datetime.datetime | DateTime`
- `date_set_datevalue_epoch_seconds(handle: DateValue) -> int`
- `date_set_datevalue_fields_in(handle: DateValue, zone: str) -> datetime.datetime | DateTime`
- `business_calendar_new(settings: Settings, *, now: DateTimeLike | None = None) -> BusinessCalendar`
- `business_calendar_free(handle: BusinessCalendar) -> None`
- `business_calendar_hours(handle: BusinessCalendar) -> tuple[int, int]`
- `business_calendar_len(handle: BusinessCalendar) -> int`
- `business_calendar_is_empty(handle: BusinessCalendar) -> bool`
- `business_calendar_list(handle: BusinessCalendar, year: int) -> str`
- `business_calendar_labels_on(handle: BusinessCalendar, value: DateTimeLike) -> str`
- `business_calendar_is_working_day(handle: BusinessCalendar, value: DateTimeLike) -> bool`
- `business_calendar_is_working_moment(handle: BusinessCalendar, value: DateTimeLike, check_time: int) -> bool`
- `business_calendar_next(handle: BusinessCalendar, value: DateTimeLike, offset: int, check_time: int) -> datetime.datetime | DateTime`
- `business_calendar_previous(handle: BusinessCalendar, value: DateTimeLike, offset: int, check_time: int) -> datetime.datetime | DateTime`
- `business_calendar_nearest(handle: BusinessCalendar, value: DateTimeLike, later: int) -> datetime.datetime | DateTime`
- `error_error_from_code(code: str) -> int`
- `encoding_is_known(name: str) -> bool`
- `encoding_decode(name: str, bytes: str) -> str`
- `encoding_auto_candidates(language: str) -> str`
- `language_wordtable_month_of(language: str, word: str) -> int`
- `language_wordtable_weekday_of(language: str, word: str) -> int`
- `language_wordtable_ordinal(language: str, number: int) -> str`
- `language_wordtable_to_english(language: str, text: str, names: int) -> str`
- `navigation_weekday_from_text(language: str, text: str) -> int`
- `navigation_utc_seconds(zone: str, local: DateTimeLike) -> int`
- `supplied_date_text_flags(text: str) -> int`
- `supplied_time_text_flags(text: str) -> int`
- `parse_short_year(two_digits: int, rule_kind: int, rule_n: int, current_year: int) -> int`
- `parse_parse_iso_date(text: str, rule_kind: int, rule_n: int, *, today: DateTimeLike | None = None) -> datetime.datetime | DateTime`
- `parse_text_read_time_text(text: str) -> int`
- `pattern_parse_with_pattern(handle: Settings, pattern: str, text: str) -> tuple[int, int]`
- `recurrence_recurrence_frequency_text(handle: Recurrence) -> str`
- `recurrence_recurrence_describe(handle: Recurrence) -> str`
- `recurrence_recurrence_modifier_text(handle: Recurrence) -> str`
- `recurrence_recurrence_nth(handle: Recurrence, settings: Settings, n: int, *, now: DateTimeLike | None = None) -> tuple[datetime.datetime | DateTime, bool]`
- `recurrence_frequency_parse(text: str) -> None`
- `recurrence_frequency_text(text: str) -> str`
- `recurrence_frequency_is_fixed_date(text: str) -> bool`
- `recurrence_shown(value: DateTimeLike) -> str`
- `settings_context_get(handle: Settings, name: str) -> str`
- `settings_context_first_weekday(handle: Settings) -> int`
- `settings_context_us_order(handle: Settings) -> bool`
- `settings_context_all_hours(handle: Settings) -> bool`
- `settings_context_nearest_prefers_later(handle: Settings) -> bool`
- `zone_events_seconds_of(value: DateTimeLike) -> int`
- `zone_events_fields_from(seconds: int) -> datetime.datetime | DateTime`
- `text_session_shown(value: DateTimeLike) -> str`
<!-- functions:end -->

## Functions that this package does not have

Each of these Rust functions has no Python function. The reason is given for each one.

<!-- unavailable:start -->
- `arithmetic::difference_with`: it takes a Rust `Schedule` and a work counter closure; the C library has `rm_datelogic_arithmetic_difference` for this
- `business_arith::working_seconds`: it takes a Rust `Calendar` handle and returns an `i128`; a C program uses the working-time functions of the C library
- `events::EventSet::new`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the text functions
- `events::EventSet::with_clock_lengths`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the text functions
- `events::EventSet::len`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the text functions
- `events::EventSet::is_empty`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the text functions
- `events::EventSet::events`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the text functions
- `events::EventSet::at_instant`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the text functions
- `events::EventSet::states`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the text functions
- `events::EventSet::totals`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the text functions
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

- 0.1.0: first version. It has one Python function for each function of the C library, the
  classes `Settings`, `Recurrence`, `DateValue` and `BusinessCalendar`, and the errors above.

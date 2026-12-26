# Math::RiceMath::Datelogic

`Math::RiceMath::Datelogic` is a Perl distribution for date logic. It reads dates written in many
forms and languages, adds and subtracts intervals, finds the weekday of a date, counts business
days, and lists dates that repeat. It calls the C library of ricemath-datelogic through
`FFI::Platypus`. The package has no date logic of its own.

## Install from the source folder

You need Perl 5.16 or newer, the modules `FFI::Platypus` (version 2.00 or newer) and `Math::BigInt`,
a Rust toolchain, and `make`. Run these commands in the repository.

```sh
cargo build --release -p ricemath-datelogic-capi
cd perl
perl Makefile.PL
make
make test
make install
```

`Makefile.PL` copies the C library from `target/release` to the folder of the module. To use
another copy of the C library, set the variable `RM_DATELOGIC_LIBRARY` to its path before you run
`perl Makefile.PL` or your program. On macOS the library is `libricemath_datelogic_capi.dylib`. On
Windows it is `ricemath_datelogic_capi.dll`.

## Example

```perl
use strict;
use warnings;
use Math::RiceMath::Datelogic qw(:all);

my $today    = '2040-02-29T12:00:00Z';
my $settings = Math::RiceMath::Datelogic::Settings->new( language => 'en' );
my $date     = parse_parse_date_text( $settings, 'March 7 2040', $today );
print "$date\n";
print arithmetic_add_interval( $date, { months => 1 }, 2, 0 ), "\n";
print arithmetic_add_interval( $date, { days => 30 }, 0, 0 ), "\n";
print calendar_weekday( 2040, 2, 29 ), "\n";
eval { calendar_days_in_month( 2040, 13 ); 1 } or do {
    my $error = $@;
    print join( q{ }, $error->kind, $error->argument // 'none', $error->reason ), "\n";
};
```

## Output

```text
2040-03-07T00:00:00Z
2040-04-07T00:00:00Z
2040-04-06T00:00:00Z
3
error none set/invalid-arguments
```

## Values

- A date-time is an object of `Math::RiceMath::Datelogic::DateTime`. It has the accessors `year`,
  `month`, `day`, `hour`, `minute`, `second`, `offset_seconds` and `zone_index`. Make one with
  `Math::RiceMath::Datelogic::DateTime->new(year => 2040, month => 3, day => 7)`, or read ISO text
  with `Math::RiceMath::Datelogic::DateTime->parse('2040-03-07T16:05:09Z')`. The method `iso` gives
  the ISO text, and the object in a string is the ISO text. The library works in whole seconds.
- A function that takes a date-time also takes ISO text, for example `2040-03-07T16:05:09+02:00`.
- An interval is a hash reference with the keys `years`, `months`, `weeks`, `days`, `hours`,
  `minutes` and `seconds`. A key that you leave out is 0.
- A true or false result is 1 or 0. A list of integers goes in as an array reference.
- A function that needs the present time has the argument `now` or `today`. When you leave it out,
  or give `undef`, the package reads the clock of the system and uses it in UTC with whole seconds.
  Give the argument when you need the same result at each run.
- The argument `kind` of an interval is a number: 0 exact, 1 semi, 2 approximate, 3 estimated. The
  argument `subtract` is 0 to add and 1 to subtract. Use `interval_kind_from_name` and
  `arithmetic_calcmode_from_name` to get a number from a name.
- A function with more than one output gives a list.

## Settings

`Math::RiceMath::Datelogic::Settings->new(language => 'de', us_order => 1, holidays => {...},
working_day => [...])` makes the settings. Each key is optional. `language` is a language name.
`us_order` is true for month before day in a number date. `holidays` is a hash reference from an
ISO date to the name of the holiday. `working_day` is a pair of times as `HH:MM` text or as seconds
after midnight. Call `close` to free the settings at once. The end of the life of the object frees
them too. The objects that `recurrence_recurrence_new`, `date_set_datevalue_from_utc` and
`business_calendar_new` give work the same way.

## Errors

A call that the library rejects dies with an object of `Math::RiceMath::Datelogic::Error`. The
object has three methods, and the object in a string is a short text:

- `kind`: `error` when the library gives a typed error, `invalid-argument` when Perl cannot give
  the value to the library, and also `null-pointer`, `invalid-utf8`, `buffer-too-small`, `panic`,
  `closed` (a handle that you freed) and `library-not-found`.
- `argument`: the name of the argument that caused the error, or `undef` when no one argument did.
- `reason`: the code of the typed error, for example `parse/empty`, or a short word.

The process does not stop. Use `eval` to catch the error and call the next function.

## Functions

Each function has the name of its C function without the prefix `rm_datelogic_`. Import a function
by name, or import all of them with `:all`. The inputs are given in order; the outputs are the
result.

<!-- functions:start -->
- `calendar_is_leap_year($year)`: inputs: year (integer); result: true or false
- `calendar_days_in_year($year)`: inputs: year (integer); result: number
- `calendar_days_in_month($year, $month)`: inputs: year (integer), month (integer); result: number
- `calendar_day_number($year, $month, $day)`: inputs: year (integer), month (integer), day (integer); result: number
- `calendar_date_of_day_number($number)`: inputs: number (integer); result: date-time
- `calendar_days_in_all_months($year)`: inputs: year (integer); result: number
- `calendar_expand_short_year($two_digits, $current_year)`: inputs: two_digits (integer), current_year (integer); result: number
- `calendar_date_of_ordinal($year, $ordinal)`: inputs: year (integer), ordinal (integer); result: number, number
- `calendar_nth_weekday($year, $n, $weekday_number, $month)`: inputs: year (integer), n (integer), weekday_number (integer), month (integer); result: true or false, date-time
- `calendar_weekday($year, $month, $day)`: inputs: year (integer), month (integer), day (integer); result: number
- `calendar_epoch_seconds($value)`: inputs: value (date-time); result: number
- `calendar_civil_from_epoch($seconds)`: inputs: seconds (integer); result: date-time
- `calendar_is_valid_date_time($value)`: inputs: value (date-time); result: true or false
- `calendar_is_valid_clock($hour, $minute, $second)`: inputs: hour (integer), minute (integer), second (integer); result: true or false
- `calendar_day_of_year($year, $month, $day)`: inputs: year (integer), month (integer), day (integer); result: number
- `compare_compare_fields($left, $right)`: inputs: left (array reference of integers), right (array reference of integers); result: number
- `week_weeks_in_year($first_weekday, $rule_kind, $rule_n, $year)`: inputs: first_weekday (integer), rule_kind (integer), rule_n (integer), year (integer); result: number
- `week_week_pair($first_weekday, $rule_kind, $rule_n, $year, $month, $day)`: inputs: first_weekday (integer), rule_kind (integer), rule_n (integer), year (integer), month (integer), day (integer); result: number, number
- `week_week_start($first_weekday, $rule_kind, $rule_n, $week_year, $week)`: inputs: first_weekday (integer), rule_kind (integer), rule_n (integer), week_year (integer), week (integer); result: date-time
- `arithmetic_add_fields($value, $difference, $subtract)`: inputs: value (date-time), difference (difference), subtract (integer); result: date-time
- `instant_parse_shown_utc($text)`: inputs: text (text); result: date-time
- `instant_format_shown_utc($value)`: inputs: value (date-time); result: text
- `settings_context_new()`: inputs: none; result: handle
- `settings_context_free($handle)`: inputs: handle (handle); result: nothing
- `settings_set_language($handle, $text)`: inputs: handle (handle), text (text); result: nothing
- `settings_set_date_order($handle, $us_order)`: inputs: handle (handle), us_order (integer); result: nothing
- `settings_context_add_holiday($handle, $date, $name)`: inputs: handle (handle), date (text), name (text); result: nothing
- `settings_set_working_day($handle, $start_seconds, $end_seconds)`: inputs: handle (handle), start_seconds (integer), end_seconds (integer); result: nothing
- `parse_parse_date_text($handle, $text, $today)`: inputs: handle (handle), text (text), today (date-time); result: date-time
- `format_render($handle, $value, $pattern)`: inputs: handle (handle), value (date-time), pattern (text); result: text
- `working_step($handle, $value, $days, $backward)`: inputs: handle (handle), value (date-time), days (integer), backward (integer); result: date-time
- `recurrence_recurrence_new()`: inputs: none; result: handle
- `recurrence_recurrence_free($handle)`: inputs: handle (handle); result: nothing
- `recurrence_recurrence_set_frequency($handle, $settings, $now, $text)`: inputs: handle (handle), settings (handle), now (date-time), text (text); result: nothing
- `recurrence_set_anchor($handle, $value)`: inputs: handle (handle), value (date-time); result: nothing
- `recurrence_set_lower($handle, $value)`: inputs: handle (handle), value (date-time); result: nothing
- `recurrence_set_upper($handle, $value)`: inputs: handle (handle), value (date-time); result: nothing
- `recurrence_recurrence_dates($handle, $settings, $now, $low, $high)`: inputs: handle (handle), settings (handle), now (date-time), low (date-time), high (date-time); result: list of date-times
- `working_is_working_time($handle, $value)`: inputs: handle (handle), value (date-time); result: true or false
- `working_nearest($handle, $value, $later)`: inputs: handle (handle), value (date-time), later (integer); result: date-time
- `business_arith_add_business_in($handle, $value, $difference, $kind, $subtract, $day_start, $day_seconds, $week_days)`: inputs: handle (handle), value (date-time), difference (difference), kind (integer), subtract (integer), day_start (integer), day_seconds (integer), week_days (integer); result: date-time
- `business_arith_invert_business_in($handle, $value, $difference, $kind, $day_start, $day_seconds, $week_days)`: inputs: handle (handle), value (date-time), difference (difference), kind (integer), day_start (integer), day_seconds (integer), week_days (integer); result: date-time
- `edge_calendar_civil_fields($text)`: inputs: text (text); result: date-time
- `edge_calendar_weekday_name($number)`: inputs: number (integer); result: text
- `edge_calendar_weekday_number($name)`: inputs: name (text); result: number
- `edge_calendar_shown($value, $with_clock)`: inputs: value (date-time), with_clock (integer); result: text
- `edge_calendar_ordinal_date($year, $day)`: inputs: year (integer), day (number); result: date-time, true or false, true or false
- `edge_calendar_numbered_day($number)`: inputs: number (integer); result: date-time, true or false
- `edge_calendar_numbered_weekday($year, $month, $weekday, $occurrence)`: inputs: year (integer), month (integer), weekday (integer), occurrence (integer); result: date-time, true or false
- `edge_calendar_week_text($first_weekday, $rule_kind, $rule_n, $value)`: inputs: first_weekday (integer), rule_kind (integer), rule_n (integer), value (date-time); result: text
- `edge_calendar_week_start_fields($first_weekday, $rule_kind, $rule_n, $year, $week)`: inputs: first_weekday (integer), rule_kind (integer), rule_n (integer), year (integer), week (integer); result: date-time
- `week_weekonerule_parse($text)`: inputs: text (text); result: number, number
- `week_weekrules_week_year_start_number($first_weekday, $rule_kind, $rule_n, $year)`: inputs: first_weekday (integer), rule_kind (integer), rule_n (integer), year (integer); result: number
- `week_weekrules_week_year_start($first_weekday, $rule_kind, $rule_n, $year)`: inputs: first_weekday (integer), rule_kind (integer), rule_n (integer), year (integer); result: date-time
- `week_weekrules_week_in_calendar_year($first_weekday, $rule_kind, $rule_n, $year, $month, $day)`: inputs: first_weekday (integer), rule_kind (integer), rule_n (integer), year (integer), month (integer), day (integer); result: number
- `arithmetic_add_interval($value, $difference, $kind, $subtract)`: inputs: value (date-time), difference (difference), kind (integer), subtract (integer); result: date-time
- `arithmetic_invert_interval($value, $difference, $kind)`: inputs: value (date-time), difference (difference), kind (integer); result: date-time
- `arithmetic_add_business($value, $difference, $kind, $subtract, $day_start, $day_seconds, $week_days)`: inputs: value (date-time), difference (difference), kind (integer), subtract (integer), day_start (integer), day_seconds (integer), week_days (integer); result: date-time
- `arithmetic_invert_business($value, $difference, $kind, $day_start, $day_seconds, $week_days)`: inputs: value (date-time), difference (difference), kind (integer), day_start (integer), day_seconds (integer), week_days (integer); result: date-time
- `arithmetic_calcmode_from_name($name)`: inputs: name (text); result: number
- `arithmetic_difference($from, $to, $calc_mode, $day_start, $day_seconds, $week_days)`: inputs: from (date-time), to (date-time), calc_mode (integer), day_start (integer), day_seconds (integer), week_days (integer); result: difference, number
- `arithmetic_check_size($difference, $kind)`: inputs: difference (difference), kind (integer); result: nothing
- `arithmetic_range_interrupts($difference, $kind, $subtract)`: inputs: difference (difference), kind (integer), subtract (integer); result: true or false
- `arithmetic_civil($function, $left, $right, $subtract)`: inputs: function (text), left (text), right (text), subtract (integer); result: text
- `compare_compare_durations($left, $right, $mode, $kind, $day_seconds, $week_days)`: inputs: left (difference), right (difference), mode (integer), kind (integer), day_seconds (integer), week_days (integer); result: number
- `compare_compare_texts($left, $right, $settings)`: inputs: left (text), right (text), settings (handle); result: number
- `interval_calc_from_name($name)`: inputs: name (text); result: number
- `interval_mode_name($mode)`: inputs: mode (integer); result: text
- `interval_kind_name($kind)`: inputs: kind (integer); result: text
- `interval_kind_from_name($name)`: inputs: name (text); result: number
- `interval_interval_field_text($difference, $mode, $kind)`: inputs: difference (difference), mode (integer), kind (integer); result: text
- `interval_interval_text($difference, $mode, $kind)`: inputs: difference (difference), mode (integer), kind (integer); result: text
- `interval_interval_text_carry($difference, $mode, $kind)`: inputs: difference (difference), mode (integer), kind (integer); result: text
- `interval_interval_normalized($difference, $mode, $kind, $day_seconds, $week_days)`: inputs: difference (difference), mode (integer), kind (integer), day_seconds (integer), week_days (integer); result: difference
- `interval_interval_length_seconds($difference, $mode, $kind, $day_seconds, $week_days)`: inputs: difference (difference), mode (integer), kind (integer), day_seconds (integer), week_days (integer); result: number
- `interval_interval_convert($difference, $mode, $kind, $to_kind, $day_seconds, $week_days)`: inputs: difference (difference), mode (integer), kind (integer), to_kind (integer), day_seconds (integer), week_days (integer); result: difference, number
- `interval_interval_combine($left, $right, $mode, $kind, $subtract, $normalize, $day_seconds, $week_days)`: inputs: left (difference), right (difference), mode (integer), kind (integer), subtract (integer), normalize (integer), day_seconds (integer), week_days (integer); result: difference
- `interval_interval_compare($left, $right, $mode, $kind, $day_seconds, $week_days)`: inputs: left (difference), right (difference), mode (integer), kind (integer), day_seconds (integer), week_days (integer); result: number
- `interval_interval_render($difference, $mode, $kind, $pattern, $day_seconds, $week_days)`: inputs: difference (difference), mode (integer), kind (integer), pattern (text), day_seconds (integer), week_days (integer); result: text
- `interval_interval_render_with($difference, $mode, $kind, $pattern, $day_seconds, $week_days, $calc, $decimals)`: inputs: difference (difference), mode (integer), kind (integer), pattern (text), day_seconds (integer), week_days (integer), calc (integer), decimals (integer); result: text
- `interval_interval_parse($text, $mode_word, $no_normalize, $kind, $day_seconds, $week_days)`: inputs: text (text), mode_word (text), no_normalize (integer), kind (integer), day_seconds (integer), week_days (integer); result: difference, number, number
- `interval_interval_parse_words($text, $mode_word, $no_normalize, $kind, $day_seconds, $week_days, $settings)`: inputs: text (text), mode_word (text), no_normalize (integer), kind (integer), day_seconds (integer), week_days (integer), settings (handle); result: difference, number, number
- `date_set_datevalue_from_civil($zone, $fields, $prefer_dst)`: inputs: zone (text), fields (date-time), prefer_dst (integer); result: handle
- `date_set_datevalue_from_utc($zone, $utc)`: inputs: zone (text), utc (integer); result: handle
- `date_set_datevalue_in_zone($handle, $zone)`: inputs: handle (handle), zone (text); result: handle
- `date_set_datevalue_with_field($handle, $field, $value, $has_flag, $flag)`: inputs: handle (handle), field (text), value (integer), has_flag (integer), flag (integer); result: handle
- `date_set_datevalue_with_field_text($handle, $field, $value, $has_flag, $flag)`: inputs: handle (handle), field (text), value (integer), has_flag (integer), flag (integer); result: handle
- `date_set_datevalue_free($handle)`: inputs: handle (handle); result: nothing
- `date_set_datevalue_zone($handle)`: inputs: handle (handle); result: text
- `date_set_datevalue_compact($handle)`: inputs: handle (handle); result: text
- `date_set_datevalue_fields($handle)`: inputs: handle (handle); result: date-time
- `date_set_datevalue_utc_fields($handle)`: inputs: handle (handle); result: date-time
- `date_set_datevalue_epoch_seconds($handle)`: inputs: handle (handle); result: number
- `date_set_datevalue_fields_in($handle, $zone)`: inputs: handle (handle), zone (text); result: date-time
- `business_calendar_new($settings, $now)`: inputs: settings (handle), now (date-time); result: handle
- `business_calendar_free($handle)`: inputs: handle (handle); result: nothing
- `business_calendar_hours($handle)`: inputs: handle (handle); result: number, number
- `business_calendar_len($handle)`: inputs: handle (handle); result: number
- `business_calendar_is_empty($handle)`: inputs: handle (handle); result: true or false
- `business_calendar_list($handle, $year)`: inputs: handle (handle), year (integer); result: text
- `business_calendar_labels_on($handle, $value)`: inputs: handle (handle), value (date-time); result: text
- `business_calendar_is_working_day($handle, $value)`: inputs: handle (handle), value (date-time); result: true or false
- `business_calendar_is_working_moment($handle, $value, $check_time)`: inputs: handle (handle), value (date-time), check_time (integer); result: true or false
- `business_calendar_next($handle, $value, $offset, $check_time)`: inputs: handle (handle), value (date-time), offset (integer), check_time (integer); result: date-time
- `business_calendar_previous($handle, $value, $offset, $check_time)`: inputs: handle (handle), value (date-time), offset (integer), check_time (integer); result: date-time
- `business_calendar_nearest($handle, $value, $later)`: inputs: handle (handle), value (date-time), later (integer); result: date-time
- `error_error_from_code($code)`: inputs: code (text); result: number
- `encoding_is_known($name)`: inputs: name (text); result: true or false
- `encoding_decode($name, $bytes)`: inputs: name (text), bytes (text); result: text
- `encoding_auto_candidates($language)`: inputs: language (text); result: text
- `language_wordtable_month_of($language, $word)`: inputs: language (text), word (text); result: number
- `language_wordtable_weekday_of($language, $word)`: inputs: language (text), word (text); result: number
- `language_wordtable_ordinal($language, $number)`: inputs: language (text), number (integer); result: text
- `language_wordtable_to_english($language, $text, $names)`: inputs: language (text), text (text), names (integer); result: text
- `navigation_weekday_from_text($language, $text)`: inputs: language (text), text (text); result: number
- `navigation_utc_seconds($zone, $local)`: inputs: zone (text), local (date-time); result: number
- `supplied_date_text_flags($text)`: inputs: text (text); result: number
- `supplied_time_text_flags($text)`: inputs: text (text); result: number
- `parse_short_year($two_digits, $rule_kind, $rule_n, $current_year)`: inputs: two_digits (integer), rule_kind (integer), rule_n (integer), current_year (integer); result: number
- `parse_parse_iso_date($text, $today, $rule_kind, $rule_n)`: inputs: text (text), today (date-time), rule_kind (integer), rule_n (integer); result: date-time
- `parse_text_read_time_text($text)`: inputs: text (text); result: number
- `pattern_parse_with_pattern($handle, $pattern, $text)`: inputs: handle (handle), pattern (text), text (text); result: number, number
- `recurrence_recurrence_frequency_text($handle)`: inputs: handle (handle); result: text
- `recurrence_recurrence_describe($handle)`: inputs: handle (handle); result: text
- `recurrence_recurrence_modifier_text($handle)`: inputs: handle (handle); result: text
- `recurrence_recurrence_nth($handle, $settings, $now, $n)`: inputs: handle (handle), settings (handle), now (date-time), n (integer); result: date-time, true or false
- `recurrence_frequency_parse($text)`: inputs: text (text); result: nothing
- `recurrence_frequency_text($text)`: inputs: text (text); result: text
- `recurrence_frequency_is_fixed_date($text)`: inputs: text (text); result: true or false
- `recurrence_shown($value)`: inputs: value (date-time); result: text
- `settings_context_get($handle, $name)`: inputs: handle (handle), name (text); result: text
- `settings_context_first_weekday($handle)`: inputs: handle (handle); result: number
- `settings_context_us_order($handle)`: inputs: handle (handle); result: true or false
- `settings_context_all_hours($handle)`: inputs: handle (handle); result: true or false
- `settings_context_nearest_prefers_later($handle)`: inputs: handle (handle); result: true or false
- `zone_events_seconds_of($value)`: inputs: value (date-time); result: number
- `zone_events_fields_from($seconds)`: inputs: seconds (integer); result: date-time
- `text_session_shown($value)`: inputs: value (date-time); result: text
<!-- functions:end -->

## Functions that this package does not have

Each of these Rust functions has no Perl function. The reason is given for each one.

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

- 0.1.0: first version. It has one Perl function for each function of the C library, the classes
  `Settings`, `DateTime` and `Error`, and the handles above.

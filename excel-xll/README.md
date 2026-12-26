# datelogic for Excel

This add-in gives the functions of the datelogic library to Excel sheets. Each function is a sheet
function with a name that starts with `DATELOGIC.`. The add-in calls the C library of this repository.
It has no date logic of its own, so a result in Excel is the result of the library.

## Limits of Excel

- A date is an Excel date number, in and out. Excel has no date before 1900-03-01 in this add-in
  (date number 61). A date number below 61 gives `#NUM!`.
- A cell has no time zone. All dates are civil dates and times without a zone.
- The part after the decimal point of a date number is the time of the day.
- A function that needs a handle (settings, a business calendar, a recurrence or a date value with a
  zone) or a list of results is not in the add-in. The list of these functions and the reason for each
  one is in the section "Functions" below.

## Settings and the present time

- The language is an argument of the functions that read or write words. Give it as text, for example `en`.
- The date order, the holidays and the working day are settings of the library. They need a handle, so
  the add-in does not have them. The functions that are in the add-in use the default settings.
- The present time is an argument (`today` or `now`). When you leave it out, the add-in uses the clock of
  the system and says so here. A result that uses the clock of the system can change from day to day.

## Install from the source folder

1. Install the Rust tools and the cross compiler `x86_64-w64-mingw32-gcc`.
2. In the source folder, run `bash tools/check_xll.sh`. This builds the file `target/xll/datelogic.xll`.
3. In Excel, open File, Options, Add-ins, Manage Excel Add-ins, Go, Browse. Choose `datelogic.xll`.
4. Type `=DATELOGIC.CALENDAR_DAYS_IN_MONTH(2024,2)` in a cell. The result is 29.

## Example

The test program `target/xll/host` runs the same code as the add-in. Each line is a function name
and its arguments. An argument is a number, `s:` and a text, or empty when the argument is missing.

```
calendar_days_in_month|2024|2
calendar_is_leap_year|2023
calendar_weekday|2024|2|29
calendar_civil_from_epoch|86400
language_wordtable_ordinal|s:en|3
calendar_days_in_month|2024|s:two
calendar_days_in_month|2024
last_error
```

## Output

```
n:29
b:0
n:4
n:25570
s:3rd
e:#VALUE! kind=type argument=month
e:#VALUE! kind=missing argument=month
s:kind=missing argument=month
```

In Excel, `n:` is a number, `b:` is TRUE or FALSE, `s:` is text and `e:` is an error. The number 25570
is the date 1970-01-02.

## How to read an error

- `#VALUE!` means that an argument has the wrong type or is missing.
- `#NUM!` means that the library does not accept the value, or that a date is outside the Excel dates.
- The function `DATELOGIC.LAST_ERROR()` gives text with the error kind and the name of the argument,
  for example `kind=type argument=month`. When the library names no argument, the name is `none`.
- An error never stops Excel. The next function works as usual.

## Functions

<!-- functions:begin -->

### Functions in the add-in

Each name is `DATELOGIC.` and the C name in capital letters, without `rm_datelogic_`. A date is an Excel date number. A text argument is a text cell.

| Function | Inputs | Result |
| --- | --- | --- |
| `DATELOGIC.ARITHMETIC_CALCMODE_FROM_NAME` (`rm_datelogic_arithmetic_calcmode_from_name`) | `name` (text) | number |
| `DATELOGIC.ARITHMETIC_CIVIL` (`rm_datelogic_arithmetic_civil`) | `function` (text), `left` (text), `right` (text), `subtract` (number) | text |
| `DATELOGIC.CALENDAR_IS_LEAP_YEAR` (`rm_datelogic_calendar_is_leap_year`) | `year` (number) | TRUE or FALSE |
| `DATELOGIC.CALENDAR_DAYS_IN_YEAR` (`rm_datelogic_calendar_days_in_year`) | `year` (number) | number |
| `DATELOGIC.CALENDAR_DAYS_IN_MONTH` (`rm_datelogic_calendar_days_in_month`) | `year` (number), `month` (number) | number |
| `DATELOGIC.CALENDAR_EXPAND_SHORT_YEAR` (`rm_datelogic_calendar_expand_short_year`) | `two_digits` (number), `current_year` (number) | number |
| `DATELOGIC.CALENDAR_DAY_NUMBER` (`rm_datelogic_calendar_day_number`) | `year` (number), `month` (number), `day` (number) | number |
| `DATELOGIC.CALENDAR_DATE_OF_DAY_NUMBER` (`rm_datelogic_calendar_date_of_day_number`) | `number` (number) | date number |
| `DATELOGIC.CALENDAR_WEEKDAY` (`rm_datelogic_calendar_weekday`) | `year` (number), `month` (number), `day` (number) | number |
| `DATELOGIC.CALENDAR_EPOCH_SECONDS` (`rm_datelogic_calendar_epoch_seconds`) | `value` (date) | number |
| `DATELOGIC.CALENDAR_CIVIL_FROM_EPOCH` (`rm_datelogic_calendar_civil_from_epoch`) | `seconds` (number) | date number |
| `DATELOGIC.CALENDAR_IS_VALID_DATE_TIME` (`rm_datelogic_calendar_is_valid_date_time`) | `value` (date) | TRUE or FALSE |
| `DATELOGIC.CALENDAR_IS_VALID_CLOCK` (`rm_datelogic_calendar_is_valid_clock`) | `hour` (number), `minute` (number), `second` (number) | TRUE or FALSE |
| `DATELOGIC.CALENDAR_DAY_OF_YEAR` (`rm_datelogic_calendar_day_of_year`) | `year` (number), `month` (number), `day` (number) | number |
| `DATELOGIC.ERROR_ERROR_FROM_CODE` (`rm_datelogic_error_error_from_code`) | `code` (text) | number |
| `DATELOGIC.INTERVAL_CALC_FROM_NAME` (`rm_datelogic_interval_calc_from_name`) | `name` (text) | number |
| `DATELOGIC.INTERVAL_MODE_NAME` (`rm_datelogic_interval_mode_name`) | `mode` (number) | text |
| `DATELOGIC.INTERVAL_KIND_NAME` (`rm_datelogic_interval_kind_name`) | `kind` (number) | text |
| `DATELOGIC.INTERVAL_KIND_FROM_NAME` (`rm_datelogic_interval_kind_from_name`) | `name` (text) | number |
| `DATELOGIC.LANGUAGE_WORDTABLE_TO_ENGLISH` (`rm_datelogic_language_wordtable_to_english`) | `language` (text), `text` (text), `names` (number) | text |
| `DATELOGIC.LANGUAGE_WORDTABLE_ORDINAL` (`rm_datelogic_language_wordtable_ordinal`) | `language` (text), `number` (number) | text |
| `DATELOGIC.LANGUAGE_WORDTABLE_MONTH_OF` (`rm_datelogic_language_wordtable_month_of`) | `language` (text), `word` (text) | number |
| `DATELOGIC.LANGUAGE_WORDTABLE_WEEKDAY_OF` (`rm_datelogic_language_wordtable_weekday_of`) | `language` (text), `word` (text) | number |
| `DATELOGIC.NAVIGATION_UTC_SECONDS` (`rm_datelogic_navigation_utc_seconds`) | `zone` (text), `local` (date) | number |
| `DATELOGIC.PARSE_SHORT_YEAR` (`rm_datelogic_parse_short_year`) | `two_digits` (number), `rule_kind` (number), `rule_n` (number), `current_year` (number) | number |
| `DATELOGIC.PARSE_PARSE_ISO_DATE` (`rm_datelogic_parse_parse_iso_date`) | `text` (text), `today` (date, optional), `rule_kind` (number), `rule_n` (number) | date number |
| `DATELOGIC.PARSE_TEXT_READ_TIME_TEXT` (`rm_datelogic_parse_text_read_time_text`) | `text` (text) | number |
| `DATELOGIC.RECURRENCE_SHOWN` (`rm_datelogic_recurrence_shown`) | `value` (date) | text |
| `DATELOGIC.RECURRENCE_FREQUENCY_PARSE` (`rm_datelogic_recurrence_frequency_parse`) | `text` (text) | TRUE |
| `DATELOGIC.RECURRENCE_FREQUENCY_TEXT` (`rm_datelogic_recurrence_frequency_text`) | `text` (text) | text |
| `DATELOGIC.RECURRENCE_FREQUENCY_IS_FIXED_DATE` (`rm_datelogic_recurrence_frequency_is_fixed_date`) | `text` (text) | TRUE or FALSE |
| `DATELOGIC.SUPPLIED_DATE_TEXT_FLAGS` (`rm_datelogic_supplied_date_text_flags`) | `text` (text) | number |
| `DATELOGIC.SUPPLIED_TIME_TEXT_FLAGS` (`rm_datelogic_supplied_time_text_flags`) | `text` (text) | number |
| `DATELOGIC.INSTANT_PARSE_SHOWN_UTC` (`rm_datelogic_instant_parse_shown_utc`) | `text` (text) | date number |
| `DATELOGIC.WEEK_WEEKRULES_WEEK_YEAR_START_NUMBER` (`rm_datelogic_week_weekrules_week_year_start_number`) | `first_weekday` (number), `rule_kind` (number), `rule_n` (number), `year` (number) | number |
| `DATELOGIC.WEEK_WEEKRULES_WEEK_YEAR_START` (`rm_datelogic_week_weekrules_week_year_start`) | `first_weekday` (number), `rule_kind` (number), `rule_n` (number), `year` (number) | date number |
| `DATELOGIC.WEEK_WEEKS_IN_YEAR` (`rm_datelogic_week_weeks_in_year`) | `first_weekday` (number), `rule_kind` (number), `rule_n` (number), `year` (number) | number |
| `DATELOGIC.WEEK_WEEKRULES_WEEK_IN_CALENDAR_YEAR` (`rm_datelogic_week_weekrules_week_in_calendar_year`) | `first_weekday` (number), `rule_kind` (number), `rule_n` (number), `year` (number), `month` (number), `day` (number) | number |
| `DATELOGIC.WEEK_WEEK_START` (`rm_datelogic_week_week_start`) | `first_weekday` (number), `rule_kind` (number), `rule_n` (number), `week_year` (number), `week` (number) | date number |
| `DATELOGIC.ZONE_EVENTS_SECONDS_OF` (`rm_datelogic_zone_events_seconds_of`) | `value` (date) | number |
| `DATELOGIC.ZONE_EVENTS_FIELDS_FROM` (`rm_datelogic_zone_events_fields_from`) | `seconds` (number) | date number |
| `DATELOGIC.EDGE_CALENDAR_CIVIL_FIELDS` (`rm_datelogic_edge_calendar_civil_fields`) | `text` (text) | date number |
| `DATELOGIC.EDGE_CALENDAR_WEEKDAY_NAME` (`rm_datelogic_edge_calendar_weekday_name`) | `number` (number) | text |
| `DATELOGIC.EDGE_CALENDAR_WEEKDAY_NUMBER` (`rm_datelogic_edge_calendar_weekday_number`) | `name` (text) | number |
| `DATELOGIC.EDGE_CALENDAR_SHOWN` (`rm_datelogic_edge_calendar_shown`) | `value` (date), `with_clock` (number) | text |
| `DATELOGIC.EDGE_CALENDAR_WEEK_TEXT` (`rm_datelogic_edge_calendar_week_text`) | `first_weekday` (number), `rule_kind` (number), `rule_n` (number), `value` (date) | text |
| `DATELOGIC.EDGE_CALENDAR_WEEK_START_FIELDS` (`rm_datelogic_edge_calendar_week_start_fields`) | `first_weekday` (number), `rule_kind` (number), `rule_n` (number), `year` (number), `week` (number) | date number |
| `DATELOGIC.LAST_ERROR` (`rm_datelogic_last_error`) | none | text |

### Functions that the add-in does not have, with the reason

- Reason: needs a handle, a list, a table or more than one result, which a sheet cell cannot hold. Functions: `rm_datelogic_arithmetic_add_interval`, `rm_datelogic_arithmetic_check_size`, `rm_datelogic_arithmetic_range_interrupts`, `rm_datelogic_arithmetic_invert_interval`, `rm_datelogic_arithmetic_add_fields`, `rm_datelogic_business_calendar_hours`, `rm_datelogic_business_calendar_len`, `rm_datelogic_business_calendar_is_empty`, `rm_datelogic_business_calendar_list`, `rm_datelogic_business_calendar_labels_on`, `rm_datelogic_business_calendar_is_working_day`, `rm_datelogic_business_calendar_is_working_moment`, `rm_datelogic_business_calendar_next`, `rm_datelogic_business_calendar_previous`, `rm_datelogic_business_calendar_nearest`, `rm_datelogic_calendar_days_in_all_months`, `rm_datelogic_calendar_date_of_ordinal`, `rm_datelogic_calendar_nth_weekday`, `rm_datelogic_compare_compare_fields`, `rm_datelogic_date_set_datevalue_from_civil`, `rm_datelogic_date_set_datevalue_from_utc`, `rm_datelogic_date_set_datevalue_in_zone`, `rm_datelogic_date_set_datevalue_zone`, `rm_datelogic_date_set_datevalue_fields`, `rm_datelogic_date_set_datevalue_epoch_seconds`, `rm_datelogic_date_set_datevalue_fields_in`, `rm_datelogic_date_set_datevalue_utc_fields`, `rm_datelogic_date_set_datevalue_compact`, `rm_datelogic_date_set_datevalue_with_field`, `rm_datelogic_date_set_datevalue_with_field_text`, `rm_datelogic_interval_interval_field_text`, `rm_datelogic_interval_interval_text`, `rm_datelogic_interval_interval_text_carry`, `rm_datelogic_parse_parse_date_text`, `rm_datelogic_recurrence_recurrence_new`, `rm_datelogic_recurrence_recurrence_frequency_text`, `rm_datelogic_recurrence_recurrence_set_frequency`, `rm_datelogic_recurrence_recurrence_describe`, `rm_datelogic_recurrence_recurrence_modifier_text`, `rm_datelogic_recurrence_recurrence_nth`, `rm_datelogic_recurrence_recurrence_dates`, `rm_datelogic_settings_context_add_holiday`, `rm_datelogic_settings_context_get`, `rm_datelogic_settings_context_all_hours`, `rm_datelogic_settings_context_nearest_prefers_later`, `rm_datelogic_settings_context_first_weekday`, `rm_datelogic_settings_context_us_order`, `rm_datelogic_week_weekonerule_parse`, `rm_datelogic_week_week_pair`, `rm_datelogic_working_is_working_time`, `rm_datelogic_working_step`, `rm_datelogic_working_nearest`, `rm_datelogic_edge_calendar_ordinal_date`, `rm_datelogic_edge_calendar_numbered_day`, `rm_datelogic_edge_calendar_numbered_weekday`.
- Reason: needs a handle or a table that a sheet cell cannot hold. Functions: `rm_datelogic_arithmetic_add_business`, `rm_datelogic_arithmetic_difference`, `rm_datelogic_arithmetic_invert_business`, `rm_datelogic_business_calendar_new`, `rm_datelogic_business_arith_add_business_in`, `rm_datelogic_business_arith_invert_business_in`, `rm_datelogic_compare_compare_texts`, `rm_datelogic_compare_compare_durations`, `rm_datelogic_format_render`, `rm_datelogic_interval_interval_parse`, `rm_datelogic_interval_interval_parse_words`, `rm_datelogic_interval_interval_normalized`, `rm_datelogic_interval_interval_length_seconds`, `rm_datelogic_interval_interval_convert`, `rm_datelogic_interval_interval_combine`, `rm_datelogic_interval_interval_compare`, `rm_datelogic_interval_interval_render`, `rm_datelogic_interval_interval_render_with`, `rm_datelogic_navigation_weekday_from_text`, `rm_datelogic_pattern_parse_with_pattern`, `rm_datelogic_settings_context_new`, `rm_datelogic_text_session_shown`, `rm_datelogic_encoding_is_known`, `rm_datelogic_encoding_decode`, `rm_datelogic_encoding_auto_candidates`.
- Rust only (a schedule is the two numbers `day_seconds` and `week_days` in each C function; the function checks them): ``interval::Schedule::new``.
- Rust only (the schedule 28800 and 5 is two plain numbers in the C call): ``interval::Schedule::standard_week``.
- Rust only (a schedule is two plain numbers; the caller has them): ``interval::Schedule::day_seconds``, ``interval::Schedule::week_days``.
- Rust only (an interval is the plain struct `rm_datelogic_difference`; the zero struct is the zero interval): ``interval::Interval::zero``.
- Rust only (the struct with mode and type is the interval; every C function checks it): ``interval::Interval::new``.
- Rust only (the fields are the members of the struct): ``interval::Interval::fields``.
- Rust only (the mode is an argument of each C function): ``interval::Interval::mode``.
- Rust only (the type is an argument of each C function): ``interval::Interval::kind``.
- Rust only (the C caller gives the type; `rm_datelogic_interval_interval_parse` gives the default type): ``interval::Interval::with_default_kind``.
- Rust only (the caller writes the members of the struct): ``interval::Interval::with_fields``.
- Rust only (takes a list of Rust enum entries; the C caller sets the struct members and calls `rm_datelogic_interval_interval_normalized`): ``interval::Interval::change``.
- Rust only (`Parsed` has no C form; a C program calls `rm_datelogic_parse_parse_date_text`, then `rm_datelogic_date_set_datevalue_from_civil` with the fields and the zone): ``date_set::DateValue::from_parsed``.
- Rust only (takes a borrowed `Current` and a tree of `SetArg` enums, which have no C form; `rm_datelogic_date_set_datevalue_with_field` and `_with_field_text` cover the change of one field): ``date_set::replace``.
- Rust only (a week configuration is the three numbers `first_weekday`, `rule_kind`, `rule_n` in each C function, which checks them): ``week::WeekRules::new``.
- Rust only (the number is an argument of each C function): ``week::WeekRules::first_weekday``.
- Rust only (the rule is an argument of each C function): ``week::WeekRules::rule``.
- Rust only (the caller changes the number `first_weekday`): ``week::WeekRules::with_first_weekday``.
- Rust only (the C functions of working time build the hours from the settings handle inside): ``working::Hours::from_context``.
- Rust only (`Moment` is an inner Rust value; `rm_datelogic_format_render` takes the date-time struct): ``format::Moment::from_parsed``.
- Rust only (the ordinal style is inside the word table; `rm_datelogic_language_wordtable_ordinal` writes the text): ``language::OrdinalStyle::text``.
- Rust only (a word table is chosen by the language name in each C language function; this call returns or takes a Rust table, or another C function covers it): ``language::WordTable::english``, ``language::WordTable::selected``, ``language::WordTable::for_language``, ``language::WordTable::french``, ``language::WordTable::relative_day``, ``language::WordTable::phrases_to_english``, ``language::WordTable::english_names``, ``language::WordTable::words_to_english``, ``language::WordTable::to_english_phrase``.
- Rust only (takes a `Source`, a `Context` with a `WordTable`, or a Rust enum; the C program uses `rm_datelogic_navigation_utc_seconds` and the date_set functions): ``navigation::read_source``, ``navigation::navigate``.
- Rust only (takes `ZoneNames` or returns `OffsetParsed`, inner Rust values; the text of a zone offset is covered by the date_set and zone functions): ``offset_text::OffsetParsed::offset_text``, ``offset_text::OffsetParsed::formatted``, ``offset_text::parse_offset_datetime``.
- Rust only (takes a borrowed `Schedule`, an `Interval` with `Option` text or a slice of words, which a C program cannot build; the interval functions take the plain structs): ``one_call::read_interval``, ``one_call::convert_named``, ``one_call::read_interval_words``, ``one_call::date_mode``, ``one_call::check_interval_mode``, ``one_call::check_operand``.
- Rust only (takes a Rust `Options`, `Parsed` or `ShortYearRule` with `WeekRules` objects, which have no C form; `rm_datelogic_parse_parse_date_text` and `rm_datelogic_parse_parse_iso_date` cover the text): ``parse::parse_iso_date_with``, ``parse::parse_date_text_with``, ``parse_text::parse_instant``, ``parse_text::replace_time``.
- Rust only (mutates a Rust `Options` object, which has no C form): ``parse_text::Options::skip``.
- Rust only (`Stored` is an inner Rust value with a borrowed zone label; the C program keeps the date-time struct and the zone name and calls the date_set functions): ``partial::Stored::from_parsed``, ``partial::Stored::civil``, ``partial::Stored::with_field``, ``partial::Stored::converted``, ``partial::Stored::utc_fields``, ``partial::Stored::local_fields``, ``partial::Stored::zone_label``.
- Rust only (takes `Stored`, a Rust `Options` and an `Option` list of tokens; a C program calls `rm_datelogic_parse_parse_date_text` and the date_set functions): ``partial::parse_date_only``, ``partial::parse_time_only``, ``partial::parse_prefix``.
- Rust only (works on the `Context` settings, `SerializedForm` or the reading structs of the sheet add-in, which have no C form; `rm_datelogic_parse_parse_date_text` and the interval parse cover the text): ``serialized::FieldKind::from_name``, ``serialized::BusinessDay::from_context``, ``serialized::split_fields``, ``serialized::date_text``, ``serialized::join_fields``, ``serialized::read_date``, ``serialized::read_duration``.
- Rust only (takes the Rust `Options` and the `Parsed` result; a C program calls `rm_datelogic_pattern_parse_with_pattern`): ``supplied::parse_pattern``.
- Rust only (the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters): ``config::read_from_disk``, ``config::Config::new``, ``config::Config::set_zone_service``, ``config::Config::names``, ``config::Config::context``, ``config::Config::context_mut``, ``config::Config::set``, ``config::Config::load_text``, ``config::Config::search_limit``, ``config::Config::get_text``, ``config::Config::get_typed``.
- Rust only (an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the settings events with the recurrence functions): ``events::EventSet::new``, ``events::EventSet::len``, ``events::EventSet::is_empty``, ``events::EventSet::events``, ``events::EventSet::at_instant``, ``events::EventSet::states``, ``events::EventSet::totals``.
- Rust only (the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions): ``lifecycle::Kind::name``, ``lifecycle::Kind::from_name``, ``lifecycle::ItemKind::from_name``, ``lifecycle::Via::from_name``, ``lifecycle::Item::create``, ``lifecycle::Item::item_kind``, ``lifecycle::Item::as_value``, ``lifecycle::Item::as_value_mut``, ``lifecycle::Item::services``, ``lifecycle::Item::add_holiday``, ``lifecycle::Item::configure``, ``lifecycle::Item::setting``, ``lifecycle::Item::setting_names``, ``lifecycle::ValueItem::kind``, ``lifecycle::ValueItem::predicates``, ``lifecycle::ValueItem::input``, ``lifecycle::ValueItem::error``, ``lifecycle::ValueItem::take_error``, ``lifecycle::ValueItem::parse``, ``lifecycle::ValueItem::set_field``, ``lifecycle::ValueItem::set_date``, ``lifecycle::ValueItem::parse_time``, ``lifecycle::ValueItem::parse_date_only``, ``lifecycle::ValueItem::change_zone``, ``lifecycle::ValueItem::serialized``, ``lifecycle::ValueItem::fields``, ``lifecycle::ValueItem::configure``, ``lifecycle::ValueItem::set_frequency``, ``lifecycle::ValueItem::set_date_field``, ``lifecycle::ValueItem::store_error_code``, ``lifecycle::ValueItem::parse_pattern``, ``lifecycle::ValueItem::set_date_value``, ``lifecycle::ValueItem::civil``, ``lifecycle::ValueItem::read_civil``, ``lifecycle::ValueItem::occurrences``, ``lifecycle::ValueItem::occurrence``, ``lifecycle::ValueItem::occurrence_step``, ``lifecycle::ValueItem::set_modifiers``, ``lifecycle::ValueItem::recurrence_date``, ``lifecycle::ValueItem::modifier_list``.
- Rust only (takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use): ``recurrence::parse_words``, ``recurrence::Recurrence::error``, ``recurrence::Recurrence::clear_error``, ``recurrence::Recurrence::field``, ``recurrence::Recurrence::effective_anchor``, ``recurrence::Recurrence::set_frequency_words``, ``recurrence::Recurrence::parse``, ``recurrence::Recurrence::parse_serialized``, ``recurrence::Recurrence::parse_arguments``, ``recurrence::Recurrence::from_function_arguments``, ``recurrence::Recurrence::set_field``, ``recurrence::Recurrence::set_limit_before_modifiers``, ``recurrence::Recurrence::set_modifiers``, ``recurrence::Recurrence::step``.
- Rust only (the settings handle is made by `rm_datelogic_settings_context_new`; the C handle has the fixed defaults): ``settings::Context::fixed``.
- Rust only (returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values): ``settings::Context::set``, ``settings::Context::keep_clock``, ``settings::Context::use_system_clock``, ``settings::Context::add_event``, ``settings::Context::holidays``, ``settings::Context::events``, ``settings::Context::clock``, ``settings::Context::zone``, ``settings::Context::business_week``, ``settings::Context::business_day``, ``settings::Context::week_one_rule``, ``settings::Context::month_year_order``, ``settings::Context::short_year_rule``.
- Rust only (takes or returns Rust `Event` lists with the `Context` and `WordTable`; `rm_datelogic_zone_events_seconds_of` and `_fields_from` cover the plain conversions): ``zone_events::load``, ``zone_events::active_at``, ``zone_events::changes``.
- Rust only (the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work): ``text_session::TextSession::new``, ``text_session::TextSession::set``, ``text_session::TextSession::load``, ``text_session::TextSession::get``, ``text_session::TextSession::read``, ``text_session::TextSession::read_pattern``, ``text_session::TextSession::read_onto``, ``text_session::TextSession::kept_read``, ``text_session::TextSession::kept_read_pattern``, ``text_session::TextSession::kept_read_onto``, ``text_session::TextSession::kept_value``, ``text_session::TextSession::write``, ``text_session::TextSession::duration``, ``text_session::TextSession::duration_write``, ``text_session::TextSession::read_bytes``, ``text_session::TextSession::repeat``.

<!-- functions:end -->

## Release notes

- 0.1.0: first version. The add-in has the scalar functions of the library for Excel sheets.

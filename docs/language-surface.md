# Language surface

Each public function of the crate, with the C function that carries it to the other languages.
`tools/check_language_surface.py` fails when a public function has no row. The C library is the
crate `ricemath-datelogic-capi` (folder `capi/`, header `capi/include/ricemath_datelogic.h`).

Text in is a pointer and a length (UTF-8). Text out is a buffer of the caller, its length and the
necessary length. A date-time is the struct `rm_datelogic_datetime`, a difference is
`rm_datelogic_difference`. The present time is always an argument. `Instant` is the struct
`rm_datelogic_datetime` with offset 0; `Interval` is `rm_datelogic_difference` with a mode.

| Rust path | C name | Inputs | Result | Excel possible |
| --- | --- | --- | --- | --- |
| `arithmetic::add_interval` | `rm_datelogic_arithmetic_add_interval` | `instant: Instant, interval: &Interval, subtract: bool` | `Result<Instant>` | yes |
| `arithmetic::add_business` | `rm_datelogic_arithmetic_add_business` | `instant: Instant, interval: &Interval, subtract: bool, day_start: i64, schedule: &Schedule` | `Result<Instant>` | no: needs a handle or a table that a sheet cell cannot hold |
| `arithmetic::CalcMode::from_name` | `rm_datelogic_arithmetic_calcmode_from_name` | `name: &str` | `Option<Self>` | yes |
| `arithmetic::difference` | `rm_datelogic_arithmetic_difference` | `from: Instant, to: Instant, mode: CalcMode, schedule: &Schedule, day_start: i64` | `Result<Interval>` | no: needs a handle or a table that a sheet cell cannot hold |
| `arithmetic::check_size` | `rm_datelogic_arithmetic_check_size` | `interval: &Interval` | `Result<()>` | yes |
| `arithmetic::range_interrupts` | `rm_datelogic_arithmetic_range_interrupts` | `interval: &Interval, subtract: bool` | `bool` | yes |
| `arithmetic::invert_interval` | `rm_datelogic_arithmetic_invert_interval` | `date: Instant, interval: &Interval` | `Result<Instant>` | yes |
| `arithmetic::invert_business` | `rm_datelogic_arithmetic_invert_business` | `date: Instant, interval: &Interval, day_start: i64, schedule: &Schedule` | `Result<Instant>` | no: needs a handle or a table that a sheet cell cannot hold |
| `arithmetic::add_fields` | `rm_datelogic_arithmetic_add_fields` | `instant: Instant, fields: [i64; 7], subtract: bool` | `Result<Instant>` | yes |
| `arithmetic::civil` | `rm_datelogic_arithmetic_civil` | `function: &str, left: &str, right: &str, subtract: bool` | `Result<String>` | yes |
| `business::Calendar::new` | `rm_datelogic_business_calendar_new` | `holidays: &[(String, String)], ctx: &Context, words: &WordTable, mut env: Env` | `Self` | no: needs a handle or a table that a sheet cell cannot hold |
| `business::Calendar::hours` | `rm_datelogic_business_calendar_hours` | `&self` | `(i64, i64)` | yes |
| `business::Calendar::len` | `rm_datelogic_business_calendar_len` | `&self` | `usize` | yes |
| `business::Calendar::is_empty` | `rm_datelogic_business_calendar_is_empty` | `&self` | `bool` | yes |
| `business::Calendar::list` | `rm_datelogic_business_calendar_list` | `&self, year: i64` | `Result<Vec<HolidayDay>>` | yes |
| `business::Calendar::labels_on` | `rm_datelogic_business_calendar_labels_on` | `&self, date: [i64; 3]` | `Vec<String>` | yes |
| `business::Calendar::is_working_day` | `rm_datelogic_business_calendar_is_working_day` | `&self, date: [i64; 3]` | `bool` | yes |
| `business::Calendar::is_standard_week` | `rm_datelogic_business_calendar_is_standard_week` | `&self` | `bool` | yes |
| `business::Calendar::is_working_moment` | `rm_datelogic_business_calendar_is_working_moment` | `&self, fields: [i64; 6], check_time: bool` | `Result<bool>` | yes |
| `business::Calendar::next` | `rm_datelogic_business_calendar_next` | `&self, fields: [i64; 6], offset: u32, check_time: bool` | `Result<[i64; 6]>` | yes |
| `business::Calendar::previous` | `rm_datelogic_business_calendar_previous` | `&self, fields: [i64; 6], offset: u32, check_time: bool` | `Result<[i64; 6]>` | yes |
| `business::Calendar::nearest` | `rm_datelogic_business_calendar_nearest` | `&self, fields: [i64; 6], later: Option<bool>` | `Result<[i64; 6]>` | yes |
| `business_arith::add_business_in` | `rm_datelogic_business_arith_add_business_in` | `cal: &Calendar, date: Instant, interval: &Interval, subtract: bool, day_start: i64, schedule: &Schedule` | `Result<Instant>` | no: needs a handle or a table that a sheet cell cannot hold |
| `business_arith::invert_business_in` | `rm_datelogic_business_arith_invert_business_in` | `cal: &Calendar, date: Instant, interval: &Interval, day_start: i64, schedule: &Schedule` | `Result<Instant>` | no: needs a handle or a table that a sheet cell cannot hold |
| `calendar::is_leap_year` | `rm_datelogic_calendar_is_leap_year` | `year: i64` | `bool` | yes |
| `calendar::days_in_year` | `rm_datelogic_calendar_days_in_year` | `year: i64` | `u32` | yes |
| `calendar::days_in_month` | `rm_datelogic_calendar_days_in_month` | `year: i64, month: i64` | `Result<u32>` | yes |
| `calendar::days_in_all_months` | `rm_datelogic_calendar_days_in_all_months` | `year: i64` | `[u32; 12]` | yes |
| `calendar::expand_short_year` | `rm_datelogic_calendar_expand_short_year` | `two_digits: i64, current_year: i64` | `Result<i64>` | yes |
| `calendar::day_number` | `rm_datelogic_calendar_day_number` | `year: i64, month: i64, day: i64` | `Result<i64>` | yes |
| `calendar::date_of_day_number` | `rm_datelogic_calendar_date_of_day_number` | `number: i64` | `Result<(i64, i64, i64)>` | yes |
| `calendar::weekday` | `rm_datelogic_calendar_weekday` | `year: i64, month: i64, day: i64` | `Result<u32>` | yes |
| `calendar::epoch_seconds` | `rm_datelogic_calendar_epoch_seconds` | `year: i64, month: i64, day: i64, hour: i64, minute: i64, second: i64` | `Result<i64>` | yes |
| `calendar::civil_from_epoch` | `rm_datelogic_calendar_civil_from_epoch` | `seconds: i64` | `Result<[i64; 6]>` | yes |
| `calendar::is_valid_date_time` | `rm_datelogic_calendar_is_valid_date_time` | `year: i64, month: i64, day: i64, hour: i64, minute: i64, second: i64` | `bool` | yes |
| `calendar::is_valid_clock` | `rm_datelogic_calendar_is_valid_clock` | `hour: i64, minute: i64, second: i64` | `bool` | yes |
| `calendar::day_of_year` | `rm_datelogic_calendar_day_of_year` | `year: i64, month: i64, day: i64` | `Result<u32>` | yes |
| `calendar::date_of_ordinal` | `rm_datelogic_calendar_date_of_ordinal` | `year: i64, ordinal: i64` | `Result<(i64, i64)>` | yes |
| `calendar::nth_weekday` | `rm_datelogic_calendar_nth_weekday` | `year: i64, n: i64, weekday_number: i64, month: Option<i64>` | `Result<Option<(i64, i64, i64)>>` | yes |
| `compare::compare_texts` | `rm_datelogic_compare_compare_texts` | `left: &str, right: &str, context: &Context, words: &WordTable` | `Result<i32>` | no: needs a handle or a table that a sheet cell cannot hold |
| `compare::compare_fields` | `rm_datelogic_compare_compare_fields` | `left: &[i64], right: &[i64]` | `Result<i32>` | yes |
| `compare::compare_durations` | `rm_datelogic_compare_compare_durations` | `left: &Interval, right: &Interval, schedule: &Schedule` | `Result<i32>` | no: needs a handle or a table that a sheet cell cannot hold |
| `config::read_from_disk` | `rm_datelogic_config_read_from_disk` | `path: &str` | `Result<String, FileError>` | yes |
| `config::Config::new` | `rm_datelogic_config_config_new` | `ctx: Context` | `Config` | no: needs a handle or a table that a sheet cell cannot hold |
| `config::Config::set_zone_service` | `rm_datelogic_config_config_set_zone_service` | `&mut self, available: bool` | `none` | yes |
| `config::Config::names` | `rm_datelogic_config_config_names` | `none` | `Vec<&'static str>` | yes |
| `config::Config::context` | `rm_datelogic_config_config_context` | `&self` | `&Context` | no: needs a handle or a table that a sheet cell cannot hold |
| `config::Config::context_mut` | `rm_datelogic_config_config_context_mut` | `&mut self` | `&mut Context` | no: needs a handle or a table that a sheet cell cannot hold |
| `config::Config::set` | `rm_datelogic_config_config_set` | `&mut self, name: &str, value: &str, reader: Reader<'_>, report: &mut Report` | `none` | yes |
| `config::Config::load_text` | `rm_datelogic_config_config_load_text` | `&mut self, text: &str, reader: Reader<'_>, report: &mut Report` | `none` | yes |
| `config::Config::search_limit` | `rm_datelogic_config_config_search_limit` | `&self` | `i64` | yes |
| `config::Config::get_text` | `rm_datelogic_config_config_get_text` | `&self, name: &str` | `crate::Result<String>` | yes |
| `config::Config::get_typed` | `rm_datelogic_config_config_get_typed` | `&self, name: &str` | `crate::Result<Value>` | yes |
| `date_set::DateValue::from_civil` | `rm_datelogic_date_set_datevalue_from_civil` | `zone: &str, fields: [i64; 6], prefer_dst: bool` | `Result<Self>` | yes |
| `date_set::DateValue::from_utc` | `rm_datelogic_date_set_datevalue_from_utc` | `zone: &str, utc: i64` | `Result<Self>` | yes |
| `date_set::DateValue::in_zone` | `rm_datelogic_date_set_datevalue_in_zone` | `&self, zone: &str` | `Result<Self>` | yes |
| `date_set::DateValue::from_parsed` | `rm_datelogic_date_set_datevalue_from_parsed` | `parsed: &Parsed` | `Result<Self>` | yes |
| `date_set::DateValue::zone` | `rm_datelogic_date_set_datevalue_zone` | `&self` | `&str` | yes |
| `date_set::DateValue::fields` | `rm_datelogic_date_set_datevalue_fields` | `&self` | `[i64; 6]` | yes |
| `date_set::DateValue::epoch_seconds` | `rm_datelogic_date_set_datevalue_epoch_seconds` | `&self` | `i64` | yes |
| `date_set::DateValue::fields_in` | `rm_datelogic_date_set_datevalue_fields_in` | `&self, zone: &str` | `Result<[i64; 6]>` | yes |
| `date_set::DateValue::utc_fields` | `rm_datelogic_date_set_datevalue_utc_fields` | `&self` | `[i64; 6]` | yes |
| `date_set::DateValue::compact` | `rm_datelogic_date_set_datevalue_compact` | `&self` | `String` | yes |
| `date_set::DateValue::with_field` | `rm_datelogic_date_set_datevalue_with_field` | `&self, field: &str, value: i64, flag: Option<i64>` | `Result<Self>` | yes |
| `date_set::DateValue::with_field_text` | `rm_datelogic_date_set_datevalue_with_field_text` | `&self, field: &str, value: i64, flag: Option<i64>` | `Result<Self>` | yes |
| `date_set::replace` | `rm_datelogic_date_set_replace` | `current: Current<'_>, selector: Option<&str>, args: &[SetArg], local_zone: &str` | `Result<Option<DateValue>>` | yes |
| `error::Error::from_code` | `rm_datelogic_error_error_from_code` | `code: &str` | `Option<Error>` | yes |
| `events::EventSet::new` | `rm_datelogic_events_eventset_new` | `events: &[(String, String)], ctx: &Context, words: &WordTable, env: Env` | `Self` | no: needs a handle or a table that a sheet cell cannot hold |
| `events::EventSet::len` | `rm_datelogic_events_eventset_len` | `&self` | `usize` | yes |
| `events::EventSet::is_empty` | `rm_datelogic_events_eventset_is_empty` | `&self` | `bool` | yes |
| `events::EventSet::events` | `rm_datelogic_events_eventset_events` | `&self, from: i64, to: i64` | `Result<Vec<Event>>` | yes |
| `events::EventSet::at_instant` | `rm_datelogic_events_eventset_at_instant` | `&self, at: i64` | `Result<Vec<Event>>` | yes |
| `events::EventSet::states` | `rm_datelogic_events_eventset_states` | `&self, from: i64, to: i64` | `Result<Vec<State>>` | yes |
| `events::EventSet::totals` | `rm_datelogic_events_eventset_totals` | `&self, from: i64, to: i64, combined: bool` | `Result<BTreeMap<String, i64>>` | yes |
| `format::Moment::from_parsed` | `rm_datelogic_format_moment_from_parsed` | `parsed: &Parsed` | `Result<Self>` | yes |
| `format::render` | `rm_datelogic_format_render` | `pattern: &str, moment: &Moment, ctx: &Context, words: &WordTable` | `String` | no: needs a handle or a table that a sheet cell cannot hold |
| `interval::Calc::from_name` | `rm_datelogic_interval_calc_from_name` | `name: &str` | `Option<Self>` | yes |
| `interval::Mode::name` | `rm_datelogic_interval_mode_name` | `self` | `&'static str` | yes |
| `interval::Kind::name` | `rm_datelogic_interval_kind_name` | `self` | `&'static str` | yes |
| `interval::Kind::from_name` | `rm_datelogic_interval_kind_from_name` | `name: &str` | `Option<Kind>` | yes |
| `interval::Schedule::new` | `rm_datelogic_interval_schedule_new` | `day_seconds: i64, week_days: i64` | `Result<Self>` | yes |
| `interval::Schedule::standard_week` | `rm_datelogic_interval_schedule_standard_week` | `none` | `Self` | yes |
| `interval::Schedule::day_seconds` | `rm_datelogic_interval_schedule_day_seconds` | `self` | `i64` | yes |
| `interval::Schedule::week_days` | `rm_datelogic_interval_schedule_week_days` | `self` | `i64` | yes |
| `interval::Interval::zero` | `rm_datelogic_interval_interval_zero` | `none` | `Self` | yes |
| `interval::Interval::new` | `rm_datelogic_interval_interval_new` | `fields: [i64; 7], mode: Mode, kind: Kind` | `Result<Self>` | yes |
| `interval::Interval::fields` | `rm_datelogic_interval_interval_fields` | `&self` | `[i64; 7]` | yes |
| `interval::Interval::mode` | `rm_datelogic_interval_interval_mode` | `&self` | `Mode` | yes |
| `interval::Interval::kind` | `rm_datelogic_interval_interval_kind` | `&self` | `Kind` | yes |
| `interval::Interval::field_text` | `rm_datelogic_interval_interval_field_text` | `&self` | `String` | yes |
| `interval::Interval::text` | `rm_datelogic_interval_interval_text` | `&self` | `String` | yes |
| `interval::Interval::text_carry` | `rm_datelogic_interval_interval_text_carry` | `&self` | `String` | yes |
| `interval::Interval::parse` | `rm_datelogic_interval_interval_parse` | `text: &str, options: &ParseOptions, schedule: &Schedule` | `Result<Self>` | no: needs a handle or a table that a sheet cell cannot hold |
| `interval::Interval::parse_words` | `rm_datelogic_interval_interval_parse_words` | `text: &str, options: &ParseOptions, schedule: &Schedule, words: &crate::language::WordTable` | `Result<Self>` | no: needs a handle or a table that a sheet cell cannot hold |
| `interval::Interval::normalized` | `rm_datelogic_interval_interval_normalized` | `&self, schedule: &Schedule` | `Result<Self>` | no: needs a handle or a table that a sheet cell cannot hold |
| `interval::Interval::length_seconds` | `rm_datelogic_interval_interval_length_seconds` | `&self, schedule: &Schedule` | `i128` | no: needs a handle or a table that a sheet cell cannot hold |
| `interval::Interval::with_default_kind` | `rm_datelogic_interval_interval_with_default_kind` | `mut self` | `Self` | yes |
| `interval::Interval::with_fields` | `rm_datelogic_interval_interval_with_fields` | `&self, fields: [i64; 7]` | `Result<Self>` | yes |
| `interval::Interval::change` | `rm_datelogic_interval_interval_change` | `&self, entries: &[(String, Entry)], no_normalize: bool, schedule: &Schedule` | `Result<Self>` | no: needs a handle or a table that a sheet cell cannot hold |
| `interval::Interval::convert` | `rm_datelogic_interval_interval_convert` | `&self, kind: Kind, schedule: &Schedule` | `Self` | no: needs a handle or a table that a sheet cell cannot hold |
| `interval::Interval::combine` | `rm_datelogic_interval_interval_combine` | `&self, other: &Self, subtract: bool, normalize: bool, schedule: &Schedule` | `Result<Self>` | no: needs a handle or a table that a sheet cell cannot hold |
| `interval::Interval::compare` | `rm_datelogic_interval_interval_compare` | `&self, other: &Self, schedule: &Schedule` | `Result<i32>` | no: needs a handle or a table that a sheet cell cannot hold |
| `interval::Interval::render` | `rm_datelogic_interval_interval_render` | `&self, pattern: &str, schedule: &Schedule` | `String` | no: needs a handle or a table that a sheet cell cannot hold |
| `interval::Interval::render_with` | `rm_datelogic_interval_interval_render_with` | `&self, pattern: &str, schedule: &Schedule, calc: Calc, decimals: usize` | `String` | no: needs a handle or a table that a sheet cell cannot hold |
| `language::OrdinalStyle::text` | `rm_datelogic_language_ordinalstyle_text` | `self, day: i64` | `String` | yes |
| `language::WordTable::english` | `rm_datelogic_language_wordtable_english` | `none` | `Self` | yes |
| `language::WordTable::selected` | `rm_datelogic_language_wordtable_selected` | `name: &str` | `Self` | yes |
| `language::WordTable::for_language` | `rm_datelogic_language_wordtable_for_language` | `name: &str` | `Option<Self>` | yes |
| `language::WordTable::french` | `rm_datelogic_language_wordtable_french` | `none` | `Self` | yes |
| `language::WordTable::relative_day` | `rm_datelogic_language_wordtable_relative_day` | `&self, word: &'a str` | `&'a str` | yes |
| `language::WordTable::to_english` | `rm_datelogic_language_wordtable_to_english` | `&self, text: &str, names: bool` | `crate::Result<String>` | yes |
| `language::WordTable::phrases_to_english` | `rm_datelogic_language_wordtable_phrases_to_english` | `&self, text: &str` | `Option<String>` | yes |
| `language::WordTable::english_names` | `rm_datelogic_language_wordtable_english_names` | `&self, text: &str` | `String` | yes |
| `language::WordTable::words_to_english` | `rm_datelogic_language_wordtable_words_to_english` | `&self, tokens: &[String], phrase: Phrase` | `Vec<String>` | yes |
| `language::WordTable::ordinal` | `rm_datelogic_language_wordtable_ordinal` | `&self, n: i64` | `String` | yes |
| `language::WordTable::to_english_phrase` | `rm_datelogic_language_wordtable_to_english_phrase` | `&self, phrase: &str` | `String` | yes |
| `language::WordTable::month_of` | `rm_datelogic_language_wordtable_month_of` | `&self, word: &str` | `Option<i64>` | yes |
| `language::WordTable::weekday_of` | `rm_datelogic_language_wordtable_weekday_of` | `&self, word: &str` | `Option<i64>` | yes |
| `lifecycle::Kind::name` | `rm_datelogic_lifecycle_kind_name` | `self` | `&'static str` | yes |
| `lifecycle::Kind::from_name` | `rm_datelogic_lifecycle_kind_from_name` | `name: &str` | `Option<Kind>` | yes |
| `lifecycle::ItemKind::from_name` | `rm_datelogic_lifecycle_itemkind_from_name` | `name: &str` | `Option<ItemKind>` | yes |
| `lifecycle::Via::from_name` | `rm_datelogic_lifecycle_via_from_name` | `name: &str` | `Option<Via>` | yes |
| `lifecycle::Item::create` | `rm_datelogic_lifecycle_item_create` | `via: Via, kind: Option<ItemKind>, source: Option<&Item>, text: Option<&str>, settings: &[(String, String)]` | `Result<Item>` | yes |
| `lifecycle::Item::item_kind` | `rm_datelogic_lifecycle_item_item_kind` | `&self` | `ItemKind` | yes |
| `lifecycle::Item::as_value` | `rm_datelogic_lifecycle_item_as_value` | `&self` | `Option<&ValueItem>` | yes |
| `lifecycle::Item::as_value_mut` | `rm_datelogic_lifecycle_item_as_value_mut` | `&mut self` | `Option<&mut ValueItem>` | yes |
| `lifecycle::Item::services` | `rm_datelogic_lifecycle_item_services` | `&self` | `[bool; 2]` | yes |
| `lifecycle::Item::add_holiday` | `rm_datelogic_lifecycle_item_add_holiday` | `&self, date: &str, name: &str` | `none` | yes |
| `lifecycle::Item::configure` | `rm_datelogic_lifecycle_item_configure` | `&self, name: &str, value: &str` | `Result<()>` | yes |
| `lifecycle::Item::setting` | `rm_datelogic_lifecycle_item_setting` | `&self, name: &str` | `Result<Setting>` | yes |
| `lifecycle::Item::setting_names` | `rm_datelogic_lifecycle_item_setting_names` | `&self` | `Vec<&'static str>` | yes |
| `lifecycle::ValueItem::kind` | `rm_datelogic_lifecycle_valueitem_kind` | `&self` | `Kind` | yes |
| `lifecycle::ValueItem::predicates` | `rm_datelogic_lifecycle_valueitem_predicates` | `&self` | `[bool; 3]` | yes |
| `lifecycle::ValueItem::input` | `rm_datelogic_lifecycle_valueitem_input` | `&self` | `&str` | yes |
| `lifecycle::ValueItem::error` | `rm_datelogic_lifecycle_valueitem_error` | `&self` | `Option<Error>` | yes |
| `lifecycle::ValueItem::take_error` | `rm_datelogic_lifecycle_valueitem_take_error` | `&mut self, clear: bool` | `Option<Error>` | yes |
| `lifecycle::ValueItem::parse` | `rm_datelogic_lifecycle_valueitem_parse` | `&mut self, text: &str` | `Result<()>` | yes |
| `lifecycle::ValueItem::set_field` | `rm_datelogic_lifecycle_valueitem_set_field` | `&mut self, name: &str, value: i64` | `Result<()>` | yes |
| `lifecycle::ValueItem::set_date` | `rm_datelogic_lifecycle_valueitem_set_date` | `&mut self, fields: &[i64]` | `Result<()>` | yes |
| `lifecycle::ValueItem::parse_time` | `rm_datelogic_lifecycle_valueitem_parse_time` | `&mut self, text: &str, keep_end_of_day: bool` | `Result<()>` | yes |
| `lifecycle::ValueItem::parse_date_only` | `rm_datelogic_lifecycle_valueitem_parse_date_only` | `&mut self, text: &str` | `Result<()>` | no: needs a handle or a table that a sheet cell cannot hold |
| `lifecycle::ValueItem::change_zone` | `rm_datelogic_lifecycle_valueitem_change_zone` | `&mut self, zone: &str` | `Result<()>` | no: needs a handle or a table that a sheet cell cannot hold |
| `lifecycle::ValueItem::serialized` | `rm_datelogic_lifecycle_valueitem_serialized` | `&mut self, selector: Option<&str>` | `String` | yes |
| `lifecycle::ValueItem::fields` | `rm_datelogic_lifecycle_valueitem_fields` | `&mut self, selector: Option<&str>` | `Vec<i64>` | yes |
| `lifecycle::ValueItem::configure` | `rm_datelogic_lifecycle_valueitem_configure` | `&self, name: &str, value: &str` | `Result<()>` | yes |
| `lifecycle::ValueItem::set_frequency` | `rm_datelogic_lifecycle_valueitem_set_frequency` | `&mut self, text: &str` | `Result<()>` | yes |
| `lifecycle::ValueItem::set_date_field` | `rm_datelogic_lifecycle_valueitem_set_date_field` | `&mut self, field: Field, text: &str` | `Result<()>` | yes |
| `lifecycle::ValueItem::store_error_code` | `rm_datelogic_lifecycle_valueitem_store_error_code` | `&mut self, code: &str` | `none` | yes |
| `lifecycle::ValueItem::parse_pattern` | `rm_datelogic_lifecycle_valueitem_parse_pattern` | `&mut self, pattern: &str, text: &str` | `PatternReply` | yes |
| `lifecycle::ValueItem::set_date_value` | `rm_datelogic_lifecycle_valueitem_set_date_value` | `&mut self, field: Field, date: Result<Civil>` | `Result<()>` | yes |
| `lifecycle::ValueItem::civil` | `rm_datelogic_lifecycle_valueitem_civil` | `&self` | `Result<Civil>` | yes |
| `lifecycle::ValueItem::read_civil` | `rm_datelogic_lifecycle_valueitem_read_civil` | `&self, text: &str` | `Result<Civil>` | yes |
| `lifecycle::ValueItem::occurrences` | `rm_datelogic_lifecycle_valueitem_occurrences` | `&mut self, low: Option<Civil>, high: Option<Civil>, before_modifiers: bool` | `Result<Vec<Civil>>` | yes |
| `lifecycle::ValueItem::occurrence` | `rm_datelogic_lifecycle_valueitem_occurrence` | `&self, n: i64` | `Result<Option<Civil>>` | yes |
| `lifecycle::ValueItem::occurrence_step` | `rm_datelogic_lifecycle_valueitem_occurrence_step` | `&mut self, forward: bool` | `Result<Option<Civil>>` | yes |
| `lifecycle::ValueItem::set_modifiers` | `rm_datelogic_lifecycle_valueitem_set_modifiers` | `&mut self, values: &[String]` | `Result<()>` | yes |
| `lifecycle::ValueItem::recurrence_date` | `rm_datelogic_lifecycle_valueitem_recurrence_date` | `&self, field: Field` | `Result<Option<String>>` | yes |
| `lifecycle::ValueItem::modifier_list` | `rm_datelogic_lifecycle_valueitem_modifier_list` | `&self` | `Result<Vec<String>>` | yes |
| `navigation::read_source` | `rm_datelogic_navigation_read_source` | `text: &str, ctx: &Context, words: &WordTable` | `Result<Source>` | no: needs a handle or a table that a sheet cell cannot hold |
| `navigation::weekday_from_text` | `rm_datelogic_navigation_weekday_from_text` | `text: &str, words: &WordTable` | `Option<i64>` | no: needs a handle or a table that a sheet cell cannot hold |
| `navigation::navigate` | `rm_datelogic_navigation_navigate` | `pub fn navigate( fields: [i64; 6],` | `` | yes |
| `navigation::utc_seconds` | `rm_datelogic_navigation_utc_seconds` | `zone: &str, fields: [i64; 6]` | `Result<i64>` | yes |
| `offset_text::OffsetParsed::offset_text` | `rm_datelogic_offset_text_offsetparsed_offset_text` | `&self` | `String` | yes |
| `offset_text::OffsetParsed::formatted` | `rm_datelogic_offset_text_offsetparsed_formatted` | `&self` | `String` | yes |
| `offset_text::parse_offset_datetime` | `rm_datelogic_offset_text_parse_offset_datetime` | `text: &str, names: &ZoneNames` | `Result<OffsetParsed>` | yes |
| `one_call::read_interval` | `rm_datelogic_one_call_read_interval` | `text: &str, convert: Option<&str>, schedule: &Schedule` | `Result<Interval>` | no: needs a handle or a table that a sheet cell cannot hold |
| `one_call::convert_named` | `rm_datelogic_one_call_convert_named` | `value: Interval, convert: Option<&str>, schedule: &Schedule` | `Result<Interval>` | no: needs a handle or a table that a sheet cell cannot hold |
| `one_call::read_interval_words` | `rm_datelogic_one_call_read_interval_words` | `words: &[&str], schedule: &Schedule` | `Result<(Interval, String)>` | no: needs a handle or a table that a sheet cell cannot hold |
| `one_call::date_mode` | `rm_datelogic_one_call_date_mode` | `argument: Option<&str>` | `Result<CalcMode>` | yes |
| `one_call::check_interval_mode` | `rm_datelogic_one_call_check_interval_mode` | `argument: Option<&str>, modes: &[Mode]` | `Result<()>` | yes |
| `one_call::check_operand` | `rm_datelogic_one_call_check_operand` | `interval: &Interval` | `Result<()>` | yes |
| `parse::short_year` | `rm_datelogic_parse_short_year` | `two: i64, rule: ShortYearRule, current_year: i64` | `i64` | yes |
| `parse::parse_iso_date` | `rm_datelogic_parse_parse_iso_date` | `text: &str, today: [i64; 3], rule: ShortYearRule` | `Result<[i64; 3]>` | yes |
| `parse::parse_iso_date_with` | `rm_datelogic_parse_parse_iso_date_with` | `pub fn parse_iso_date_with( text: &str, today: [i64; 3],` | `` | yes |
| `parse::parse_date_text` | `rm_datelogic_parse_parse_date_text` | `pub fn parse_date_text( text: &str, today: [i64; 3],` | `` | yes |
| `parse::parse_date_text_with` | `rm_datelogic_parse_parse_date_text_with` | `pub fn parse_date_text_with( text: &str, today: [i64; 3],` | `` | yes |
| `parse_text::Options::skip` | `rm_datelogic_parse_text_options_skip` | `&mut self, name: &str` | `bool` | yes |
| `parse_text::parse_instant` | `rm_datelogic_parse_text_parse_instant` | `text: &str, ctx: &Context, words: &WordTable, opts: &Options` | `Result<Parsed>` | no: needs a handle or a table that a sheet cell cannot hold |
| `parse_text::read_time_text` | `rm_datelogic_parse_text_read_time_text` | `text: &str` | `Result<[i64; 3]>` | yes |
| `parse_text::replace_time` | `rm_datelogic_parse_text_replace_time` | `pub fn replace_time( date_text: &str, time: [i64; 3],` | `` | yes |
| `partial::Stored::from_parsed` | `rm_datelogic_partial_stored_from_parsed` | `parsed: &Parsed` | `Self` | yes |
| `partial::Stored::civil` | `rm_datelogic_partial_stored_civil` | `&self` | `Option<[i64; 6]>` | yes |
| `partial::Stored::with_field` | `rm_datelogic_partial_stored_with_field` | `&self, field: &str, value: i64` | `Result<Stored>` | yes |
| `partial::Stored::converted` | `rm_datelogic_partial_stored_converted` | `&self, zone: &str` | `Result<Stored>` | yes |
| `partial::Stored::utc_fields` | `rm_datelogic_partial_stored_utc_fields` | `&self` | `[i64; 6]` | yes |
| `partial::Stored::local_fields` | `rm_datelogic_partial_stored_local_fields` | `&self, zone: &str` | `Result<[i64; 6]>` | yes |
| `partial::Stored::zone_label` | `rm_datelogic_partial_stored_zone_label` | `&self` | `Option<String>` | yes |
| `partial::parse_date_only` | `rm_datelogic_partial_parse_date_only` | `text: Option<&str>, current: Option<&Stored>, ctx: &Context, words: &WordTable, opts: &Options` | `Result<Stored>` | no: needs a handle or a table that a sheet cell cannot hold |
| `partial::parse_time_only` | `rm_datelogic_partial_parse_time_only` | `text: Option<&str>, current: Option<&Stored>, ctx: &Context, words: &WordTable, opts: &Options` | `Result<Stored>` | no: needs a handle or a table that a sheet cell cannot hold |
| `partial::parse_prefix` | `rm_datelogic_partial_parse_prefix` | `tokens: &[Option<String>], ctx: &Context, words: &WordTable, opts: &Options` | `(Option<Parsed>, usize)` | no: needs a handle or a table that a sheet cell cannot hold |
| `pattern::parse_with_pattern` | `rm_datelogic_pattern_parse_with_pattern` | `pattern: &str, text: &str, ctx: &Context, words: &WordTable` | `Result<PatternValue, Failure>` | no: needs a handle or a table that a sheet cell cannot hold |
| `recurrence::shown` | `rm_datelogic_recurrence_shown` | `c: &Civil` | `String` | yes |
| `recurrence::Frequency::parse` | `rm_datelogic_recurrence_frequency_parse` | `text: &str` | `Result<Frequency>` | yes |
| `recurrence::Frequency::text` | `rm_datelogic_recurrence_frequency_text` | `&self` | `String` | yes |
| `recurrence::Frequency::is_fixed_date` | `rm_datelogic_recurrence_frequency_is_fixed_date` | `&self` | `bool` | yes |
| `recurrence::parse_words` | `rm_datelogic_recurrence_parse_words` | `text: &str, now_year: i64` | `Result<(Frequency, Option<i64>)>` | yes |
| `recurrence::Recurrence::new` | `rm_datelogic_recurrence_recurrence_new` | `none` | `Self` | yes |
| `recurrence::Recurrence::frequency_text` | `rm_datelogic_recurrence_recurrence_frequency_text` | `&self` | `String` | yes |
| `recurrence::Recurrence::error` | `rm_datelogic_recurrence_recurrence_error` | `&self` | `Option<Error>` | yes |
| `recurrence::Recurrence::clear_error` | `rm_datelogic_recurrence_recurrence_clear_error` | `&mut self` | `none` | yes |
| `recurrence::Recurrence::field` | `rm_datelogic_recurrence_recurrence_field` | `&self, field: Field` | `Option<Civil>` | yes |
| `recurrence::Recurrence::effective_anchor` | `rm_datelogic_recurrence_recurrence_effective_anchor` | `&self` | `Option<Civil>` | yes |
| `recurrence::Recurrence::set_frequency_words` | `rm_datelogic_recurrence_recurrence_set_frequency_words` | `&mut self, text: &str, env: &Env, words: &crate::language::WordTable` | `Result<()>` | no: needs a handle or a table that a sheet cell cannot hold |
| `recurrence::Recurrence::set_frequency` | `rm_datelogic_recurrence_recurrence_set_frequency` | `&mut self, text: &str, env: &Env` | `Result<()>` | yes |
| `recurrence::Recurrence::parse` | `rm_datelogic_recurrence_recurrence_parse` | `&mut self, text: &str, env: &Env` | `Result<()>` | yes |
| `recurrence::Recurrence::parse_serialized` | `rm_datelogic_recurrence_recurrence_parse_serialized` | `&mut self, text: &str, env: &Env, read: Reader<'_>` | `Result<()>` | yes |
| `recurrence::Recurrence::parse_arguments` | `rm_datelogic_recurrence_recurrence_parse_arguments` | `&mut self, text: &str, args: &[Arg], env: &Env, read: Reader<'_>` | `Result<()>` | yes |
| `recurrence::Recurrence::describe` | `rm_datelogic_recurrence_recurrence_describe` | `&self` | `String` | yes |
| `recurrence::Recurrence::from_function_arguments` | `rm_datelogic_recurrence_recurrence_from_function_arguments` | `args: &[&str], env: &Env, read: Reader<'_>` | `Result<Recurrence>` | no: needs a handle or a table that a sheet cell cannot hold |
| `recurrence::Recurrence::set_field` | `rm_datelogic_recurrence_recurrence_set_field` | `&mut self, field: Field, value: Result<Civil>` | `Result<()>` | yes |
| `recurrence::Recurrence::set_limit_before_modifiers` | `rm_datelogic_recurrence_recurrence_set_limit_before_modifiers` | `&mut self, field: Field, value: Result<Civil>` | `Result<()>` | yes |
| `recurrence::Recurrence::modifier_text` | `rm_datelogic_recurrence_recurrence_modifier_text` | `&self` | `String` | yes |
| `recurrence::Recurrence::set_modifiers` | `rm_datelogic_recurrence_recurrence_set_modifiers` | `&mut self, values: &[String]` | `Result<()>` | yes |
| `recurrence::Recurrence::nth` | `rm_datelogic_recurrence_recurrence_nth` | `&self, n: i64, env: &Env` | `Result<Option<Civil>>` | yes |
| `recurrence::Recurrence::step` | `rm_datelogic_recurrence_recurrence_step` | `&mut self, forward: bool, env: &Env` | `Result<Option<Civil>>` | yes |
| `recurrence::Recurrence::dates` | `rm_datelogic_recurrence_recurrence_dates` | `&mut self, low: Option<Civil>, high: Option<Civil>, before_modifiers: bool, env: &Env` | `Result<Vec<Civil>>` | yes |
| `serialized::FieldKind::from_name` | `rm_datelogic_serialized_fieldkind_from_name` | `name: &str` | `Option<Self>` | yes |
| `serialized::BusinessDay::from_context` | `rm_datelogic_serialized_businessday_from_context` | `ctx: &Context` | `Self` | no: needs a handle or a table that a sheet cell cannot hold |
| `serialized::split_fields` | `rm_datelogic_serialized_split_fields` | `kind: FieldKind, text: &str, no_normalize: bool, day: BusinessDay` | `Option<Vec<i64>>` | yes |
| `serialized::date_text` | `rm_datelogic_serialized_date_text` | `v: [i64; 6], form: SerializedForm` | `String` | yes |
| `serialized::join_fields` | `rm_datelogic_serialized_join_fields` | `kind: FieldKind, fields: &[Field], no_normalize: bool, form: SerializedForm, day: BusinessDay` | `Result<Option<String>>` | yes |
| `serialized::read_date` | `rm_datelogic_serialized_read_date` | `text: &str, ctx: &Context, selector: Option<&str>` | `Result<DateReading>` | no: needs a handle or a table that a sheet cell cannot hold |
| `serialized::read_duration` | `rm_datelogic_serialized_read_duration` | `text: &str, day: BusinessDay` | `Result<DurationReading>` | yes |
| `settings::Context::new` | `rm_datelogic_settings_context_new` | `none` | `Context` | no: needs a handle or a table that a sheet cell cannot hold |
| `settings::Context::fixed` | `rm_datelogic_settings_context_fixed` | `none` | `Context` | no: needs a handle or a table that a sheet cell cannot hold |
| `settings::Context::set` | `rm_datelogic_settings_context_set` | `&mut self, name: &str, value: &str` | `Result<Outcome>` | yes |
| `settings::Context::keep_clock` | `rm_datelogic_settings_context_keep_clock` | `&mut self, clock: Clock` | `none` | yes |
| `settings::Context::use_system_clock` | `rm_datelogic_settings_context_use_system_clock` | `&mut self` | `none` | yes |
| `settings::Context::add_holiday` | `rm_datelogic_settings_context_add_holiday` | `&mut self, date: &str, name: &str` | `none` | yes |
| `settings::Context::add_event` | `rm_datelogic_settings_context_add_event` | `&mut self, date: &str, name: &str` | `none` | yes |
| `settings::Context::holidays` | `rm_datelogic_settings_context_holidays` | `&self` | `&[(String, String)]` | yes |
| `settings::Context::events` | `rm_datelogic_settings_context_events` | `&self` | `&[(String, String)]` | yes |
| `settings::Context::get` | `rm_datelogic_settings_context_get` | `&self, name: &str` | `Result<String>` | yes |
| `settings::Context::clock` | `rm_datelogic_settings_context_clock` | `&self` | `&Clock` | yes |
| `settings::Context::zone` | `rm_datelogic_settings_context_zone` | `&self` | `Option<&str>` | yes |
| `settings::Context::business_week` | `rm_datelogic_settings_context_business_week` | `&self` | `(u8, u8)` | yes |
| `settings::Context::business_day` | `rm_datelogic_settings_context_business_day` | `&self` | `(TimeOfDay, TimeOfDay)` | yes |
| `settings::Context::all_hours` | `rm_datelogic_settings_context_all_hours` | `&self` | `bool` | yes |
| `settings::Context::nearest_prefers_later` | `rm_datelogic_settings_context_nearest_prefers_later` | `&self` | `bool` | yes |
| `settings::Context::first_weekday` | `rm_datelogic_settings_context_first_weekday` | `&self` | `u8` | yes |
| `settings::Context::week_one_rule` | `rm_datelogic_settings_context_week_one_rule` | `&self` | `WeekOneRule` | yes |
| `settings::Context::us_order` | `rm_datelogic_settings_context_us_order` | `&self` | `bool` | yes |
| `settings::Context::month_year_order` | `rm_datelogic_settings_context_month_year_order` | `&self` | `Option<bool>` | yes |
| `settings::Context::short_year_rule` | `rm_datelogic_settings_context_short_year_rule` | `&self` | `ShortYearRule` | yes |
| `supplied::date_text_flags` | `rm_datelogic_supplied_date_text_flags` | `text: &str` | `[bool; 2]` | yes |
| `supplied::time_text_flags` | `rm_datelogic_supplied_time_text_flags` | `text: &str` | `[bool; 3]` | yes |
| `supplied::parse_pattern` | `rm_datelogic_supplied_parse_pattern` | `pattern: &str, text: &str, ctx: &Context, words: &WordTable, opts: &Options` | `Result<Parsed>` | no: needs a handle or a table that a sheet cell cannot hold |
| `value::Instant::from_epoch_seconds` | `rm_datelogic_calendar_civil_from_epoch` | `seconds: i64` | `Result<Self>` | yes |
| `value::Instant::parse_shown_utc` | `rm_datelogic_instant_parse_shown_utc` | `text: &str` | `Result<Self>` | yes |
| `value::Instant::epoch_seconds` | `rm_datelogic_calendar_epoch_seconds` | `self` | `i64` | yes |
| `value::Instant::utc_fields` | `rm_datelogic_calendar_civil_from_epoch` | `self` | `[i64; 6]` | yes |
| `week::WeekOneRule::parse` | `rm_datelogic_week_weekonerule_parse` | `text: &str` | `Result<Self>` | yes |
| `week::WeekRules::new` | `rm_datelogic_week_weekrules_new` | `first_weekday: i64, rule: WeekOneRule` | `Result<Self>` | yes |
| `week::WeekRules::first_weekday` | `rm_datelogic_week_weekrules_first_weekday` | `&self` | `u8` | yes |
| `week::WeekRules::rule` | `rm_datelogic_week_weekrules_rule` | `&self` | `WeekOneRule` | yes |
| `week::WeekRules::with_first_weekday` | `rm_datelogic_week_weekrules_with_first_weekday` | `&self, first_weekday: i64` | `Result<Self>` | yes |
| `week::WeekRules::week_year_start_number` | `rm_datelogic_week_weekrules_week_year_start_number` | `&self, year: i64` | `Result<i64>` | yes |
| `week::WeekRules::week_year_start` | `rm_datelogic_week_weekrules_week_year_start` | `&self, year: i64` | `Result<(i64, i64, i64)>` | yes |
| `week::WeekRules::weeks_in_year` | `rm_datelogic_week_weeks_in_year` | `&self, year: i64` | `Result<i64>` | yes |
| `week::WeekRules::week_pair` | `rm_datelogic_week_week_pair` | `&self, year: i64, month: i64, day: i64` | `Result<(i64, i64)>` | yes |
| `week::WeekRules::week_in_calendar_year` | `rm_datelogic_week_weekrules_week_in_calendar_year` | `&self, year: i64, month: i64, day: i64` | `Result<i64>` | yes |
| `week::WeekRules::week_start` | `rm_datelogic_week_week_start` | `&self, week_year: i64, week: i64` | `Result<(i64, i64, i64)>` | yes |
| `working::Hours::from_context` | `rm_datelogic_working_hours_from_context` | `ctx: &Context` | `Self` | no: needs a handle or a table that a sheet cell cannot hold |
| `working::is_working_time` | `rm_datelogic_working_is_working_time` | `calendar: &Calendar, hours: Hours, fields: [i64; 6]` | `bool` | yes |
| `working::step` | `rm_datelogic_working_step` | `pub fn step( calendar: &Calendar, hours: Hours, fields: [i64; 6],` | `` | yes |
| `working::nearest` | `rm_datelogic_working_nearest` | `calendar: &Calendar, fields: [i64; 6], later: bool` | `Result<[i64; 6]>` | yes |
| `zone_events::load` | `rm_datelogic_zone_events_load` | `definitions: &[(String, String)], ctx: &Context, words: &WordTable` | `Vec<Event>` | no: needs a handle or a table that a sheet cell cannot hold |
| `zone_events::active_at` | `rm_datelogic_zone_events_active_at` | `events: &[Event], time: i64` | `Vec<&Event>` | yes |
| `zone_events::changes` | `rm_datelogic_zone_events_changes` | `events: &[Event], from: i64, to: i64` | `Vec<(i64, Vec<String>)>` | yes |
| `zone_events::seconds_of` | `rm_datelogic_zone_events_seconds_of` | `fields: [i64; 6]` | `Option<i64>` | yes |
| `zone_events::fields_from` | `rm_datelogic_zone_events_fields_from` | `seconds: i64` | `[i64; 6]` | yes |
| `text_session::shown` | `rm_datelogic_text_session_shown` | `v: [i64; 6]` | `String` | no: needs a handle or a table that a sheet cell cannot hold |
| `text_session::TextSession::new` | `rm_datelogic_text_session_textsession_new` | `none` | `Self` | no: needs a handle or a table that a sheet cell cannot hold |
| `text_session::TextSession::set` | `rm_datelogic_text_session_textsession_set` | `&mut self, name: &str, value: &str, files: &dyn Fn(&str) -> Result<String, FileError>` | `bool` | no: needs a handle or a table that a sheet cell cannot hold |
| `text_session::TextSession::load` | `rm_datelogic_text_session_textsession_load` | `&mut self, text: &str, files: &dyn Fn(&str) -> Result<String, FileError>` | `bool` | no: needs a handle or a table that a sheet cell cannot hold |
| `text_session::TextSession::get` | `rm_datelogic_text_session_textsession_get` | `&self, name: &str` | `Value` | no: needs a handle or a table that a sheet cell cannot hold |
| `text_session::TextSession::read` | `rm_datelogic_text_session_textsession_read` | `&self, text: &str, options: &[&str]` | `Read` | no: needs a handle or a table that a sheet cell cannot hold |
| `text_session::TextSession::read_pattern` | `rm_datelogic_text_session_textsession_read_pattern` | `&self, pattern: &str, text: &str` | `Read` | no: needs a handle or a table that a sheet cell cannot hold |
| `text_session::TextSession::read_onto` | `rm_datelogic_text_session_textsession_read_onto` | `&self, base: &str, text: &str, time: bool` | `Read` | no: needs a handle or a table that a sheet cell cannot hold |
| `text_session::TextSession::kept_read` | `rm_datelogic_text_session_textsession_kept_read` | `&mut self, text: &str, options: &[&str]` | `Read` | no: needs a handle or a table that a sheet cell cannot hold |
| `text_session::TextSession::kept_read_pattern` | `rm_datelogic_text_session_textsession_kept_read_pattern` | `&mut self, pattern: &str, text: &str` | `Read` | no: needs a handle or a table that a sheet cell cannot hold |
| `text_session::TextSession::kept_read_onto` | `rm_datelogic_text_session_textsession_kept_read_onto` | `&mut self, text: &str, time: bool` | `Read` | no: needs a handle or a table that a sheet cell cannot hold |
| `text_session::TextSession::working` | `rm_datelogic_text_session_textsession_working` | `&self, date: &str, with_clock: bool` | `bool` | no: needs a handle or a table that a sheet cell cannot hold |
| `text_session::TextSession::repeat` | `rm_datelogic_text_session_textsession_repeat` | `&self, text: &str, anchor: &str, low: &str, high: &str` | `Option<Vec<String>>` | no: needs a handle or a table that a sheet cell cannot hold |
| `text_session::TextSession::shift` | `rm_datelogic_text_session_textsession_shift` | `&self, date: &str, amount: &str` | `Read` | no: needs a handle or a table that a sheet cell cannot hold |
| `text_session::TextSession::kept_value` | `rm_datelogic_text_session_textsession_kept_value` | `&self` | `Option<&str>` | no: needs a handle or a table that a sheet cell cannot hold |
| `text_session::TextSession::write` | `rm_datelogic_text_session_textsession_write` | `&self, date: &str, patterns: &[&str]` | `Vec<String>` | no: needs a handle or a table that a sheet cell cannot hold |
| `text_session::TextSession::duration` | `rm_datelogic_text_session_textsession_duration` | `&self, text: &str, options: &[&str]` | `Option<(String, &'static str)>` | no: needs a handle or a table that a sheet cell cannot hold |
| `text_session::TextSession::duration_write` | `rm_datelogic_text_session_textsession_duration_write` | `&self, text: &str, patterns: &[&str]` | `Vec<String>` | no: needs a handle or a table that a sheet cell cannot hold |
| `text_session::TextSession::repeat` | `rm_datelogic_text_session_textsession_repeat` | `&self, text: &str, base: &str, start: &str, end: &str` | `Option<Vec<String>>` | no: needs a handle or a table that a sheet cell cannot hold |
| `encoding::is_known` | `rm_datelogic_encoding_is_known` | `name: &str` | `bool` | no: needs a handle or a table that a sheet cell cannot hold |
| `encoding::decode` | `rm_datelogic_encoding_decode` | `name: &str, bytes: &[u8]` | `Option<String>` | no: needs a handle or a table that a sheet cell cannot hold |
| `encoding::auto_candidates` | `rm_datelogic_encoding_auto_candidates` | `language: &str` | `&'static [&'static str]` | no: needs a handle or a table that a sheet cell cannot hold |
| `text_session::TextSession::read_bytes` | `rm_datelogic_text_session_textsession_read_bytes` | `&self, bytes: &[u8]` | `Read` | no: needs a handle or a table that a sheet cell cannot hold |
| `edge_calendar::civil_fields` | `rm_datelogic_edge_calendar_civil_fields` | `text: &str` | `Result<[i64; 6]>` | yes |
| `edge_calendar::weekday_name` | `rm_datelogic_edge_calendar_weekday_name` | `number: i64` | `Result<&'static str>` | yes |
| `edge_calendar::weekday_number` | `rm_datelogic_edge_calendar_weekday_number` | `name: &str` | `Result<i64>` | yes |
| `edge_calendar::shown` | `rm_datelogic_edge_calendar_shown` | `fields: [i64; 6], with_clock: bool` | `String` | yes |
| `edge_calendar::ordinal_date` | `rm_datelogic_edge_calendar_ordinal_date` | `year: i64, day: f64` | `Result<Option<([i64; 6], bool)>>` | yes |
| `edge_calendar::numbered_day` | `rm_datelogic_edge_calendar_numbered_day` | `number: i64` | `Option<[i64; 6]>` | yes |
| `edge_calendar::numbered_weekday` | `rm_datelogic_edge_calendar_numbered_weekday` | `year: i64, month: i64, weekday: i64, occurrence: i64` | `Result<Option<[i64; 6]>>` | yes |
| `edge_calendar::week_text` | `rm_datelogic_edge_calendar_week_text` | `rules: &WeekRules, fields: [i64; 6]` | `Result<String>` | yes |
| `edge_calendar::week_start_fields` | `rm_datelogic_edge_calendar_week_start_fields` | `rules: &WeekRules, year: i64, week: i64` | `Result<[i64; 6]>` | yes |

## C names that are not built yet

Part 2 built the settings handle, the recurrence handle and twelve of the names of the table. PARTIAL: the names below are still open (they need more handle kinds: intervals, calendars, word tables, event sets, items and configuration). The header has no function with these names.

- `rm_datelogic_date_set_datevalue_from_utc`
- `rm_datelogic_date_set_datevalue_in_zone`
- `rm_datelogic_arithmetic_add_interval`
- `rm_datelogic_arithmetic_add_business`
- `rm_datelogic_arithmetic_calcmode_from_name`
- `rm_datelogic_arithmetic_difference`
- `rm_datelogic_arithmetic_check_size`
- `rm_datelogic_arithmetic_range_interrupts`
- `rm_datelogic_arithmetic_invert_interval`
- `rm_datelogic_arithmetic_invert_business`
- `rm_datelogic_arithmetic_civil`
- `rm_datelogic_business_calendar_new`
- `rm_datelogic_business_calendar_hours`
- `rm_datelogic_business_calendar_len`
- `rm_datelogic_business_calendar_is_empty`
- `rm_datelogic_business_calendar_list`
- `rm_datelogic_business_calendar_labels_on`
- `rm_datelogic_business_calendar_is_working_day`
- `rm_datelogic_business_calendar_is_standard_week`
- `rm_datelogic_business_calendar_is_working_moment`
- `rm_datelogic_business_calendar_next`
- `rm_datelogic_business_calendar_previous`
- `rm_datelogic_business_calendar_nearest`
- `rm_datelogic_business_arith_add_business_in`
- `rm_datelogic_business_arith_invert_business_in`
- `rm_datelogic_compare_compare_texts`
- `rm_datelogic_compare_compare_durations`
- `rm_datelogic_config_read_from_disk`
- `rm_datelogic_config_config_new`
- `rm_datelogic_config_config_set_zone_service`
- `rm_datelogic_config_config_names`
- `rm_datelogic_config_config_context`
- `rm_datelogic_config_config_context_mut`
- `rm_datelogic_config_config_set`
- `rm_datelogic_config_config_load_text`
- `rm_datelogic_config_config_search_limit`
- `rm_datelogic_config_config_get_text`
- `rm_datelogic_config_config_get_typed`
- `rm_datelogic_date_set_datevalue_from_civil`
- `rm_datelogic_date_set_datevalue_from_parsed`
- `rm_datelogic_date_set_datevalue_zone`
- `rm_datelogic_date_set_datevalue_fields`
- `rm_datelogic_date_set_datevalue_epoch_seconds`
- `rm_datelogic_date_set_datevalue_fields_in`
- `rm_datelogic_date_set_datevalue_utc_fields`
- `rm_datelogic_date_set_datevalue_compact`
- `rm_datelogic_date_set_datevalue_with_field`
- `rm_datelogic_date_set_datevalue_with_field_text`
- `rm_datelogic_date_set_replace`
- `rm_datelogic_error_error_from_code`
- `rm_datelogic_events_eventset_new`
- `rm_datelogic_events_eventset_len`
- `rm_datelogic_events_eventset_is_empty`
- `rm_datelogic_events_eventset_events`
- `rm_datelogic_events_eventset_at_instant`
- `rm_datelogic_events_eventset_states`
- `rm_datelogic_events_eventset_totals`
- `rm_datelogic_format_moment_from_parsed`
- `rm_datelogic_interval_calc_from_name`
- `rm_datelogic_interval_mode_name`
- `rm_datelogic_interval_kind_name`
- `rm_datelogic_interval_kind_from_name`
- `rm_datelogic_interval_schedule_new`
- `rm_datelogic_interval_schedule_standard_week`
- `rm_datelogic_interval_schedule_day_seconds`
- `rm_datelogic_interval_schedule_week_days`
- `rm_datelogic_interval_interval_zero`
- `rm_datelogic_interval_interval_new`
- `rm_datelogic_interval_interval_fields`
- `rm_datelogic_interval_interval_mode`
- `rm_datelogic_interval_interval_kind`
- `rm_datelogic_interval_interval_field_text`
- `rm_datelogic_interval_interval_text`
- `rm_datelogic_interval_interval_text_carry`
- `rm_datelogic_interval_interval_parse`
- `rm_datelogic_interval_interval_parse_words`
- `rm_datelogic_interval_interval_normalized`
- `rm_datelogic_interval_interval_length_seconds`
- `rm_datelogic_interval_interval_with_default_kind`
- `rm_datelogic_interval_interval_with_fields`
- `rm_datelogic_interval_interval_change`
- `rm_datelogic_interval_interval_convert`
- `rm_datelogic_interval_interval_combine`
- `rm_datelogic_interval_interval_compare`
- `rm_datelogic_interval_interval_render`
- `rm_datelogic_interval_interval_render_with`
- `rm_datelogic_language_ordinalstyle_text`
- `rm_datelogic_language_wordtable_english`
- `rm_datelogic_language_wordtable_selected`
- `rm_datelogic_language_wordtable_for_language`
- `rm_datelogic_language_wordtable_french`
- `rm_datelogic_language_wordtable_relative_day`
- `rm_datelogic_language_wordtable_to_english`
- `rm_datelogic_language_wordtable_phrases_to_english`
- `rm_datelogic_language_wordtable_english_names`
- `rm_datelogic_language_wordtable_words_to_english`
- `rm_datelogic_language_wordtable_ordinal`
- `rm_datelogic_language_wordtable_to_english_phrase`
- `rm_datelogic_language_wordtable_month_of`
- `rm_datelogic_language_wordtable_weekday_of`
- `rm_datelogic_lifecycle_kind_name`
- `rm_datelogic_lifecycle_kind_from_name`
- `rm_datelogic_lifecycle_itemkind_from_name`
- `rm_datelogic_lifecycle_via_from_name`
- `rm_datelogic_lifecycle_item_create`
- `rm_datelogic_lifecycle_item_item_kind`
- `rm_datelogic_lifecycle_item_as_value`
- `rm_datelogic_lifecycle_item_as_value_mut`
- `rm_datelogic_lifecycle_item_services`
- `rm_datelogic_lifecycle_item_add_holiday`
- `rm_datelogic_lifecycle_item_configure`
- `rm_datelogic_lifecycle_item_setting`
- `rm_datelogic_lifecycle_item_setting_names`
- `rm_datelogic_lifecycle_valueitem_kind`
- `rm_datelogic_lifecycle_valueitem_predicates`
- `rm_datelogic_lifecycle_valueitem_input`
- `rm_datelogic_lifecycle_valueitem_error`
- `rm_datelogic_lifecycle_valueitem_take_error`
- `rm_datelogic_lifecycle_valueitem_parse`
- `rm_datelogic_lifecycle_valueitem_set_field`
- `rm_datelogic_lifecycle_valueitem_set_date`
- `rm_datelogic_lifecycle_valueitem_parse_time`
- `rm_datelogic_lifecycle_valueitem_parse_date_only`
- `rm_datelogic_lifecycle_valueitem_change_zone`
- `rm_datelogic_lifecycle_valueitem_serialized`
- `rm_datelogic_lifecycle_valueitem_fields`
- `rm_datelogic_lifecycle_valueitem_configure`
- `rm_datelogic_lifecycle_valueitem_set_frequency`
- `rm_datelogic_lifecycle_valueitem_set_date_field`
- `rm_datelogic_lifecycle_valueitem_store_error_code`
- `rm_datelogic_lifecycle_valueitem_parse_pattern`
- `rm_datelogic_lifecycle_valueitem_set_date_value`
- `rm_datelogic_lifecycle_valueitem_civil`
- `rm_datelogic_lifecycle_valueitem_read_civil`
- `rm_datelogic_lifecycle_valueitem_occurrences`
- `rm_datelogic_lifecycle_valueitem_occurrence`
- `rm_datelogic_lifecycle_valueitem_occurrence_step`
- `rm_datelogic_lifecycle_valueitem_set_modifiers`
- `rm_datelogic_lifecycle_valueitem_recurrence_date`
- `rm_datelogic_lifecycle_valueitem_modifier_list`
- `rm_datelogic_navigation_read_source`
- `rm_datelogic_navigation_weekday_from_text`
- `rm_datelogic_navigation_navigate`
- `rm_datelogic_navigation_utc_seconds`
- `rm_datelogic_offset_text_offsetparsed_offset_text`
- `rm_datelogic_offset_text_offsetparsed_formatted`
- `rm_datelogic_offset_text_parse_offset_datetime`
- `rm_datelogic_one_call_read_interval`
- `rm_datelogic_one_call_convert_named`
- `rm_datelogic_one_call_read_interval_words`
- `rm_datelogic_one_call_date_mode`
- `rm_datelogic_one_call_check_interval_mode`
- `rm_datelogic_one_call_check_operand`
- `rm_datelogic_parse_short_year`
- `rm_datelogic_parse_parse_iso_date`
- `rm_datelogic_parse_parse_iso_date_with`
- `rm_datelogic_parse_parse_date_text_with`
- `rm_datelogic_parse_text_options_skip`
- `rm_datelogic_parse_text_parse_instant`
- `rm_datelogic_parse_text_read_time_text`
- `rm_datelogic_parse_text_replace_time`
- `rm_datelogic_partial_stored_from_parsed`
- `rm_datelogic_partial_stored_civil`
- `rm_datelogic_partial_stored_with_field`
- `rm_datelogic_partial_stored_converted`
- `rm_datelogic_partial_stored_utc_fields`
- `rm_datelogic_partial_stored_local_fields`
- `rm_datelogic_partial_stored_zone_label`
- `rm_datelogic_partial_parse_date_only`
- `rm_datelogic_partial_parse_time_only`
- `rm_datelogic_partial_parse_prefix`
- `rm_datelogic_pattern_parse_with_pattern`
- `rm_datelogic_recurrence_shown`
- `rm_datelogic_recurrence_frequency_parse`
- `rm_datelogic_recurrence_frequency_text`
- `rm_datelogic_recurrence_frequency_is_fixed_date`
- `rm_datelogic_recurrence_parse_words`
- `rm_datelogic_recurrence_recurrence_frequency_text`
- `rm_datelogic_recurrence_recurrence_error`
- `rm_datelogic_recurrence_recurrence_clear_error`
- `rm_datelogic_recurrence_recurrence_field`
- `rm_datelogic_recurrence_recurrence_effective_anchor`
- `rm_datelogic_recurrence_recurrence_set_frequency_words`
- `rm_datelogic_recurrence_recurrence_parse`
- `rm_datelogic_recurrence_recurrence_parse_serialized`
- `rm_datelogic_recurrence_recurrence_parse_arguments`
- `rm_datelogic_recurrence_recurrence_describe`
- `rm_datelogic_recurrence_recurrence_from_function_arguments`
- `rm_datelogic_recurrence_recurrence_set_field`
- `rm_datelogic_recurrence_recurrence_set_limit_before_modifiers`
- `rm_datelogic_recurrence_recurrence_modifier_text`
- `rm_datelogic_recurrence_recurrence_set_modifiers`
- `rm_datelogic_recurrence_recurrence_nth`
- `rm_datelogic_recurrence_recurrence_step`
- `rm_datelogic_serialized_fieldkind_from_name`
- `rm_datelogic_serialized_businessday_from_context`
- `rm_datelogic_serialized_split_fields`
- `rm_datelogic_serialized_date_text`
- `rm_datelogic_serialized_join_fields`
- `rm_datelogic_serialized_read_date`
- `rm_datelogic_serialized_read_duration`
- `rm_datelogic_settings_context_fixed`
- `rm_datelogic_settings_context_set`
- `rm_datelogic_settings_context_keep_clock`
- `rm_datelogic_settings_context_use_system_clock`
- `rm_datelogic_settings_context_add_event`
- `rm_datelogic_settings_context_holidays`
- `rm_datelogic_settings_context_events`
- `rm_datelogic_settings_context_get`
- `rm_datelogic_settings_context_clock`
- `rm_datelogic_settings_context_zone`
- `rm_datelogic_settings_context_business_week`
- `rm_datelogic_settings_context_business_day`
- `rm_datelogic_settings_context_all_hours`
- `rm_datelogic_settings_context_nearest_prefers_later`
- `rm_datelogic_settings_context_first_weekday`
- `rm_datelogic_settings_context_week_one_rule`
- `rm_datelogic_settings_context_us_order`
- `rm_datelogic_settings_context_month_year_order`
- `rm_datelogic_settings_context_short_year_rule`
- `rm_datelogic_supplied_date_text_flags`
- `rm_datelogic_supplied_time_text_flags`
- `rm_datelogic_supplied_parse_pattern`
- `rm_datelogic_week_weekonerule_parse`
- `rm_datelogic_week_weekrules_new`
- `rm_datelogic_week_weekrules_first_weekday`
- `rm_datelogic_week_weekrules_rule`
- `rm_datelogic_week_weekrules_with_first_weekday`
- `rm_datelogic_week_weekrules_week_year_start_number`
- `rm_datelogic_week_weekrules_week_year_start`
- `rm_datelogic_week_weekrules_week_in_calendar_year`
- `rm_datelogic_working_hours_from_context`
- `rm_datelogic_working_is_working_time`
- `rm_datelogic_working_nearest`
- `rm_datelogic_zone_events_load`
- `rm_datelogic_zone_events_active_at`
- `rm_datelogic_zone_events_changes`
- `rm_datelogic_zone_events_seconds_of`
- `rm_datelogic_zone_events_fields_from`
- `rm_datelogic_text_session_shown`
- `rm_datelogic_text_session_textsession_new`
- `rm_datelogic_text_session_textsession_set`
- `rm_datelogic_encoding_is_known`
- `rm_datelogic_encoding_decode`
- `rm_datelogic_encoding_auto_candidates`
- `rm_datelogic_text_session_textsession_read_bytes`
- `rm_datelogic_text_session_textsession_repeat`
- `rm_datelogic_text_session_textsession_load`
- `rm_datelogic_text_session_textsession_get`
- `rm_datelogic_text_session_textsession_read`
- `rm_datelogic_text_session_textsession_read_pattern`
- `rm_datelogic_text_session_textsession_read_onto`
- `rm_datelogic_text_session_textsession_kept_read`
- `rm_datelogic_text_session_textsession_kept_read_pattern`
- `rm_datelogic_text_session_textsession_kept_read_onto`
- `rm_datelogic_text_session_textsession_working`
- `rm_datelogic_text_session_textsession_repeat`
- `rm_datelogic_text_session_textsession_shift`
- `rm_datelogic_text_session_textsession_kept_value`
- `rm_datelogic_text_session_textsession_write`
- `rm_datelogic_text_session_textsession_duration`
- `rm_datelogic_text_session_textsession_duration_write`
- `rm_datelogic_text_session_textsession_repeat`
- `rm_datelogic_edge_calendar_civil_fields`
- `rm_datelogic_edge_calendar_weekday_name`
- `rm_datelogic_edge_calendar_weekday_number`
- `rm_datelogic_edge_calendar_shown`
- `rm_datelogic_edge_calendar_ordinal_date`
- `rm_datelogic_edge_calendar_numbered_day`
- `rm_datelogic_edge_calendar_numbered_weekday`
- `rm_datelogic_edge_calendar_week_text`
- `rm_datelogic_edge_calendar_week_start_fields`

## Helper of the C library without a Rust public function

- `rm_datelogic_instant_format_shown_utc`: writes `YYYY-MM-DD HH:MM:SS Etc/UTC`. It is the proof of the shared text-out base.
- `rm_datelogic_settings_context_free`, `rm_datelogic_recurrence_recurrence_free`: free the two opaque handles.
- `rm_datelogic_settings_set_language`, `rm_datelogic_settings_set_date_order`, `rm_datelogic_settings_set_working_day`: setters of the settings handle (`Context::set` with the setting names `language`, `numericdateorder`, `businessdaystart`, `businessdayend`).
- `rm_datelogic_recurrence_set_anchor`, `rm_datelogic_recurrence_set_lower`, `rm_datelogic_recurrence_set_upper`: `Recurrence::set_field` for each date field.

# Written by tools/gen_r.py; do not edit. One R function for each function of the C library.

calendar_is_leap_year <- function(year) {
  .rm_vec(C_calendar_is_leap_year, list(year), c(FALSE))
}

calendar_days_in_year <- function(year) {
  .rm_vec(C_calendar_days_in_year, list(year), c(FALSE))
}

calendar_days_in_month <- function(year, month) {
  .rm_vec(C_calendar_days_in_month, list(year, month), c(FALSE, FALSE))
}

calendar_day_number <- function(year, month, day) {
  .rm_vec(C_calendar_day_number, list(year, month, day), c(FALSE, FALSE, FALSE))
}

calendar_date_of_day_number <- function(number) {
  .rm_vec(C_calendar_date_of_day_number, list(number), c(FALSE))
}

calendar_days_in_all_months <- function(year) {
  .rm_vec(C_calendar_days_in_all_months, list(year), c(FALSE))
}

calendar_expand_short_year <- function(two_digits, current_year) {
  .rm_vec(C_calendar_expand_short_year, list(two_digits, current_year), c(FALSE, FALSE))
}

calendar_date_of_ordinal <- function(year, ordinal) {
  .rm_vec(C_calendar_date_of_ordinal, list(year, ordinal), c(FALSE, FALSE))
}

calendar_nth_weekday <- function(year, n, weekday_number, month) {
  .rm_vec(C_calendar_nth_weekday, list(year, n, weekday_number, month), c(FALSE, FALSE, FALSE, FALSE))
}

calendar_weekday <- function(year, month, day) {
  .rm_vec(C_calendar_weekday, list(year, month, day), c(FALSE, FALSE, FALSE))
}

calendar_epoch_seconds <- function(value) {
  .rm_vec(C_calendar_epoch_seconds, list(value), c(FALSE))
}

calendar_civil_from_epoch <- function(seconds) {
  .rm_vec(C_calendar_civil_from_epoch, list(seconds), c(FALSE))
}

calendar_is_valid_date_time <- function(value) {
  .rm_vec(C_calendar_is_valid_date_time, list(value), c(FALSE))
}

calendar_is_valid_clock <- function(hour, minute, second) {
  .rm_vec(C_calendar_is_valid_clock, list(hour, minute, second), c(FALSE, FALSE, FALSE))
}

calendar_day_of_year <- function(year, month, day) {
  .rm_vec(C_calendar_day_of_year, list(year, month, day), c(FALSE, FALSE, FALSE))
}

compare_compare_fields <- function(left, right) {
  .rm_vec(C_compare_compare_fields, list(left, right), c(TRUE, TRUE))
}

week_weeks_in_year <- function(first_weekday, rule_kind, rule_n, year) {
  .rm_vec(C_week_weeks_in_year, list(first_weekday, rule_kind, rule_n, year), c(FALSE, FALSE, FALSE, FALSE))
}

week_week_pair <- function(first_weekday, rule_kind, rule_n, year, month, day) {
  .rm_vec(C_week_week_pair, list(first_weekday, rule_kind, rule_n, year, month, day), c(FALSE, FALSE, FALSE, FALSE, FALSE, FALSE))
}

week_week_start <- function(first_weekday, rule_kind, rule_n, week_year, week) {
  .rm_vec(C_week_week_start, list(first_weekday, rule_kind, rule_n, week_year, week), c(FALSE, FALSE, FALSE, FALSE, FALSE))
}

arithmetic_add_fields <- function(value, difference, subtract) {
  .rm_vec(C_arithmetic_add_fields, list(value, difference, subtract), c(FALSE, FALSE, FALSE))
}

instant_parse_shown_utc <- function(text) {
  .rm_vec(C_instant_parse_shown_utc, list(text), c(FALSE))
}

instant_format_shown_utc <- function(value) {
  .rm_vec(C_instant_format_shown_utc, list(value), c(FALSE))
}

settings_context_new <- function() {
  .rm_check(.Call(C_settings_context_new))
}

settings_context_free <- function(handle) {
  invisible(.rm_check(.Call(C_settings_context_free, handle)))
}

settings_set_language <- function(handle, text) {
  .rm_vec(C_settings_set_language, list(handle, text), c(FALSE, FALSE))
}

settings_set_date_order <- function(handle, us_order) {
  .rm_vec(C_settings_set_date_order, list(handle, us_order), c(FALSE, FALSE))
}

settings_context_add_holiday <- function(handle, date, name) {
  .rm_vec(C_settings_context_add_holiday, list(handle, date, name), c(FALSE, FALSE, FALSE))
}

settings_set_working_day <- function(handle, start_seconds, end_seconds) {
  .rm_vec(C_settings_set_working_day, list(handle, start_seconds, end_seconds), c(FALSE, FALSE, FALSE))
}

parse_parse_date_text <- function(handle, text, today = NULL) {
  .rm_vec(C_parse_parse_date_text, list(handle, text, .rm_clock(today)), c(FALSE, FALSE, FALSE))
}

format_render <- function(handle, value, pattern) {
  .rm_vec(C_format_render, list(handle, value, pattern), c(FALSE, FALSE, FALSE))
}

working_step <- function(handle, value, days, backward) {
  .rm_vec(C_working_step, list(handle, value, days, backward), c(FALSE, FALSE, FALSE, FALSE))
}

recurrence_recurrence_new <- function() {
  .rm_check(.Call(C_recurrence_recurrence_new))
}

recurrence_recurrence_free <- function(handle) {
  invisible(.rm_check(.Call(C_recurrence_recurrence_free, handle)))
}

recurrence_recurrence_set_frequency <- function(handle, settings, now = NULL, text) {
  .rm_vec(C_recurrence_recurrence_set_frequency, list(handle, settings, .rm_clock(now), text), c(FALSE, FALSE, FALSE, FALSE))
}

recurrence_set_anchor <- function(handle, value) {
  .rm_vec(C_recurrence_set_anchor, list(handle, value), c(FALSE, FALSE))
}

recurrence_set_lower <- function(handle, value) {
  .rm_vec(C_recurrence_set_lower, list(handle, value), c(FALSE, FALSE))
}

recurrence_set_upper <- function(handle, value) {
  .rm_vec(C_recurrence_set_upper, list(handle, value), c(FALSE, FALSE))
}

recurrence_recurrence_dates <- function(handle, settings, now = NULL, low, high) {
  .rm_vec(C_recurrence_recurrence_dates, list(handle, settings, .rm_clock(now), low, high), c(FALSE, FALSE, FALSE, FALSE, FALSE))
}

working_is_working_time <- function(handle, value) {
  .rm_vec(C_working_is_working_time, list(handle, value), c(FALSE, FALSE))
}

working_nearest <- function(handle, value, later) {
  .rm_vec(C_working_nearest, list(handle, value, later), c(FALSE, FALSE, FALSE))
}

business_arith_add_business_in <- function(handle, value, difference, kind, subtract, day_start, day_seconds, week_days) {
  .rm_vec(C_business_arith_add_business_in, list(handle, value, difference, kind, subtract, day_start, day_seconds, week_days), c(FALSE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE))
}

business_arith_invert_business_in <- function(handle, value, difference, kind, day_start, day_seconds, week_days) {
  .rm_vec(C_business_arith_invert_business_in, list(handle, value, difference, kind, day_start, day_seconds, week_days), c(FALSE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE))
}

edge_calendar_civil_fields <- function(text) {
  .rm_vec(C_edge_calendar_civil_fields, list(text), c(FALSE))
}

edge_calendar_weekday_name <- function(number) {
  .rm_vec(C_edge_calendar_weekday_name, list(number), c(FALSE))
}

edge_calendar_weekday_number <- function(name) {
  .rm_vec(C_edge_calendar_weekday_number, list(name), c(FALSE))
}

edge_calendar_shown <- function(value, with_clock) {
  .rm_vec(C_edge_calendar_shown, list(value, with_clock), c(FALSE, FALSE))
}

edge_calendar_ordinal_date <- function(year, day) {
  .rm_vec(C_edge_calendar_ordinal_date, list(year, day), c(FALSE, FALSE))
}

edge_calendar_numbered_day <- function(number) {
  .rm_vec(C_edge_calendar_numbered_day, list(number), c(FALSE))
}

edge_calendar_numbered_weekday <- function(year, month, weekday, occurrence) {
  .rm_vec(C_edge_calendar_numbered_weekday, list(year, month, weekday, occurrence), c(FALSE, FALSE, FALSE, FALSE))
}

edge_calendar_week_text <- function(first_weekday, rule_kind, rule_n, value) {
  .rm_vec(C_edge_calendar_week_text, list(first_weekday, rule_kind, rule_n, value), c(FALSE, FALSE, FALSE, FALSE))
}

edge_calendar_week_start_fields <- function(first_weekday, rule_kind, rule_n, year, week) {
  .rm_vec(C_edge_calendar_week_start_fields, list(first_weekday, rule_kind, rule_n, year, week), c(FALSE, FALSE, FALSE, FALSE, FALSE))
}

week_weekonerule_parse <- function(text) {
  .rm_vec(C_week_weekonerule_parse, list(text), c(FALSE))
}

week_weekrules_week_year_start_number <- function(first_weekday, rule_kind, rule_n, year) {
  .rm_vec(C_week_weekrules_week_year_start_number, list(first_weekday, rule_kind, rule_n, year), c(FALSE, FALSE, FALSE, FALSE))
}

week_weekrules_week_year_start <- function(first_weekday, rule_kind, rule_n, year) {
  .rm_vec(C_week_weekrules_week_year_start, list(first_weekday, rule_kind, rule_n, year), c(FALSE, FALSE, FALSE, FALSE))
}

week_weekrules_week_in_calendar_year <- function(first_weekday, rule_kind, rule_n, year, month, day) {
  .rm_vec(C_week_weekrules_week_in_calendar_year, list(first_weekday, rule_kind, rule_n, year, month, day), c(FALSE, FALSE, FALSE, FALSE, FALSE, FALSE))
}

arithmetic_add_interval <- function(value, difference, kind, subtract) {
  .rm_vec(C_arithmetic_add_interval, list(value, difference, kind, subtract), c(FALSE, FALSE, FALSE, FALSE))
}

arithmetic_invert_interval <- function(value, difference, kind) {
  .rm_vec(C_arithmetic_invert_interval, list(value, difference, kind), c(FALSE, FALSE, FALSE))
}

arithmetic_add_business <- function(value, difference, kind, subtract, day_start, day_seconds, week_days) {
  .rm_vec(C_arithmetic_add_business, list(value, difference, kind, subtract, day_start, day_seconds, week_days), c(FALSE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE))
}

arithmetic_invert_business <- function(value, difference, kind, day_start, day_seconds, week_days) {
  .rm_vec(C_arithmetic_invert_business, list(value, difference, kind, day_start, day_seconds, week_days), c(FALSE, FALSE, FALSE, FALSE, FALSE, FALSE))
}

arithmetic_calcmode_from_name <- function(name) {
  .rm_vec(C_arithmetic_calcmode_from_name, list(name), c(FALSE))
}

arithmetic_difference <- function(from, to, calc_mode, day_start, day_seconds, week_days) {
  .rm_vec(C_arithmetic_difference, list(from, to, calc_mode, day_start, day_seconds, week_days), c(FALSE, FALSE, FALSE, FALSE, FALSE, FALSE))
}

arithmetic_check_size <- function(difference, kind) {
  .rm_vec(C_arithmetic_check_size, list(difference, kind), c(FALSE, FALSE))
}

arithmetic_range_interrupts <- function(difference, kind, subtract) {
  .rm_vec(C_arithmetic_range_interrupts, list(difference, kind, subtract), c(FALSE, FALSE, FALSE))
}

arithmetic_civil <- function(function_name, left, right, subtract) {
  .rm_vec(C_arithmetic_civil, list(function_name, left, right, subtract), c(FALSE, FALSE, FALSE, FALSE))
}

compare_compare_durations <- function(left, right, mode, kind, day_seconds, week_days) {
  .rm_vec(C_compare_compare_durations, list(left, right, mode, kind, day_seconds, week_days), c(FALSE, FALSE, FALSE, FALSE, FALSE, FALSE))
}

compare_compare_texts <- function(left, right, settings) {
  .rm_vec(C_compare_compare_texts, list(left, right, settings), c(FALSE, FALSE, FALSE))
}

interval_calc_from_name <- function(name) {
  .rm_vec(C_interval_calc_from_name, list(name), c(FALSE))
}

interval_mode_name <- function(mode) {
  .rm_vec(C_interval_mode_name, list(mode), c(FALSE))
}

interval_kind_name <- function(kind) {
  .rm_vec(C_interval_kind_name, list(kind), c(FALSE))
}

interval_kind_from_name <- function(name) {
  .rm_vec(C_interval_kind_from_name, list(name), c(FALSE))
}

interval_interval_field_text <- function(difference, mode, kind) {
  .rm_vec(C_interval_interval_field_text, list(difference, mode, kind), c(FALSE, FALSE, FALSE))
}

interval_interval_text <- function(difference, mode, kind) {
  .rm_vec(C_interval_interval_text, list(difference, mode, kind), c(FALSE, FALSE, FALSE))
}

interval_interval_text_carry <- function(difference, mode, kind) {
  .rm_vec(C_interval_interval_text_carry, list(difference, mode, kind), c(FALSE, FALSE, FALSE))
}

interval_interval_normalized <- function(difference, mode, kind, day_seconds, week_days) {
  .rm_vec(C_interval_interval_normalized, list(difference, mode, kind, day_seconds, week_days), c(FALSE, FALSE, FALSE, FALSE, FALSE))
}

interval_interval_length_seconds <- function(difference, mode, kind, day_seconds, week_days) {
  .rm_vec(C_interval_interval_length_seconds, list(difference, mode, kind, day_seconds, week_days), c(FALSE, FALSE, FALSE, FALSE, FALSE))
}

interval_interval_convert <- function(difference, mode, kind, to_kind, day_seconds, week_days) {
  .rm_vec(C_interval_interval_convert, list(difference, mode, kind, to_kind, day_seconds, week_days), c(FALSE, FALSE, FALSE, FALSE, FALSE, FALSE))
}

interval_interval_combine <- function(left, right, mode, kind, subtract, normalize, day_seconds, week_days) {
  .rm_vec(C_interval_interval_combine, list(left, right, mode, kind, subtract, normalize, day_seconds, week_days), c(FALSE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE))
}

interval_interval_compare <- function(left, right, mode, kind, day_seconds, week_days) {
  .rm_vec(C_interval_interval_compare, list(left, right, mode, kind, day_seconds, week_days), c(FALSE, FALSE, FALSE, FALSE, FALSE, FALSE))
}

interval_interval_render <- function(difference, mode, kind, pattern, day_seconds, week_days) {
  .rm_vec(C_interval_interval_render, list(difference, mode, kind, pattern, day_seconds, week_days), c(FALSE, FALSE, FALSE, FALSE, FALSE, FALSE))
}

interval_interval_render_with <- function(difference, mode, kind, pattern, day_seconds, week_days, calc, decimals) {
  .rm_vec(C_interval_interval_render_with, list(difference, mode, kind, pattern, day_seconds, week_days, calc, decimals), c(FALSE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE))
}

interval_interval_parse <- function(text, mode_word, no_normalize, kind, day_seconds, week_days) {
  .rm_vec(C_interval_interval_parse, list(text, mode_word, no_normalize, kind, day_seconds, week_days), c(FALSE, FALSE, FALSE, FALSE, FALSE, FALSE))
}

interval_interval_parse_words <- function(text, mode_word, no_normalize, kind, day_seconds, week_days, settings) {
  .rm_vec(C_interval_interval_parse_words, list(text, mode_word, no_normalize, kind, day_seconds, week_days, settings), c(FALSE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE))
}

date_set_datevalue_from_civil <- function(zone, fields, prefer_dst) {
  .rm_vec(C_date_set_datevalue_from_civil, list(zone, fields, prefer_dst), c(FALSE, FALSE, FALSE))
}

date_set_datevalue_from_utc <- function(zone, utc) {
  .rm_vec(C_date_set_datevalue_from_utc, list(zone, utc), c(FALSE, FALSE))
}

date_set_datevalue_in_zone <- function(handle, zone) {
  .rm_vec(C_date_set_datevalue_in_zone, list(handle, zone), c(FALSE, FALSE))
}

date_set_datevalue_with_field <- function(handle, field, value, has_flag, flag) {
  .rm_vec(C_date_set_datevalue_with_field, list(handle, field, value, has_flag, flag), c(FALSE, FALSE, FALSE, FALSE, FALSE))
}

date_set_datevalue_with_field_text <- function(handle, field, value, has_flag, flag) {
  .rm_vec(C_date_set_datevalue_with_field_text, list(handle, field, value, has_flag, flag), c(FALSE, FALSE, FALSE, FALSE, FALSE))
}

date_set_datevalue_free <- function(handle) {
  invisible(.rm_check(.Call(C_date_set_datevalue_free, handle)))
}

date_set_datevalue_zone <- function(handle) {
  .rm_vec(C_date_set_datevalue_zone, list(handle), c(FALSE))
}

date_set_datevalue_compact <- function(handle) {
  .rm_vec(C_date_set_datevalue_compact, list(handle), c(FALSE))
}

date_set_datevalue_fields <- function(handle) {
  .rm_vec(C_date_set_datevalue_fields, list(handle), c(FALSE))
}

date_set_datevalue_utc_fields <- function(handle) {
  .rm_vec(C_date_set_datevalue_utc_fields, list(handle), c(FALSE))
}

date_set_datevalue_epoch_seconds <- function(handle) {
  .rm_vec(C_date_set_datevalue_epoch_seconds, list(handle), c(FALSE))
}

date_set_datevalue_fields_in <- function(handle, zone) {
  .rm_vec(C_date_set_datevalue_fields_in, list(handle, zone), c(FALSE, FALSE))
}

business_calendar_new <- function(settings, now = NULL) {
  .rm_vec(C_business_calendar_new, list(settings, .rm_clock(now)), c(FALSE, FALSE))
}

business_calendar_free <- function(handle) {
  invisible(.rm_check(.Call(C_business_calendar_free, handle)))
}

business_calendar_hours <- function(handle) {
  .rm_vec(C_business_calendar_hours, list(handle), c(FALSE))
}

business_calendar_len <- function(handle) {
  .rm_vec(C_business_calendar_len, list(handle), c(FALSE))
}

business_calendar_is_empty <- function(handle) {
  .rm_vec(C_business_calendar_is_empty, list(handle), c(FALSE))
}

business_calendar_list <- function(handle, year) {
  .rm_vec(C_business_calendar_list, list(handle, year), c(FALSE, FALSE))
}

business_calendar_labels_on <- function(handle, value) {
  .rm_vec(C_business_calendar_labels_on, list(handle, value), c(FALSE, FALSE))
}

business_calendar_is_working_day <- function(handle, value) {
  .rm_vec(C_business_calendar_is_working_day, list(handle, value), c(FALSE, FALSE))
}

business_calendar_is_working_moment <- function(handle, value, check_time) {
  .rm_vec(C_business_calendar_is_working_moment, list(handle, value, check_time), c(FALSE, FALSE, FALSE))
}

business_calendar_next <- function(handle, value, offset, check_time) {
  .rm_vec(C_business_calendar_next, list(handle, value, offset, check_time), c(FALSE, FALSE, FALSE, FALSE))
}

business_calendar_previous <- function(handle, value, offset, check_time) {
  .rm_vec(C_business_calendar_previous, list(handle, value, offset, check_time), c(FALSE, FALSE, FALSE, FALSE))
}

business_calendar_nearest <- function(handle, value, later) {
  .rm_vec(C_business_calendar_nearest, list(handle, value, later), c(FALSE, FALSE, FALSE))
}

error_error_from_code <- function(code) {
  .rm_vec(C_error_error_from_code, list(code), c(FALSE))
}

encoding_is_known <- function(name) {
  .rm_vec(C_encoding_is_known, list(name), c(FALSE))
}

encoding_decode <- function(name, bytes) {
  .rm_vec(C_encoding_decode, list(name, bytes), c(FALSE, FALSE))
}

encoding_auto_candidates <- function(language) {
  .rm_vec(C_encoding_auto_candidates, list(language), c(FALSE))
}

language_wordtable_month_of <- function(language, word) {
  .rm_vec(C_language_wordtable_month_of, list(language, word), c(FALSE, FALSE))
}

language_wordtable_weekday_of <- function(language, word) {
  .rm_vec(C_language_wordtable_weekday_of, list(language, word), c(FALSE, FALSE))
}

language_wordtable_ordinal <- function(language, number) {
  .rm_vec(C_language_wordtable_ordinal, list(language, number), c(FALSE, FALSE))
}

language_wordtable_to_english <- function(language, text, names) {
  .rm_vec(C_language_wordtable_to_english, list(language, text, names), c(FALSE, FALSE, FALSE))
}

navigation_weekday_from_text <- function(language, text) {
  .rm_vec(C_navigation_weekday_from_text, list(language, text), c(FALSE, FALSE))
}

navigation_utc_seconds <- function(zone, local) {
  .rm_vec(C_navigation_utc_seconds, list(zone, local), c(FALSE, FALSE))
}

supplied_date_text_flags <- function(text) {
  .rm_vec(C_supplied_date_text_flags, list(text), c(FALSE))
}

supplied_time_text_flags <- function(text) {
  .rm_vec(C_supplied_time_text_flags, list(text), c(FALSE))
}

parse_short_year <- function(two_digits, rule_kind, rule_n, current_year) {
  .rm_vec(C_parse_short_year, list(two_digits, rule_kind, rule_n, current_year), c(FALSE, FALSE, FALSE, FALSE))
}

parse_parse_iso_date <- function(text, today = NULL, rule_kind, rule_n) {
  .rm_vec(C_parse_parse_iso_date, list(text, .rm_clock(today), rule_kind, rule_n), c(FALSE, FALSE, FALSE, FALSE))
}

parse_text_read_time_text <- function(text) {
  .rm_vec(C_parse_text_read_time_text, list(text), c(FALSE))
}

pattern_parse_with_pattern <- function(handle, pattern, text) {
  .rm_vec(C_pattern_parse_with_pattern, list(handle, pattern, text), c(FALSE, FALSE, FALSE))
}

recurrence_recurrence_frequency_text <- function(handle) {
  .rm_vec(C_recurrence_recurrence_frequency_text, list(handle), c(FALSE))
}

recurrence_recurrence_describe <- function(handle) {
  .rm_vec(C_recurrence_recurrence_describe, list(handle), c(FALSE))
}

recurrence_recurrence_modifier_text <- function(handle) {
  .rm_vec(C_recurrence_recurrence_modifier_text, list(handle), c(FALSE))
}

recurrence_recurrence_nth <- function(handle, settings, now = NULL, n) {
  .rm_vec(C_recurrence_recurrence_nth, list(handle, settings, .rm_clock(now), n), c(FALSE, FALSE, FALSE, FALSE))
}

recurrence_frequency_parse <- function(text) {
  .rm_vec(C_recurrence_frequency_parse, list(text), c(FALSE))
}

recurrence_frequency_text <- function(text) {
  .rm_vec(C_recurrence_frequency_text, list(text), c(FALSE))
}

recurrence_frequency_is_fixed_date <- function(text) {
  .rm_vec(C_recurrence_frequency_is_fixed_date, list(text), c(FALSE))
}

recurrence_shown <- function(value) {
  .rm_vec(C_recurrence_shown, list(value), c(FALSE))
}

settings_context_get <- function(handle, name) {
  .rm_vec(C_settings_context_get, list(handle, name), c(FALSE, FALSE))
}

settings_context_first_weekday <- function(handle) {
  .rm_vec(C_settings_context_first_weekday, list(handle), c(FALSE))
}

settings_context_us_order <- function(handle) {
  .rm_vec(C_settings_context_us_order, list(handle), c(FALSE))
}

settings_context_all_hours <- function(handle) {
  .rm_vec(C_settings_context_all_hours, list(handle), c(FALSE))
}

settings_context_nearest_prefers_later <- function(handle) {
  .rm_vec(C_settings_context_nearest_prefers_later, list(handle), c(FALSE))
}

zone_events_seconds_of <- function(value) {
  .rm_vec(C_zone_events_seconds_of, list(value), c(FALSE))
}

zone_events_fields_from <- function(seconds) {
  .rm_vec(C_zone_events_fields_from, list(seconds), c(FALSE))
}

text_session_shown <- function(value) {
  .rm_vec(C_text_session_shown, list(value), c(FALSE))
}

.rm_reasons <- c("parse/empty", "parse/unrecognized", "parse/invalid-date", "parse/invalid-in-zone", "parse/unknown-zone", "parse/wrong-weekday", "parse/weekday-not-allowed", "parse/two-times", "parse/offset-too-large", "parse/empty-duration", "parse/invalid-duration", "parse/non-numeric-field", "parse/invalid-frequency", "date-only/empty", "date-only/unrecognized", "date-only/invalid-date", "date-only/invalid-in-zone", "time-only/empty", "time-only/unrecognized", "time-only/invalid-date", "time-only/invalid-in-zone", "pattern/empty", "pattern/unrecognized", "pattern/invalid-date", "pattern/invalid-in-zone", "pattern/wrong-weekday", "pattern-error/year-twice", "pattern-error/month-twice", "pattern-error/day-twice", "pattern-error/hour-twice", "pattern-error/minute-twice", "pattern-error/second-twice", "pattern-error/weekday-twice", "pattern-error/meridiem-twice", "pattern-error/zone-twice", "pattern-error/iso-year-twice", "pattern-error/iso-week-twice", "pattern-error/sunday-year-twice", "pattern-error/sunday-week-twice", "pattern-error/date-incomplete", "pattern-error/time-incomplete", "pattern-error/iso-week-incomplete", "pattern-error/sunday-week-incomplete", "pattern-error/unknown-zone", "value/no-value", "convert/unknown-zone", "convert/invalid-in-zone", "set/invalid-arguments", "set/invalid-date", "set/invalid-date-argument", "set/invalid-time-argument", "set/unknown-field", "set/unknown-option", "set/unknown-mode", "set/non-numeric-option", "set/non-numeric-field", "calculate/unusable-operand", "modifiers/unknown-modifier", "dates/reversed-range", "dates/out-of-range", "dates/search-limit", "occurrence/invalid-start", "occurrence/invalid-end", "occurrence/invalid-base")

% Written by tools/gen_r.py; do not edit.
\name{ricemathdatelogic-functions}
\title{The functions of ricemathdatelogic}
\alias{arithmetic_add_business}
\alias{arithmetic_add_fields}
\alias{arithmetic_add_interval}
\alias{arithmetic_calcmode_from_name}
\alias{arithmetic_check_size}
\alias{arithmetic_civil}
\alias{arithmetic_difference}
\alias{arithmetic_invert_business}
\alias{arithmetic_invert_interval}
\alias{arithmetic_range_interrupts}
\alias{business_arith_add_business_in}
\alias{business_arith_invert_business_in}
\alias{business_calendar_free}
\alias{business_calendar_hours}
\alias{business_calendar_is_empty}
\alias{business_calendar_is_working_day}
\alias{business_calendar_is_working_moment}
\alias{business_calendar_labels_on}
\alias{business_calendar_len}
\alias{business_calendar_list}
\alias{business_calendar_nearest}
\alias{business_calendar_new}
\alias{business_calendar_next}
\alias{business_calendar_previous}
\alias{calendar_civil_from_epoch}
\alias{calendar_date_of_day_number}
\alias{calendar_date_of_ordinal}
\alias{calendar_day_number}
\alias{calendar_day_of_year}
\alias{calendar_days_in_all_months}
\alias{calendar_days_in_month}
\alias{calendar_days_in_year}
\alias{calendar_epoch_seconds}
\alias{calendar_expand_short_year}
\alias{calendar_is_leap_year}
\alias{calendar_is_valid_clock}
\alias{calendar_is_valid_date_time}
\alias{calendar_nth_weekday}
\alias{calendar_weekday}
\alias{compare_compare_durations}
\alias{compare_compare_fields}
\alias{compare_compare_texts}
\alias{date_set_datevalue_compact}
\alias{date_set_datevalue_epoch_seconds}
\alias{date_set_datevalue_fields}
\alias{date_set_datevalue_fields_in}
\alias{date_set_datevalue_free}
\alias{date_set_datevalue_from_civil}
\alias{date_set_datevalue_from_utc}
\alias{date_set_datevalue_in_zone}
\alias{date_set_datevalue_utc_fields}
\alias{date_set_datevalue_with_field}
\alias{date_set_datevalue_with_field_text}
\alias{date_set_datevalue_zone}
\alias{edge_calendar_civil_fields}
\alias{edge_calendar_numbered_day}
\alias{edge_calendar_numbered_weekday}
\alias{edge_calendar_ordinal_date}
\alias{edge_calendar_shown}
\alias{edge_calendar_week_start_fields}
\alias{edge_calendar_week_text}
\alias{edge_calendar_weekday_name}
\alias{edge_calendar_weekday_number}
\alias{encoding_auto_candidates}
\alias{encoding_decode}
\alias{encoding_is_known}
\alias{error_error_from_code}
\alias{format_render}
\alias{instant_format_shown_utc}
\alias{instant_parse_shown_utc}
\alias{interval_calc_from_name}
\alias{interval_interval_combine}
\alias{interval_interval_compare}
\alias{interval_interval_convert}
\alias{interval_interval_field_text}
\alias{interval_interval_length_seconds}
\alias{interval_interval_normalized}
\alias{interval_interval_parse}
\alias{interval_interval_parse_words}
\alias{interval_interval_render}
\alias{interval_interval_render_with}
\alias{interval_interval_text}
\alias{interval_interval_text_carry}
\alias{interval_kind_from_name}
\alias{interval_kind_name}
\alias{interval_mode_name}
\alias{language_wordtable_month_of}
\alias{language_wordtable_ordinal}
\alias{language_wordtable_to_english}
\alias{language_wordtable_weekday_of}
\alias{navigation_utc_seconds}
\alias{navigation_weekday_from_text}
\alias{parse_parse_date_text}
\alias{parse_parse_iso_date}
\alias{parse_short_year}
\alias{parse_text_read_time_text}
\alias{pattern_parse_with_pattern}
\alias{recurrence_frequency_is_fixed_date}
\alias{recurrence_frequency_parse}
\alias{recurrence_frequency_text}
\alias{recurrence_recurrence_dates}
\alias{recurrence_recurrence_describe}
\alias{recurrence_recurrence_free}
\alias{recurrence_recurrence_frequency_text}
\alias{recurrence_recurrence_modifier_text}
\alias{recurrence_recurrence_new}
\alias{recurrence_recurrence_nth}
\alias{recurrence_recurrence_set_frequency}
\alias{recurrence_set_anchor}
\alias{recurrence_set_lower}
\alias{recurrence_set_upper}
\alias{recurrence_shown}
\alias{settings_context_add_holiday}
\alias{settings_context_all_hours}
\alias{settings_context_first_weekday}
\alias{settings_context_free}
\alias{settings_context_get}
\alias{settings_context_nearest_prefers_later}
\alias{settings_context_new}
\alias{settings_context_us_order}
\alias{settings_set_date_order}
\alias{settings_set_language}
\alias{settings_set_working_day}
\alias{supplied_date_text_flags}
\alias{supplied_time_text_flags}
\alias{text_session_shown}
\alias{week_week_pair}
\alias{week_week_start}
\alias{week_weekonerule_parse}
\alias{week_weekrules_week_in_calendar_year}
\alias{week_weekrules_week_year_start}
\alias{week_weekrules_week_year_start_number}
\alias{week_weeks_in_year}
\alias{working_is_working_time}
\alias{working_nearest}
\alias{working_step}
\alias{zone_events_fields_from}
\alias{zone_events_seconds_of}
\alias{ricemathdatelogic-functions}
\description{Each function calls the C function of the same name with the prefix \code{rm_datelogic_}.
See the page r/README.md of the package for the inputs and results.}
\usage{
calendar_is_leap_year(year)
calendar_days_in_year(year)
calendar_days_in_month(year, month)
calendar_day_number(year, month, day)
calendar_date_of_day_number(number)
calendar_days_in_all_months(year)
calendar_expand_short_year(two_digits, current_year)
calendar_date_of_ordinal(year, ordinal)
calendar_nth_weekday(year, n, weekday_number, month)
calendar_weekday(year, month, day)
calendar_epoch_seconds(value)
calendar_civil_from_epoch(seconds)
calendar_is_valid_date_time(value)
calendar_is_valid_clock(hour, minute, second)
calendar_day_of_year(year, month, day)
compare_compare_fields(left, right)
week_weeks_in_year(first_weekday, rule_kind, rule_n, year)
week_week_pair(first_weekday, rule_kind, rule_n, year, month, day)
week_week_start(first_weekday, rule_kind, rule_n, week_year, week)
arithmetic_add_fields(value, difference, subtract)
instant_parse_shown_utc(text)
instant_format_shown_utc(value)
settings_context_new()
settings_context_free(handle)
settings_set_language(handle, text)
settings_set_date_order(handle, us_order)
settings_context_add_holiday(handle, date, name)
settings_set_working_day(handle, start_seconds, end_seconds)
parse_parse_date_text(handle, text, today = NULL)
format_render(handle, value, pattern)
working_step(handle, value, days, backward)
recurrence_recurrence_new()
recurrence_recurrence_free(handle)
recurrence_recurrence_set_frequency(handle, settings, now = NULL, text)
recurrence_set_anchor(handle, value)
recurrence_set_lower(handle, value)
recurrence_set_upper(handle, value)
recurrence_recurrence_dates(handle, settings, now = NULL, low, high)
working_is_working_time(handle, value)
working_nearest(handle, value, later)
business_arith_add_business_in(handle, value, difference, kind, subtract, day_start, day_seconds, week_days)
business_arith_invert_business_in(handle, value, difference, kind, day_start, day_seconds, week_days)
edge_calendar_civil_fields(text)
edge_calendar_weekday_name(number)
edge_calendar_weekday_number(name)
edge_calendar_shown(value, with_clock)
edge_calendar_ordinal_date(year, day)
edge_calendar_numbered_day(number)
edge_calendar_numbered_weekday(year, month, weekday, occurrence)
edge_calendar_week_text(first_weekday, rule_kind, rule_n, value)
edge_calendar_week_start_fields(first_weekday, rule_kind, rule_n, year, week)
week_weekonerule_parse(text)
week_weekrules_week_year_start_number(first_weekday, rule_kind, rule_n, year)
week_weekrules_week_year_start(first_weekday, rule_kind, rule_n, year)
week_weekrules_week_in_calendar_year(first_weekday, rule_kind, rule_n, year, month, day)
arithmetic_add_interval(value, difference, kind, subtract)
arithmetic_invert_interval(value, difference, kind)
arithmetic_add_business(value, difference, kind, subtract, day_start, day_seconds, week_days)
arithmetic_invert_business(value, difference, kind, day_start, day_seconds, week_days)
arithmetic_calcmode_from_name(name)
arithmetic_difference(from, to, calc_mode, day_start, day_seconds, week_days)
arithmetic_check_size(difference, kind)
arithmetic_range_interrupts(difference, kind, subtract)
arithmetic_civil(function_name, left, right, subtract)
compare_compare_durations(left, right, mode, kind, day_seconds, week_days)
compare_compare_texts(left, right, settings)
interval_calc_from_name(name)
interval_mode_name(mode)
interval_kind_name(kind)
interval_kind_from_name(name)
interval_interval_field_text(difference, mode, kind)
interval_interval_text(difference, mode, kind)
interval_interval_text_carry(difference, mode, kind)
interval_interval_normalized(difference, mode, kind, day_seconds, week_days)
interval_interval_length_seconds(difference, mode, kind, day_seconds, week_days)
interval_interval_convert(difference, mode, kind, to_kind, day_seconds, week_days)
interval_interval_combine(left, right, mode, kind, subtract, normalize, day_seconds, week_days)
interval_interval_compare(left, right, mode, kind, day_seconds, week_days)
interval_interval_render(difference, mode, kind, pattern, day_seconds, week_days)
interval_interval_render_with(difference, mode, kind, pattern, day_seconds, week_days, calc, decimals)
interval_interval_parse(text, mode_word, no_normalize, kind, day_seconds, week_days)
interval_interval_parse_words(text, mode_word, no_normalize, kind, day_seconds, week_days, settings)
date_set_datevalue_from_civil(zone, fields, prefer_dst)
date_set_datevalue_from_utc(zone, utc)
date_set_datevalue_in_zone(handle, zone)
date_set_datevalue_with_field(handle, field, value, has_flag, flag)
date_set_datevalue_with_field_text(handle, field, value, has_flag, flag)
date_set_datevalue_free(handle)
date_set_datevalue_zone(handle)
date_set_datevalue_compact(handle)
date_set_datevalue_fields(handle)
date_set_datevalue_utc_fields(handle)
date_set_datevalue_epoch_seconds(handle)
date_set_datevalue_fields_in(handle, zone)
business_calendar_new(settings, now = NULL)
business_calendar_free(handle)
business_calendar_hours(handle)
business_calendar_len(handle)
business_calendar_is_empty(handle)
business_calendar_list(handle, year)
business_calendar_labels_on(handle, value)
business_calendar_is_working_day(handle, value)
business_calendar_is_working_moment(handle, value, check_time)
business_calendar_next(handle, value, offset, check_time)
business_calendar_previous(handle, value, offset, check_time)
business_calendar_nearest(handle, value, later)
error_error_from_code(code)
encoding_is_known(name)
encoding_decode(name, bytes)
encoding_auto_candidates(language)
language_wordtable_month_of(language, word)
language_wordtable_weekday_of(language, word)
language_wordtable_ordinal(language, number)
language_wordtable_to_english(language, text, names)
navigation_weekday_from_text(language, text)
navigation_utc_seconds(zone, local)
supplied_date_text_flags(text)
supplied_time_text_flags(text)
parse_short_year(two_digits, rule_kind, rule_n, current_year)
parse_parse_iso_date(text, today = NULL, rule_kind, rule_n)
parse_text_read_time_text(text)
pattern_parse_with_pattern(handle, pattern, text)
recurrence_recurrence_frequency_text(handle)
recurrence_recurrence_describe(handle)
recurrence_recurrence_modifier_text(handle)
recurrence_recurrence_nth(handle, settings, now = NULL, n)
recurrence_frequency_parse(text)
recurrence_frequency_text(text)
recurrence_frequency_is_fixed_date(text)
recurrence_shown(value)
settings_context_get(handle, name)
settings_context_first_weekday(handle)
settings_context_us_order(handle)
settings_context_all_hours(handle)
settings_context_nearest_prefers_later(handle)
zone_events_seconds_of(value)
zone_events_fields_from(seconds)
text_session_shown(value)
}
\value{The result of the C function; an error is a condition of class \code{ricemath_datelogic_error}.}

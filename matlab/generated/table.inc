/* Written by tools/gen_matlab.py; do not edit. */

static const char *const REASONS[] = {"parse/empty", "parse/unrecognized", "parse/invalid-date", "parse/invalid-in-zone", "parse/unknown-zone", "parse/wrong-weekday", "parse/weekday-not-allowed", "parse/two-times", "parse/offset-too-large", "parse/empty-duration", "parse/invalid-duration", "parse/non-numeric-field", "parse/invalid-frequency", "date-only/empty", "date-only/unrecognized", "date-only/invalid-date", "date-only/invalid-in-zone", "time-only/empty", "time-only/unrecognized", "time-only/invalid-date", "time-only/invalid-in-zone", "pattern/empty", "pattern/unrecognized", "pattern/invalid-date", "pattern/invalid-in-zone", "pattern/wrong-weekday", "pattern-error/year-twice", "pattern-error/month-twice", "pattern-error/day-twice", "pattern-error/hour-twice", "pattern-error/minute-twice", "pattern-error/second-twice", "pattern-error/weekday-twice", "pattern-error/meridiem-twice", "pattern-error/zone-twice", "pattern-error/iso-year-twice", "pattern-error/iso-week-twice", "pattern-error/sunday-year-twice", "pattern-error/sunday-week-twice", "pattern-error/date-incomplete", "pattern-error/time-incomplete", "pattern-error/iso-week-incomplete", "pattern-error/sunday-week-incomplete", "pattern-error/unknown-zone", "value/no-value", "convert/unknown-zone", "convert/invalid-in-zone", "set/invalid-arguments", "set/invalid-date", "set/invalid-date-argument", "set/invalid-time-argument", "set/unknown-field", "set/unknown-option", "set/unknown-mode", "set/non-numeric-option", "set/non-numeric-field", "calculate/unusable-operand", "modifiers/unknown-modifier", "dates/reversed-range", "dates/out-of-range", "dates/search-limit", "occurrence/invalid-start", "occurrence/invalid-end", "occurrence/invalid-base"};

static int32_t call_calendar_is_leap_year(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_calendar_is_leap_year(a->l[0], &a->o32[0], d);
}

static int32_t call_calendar_days_in_year(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_calendar_days_in_year(a->l[0], &a->o64[0], d);
}

static int32_t call_calendar_days_in_month(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_calendar_days_in_month(a->l[0], a->l[1], &a->o64[0], d);
}

static int32_t call_calendar_day_number(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_calendar_day_number(a->l[0], a->l[1], a->l[2], &a->o64[0], d);
}

static int32_t call_calendar_date_of_day_number(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_calendar_date_of_day_number(a->l[0], &a->dout[0], d);
}

static int32_t call_calendar_days_in_all_months(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_calendar_days_in_all_months(a->l[0], a->ou, d);
}

static int32_t call_calendar_expand_short_year(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_calendar_expand_short_year(a->l[0], a->l[1], &a->o64[0], d);
}

static int32_t call_calendar_date_of_ordinal(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_calendar_date_of_ordinal(a->l[0], a->l[1], &a->o64[0], &a->o64[1], d);
}

static int32_t call_calendar_nth_weekday(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_calendar_nth_weekday(a->l[0], a->l[1], a->l[2], a->l[3], &a->o32[0], &a->dout[0], d);
}

static int32_t call_calendar_weekday(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_calendar_weekday(a->l[0], a->l[1], a->l[2], &a->o64[0], d);
}

static int32_t call_calendar_epoch_seconds(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_calendar_epoch_seconds(&a->di[0], &a->o64[0], d);
}

static int32_t call_calendar_civil_from_epoch(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_calendar_civil_from_epoch(a->l[0], &a->dout[0], d);
}

static int32_t call_calendar_is_valid_date_time(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_calendar_is_valid_date_time(&a->di[0], &a->o32[0], d);
}

static int32_t call_calendar_is_valid_clock(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_calendar_is_valid_clock(a->l[0], a->l[1], a->l[2], &a->o32[0], d);
}

static int32_t call_calendar_day_of_year(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_calendar_day_of_year(a->l[0], a->l[1], a->l[2], &a->o64[0], d);
}

static int32_t call_compare_compare_fields(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_compare_compare_fields(a->vp[0], a->vl[0], a->vp[1], a->vl[1], &a->o32[0], d);
}

static int32_t call_week_weeks_in_year(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_week_weeks_in_year((int32_t)a->l[0], (int32_t)a->l[1], (int32_t)a->l[2], a->l[3], &a->o64[0], d);
}

static int32_t call_week_week_pair(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_week_week_pair((int32_t)a->l[0], (int32_t)a->l[1], (int32_t)a->l[2], a->l[3], a->l[4], a->l[5], &a->o64[0], &a->o64[1], d);
}

static int32_t call_week_week_start(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_week_week_start((int32_t)a->l[0], (int32_t)a->l[1], (int32_t)a->l[2], a->l[3], a->l[4], &a->dout[0], d);
}

static int32_t call_instant_parse_shown_utc(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_instant_parse_shown_utc(a->tp[0], a->tl[0], &a->dout[0], d);
}

static int32_t call_instant_format_shown_utc(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_instant_format_shown_utc(&a->di[0], a->buf, a->cap, &a->needed, d);
}

static int32_t call_edge_calendar_civil_fields(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_edge_calendar_civil_fields(a->tp[0], a->tl[0], &a->dout[0], d);
}

static int32_t call_edge_calendar_weekday_name(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_edge_calendar_weekday_name(a->l[0], a->buf, a->cap, &a->needed, d);
}

static int32_t call_edge_calendar_weekday_number(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_edge_calendar_weekday_number(a->tp[0], a->tl[0], &a->o64[0], d);
}

static int32_t call_edge_calendar_shown(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_edge_calendar_shown(&a->di[0], (int32_t)a->l[0], a->buf, a->cap, &a->needed, d);
}

static int32_t call_edge_calendar_ordinal_date(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_edge_calendar_ordinal_date(a->l[0], a->f[0], &a->dout[0], &a->o32[0], &a->o32[1], d);
}

static int32_t call_edge_calendar_numbered_day(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_edge_calendar_numbered_day(a->l[0], &a->dout[0], &a->o32[0], d);
}

static int32_t call_edge_calendar_numbered_weekday(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_edge_calendar_numbered_weekday(a->l[0], a->l[1], a->l[2], a->l[3], &a->dout[0], &a->o32[0], d);
}

static int32_t call_edge_calendar_week_text(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_edge_calendar_week_text((int32_t)a->l[0], (int32_t)a->l[1], (int32_t)a->l[2], &a->di[0], a->buf, a->cap, &a->needed, d);
}

static int32_t call_edge_calendar_week_start_fields(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_edge_calendar_week_start_fields((int32_t)a->l[0], (int32_t)a->l[1], (int32_t)a->l[2], a->l[3], a->l[4], &a->dout[0], d);
}

static int32_t call_week_weekonerule_parse(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_week_weekonerule_parse(a->tp[0], a->tl[0], &a->o32[0], &a->o32[1], d);
}

static int32_t call_week_weekrules_week_year_start_number(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_week_weekrules_week_year_start_number((int32_t)a->l[0], (int32_t)a->l[1], (int32_t)a->l[2], a->l[3], &a->o64[0], d);
}

static int32_t call_week_weekrules_week_year_start(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_week_weekrules_week_year_start((int32_t)a->l[0], (int32_t)a->l[1], (int32_t)a->l[2], a->l[3], &a->dout[0], d);
}

static int32_t call_week_weekrules_week_in_calendar_year(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_week_weekrules_week_in_calendar_year((int32_t)a->l[0], (int32_t)a->l[1], (int32_t)a->l[2], a->l[3], a->l[4], a->l[5], &a->o64[0], d);
}

static int32_t call_arithmetic_calcmode_from_name(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_arithmetic_calcmode_from_name(a->tp[0], a->tl[0], &a->o32[0], d);
}

static int32_t call_arithmetic_civil(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_arithmetic_civil(a->tp[0], a->tl[0], a->tp[1], a->tl[1], a->tp[2], a->tl[2], (int32_t)a->l[0], a->buf, a->cap, &a->needed, d);
}

static int32_t call_interval_calc_from_name(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_interval_calc_from_name(a->tp[0], a->tl[0], &a->o32[0], d);
}

static int32_t call_interval_mode_name(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_interval_mode_name((int32_t)a->l[0], a->buf, a->cap, &a->needed, d);
}

static int32_t call_interval_kind_name(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_interval_kind_name((int32_t)a->l[0], a->buf, a->cap, &a->needed, d);
}

static int32_t call_interval_kind_from_name(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_interval_kind_from_name(a->tp[0], a->tl[0], &a->o32[0], d);
}

static int32_t call_error_error_from_code(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_error_error_from_code(a->tp[0], a->tl[0], &a->o32[0], d);
}

static int32_t call_encoding_is_known(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_encoding_is_known(a->tp[0], a->tl[0], &a->o32[0], d);
}

static int32_t call_encoding_decode(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_encoding_decode(a->tp[0], a->tl[0], a->tp[1], a->tl[1], a->buf, a->cap, &a->needed, d);
}

static int32_t call_encoding_auto_candidates(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_encoding_auto_candidates(a->tp[0], a->tl[0], a->buf, a->cap, &a->needed, d);
}

static int32_t call_language_wordtable_month_of(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_language_wordtable_month_of(a->tp[0], a->tl[0], a->tp[1], a->tl[1], &a->o64[0], d);
}

static int32_t call_language_wordtable_weekday_of(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_language_wordtable_weekday_of(a->tp[0], a->tl[0], a->tp[1], a->tl[1], &a->o64[0], d);
}

static int32_t call_language_wordtable_ordinal(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_language_wordtable_ordinal(a->tp[0], a->tl[0], a->l[0], a->buf, a->cap, &a->needed, d);
}

static int32_t call_language_wordtable_to_english(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_language_wordtable_to_english(a->tp[0], a->tl[0], a->tp[1], a->tl[1], (int32_t)a->l[0], a->buf, a->cap, &a->needed, d);
}

static int32_t call_navigation_weekday_from_text(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_navigation_weekday_from_text(a->tp[0], a->tl[0], a->tp[1], a->tl[1], &a->o64[0], d);
}

static int32_t call_navigation_utc_seconds(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_navigation_utc_seconds(a->tp[0], a->tl[0], &a->di[0], &a->o64[0], d);
}

static int32_t call_supplied_date_text_flags(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_supplied_date_text_flags(a->tp[0], a->tl[0], &a->o32[0], d);
}

static int32_t call_supplied_time_text_flags(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_supplied_time_text_flags(a->tp[0], a->tl[0], &a->o32[0], d);
}

static int32_t call_parse_short_year(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_parse_short_year(a->l[0], (int32_t)a->l[1], (int32_t)a->l[2], a->l[3], &a->o64[0], d);
}

static int32_t call_parse_parse_iso_date(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_parse_parse_iso_date(a->tp[0], a->tl[0], &a->di[0], (int32_t)a->l[0], (int32_t)a->l[1], &a->dout[0], d);
}

static int32_t call_parse_text_read_time_text(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_parse_text_read_time_text(a->tp[0], a->tl[0], &a->o64[0], d);
}

static int32_t call_recurrence_frequency_parse(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_recurrence_frequency_parse(a->tp[0], a->tl[0], d);
}

static int32_t call_recurrence_frequency_text(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_recurrence_frequency_text(a->tp[0], a->tl[0], a->buf, a->cap, &a->needed, d);
}

static int32_t call_recurrence_frequency_is_fixed_date(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_recurrence_frequency_is_fixed_date(a->tp[0], a->tl[0], &a->o32[0], d);
}

static int32_t call_recurrence_shown(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_recurrence_shown(&a->di[0], a->buf, a->cap, &a->needed, d);
}

static int32_t call_zone_events_seconds_of(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_zone_events_seconds_of(&a->di[0], &a->o64[0], d);
}

static int32_t call_zone_events_fields_from(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_zone_events_fields_from(a->l[0], &a->dout[0], d);
}

static int32_t call_text_session_shown(Args *a, rm_datelogic_detail *d) {
    return rm_datelogic_text_session_shown(&a->di[0], a->buf, a->cap, &a->needed, d);
}

static const Entry TABLE[] = {
    {"calendar_is_leap_year", call_calendar_is_leap_year, "l", "I", {"year", "out", "detail"}, {"year"}},
    {"calendar_days_in_year", call_calendar_days_in_year, "l", "L", {"year", "out", "detail"}, {"year"}},
    {"calendar_days_in_month", call_calendar_days_in_month, "ll", "L", {"year", "month", "out", "detail"}, {"year", "month"}},
    {"calendar_day_number", call_calendar_day_number, "lll", "L", {"year", "month", "day", "out", "detail"}, {"year", "month", "day"}},
    {"calendar_date_of_day_number", call_calendar_date_of_day_number, "l", "T", {"number", "out", "detail"}, {"number"}},
    {"calendar_days_in_all_months", call_calendar_days_in_all_months, "l", "W", {"year", "out", "detail"}, {"year"}},
    {"calendar_expand_short_year", call_calendar_expand_short_year, "ll", "L", {"two_digits", "current_year", "out", "detail"}, {"two_digits", "current_year"}},
    {"calendar_date_of_ordinal", call_calendar_date_of_ordinal, "ll", "LL", {"year", "ordinal", "out_month", "out_day", "detail"}, {"year", "ordinal"}},
    {"calendar_nth_weekday", call_calendar_nth_weekday, "llll", "IT", {"year", "n", "weekday_number", "month", "out_found", "out", "detail"}, {"year", "n", "weekday_number", "month"}},
    {"calendar_weekday", call_calendar_weekday, "lll", "L", {"year", "month", "day", "out", "detail"}, {"year", "month", "day"}},
    {"calendar_epoch_seconds", call_calendar_epoch_seconds, "D", "L", {"value", "out", "detail"}, {"value"}},
    {"calendar_civil_from_epoch", call_calendar_civil_from_epoch, "l", "T", {"seconds", "out", "detail"}, {"seconds"}},
    {"calendar_is_valid_date_time", call_calendar_is_valid_date_time, "D", "I", {"value", "out", "detail"}, {"value"}},
    {"calendar_is_valid_clock", call_calendar_is_valid_clock, "lll", "I", {"hour", "minute", "second", "out", "detail"}, {"hour", "minute", "second"}},
    {"calendar_day_of_year", call_calendar_day_of_year, "lll", "L", {"year", "month", "day", "out", "detail"}, {"year", "month", "day"}},
    {"compare_compare_fields", call_compare_compare_fields, "vv", "I", {"left", "left", "right", "right", "out", "detail"}, {"left", "right"}},
    {"week_weeks_in_year", call_week_weeks_in_year, "iiil", "L", {"first_weekday", "rule_kind", "rule_n", "year", "out", "detail"}, {"first_weekday", "rule_kind", "rule_n", "year"}},
    {"week_week_pair", call_week_week_pair, "iiilll", "LL", {"first_weekday", "rule_kind", "rule_n", "year", "month", "day", "out_week_year", "out_week", "detail"}, {"first_weekday", "rule_kind", "rule_n", "year", "month", "day"}},
    {"week_week_start", call_week_week_start, "iiill", "T", {"first_weekday", "rule_kind", "rule_n", "week_year", "week", "out", "detail"}, {"first_weekday", "rule_kind", "rule_n", "week_year", "week"}},
    {"instant_parse_shown_utc", call_instant_parse_shown_utc, "t", "T", {"text", "text", "out", "detail"}, {"text"}},
    {"instant_format_shown_utc", call_instant_format_shown_utc, "D", "S", {"value", "buffer", "capacity", "needed", "detail"}, {"value"}},
    {"edge_calendar_civil_fields", call_edge_calendar_civil_fields, "t", "T", {"text", "text", "out", "detail"}, {"text"}},
    {"edge_calendar_weekday_name", call_edge_calendar_weekday_name, "l", "S", {"number", "buffer", "capacity", "needed", "detail"}, {"number"}},
    {"edge_calendar_weekday_number", call_edge_calendar_weekday_number, "t", "L", {"name", "name", "out", "detail"}, {"name"}},
    {"edge_calendar_shown", call_edge_calendar_shown, "Di", "S", {"value", "with_clock", "buffer", "capacity", "needed", "detail"}, {"value", "with_clock"}},
    {"edge_calendar_ordinal_date", call_edge_calendar_ordinal_date, "ld", "TII", {"year", "day", "out", "found", "has_fraction", "detail"}, {"year", "day"}},
    {"edge_calendar_numbered_day", call_edge_calendar_numbered_day, "l", "TI", {"number", "out", "found", "detail"}, {"number"}},
    {"edge_calendar_numbered_weekday", call_edge_calendar_numbered_weekday, "llll", "TI", {"year", "month", "weekday", "occurrence", "out", "found", "detail"}, {"year", "month", "weekday", "occurrence"}},
    {"edge_calendar_week_text", call_edge_calendar_week_text, "iiiD", "S", {"first_weekday", "rule_kind", "rule_n", "value", "buffer", "capacity", "needed", "detail"}, {"first_weekday", "rule_kind", "rule_n", "value"}},
    {"edge_calendar_week_start_fields", call_edge_calendar_week_start_fields, "iiill", "T", {"first_weekday", "rule_kind", "rule_n", "year", "week", "out", "detail"}, {"first_weekday", "rule_kind", "rule_n", "year", "week"}},
    {"week_weekonerule_parse", call_week_weekonerule_parse, "t", "II", {"text", "text", "out_kind", "out_n", "detail"}, {"text"}},
    {"week_weekrules_week_year_start_number", call_week_weekrules_week_year_start_number, "iiil", "L", {"first_weekday", "rule_kind", "rule_n", "year", "out", "detail"}, {"first_weekday", "rule_kind", "rule_n", "year"}},
    {"week_weekrules_week_year_start", call_week_weekrules_week_year_start, "iiil", "T", {"first_weekday", "rule_kind", "rule_n", "year", "out", "detail"}, {"first_weekday", "rule_kind", "rule_n", "year"}},
    {"week_weekrules_week_in_calendar_year", call_week_weekrules_week_in_calendar_year, "iiilll", "L", {"first_weekday", "rule_kind", "rule_n", "year", "month", "day", "out", "detail"}, {"first_weekday", "rule_kind", "rule_n", "year", "month", "day"}},
    {"arithmetic_calcmode_from_name", call_arithmetic_calcmode_from_name, "t", "I", {"name", "name", "out", "detail"}, {"name"}},
    {"arithmetic_civil", call_arithmetic_civil, "ttti", "S", {"function", "function", "left", "left", "right", "right", "subtract", "buffer", "capacity", "needed", "detail"}, {"function", "left", "right", "subtract"}},
    {"interval_calc_from_name", call_interval_calc_from_name, "t", "I", {"name", "name", "out", "detail"}, {"name"}},
    {"interval_mode_name", call_interval_mode_name, "i", "S", {"mode", "buffer", "capacity", "needed", "detail"}, {"mode"}},
    {"interval_kind_name", call_interval_kind_name, "i", "S", {"kind", "buffer", "capacity", "needed", "detail"}, {"kind"}},
    {"interval_kind_from_name", call_interval_kind_from_name, "t", "I", {"name", "name", "out", "detail"}, {"name"}},
    {"error_error_from_code", call_error_error_from_code, "t", "I", {"code", "code", "out", "detail"}, {"code"}},
    {"encoding_is_known", call_encoding_is_known, "t", "I", {"name", "name", "out", "detail"}, {"name"}},
    {"encoding_decode", call_encoding_decode, "tt", "S", {"name", "name", "bytes", "bytes", "buffer", "capacity", "needed", "detail"}, {"name", "bytes"}},
    {"encoding_auto_candidates", call_encoding_auto_candidates, "t", "S", {"language", "language", "buffer", "capacity", "needed", "detail"}, {"language"}},
    {"language_wordtable_month_of", call_language_wordtable_month_of, "tt", "L", {"language", "language", "word", "word", "out", "detail"}, {"language", "word"}},
    {"language_wordtable_weekday_of", call_language_wordtable_weekday_of, "tt", "L", {"language", "language", "word", "word", "out", "detail"}, {"language", "word"}},
    {"language_wordtable_ordinal", call_language_wordtable_ordinal, "tl", "S", {"language", "language", "number", "buffer", "capacity", "needed", "detail"}, {"language", "number"}},
    {"language_wordtable_to_english", call_language_wordtable_to_english, "tti", "S", {"language", "language", "text", "text", "names", "buffer", "capacity", "needed", "detail"}, {"language", "text", "names"}},
    {"navigation_weekday_from_text", call_navigation_weekday_from_text, "tt", "L", {"language", "language", "text", "text", "out", "detail"}, {"language", "text"}},
    {"navigation_utc_seconds", call_navigation_utc_seconds, "tD", "L", {"zone", "zone", "local", "out", "detail"}, {"zone", "local"}},
    {"supplied_date_text_flags", call_supplied_date_text_flags, "t", "I", {"text", "text", "out", "detail"}, {"text"}},
    {"supplied_time_text_flags", call_supplied_time_text_flags, "t", "I", {"text", "text", "out", "detail"}, {"text"}},
    {"parse_short_year", call_parse_short_year, "liil", "L", {"two_digits", "rule_kind", "rule_n", "current_year", "out", "detail"}, {"two_digits", "rule_kind", "rule_n", "current_year"}},
    {"parse_parse_iso_date", call_parse_parse_iso_date, "tDii", "T", {"text", "text", "today", "rule_kind", "rule_n", "out", "detail"}, {"text", "today", "rule_kind", "rule_n"}},
    {"parse_text_read_time_text", call_parse_text_read_time_text, "t", "L", {"text", "text", "out", "detail"}, {"text"}},
    {"recurrence_frequency_parse", call_recurrence_frequency_parse, "t", "", {"text", "text", "detail"}, {"text"}},
    {"recurrence_frequency_text", call_recurrence_frequency_text, "t", "S", {"text", "text", "buffer", "capacity", "needed", "detail"}, {"text"}},
    {"recurrence_frequency_is_fixed_date", call_recurrence_frequency_is_fixed_date, "t", "I", {"text", "text", "out", "detail"}, {"text"}},
    {"recurrence_shown", call_recurrence_shown, "D", "S", {"value", "buffer", "capacity", "needed", "detail"}, {"value"}},
    {"zone_events_seconds_of", call_zone_events_seconds_of, "D", "L", {"value", "out", "detail"}, {"value"}},
    {"zone_events_fields_from", call_zone_events_fields_from, "l", "T", {"seconds", "out", "detail"}, {"seconds"}},
    {"text_session_shown", call_text_session_shown, "D", "S", {"value", "buffer", "capacity", "needed", "detail"}, {"value"}},
};

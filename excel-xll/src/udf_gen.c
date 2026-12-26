/* Written by tools/gen_xll.py; do not edit. */
#include "xlcore.h"
#include <string.h>

static const char *const N_arithmetic_calcmode_from_name[] = {"name", "name_length", "out", "detail"};
static void f_arithmetic_calcmode_from_name(const xv *a, int n, xv *o) {
    const char * name = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int32_t res = 0;
    if (xll_arg_text(a, n, 0, "name", &name, o)) return;
    if (rm_datelogic_arithmetic_calcmode_from_name((const uint8_t *)name, strlen(name), &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_arithmetic_calcmode_from_name, 4);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_arithmetic_civil[] = {"function", "function_length", "left", "left_length", "right", "right_length", "subtract", "buffer", "capacity", "needed", "detail"};
static void f_arithmetic_civil(const xv *a, int n, xv *o) {
    const char * function = 0;
    const char * left = 0;
    const char * right = 0;
    double subtract = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    uint8_t buf[4096];
    size_t needed = 0;
    if (xll_arg_text(a, n, 0, "function", &function, o)) return;
    if (xll_arg_text(a, n, 1, "left", &left, o)) return;
    if (xll_arg_text(a, n, 2, "right", &right, o)) return;
    if (xll_arg_num(a, n, 3, "subtract", &subtract, o)) return;
    if (rm_datelogic_arithmetic_civil((const uint8_t *)function, strlen(function), (const uint8_t *)left, strlen(left), (const uint8_t *)right, strlen(right), (int32_t)subtract, buf, sizeof buf, &needed, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_arithmetic_civil, 11);
        return;
    }
    xll_set_text(o, (const char *)buf, needed);
}

static const char *const N_calendar_is_leap_year[] = {"year", "out", "detail"};
static void f_calendar_is_leap_year(const xv *a, int n, xv *o) {
    double year = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int32_t res = 0;
    if (xll_arg_num(a, n, 0, "year", &year, o)) return;
    if (rm_datelogic_calendar_is_leap_year((int64_t)year, &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_calendar_is_leap_year, 3);
        return;
    }
    xll_set_bool(o, (int)res);
}

static const char *const N_calendar_days_in_year[] = {"year", "out", "detail"};
static void f_calendar_days_in_year(const xv *a, int n, xv *o) {
    double year = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int64_t res = 0;
    if (xll_arg_num(a, n, 0, "year", &year, o)) return;
    if (rm_datelogic_calendar_days_in_year((int64_t)year, &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_calendar_days_in_year, 3);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_calendar_days_in_month[] = {"year", "month", "out", "detail"};
static void f_calendar_days_in_month(const xv *a, int n, xv *o) {
    double year = 0;
    double month = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int64_t res = 0;
    if (xll_arg_num(a, n, 0, "year", &year, o)) return;
    if (xll_arg_num(a, n, 1, "month", &month, o)) return;
    if (rm_datelogic_calendar_days_in_month((int64_t)year, (int64_t)month, &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_calendar_days_in_month, 4);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_calendar_expand_short_year[] = {"two_digits", "current_year", "out", "detail"};
static void f_calendar_expand_short_year(const xv *a, int n, xv *o) {
    double two_digits = 0;
    double current_year = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int64_t res = 0;
    if (xll_arg_num(a, n, 0, "two_digits", &two_digits, o)) return;
    if (xll_arg_num(a, n, 1, "current_year", &current_year, o)) return;
    if (rm_datelogic_calendar_expand_short_year((int64_t)two_digits, (int64_t)current_year, &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_calendar_expand_short_year, 4);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_calendar_day_number[] = {"year", "month", "day", "out", "detail"};
static void f_calendar_day_number(const xv *a, int n, xv *o) {
    double year = 0;
    double month = 0;
    double day = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int64_t res = 0;
    if (xll_arg_num(a, n, 0, "year", &year, o)) return;
    if (xll_arg_num(a, n, 1, "month", &month, o)) return;
    if (xll_arg_num(a, n, 2, "day", &day, o)) return;
    if (rm_datelogic_calendar_day_number((int64_t)year, (int64_t)month, (int64_t)day, &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_calendar_day_number, 5);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_calendar_date_of_day_number[] = {"number", "out", "detail"};
static void f_calendar_date_of_day_number(const xv *a, int n, xv *o) {
    double number = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    rm_datelogic_datetime dt_out;
    if (xll_arg_num(a, n, 0, "number", &number, o)) return;
    if (rm_datelogic_calendar_date_of_day_number((int64_t)number, &dt_out, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_calendar_date_of_day_number, 3);
        return;
    }
    xll_set_date(o, &dt_out);
}

static const char *const N_calendar_weekday[] = {"year", "month", "day", "out", "detail"};
static void f_calendar_weekday(const xv *a, int n, xv *o) {
    double year = 0;
    double month = 0;
    double day = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int64_t res = 0;
    if (xll_arg_num(a, n, 0, "year", &year, o)) return;
    if (xll_arg_num(a, n, 1, "month", &month, o)) return;
    if (xll_arg_num(a, n, 2, "day", &day, o)) return;
    if (rm_datelogic_calendar_weekday((int64_t)year, (int64_t)month, (int64_t)day, &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_calendar_weekday, 5);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_calendar_epoch_seconds[] = {"value", "out", "detail"};
static void f_calendar_epoch_seconds(const xv *a, int n, xv *o) {
    rm_datelogic_datetime value;
    rm_datelogic_detail detail = {0, -1, 0};
    int64_t res = 0;
    if (xll_arg_date(a, n, 0, "value", &value, 0, o)) return;
    if (rm_datelogic_calendar_epoch_seconds(&value, &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_calendar_epoch_seconds, 3);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_calendar_civil_from_epoch[] = {"seconds", "out", "detail"};
static void f_calendar_civil_from_epoch(const xv *a, int n, xv *o) {
    double seconds = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    rm_datelogic_datetime dt_out;
    if (xll_arg_num(a, n, 0, "seconds", &seconds, o)) return;
    if (rm_datelogic_calendar_civil_from_epoch((int64_t)seconds, &dt_out, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_calendar_civil_from_epoch, 3);
        return;
    }
    xll_set_date(o, &dt_out);
}

static const char *const N_calendar_is_valid_date_time[] = {"value", "out", "detail"};
static void f_calendar_is_valid_date_time(const xv *a, int n, xv *o) {
    rm_datelogic_datetime value;
    rm_datelogic_detail detail = {0, -1, 0};
    int32_t res = 0;
    if (xll_arg_date(a, n, 0, "value", &value, 0, o)) return;
    if (rm_datelogic_calendar_is_valid_date_time(&value, &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_calendar_is_valid_date_time, 3);
        return;
    }
    xll_set_bool(o, (int)res);
}

static const char *const N_calendar_is_valid_clock[] = {"hour", "minute", "second", "out", "detail"};
static void f_calendar_is_valid_clock(const xv *a, int n, xv *o) {
    double hour = 0;
    double minute = 0;
    double second = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int32_t res = 0;
    if (xll_arg_num(a, n, 0, "hour", &hour, o)) return;
    if (xll_arg_num(a, n, 1, "minute", &minute, o)) return;
    if (xll_arg_num(a, n, 2, "second", &second, o)) return;
    if (rm_datelogic_calendar_is_valid_clock((int64_t)hour, (int64_t)minute, (int64_t)second, &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_calendar_is_valid_clock, 5);
        return;
    }
    xll_set_bool(o, (int)res);
}

static const char *const N_calendar_day_of_year[] = {"year", "month", "day", "out", "detail"};
static void f_calendar_day_of_year(const xv *a, int n, xv *o) {
    double year = 0;
    double month = 0;
    double day = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int64_t res = 0;
    if (xll_arg_num(a, n, 0, "year", &year, o)) return;
    if (xll_arg_num(a, n, 1, "month", &month, o)) return;
    if (xll_arg_num(a, n, 2, "day", &day, o)) return;
    if (rm_datelogic_calendar_day_of_year((int64_t)year, (int64_t)month, (int64_t)day, &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_calendar_day_of_year, 5);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_error_error_from_code[] = {"code", "code_length", "out", "detail"};
static void f_error_error_from_code(const xv *a, int n, xv *o) {
    const char * code = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int32_t res = 0;
    if (xll_arg_text(a, n, 0, "code", &code, o)) return;
    if (rm_datelogic_error_error_from_code((const uint8_t *)code, strlen(code), &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_error_error_from_code, 4);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_interval_calc_from_name[] = {"name", "name_length", "out", "detail"};
static void f_interval_calc_from_name(const xv *a, int n, xv *o) {
    const char * name = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int32_t res = 0;
    if (xll_arg_text(a, n, 0, "name", &name, o)) return;
    if (rm_datelogic_interval_calc_from_name((const uint8_t *)name, strlen(name), &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_interval_calc_from_name, 4);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_interval_mode_name[] = {"mode", "buffer", "capacity", "needed", "detail"};
static void f_interval_mode_name(const xv *a, int n, xv *o) {
    double mode = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    uint8_t buf[4096];
    size_t needed = 0;
    if (xll_arg_num(a, n, 0, "mode", &mode, o)) return;
    if (rm_datelogic_interval_mode_name((int32_t)mode, buf, sizeof buf, &needed, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_interval_mode_name, 5);
        return;
    }
    xll_set_text(o, (const char *)buf, needed);
}

static const char *const N_interval_kind_name[] = {"kind", "buffer", "capacity", "needed", "detail"};
static void f_interval_kind_name(const xv *a, int n, xv *o) {
    double kind = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    uint8_t buf[4096];
    size_t needed = 0;
    if (xll_arg_num(a, n, 0, "kind", &kind, o)) return;
    if (rm_datelogic_interval_kind_name((int32_t)kind, buf, sizeof buf, &needed, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_interval_kind_name, 5);
        return;
    }
    xll_set_text(o, (const char *)buf, needed);
}

static const char *const N_interval_kind_from_name[] = {"name", "name_length", "out", "detail"};
static void f_interval_kind_from_name(const xv *a, int n, xv *o) {
    const char * name = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int32_t res = 0;
    if (xll_arg_text(a, n, 0, "name", &name, o)) return;
    if (rm_datelogic_interval_kind_from_name((const uint8_t *)name, strlen(name), &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_interval_kind_from_name, 4);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_language_wordtable_to_english[] = {"language", "language_length", "text", "text_length", "names", "buffer", "capacity", "needed", "detail"};
static void f_language_wordtable_to_english(const xv *a, int n, xv *o) {
    const char * language = 0;
    const char * text = 0;
    double names = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    uint8_t buf[4096];
    size_t needed = 0;
    if (xll_arg_text(a, n, 0, "language", &language, o)) return;
    if (xll_arg_text(a, n, 1, "text", &text, o)) return;
    if (xll_arg_num(a, n, 2, "names", &names, o)) return;
    if (rm_datelogic_language_wordtable_to_english((const uint8_t *)language, strlen(language), (const uint8_t *)text, strlen(text), (int32_t)names, buf, sizeof buf, &needed, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_language_wordtable_to_english, 9);
        return;
    }
    xll_set_text(o, (const char *)buf, needed);
}

static const char *const N_language_wordtable_ordinal[] = {"language", "language_length", "number", "buffer", "capacity", "needed", "detail"};
static void f_language_wordtable_ordinal(const xv *a, int n, xv *o) {
    const char * language = 0;
    double number = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    uint8_t buf[4096];
    size_t needed = 0;
    if (xll_arg_text(a, n, 0, "language", &language, o)) return;
    if (xll_arg_num(a, n, 1, "number", &number, o)) return;
    if (rm_datelogic_language_wordtable_ordinal((const uint8_t *)language, strlen(language), (int64_t)number, buf, sizeof buf, &needed, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_language_wordtable_ordinal, 7);
        return;
    }
    xll_set_text(o, (const char *)buf, needed);
}

static const char *const N_language_wordtable_month_of[] = {"language", "language_length", "word", "word_length", "out", "detail"};
static void f_language_wordtable_month_of(const xv *a, int n, xv *o) {
    const char * language = 0;
    const char * word = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int64_t res = 0;
    if (xll_arg_text(a, n, 0, "language", &language, o)) return;
    if (xll_arg_text(a, n, 1, "word", &word, o)) return;
    if (rm_datelogic_language_wordtable_month_of((const uint8_t *)language, strlen(language), (const uint8_t *)word, strlen(word), &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_language_wordtable_month_of, 6);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_language_wordtable_weekday_of[] = {"language", "language_length", "word", "word_length", "out", "detail"};
static void f_language_wordtable_weekday_of(const xv *a, int n, xv *o) {
    const char * language = 0;
    const char * word = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int64_t res = 0;
    if (xll_arg_text(a, n, 0, "language", &language, o)) return;
    if (xll_arg_text(a, n, 1, "word", &word, o)) return;
    if (rm_datelogic_language_wordtable_weekday_of((const uint8_t *)language, strlen(language), (const uint8_t *)word, strlen(word), &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_language_wordtable_weekday_of, 6);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_navigation_utc_seconds[] = {"zone", "zone_length", "local", "out", "detail"};
static void f_navigation_utc_seconds(const xv *a, int n, xv *o) {
    const char * zone = 0;
    rm_datelogic_datetime local;
    rm_datelogic_detail detail = {0, -1, 0};
    int64_t res = 0;
    if (xll_arg_text(a, n, 0, "zone", &zone, o)) return;
    if (xll_arg_date(a, n, 1, "local", &local, 0, o)) return;
    if (rm_datelogic_navigation_utc_seconds((const uint8_t *)zone, strlen(zone), &local, &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_navigation_utc_seconds, 5);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_parse_short_year[] = {"two_digits", "rule_kind", "rule_n", "current_year", "out", "detail"};
static void f_parse_short_year(const xv *a, int n, xv *o) {
    double two_digits = 0;
    double rule_kind = 0;
    double rule_n = 0;
    double current_year = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int64_t res = 0;
    if (xll_arg_num(a, n, 0, "two_digits", &two_digits, o)) return;
    if (xll_arg_num(a, n, 1, "rule_kind", &rule_kind, o)) return;
    if (xll_arg_num(a, n, 2, "rule_n", &rule_n, o)) return;
    if (xll_arg_num(a, n, 3, "current_year", &current_year, o)) return;
    if (rm_datelogic_parse_short_year((int64_t)two_digits, (int32_t)rule_kind, (int32_t)rule_n, (int64_t)current_year, &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_parse_short_year, 6);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_parse_parse_iso_date[] = {"text", "text_length", "today", "rule_kind", "rule_n", "out", "detail"};
static void f_parse_parse_iso_date(const xv *a, int n, xv *o) {
    const char * text = 0;
    rm_datelogic_datetime today;
    double rule_kind = 0;
    double rule_n = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    rm_datelogic_datetime dt_out;
    if (xll_arg_text(a, n, 0, "text", &text, o)) return;
    if (xll_arg_date(a, n, 1, "today", &today, 1, o)) return;
    if (xll_arg_num(a, n, 2, "rule_kind", &rule_kind, o)) return;
    if (xll_arg_num(a, n, 3, "rule_n", &rule_n, o)) return;
    if (rm_datelogic_parse_parse_iso_date((const uint8_t *)text, strlen(text), &today, (int32_t)rule_kind, (int32_t)rule_n, &dt_out, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_parse_parse_iso_date, 7);
        return;
    }
    xll_set_date(o, &dt_out);
}

static const char *const N_parse_text_read_time_text[] = {"text", "text_length", "out", "detail"};
static void f_parse_text_read_time_text(const xv *a, int n, xv *o) {
    const char * text = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int64_t res = 0;
    if (xll_arg_text(a, n, 0, "text", &text, o)) return;
    if (rm_datelogic_parse_text_read_time_text((const uint8_t *)text, strlen(text), &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_parse_text_read_time_text, 4);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_recurrence_shown[] = {"value", "buffer", "capacity", "needed", "detail"};
static void f_recurrence_shown(const xv *a, int n, xv *o) {
    rm_datelogic_datetime value;
    rm_datelogic_detail detail = {0, -1, 0};
    uint8_t buf[4096];
    size_t needed = 0;
    if (xll_arg_date(a, n, 0, "value", &value, 0, o)) return;
    if (rm_datelogic_recurrence_shown(&value, buf, sizeof buf, &needed, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_recurrence_shown, 5);
        return;
    }
    xll_set_text(o, (const char *)buf, needed);
}

static const char *const N_recurrence_frequency_parse[] = {"text", "text_length", "detail"};
static void f_recurrence_frequency_parse(const xv *a, int n, xv *o) {
    const char * text = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    if (xll_arg_text(a, n, 0, "text", &text, o)) return;
    if (rm_datelogic_recurrence_frequency_parse((const uint8_t *)text, strlen(text), &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_recurrence_frequency_parse, 3);
        return;
    }
    xll_set_bool(o, 1);
}

static const char *const N_recurrence_frequency_text[] = {"text", "text_length", "buffer", "capacity", "needed", "detail"};
static void f_recurrence_frequency_text(const xv *a, int n, xv *o) {
    const char * text = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    uint8_t buf[4096];
    size_t needed = 0;
    if (xll_arg_text(a, n, 0, "text", &text, o)) return;
    if (rm_datelogic_recurrence_frequency_text((const uint8_t *)text, strlen(text), buf, sizeof buf, &needed, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_recurrence_frequency_text, 6);
        return;
    }
    xll_set_text(o, (const char *)buf, needed);
}

static const char *const N_recurrence_frequency_is_fixed_date[] = {"text", "text_length", "out", "detail"};
static void f_recurrence_frequency_is_fixed_date(const xv *a, int n, xv *o) {
    const char * text = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int32_t res = 0;
    if (xll_arg_text(a, n, 0, "text", &text, o)) return;
    if (rm_datelogic_recurrence_frequency_is_fixed_date((const uint8_t *)text, strlen(text), &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_recurrence_frequency_is_fixed_date, 4);
        return;
    }
    xll_set_bool(o, (int)res);
}

static const char *const N_supplied_date_text_flags[] = {"text", "text_length", "out", "detail"};
static void f_supplied_date_text_flags(const xv *a, int n, xv *o) {
    const char * text = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int32_t res = 0;
    if (xll_arg_text(a, n, 0, "text", &text, o)) return;
    if (rm_datelogic_supplied_date_text_flags((const uint8_t *)text, strlen(text), &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_supplied_date_text_flags, 4);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_supplied_time_text_flags[] = {"text", "text_length", "out", "detail"};
static void f_supplied_time_text_flags(const xv *a, int n, xv *o) {
    const char * text = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int32_t res = 0;
    if (xll_arg_text(a, n, 0, "text", &text, o)) return;
    if (rm_datelogic_supplied_time_text_flags((const uint8_t *)text, strlen(text), &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_supplied_time_text_flags, 4);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_instant_parse_shown_utc[] = {"text", "text_length", "out", "detail"};
static void f_instant_parse_shown_utc(const xv *a, int n, xv *o) {
    const char * text = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    rm_datelogic_datetime dt_out;
    if (xll_arg_text(a, n, 0, "text", &text, o)) return;
    if (rm_datelogic_instant_parse_shown_utc((const uint8_t *)text, strlen(text), &dt_out, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_instant_parse_shown_utc, 4);
        return;
    }
    xll_set_date(o, &dt_out);
}

static const char *const N_week_weekrules_week_year_start_number[] = {"first_weekday", "rule_kind", "rule_n", "year", "out", "detail"};
static void f_week_weekrules_week_year_start_number(const xv *a, int n, xv *o) {
    double first_weekday = 0;
    double rule_kind = 0;
    double rule_n = 0;
    double year = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int64_t res = 0;
    if (xll_arg_num(a, n, 0, "first_weekday", &first_weekday, o)) return;
    if (xll_arg_num(a, n, 1, "rule_kind", &rule_kind, o)) return;
    if (xll_arg_num(a, n, 2, "rule_n", &rule_n, o)) return;
    if (xll_arg_num(a, n, 3, "year", &year, o)) return;
    if (rm_datelogic_week_weekrules_week_year_start_number((int32_t)first_weekday, (int32_t)rule_kind, (int32_t)rule_n, (int64_t)year, &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_week_weekrules_week_year_start_number, 6);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_week_weekrules_week_year_start[] = {"first_weekday", "rule_kind", "rule_n", "year", "out", "detail"};
static void f_week_weekrules_week_year_start(const xv *a, int n, xv *o) {
    double first_weekday = 0;
    double rule_kind = 0;
    double rule_n = 0;
    double year = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    rm_datelogic_datetime dt_out;
    if (xll_arg_num(a, n, 0, "first_weekday", &first_weekday, o)) return;
    if (xll_arg_num(a, n, 1, "rule_kind", &rule_kind, o)) return;
    if (xll_arg_num(a, n, 2, "rule_n", &rule_n, o)) return;
    if (xll_arg_num(a, n, 3, "year", &year, o)) return;
    if (rm_datelogic_week_weekrules_week_year_start((int32_t)first_weekday, (int32_t)rule_kind, (int32_t)rule_n, (int64_t)year, &dt_out, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_week_weekrules_week_year_start, 6);
        return;
    }
    xll_set_date(o, &dt_out);
}

static const char *const N_week_weeks_in_year[] = {"first_weekday", "rule_kind", "rule_n", "year", "out", "detail"};
static void f_week_weeks_in_year(const xv *a, int n, xv *o) {
    double first_weekday = 0;
    double rule_kind = 0;
    double rule_n = 0;
    double year = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int64_t res = 0;
    if (xll_arg_num(a, n, 0, "first_weekday", &first_weekday, o)) return;
    if (xll_arg_num(a, n, 1, "rule_kind", &rule_kind, o)) return;
    if (xll_arg_num(a, n, 2, "rule_n", &rule_n, o)) return;
    if (xll_arg_num(a, n, 3, "year", &year, o)) return;
    if (rm_datelogic_week_weeks_in_year((int32_t)first_weekday, (int32_t)rule_kind, (int32_t)rule_n, (int64_t)year, &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_week_weeks_in_year, 6);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_week_weekrules_week_in_calendar_year[] = {"first_weekday", "rule_kind", "rule_n", "year", "month", "day", "out", "detail"};
static void f_week_weekrules_week_in_calendar_year(const xv *a, int n, xv *o) {
    double first_weekday = 0;
    double rule_kind = 0;
    double rule_n = 0;
    double year = 0;
    double month = 0;
    double day = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int64_t res = 0;
    if (xll_arg_num(a, n, 0, "first_weekday", &first_weekday, o)) return;
    if (xll_arg_num(a, n, 1, "rule_kind", &rule_kind, o)) return;
    if (xll_arg_num(a, n, 2, "rule_n", &rule_n, o)) return;
    if (xll_arg_num(a, n, 3, "year", &year, o)) return;
    if (xll_arg_num(a, n, 4, "month", &month, o)) return;
    if (xll_arg_num(a, n, 5, "day", &day, o)) return;
    if (rm_datelogic_week_weekrules_week_in_calendar_year((int32_t)first_weekday, (int32_t)rule_kind, (int32_t)rule_n, (int64_t)year, (int64_t)month, (int64_t)day, &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_week_weekrules_week_in_calendar_year, 8);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_week_week_start[] = {"first_weekday", "rule_kind", "rule_n", "week_year", "week", "out", "detail"};
static void f_week_week_start(const xv *a, int n, xv *o) {
    double first_weekday = 0;
    double rule_kind = 0;
    double rule_n = 0;
    double week_year = 0;
    double week = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    rm_datelogic_datetime dt_out;
    if (xll_arg_num(a, n, 0, "first_weekday", &first_weekday, o)) return;
    if (xll_arg_num(a, n, 1, "rule_kind", &rule_kind, o)) return;
    if (xll_arg_num(a, n, 2, "rule_n", &rule_n, o)) return;
    if (xll_arg_num(a, n, 3, "week_year", &week_year, o)) return;
    if (xll_arg_num(a, n, 4, "week", &week, o)) return;
    if (rm_datelogic_week_week_start((int32_t)first_weekday, (int32_t)rule_kind, (int32_t)rule_n, (int64_t)week_year, (int64_t)week, &dt_out, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_week_week_start, 7);
        return;
    }
    xll_set_date(o, &dt_out);
}

static const char *const N_zone_events_seconds_of[] = {"value", "out", "detail"};
static void f_zone_events_seconds_of(const xv *a, int n, xv *o) {
    rm_datelogic_datetime value;
    rm_datelogic_detail detail = {0, -1, 0};
    int64_t res = 0;
    if (xll_arg_date(a, n, 0, "value", &value, 0, o)) return;
    if (rm_datelogic_zone_events_seconds_of(&value, &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_zone_events_seconds_of, 3);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_zone_events_fields_from[] = {"seconds", "out", "detail"};
static void f_zone_events_fields_from(const xv *a, int n, xv *o) {
    double seconds = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    rm_datelogic_datetime dt_out;
    if (xll_arg_num(a, n, 0, "seconds", &seconds, o)) return;
    if (rm_datelogic_zone_events_fields_from((int64_t)seconds, &dt_out, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_zone_events_fields_from, 3);
        return;
    }
    xll_set_date(o, &dt_out);
}

static const char *const N_edge_calendar_civil_fields[] = {"text", "text_length", "out", "detail"};
static void f_edge_calendar_civil_fields(const xv *a, int n, xv *o) {
    const char * text = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    rm_datelogic_datetime dt_out;
    if (xll_arg_text(a, n, 0, "text", &text, o)) return;
    if (rm_datelogic_edge_calendar_civil_fields((const uint8_t *)text, strlen(text), &dt_out, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_edge_calendar_civil_fields, 4);
        return;
    }
    xll_set_date(o, &dt_out);
}

static const char *const N_edge_calendar_weekday_name[] = {"number", "buffer", "capacity", "needed", "detail"};
static void f_edge_calendar_weekday_name(const xv *a, int n, xv *o) {
    double number = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    uint8_t buf[4096];
    size_t needed = 0;
    if (xll_arg_num(a, n, 0, "number", &number, o)) return;
    if (rm_datelogic_edge_calendar_weekday_name((int64_t)number, buf, sizeof buf, &needed, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_edge_calendar_weekday_name, 5);
        return;
    }
    xll_set_text(o, (const char *)buf, needed);
}

static const char *const N_edge_calendar_weekday_number[] = {"name", "name_length", "out", "detail"};
static void f_edge_calendar_weekday_number(const xv *a, int n, xv *o) {
    const char * name = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    int64_t res = 0;
    if (xll_arg_text(a, n, 0, "name", &name, o)) return;
    if (rm_datelogic_edge_calendar_weekday_number((const uint8_t *)name, strlen(name), &res, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_edge_calendar_weekday_number, 4);
        return;
    }
    xll_set_num(o, (double)res);
}

static const char *const N_edge_calendar_shown[] = {"value", "with_clock", "buffer", "capacity", "needed", "detail"};
static void f_edge_calendar_shown(const xv *a, int n, xv *o) {
    rm_datelogic_datetime value;
    double with_clock = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    uint8_t buf[4096];
    size_t needed = 0;
    if (xll_arg_date(a, n, 0, "value", &value, 0, o)) return;
    if (xll_arg_num(a, n, 1, "with_clock", &with_clock, o)) return;
    if (rm_datelogic_edge_calendar_shown(&value, (int32_t)with_clock, buf, sizeof buf, &needed, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_edge_calendar_shown, 6);
        return;
    }
    xll_set_text(o, (const char *)buf, needed);
}

static const char *const N_edge_calendar_week_text[] = {"first_weekday", "rule_kind", "rule_n", "value", "buffer", "capacity", "needed", "detail"};
static void f_edge_calendar_week_text(const xv *a, int n, xv *o) {
    double first_weekday = 0;
    double rule_kind = 0;
    double rule_n = 0;
    rm_datelogic_datetime value;
    rm_datelogic_detail detail = {0, -1, 0};
    uint8_t buf[4096];
    size_t needed = 0;
    if (xll_arg_num(a, n, 0, "first_weekday", &first_weekday, o)) return;
    if (xll_arg_num(a, n, 1, "rule_kind", &rule_kind, o)) return;
    if (xll_arg_num(a, n, 2, "rule_n", &rule_n, o)) return;
    if (xll_arg_date(a, n, 3, "value", &value, 0, o)) return;
    if (rm_datelogic_edge_calendar_week_text((int32_t)first_weekday, (int32_t)rule_kind, (int32_t)rule_n, &value, buf, sizeof buf, &needed, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_edge_calendar_week_text, 8);
        return;
    }
    xll_set_text(o, (const char *)buf, needed);
}

static const char *const N_edge_calendar_week_start_fields[] = {"first_weekday", "rule_kind", "rule_n", "year", "week", "out", "detail"};
static void f_edge_calendar_week_start_fields(const xv *a, int n, xv *o) {
    double first_weekday = 0;
    double rule_kind = 0;
    double rule_n = 0;
    double year = 0;
    double week = 0;
    rm_datelogic_detail detail = {0, -1, 0};
    rm_datelogic_datetime dt_out;
    if (xll_arg_num(a, n, 0, "first_weekday", &first_weekday, o)) return;
    if (xll_arg_num(a, n, 1, "rule_kind", &rule_kind, o)) return;
    if (xll_arg_num(a, n, 2, "rule_n", &rule_n, o)) return;
    if (xll_arg_num(a, n, 3, "year", &year, o)) return;
    if (xll_arg_num(a, n, 4, "week", &week, o)) return;
    if (rm_datelogic_edge_calendar_week_start_fields((int32_t)first_weekday, (int32_t)rule_kind, (int32_t)rule_n, (int64_t)year, (int64_t)week, &dt_out, &detail) != RM_DATELOGIC_OK) {
        xll_fail(o, &detail, N_edge_calendar_week_start_fields, 7);
        return;
    }
    xll_set_date(o, &dt_out);
}

void xll_last_error_run(const xv *a, int n, xv *o);
const xll_udf xll_table[] = {
    {"arithmetic_calcmode_from_name", f_arithmetic_calcmode_from_name},
    {"arithmetic_civil", f_arithmetic_civil},
    {"calendar_is_leap_year", f_calendar_is_leap_year},
    {"calendar_days_in_year", f_calendar_days_in_year},
    {"calendar_days_in_month", f_calendar_days_in_month},
    {"calendar_expand_short_year", f_calendar_expand_short_year},
    {"calendar_day_number", f_calendar_day_number},
    {"calendar_date_of_day_number", f_calendar_date_of_day_number},
    {"calendar_weekday", f_calendar_weekday},
    {"calendar_epoch_seconds", f_calendar_epoch_seconds},
    {"calendar_civil_from_epoch", f_calendar_civil_from_epoch},
    {"calendar_is_valid_date_time", f_calendar_is_valid_date_time},
    {"calendar_is_valid_clock", f_calendar_is_valid_clock},
    {"calendar_day_of_year", f_calendar_day_of_year},
    {"error_error_from_code", f_error_error_from_code},
    {"interval_calc_from_name", f_interval_calc_from_name},
    {"interval_mode_name", f_interval_mode_name},
    {"interval_kind_name", f_interval_kind_name},
    {"interval_kind_from_name", f_interval_kind_from_name},
    {"language_wordtable_to_english", f_language_wordtable_to_english},
    {"language_wordtable_ordinal", f_language_wordtable_ordinal},
    {"language_wordtable_month_of", f_language_wordtable_month_of},
    {"language_wordtable_weekday_of", f_language_wordtable_weekday_of},
    {"navigation_utc_seconds", f_navigation_utc_seconds},
    {"parse_short_year", f_parse_short_year},
    {"parse_parse_iso_date", f_parse_parse_iso_date},
    {"parse_text_read_time_text", f_parse_text_read_time_text},
    {"recurrence_shown", f_recurrence_shown},
    {"recurrence_frequency_parse", f_recurrence_frequency_parse},
    {"recurrence_frequency_text", f_recurrence_frequency_text},
    {"recurrence_frequency_is_fixed_date", f_recurrence_frequency_is_fixed_date},
    {"supplied_date_text_flags", f_supplied_date_text_flags},
    {"supplied_time_text_flags", f_supplied_time_text_flags},
    {"instant_parse_shown_utc", f_instant_parse_shown_utc},
    {"week_weekrules_week_year_start_number", f_week_weekrules_week_year_start_number},
    {"week_weekrules_week_year_start", f_week_weekrules_week_year_start},
    {"week_weeks_in_year", f_week_weeks_in_year},
    {"week_weekrules_week_in_calendar_year", f_week_weekrules_week_in_calendar_year},
    {"week_week_start", f_week_week_start},
    {"zone_events_seconds_of", f_zone_events_seconds_of},
    {"zone_events_fields_from", f_zone_events_fields_from},
    {"edge_calendar_civil_fields", f_edge_calendar_civil_fields},
    {"edge_calendar_weekday_name", f_edge_calendar_weekday_name},
    {"edge_calendar_weekday_number", f_edge_calendar_weekday_number},
    {"edge_calendar_shown", f_edge_calendar_shown},
    {"edge_calendar_week_text", f_edge_calendar_week_text},
    {"edge_calendar_week_start_fields", f_edge_calendar_week_start_fields},
    {"last_error", xll_last_error_run},
};
const int xll_table_length = 48;

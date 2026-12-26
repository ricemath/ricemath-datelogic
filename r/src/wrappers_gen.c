/* Written by tools/gen_r.py; do not edit. The wrappers of the C functions for R. */
#include <R_ext/Rdynload.h>
#include "rm.h"

static void fin_settings(SEXP p) {
    void *h = R_ExternalPtrAddr(p);
    rm_datelogic_detail d = {0, -1, 0};
    if (h != NULL) { (void)rm_datelogic_settings_context_free(h, &d); R_ClearExternalPtr(p); }
}

static void fin_recurrence(SEXP p) {
    void *h = R_ExternalPtrAddr(p);
    rm_datelogic_detail d = {0, -1, 0};
    if (h != NULL) { (void)rm_datelogic_recurrence_recurrence_free(h, &d); R_ClearExternalPtr(p); }
}

static void fin_datevalue(SEXP p) {
    void *h = R_ExternalPtrAddr(p);
    rm_datelogic_detail d = {0, -1, 0};
    if (h != NULL) { (void)rm_datelogic_date_set_datevalue_free(h, &d); R_ClearExternalPtr(p); }
}

static void fin_business_calendar(SEXP p) {
    void *h = R_ExternalPtrAddr(p);
    rm_datelogic_detail d = {0, -1, 0};
    if (h != NULL) { (void)rm_datelogic_business_calendar_free(h, &d); R_ClearExternalPtr(p); }
}

static const char *const N_calendar_is_leap_year[] = {"year", "out", "detail"};
static SEXP w_calendar_is_leap_year(SEXP a0) {
    rm_ctx cx = {"calendar_is_leap_year", N_calendar_is_leap_year, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int64_t v0;
    if (rm_num(&cx, a0, 0, 64, &v0i)) return cx.err;
    v0 = (int64_t)v0i;
    int32_t o1;
    int32_t st = rm_datelogic_calendar_is_leap_year(v0, &o1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return ScalarLogical(o1 != 0);
}

static const char *const N_calendar_days_in_year[] = {"year", "out", "detail"};
static SEXP w_calendar_days_in_year(SEXP a0) {
    rm_ctx cx = {"calendar_days_in_year", N_calendar_days_in_year, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int64_t v0;
    if (rm_num(&cx, a0, 0, 64, &v0i)) return cx.err;
    v0 = (int64_t)v0i;
    int64_t o1;
    int32_t st = rm_datelogic_calendar_days_in_year(v0, &o1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o1);
}

static const char *const N_calendar_days_in_month[] = {"year", "month", "out", "detail"};
static SEXP w_calendar_days_in_month(SEXP a0, SEXP a1) {
    rm_ctx cx = {"calendar_days_in_month", N_calendar_days_in_month, 4, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int64_t v0;
    if (rm_num(&cx, a0, 0, 64, &v0i)) return cx.err;
    v0 = (int64_t)v0i;
    int64_t v1i; int64_t v1;
    if (rm_num(&cx, a1, 1, 64, &v1i)) return cx.err;
    v1 = (int64_t)v1i;
    int64_t o2;
    int32_t st = rm_datelogic_calendar_days_in_month(v0, v1, &o2, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o2);
}

static const char *const N_calendar_day_number[] = {"year", "month", "day", "out", "detail"};
static SEXP w_calendar_day_number(SEXP a0, SEXP a1, SEXP a2) {
    rm_ctx cx = {"calendar_day_number", N_calendar_day_number, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int64_t v0;
    if (rm_num(&cx, a0, 0, 64, &v0i)) return cx.err;
    v0 = (int64_t)v0i;
    int64_t v1i; int64_t v1;
    if (rm_num(&cx, a1, 1, 64, &v1i)) return cx.err;
    v1 = (int64_t)v1i;
    int64_t v2i; int64_t v2;
    if (rm_num(&cx, a2, 2, 64, &v2i)) return cx.err;
    v2 = (int64_t)v2i;
    int64_t o3;
    int32_t st = rm_datelogic_calendar_day_number(v0, v1, v2, &o3, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o3);
}

static const char *const N_calendar_date_of_day_number[] = {"number", "out", "detail"};
static SEXP w_calendar_date_of_day_number(SEXP a0) {
    rm_ctx cx = {"calendar_date_of_day_number", N_calendar_date_of_day_number, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int64_t v0;
    if (rm_num(&cx, a0, 0, 64, &v0i)) return cx.err;
    v0 = (int64_t)v0i;
    rm_datelogic_datetime o1;
    int32_t st = rm_datelogic_calendar_date_of_day_number(v0, &o1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o1);
}

static const char *const N_calendar_days_in_all_months[] = {"year", "out", "detail"};
static SEXP w_calendar_days_in_all_months(SEXP a0) {
    rm_ctx cx = {"calendar_days_in_all_months", N_calendar_days_in_all_months, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int64_t v0;
    if (rm_num(&cx, a0, 0, 64, &v0i)) return cx.err;
    v0 = (int64_t)v0i;
    uint32_t o1[12];
    int32_t st = rm_datelogic_calendar_days_in_all_months(v0, o1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_uints(o1, 12);
}

static const char *const N_calendar_expand_short_year[] = {"two_digits", "current_year", "out", "detail"};
static SEXP w_calendar_expand_short_year(SEXP a0, SEXP a1) {
    rm_ctx cx = {"calendar_expand_short_year", N_calendar_expand_short_year, 4, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int64_t v0;
    if (rm_num(&cx, a0, 0, 64, &v0i)) return cx.err;
    v0 = (int64_t)v0i;
    int64_t v1i; int64_t v1;
    if (rm_num(&cx, a1, 1, 64, &v1i)) return cx.err;
    v1 = (int64_t)v1i;
    int64_t o2;
    int32_t st = rm_datelogic_calendar_expand_short_year(v0, v1, &o2, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o2);
}

static const char *const N_calendar_date_of_ordinal[] = {"year", "ordinal", "out_month", "out_day", "detail"};
static SEXP w_calendar_date_of_ordinal(SEXP a0, SEXP a1) {
    rm_ctx cx = {"calendar_date_of_ordinal", N_calendar_date_of_ordinal, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int64_t v0;
    if (rm_num(&cx, a0, 0, 64, &v0i)) return cx.err;
    v0 = (int64_t)v0i;
    int64_t v1i; int64_t v1;
    if (rm_num(&cx, a1, 1, 64, &v1i)) return cx.err;
    v1 = (int64_t)v1i;
    int64_t o2;
    int64_t o3;
    int32_t st = rm_datelogic_calendar_date_of_ordinal(v0, v1, &o2, &o3, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    SEXP res = PROTECT(allocVector(VECSXP, 2));
    SET_VECTOR_ELT(res, 0, rm_out_num((int64_t)o2));
    SET_VECTOR_ELT(res, 1, rm_out_num((int64_t)o3));
    UNPROTECT(1);
    return res;
}

static const char *const N_calendar_nth_weekday[] = {"year", "n", "weekday_number", "month", "out_found", "out", "detail"};
static SEXP w_calendar_nth_weekday(SEXP a0, SEXP a1, SEXP a2, SEXP a3) {
    rm_ctx cx = {"calendar_nth_weekday", N_calendar_nth_weekday, 7, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int64_t v0;
    if (rm_num(&cx, a0, 0, 64, &v0i)) return cx.err;
    v0 = (int64_t)v0i;
    int64_t v1i; int64_t v1;
    if (rm_num(&cx, a1, 1, 64, &v1i)) return cx.err;
    v1 = (int64_t)v1i;
    int64_t v2i; int64_t v2;
    if (rm_num(&cx, a2, 2, 64, &v2i)) return cx.err;
    v2 = (int64_t)v2i;
    int64_t v3i; int64_t v3;
    if (rm_num(&cx, a3, 3, 64, &v3i)) return cx.err;
    v3 = (int64_t)v3i;
    int32_t o4;
    rm_datelogic_datetime o5;
    int32_t st = rm_datelogic_calendar_nth_weekday(v0, v1, v2, v3, &o4, &o5, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    SEXP res = PROTECT(allocVector(VECSXP, 2));
    SET_VECTOR_ELT(res, 0, ScalarLogical(o4 != 0));
    SET_VECTOR_ELT(res, 1, rm_out_dt(&o5));
    UNPROTECT(1);
    return res;
}

static const char *const N_calendar_weekday[] = {"year", "month", "day", "out", "detail"};
static SEXP w_calendar_weekday(SEXP a0, SEXP a1, SEXP a2) {
    rm_ctx cx = {"calendar_weekday", N_calendar_weekday, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int64_t v0;
    if (rm_num(&cx, a0, 0, 64, &v0i)) return cx.err;
    v0 = (int64_t)v0i;
    int64_t v1i; int64_t v1;
    if (rm_num(&cx, a1, 1, 64, &v1i)) return cx.err;
    v1 = (int64_t)v1i;
    int64_t v2i; int64_t v2;
    if (rm_num(&cx, a2, 2, 64, &v2i)) return cx.err;
    v2 = (int64_t)v2i;
    int64_t o3;
    int32_t st = rm_datelogic_calendar_weekday(v0, v1, v2, &o3, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o3);
}

static const char *const N_calendar_epoch_seconds[] = {"value", "out", "detail"};
static SEXP w_calendar_epoch_seconds(SEXP a0) {
    rm_ctx cx = {"calendar_epoch_seconds", N_calendar_epoch_seconds, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_datetime v0;
    if (rm_dt(&cx, a0, 0, &v0)) return cx.err;
    int64_t o1;
    int32_t st = rm_datelogic_calendar_epoch_seconds(&v0, &o1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o1);
}

static const char *const N_calendar_civil_from_epoch[] = {"seconds", "out", "detail"};
static SEXP w_calendar_civil_from_epoch(SEXP a0) {
    rm_ctx cx = {"calendar_civil_from_epoch", N_calendar_civil_from_epoch, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int64_t v0;
    if (rm_num(&cx, a0, 0, 64, &v0i)) return cx.err;
    v0 = (int64_t)v0i;
    rm_datelogic_datetime o1;
    int32_t st = rm_datelogic_calendar_civil_from_epoch(v0, &o1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o1);
}

static const char *const N_calendar_is_valid_date_time[] = {"value", "out", "detail"};
static SEXP w_calendar_is_valid_date_time(SEXP a0) {
    rm_ctx cx = {"calendar_is_valid_date_time", N_calendar_is_valid_date_time, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_datetime v0;
    if (rm_dt(&cx, a0, 0, &v0)) return cx.err;
    int32_t o1;
    int32_t st = rm_datelogic_calendar_is_valid_date_time(&v0, &o1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return ScalarLogical(o1 != 0);
}

static const char *const N_calendar_is_valid_clock[] = {"hour", "minute", "second", "out", "detail"};
static SEXP w_calendar_is_valid_clock(SEXP a0, SEXP a1, SEXP a2) {
    rm_ctx cx = {"calendar_is_valid_clock", N_calendar_is_valid_clock, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int64_t v0;
    if (rm_num(&cx, a0, 0, 64, &v0i)) return cx.err;
    v0 = (int64_t)v0i;
    int64_t v1i; int64_t v1;
    if (rm_num(&cx, a1, 1, 64, &v1i)) return cx.err;
    v1 = (int64_t)v1i;
    int64_t v2i; int64_t v2;
    if (rm_num(&cx, a2, 2, 64, &v2i)) return cx.err;
    v2 = (int64_t)v2i;
    int32_t o3;
    int32_t st = rm_datelogic_calendar_is_valid_clock(v0, v1, v2, &o3, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return ScalarLogical(o3 != 0);
}

static const char *const N_calendar_day_of_year[] = {"year", "month", "day", "out", "detail"};
static SEXP w_calendar_day_of_year(SEXP a0, SEXP a1, SEXP a2) {
    rm_ctx cx = {"calendar_day_of_year", N_calendar_day_of_year, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int64_t v0;
    if (rm_num(&cx, a0, 0, 64, &v0i)) return cx.err;
    v0 = (int64_t)v0i;
    int64_t v1i; int64_t v1;
    if (rm_num(&cx, a1, 1, 64, &v1i)) return cx.err;
    v1 = (int64_t)v1i;
    int64_t v2i; int64_t v2;
    if (rm_num(&cx, a2, 2, 64, &v2i)) return cx.err;
    v2 = (int64_t)v2i;
    int64_t o3;
    int32_t st = rm_datelogic_calendar_day_of_year(v0, v1, v2, &o3, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o3);
}

static const char *const N_compare_compare_fields[] = {"left", "left", "right", "right", "out", "detail"};
static SEXP w_compare_compare_fields(SEXP a0, SEXP a1) {
    rm_ctx cx = {"compare_compare_fields", N_compare_compare_fields, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const int64_t *v0; size_t v0n;
    if (rm_ints(&cx, a0, 0, &v0, &v0n)) return cx.err;
    const int64_t *v2; size_t v2n;
    if (rm_ints(&cx, a1, 2, &v2, &v2n)) return cx.err;
    int32_t o4;
    int32_t st = rm_datelogic_compare_compare_fields(v0, v0n, v2, v2n, &o4, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o4);
}

static const char *const N_week_weeks_in_year[] = {"first_weekday", "rule_kind", "rule_n", "year", "out", "detail"};
static SEXP w_week_weeks_in_year(SEXP a0, SEXP a1, SEXP a2, SEXP a3) {
    rm_ctx cx = {"week_weeks_in_year", N_week_weeks_in_year, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int32_t v0;
    if (rm_num(&cx, a0, 0, 32, &v0i)) return cx.err;
    v0 = (int32_t)v0i;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    int64_t v3i; int64_t v3;
    if (rm_num(&cx, a3, 3, 64, &v3i)) return cx.err;
    v3 = (int64_t)v3i;
    int64_t o4;
    int32_t st = rm_datelogic_week_weeks_in_year(v0, v1, v2, v3, &o4, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o4);
}

static const char *const N_week_week_pair[] = {"first_weekday", "rule_kind", "rule_n", "year", "month", "day", "out_week_year", "out_week", "detail"};
static SEXP w_week_week_pair(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4, SEXP a5) {
    rm_ctx cx = {"week_week_pair", N_week_week_pair, 9, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int32_t v0;
    if (rm_num(&cx, a0, 0, 32, &v0i)) return cx.err;
    v0 = (int32_t)v0i;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    int64_t v3i; int64_t v3;
    if (rm_num(&cx, a3, 3, 64, &v3i)) return cx.err;
    v3 = (int64_t)v3i;
    int64_t v4i; int64_t v4;
    if (rm_num(&cx, a4, 4, 64, &v4i)) return cx.err;
    v4 = (int64_t)v4i;
    int64_t v5i; int64_t v5;
    if (rm_num(&cx, a5, 5, 64, &v5i)) return cx.err;
    v5 = (int64_t)v5i;
    int64_t o6;
    int64_t o7;
    int32_t st = rm_datelogic_week_week_pair(v0, v1, v2, v3, v4, v5, &o6, &o7, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    SEXP res = PROTECT(allocVector(VECSXP, 2));
    SET_VECTOR_ELT(res, 0, rm_out_num((int64_t)o6));
    SET_VECTOR_ELT(res, 1, rm_out_num((int64_t)o7));
    UNPROTECT(1);
    return res;
}

static const char *const N_week_week_start[] = {"first_weekday", "rule_kind", "rule_n", "week_year", "week", "out", "detail"};
static SEXP w_week_week_start(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4) {
    rm_ctx cx = {"week_week_start", N_week_week_start, 7, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int32_t v0;
    if (rm_num(&cx, a0, 0, 32, &v0i)) return cx.err;
    v0 = (int32_t)v0i;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    int64_t v3i; int64_t v3;
    if (rm_num(&cx, a3, 3, 64, &v3i)) return cx.err;
    v3 = (int64_t)v3i;
    int64_t v4i; int64_t v4;
    if (rm_num(&cx, a4, 4, 64, &v4i)) return cx.err;
    v4 = (int64_t)v4i;
    rm_datelogic_datetime o5;
    int32_t st = rm_datelogic_week_week_start(v0, v1, v2, v3, v4, &o5, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o5);
}

static const char *const N_arithmetic_add_fields[] = {"value", "difference", "subtract", "out", "detail"};
static SEXP w_arithmetic_add_fields(SEXP a0, SEXP a1, SEXP a2) {
    rm_ctx cx = {"arithmetic_add_fields", N_arithmetic_add_fields, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_datetime v0;
    if (rm_dt(&cx, a0, 0, &v0)) return cx.err;
    rm_datelogic_difference v1;
    if (rm_diff(&cx, a1, 1, &v1)) return cx.err;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    rm_datelogic_datetime o3;
    int32_t st = rm_datelogic_arithmetic_add_fields(&v0, &v1, v2, &o3, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o3);
}

static const char *const N_instant_parse_shown_utc[] = {"text", "text", "out", "detail"};
static SEXP w_instant_parse_shown_utc(SEXP a0) {
    rm_ctx cx = {"instant_parse_shown_utc", N_instant_parse_shown_utc, 4, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    rm_datelogic_datetime o2;
    int32_t st = rm_datelogic_instant_parse_shown_utc(v0, v0n, &o2, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o2);
}

static const char *const N_instant_format_shown_utc[] = {"value", "buffer", "capacity", "needed", "detail"};
static SEXP w_instant_format_shown_utc(SEXP a0) {
    rm_ctx cx = {"instant_format_shown_utc", N_instant_format_shown_utc, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_datetime v0;
    if (rm_dt(&cx, a0, 0, &v0)) return cx.err;
    size_t cap = 256, needed = 0; uint8_t *o1 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_instant_format_shown_utc(&v0, o1, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o1 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_instant_format_shown_utc(&v0, o1, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o1, needed);
}

static const char *const N_settings_context_new[] = {"out", "detail"};
static SEXP w_settings_context_new(void) {
    rm_ctx cx = {"settings_context_new", N_settings_context_new, 2, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *o0;
    int32_t st = rm_datelogic_settings_context_new((rm_datelogic_settings **)&o0, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_handle(o0, "settings", fin_settings);
}

static const char *const N_settings_context_free[] = {"handle", "detail"};
static SEXP w_settings_context_free(SEXP a0) {
    rm_ctx cx = {"settings_context_free", N_settings_context_free, 2, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *h;
    if (TYPEOF(a0) == EXTPTRSXP && R_ExternalPtrAddr(a0) == NULL) return R_NilValue;
    if (rm_handle(&cx, a0, 0, "settings", &h)) return cx.err;
    int32_t st = rm_datelogic_settings_context_free(h, &d);
    R_ClearExternalPtr(a0);
    if (st != 0) return rm_status(&cx, st, &d);
    return R_NilValue;
}

static const char *const N_settings_set_language[] = {"handle", "text", "text", "detail"};
static SEXP w_settings_set_language(SEXP a0, SEXP a1) {
    rm_ctx cx = {"settings_set_language", N_settings_set_language, 4, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "settings", &v0)) return cx.err;
    const uint8_t *v1; size_t v1n;
    if (rm_text(&cx, a1, 1, &v1, &v1n)) return cx.err;
    int32_t st = rm_datelogic_settings_set_language(v0, v1, v1n, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return R_NilValue;
}

static const char *const N_settings_set_date_order[] = {"handle", "us_order", "detail"};
static SEXP w_settings_set_date_order(SEXP a0, SEXP a1) {
    rm_ctx cx = {"settings_set_date_order", N_settings_set_date_order, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "settings", &v0)) return cx.err;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    int32_t st = rm_datelogic_settings_set_date_order(v0, v1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return R_NilValue;
}

static const char *const N_settings_context_add_holiday[] = {"handle", "date", "date", "name", "name", "detail"};
static SEXP w_settings_context_add_holiday(SEXP a0, SEXP a1, SEXP a2) {
    rm_ctx cx = {"settings_context_add_holiday", N_settings_context_add_holiday, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "settings", &v0)) return cx.err;
    const uint8_t *v1; size_t v1n;
    if (rm_text(&cx, a1, 1, &v1, &v1n)) return cx.err;
    const uint8_t *v3; size_t v3n;
    if (rm_text(&cx, a2, 3, &v3, &v3n)) return cx.err;
    int32_t st = rm_datelogic_settings_context_add_holiday(v0, v1, v1n, v3, v3n, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return R_NilValue;
}

static const char *const N_settings_set_working_day[] = {"handle", "start_seconds", "end_seconds", "detail"};
static SEXP w_settings_set_working_day(SEXP a0, SEXP a1, SEXP a2) {
    rm_ctx cx = {"settings_set_working_day", N_settings_set_working_day, 4, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "settings", &v0)) return cx.err;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    int32_t st = rm_datelogic_settings_set_working_day(v0, v1, v2, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return R_NilValue;
}

static const char *const N_parse_parse_date_text[] = {"handle", "text", "text", "today", "out", "detail"};
static SEXP w_parse_parse_date_text(SEXP a0, SEXP a1, SEXP a2) {
    rm_ctx cx = {"parse_parse_date_text", N_parse_parse_date_text, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "settings", &v0)) return cx.err;
    const uint8_t *v1; size_t v1n;
    if (rm_text(&cx, a1, 1, &v1, &v1n)) return cx.err;
    rm_datelogic_datetime v3;
    if (rm_dt(&cx, a2, 3, &v3)) return cx.err;
    rm_datelogic_datetime o4;
    int32_t st = rm_datelogic_parse_parse_date_text(v0, v1, v1n, &v3, &o4, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o4);
}

static const char *const N_format_render[] = {"handle", "value", "pattern", "pattern", "buffer", "capacity", "needed", "detail"};
static SEXP w_format_render(SEXP a0, SEXP a1, SEXP a2) {
    rm_ctx cx = {"format_render", N_format_render, 8, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "settings", &v0)) return cx.err;
    rm_datelogic_datetime v1;
    if (rm_dt(&cx, a1, 1, &v1)) return cx.err;
    const uint8_t *v2; size_t v2n;
    if (rm_text(&cx, a2, 2, &v2, &v2n)) return cx.err;
    size_t cap = 256, needed = 0; uint8_t *o4 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_format_render(v0, &v1, v2, v2n, o4, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o4 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_format_render(v0, &v1, v2, v2n, o4, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o4, needed);
}

static const char *const N_working_step[] = {"handle", "value", "days", "backward", "out", "detail"};
static SEXP w_working_step(SEXP a0, SEXP a1, SEXP a2, SEXP a3) {
    rm_ctx cx = {"working_step", N_working_step, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "settings", &v0)) return cx.err;
    rm_datelogic_datetime v1;
    if (rm_dt(&cx, a1, 1, &v1)) return cx.err;
    int64_t v2i; int64_t v2;
    if (rm_num(&cx, a2, 2, 64, &v2i)) return cx.err;
    v2 = (int64_t)v2i;
    int64_t v3i; int32_t v3;
    if (rm_num(&cx, a3, 3, 32, &v3i)) return cx.err;
    v3 = (int32_t)v3i;
    rm_datelogic_datetime o4;
    int32_t st = rm_datelogic_working_step(v0, &v1, v2, v3, &o4, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o4);
}

static const char *const N_recurrence_recurrence_new[] = {"out", "detail"};
static SEXP w_recurrence_recurrence_new(void) {
    rm_ctx cx = {"recurrence_recurrence_new", N_recurrence_recurrence_new, 2, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *o0;
    int32_t st = rm_datelogic_recurrence_recurrence_new((rm_datelogic_recurrence **)&o0, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_handle(o0, "recurrence", fin_recurrence);
}

static const char *const N_recurrence_recurrence_free[] = {"handle", "detail"};
static SEXP w_recurrence_recurrence_free(SEXP a0) {
    rm_ctx cx = {"recurrence_recurrence_free", N_recurrence_recurrence_free, 2, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *h;
    if (TYPEOF(a0) == EXTPTRSXP && R_ExternalPtrAddr(a0) == NULL) return R_NilValue;
    if (rm_handle(&cx, a0, 0, "recurrence", &h)) return cx.err;
    int32_t st = rm_datelogic_recurrence_recurrence_free(h, &d);
    R_ClearExternalPtr(a0);
    if (st != 0) return rm_status(&cx, st, &d);
    return R_NilValue;
}

static const char *const N_recurrence_recurrence_set_frequency[] = {"handle", "settings", "now", "text", "text", "detail"};
static SEXP w_recurrence_recurrence_set_frequency(SEXP a0, SEXP a1, SEXP a2, SEXP a3) {
    rm_ctx cx = {"recurrence_recurrence_set_frequency", N_recurrence_recurrence_set_frequency, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "recurrence", &v0)) return cx.err;
    void *v1;
    if (rm_handle(&cx, a1, 1, "settings", &v1)) return cx.err;
    rm_datelogic_datetime v2;
    if (rm_dt(&cx, a2, 2, &v2)) return cx.err;
    const uint8_t *v3; size_t v3n;
    if (rm_text(&cx, a3, 3, &v3, &v3n)) return cx.err;
    int32_t st = rm_datelogic_recurrence_recurrence_set_frequency(v0, v1, &v2, v3, v3n, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return R_NilValue;
}

static const char *const N_recurrence_set_anchor[] = {"handle", "value", "detail"};
static SEXP w_recurrence_set_anchor(SEXP a0, SEXP a1) {
    rm_ctx cx = {"recurrence_set_anchor", N_recurrence_set_anchor, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "recurrence", &v0)) return cx.err;
    rm_datelogic_datetime v1;
    if (rm_dt(&cx, a1, 1, &v1)) return cx.err;
    int32_t st = rm_datelogic_recurrence_set_anchor(v0, &v1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return R_NilValue;
}

static const char *const N_recurrence_set_lower[] = {"handle", "value", "detail"};
static SEXP w_recurrence_set_lower(SEXP a0, SEXP a1) {
    rm_ctx cx = {"recurrence_set_lower", N_recurrence_set_lower, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "recurrence", &v0)) return cx.err;
    rm_datelogic_datetime v1;
    if (rm_dt(&cx, a1, 1, &v1)) return cx.err;
    int32_t st = rm_datelogic_recurrence_set_lower(v0, &v1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return R_NilValue;
}

static const char *const N_recurrence_set_upper[] = {"handle", "value", "detail"};
static SEXP w_recurrence_set_upper(SEXP a0, SEXP a1) {
    rm_ctx cx = {"recurrence_set_upper", N_recurrence_set_upper, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "recurrence", &v0)) return cx.err;
    rm_datelogic_datetime v1;
    if (rm_dt(&cx, a1, 1, &v1)) return cx.err;
    int32_t st = rm_datelogic_recurrence_set_upper(v0, &v1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return R_NilValue;
}

static const char *const N_recurrence_recurrence_dates[] = {"handle", "settings", "now", "low", "high", "out", "capacity", "needed", "detail"};
static SEXP w_recurrence_recurrence_dates(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4) {
    rm_ctx cx = {"recurrence_recurrence_dates", N_recurrence_recurrence_dates, 9, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "recurrence", &v0)) return cx.err;
    void *v1;
    if (rm_handle(&cx, a1, 1, "settings", &v1)) return cx.err;
    rm_datelogic_datetime v2;
    if (rm_dt(&cx, a2, 2, &v2)) return cx.err;
    rm_datelogic_datetime v3;
    if (rm_dt(&cx, a3, 3, &v3)) return cx.err;
    rm_datelogic_datetime v4;
    if (rm_dt(&cx, a4, 4, &v4)) return cx.err;
    size_t cap = 256, needed = 0; rm_datelogic_datetime *o5 = (rm_datelogic_datetime *)R_alloc(cap, sizeof(rm_datelogic_datetime));
    int32_t st = rm_datelogic_recurrence_recurrence_dates(v0, v1, &v2, &v3, &v4, o5, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o5 = (rm_datelogic_datetime *)R_alloc(cap, sizeof(rm_datelogic_datetime)); needed = 0; d.argument = -1;
        st = rm_datelogic_recurrence_recurrence_dates(v0, v1, &v2, &v3, &v4, o5, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dts(o5, needed);
}

static const char *const N_working_is_working_time[] = {"handle", "value", "out", "detail"};
static SEXP w_working_is_working_time(SEXP a0, SEXP a1) {
    rm_ctx cx = {"working_is_working_time", N_working_is_working_time, 4, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "settings", &v0)) return cx.err;
    rm_datelogic_datetime v1;
    if (rm_dt(&cx, a1, 1, &v1)) return cx.err;
    int32_t o2;
    int32_t st = rm_datelogic_working_is_working_time(v0, &v1, &o2, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return ScalarLogical(o2 != 0);
}

static const char *const N_working_nearest[] = {"handle", "value", "later", "out", "detail"};
static SEXP w_working_nearest(SEXP a0, SEXP a1, SEXP a2) {
    rm_ctx cx = {"working_nearest", N_working_nearest, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "settings", &v0)) return cx.err;
    rm_datelogic_datetime v1;
    if (rm_dt(&cx, a1, 1, &v1)) return cx.err;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    rm_datelogic_datetime o3;
    int32_t st = rm_datelogic_working_nearest(v0, &v1, v2, &o3, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o3);
}

static const char *const N_business_arith_add_business_in[] = {"handle", "value", "difference", "kind", "subtract", "day_start", "day_seconds", "week_days", "out", "detail"};
static SEXP w_business_arith_add_business_in(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4, SEXP a5, SEXP a6, SEXP a7) {
    rm_ctx cx = {"business_arith_add_business_in", N_business_arith_add_business_in, 10, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "settings", &v0)) return cx.err;
    rm_datelogic_datetime v1;
    if (rm_dt(&cx, a1, 1, &v1)) return cx.err;
    rm_datelogic_difference v2;
    if (rm_diff(&cx, a2, 2, &v2)) return cx.err;
    int64_t v3i; int32_t v3;
    if (rm_num(&cx, a3, 3, 32, &v3i)) return cx.err;
    v3 = (int32_t)v3i;
    int64_t v4i; int32_t v4;
    if (rm_num(&cx, a4, 4, 32, &v4i)) return cx.err;
    v4 = (int32_t)v4i;
    int64_t v5i; int64_t v5;
    if (rm_num(&cx, a5, 5, 64, &v5i)) return cx.err;
    v5 = (int64_t)v5i;
    int64_t v6i; int64_t v6;
    if (rm_num(&cx, a6, 6, 64, &v6i)) return cx.err;
    v6 = (int64_t)v6i;
    int64_t v7i; int64_t v7;
    if (rm_num(&cx, a7, 7, 64, &v7i)) return cx.err;
    v7 = (int64_t)v7i;
    rm_datelogic_datetime o8;
    int32_t st = rm_datelogic_business_arith_add_business_in(v0, &v1, &v2, v3, v4, v5, v6, v7, &o8, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o8);
}

static const char *const N_business_arith_invert_business_in[] = {"handle", "value", "difference", "kind", "day_start", "day_seconds", "week_days", "out", "detail"};
static SEXP w_business_arith_invert_business_in(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4, SEXP a5, SEXP a6) {
    rm_ctx cx = {"business_arith_invert_business_in", N_business_arith_invert_business_in, 9, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "settings", &v0)) return cx.err;
    rm_datelogic_datetime v1;
    if (rm_dt(&cx, a1, 1, &v1)) return cx.err;
    rm_datelogic_difference v2;
    if (rm_diff(&cx, a2, 2, &v2)) return cx.err;
    int64_t v3i; int32_t v3;
    if (rm_num(&cx, a3, 3, 32, &v3i)) return cx.err;
    v3 = (int32_t)v3i;
    int64_t v4i; int64_t v4;
    if (rm_num(&cx, a4, 4, 64, &v4i)) return cx.err;
    v4 = (int64_t)v4i;
    int64_t v5i; int64_t v5;
    if (rm_num(&cx, a5, 5, 64, &v5i)) return cx.err;
    v5 = (int64_t)v5i;
    int64_t v6i; int64_t v6;
    if (rm_num(&cx, a6, 6, 64, &v6i)) return cx.err;
    v6 = (int64_t)v6i;
    rm_datelogic_datetime o7;
    int32_t st = rm_datelogic_business_arith_invert_business_in(v0, &v1, &v2, v3, v4, v5, v6, &o7, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o7);
}

static const char *const N_edge_calendar_civil_fields[] = {"text", "text", "out", "detail"};
static SEXP w_edge_calendar_civil_fields(SEXP a0) {
    rm_ctx cx = {"edge_calendar_civil_fields", N_edge_calendar_civil_fields, 4, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    rm_datelogic_datetime o2;
    int32_t st = rm_datelogic_edge_calendar_civil_fields(v0, v0n, &o2, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o2);
}

static const char *const N_edge_calendar_weekday_name[] = {"number", "buffer", "capacity", "needed", "detail"};
static SEXP w_edge_calendar_weekday_name(SEXP a0) {
    rm_ctx cx = {"edge_calendar_weekday_name", N_edge_calendar_weekday_name, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int64_t v0;
    if (rm_num(&cx, a0, 0, 64, &v0i)) return cx.err;
    v0 = (int64_t)v0i;
    size_t cap = 256, needed = 0; uint8_t *o1 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_edge_calendar_weekday_name(v0, o1, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o1 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_edge_calendar_weekday_name(v0, o1, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o1, needed);
}

static const char *const N_edge_calendar_weekday_number[] = {"name", "name", "out", "detail"};
static SEXP w_edge_calendar_weekday_number(SEXP a0) {
    rm_ctx cx = {"edge_calendar_weekday_number", N_edge_calendar_weekday_number, 4, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    int64_t o2;
    int32_t st = rm_datelogic_edge_calendar_weekday_number(v0, v0n, &o2, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o2);
}

static const char *const N_edge_calendar_shown[] = {"value", "with_clock", "buffer", "capacity", "needed", "detail"};
static SEXP w_edge_calendar_shown(SEXP a0, SEXP a1) {
    rm_ctx cx = {"edge_calendar_shown", N_edge_calendar_shown, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_datetime v0;
    if (rm_dt(&cx, a0, 0, &v0)) return cx.err;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    size_t cap = 256, needed = 0; uint8_t *o2 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_edge_calendar_shown(&v0, v1, o2, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o2 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_edge_calendar_shown(&v0, v1, o2, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o2, needed);
}

static const char *const N_edge_calendar_ordinal_date[] = {"year", "day", "out", "found", "has_fraction", "detail"};
static SEXP w_edge_calendar_ordinal_date(SEXP a0, SEXP a1) {
    rm_ctx cx = {"edge_calendar_ordinal_date", N_edge_calendar_ordinal_date, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int64_t v0;
    if (rm_num(&cx, a0, 0, 64, &v0i)) return cx.err;
    v0 = (int64_t)v0i;
    double v1;
    if (rm_dbl(&cx, a1, 1, &v1)) return cx.err;
    rm_datelogic_datetime o2;
    int32_t o3;
    int32_t o4;
    int32_t st = rm_datelogic_edge_calendar_ordinal_date(v0, v1, &o2, &o3, &o4, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    SEXP res = PROTECT(allocVector(VECSXP, 3));
    SET_VECTOR_ELT(res, 0, rm_out_dt(&o2));
    SET_VECTOR_ELT(res, 1, ScalarLogical(o3 != 0));
    SET_VECTOR_ELT(res, 2, ScalarLogical(o4 != 0));
    UNPROTECT(1);
    return res;
}

static const char *const N_edge_calendar_numbered_day[] = {"number", "out", "found", "detail"};
static SEXP w_edge_calendar_numbered_day(SEXP a0) {
    rm_ctx cx = {"edge_calendar_numbered_day", N_edge_calendar_numbered_day, 4, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int64_t v0;
    if (rm_num(&cx, a0, 0, 64, &v0i)) return cx.err;
    v0 = (int64_t)v0i;
    rm_datelogic_datetime o1;
    int32_t o2;
    int32_t st = rm_datelogic_edge_calendar_numbered_day(v0, &o1, &o2, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    SEXP res = PROTECT(allocVector(VECSXP, 2));
    SET_VECTOR_ELT(res, 0, rm_out_dt(&o1));
    SET_VECTOR_ELT(res, 1, ScalarLogical(o2 != 0));
    UNPROTECT(1);
    return res;
}

static const char *const N_edge_calendar_numbered_weekday[] = {"year", "month", "weekday", "occurrence", "out", "found", "detail"};
static SEXP w_edge_calendar_numbered_weekday(SEXP a0, SEXP a1, SEXP a2, SEXP a3) {
    rm_ctx cx = {"edge_calendar_numbered_weekday", N_edge_calendar_numbered_weekday, 7, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int64_t v0;
    if (rm_num(&cx, a0, 0, 64, &v0i)) return cx.err;
    v0 = (int64_t)v0i;
    int64_t v1i; int64_t v1;
    if (rm_num(&cx, a1, 1, 64, &v1i)) return cx.err;
    v1 = (int64_t)v1i;
    int64_t v2i; int64_t v2;
    if (rm_num(&cx, a2, 2, 64, &v2i)) return cx.err;
    v2 = (int64_t)v2i;
    int64_t v3i; int64_t v3;
    if (rm_num(&cx, a3, 3, 64, &v3i)) return cx.err;
    v3 = (int64_t)v3i;
    rm_datelogic_datetime o4;
    int32_t o5;
    int32_t st = rm_datelogic_edge_calendar_numbered_weekday(v0, v1, v2, v3, &o4, &o5, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    SEXP res = PROTECT(allocVector(VECSXP, 2));
    SET_VECTOR_ELT(res, 0, rm_out_dt(&o4));
    SET_VECTOR_ELT(res, 1, ScalarLogical(o5 != 0));
    UNPROTECT(1);
    return res;
}

static const char *const N_edge_calendar_week_text[] = {"first_weekday", "rule_kind", "rule_n", "value", "buffer", "capacity", "needed", "detail"};
static SEXP w_edge_calendar_week_text(SEXP a0, SEXP a1, SEXP a2, SEXP a3) {
    rm_ctx cx = {"edge_calendar_week_text", N_edge_calendar_week_text, 8, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int32_t v0;
    if (rm_num(&cx, a0, 0, 32, &v0i)) return cx.err;
    v0 = (int32_t)v0i;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    rm_datelogic_datetime v3;
    if (rm_dt(&cx, a3, 3, &v3)) return cx.err;
    size_t cap = 256, needed = 0; uint8_t *o4 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_edge_calendar_week_text(v0, v1, v2, &v3, o4, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o4 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_edge_calendar_week_text(v0, v1, v2, &v3, o4, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o4, needed);
}

static const char *const N_edge_calendar_week_start_fields[] = {"first_weekday", "rule_kind", "rule_n", "year", "week", "out", "detail"};
static SEXP w_edge_calendar_week_start_fields(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4) {
    rm_ctx cx = {"edge_calendar_week_start_fields", N_edge_calendar_week_start_fields, 7, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int32_t v0;
    if (rm_num(&cx, a0, 0, 32, &v0i)) return cx.err;
    v0 = (int32_t)v0i;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    int64_t v3i; int64_t v3;
    if (rm_num(&cx, a3, 3, 64, &v3i)) return cx.err;
    v3 = (int64_t)v3i;
    int64_t v4i; int64_t v4;
    if (rm_num(&cx, a4, 4, 64, &v4i)) return cx.err;
    v4 = (int64_t)v4i;
    rm_datelogic_datetime o5;
    int32_t st = rm_datelogic_edge_calendar_week_start_fields(v0, v1, v2, v3, v4, &o5, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o5);
}

static const char *const N_week_weekonerule_parse[] = {"text", "text", "out_kind", "out_n", "detail"};
static SEXP w_week_weekonerule_parse(SEXP a0) {
    rm_ctx cx = {"week_weekonerule_parse", N_week_weekonerule_parse, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    int32_t o2;
    int32_t o3;
    int32_t st = rm_datelogic_week_weekonerule_parse(v0, v0n, &o2, &o3, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    SEXP res = PROTECT(allocVector(VECSXP, 2));
    SET_VECTOR_ELT(res, 0, rm_out_num((int64_t)o2));
    SET_VECTOR_ELT(res, 1, rm_out_num((int64_t)o3));
    UNPROTECT(1);
    return res;
}

static const char *const N_week_weekrules_week_year_start_number[] = {"first_weekday", "rule_kind", "rule_n", "year", "out", "detail"};
static SEXP w_week_weekrules_week_year_start_number(SEXP a0, SEXP a1, SEXP a2, SEXP a3) {
    rm_ctx cx = {"week_weekrules_week_year_start_number", N_week_weekrules_week_year_start_number, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int32_t v0;
    if (rm_num(&cx, a0, 0, 32, &v0i)) return cx.err;
    v0 = (int32_t)v0i;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    int64_t v3i; int64_t v3;
    if (rm_num(&cx, a3, 3, 64, &v3i)) return cx.err;
    v3 = (int64_t)v3i;
    int64_t o4;
    int32_t st = rm_datelogic_week_weekrules_week_year_start_number(v0, v1, v2, v3, &o4, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o4);
}

static const char *const N_week_weekrules_week_year_start[] = {"first_weekday", "rule_kind", "rule_n", "year", "out", "detail"};
static SEXP w_week_weekrules_week_year_start(SEXP a0, SEXP a1, SEXP a2, SEXP a3) {
    rm_ctx cx = {"week_weekrules_week_year_start", N_week_weekrules_week_year_start, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int32_t v0;
    if (rm_num(&cx, a0, 0, 32, &v0i)) return cx.err;
    v0 = (int32_t)v0i;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    int64_t v3i; int64_t v3;
    if (rm_num(&cx, a3, 3, 64, &v3i)) return cx.err;
    v3 = (int64_t)v3i;
    rm_datelogic_datetime o4;
    int32_t st = rm_datelogic_week_weekrules_week_year_start(v0, v1, v2, v3, &o4, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o4);
}

static const char *const N_week_weekrules_week_in_calendar_year[] = {"first_weekday", "rule_kind", "rule_n", "year", "month", "day", "out", "detail"};
static SEXP w_week_weekrules_week_in_calendar_year(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4, SEXP a5) {
    rm_ctx cx = {"week_weekrules_week_in_calendar_year", N_week_weekrules_week_in_calendar_year, 8, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int32_t v0;
    if (rm_num(&cx, a0, 0, 32, &v0i)) return cx.err;
    v0 = (int32_t)v0i;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    int64_t v3i; int64_t v3;
    if (rm_num(&cx, a3, 3, 64, &v3i)) return cx.err;
    v3 = (int64_t)v3i;
    int64_t v4i; int64_t v4;
    if (rm_num(&cx, a4, 4, 64, &v4i)) return cx.err;
    v4 = (int64_t)v4i;
    int64_t v5i; int64_t v5;
    if (rm_num(&cx, a5, 5, 64, &v5i)) return cx.err;
    v5 = (int64_t)v5i;
    int64_t o6;
    int32_t st = rm_datelogic_week_weekrules_week_in_calendar_year(v0, v1, v2, v3, v4, v5, &o6, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o6);
}

static const char *const N_arithmetic_add_interval[] = {"value", "difference", "kind", "subtract", "out", "detail"};
static SEXP w_arithmetic_add_interval(SEXP a0, SEXP a1, SEXP a2, SEXP a3) {
    rm_ctx cx = {"arithmetic_add_interval", N_arithmetic_add_interval, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_datetime v0;
    if (rm_dt(&cx, a0, 0, &v0)) return cx.err;
    rm_datelogic_difference v1;
    if (rm_diff(&cx, a1, 1, &v1)) return cx.err;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    int64_t v3i; int32_t v3;
    if (rm_num(&cx, a3, 3, 32, &v3i)) return cx.err;
    v3 = (int32_t)v3i;
    rm_datelogic_datetime o4;
    int32_t st = rm_datelogic_arithmetic_add_interval(&v0, &v1, v2, v3, &o4, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o4);
}

static const char *const N_arithmetic_invert_interval[] = {"value", "difference", "kind", "out", "detail"};
static SEXP w_arithmetic_invert_interval(SEXP a0, SEXP a1, SEXP a2) {
    rm_ctx cx = {"arithmetic_invert_interval", N_arithmetic_invert_interval, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_datetime v0;
    if (rm_dt(&cx, a0, 0, &v0)) return cx.err;
    rm_datelogic_difference v1;
    if (rm_diff(&cx, a1, 1, &v1)) return cx.err;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    rm_datelogic_datetime o3;
    int32_t st = rm_datelogic_arithmetic_invert_interval(&v0, &v1, v2, &o3, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o3);
}

static const char *const N_arithmetic_add_business[] = {"value", "difference", "kind", "subtract", "day_start", "day_seconds", "week_days", "out", "detail"};
static SEXP w_arithmetic_add_business(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4, SEXP a5, SEXP a6) {
    rm_ctx cx = {"arithmetic_add_business", N_arithmetic_add_business, 9, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_datetime v0;
    if (rm_dt(&cx, a0, 0, &v0)) return cx.err;
    rm_datelogic_difference v1;
    if (rm_diff(&cx, a1, 1, &v1)) return cx.err;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    int64_t v3i; int32_t v3;
    if (rm_num(&cx, a3, 3, 32, &v3i)) return cx.err;
    v3 = (int32_t)v3i;
    int64_t v4i; int64_t v4;
    if (rm_num(&cx, a4, 4, 64, &v4i)) return cx.err;
    v4 = (int64_t)v4i;
    int64_t v5i; int64_t v5;
    if (rm_num(&cx, a5, 5, 64, &v5i)) return cx.err;
    v5 = (int64_t)v5i;
    int64_t v6i; int64_t v6;
    if (rm_num(&cx, a6, 6, 64, &v6i)) return cx.err;
    v6 = (int64_t)v6i;
    rm_datelogic_datetime o7;
    int32_t st = rm_datelogic_arithmetic_add_business(&v0, &v1, v2, v3, v4, v5, v6, &o7, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o7);
}

static const char *const N_arithmetic_invert_business[] = {"value", "difference", "kind", "day_start", "day_seconds", "week_days", "out", "detail"};
static SEXP w_arithmetic_invert_business(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4, SEXP a5) {
    rm_ctx cx = {"arithmetic_invert_business", N_arithmetic_invert_business, 8, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_datetime v0;
    if (rm_dt(&cx, a0, 0, &v0)) return cx.err;
    rm_datelogic_difference v1;
    if (rm_diff(&cx, a1, 1, &v1)) return cx.err;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    int64_t v3i; int64_t v3;
    if (rm_num(&cx, a3, 3, 64, &v3i)) return cx.err;
    v3 = (int64_t)v3i;
    int64_t v4i; int64_t v4;
    if (rm_num(&cx, a4, 4, 64, &v4i)) return cx.err;
    v4 = (int64_t)v4i;
    int64_t v5i; int64_t v5;
    if (rm_num(&cx, a5, 5, 64, &v5i)) return cx.err;
    v5 = (int64_t)v5i;
    rm_datelogic_datetime o6;
    int32_t st = rm_datelogic_arithmetic_invert_business(&v0, &v1, v2, v3, v4, v5, &o6, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o6);
}

static const char *const N_arithmetic_calcmode_from_name[] = {"name", "name", "out", "detail"};
static SEXP w_arithmetic_calcmode_from_name(SEXP a0) {
    rm_ctx cx = {"arithmetic_calcmode_from_name", N_arithmetic_calcmode_from_name, 4, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    int32_t o2;
    int32_t st = rm_datelogic_arithmetic_calcmode_from_name(v0, v0n, &o2, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o2);
}

static const char *const N_arithmetic_difference[] = {"from", "to", "calc_mode", "day_start", "day_seconds", "week_days", "out", "out_mode", "detail"};
static SEXP w_arithmetic_difference(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4, SEXP a5) {
    rm_ctx cx = {"arithmetic_difference", N_arithmetic_difference, 9, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_datetime v0;
    if (rm_dt(&cx, a0, 0, &v0)) return cx.err;
    rm_datelogic_datetime v1;
    if (rm_dt(&cx, a1, 1, &v1)) return cx.err;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    int64_t v3i; int64_t v3;
    if (rm_num(&cx, a3, 3, 64, &v3i)) return cx.err;
    v3 = (int64_t)v3i;
    int64_t v4i; int64_t v4;
    if (rm_num(&cx, a4, 4, 64, &v4i)) return cx.err;
    v4 = (int64_t)v4i;
    int64_t v5i; int64_t v5;
    if (rm_num(&cx, a5, 5, 64, &v5i)) return cx.err;
    v5 = (int64_t)v5i;
    rm_datelogic_difference o6;
    int32_t o7;
    int32_t st = rm_datelogic_arithmetic_difference(&v0, &v1, v2, v3, v4, v5, &o6, &o7, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    SEXP res = PROTECT(allocVector(VECSXP, 2));
    SET_VECTOR_ELT(res, 0, rm_out_diff(&o6));
    SET_VECTOR_ELT(res, 1, rm_out_num((int64_t)o7));
    UNPROTECT(1);
    return res;
}

static const char *const N_arithmetic_check_size[] = {"difference", "kind", "detail"};
static SEXP w_arithmetic_check_size(SEXP a0, SEXP a1) {
    rm_ctx cx = {"arithmetic_check_size", N_arithmetic_check_size, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_difference v0;
    if (rm_diff(&cx, a0, 0, &v0)) return cx.err;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    int32_t st = rm_datelogic_arithmetic_check_size(&v0, v1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return R_NilValue;
}

static const char *const N_arithmetic_range_interrupts[] = {"difference", "kind", "subtract", "out", "detail"};
static SEXP w_arithmetic_range_interrupts(SEXP a0, SEXP a1, SEXP a2) {
    rm_ctx cx = {"arithmetic_range_interrupts", N_arithmetic_range_interrupts, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_difference v0;
    if (rm_diff(&cx, a0, 0, &v0)) return cx.err;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    int32_t o3;
    int32_t st = rm_datelogic_arithmetic_range_interrupts(&v0, v1, v2, &o3, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return ScalarLogical(o3 != 0);
}

static const char *const N_arithmetic_civil[] = {"function", "function", "left", "left", "right", "right", "subtract", "buffer", "capacity", "needed", "detail"};
static SEXP w_arithmetic_civil(SEXP a0, SEXP a1, SEXP a2, SEXP a3) {
    rm_ctx cx = {"arithmetic_civil", N_arithmetic_civil, 11, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    const uint8_t *v2; size_t v2n;
    if (rm_text(&cx, a1, 2, &v2, &v2n)) return cx.err;
    const uint8_t *v4; size_t v4n;
    if (rm_text(&cx, a2, 4, &v4, &v4n)) return cx.err;
    int64_t v6i; int32_t v6;
    if (rm_num(&cx, a3, 6, 32, &v6i)) return cx.err;
    v6 = (int32_t)v6i;
    size_t cap = 256, needed = 0; uint8_t *o7 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_arithmetic_civil(v0, v0n, v2, v2n, v4, v4n, v6, o7, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o7 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_arithmetic_civil(v0, v0n, v2, v2n, v4, v4n, v6, o7, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o7, needed);
}

static const char *const N_compare_compare_durations[] = {"left", "right", "mode", "kind", "day_seconds", "week_days", "out", "detail"};
static SEXP w_compare_compare_durations(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4, SEXP a5) {
    rm_ctx cx = {"compare_compare_durations", N_compare_compare_durations, 8, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_difference v0;
    if (rm_diff(&cx, a0, 0, &v0)) return cx.err;
    rm_datelogic_difference v1;
    if (rm_diff(&cx, a1, 1, &v1)) return cx.err;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    int64_t v3i; int32_t v3;
    if (rm_num(&cx, a3, 3, 32, &v3i)) return cx.err;
    v3 = (int32_t)v3i;
    int64_t v4i; int64_t v4;
    if (rm_num(&cx, a4, 4, 64, &v4i)) return cx.err;
    v4 = (int64_t)v4i;
    int64_t v5i; int64_t v5;
    if (rm_num(&cx, a5, 5, 64, &v5i)) return cx.err;
    v5 = (int64_t)v5i;
    int32_t o6;
    int32_t st = rm_datelogic_compare_compare_durations(&v0, &v1, v2, v3, v4, v5, &o6, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o6);
}

static const char *const N_compare_compare_texts[] = {"left", "left", "right", "right", "settings", "out", "detail"};
static SEXP w_compare_compare_texts(SEXP a0, SEXP a1, SEXP a2) {
    rm_ctx cx = {"compare_compare_texts", N_compare_compare_texts, 7, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    const uint8_t *v2; size_t v2n;
    if (rm_text(&cx, a1, 2, &v2, &v2n)) return cx.err;
    void *v4;
    if (rm_handle(&cx, a2, 4, "settings", &v4)) return cx.err;
    int32_t o5;
    int32_t st = rm_datelogic_compare_compare_texts(v0, v0n, v2, v2n, v4, &o5, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o5);
}

static const char *const N_interval_calc_from_name[] = {"name", "name", "out", "detail"};
static SEXP w_interval_calc_from_name(SEXP a0) {
    rm_ctx cx = {"interval_calc_from_name", N_interval_calc_from_name, 4, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    int32_t o2;
    int32_t st = rm_datelogic_interval_calc_from_name(v0, v0n, &o2, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o2);
}

static const char *const N_interval_mode_name[] = {"mode", "buffer", "capacity", "needed", "detail"};
static SEXP w_interval_mode_name(SEXP a0) {
    rm_ctx cx = {"interval_mode_name", N_interval_mode_name, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int32_t v0;
    if (rm_num(&cx, a0, 0, 32, &v0i)) return cx.err;
    v0 = (int32_t)v0i;
    size_t cap = 256, needed = 0; uint8_t *o1 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_interval_mode_name(v0, o1, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o1 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_interval_mode_name(v0, o1, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o1, needed);
}

static const char *const N_interval_kind_name[] = {"kind", "buffer", "capacity", "needed", "detail"};
static SEXP w_interval_kind_name(SEXP a0) {
    rm_ctx cx = {"interval_kind_name", N_interval_kind_name, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int32_t v0;
    if (rm_num(&cx, a0, 0, 32, &v0i)) return cx.err;
    v0 = (int32_t)v0i;
    size_t cap = 256, needed = 0; uint8_t *o1 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_interval_kind_name(v0, o1, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o1 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_interval_kind_name(v0, o1, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o1, needed);
}

static const char *const N_interval_kind_from_name[] = {"name", "name", "out", "detail"};
static SEXP w_interval_kind_from_name(SEXP a0) {
    rm_ctx cx = {"interval_kind_from_name", N_interval_kind_from_name, 4, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    int32_t o2;
    int32_t st = rm_datelogic_interval_kind_from_name(v0, v0n, &o2, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o2);
}

static const char *const N_interval_interval_field_text[] = {"difference", "mode", "kind", "buffer", "capacity", "needed", "detail"};
static SEXP w_interval_interval_field_text(SEXP a0, SEXP a1, SEXP a2) {
    rm_ctx cx = {"interval_interval_field_text", N_interval_interval_field_text, 7, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_difference v0;
    if (rm_diff(&cx, a0, 0, &v0)) return cx.err;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    size_t cap = 256, needed = 0; uint8_t *o3 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_interval_interval_field_text(&v0, v1, v2, o3, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o3 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_interval_interval_field_text(&v0, v1, v2, o3, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o3, needed);
}

static const char *const N_interval_interval_text[] = {"difference", "mode", "kind", "buffer", "capacity", "needed", "detail"};
static SEXP w_interval_interval_text(SEXP a0, SEXP a1, SEXP a2) {
    rm_ctx cx = {"interval_interval_text", N_interval_interval_text, 7, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_difference v0;
    if (rm_diff(&cx, a0, 0, &v0)) return cx.err;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    size_t cap = 256, needed = 0; uint8_t *o3 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_interval_interval_text(&v0, v1, v2, o3, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o3 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_interval_interval_text(&v0, v1, v2, o3, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o3, needed);
}

static const char *const N_interval_interval_text_carry[] = {"difference", "mode", "kind", "buffer", "capacity", "needed", "detail"};
static SEXP w_interval_interval_text_carry(SEXP a0, SEXP a1, SEXP a2) {
    rm_ctx cx = {"interval_interval_text_carry", N_interval_interval_text_carry, 7, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_difference v0;
    if (rm_diff(&cx, a0, 0, &v0)) return cx.err;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    size_t cap = 256, needed = 0; uint8_t *o3 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_interval_interval_text_carry(&v0, v1, v2, o3, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o3 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_interval_interval_text_carry(&v0, v1, v2, o3, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o3, needed);
}

static const char *const N_interval_interval_normalized[] = {"difference", "mode", "kind", "day_seconds", "week_days", "out", "detail"};
static SEXP w_interval_interval_normalized(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4) {
    rm_ctx cx = {"interval_interval_normalized", N_interval_interval_normalized, 7, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_difference v0;
    if (rm_diff(&cx, a0, 0, &v0)) return cx.err;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    int64_t v3i; int64_t v3;
    if (rm_num(&cx, a3, 3, 64, &v3i)) return cx.err;
    v3 = (int64_t)v3i;
    int64_t v4i; int64_t v4;
    if (rm_num(&cx, a4, 4, 64, &v4i)) return cx.err;
    v4 = (int64_t)v4i;
    rm_datelogic_difference o5;
    int32_t st = rm_datelogic_interval_interval_normalized(&v0, v1, v2, v3, v4, &o5, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_diff(&o5);
}

static const char *const N_interval_interval_length_seconds[] = {"difference", "mode", "kind", "day_seconds", "week_days", "out", "detail"};
static SEXP w_interval_interval_length_seconds(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4) {
    rm_ctx cx = {"interval_interval_length_seconds", N_interval_interval_length_seconds, 7, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_difference v0;
    if (rm_diff(&cx, a0, 0, &v0)) return cx.err;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    int64_t v3i; int64_t v3;
    if (rm_num(&cx, a3, 3, 64, &v3i)) return cx.err;
    v3 = (int64_t)v3i;
    int64_t v4i; int64_t v4;
    if (rm_num(&cx, a4, 4, 64, &v4i)) return cx.err;
    v4 = (int64_t)v4i;
    int64_t o5;
    int32_t st = rm_datelogic_interval_interval_length_seconds(&v0, v1, v2, v3, v4, &o5, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o5);
}

static const char *const N_interval_interval_convert[] = {"difference", "mode", "kind", "to_kind", "day_seconds", "week_days", "out", "out_kind", "detail"};
static SEXP w_interval_interval_convert(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4, SEXP a5) {
    rm_ctx cx = {"interval_interval_convert", N_interval_interval_convert, 9, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_difference v0;
    if (rm_diff(&cx, a0, 0, &v0)) return cx.err;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    int64_t v3i; int32_t v3;
    if (rm_num(&cx, a3, 3, 32, &v3i)) return cx.err;
    v3 = (int32_t)v3i;
    int64_t v4i; int64_t v4;
    if (rm_num(&cx, a4, 4, 64, &v4i)) return cx.err;
    v4 = (int64_t)v4i;
    int64_t v5i; int64_t v5;
    if (rm_num(&cx, a5, 5, 64, &v5i)) return cx.err;
    v5 = (int64_t)v5i;
    rm_datelogic_difference o6;
    int32_t o7;
    int32_t st = rm_datelogic_interval_interval_convert(&v0, v1, v2, v3, v4, v5, &o6, &o7, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    SEXP res = PROTECT(allocVector(VECSXP, 2));
    SET_VECTOR_ELT(res, 0, rm_out_diff(&o6));
    SET_VECTOR_ELT(res, 1, rm_out_num((int64_t)o7));
    UNPROTECT(1);
    return res;
}

static const char *const N_interval_interval_combine[] = {"left", "right", "mode", "kind", "subtract", "normalize", "day_seconds", "week_days", "out", "detail"};
static SEXP w_interval_interval_combine(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4, SEXP a5, SEXP a6, SEXP a7) {
    rm_ctx cx = {"interval_interval_combine", N_interval_interval_combine, 10, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_difference v0;
    if (rm_diff(&cx, a0, 0, &v0)) return cx.err;
    rm_datelogic_difference v1;
    if (rm_diff(&cx, a1, 1, &v1)) return cx.err;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    int64_t v3i; int32_t v3;
    if (rm_num(&cx, a3, 3, 32, &v3i)) return cx.err;
    v3 = (int32_t)v3i;
    int64_t v4i; int32_t v4;
    if (rm_num(&cx, a4, 4, 32, &v4i)) return cx.err;
    v4 = (int32_t)v4i;
    int64_t v5i; int32_t v5;
    if (rm_num(&cx, a5, 5, 32, &v5i)) return cx.err;
    v5 = (int32_t)v5i;
    int64_t v6i; int64_t v6;
    if (rm_num(&cx, a6, 6, 64, &v6i)) return cx.err;
    v6 = (int64_t)v6i;
    int64_t v7i; int64_t v7;
    if (rm_num(&cx, a7, 7, 64, &v7i)) return cx.err;
    v7 = (int64_t)v7i;
    rm_datelogic_difference o8;
    int32_t st = rm_datelogic_interval_interval_combine(&v0, &v1, v2, v3, v4, v5, v6, v7, &o8, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_diff(&o8);
}

static const char *const N_interval_interval_compare[] = {"left", "right", "mode", "kind", "day_seconds", "week_days", "out", "detail"};
static SEXP w_interval_interval_compare(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4, SEXP a5) {
    rm_ctx cx = {"interval_interval_compare", N_interval_interval_compare, 8, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_difference v0;
    if (rm_diff(&cx, a0, 0, &v0)) return cx.err;
    rm_datelogic_difference v1;
    if (rm_diff(&cx, a1, 1, &v1)) return cx.err;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    int64_t v3i; int32_t v3;
    if (rm_num(&cx, a3, 3, 32, &v3i)) return cx.err;
    v3 = (int32_t)v3i;
    int64_t v4i; int64_t v4;
    if (rm_num(&cx, a4, 4, 64, &v4i)) return cx.err;
    v4 = (int64_t)v4i;
    int64_t v5i; int64_t v5;
    if (rm_num(&cx, a5, 5, 64, &v5i)) return cx.err;
    v5 = (int64_t)v5i;
    int32_t o6;
    int32_t st = rm_datelogic_interval_interval_compare(&v0, &v1, v2, v3, v4, v5, &o6, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o6);
}

static const char *const N_interval_interval_render[] = {"difference", "mode", "kind", "pattern", "pattern", "day_seconds", "week_days", "buffer", "capacity", "needed", "detail"};
static SEXP w_interval_interval_render(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4, SEXP a5) {
    rm_ctx cx = {"interval_interval_render", N_interval_interval_render, 11, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_difference v0;
    if (rm_diff(&cx, a0, 0, &v0)) return cx.err;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    const uint8_t *v3; size_t v3n;
    if (rm_text(&cx, a3, 3, &v3, &v3n)) return cx.err;
    int64_t v5i; int64_t v5;
    if (rm_num(&cx, a4, 5, 64, &v5i)) return cx.err;
    v5 = (int64_t)v5i;
    int64_t v6i; int64_t v6;
    if (rm_num(&cx, a5, 6, 64, &v6i)) return cx.err;
    v6 = (int64_t)v6i;
    size_t cap = 256, needed = 0; uint8_t *o7 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_interval_interval_render(&v0, v1, v2, v3, v3n, v5, v6, o7, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o7 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_interval_interval_render(&v0, v1, v2, v3, v3n, v5, v6, o7, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o7, needed);
}

static const char *const N_interval_interval_render_with[] = {"difference", "mode", "kind", "pattern", "pattern", "day_seconds", "week_days", "calc", "decimals", "buffer", "capacity", "needed", "detail"};
static SEXP w_interval_interval_render_with(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4, SEXP a5, SEXP a6, SEXP a7) {
    rm_ctx cx = {"interval_interval_render_with", N_interval_interval_render_with, 13, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_difference v0;
    if (rm_diff(&cx, a0, 0, &v0)) return cx.err;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    const uint8_t *v3; size_t v3n;
    if (rm_text(&cx, a3, 3, &v3, &v3n)) return cx.err;
    int64_t v5i; int64_t v5;
    if (rm_num(&cx, a4, 5, 64, &v5i)) return cx.err;
    v5 = (int64_t)v5i;
    int64_t v6i; int64_t v6;
    if (rm_num(&cx, a5, 6, 64, &v6i)) return cx.err;
    v6 = (int64_t)v6i;
    int64_t v7i; int32_t v7;
    if (rm_num(&cx, a6, 7, 32, &v7i)) return cx.err;
    v7 = (int32_t)v7i;
    int64_t v8i; size_t v8;
    if (rm_num(&cx, a7, 8, 65, &v8i)) return cx.err;
    v8 = (size_t)v8i;
    size_t cap = 256, needed = 0; uint8_t *o9 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_interval_interval_render_with(&v0, v1, v2, v3, v3n, v5, v6, v7, v8, o9, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o9 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_interval_interval_render_with(&v0, v1, v2, v3, v3n, v5, v6, v7, v8, o9, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o9, needed);
}

static const char *const N_interval_interval_parse[] = {"text", "text", "mode_word", "mode_word", "no_normalize", "kind", "day_seconds", "week_days", "out", "out_mode", "out_kind", "detail"};
static SEXP w_interval_interval_parse(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4, SEXP a5) {
    rm_ctx cx = {"interval_interval_parse", N_interval_interval_parse, 12, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    const uint8_t *v2; size_t v2n;
    if (rm_text(&cx, a1, 2, &v2, &v2n)) return cx.err;
    int64_t v4i; int32_t v4;
    if (rm_num(&cx, a2, 4, 32, &v4i)) return cx.err;
    v4 = (int32_t)v4i;
    int64_t v5i; int32_t v5;
    if (rm_num(&cx, a3, 5, 32, &v5i)) return cx.err;
    v5 = (int32_t)v5i;
    int64_t v6i; int64_t v6;
    if (rm_num(&cx, a4, 6, 64, &v6i)) return cx.err;
    v6 = (int64_t)v6i;
    int64_t v7i; int64_t v7;
    if (rm_num(&cx, a5, 7, 64, &v7i)) return cx.err;
    v7 = (int64_t)v7i;
    rm_datelogic_difference o8;
    int32_t o9;
    int32_t o10;
    int32_t st = rm_datelogic_interval_interval_parse(v0, v0n, v2, v2n, v4, v5, v6, v7, &o8, &o9, &o10, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    SEXP res = PROTECT(allocVector(VECSXP, 3));
    SET_VECTOR_ELT(res, 0, rm_out_diff(&o8));
    SET_VECTOR_ELT(res, 1, rm_out_num((int64_t)o9));
    SET_VECTOR_ELT(res, 2, rm_out_num((int64_t)o10));
    UNPROTECT(1);
    return res;
}

static const char *const N_interval_interval_parse_words[] = {"text", "text", "mode_word", "mode_word", "no_normalize", "kind", "day_seconds", "week_days", "settings", "out", "out_mode", "out_kind", "detail"};
static SEXP w_interval_interval_parse_words(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4, SEXP a5, SEXP a6) {
    rm_ctx cx = {"interval_interval_parse_words", N_interval_interval_parse_words, 13, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    const uint8_t *v2; size_t v2n;
    if (rm_text(&cx, a1, 2, &v2, &v2n)) return cx.err;
    int64_t v4i; int32_t v4;
    if (rm_num(&cx, a2, 4, 32, &v4i)) return cx.err;
    v4 = (int32_t)v4i;
    int64_t v5i; int32_t v5;
    if (rm_num(&cx, a3, 5, 32, &v5i)) return cx.err;
    v5 = (int32_t)v5i;
    int64_t v6i; int64_t v6;
    if (rm_num(&cx, a4, 6, 64, &v6i)) return cx.err;
    v6 = (int64_t)v6i;
    int64_t v7i; int64_t v7;
    if (rm_num(&cx, a5, 7, 64, &v7i)) return cx.err;
    v7 = (int64_t)v7i;
    void *v8;
    if (rm_handle(&cx, a6, 8, "settings", &v8)) return cx.err;
    rm_datelogic_difference o9;
    int32_t o10;
    int32_t o11;
    int32_t st = rm_datelogic_interval_interval_parse_words(v0, v0n, v2, v2n, v4, v5, v6, v7, v8, &o9, &o10, &o11, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    SEXP res = PROTECT(allocVector(VECSXP, 3));
    SET_VECTOR_ELT(res, 0, rm_out_diff(&o9));
    SET_VECTOR_ELT(res, 1, rm_out_num((int64_t)o10));
    SET_VECTOR_ELT(res, 2, rm_out_num((int64_t)o11));
    UNPROTECT(1);
    return res;
}

static const char *const N_date_set_datevalue_from_civil[] = {"zone", "zone", "fields", "prefer_dst", "out", "detail"};
static SEXP w_date_set_datevalue_from_civil(SEXP a0, SEXP a1, SEXP a2) {
    rm_ctx cx = {"date_set_datevalue_from_civil", N_date_set_datevalue_from_civil, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    rm_datelogic_datetime v2;
    if (rm_dt(&cx, a1, 2, &v2)) return cx.err;
    int64_t v3i; int32_t v3;
    if (rm_num(&cx, a2, 3, 32, &v3i)) return cx.err;
    v3 = (int32_t)v3i;
    void *o4;
    int32_t st = rm_datelogic_date_set_datevalue_from_civil(v0, v0n, &v2, v3, (rm_datelogic_datevalue **)&o4, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_handle(o4, "datevalue", fin_datevalue);
}

static const char *const N_date_set_datevalue_from_utc[] = {"zone", "zone", "utc", "out", "detail"};
static SEXP w_date_set_datevalue_from_utc(SEXP a0, SEXP a1) {
    rm_ctx cx = {"date_set_datevalue_from_utc", N_date_set_datevalue_from_utc, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    int64_t v2i; int64_t v2;
    if (rm_num(&cx, a1, 2, 64, &v2i)) return cx.err;
    v2 = (int64_t)v2i;
    void *o3;
    int32_t st = rm_datelogic_date_set_datevalue_from_utc(v0, v0n, v2, (rm_datelogic_datevalue **)&o3, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_handle(o3, "datevalue", fin_datevalue);
}

static const char *const N_date_set_datevalue_in_zone[] = {"handle", "zone", "zone", "out", "detail"};
static SEXP w_date_set_datevalue_in_zone(SEXP a0, SEXP a1) {
    rm_ctx cx = {"date_set_datevalue_in_zone", N_date_set_datevalue_in_zone, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "datevalue", &v0)) return cx.err;
    const uint8_t *v1; size_t v1n;
    if (rm_text(&cx, a1, 1, &v1, &v1n)) return cx.err;
    void *o3;
    int32_t st = rm_datelogic_date_set_datevalue_in_zone(v0, v1, v1n, (rm_datelogic_datevalue **)&o3, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_handle(o3, "datevalue", fin_datevalue);
}

static const char *const N_date_set_datevalue_with_field[] = {"handle", "field", "field", "value", "has_flag", "flag", "out", "detail"};
static SEXP w_date_set_datevalue_with_field(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4) {
    rm_ctx cx = {"date_set_datevalue_with_field", N_date_set_datevalue_with_field, 8, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "datevalue", &v0)) return cx.err;
    const uint8_t *v1; size_t v1n;
    if (rm_text(&cx, a1, 1, &v1, &v1n)) return cx.err;
    int64_t v3i; int64_t v3;
    if (rm_num(&cx, a2, 3, 64, &v3i)) return cx.err;
    v3 = (int64_t)v3i;
    int64_t v4i; int32_t v4;
    if (rm_num(&cx, a3, 4, 32, &v4i)) return cx.err;
    v4 = (int32_t)v4i;
    int64_t v5i; int64_t v5;
    if (rm_num(&cx, a4, 5, 64, &v5i)) return cx.err;
    v5 = (int64_t)v5i;
    void *o6;
    int32_t st = rm_datelogic_date_set_datevalue_with_field(v0, v1, v1n, v3, v4, v5, (rm_datelogic_datevalue **)&o6, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_handle(o6, "datevalue", fin_datevalue);
}

static const char *const N_date_set_datevalue_with_field_text[] = {"handle", "field", "field", "value", "has_flag", "flag", "out", "detail"};
static SEXP w_date_set_datevalue_with_field_text(SEXP a0, SEXP a1, SEXP a2, SEXP a3, SEXP a4) {
    rm_ctx cx = {"date_set_datevalue_with_field_text", N_date_set_datevalue_with_field_text, 8, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "datevalue", &v0)) return cx.err;
    const uint8_t *v1; size_t v1n;
    if (rm_text(&cx, a1, 1, &v1, &v1n)) return cx.err;
    int64_t v3i; int64_t v3;
    if (rm_num(&cx, a2, 3, 64, &v3i)) return cx.err;
    v3 = (int64_t)v3i;
    int64_t v4i; int32_t v4;
    if (rm_num(&cx, a3, 4, 32, &v4i)) return cx.err;
    v4 = (int32_t)v4i;
    int64_t v5i; int64_t v5;
    if (rm_num(&cx, a4, 5, 64, &v5i)) return cx.err;
    v5 = (int64_t)v5i;
    void *o6;
    int32_t st = rm_datelogic_date_set_datevalue_with_field_text(v0, v1, v1n, v3, v4, v5, (rm_datelogic_datevalue **)&o6, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_handle(o6, "datevalue", fin_datevalue);
}

static const char *const N_date_set_datevalue_free[] = {"handle", "detail"};
static SEXP w_date_set_datevalue_free(SEXP a0) {
    rm_ctx cx = {"date_set_datevalue_free", N_date_set_datevalue_free, 2, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *h;
    if (TYPEOF(a0) == EXTPTRSXP && R_ExternalPtrAddr(a0) == NULL) return R_NilValue;
    if (rm_handle(&cx, a0, 0, "datevalue", &h)) return cx.err;
    int32_t st = rm_datelogic_date_set_datevalue_free(h, &d);
    R_ClearExternalPtr(a0);
    if (st != 0) return rm_status(&cx, st, &d);
    return R_NilValue;
}

static const char *const N_date_set_datevalue_zone[] = {"handle", "buffer", "capacity", "needed", "detail"};
static SEXP w_date_set_datevalue_zone(SEXP a0) {
    rm_ctx cx = {"date_set_datevalue_zone", N_date_set_datevalue_zone, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "datevalue", &v0)) return cx.err;
    size_t cap = 256, needed = 0; uint8_t *o1 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_date_set_datevalue_zone(v0, o1, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o1 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_date_set_datevalue_zone(v0, o1, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o1, needed);
}

static const char *const N_date_set_datevalue_compact[] = {"handle", "buffer", "capacity", "needed", "detail"};
static SEXP w_date_set_datevalue_compact(SEXP a0) {
    rm_ctx cx = {"date_set_datevalue_compact", N_date_set_datevalue_compact, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "datevalue", &v0)) return cx.err;
    size_t cap = 256, needed = 0; uint8_t *o1 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_date_set_datevalue_compact(v0, o1, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o1 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_date_set_datevalue_compact(v0, o1, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o1, needed);
}

static const char *const N_date_set_datevalue_fields[] = {"handle", "out", "detail"};
static SEXP w_date_set_datevalue_fields(SEXP a0) {
    rm_ctx cx = {"date_set_datevalue_fields", N_date_set_datevalue_fields, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "datevalue", &v0)) return cx.err;
    rm_datelogic_datetime o1;
    int32_t st = rm_datelogic_date_set_datevalue_fields(v0, &o1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o1);
}

static const char *const N_date_set_datevalue_utc_fields[] = {"handle", "out", "detail"};
static SEXP w_date_set_datevalue_utc_fields(SEXP a0) {
    rm_ctx cx = {"date_set_datevalue_utc_fields", N_date_set_datevalue_utc_fields, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "datevalue", &v0)) return cx.err;
    rm_datelogic_datetime o1;
    int32_t st = rm_datelogic_date_set_datevalue_utc_fields(v0, &o1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o1);
}

static const char *const N_date_set_datevalue_epoch_seconds[] = {"handle", "out", "detail"};
static SEXP w_date_set_datevalue_epoch_seconds(SEXP a0) {
    rm_ctx cx = {"date_set_datevalue_epoch_seconds", N_date_set_datevalue_epoch_seconds, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "datevalue", &v0)) return cx.err;
    int64_t o1;
    int32_t st = rm_datelogic_date_set_datevalue_epoch_seconds(v0, &o1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o1);
}

static const char *const N_date_set_datevalue_fields_in[] = {"handle", "zone", "zone", "out", "detail"};
static SEXP w_date_set_datevalue_fields_in(SEXP a0, SEXP a1) {
    rm_ctx cx = {"date_set_datevalue_fields_in", N_date_set_datevalue_fields_in, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "datevalue", &v0)) return cx.err;
    const uint8_t *v1; size_t v1n;
    if (rm_text(&cx, a1, 1, &v1, &v1n)) return cx.err;
    rm_datelogic_datetime o3;
    int32_t st = rm_datelogic_date_set_datevalue_fields_in(v0, v1, v1n, &o3, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o3);
}

static const char *const N_business_calendar_new[] = {"settings", "now", "out", "detail"};
static SEXP w_business_calendar_new(SEXP a0, SEXP a1) {
    rm_ctx cx = {"business_calendar_new", N_business_calendar_new, 4, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "settings", &v0)) return cx.err;
    rm_datelogic_datetime v1;
    if (rm_dt(&cx, a1, 1, &v1)) return cx.err;
    void *o2;
    int32_t st = rm_datelogic_business_calendar_new(v0, &v1, (rm_datelogic_business_calendar **)&o2, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_handle(o2, "business_calendar", fin_business_calendar);
}

static const char *const N_business_calendar_free[] = {"handle", "detail"};
static SEXP w_business_calendar_free(SEXP a0) {
    rm_ctx cx = {"business_calendar_free", N_business_calendar_free, 2, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *h;
    if (TYPEOF(a0) == EXTPTRSXP && R_ExternalPtrAddr(a0) == NULL) return R_NilValue;
    if (rm_handle(&cx, a0, 0, "business_calendar", &h)) return cx.err;
    int32_t st = rm_datelogic_business_calendar_free(h, &d);
    R_ClearExternalPtr(a0);
    if (st != 0) return rm_status(&cx, st, &d);
    return R_NilValue;
}

static const char *const N_business_calendar_hours[] = {"handle", "start", "end", "detail"};
static SEXP w_business_calendar_hours(SEXP a0) {
    rm_ctx cx = {"business_calendar_hours", N_business_calendar_hours, 4, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "business_calendar", &v0)) return cx.err;
    int64_t o1;
    int64_t o2;
    int32_t st = rm_datelogic_business_calendar_hours(v0, &o1, &o2, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    SEXP res = PROTECT(allocVector(VECSXP, 2));
    SET_VECTOR_ELT(res, 0, rm_out_num((int64_t)o1));
    SET_VECTOR_ELT(res, 1, rm_out_num((int64_t)o2));
    UNPROTECT(1);
    return res;
}

static const char *const N_business_calendar_len[] = {"handle", "out", "detail"};
static SEXP w_business_calendar_len(SEXP a0) {
    rm_ctx cx = {"business_calendar_len", N_business_calendar_len, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "business_calendar", &v0)) return cx.err;
    int64_t o1;
    int32_t st = rm_datelogic_business_calendar_len(v0, &o1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o1);
}

static const char *const N_business_calendar_is_empty[] = {"handle", "out", "detail"};
static SEXP w_business_calendar_is_empty(SEXP a0) {
    rm_ctx cx = {"business_calendar_is_empty", N_business_calendar_is_empty, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "business_calendar", &v0)) return cx.err;
    int32_t o1;
    int32_t st = rm_datelogic_business_calendar_is_empty(v0, &o1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return ScalarLogical(o1 != 0);
}

static const char *const N_business_calendar_list[] = {"handle", "year", "buffer", "capacity", "needed", "detail"};
static SEXP w_business_calendar_list(SEXP a0, SEXP a1) {
    rm_ctx cx = {"business_calendar_list", N_business_calendar_list, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "business_calendar", &v0)) return cx.err;
    int64_t v1i; int64_t v1;
    if (rm_num(&cx, a1, 1, 64, &v1i)) return cx.err;
    v1 = (int64_t)v1i;
    size_t cap = 256, needed = 0; uint8_t *o2 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_business_calendar_list(v0, v1, o2, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o2 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_business_calendar_list(v0, v1, o2, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o2, needed);
}

static const char *const N_business_calendar_labels_on[] = {"handle", "value", "buffer", "capacity", "needed", "detail"};
static SEXP w_business_calendar_labels_on(SEXP a0, SEXP a1) {
    rm_ctx cx = {"business_calendar_labels_on", N_business_calendar_labels_on, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "business_calendar", &v0)) return cx.err;
    rm_datelogic_datetime v1;
    if (rm_dt(&cx, a1, 1, &v1)) return cx.err;
    size_t cap = 256, needed = 0; uint8_t *o2 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_business_calendar_labels_on(v0, &v1, o2, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o2 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_business_calendar_labels_on(v0, &v1, o2, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o2, needed);
}

static const char *const N_business_calendar_is_working_day[] = {"handle", "value", "out", "detail"};
static SEXP w_business_calendar_is_working_day(SEXP a0, SEXP a1) {
    rm_ctx cx = {"business_calendar_is_working_day", N_business_calendar_is_working_day, 4, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "business_calendar", &v0)) return cx.err;
    rm_datelogic_datetime v1;
    if (rm_dt(&cx, a1, 1, &v1)) return cx.err;
    int32_t o2;
    int32_t st = rm_datelogic_business_calendar_is_working_day(v0, &v1, &o2, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return ScalarLogical(o2 != 0);
}

static const char *const N_business_calendar_is_working_moment[] = {"handle", "value", "check_time", "out", "detail"};
static SEXP w_business_calendar_is_working_moment(SEXP a0, SEXP a1, SEXP a2) {
    rm_ctx cx = {"business_calendar_is_working_moment", N_business_calendar_is_working_moment, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "business_calendar", &v0)) return cx.err;
    rm_datelogic_datetime v1;
    if (rm_dt(&cx, a1, 1, &v1)) return cx.err;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    int32_t o3;
    int32_t st = rm_datelogic_business_calendar_is_working_moment(v0, &v1, v2, &o3, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return ScalarLogical(o3 != 0);
}

static const char *const N_business_calendar_next[] = {"handle", "value", "offset", "check_time", "out", "detail"};
static SEXP w_business_calendar_next(SEXP a0, SEXP a1, SEXP a2, SEXP a3) {
    rm_ctx cx = {"business_calendar_next", N_business_calendar_next, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "business_calendar", &v0)) return cx.err;
    rm_datelogic_datetime v1;
    if (rm_dt(&cx, a1, 1, &v1)) return cx.err;
    int64_t v2i; uint32_t v2;
    if (rm_num(&cx, a2, 2, 33, &v2i)) return cx.err;
    v2 = (uint32_t)v2i;
    int64_t v3i; int32_t v3;
    if (rm_num(&cx, a3, 3, 32, &v3i)) return cx.err;
    v3 = (int32_t)v3i;
    rm_datelogic_datetime o4;
    int32_t st = rm_datelogic_business_calendar_next(v0, &v1, v2, v3, &o4, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o4);
}

static const char *const N_business_calendar_previous[] = {"handle", "value", "offset", "check_time", "out", "detail"};
static SEXP w_business_calendar_previous(SEXP a0, SEXP a1, SEXP a2, SEXP a3) {
    rm_ctx cx = {"business_calendar_previous", N_business_calendar_previous, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "business_calendar", &v0)) return cx.err;
    rm_datelogic_datetime v1;
    if (rm_dt(&cx, a1, 1, &v1)) return cx.err;
    int64_t v2i; uint32_t v2;
    if (rm_num(&cx, a2, 2, 33, &v2i)) return cx.err;
    v2 = (uint32_t)v2i;
    int64_t v3i; int32_t v3;
    if (rm_num(&cx, a3, 3, 32, &v3i)) return cx.err;
    v3 = (int32_t)v3i;
    rm_datelogic_datetime o4;
    int32_t st = rm_datelogic_business_calendar_previous(v0, &v1, v2, v3, &o4, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o4);
}

static const char *const N_business_calendar_nearest[] = {"handle", "value", "later", "out", "detail"};
static SEXP w_business_calendar_nearest(SEXP a0, SEXP a1, SEXP a2) {
    rm_ctx cx = {"business_calendar_nearest", N_business_calendar_nearest, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "business_calendar", &v0)) return cx.err;
    rm_datelogic_datetime v1;
    if (rm_dt(&cx, a1, 1, &v1)) return cx.err;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    rm_datelogic_datetime o3;
    int32_t st = rm_datelogic_business_calendar_nearest(v0, &v1, v2, &o3, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o3);
}

static const char *const N_error_error_from_code[] = {"code", "code", "out", "detail"};
static SEXP w_error_error_from_code(SEXP a0) {
    rm_ctx cx = {"error_error_from_code", N_error_error_from_code, 4, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    int32_t o2;
    int32_t st = rm_datelogic_error_error_from_code(v0, v0n, &o2, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o2);
}

static const char *const N_encoding_is_known[] = {"name", "name", "out", "detail"};
static SEXP w_encoding_is_known(SEXP a0) {
    rm_ctx cx = {"encoding_is_known", N_encoding_is_known, 4, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    int32_t o2;
    int32_t st = rm_datelogic_encoding_is_known(v0, v0n, &o2, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return ScalarLogical(o2 != 0);
}

static const char *const N_encoding_decode[] = {"name", "name", "bytes", "bytes", "buffer", "capacity", "needed", "detail"};
static SEXP w_encoding_decode(SEXP a0, SEXP a1) {
    rm_ctx cx = {"encoding_decode", N_encoding_decode, 8, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    const uint8_t *v2; size_t v2n;
    if (rm_text(&cx, a1, 2, &v2, &v2n)) return cx.err;
    size_t cap = 256, needed = 0; uint8_t *o4 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_encoding_decode(v0, v0n, v2, v2n, o4, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o4 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_encoding_decode(v0, v0n, v2, v2n, o4, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o4, needed);
}

static const char *const N_encoding_auto_candidates[] = {"language", "language", "buffer", "capacity", "needed", "detail"};
static SEXP w_encoding_auto_candidates(SEXP a0) {
    rm_ctx cx = {"encoding_auto_candidates", N_encoding_auto_candidates, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    size_t cap = 256, needed = 0; uint8_t *o2 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_encoding_auto_candidates(v0, v0n, o2, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o2 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_encoding_auto_candidates(v0, v0n, o2, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o2, needed);
}

static const char *const N_language_wordtable_month_of[] = {"language", "language", "word", "word", "out", "detail"};
static SEXP w_language_wordtable_month_of(SEXP a0, SEXP a1) {
    rm_ctx cx = {"language_wordtable_month_of", N_language_wordtable_month_of, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    const uint8_t *v2; size_t v2n;
    if (rm_text(&cx, a1, 2, &v2, &v2n)) return cx.err;
    int64_t o4;
    int32_t st = rm_datelogic_language_wordtable_month_of(v0, v0n, v2, v2n, &o4, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o4);
}

static const char *const N_language_wordtable_weekday_of[] = {"language", "language", "word", "word", "out", "detail"};
static SEXP w_language_wordtable_weekday_of(SEXP a0, SEXP a1) {
    rm_ctx cx = {"language_wordtable_weekday_of", N_language_wordtable_weekday_of, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    const uint8_t *v2; size_t v2n;
    if (rm_text(&cx, a1, 2, &v2, &v2n)) return cx.err;
    int64_t o4;
    int32_t st = rm_datelogic_language_wordtable_weekday_of(v0, v0n, v2, v2n, &o4, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o4);
}

static const char *const N_language_wordtable_ordinal[] = {"language", "language", "number", "buffer", "capacity", "needed", "detail"};
static SEXP w_language_wordtable_ordinal(SEXP a0, SEXP a1) {
    rm_ctx cx = {"language_wordtable_ordinal", N_language_wordtable_ordinal, 7, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    int64_t v2i; int64_t v2;
    if (rm_num(&cx, a1, 2, 64, &v2i)) return cx.err;
    v2 = (int64_t)v2i;
    size_t cap = 256, needed = 0; uint8_t *o3 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_language_wordtable_ordinal(v0, v0n, v2, o3, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o3 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_language_wordtable_ordinal(v0, v0n, v2, o3, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o3, needed);
}

static const char *const N_language_wordtable_to_english[] = {"language", "language", "text", "text", "names", "buffer", "capacity", "needed", "detail"};
static SEXP w_language_wordtable_to_english(SEXP a0, SEXP a1, SEXP a2) {
    rm_ctx cx = {"language_wordtable_to_english", N_language_wordtable_to_english, 9, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    const uint8_t *v2; size_t v2n;
    if (rm_text(&cx, a1, 2, &v2, &v2n)) return cx.err;
    int64_t v4i; int32_t v4;
    if (rm_num(&cx, a2, 4, 32, &v4i)) return cx.err;
    v4 = (int32_t)v4i;
    size_t cap = 256, needed = 0; uint8_t *o5 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_language_wordtable_to_english(v0, v0n, v2, v2n, v4, o5, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o5 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_language_wordtable_to_english(v0, v0n, v2, v2n, v4, o5, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o5, needed);
}

static const char *const N_navigation_weekday_from_text[] = {"language", "language", "text", "text", "out", "detail"};
static SEXP w_navigation_weekday_from_text(SEXP a0, SEXP a1) {
    rm_ctx cx = {"navigation_weekday_from_text", N_navigation_weekday_from_text, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    const uint8_t *v2; size_t v2n;
    if (rm_text(&cx, a1, 2, &v2, &v2n)) return cx.err;
    int64_t o4;
    int32_t st = rm_datelogic_navigation_weekday_from_text(v0, v0n, v2, v2n, &o4, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o4);
}

static const char *const N_navigation_utc_seconds[] = {"zone", "zone", "local", "out", "detail"};
static SEXP w_navigation_utc_seconds(SEXP a0, SEXP a1) {
    rm_ctx cx = {"navigation_utc_seconds", N_navigation_utc_seconds, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    rm_datelogic_datetime v2;
    if (rm_dt(&cx, a1, 2, &v2)) return cx.err;
    int64_t o3;
    int32_t st = rm_datelogic_navigation_utc_seconds(v0, v0n, &v2, &o3, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o3);
}

static const char *const N_supplied_date_text_flags[] = {"text", "text", "out", "detail"};
static SEXP w_supplied_date_text_flags(SEXP a0) {
    rm_ctx cx = {"supplied_date_text_flags", N_supplied_date_text_flags, 4, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    int32_t o2;
    int32_t st = rm_datelogic_supplied_date_text_flags(v0, v0n, &o2, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o2);
}

static const char *const N_supplied_time_text_flags[] = {"text", "text", "out", "detail"};
static SEXP w_supplied_time_text_flags(SEXP a0) {
    rm_ctx cx = {"supplied_time_text_flags", N_supplied_time_text_flags, 4, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    int32_t o2;
    int32_t st = rm_datelogic_supplied_time_text_flags(v0, v0n, &o2, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o2);
}

static const char *const N_parse_short_year[] = {"two_digits", "rule_kind", "rule_n", "current_year", "out", "detail"};
static SEXP w_parse_short_year(SEXP a0, SEXP a1, SEXP a2, SEXP a3) {
    rm_ctx cx = {"parse_short_year", N_parse_short_year, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int64_t v0;
    if (rm_num(&cx, a0, 0, 64, &v0i)) return cx.err;
    v0 = (int64_t)v0i;
    int64_t v1i; int32_t v1;
    if (rm_num(&cx, a1, 1, 32, &v1i)) return cx.err;
    v1 = (int32_t)v1i;
    int64_t v2i; int32_t v2;
    if (rm_num(&cx, a2, 2, 32, &v2i)) return cx.err;
    v2 = (int32_t)v2i;
    int64_t v3i; int64_t v3;
    if (rm_num(&cx, a3, 3, 64, &v3i)) return cx.err;
    v3 = (int64_t)v3i;
    int64_t o4;
    int32_t st = rm_datelogic_parse_short_year(v0, v1, v2, v3, &o4, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o4);
}

static const char *const N_parse_parse_iso_date[] = {"text", "text", "today", "rule_kind", "rule_n", "out", "detail"};
static SEXP w_parse_parse_iso_date(SEXP a0, SEXP a1, SEXP a2, SEXP a3) {
    rm_ctx cx = {"parse_parse_iso_date", N_parse_parse_iso_date, 7, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    rm_datelogic_datetime v2;
    if (rm_dt(&cx, a1, 2, &v2)) return cx.err;
    int64_t v3i; int32_t v3;
    if (rm_num(&cx, a2, 3, 32, &v3i)) return cx.err;
    v3 = (int32_t)v3i;
    int64_t v4i; int32_t v4;
    if (rm_num(&cx, a3, 4, 32, &v4i)) return cx.err;
    v4 = (int32_t)v4i;
    rm_datelogic_datetime o5;
    int32_t st = rm_datelogic_parse_parse_iso_date(v0, v0n, &v2, v3, v4, &o5, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o5);
}

static const char *const N_parse_text_read_time_text[] = {"text", "text", "out", "detail"};
static SEXP w_parse_text_read_time_text(SEXP a0) {
    rm_ctx cx = {"parse_text_read_time_text", N_parse_text_read_time_text, 4, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    int64_t o2;
    int32_t st = rm_datelogic_parse_text_read_time_text(v0, v0n, &o2, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o2);
}

static const char *const N_pattern_parse_with_pattern[] = {"handle", "pattern", "pattern", "text", "text", "out_utc", "out_offset", "detail"};
static SEXP w_pattern_parse_with_pattern(SEXP a0, SEXP a1, SEXP a2) {
    rm_ctx cx = {"pattern_parse_with_pattern", N_pattern_parse_with_pattern, 8, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "settings", &v0)) return cx.err;
    const uint8_t *v1; size_t v1n;
    if (rm_text(&cx, a1, 1, &v1, &v1n)) return cx.err;
    const uint8_t *v3; size_t v3n;
    if (rm_text(&cx, a2, 3, &v3, &v3n)) return cx.err;
    int64_t o5;
    int64_t o6;
    int32_t st = rm_datelogic_pattern_parse_with_pattern(v0, v1, v1n, v3, v3n, &o5, &o6, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    SEXP res = PROTECT(allocVector(VECSXP, 2));
    SET_VECTOR_ELT(res, 0, rm_out_num((int64_t)o5));
    SET_VECTOR_ELT(res, 1, rm_out_num((int64_t)o6));
    UNPROTECT(1);
    return res;
}

static const char *const N_recurrence_recurrence_frequency_text[] = {"handle", "buffer", "capacity", "needed", "detail"};
static SEXP w_recurrence_recurrence_frequency_text(SEXP a0) {
    rm_ctx cx = {"recurrence_recurrence_frequency_text", N_recurrence_recurrence_frequency_text, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "recurrence", &v0)) return cx.err;
    size_t cap = 256, needed = 0; uint8_t *o1 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_recurrence_recurrence_frequency_text(v0, o1, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o1 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_recurrence_recurrence_frequency_text(v0, o1, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o1, needed);
}

static const char *const N_recurrence_recurrence_describe[] = {"handle", "buffer", "capacity", "needed", "detail"};
static SEXP w_recurrence_recurrence_describe(SEXP a0) {
    rm_ctx cx = {"recurrence_recurrence_describe", N_recurrence_recurrence_describe, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "recurrence", &v0)) return cx.err;
    size_t cap = 256, needed = 0; uint8_t *o1 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_recurrence_recurrence_describe(v0, o1, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o1 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_recurrence_recurrence_describe(v0, o1, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o1, needed);
}

static const char *const N_recurrence_recurrence_modifier_text[] = {"handle", "buffer", "capacity", "needed", "detail"};
static SEXP w_recurrence_recurrence_modifier_text(SEXP a0) {
    rm_ctx cx = {"recurrence_recurrence_modifier_text", N_recurrence_recurrence_modifier_text, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "recurrence", &v0)) return cx.err;
    size_t cap = 256, needed = 0; uint8_t *o1 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_recurrence_recurrence_modifier_text(v0, o1, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o1 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_recurrence_recurrence_modifier_text(v0, o1, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o1, needed);
}

static const char *const N_recurrence_recurrence_nth[] = {"handle", "settings", "now", "n", "out", "found", "detail"};
static SEXP w_recurrence_recurrence_nth(SEXP a0, SEXP a1, SEXP a2, SEXP a3) {
    rm_ctx cx = {"recurrence_recurrence_nth", N_recurrence_recurrence_nth, 7, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "recurrence", &v0)) return cx.err;
    void *v1;
    if (rm_handle(&cx, a1, 1, "settings", &v1)) return cx.err;
    rm_datelogic_datetime v2;
    if (rm_dt(&cx, a2, 2, &v2)) return cx.err;
    int64_t v3i; int64_t v3;
    if (rm_num(&cx, a3, 3, 64, &v3i)) return cx.err;
    v3 = (int64_t)v3i;
    rm_datelogic_datetime o4;
    int32_t o5;
    int32_t st = rm_datelogic_recurrence_recurrence_nth(v0, v1, &v2, v3, &o4, &o5, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    SEXP res = PROTECT(allocVector(VECSXP, 2));
    SET_VECTOR_ELT(res, 0, rm_out_dt(&o4));
    SET_VECTOR_ELT(res, 1, ScalarLogical(o5 != 0));
    UNPROTECT(1);
    return res;
}

static const char *const N_recurrence_frequency_parse[] = {"text", "text", "detail"};
static SEXP w_recurrence_frequency_parse(SEXP a0) {
    rm_ctx cx = {"recurrence_frequency_parse", N_recurrence_frequency_parse, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    int32_t st = rm_datelogic_recurrence_frequency_parse(v0, v0n, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return R_NilValue;
}

static const char *const N_recurrence_frequency_text[] = {"text", "text", "buffer", "capacity", "needed", "detail"};
static SEXP w_recurrence_frequency_text(SEXP a0) {
    rm_ctx cx = {"recurrence_frequency_text", N_recurrence_frequency_text, 6, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    size_t cap = 256, needed = 0; uint8_t *o2 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_recurrence_frequency_text(v0, v0n, o2, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o2 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_recurrence_frequency_text(v0, v0n, o2, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o2, needed);
}

static const char *const N_recurrence_frequency_is_fixed_date[] = {"text", "text", "out", "detail"};
static SEXP w_recurrence_frequency_is_fixed_date(SEXP a0) {
    rm_ctx cx = {"recurrence_frequency_is_fixed_date", N_recurrence_frequency_is_fixed_date, 4, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    const uint8_t *v0; size_t v0n;
    if (rm_text(&cx, a0, 0, &v0, &v0n)) return cx.err;
    int32_t o2;
    int32_t st = rm_datelogic_recurrence_frequency_is_fixed_date(v0, v0n, &o2, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return ScalarLogical(o2 != 0);
}

static const char *const N_recurrence_shown[] = {"value", "buffer", "capacity", "needed", "detail"};
static SEXP w_recurrence_shown(SEXP a0) {
    rm_ctx cx = {"recurrence_shown", N_recurrence_shown, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_datetime v0;
    if (rm_dt(&cx, a0, 0, &v0)) return cx.err;
    size_t cap = 256, needed = 0; uint8_t *o1 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_recurrence_shown(&v0, o1, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o1 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_recurrence_shown(&v0, o1, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o1, needed);
}

static const char *const N_settings_context_get[] = {"handle", "name", "name", "buffer", "capacity", "needed", "detail"};
static SEXP w_settings_context_get(SEXP a0, SEXP a1) {
    rm_ctx cx = {"settings_context_get", N_settings_context_get, 7, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "settings", &v0)) return cx.err;
    const uint8_t *v1; size_t v1n;
    if (rm_text(&cx, a1, 1, &v1, &v1n)) return cx.err;
    size_t cap = 256, needed = 0; uint8_t *o3 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_settings_context_get(v0, v1, v1n, o3, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o3 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_settings_context_get(v0, v1, v1n, o3, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o3, needed);
}

static const char *const N_settings_context_first_weekday[] = {"handle", "out", "detail"};
static SEXP w_settings_context_first_weekday(SEXP a0) {
    rm_ctx cx = {"settings_context_first_weekday", N_settings_context_first_weekday, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "settings", &v0)) return cx.err;
    int32_t o1;
    int32_t st = rm_datelogic_settings_context_first_weekday(v0, &o1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o1);
}

static const char *const N_settings_context_us_order[] = {"handle", "out", "detail"};
static SEXP w_settings_context_us_order(SEXP a0) {
    rm_ctx cx = {"settings_context_us_order", N_settings_context_us_order, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "settings", &v0)) return cx.err;
    int32_t o1;
    int32_t st = rm_datelogic_settings_context_us_order(v0, &o1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return ScalarLogical(o1 != 0);
}

static const char *const N_settings_context_all_hours[] = {"handle", "out", "detail"};
static SEXP w_settings_context_all_hours(SEXP a0) {
    rm_ctx cx = {"settings_context_all_hours", N_settings_context_all_hours, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "settings", &v0)) return cx.err;
    int32_t o1;
    int32_t st = rm_datelogic_settings_context_all_hours(v0, &o1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return ScalarLogical(o1 != 0);
}

static const char *const N_settings_context_nearest_prefers_later[] = {"handle", "out", "detail"};
static SEXP w_settings_context_nearest_prefers_later(SEXP a0) {
    rm_ctx cx = {"settings_context_nearest_prefers_later", N_settings_context_nearest_prefers_later, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    void *v0;
    if (rm_handle(&cx, a0, 0, "settings", &v0)) return cx.err;
    int32_t o1;
    int32_t st = rm_datelogic_settings_context_nearest_prefers_later(v0, &o1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return ScalarLogical(o1 != 0);
}

static const char *const N_zone_events_seconds_of[] = {"value", "out", "detail"};
static SEXP w_zone_events_seconds_of(SEXP a0) {
    rm_ctx cx = {"zone_events_seconds_of", N_zone_events_seconds_of, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_datetime v0;
    if (rm_dt(&cx, a0, 0, &v0)) return cx.err;
    int64_t o1;
    int32_t st = rm_datelogic_zone_events_seconds_of(&v0, &o1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_num((int64_t)o1);
}

static const char *const N_zone_events_fields_from[] = {"seconds", "out", "detail"};
static SEXP w_zone_events_fields_from(SEXP a0) {
    rm_ctx cx = {"zone_events_fields_from", N_zone_events_fields_from, 3, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    int64_t v0i; int64_t v0;
    if (rm_num(&cx, a0, 0, 64, &v0i)) return cx.err;
    v0 = (int64_t)v0i;
    rm_datelogic_datetime o1;
    int32_t st = rm_datelogic_zone_events_fields_from(v0, &o1, &d);
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_dt(&o1);
}

static const char *const N_text_session_shown[] = {"value", "buffer", "capacity", "needed", "detail"};
static SEXP w_text_session_shown(SEXP a0) {
    rm_ctx cx = {"text_session_shown", N_text_session_shown, 5, R_NilValue};
    rm_datelogic_detail d = {0, -1, 0};
    rm_datelogic_datetime v0;
    if (rm_dt(&cx, a0, 0, &v0)) return cx.err;
    size_t cap = 256, needed = 0; uint8_t *o1 = (uint8_t *)R_alloc(cap, 1);
    int32_t st = rm_datelogic_text_session_shown(&v0, o1, cap, &needed, &d);
    if (st == RM_DATELOGIC_BUFFER_TOO_SMALL && needed) {
        cap = needed; o1 = (uint8_t *)R_alloc(cap, 1); needed = 0; d.argument = -1;
        st = rm_datelogic_text_session_shown(&v0, o1, cap, &needed, &d);
    }
    if (st != 0) return rm_status(&cx, st, &d);
    return rm_out_text(o1, needed);
}

static const R_CallMethodDef CALLS[] = {
    {"C_calendar_is_leap_year", (DL_FUNC)&w_calendar_is_leap_year, 1},
    {"C_calendar_days_in_year", (DL_FUNC)&w_calendar_days_in_year, 1},
    {"C_calendar_days_in_month", (DL_FUNC)&w_calendar_days_in_month, 2},
    {"C_calendar_day_number", (DL_FUNC)&w_calendar_day_number, 3},
    {"C_calendar_date_of_day_number", (DL_FUNC)&w_calendar_date_of_day_number, 1},
    {"C_calendar_days_in_all_months", (DL_FUNC)&w_calendar_days_in_all_months, 1},
    {"C_calendar_expand_short_year", (DL_FUNC)&w_calendar_expand_short_year, 2},
    {"C_calendar_date_of_ordinal", (DL_FUNC)&w_calendar_date_of_ordinal, 2},
    {"C_calendar_nth_weekday", (DL_FUNC)&w_calendar_nth_weekday, 4},
    {"C_calendar_weekday", (DL_FUNC)&w_calendar_weekday, 3},
    {"C_calendar_epoch_seconds", (DL_FUNC)&w_calendar_epoch_seconds, 1},
    {"C_calendar_civil_from_epoch", (DL_FUNC)&w_calendar_civil_from_epoch, 1},
    {"C_calendar_is_valid_date_time", (DL_FUNC)&w_calendar_is_valid_date_time, 1},
    {"C_calendar_is_valid_clock", (DL_FUNC)&w_calendar_is_valid_clock, 3},
    {"C_calendar_day_of_year", (DL_FUNC)&w_calendar_day_of_year, 3},
    {"C_compare_compare_fields", (DL_FUNC)&w_compare_compare_fields, 2},
    {"C_week_weeks_in_year", (DL_FUNC)&w_week_weeks_in_year, 4},
    {"C_week_week_pair", (DL_FUNC)&w_week_week_pair, 6},
    {"C_week_week_start", (DL_FUNC)&w_week_week_start, 5},
    {"C_arithmetic_add_fields", (DL_FUNC)&w_arithmetic_add_fields, 3},
    {"C_instant_parse_shown_utc", (DL_FUNC)&w_instant_parse_shown_utc, 1},
    {"C_instant_format_shown_utc", (DL_FUNC)&w_instant_format_shown_utc, 1},
    {"C_settings_context_new", (DL_FUNC)&w_settings_context_new, 0},
    {"C_settings_context_free", (DL_FUNC)&w_settings_context_free, 1},
    {"C_settings_set_language", (DL_FUNC)&w_settings_set_language, 2},
    {"C_settings_set_date_order", (DL_FUNC)&w_settings_set_date_order, 2},
    {"C_settings_context_add_holiday", (DL_FUNC)&w_settings_context_add_holiday, 3},
    {"C_settings_set_working_day", (DL_FUNC)&w_settings_set_working_day, 3},
    {"C_parse_parse_date_text", (DL_FUNC)&w_parse_parse_date_text, 3},
    {"C_format_render", (DL_FUNC)&w_format_render, 3},
    {"C_working_step", (DL_FUNC)&w_working_step, 4},
    {"C_recurrence_recurrence_new", (DL_FUNC)&w_recurrence_recurrence_new, 0},
    {"C_recurrence_recurrence_free", (DL_FUNC)&w_recurrence_recurrence_free, 1},
    {"C_recurrence_recurrence_set_frequency", (DL_FUNC)&w_recurrence_recurrence_set_frequency, 4},
    {"C_recurrence_set_anchor", (DL_FUNC)&w_recurrence_set_anchor, 2},
    {"C_recurrence_set_lower", (DL_FUNC)&w_recurrence_set_lower, 2},
    {"C_recurrence_set_upper", (DL_FUNC)&w_recurrence_set_upper, 2},
    {"C_recurrence_recurrence_dates", (DL_FUNC)&w_recurrence_recurrence_dates, 5},
    {"C_working_is_working_time", (DL_FUNC)&w_working_is_working_time, 2},
    {"C_working_nearest", (DL_FUNC)&w_working_nearest, 3},
    {"C_business_arith_add_business_in", (DL_FUNC)&w_business_arith_add_business_in, 8},
    {"C_business_arith_invert_business_in", (DL_FUNC)&w_business_arith_invert_business_in, 7},
    {"C_edge_calendar_civil_fields", (DL_FUNC)&w_edge_calendar_civil_fields, 1},
    {"C_edge_calendar_weekday_name", (DL_FUNC)&w_edge_calendar_weekday_name, 1},
    {"C_edge_calendar_weekday_number", (DL_FUNC)&w_edge_calendar_weekday_number, 1},
    {"C_edge_calendar_shown", (DL_FUNC)&w_edge_calendar_shown, 2},
    {"C_edge_calendar_ordinal_date", (DL_FUNC)&w_edge_calendar_ordinal_date, 2},
    {"C_edge_calendar_numbered_day", (DL_FUNC)&w_edge_calendar_numbered_day, 1},
    {"C_edge_calendar_numbered_weekday", (DL_FUNC)&w_edge_calendar_numbered_weekday, 4},
    {"C_edge_calendar_week_text", (DL_FUNC)&w_edge_calendar_week_text, 4},
    {"C_edge_calendar_week_start_fields", (DL_FUNC)&w_edge_calendar_week_start_fields, 5},
    {"C_week_weekonerule_parse", (DL_FUNC)&w_week_weekonerule_parse, 1},
    {"C_week_weekrules_week_year_start_number", (DL_FUNC)&w_week_weekrules_week_year_start_number, 4},
    {"C_week_weekrules_week_year_start", (DL_FUNC)&w_week_weekrules_week_year_start, 4},
    {"C_week_weekrules_week_in_calendar_year", (DL_FUNC)&w_week_weekrules_week_in_calendar_year, 6},
    {"C_arithmetic_add_interval", (DL_FUNC)&w_arithmetic_add_interval, 4},
    {"C_arithmetic_invert_interval", (DL_FUNC)&w_arithmetic_invert_interval, 3},
    {"C_arithmetic_add_business", (DL_FUNC)&w_arithmetic_add_business, 7},
    {"C_arithmetic_invert_business", (DL_FUNC)&w_arithmetic_invert_business, 6},
    {"C_arithmetic_calcmode_from_name", (DL_FUNC)&w_arithmetic_calcmode_from_name, 1},
    {"C_arithmetic_difference", (DL_FUNC)&w_arithmetic_difference, 6},
    {"C_arithmetic_check_size", (DL_FUNC)&w_arithmetic_check_size, 2},
    {"C_arithmetic_range_interrupts", (DL_FUNC)&w_arithmetic_range_interrupts, 3},
    {"C_arithmetic_civil", (DL_FUNC)&w_arithmetic_civil, 4},
    {"C_compare_compare_durations", (DL_FUNC)&w_compare_compare_durations, 6},
    {"C_compare_compare_texts", (DL_FUNC)&w_compare_compare_texts, 3},
    {"C_interval_calc_from_name", (DL_FUNC)&w_interval_calc_from_name, 1},
    {"C_interval_mode_name", (DL_FUNC)&w_interval_mode_name, 1},
    {"C_interval_kind_name", (DL_FUNC)&w_interval_kind_name, 1},
    {"C_interval_kind_from_name", (DL_FUNC)&w_interval_kind_from_name, 1},
    {"C_interval_interval_field_text", (DL_FUNC)&w_interval_interval_field_text, 3},
    {"C_interval_interval_text", (DL_FUNC)&w_interval_interval_text, 3},
    {"C_interval_interval_text_carry", (DL_FUNC)&w_interval_interval_text_carry, 3},
    {"C_interval_interval_normalized", (DL_FUNC)&w_interval_interval_normalized, 5},
    {"C_interval_interval_length_seconds", (DL_FUNC)&w_interval_interval_length_seconds, 5},
    {"C_interval_interval_convert", (DL_FUNC)&w_interval_interval_convert, 6},
    {"C_interval_interval_combine", (DL_FUNC)&w_interval_interval_combine, 8},
    {"C_interval_interval_compare", (DL_FUNC)&w_interval_interval_compare, 6},
    {"C_interval_interval_render", (DL_FUNC)&w_interval_interval_render, 6},
    {"C_interval_interval_render_with", (DL_FUNC)&w_interval_interval_render_with, 8},
    {"C_interval_interval_parse", (DL_FUNC)&w_interval_interval_parse, 6},
    {"C_interval_interval_parse_words", (DL_FUNC)&w_interval_interval_parse_words, 7},
    {"C_date_set_datevalue_from_civil", (DL_FUNC)&w_date_set_datevalue_from_civil, 3},
    {"C_date_set_datevalue_from_utc", (DL_FUNC)&w_date_set_datevalue_from_utc, 2},
    {"C_date_set_datevalue_in_zone", (DL_FUNC)&w_date_set_datevalue_in_zone, 2},
    {"C_date_set_datevalue_with_field", (DL_FUNC)&w_date_set_datevalue_with_field, 5},
    {"C_date_set_datevalue_with_field_text", (DL_FUNC)&w_date_set_datevalue_with_field_text, 5},
    {"C_date_set_datevalue_free", (DL_FUNC)&w_date_set_datevalue_free, 1},
    {"C_date_set_datevalue_zone", (DL_FUNC)&w_date_set_datevalue_zone, 1},
    {"C_date_set_datevalue_compact", (DL_FUNC)&w_date_set_datevalue_compact, 1},
    {"C_date_set_datevalue_fields", (DL_FUNC)&w_date_set_datevalue_fields, 1},
    {"C_date_set_datevalue_utc_fields", (DL_FUNC)&w_date_set_datevalue_utc_fields, 1},
    {"C_date_set_datevalue_epoch_seconds", (DL_FUNC)&w_date_set_datevalue_epoch_seconds, 1},
    {"C_date_set_datevalue_fields_in", (DL_FUNC)&w_date_set_datevalue_fields_in, 2},
    {"C_business_calendar_new", (DL_FUNC)&w_business_calendar_new, 2},
    {"C_business_calendar_free", (DL_FUNC)&w_business_calendar_free, 1},
    {"C_business_calendar_hours", (DL_FUNC)&w_business_calendar_hours, 1},
    {"C_business_calendar_len", (DL_FUNC)&w_business_calendar_len, 1},
    {"C_business_calendar_is_empty", (DL_FUNC)&w_business_calendar_is_empty, 1},
    {"C_business_calendar_list", (DL_FUNC)&w_business_calendar_list, 2},
    {"C_business_calendar_labels_on", (DL_FUNC)&w_business_calendar_labels_on, 2},
    {"C_business_calendar_is_working_day", (DL_FUNC)&w_business_calendar_is_working_day, 2},
    {"C_business_calendar_is_working_moment", (DL_FUNC)&w_business_calendar_is_working_moment, 3},
    {"C_business_calendar_next", (DL_FUNC)&w_business_calendar_next, 4},
    {"C_business_calendar_previous", (DL_FUNC)&w_business_calendar_previous, 4},
    {"C_business_calendar_nearest", (DL_FUNC)&w_business_calendar_nearest, 3},
    {"C_error_error_from_code", (DL_FUNC)&w_error_error_from_code, 1},
    {"C_encoding_is_known", (DL_FUNC)&w_encoding_is_known, 1},
    {"C_encoding_decode", (DL_FUNC)&w_encoding_decode, 2},
    {"C_encoding_auto_candidates", (DL_FUNC)&w_encoding_auto_candidates, 1},
    {"C_language_wordtable_month_of", (DL_FUNC)&w_language_wordtable_month_of, 2},
    {"C_language_wordtable_weekday_of", (DL_FUNC)&w_language_wordtable_weekday_of, 2},
    {"C_language_wordtable_ordinal", (DL_FUNC)&w_language_wordtable_ordinal, 2},
    {"C_language_wordtable_to_english", (DL_FUNC)&w_language_wordtable_to_english, 3},
    {"C_navigation_weekday_from_text", (DL_FUNC)&w_navigation_weekday_from_text, 2},
    {"C_navigation_utc_seconds", (DL_FUNC)&w_navigation_utc_seconds, 2},
    {"C_supplied_date_text_flags", (DL_FUNC)&w_supplied_date_text_flags, 1},
    {"C_supplied_time_text_flags", (DL_FUNC)&w_supplied_time_text_flags, 1},
    {"C_parse_short_year", (DL_FUNC)&w_parse_short_year, 4},
    {"C_parse_parse_iso_date", (DL_FUNC)&w_parse_parse_iso_date, 4},
    {"C_parse_text_read_time_text", (DL_FUNC)&w_parse_text_read_time_text, 1},
    {"C_pattern_parse_with_pattern", (DL_FUNC)&w_pattern_parse_with_pattern, 3},
    {"C_recurrence_recurrence_frequency_text", (DL_FUNC)&w_recurrence_recurrence_frequency_text, 1},
    {"C_recurrence_recurrence_describe", (DL_FUNC)&w_recurrence_recurrence_describe, 1},
    {"C_recurrence_recurrence_modifier_text", (DL_FUNC)&w_recurrence_recurrence_modifier_text, 1},
    {"C_recurrence_recurrence_nth", (DL_FUNC)&w_recurrence_recurrence_nth, 4},
    {"C_recurrence_frequency_parse", (DL_FUNC)&w_recurrence_frequency_parse, 1},
    {"C_recurrence_frequency_text", (DL_FUNC)&w_recurrence_frequency_text, 1},
    {"C_recurrence_frequency_is_fixed_date", (DL_FUNC)&w_recurrence_frequency_is_fixed_date, 1},
    {"C_recurrence_shown", (DL_FUNC)&w_recurrence_shown, 1},
    {"C_settings_context_get", (DL_FUNC)&w_settings_context_get, 2},
    {"C_settings_context_first_weekday", (DL_FUNC)&w_settings_context_first_weekday, 1},
    {"C_settings_context_us_order", (DL_FUNC)&w_settings_context_us_order, 1},
    {"C_settings_context_all_hours", (DL_FUNC)&w_settings_context_all_hours, 1},
    {"C_settings_context_nearest_prefers_later", (DL_FUNC)&w_settings_context_nearest_prefers_later, 1},
    {"C_zone_events_seconds_of", (DL_FUNC)&w_zone_events_seconds_of, 1},
    {"C_zone_events_fields_from", (DL_FUNC)&w_zone_events_fields_from, 1},
    {"C_text_session_shown", (DL_FUNC)&w_text_session_shown, 1},
    {NULL, NULL, 0}
};

void R_init_ricemathdatelogic(DllInfo *dll) {
    R_registerRoutines(dll, NULL, CALLS, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}


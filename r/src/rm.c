/* Helpers of the R binding. See rm.h. */
#include <math.h>
#include <string.h>
#include "rm.h"

static const char *const STATUS_NAMES[] = {"ok", "null-pointer", "invalid-utf8", "buffer-too-small", "error", "panic"};
static const char *const DT_FIELDS[] = {"year", "month", "day", "hour", "minute", "second", "offset_seconds", "zone_index"};
static const char *const DIFF_FIELDS[] = {"years", "months", "weeks", "days", "hours", "minutes", "seconds"};

static SEXP make_status(const char *kind, const char *argument, SEXP reason) {
    const char *const names[] = {"kind", "argument", "reason"};
    SEXP out = PROTECT(allocVector(VECSXP, 3)), nm = PROTECT(allocVector(STRSXP, 3));
    for (int i = 0; i < 3; i++) SET_STRING_ELT(nm, i, mkChar(names[i]));
    setAttrib(out, R_NamesSymbol, nm);
    SET_VECTOR_ELT(out, 0, mkString(kind));
    SET_VECTOR_ELT(out, 1, argument ? mkString(argument) : ScalarString(NA_STRING));
    SET_VECTOR_ELT(out, 2, reason);
    setAttrib(out, R_ClassSymbol, mkString("rm_status"));
    UNPROTECT(2);
    return out;
}

static int bad(rm_ctx *cx, int arg, const char *kind, const char *reason) {
    const char *name = (arg >= 0 && arg < cx->count) ? cx->names[arg] : NULL;
    cx->err = make_status(kind, name, mkString(reason));
    return 1;
}

SEXP rm_status(rm_ctx *cx, int32_t status, const rm_datelogic_detail *d) {
    const char *name = (d->argument >= 0 && d->argument < cx->count) ? cx->names[d->argument] : NULL;
    const char *kind = (status >= 0 && status <= 5) ? STATUS_NAMES[status] : "status";
    return make_status(kind, name, status == RM_DATELOGIC_ERROR ? ScalarInteger(d->reason) : mkString(""));
}

static int is_whole(double d) { return isfinite(d) && d == floor(d); }

int rm_num(rm_ctx *cx, SEXP x, int arg, int bits, int64_t *out) {
    double d;
    if (length(x) != 1 || (TYPEOF(x) != INTSXP && TYPEOF(x) != REALSXP && TYPEOF(x) != LGLSXP))
        return bad(cx, arg, "invalid-argument", "not-an-integer");
    if (TYPEOF(x) == REALSXP) {
        d = REAL(x)[0];
        if (ISNAN(d)) return bad(cx, arg, "invalid-argument", "missing-value");
        if (!is_whole(d)) return bad(cx, arg, "invalid-argument", "not-an-integer");
    } else {
        int v = TYPEOF(x) == INTSXP ? INTEGER(x)[0] : LOGICAL(x)[0];
        if (v == NA_INTEGER) return bad(cx, arg, "invalid-argument", "missing-value");
        d = v;
    }
    int ok;
    if (bits == 64) ok = d >= -9223372036854775808.0 && d < 9223372036854775808.0;
    else if (bits == 32) ok = d >= -2147483648.0 && d < 2147483648.0;
    else if (bits == 33) ok = d >= 0 && d < 4294967296.0;
    else ok = d >= 0 && d < 18446744073709551616.0;
    if (!ok) return bad(cx, arg, "invalid-argument", "out-of-range");
    *out = (int64_t)d;
    return 0;
}

int rm_dbl(rm_ctx *cx, SEXP x, int arg, double *out) {
    if (length(x) != 1 || (TYPEOF(x) != INTSXP && TYPEOF(x) != REALSXP))
        return bad(cx, arg, "invalid-argument", "not-a-number");
    double d = TYPEOF(x) == INTSXP ? (INTEGER(x)[0] == NA_INTEGER ? NA_REAL : INTEGER(x)[0]) : REAL(x)[0];
    if (!isfinite(d)) return bad(cx, arg, "invalid-argument", "not-finite");
    *out = d;
    return 0;
}

int rm_text(rm_ctx *cx, SEXP x, int arg, const uint8_t **p, size_t *len) {
    if (TYPEOF(x) != STRSXP || length(x) != 1) return bad(cx, arg, "invalid-argument", "not-a-string");
    if (STRING_ELT(x, 0) == NA_STRING) return bad(cx, arg, "invalid-argument", "missing-value");
    const char *s = translateCharUTF8(STRING_ELT(x, 0));
    *p = (const uint8_t *)s;
    *len = strlen(s);
    return 0;
}

int rm_ints(rm_ctx *cx, SEXP x, int arg, const int64_t **p, size_t *len) {
    if (TYPEOF(x) != INTSXP && TYPEOF(x) != REALSXP) return bad(cx, arg, "invalid-argument", "not-an-integer");
    R_xlen_t n = xlength(x);
    int64_t *a = (int64_t *)R_alloc(n > 0 ? n : 1, sizeof(int64_t));
    for (R_xlen_t i = 0; i < n; i++) {
        SEXP one = PROTECT(TYPEOF(x) == INTSXP ? ScalarInteger(INTEGER(x)[i]) : ScalarReal(REAL(x)[i]));
        int failed = rm_num(cx, one, arg, 64, &a[i]);
        UNPROTECT(1);
        if (failed) return 1;
    }
    *p = a;
    *len = (size_t)n;
    return 0;
}

/* A list with the names of `fields`: reads each element as a number. */
static int list_fields(rm_ctx *cx, SEXP x, int arg, const char *cls, const char *const *fields, int n, int64_t *v) {
    if (TYPEOF(x) != VECSXP || !inherits(x, cls)) return bad(cx, arg, "invalid-argument", "not-a-date-time-or-difference");
    SEXP names = getAttrib(x, R_NamesSymbol);
    for (int i = 0; i < n; i++) {
        int found = 0;
        for (R_xlen_t j = 0; j < xlength(x) && names != R_NilValue; j++)
            if (strcmp(CHAR(STRING_ELT(names, j)), fields[i]) == 0) {
                if (rm_num(cx, VECTOR_ELT(x, j), arg, (i == 0 || n == 7) ? 64 : 32, &v[i])) return 1;
                found = 1;
            }
        if (!found) return bad(cx, arg, "invalid-argument", "field-missing");
    }
    return 0;
}

int rm_dt(rm_ctx *cx, SEXP x, int arg, rm_datelogic_datetime *out) {
    double secs;
    if (TYPEOF(x) == VECSXP) {
        int64_t v[8];
        if (list_fields(cx, x, arg, "ricemath_datetime", DT_FIELDS, 8, v)) return 1;
        out->year = v[0]; out->month = (int32_t)v[1]; out->day = (int32_t)v[2]; out->hour = (int32_t)v[3];
        out->minute = (int32_t)v[4]; out->second = (int32_t)v[5]; out->offset_seconds = (int32_t)v[6];
        out->zone_index = (int32_t)v[7];
        return 0;
    }
    int is_ct = inherits(x, "POSIXct"), is_date = inherits(x, "Date");
    if ((!is_ct && !is_date) || length(x) != 1 || (TYPEOF(x) != REALSXP && TYPEOF(x) != INTSXP))
        return bad(cx, arg, "invalid-argument", "not-a-date-time");
    secs = TYPEOF(x) == INTSXP ? (INTEGER(x)[0] == NA_INTEGER ? NA_REAL : INTEGER(x)[0]) : REAL(x)[0];
    if (ISNAN(secs)) return bad(cx, arg, "invalid-argument", "missing-value");
    if (is_date) secs *= 86400.0;
    if (!is_whole(secs)) return bad(cx, arg, "invalid-argument", "fraction-not-zero");
    if (fabs(secs) >= 9e15) return bad(cx, arg, "invalid-argument", "out-of-range");
    rm_datelogic_detail d = {0, -1, 0};
    int32_t st = rm_datelogic_calendar_civil_from_epoch((int64_t)secs, out, &d);
    if (st != 0) return bad(cx, arg, "invalid-argument", "out-of-range");
    return 0;
}

int rm_diff(rm_ctx *cx, SEXP x, int arg, rm_datelogic_difference *out) {
    int64_t v[7];
    if (list_fields(cx, x, arg, "ricemath_difference", DIFF_FIELDS, 7, v)) return 1;
    out->years = v[0]; out->months = v[1]; out->weeks = v[2]; out->days = v[3];
    out->hours = v[4]; out->minutes = v[5]; out->seconds = v[6];
    return 0;
}

int rm_handle(rm_ctx *cx, SEXP x, int arg, const char *type, void **ptr) {
    if (TYPEOF(x) != EXTPTRSXP || R_ExternalPtrTag(x) != install(type))
        return bad(cx, arg, "invalid-argument", "not-a-handle");
    *ptr = R_ExternalPtrAddr(x);
    if (*ptr == NULL) return bad(cx, arg, "closed", "handle-is-closed");
    return 0;
}

SEXP rm_out_num(int64_t v) {
    if (v >= -2147483647 && v <= 2147483647) return ScalarInteger((int)v);
    return ScalarReal((double)v);
}
SEXP rm_out_dbl(double v) { return ScalarReal(v); }
SEXP rm_out_text(const uint8_t *p, size_t len) { return ScalarString(mkCharLenCE((const char *)p, (int)len, CE_UTF8)); }

SEXP rm_out_uints(const uint32_t *v, size_t n) {
    SEXP out = PROTECT(allocVector(INTSXP, (R_xlen_t)n));
    for (size_t i = 0; i < n; i++) INTEGER(out)[i] = (int)v[i];
    UNPROTECT(1);
    return out;
}

static SEXP named_list(const char *const *fields, const int64_t *v, int n, const char *cls) {
    SEXP out = PROTECT(allocVector(VECSXP, n)), nm = PROTECT(allocVector(STRSXP, n));
    for (int i = 0; i < n; i++) {
        SET_STRING_ELT(nm, i, mkChar(fields[i]));
        SET_VECTOR_ELT(out, i, rm_out_num(v[i]));
    }
    setAttrib(out, R_NamesSymbol, nm);
    setAttrib(out, R_ClassSymbol, mkString(cls));
    UNPROTECT(2);
    return out;
}

/* A POSIXct (UTC) when the value fits in one; else NULL. */
static int posixct_seconds(const rm_datelogic_datetime *v, double *secs) {
    if (v->zone_index != 0 || v->offset_seconds != 0 || v->hour > 23 || v->second > 59) return 0;
    int64_t s;
    rm_datelogic_detail d = {0, -1, 0};
    if (rm_datelogic_calendar_epoch_seconds(v, &s, &d) != 0) return 0;
    *secs = (double)s;
    return 1;
}

static SEXP wide_dt(const rm_datelogic_datetime *v) {
    int64_t f[8] = {v->year, v->month, v->day, v->hour, v->minute, v->second, v->offset_seconds, v->zone_index};
    return named_list(DT_FIELDS, f, 8, "ricemath_datetime");
}

static void set_posixct(SEXP x) {
    SEXP cls = PROTECT(allocVector(STRSXP, 2));
    SET_STRING_ELT(cls, 0, mkChar("POSIXct"));
    SET_STRING_ELT(cls, 1, mkChar("POSIXt"));
    setAttrib(x, R_ClassSymbol, cls);
    setAttrib(x, install("tzone"), mkString("UTC"));
    UNPROTECT(1);
}

SEXP rm_out_dt(const rm_datelogic_datetime *v) {
    double s;
    if (!posixct_seconds(v, &s)) return wide_dt(v);
    SEXP out = PROTECT(ScalarReal(s));
    set_posixct(out);
    UNPROTECT(1);
    return out;
}

/* One POSIXct vector when every value fits, else a list of values. */
SEXP rm_out_dts(const rm_datelogic_datetime *v, size_t n) {
    SEXP out = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
    int all = 1;
    for (size_t i = 0; i < n && all; i++) all = posixct_seconds(&v[i], &REAL(out)[i]);
    if (all) {
        set_posixct(out);
        UNPROTECT(1);
        return out;
    }
    UNPROTECT(1);
    out = PROTECT(allocVector(VECSXP, (R_xlen_t)n));
    for (size_t i = 0; i < n; i++) {
        double s;
        SEXP one;
        if (posixct_seconds(&v[i], &s)) {
            one = PROTECT(ScalarReal(s));
            set_posixct(one);
        } else {
            one = PROTECT(wide_dt(&v[i]));
        }
        SET_VECTOR_ELT(out, (R_xlen_t)i, one);
        UNPROTECT(1);
    }
    UNPROTECT(1);
    return out;
}

SEXP rm_out_diff(const rm_datelogic_difference *v) {
    int64_t f[7] = {v->years, v->months, v->weeks, v->days, v->hours, v->minutes, v->seconds};
    return named_list(DIFF_FIELDS, f, 7, "ricemath_difference");
}

SEXP rm_out_handle(void *p, const char *type, R_CFinalizer_t fin) {
    SEXP out = PROTECT(R_MakeExternalPtr(p, install(type), R_NilValue));
    R_RegisterCFinalizerEx(out, fin, TRUE);
    UNPROTECT(1);
    return out;
}

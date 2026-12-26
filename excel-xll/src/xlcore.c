#include "xlcore.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <time.h>

/* The last error text; the function DATELOGIC.LAST_ERROR gives it to the sheet. */
static char last_error[160] = "no error";

static int bad(xv *o, int err, const char *what, const char *name) {
    o->kind = XV_ERR;
    o->err = err;
    snprintf(o->detail, sizeof o->detail, "kind=%s argument=%s", what, name);
    snprintf(last_error, sizeof last_error, "%s", o->detail);
    return 1;
}

const char *xll_last_error(void) { return last_error; }

const xll_udf *xll_find(const char *id) {
    for (int i = 0; i < xll_table_length; i++)
        if (strcmp(xll_table[i].id, id) == 0) return &xll_table[i];
    return NULL;
}

int xll_arg_num(const xv *a, int n, int i, const char *name, double *v, xv *o) {
    if (i >= n || a[i].kind == XV_MISSING) return bad(o, XE_VALUE, "missing", name);
    if (a[i].kind == XV_BOOL || a[i].kind == XV_NUM) {
        if (!isfinite(a[i].num) || fabs(a[i].num) > 9e15) return bad(o, XE_NUM, "range", name);
        *v = a[i].num;
        return 0;
    }
    return bad(o, XE_VALUE, "type", name);
}

int xll_arg_text(const xv *a, int n, int i, const char *name, const char **v, xv *o) {
    if (i >= n || a[i].kind == XV_MISSING) return bad(o, XE_VALUE, "missing", name);
    if (a[i].kind != XV_TEXT) return bad(o, XE_VALUE, "type", name);
    *v = a[i].text;
    return 0;
}

/* Days from 1899-12-30 (Excel date number 0) to a day number of the library. */
static int excel_base(int64_t *base) {
    int64_t b = 0;
    rm_datelogic_detail d = {0, -1, 0};
    if (rm_datelogic_calendar_day_number(1899, 12, 30, &b, &d) != RM_DATELOGIC_OK) return 1;
    *base = b;
    return 0;
}

int xll_arg_date(const xv *a, int n, int i, const char *name, rm_datelogic_datetime *v, int optional, xv *o) {
    double serial;
    rm_datelogic_detail d = {0, -1, 0};
    int64_t base, secs;
    if (i >= n || a[i].kind == XV_MISSING) {
        if (!optional) return bad(o, XE_VALUE, "missing", name);
        /* The present time is an argument; when the caller leaves it out, the clock of the system is used. */
        if (rm_datelogic_calendar_civil_from_epoch((int64_t)time(NULL), v, &d) != RM_DATELOGIC_OK) return bad(o, XE_NUM, "clock", name);
        return 0;
    }
    if (a[i].kind != XV_NUM) return bad(o, XE_VALUE, "type", name);
    serial = a[i].num;
    if (!isfinite(serial) || serial < 61.0 || serial >= 2958466.0) return bad(o, XE_NUM, "range", name);
    if (excel_base(&base)) return bad(o, XE_NUM, "library", name);
    int64_t whole = (int64_t)floor(serial);
    secs = (int64_t)llround((serial - (double)whole) * 86400.0);
    if (secs >= 86400) { whole += 1; secs -= 86400; }
    if (rm_datelogic_calendar_date_of_day_number(base + whole, v, &d) != RM_DATELOGIC_OK) return bad(o, XE_NUM, "library", name);
    v->hour = (int32_t)(secs / 3600);
    v->minute = (int32_t)(secs % 3600 / 60);
    v->second = (int32_t)(secs % 60);
    return 0;
}

void xll_fail(xv *o, const rm_datelogic_detail *d, const char *const *names, int count) {
    const char *name = (d->argument >= 0 && d->argument < count) ? names[d->argument] : "none";
    /* A text that is not UTF-8 or a null pointer is a bad value; a typed error of the library is a bad number. */
    int err = (d->kind == RM_DATELOGIC_ERROR) ? XE_NUM : XE_VALUE;
    const char *what = d->kind == RM_DATELOGIC_ERROR ? "error" : d->kind == RM_DATELOGIC_PANIC ? "panic" : "input";
    bad(o, err, what, name);
    size_t len = strlen(o->detail);
    snprintf(o->detail + len, sizeof o->detail - len, " reason=%d", (int)d->reason);
    snprintf(last_error, sizeof last_error, "%s", o->detail);
}

void xll_set_num(xv *o, double v) { o->kind = XV_NUM; o->num = v; }
void xll_set_bool(xv *o, int v) { o->kind = XV_BOOL; o->num = v ? 1 : 0; }

void xll_set_text(xv *o, const char *s, size_t len) {
    if (len >= sizeof o->text) len = sizeof o->text - 1;
    o->kind = XV_TEXT;
    memcpy(o->text, s, len);
    o->text[len] = 0;
}

void xll_set_date(xv *o, const rm_datelogic_datetime *dt) {
    int64_t base, day;
    rm_datelogic_detail d = {0, -1, 0};
    if (excel_base(&base) || rm_datelogic_calendar_day_number(dt->year, dt->month, dt->day, &day, &d) != RM_DATELOGIC_OK
        || day - base < 61) {
        bad(o, XE_NUM, "range", "result");
        return;
    }
    xll_set_num(o, (double)(day - base) + (dt->hour * 3600.0 + dt->minute * 60.0 + dt->second) / 86400.0);
}

/* DATELOGIC.LAST_ERROR: the kind and the argument name of the last error. */
void xll_last_error_run(const xv *a, int n, xv *o) {
    (void)a;
    (void)n;
    xll_set_text(o, last_error, strlen(last_error));
}

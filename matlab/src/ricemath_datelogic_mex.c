/* The MEX gateway of the package ricemath.datelogic: one entry for all functions.
   Call: [out1, ...] = ricemath_datelogic_mex(name, in1, ...). The table is generated
   (matlab/generated/table.inc). The gateway has no date logic: it converts the arguments, calls the
   C function of the same name and converts the results. */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_datelogic.h"

#define SLOTS 8

typedef struct {
    int64_t l[SLOTS];
    double f[SLOTS];
    const uint8_t *tp[SLOTS];
    size_t tl[SLOTS];
    const int64_t *vp[SLOTS];
    size_t vl[SLOTS];
    rm_datelogic_datetime di[SLOTS];
    int64_t o64[SLOTS];
    int32_t o32[SLOTS];
    uint32_t ou[12];
    rm_datelogic_datetime dout[SLOTS];
    uint8_t *buf;
    size_t cap;
    size_t needed;
} Args;

typedef struct {
    const char *name;
    int32_t (*call)(Args *, rm_datelogic_detail *);
    const char *ins;
    const char *outs;
    const char *cnames[16];
    const char *inames[16];
} Entry;

#include "table.inc"

#define COUNT (sizeof TABLE / sizeof TABLE[0])

static void fail(const char *kind, const char *argument, const char *reason) {
    char id[96];
    snprintf(id, sizeof id, "ricemath:datelogic:%s", kind);
    mexErrMsgIdAndTxt(id, "%s: argument %s: %s", kind, argument, reason);
}

static int64_t whole(const mxArray *x, const char *name, double low, double high) {
    if (!(mxIsNumeric(x) || mxIsLogical(x)) || mxIsComplex(x) || mxGetNumberOfElements(x) != 1)
        fail("invalid_argument", name, "must be one real number");
    double v = mxGetScalar(x);
    if (!(v >= low && v <= high) || floor(v) != v) fail("invalid_argument", name, "must be a whole number in range");
    return (int64_t)v;
}

static int64_t scalar(char kind, const mxArray *x, const char *name) {
    switch (kind) {
    case 'l': return whole(x, name, -9.2233720368547e18, 9.2233720368547e18);
    case 'i': return whole(x, name, -2147483648.0, 2147483647.0);
    case 'u': return whole(x, name, 0.0, 4294967295.0);
    default: return whole(x, name, 0.0, 9007199254740992.0);
    }
}

static void take_date(const mxArray *x, const char *name, rm_datelogic_datetime *out) {
    if (!mxIsDouble(x) || mxIsComplex(x)) fail("invalid_argument", name, "must be a date vector of 3 or 6 numbers");
    size_t n = mxGetNumberOfElements(x);
    if (n != 3 && n != 6) fail("invalid_argument", name, "must be a date vector of 3 or 6 numbers");
    const double *p = mxGetPr(x);
    double f[6] = {0, 0, 0, 0, 0, 0};
    for (size_t i = 0; i < n; i++) {
        if (!(fabs(p[i]) <= 2147483647.0) || floor(p[i]) != p[i]) fail("invalid_argument", name, "must hold whole numbers");
        f[i] = p[i];
    }
    memset(out, 0, sizeof *out);
    out->year = (int64_t)f[0];
    out->month = (int32_t)f[1];
    out->day = (int32_t)f[2];
    out->hour = (int32_t)f[3];
    out->minute = (int32_t)f[4];
    out->second = (int32_t)f[5];
}

static void take(const Entry *e, Args *a, const mxArray **in) {
    int nl = 0, nf = 0, nt = 0, nv = 0, nd = 0;
    for (int i = 0; e->ins[i]; i++) {
        char k = e->ins[i];
        const char *name = e->inames[i];
        const mxArray *x = in[i];
        if (k == 't') {
            if (!mxIsChar(x) || mxGetM(x) > 1) fail("invalid_argument", name, "must be a text in one row");
            char *s = mxArrayToString(x);
            a->tp[nt] = (const uint8_t *)s;
            a->tl[nt++] = strlen(s);
        } else if (k == 'v') {
            if (!mxIsDouble(x) || mxIsComplex(x)) fail("invalid_argument", name, "must be a vector of numbers");
            size_t n = mxGetNumberOfElements(x);
            int64_t *v = (int64_t *)mxMalloc((n + 1) * sizeof(int64_t));
            for (size_t j = 0; j < n; j++) v[j] = whole(mxCreateDoubleScalar(mxGetPr(x)[j]), name, -9.2233720368547e18, 9.2233720368547e18);
            a->vp[nv] = v;
            a->vl[nv++] = n;
        } else if (k == 'D') {
            take_date(x, name, &a->di[nd++]);
        } else if (k == 'd') {
            if (!mxIsNumeric(x) || mxGetNumberOfElements(x) != 1) fail("invalid_argument", name, "must be one real number");
            a->f[nf++] = mxGetScalar(x);
        } else {
            a->l[nl++] = scalar(k, x, name);
        }
    }
}

static void give(const Entry *e, Args *a, int nlhs, mxArray **out) {
    int n64 = 0, n32 = 0, nu = 0, nd = 0;
    for (int i = 0; e->outs[i] && i < (nlhs ? nlhs : 1); i++) {
        switch (e->outs[i]) {
        case 'L': out[i] = mxCreateDoubleScalar((double)a->o64[n64++]); break;
        case 'I': out[i] = mxCreateDoubleScalar((double)a->o32[n32++]); break;
        case 'U': out[i] = mxCreateDoubleScalar((double)a->ou[nu++]); break;
        case 'W': {
            out[i] = mxCreateDoubleMatrix(1, 12, mxREAL);
            for (int j = 0; j < 12; j++) mxGetPr(out[i])[j] = (double)a->ou[j];
            break;
        }
        case 'T': {
            const rm_datelogic_datetime *d = &a->dout[nd++];
            out[i] = mxCreateDoubleMatrix(1, 6, mxREAL);
            double *p = mxGetPr(out[i]);
            p[0] = (double)d->year; p[1] = d->month; p[2] = d->day;
            p[3] = d->hour; p[4] = d->minute; p[5] = d->second;
            break;
        }
        default: out[i] = mxCreateString((const char *)a->buf); break;
        }
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    if (nrhs < 1 || !mxIsChar(prhs[0])) fail("invalid_argument", "name", "the first argument is the function name");
    char *name = mxArrayToString(prhs[0]);
    const Entry *e = NULL;
    for (size_t i = 0; i < COUNT; i++)
        if (strcmp(TABLE[i].name, name) == 0) e = &TABLE[i];
    if (!e) fail("invalid_argument", "name", "unknown function");
    if ((size_t)nrhs - 1 != strlen(e->ins)) fail("invalid_argument", e->inames[0] ? e->inames[0] : "none", "wrong number of arguments");
    if ((size_t)nlhs > strlen(e->outs) && nlhs > 1) fail("invalid_argument", "nargout", "too many outputs");
    Args *a = (Args *)mxCalloc(1, sizeof(Args));
    take(e, a, prhs + 1);
    a->cap = 4096;
    a->buf = (uint8_t *)mxCalloc(a->cap, 1);
    rm_datelogic_detail d = {0, -1, 0};
    int32_t status = e->call(a, &d);
    if (status == RM_DATELOGIC_BUFFER_TOO_SMALL) {
        a->cap = a->needed + 1;
        a->buf = (uint8_t *)mxCalloc(a->cap, 1);
        status = e->call(a, &d);
    }
    if (status != RM_DATELOGIC_OK) {
        static const char *const kinds[] = {"ok", "null_pointer", "invalid_utf8", "buffer_too_small", "error", "panic"};
        const char *kind = status >= 0 && status <= 5 ? kinds[status] : "error";
        const char *arg = d.argument >= 0 && d.argument < 16 && e->cnames[d.argument] ? e->cnames[d.argument] : "none";
        const char *reason = d.reason >= 0 && (size_t)d.reason < sizeof REASONS / sizeof REASONS[0] ? REASONS[d.reason] : "none";
        fail(kind, arg, reason);
    }
    give(e, a, nlhs, plhs);
}

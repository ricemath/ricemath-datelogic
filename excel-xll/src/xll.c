/* The add-in for Excel: registration and the conversion of XLOPER12 values. The functions of the
   library are in udf_gen.c; this file has no date logic. */
#include <stdlib.h>
#include <string.h>
#include <windows.h>
#include "xll.h"

#define UDF(id, argc, required, names, help) +1
static const int udf_count = 0
#include "udf_list.h"
;
#undef UDF

typedef int (XLL_CALL *excel12_proc)(int fn, int count, LPXLOPER12 *args, LPXLOPER12 result);

/* Excel gives its call-back in the program that loads the add-in. */
static int excel12(int fn, LPXLOPER12 result, int count, LPXLOPER12 *args) {
    static excel12_proc proc;
    if (!proc) proc = (excel12_proc)(void *)GetProcAddress(GetModuleHandleA(NULL), "MdCallBack12");
    return proc ? proc(fn, count, args, result) : -1;
}

static void put_text(XLOPER12 *x, const char *s) {
    int len = MultiByteToWideChar(CP_UTF8, 0, s, -1, NULL, 0);
    XCHAR *w = (XCHAR *)malloc((size_t)(len + 1) * sizeof(XCHAR));
    if (!w || len <= 0 || len > 32766) { if (w) free(w); x->xltype = xltypeErr; x->val.err = xlerrValue; return; }
    MultiByteToWideChar(CP_UTF8, 0, s, -1, (wchar_t *)(w + 1), len);
    w[0] = (XCHAR)(len - 1);
    x->xltype = xltypeStr;
    x->val.str = w;
}

static void text_arg(XLOPER12 *x, const char *s) { put_text(x, s); }

static void register_all(void) {
    XLOPER12 dll, res, ops[11];
    LPXLOPER12 p[11];
    static char type[40];
    int i = 0;
    excel12(xlGetName, &dll, 0, NULL);
#define UDF(id, argc, required, names, help) \
    do { \
        memset(type, 0, sizeof type); \
        memset(type, 'Q', (size_t)argc + 1); \
        ops[0] = dll; \
        text_arg(&ops[1], "dl_" #id); \
        text_arg(&ops[2], type); \
        text_arg(&ops[3], "DATELOGIC." #id); \
        text_arg(&ops[4], names); \
        ops[5].xltype = xltypeNum; ops[5].val.num = 1; \
        text_arg(&ops[6], "Datelogic"); \
        ops[7].xltype = xltypeMissing; ops[8].xltype = xltypeMissing; \
        text_arg(&ops[9], help); \
        for (int k = 0; k < 10; k++) p[k] = &ops[k]; \
        excel12(xlfRegister, &res, 10, p); \
        for (int k = 1; k < 10; k++) if (ops[k].xltype == xltypeStr) free(ops[k].val.str); \
        i++; \
    } while (0);
#include "udf_list.h"
#undef UDF
    (void)i;
    (void)udf_count;
}

XLL_EXPORT int XLL_CALL xlAutoOpen(void) { register_all(); return 1; }
XLL_EXPORT int XLL_CALL xlAutoClose(void) { return 1; }
XLL_EXPORT int XLL_CALL xlAutoAdd(void) { return 1; }
XLL_EXPORT int XLL_CALL xlAutoRemove(void) { return 1; }

XLL_EXPORT void XLL_CALL xlAutoFree12(LPXLOPER12 x) {
    if (x && (x->xltype & ~xlbitDLLFree) == xltypeStr) free(x->val.str);
    free(x);
}

static void from_excel(const XLOPER12 *x, xv *a) {
    memset(a, 0, sizeof *a);
    switch (x ? (x->xltype & 0xfff) : xltypeMissing) {
    case xltypeNum: a->kind = XV_NUM; a->num = x->val.num; break;
    case xltypeInt: a->kind = XV_NUM; a->num = x->val.w; break;
    case xltypeBool: a->kind = XV_BOOL; a->num = x->val.xbool != 0; break;
    case xltypeStr: {
        int len = x->val.str[0];
        int got = WideCharToMultiByte(CP_UTF8, 0, (const wchar_t *)(x->val.str + 1), len, a->text, (int)sizeof a->text - 1, NULL, NULL);
        a->kind = XV_TEXT;
        a->text[got > 0 ? got : 0] = 0;
        break;
    }
    case xltypeMissing:
    case xltypeNil: a->kind = XV_MISSING; break;
    default: a->kind = XV_ERR; a->err = XE_VALUE; break;
    }
}

LPXLOPER12 xll_run(const char *id, int argc, LPXLOPER12 *argv) {
    xv a[16];
    xv o;
    LPXLOPER12 r = (LPXLOPER12)calloc(1, sizeof *r);
    const xll_udf *f = xll_find(id);
    if (!r) return NULL;
    memset(&o, 0, sizeof o);
    for (int i = 0; i < argc && i < 16; i++) {
        from_excel(argv[i], &a[i]);
        if (a[i].kind == XV_ERR) { o.kind = XV_ERR; o.err = XE_VALUE; }
    }
    if (o.kind != XV_ERR && f) f->run(a, argc, &o);
    else if (!f) { o.kind = XV_ERR; o.err = XE_VALUE; }
    r->xltype = xlbitDLLFree;
    if (o.kind == XV_NUM) { r->xltype |= xltypeNum; r->val.num = o.num; }
    else if (o.kind == XV_BOOL) { r->xltype |= xltypeBool; r->val.xbool = (int32_t)o.num; }
    else if (o.kind == XV_TEXT) { put_text(r, o.text); r->xltype |= xlbitDLLFree; }
    else { r->xltype |= xltypeErr; r->val.err = o.err == XE_NUM ? xlerrNum : xlerrValue; }
    return r;
}

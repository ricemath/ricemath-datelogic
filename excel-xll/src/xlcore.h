/* Core of the add-in: the values, the checks of the arguments and the errors. No Excel types here,
   so the host test program runs the same code as the add-in. */
#ifndef XLCORE_H
#define XLCORE_H
#include <stddef.h>
#include <stdint.h>
#include "ricemath_datelogic.h"

enum { XV_MISSING, XV_NUM, XV_TEXT, XV_BOOL, XV_ERR };
enum { XE_NONE, XE_VALUE, XE_NUM };

typedef struct {
    int kind;
    double num;
    char text[4200];
    int err;          /* XE_VALUE or XE_NUM when kind is XV_ERR */
    char detail[160]; /* kind and argument name of the last error */
} xv;

typedef struct {
    const char *id;
    void (*run)(const xv *args, int n, xv *out);
} xll_udf;

extern const xll_udf xll_table[];
extern const int xll_table_length;

int xll_arg_num(const xv *a, int n, int i, const char *name, double *v, xv *o);
int xll_arg_text(const xv *a, int n, int i, const char *name, const char **v, xv *o);
int xll_arg_date(const xv *a, int n, int i, const char *name, rm_datelogic_datetime *v, int optional, xv *o);
void xll_fail(xv *o, const rm_datelogic_detail *d, const char *const *names, int count);
void xll_set_num(xv *o, double v);
void xll_set_bool(xv *o, int v);
void xll_set_text(xv *o, const char *s, size_t len);
void xll_set_date(xv *o, const rm_datelogic_datetime *dt);
const xll_udf *xll_find(const char *id);
const char *xll_last_error(void);
#endif

/* Host test program: runs the functions of the add-in (the same core code as the DLL) for the lines
   of the input. A line is FUNCTION|arg|arg ...; an argument is a number, s:text, b:1 or empty (missing).
   The output line is n:number, b:0 or b:1, s:text, or e:#VALUE! or e:#NUM! with the kind and the argument.
   With --list the program writes the identifiers of the table. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "xlcore.h"

static void parse_args(char *rest, xv *a, int *n) {
    *n = 0;
    while (rest && *n < 16) {
        char *bar = strchr(rest, '|');
        if (bar) *bar = 0;
        xv *x = &a[(*n)++];
        memset(x, 0, sizeof *x);
        if (rest[0] == 0) x->kind = XV_MISSING;
        else if (strncmp(rest, "s:", 2) == 0) { x->kind = XV_TEXT; snprintf(x->text, sizeof x->text, "%s", rest + 2); }
        else if (strncmp(rest, "b:", 2) == 0) { x->kind = XV_BOOL; x->num = atoi(rest + 2); }
        else { x->kind = XV_NUM; x->num = strtod(rest, NULL); }
        rest = bar ? bar + 1 : NULL;
    }
}

int main(int argc, char **argv) {
    static xv a[16], o;
    char line[8192];
    if (argc > 1 && strcmp(argv[1], "--list") == 0) {
        for (int i = 0; i < xll_table_length; i++) puts(xll_table[i].id);
        return 0;
    }
    while (fgets(line, sizeof line, stdin)) {
        int n;
        line[strcspn(line, "\r\n")] = 0;
        if (line[0] == 0) continue;
        char *bar = strchr(line, '|');
        if (bar) *bar++ = 0;
        const xll_udf *f = xll_find(line);
        if (!f) { puts("e:#NAME?"); continue; }
        parse_args(bar, a, &n);
        memset(&o, 0, sizeof o);
        f->run(a, n, &o);
        if (o.kind == XV_NUM) printf("n:%.10g\n", o.num);
        else if (o.kind == XV_BOOL) printf("b:%d\n", (int)o.num);
        else if (o.kind == XV_TEXT) printf("s:%s\n", o.text);
        else printf("e:%s %s\n", o.err == XE_NUM ? "#NUM!" : "#VALUE!", o.detail);
    }
    return 0;
}

/* Excel C API: our own declarations of the parts that the add-in uses (no Excel SDK file). */
#ifndef XLL_H
#define XLL_H
#include <stdint.h>
#include "xlcore.h"

#define XLL_EXPORT __declspec(dllexport)
#define XLL_CALL __stdcall

typedef uint16_t XCHAR;
typedef struct xloper12 {
    union {
        double num;
        XCHAR *str;
        int32_t xbool;
        int32_t err;
        int32_t w;
        struct { struct xloper12 *lparray; int32_t rows; int32_t columns; } array;
    } val;
    uint32_t xltype;
} XLOPER12, *LPXLOPER12;

enum {
    xltypeNum = 0x0001, xltypeStr = 0x0002, xltypeBool = 0x0004, xltypeErr = 0x0010,
    xltypeMissing = 0x0080, xltypeNil = 0x0100, xltypeInt = 0x0800, xlbitDLLFree = 0x4000,
    xlerrValue = 15, xlerrNum = 36,
    xlfRegister = 149, xlGetName = 9, xlfCaller = 89
};

LPXLOPER12 xll_run(const char *id, int argc, LPXLOPER12 *argv);
#endif

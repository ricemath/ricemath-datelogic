/* Helpers of the R binding: conversion of R values to the values of the C library and back.
   The binding has no date logic of its own. */
#ifndef RM_R_H
#define RM_R_H
#include <R.h>
#include <Rinternals.h>
#include <stdint.h>
#include "ricemath_datelogic.h"

/* The state of one call: the function name, the C argument names and the error that a conversion set. */
typedef struct {
    const char *fname;
    const char *const *names;
    int count;
    SEXP err;
} rm_ctx;

/* Each converter returns 0 when it worked; else cx->err is the error value to return at once. */
int rm_num(rm_ctx *cx, SEXP x, int arg, int bits, int64_t *out);
int rm_dbl(rm_ctx *cx, SEXP x, int arg, double *out);
int rm_text(rm_ctx *cx, SEXP x, int arg, const uint8_t **p, size_t *len);
int rm_ints(rm_ctx *cx, SEXP x, int arg, const int64_t **p, size_t *len);
int rm_dt(rm_ctx *cx, SEXP x, int arg, rm_datelogic_datetime *out);
int rm_diff(rm_ctx *cx, SEXP x, int arg, rm_datelogic_difference *out);
int rm_handle(rm_ctx *cx, SEXP x, int arg, const char *type, void **ptr);

SEXP rm_status(rm_ctx *cx, int32_t status, const rm_datelogic_detail *detail);
SEXP rm_out_num(int64_t v);
SEXP rm_out_dbl(double v);
SEXP rm_out_text(const uint8_t *p, size_t len);
SEXP rm_out_dt(const rm_datelogic_datetime *v);
SEXP rm_out_dts(const rm_datelogic_datetime *v, size_t n);
SEXP rm_out_diff(const rm_datelogic_difference *v);
SEXP rm_out_handle(void *p, const char *type, R_CFinalizer_t fin);
SEXP rm_out_uints(const uint32_t *v, size_t n);
#endif

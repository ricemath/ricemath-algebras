/* Copyright (c) 2026 Kevin J. Rice. Shim for the Fortran module ricemath_algebras_oct: the C library
 * gives a list through a callback and a zero divisor test through a work array; Fortran gets both
 * as plain arrays. */
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#include "ricemath_algebras_octonion.h"

int32_t rm_f_list(int32_t kind, size_t order, int64_t n, int64_t *out, size_t cap, size_t *count,
                  RmAlgebrasErrorDetail *d);
int32_t rm_f_zd(int32_t is_float, int32_t ann, const int8_t *sig, size_t sig_len, int32_t side,
                const double *v, size_t v_len, double *out, size_t cap, int32_t *flag,
                size_t *count, RmAlgebrasErrorDetail *d);

struct collect {
    int64_t *buf;
    size_t dim, count, cap;
};

static void collect_cb(const int64_t *element, void *ctx)
{
    struct collect *c = ctx;
    if (c->count >= c->cap)
        return;
    memcpy(c->buf + c->count * c->dim, element, c->dim * sizeof *element);
    c->count++;
}

/* kind 0: Hurwitz quaternions; kind 1: integral octonions of the given order. */
int32_t rm_f_list(int32_t kind, size_t order, int64_t n, int64_t *out, size_t cap, size_t *count,
                  RmAlgebrasErrorDetail *d)
{
    struct collect c = {out, kind == 0 ? 4u : 8u, 0, cap};
    int32_t code = kind == 0 ? rm_algebras_hurwitz_for_each((uint64_t)n, collect_cb, &c, d)
                             : rm_algebras_octonion_for_each(order, (uint64_t)n, collect_cb, &c, d);
    *count = c.count;
    return code;
}

/* Zero divisor test (ann 0) or annihilator basis (ann 1); the elements are doubles that hold whole
 * numbers when is_float is 0. flag: 1 yes, 0 no, 2 the float test cannot decide. */
int32_t rm_f_zd(int32_t is_float, int32_t ann, const int8_t *sig, size_t sig_len, int32_t side,
                const double *v, size_t v_len, double *out, size_t cap, int32_t *flag,
                size_t *count, RmAlgebrasErrorDetail *d)
{
    size_t wl = 0, k;
    int32_t code = rm_algebras_zero_divisor_work_len(sig_len, &wl, d);
    if (code != 0)
        return code;
    if (is_float) {
        double *w = malloc((wl + 1) * sizeof *w);
        if (w == NULL)
            return RM_ALGEBRAS_NO_VALUE;
        code = ann ? rm_algebras_annihilator_float_in(sig, sig_len, side, v, v_len, w, wl, out, cap, count, d)
                   : rm_algebras_is_zero_divisor_float_in(sig, sig_len, side, v, v_len, w, wl, flag, d);
        free(w);
        return code;
    }
    int64_t *iv = malloc((v_len + 1) * sizeof *iv);
    int64_t *w = malloc((wl + 1) * sizeof *w);
    int64_t *io = malloc((cap + 1) * sizeof *io);
    if (iv == NULL || w == NULL || io == NULL) {
        free(iv);
        free(w);
        free(io);
        return RM_ALGEBRAS_NO_VALUE;
    }
    for (k = 0; k < v_len; k++)
        iv[k] = (int64_t)v[k];
    code = ann ? rm_algebras_annihilator_in(sig, sig_len, side, iv, v_len, w, wl, io, cap, count, d)
               : rm_algebras_is_zero_divisor_in(sig, sig_len, side, iv, v_len, w, wl, flag, d);
    if (code == 0 && ann)
        for (k = 0; k < *count * v_len && k < cap; k++)
            out[k] = (double)io[k];
    free(iv);
    free(w);
    free(io);
    return code;
}

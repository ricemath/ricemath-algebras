/* Copyright (c) 2026 Kevin J. Rice.
 * .Call gateway for the large-dimension Cayley-Dickson functions (N = 2..4096). */
#include <R.h>
#include <Rinternals.h>
#include <stdint.h>
#include <string.h>

#include "ricemath_algebras.h"
#include "ricemath_algebras_exact.h"

static void large_fail(const char *what, int32_t code, const RmAlgebrasErrorDetail *d)
{
    char reason[sizeof d->reason + 1];
    char field[sizeof d->field + 1];
    memcpy(reason, d->reason, sizeof d->reason);
    reason[sizeof d->reason] = 0;
    memcpy(field, d->field, sizeof d->field);
    field[sizeof d->field] = 0;
    Rf_error("ricemathalgebras: %s: %s (code %d)%s%s%s%s", what, rm_algebras_error_kind_name(code),
             (int)code, field[0] ? ", field " : "", field, reason[0] ? ": " : "", reason);
}

static int8_t *gammas_in(SEXP v, size_t *out_len)
{
    if (TYPEOF(v) != INTSXP && TYPEOF(v) != REALSXP)
        Rf_error("ricemathalgebras: invalid_input: gammas must be numeric");
    size_t n = (size_t)XLENGTH(v);
    *out_len = n;
    int8_t *g = (int8_t *)R_alloc(n > 0 ? n : 1, sizeof(int8_t));
    g[0] = 0;
    for (size_t i = 0; i < n; i++) {
        double x = TYPEOF(v) == INTSXP ? (double)INTEGER(v)[i] : REAL(v)[i];
        if (x < -128.0 || x > 127.0 || x != (double)(int8_t)x)
            Rf_error("ricemathalgebras: invalid_input: gammas must be -1 or 1");
        g[i] = (int8_t)x;
    }
    return g;
}

static const double *vec_in(SEXP v, size_t *out_len)
{
    if (TYPEOF(v) != REALSXP)
        Rf_error("ricemathalgebras: invalid_input: element must be double");
    size_t n = (size_t)XLENGTH(v);
    *out_len = n;
    static const double dummy = 0.0;
    return n > 0 ? REAL(v) : &dummy;
}

SEXP rm_r_large(SEXP name_sexp, SEXP args)
{
    const char *name = CHAR(STRING_ELT(name_sexp, 0));
    RmAlgebrasErrorDetail d;
    memset(&d, 0, sizeof d);

    if (strcmp(name, "large_work_len") == 0) {
        double nv = Rf_asReal(VECTOR_ELT(args, 0));
        if (nv < 0.0 || nv != (double)(size_t)nv)
            return Rf_ScalarReal(0.0);
        size_t out = 0;
        int32_t code = rm_algebras_large_work_len((size_t)nv, &out, &d);
        if (code != 0)
            large_fail(name, code, &d);
        return Rf_ScalarReal((double)out);
    }

    size_t glen = 0;
    int8_t *g = gammas_in(VECTOR_ELT(args, 0), &glen);

    if (strcmp(name, "large_fast_multiplication_count") == 0 ||
        strcmp(name, "large_multiplication_count") == 0) {
        uint64_t out = 0;
        int32_t code = strcmp(name, "large_fast_multiplication_count") == 0
                           ? rm_algebras_large_fast_multiplication_count(g, glen, &out, &d)
                           : rm_algebras_large_multiplication_count(g, glen, &out, &d);
        if (code != 0)
            large_fail(name, code, &d);
        return Rf_ScalarReal((double)out);
    }

    size_t alen = 0;
    const double *a = vec_in(VECTOR_ELT(args, 1), &alen);
    size_t dim = (glen >= 1 && glen <= 12) ? ((size_t)1 << glen) : 1;

    if (strcmp(name, "norm_large") == 0) {
        double out = 0.0;
        int32_t code = rm_algebras_norm_large(g, glen, a, alen, &out, &d);
        if (code != 0)
            large_fail(name, code, &d);
        return Rf_ScalarReal(out);
    }

    if (strcmp(name, "conj_large") == 0) {
        SEXP out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)dim));
        int32_t code = rm_algebras_conj_large(g, glen, a, alen, REAL(out), dim, &d);
        UNPROTECT(1);
        if (code != 0)
            large_fail(name, code, &d);
        return out;
    }

    size_t blen = 0;
    const double *b = vec_in(VECTOR_ELT(args, 2), &blen);
    SEXP out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)dim));
    int32_t code = 0;
    if (strcmp(name, "mul_large_direct") == 0) {
        code = rm_algebras_mul_large_direct(g, glen, a, alen, b, blen, REAL(out), dim, &d);
    } else {
        size_t wlen = 0;
        rm_algebras_large_work_len(dim, &wlen, &d);
        if (wlen == 0)
            wlen = 1;
        double *work = (double *)R_alloc(wlen, sizeof(double));
        code = strcmp(name, "mul_large_fast") == 0
                   ? rm_algebras_mul_large_fast(g, glen, a, alen, b, blen, REAL(out), dim, work, wlen, &d)
                   : rm_algebras_mul_large(g, glen, a, alen, b, blen, REAL(out), dim, work, wlen, &d);
    }
    UNPROTECT(1);
    if (code != 0)
        large_fail(name, code, &d);
    return out;
}

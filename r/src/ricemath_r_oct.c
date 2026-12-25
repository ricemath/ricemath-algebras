/* Copyright (c) 2026 Kevin J. Rice. One .Call gateway for the integral quaternion and octonion,
 * zero-divisor and octonion-symmetry functions of the C library of ricemath-algebras. The R side
 * (r/R/oct.R) names the function; this file checks the types and the lengths, calls the C
 * library, and turns a C error code into an R error. An integral element holds doubled
 * coordinates (the value 1/2 is stored as 1) as whole R numbers of at most 2^53. */
#include <R.h>
#include <Rinternals.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_algebras.h"
#include "ricemath_algebras_octonion.h"

static void oct_fail(const char *what, int32_t code, const RmAlgebrasErrorDetail *d)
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

#define CHECK(nm, code, d)  \
    do {                    \
        if ((code) != 0)    \
            oct_fail(nm, (code), &(d)); \
    } while (0)

static SEXP arg(SEXP args, int k)
{
    if (TYPEOF(args) != VECSXP || k >= LENGTH(args))
        Rf_error("ricemathalgebras: invalid_input: a missing argument");
    return VECTOR_ELT(args, k);
}

static double *dbl_in(SEXP v, size_t len, const char *what)
{
    if (TYPEOF(v) != REALSXP || (size_t)XLENGTH(v) != len)
        Rf_error("ricemathalgebras: invalid_input: %s needs %zu numbers", what, len);
    return REAL(v);
}

static int64_t *int_in(SEXP v, size_t len, const char *what)
{
    if (TYPEOF(v) != REALSXP || (size_t)XLENGTH(v) != len)
        Rf_error("ricemathalgebras: invalid_input: %s needs %zu whole numbers", what, len);
    int64_t *o = (int64_t *)R_alloc(len + 1, sizeof(int64_t));
    for (size_t k = 0; k < len; k++) {
        double x = REAL(v)[k];
        if (!(x >= -9007199254740992.0 && x <= 9007199254740992.0) || x != (double)(int64_t)x)
            Rf_error("ricemathalgebras: invalid_input: %s must be whole numbers of at most 2^53",
                     what);
        o[k] = (int64_t)x;
    }
    return o;
}

static size_t size_in(SEXP v, const char *what)
{
    if (TYPEOF(v) != REALSXP || XLENGTH(v) != 1 || !(REAL(v)[0] >= 0) || REAL(v)[0] > 9007199254740992.0 ||
        REAL(v)[0] != (double)(uint64_t)REAL(v)[0])
        Rf_error("ricemathalgebras: invalid_input: %s must be one whole number of 0 or more", what);
    return (size_t)REAL(v)[0];
}

static SEXP from_i64(const int64_t *x, size_t n)
{
    SEXP o = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n));
    for (size_t k = 0; k < n; k++)
        REAL(o)[k] = (double)x[k];
    UNPROTECT(1);
    return o;
}

static SEXP from_f64(const double *x, size_t n)
{
    SEXP o = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n));
    memcpy(REAL(o), x, n * sizeof(double));
    UNPROTECT(1);
    return o;
}

static SEXP one(double x)
{
    return Rf_ScalarReal(x);
}

static SEXP pair(SEXP a, SEXP b)
{
    PROTECT(a);
    PROTECT(b);
    SEXP o = PROTECT(Rf_allocVector(VECSXP, 2));
    SET_VECTOR_ELT(o, 0, a);
    SET_VECTOR_ELT(o, 1, b);
    UNPROTECT(3);
    return o;
}

struct collect {
    int64_t *buf;
    size_t dim, count, cap;
};

static void collect_cb(const int64_t *e, void *ctx)
{
    struct collect *c = (struct collect *)ctx;
    if (c->count < c->cap) {
        memcpy(c->buf + c->count * c->dim, e, c->dim * sizeof(int64_t));
        c->count++;
    }
}

static const int8_t *sig_in(SEXP sig, size_t *len)
{
    R_xlen_t n = Rf_isNull(sig) ? 0 : XLENGTH(sig);
    int8_t *g = (int8_t *)R_alloc((size_t)n + 1, 1);
    for (R_xlen_t k = 0; k < n; k++) {
        int v = INTEGER(sig)[k];
        if (v == NA_INTEGER || v < -128 || v > 127)
            Rf_error("ricemathalgebras: invalid_input: a signature value is out of range");
        g[k] = (int8_t)v;
    }
    *len = (size_t)n;
    return g;
}

/* Integral quaternions (dim 4) and octonions (dim 8, with an order). */
static SEXP integral(const char *nm, SEXP args)
{
    RmAlgebrasErrorDetail d;
    memset(&d, 0, sizeof d);
    int32_t code = 0;
    int32_t flag = 0;
    int64_t o[8], r[8];
    uint64_t cnt = 0;
    int h = strncmp(nm, "hurwitz_", 8) == 0 || strcmp(nm, "is_hurwitz") == 0;
    size_t dim = h ? 4 : 8;
    size_t order = 0;
    int has_order = !h && strcmp(nm, "octonion_count") != 0 && strcmp(nm, "octonion_nearest_exact") != 0 &&
                    0;
    (void)has_order;
    int ai = 0;
    if (!h && strcmp(nm, "octonion_count") != 0) {
        order = size_in(arg(args, 0), "order");
        ai = 1;
    }
    if (strcmp(nm, "is_hurwitz") == 0 || strcmp(nm, "is_integral_octonion") == 0) {
        const int64_t *x = int_in(arg(args, ai), dim, "x");
        code = h ? rm_algebras_is_hurwitz(x, &flag, &d) : rm_algebras_is_integral_octonion(order, x, &flag, &d);
        CHECK(nm, code, d);
        return one(flag);
    }
    if (strcmp(nm, "hurwitz_mul") == 0 || strcmp(nm, "integral_octonion_mul") == 0) {
        const int64_t *a = int_in(arg(args, ai), dim, "a");
        const int64_t *b = int_in(arg(args, ai + 1), dim, "b");
        code = h ? rm_algebras_hurwitz_mul(a, b, o, &d) : rm_algebras_integral_octonion_mul(order, a, b, o, &d);
        CHECK(nm, code, d);
        return from_i64(o, dim);
    }
    if (strcmp(nm, "hurwitz_norm") == 0 || strcmp(nm, "octonion_norm") == 0) {
        const int64_t *a = int_in(arg(args, ai), dim, "a");
        code = h ? rm_algebras_hurwitz_norm(a, &o[0], &d) : rm_algebras_octonion_norm(order, a, &o[0], &d);
        CHECK(nm, code, d);
        return one((double)o[0]);
    }
    if (strcmp(nm, "hurwitz_count") == 0 || strcmp(nm, "octonion_count") == 0) {
        size_t n = size_in(arg(args, ai), "n");
        code = h ? rm_algebras_hurwitz_count(n, &cnt, &d) : rm_algebras_octonion_count(n, &cnt, &d);
        CHECK(nm, code, d);
        return one((double)cnt);
    }
    if (strcmp(nm, "hurwitz_for_each") == 0 || strcmp(nm, "octonion_for_each") == 0) {
        size_t n = size_in(arg(args, ai), "n");
        code = h ? rm_algebras_hurwitz_count(n, &cnt, &d) : rm_algebras_octonion_count(n, &cnt, &d);
        CHECK(nm, code, d);
        if (cnt > 5000000u)
            Rf_error("ricemathalgebras: no_value: too many elements to list");
        struct collect c = {(int64_t *)R_alloc((size_t)cnt * dim + 1, sizeof(int64_t)), dim, 0, (size_t)cnt};
        code = h ? rm_algebras_hurwitz_for_each(n, collect_cb, &c, &d)
                 : rm_algebras_octonion_for_each(order, n, collect_cb, &c, &d);
        CHECK(nm, code, d);
        return from_i64(c.buf, c.count * dim);
    }
    if (strcmp(nm, "hurwitz_unit") == 0 || strcmp(nm, "octonion_unit") == 0) {
        size_t i = size_in(arg(args, ai), "index");
        code = h ? rm_algebras_hurwitz_unit(i, o, &d) : rm_algebras_octonion_unit(order, i, o, &d);
        CHECK(nm, code, d);
        return from_i64(o, dim);
    }
    if (strcmp(nm, "hurwitz_nearest") == 0 || strcmp(nm, "octonion_nearest") == 0) {
        const double *p = dbl_in(arg(args, ai), dim, "p");
        code = h ? rm_algebras_hurwitz_nearest(p, o, &d) : rm_algebras_octonion_nearest(order, p, o, &d);
        CHECK(nm, code, d);
        return from_i64(o, dim);
    }
    if (strcmp(nm, "hurwitz_nearest_exact") == 0 || strcmp(nm, "octonion_nearest_exact") == 0) {
        const int64_t *num = int_in(arg(args, ai), dim, "num");
        const int64_t *den = int_in(arg(args, ai + 1), dim, "den");
        code = h ? rm_algebras_hurwitz_nearest_exact(num, den, o, &d)
                 : rm_algebras_octonion_nearest_exact(order, num, den, o, &d);
        CHECK(nm, code, d);
        return from_i64(o, dim);
    }
    int right = strcmp(nm, "hurwitz_div_rem_right") == 0 || strcmp(nm, "octonion_div_rem_right") == 0;
    int left = strcmp(nm, "hurwitz_div_rem_left") == 0 || strcmp(nm, "octonion_div_rem_left") == 0;
    if (right || left) {
        const int64_t *a = int_in(arg(args, ai), dim, "a");
        const int64_t *b = int_in(arg(args, ai + 1), dim, "b");
        if (h)
            code = right ? rm_algebras_hurwitz_div_rem_right(a, b, o, r, &d)
                         : rm_algebras_hurwitz_div_rem_left(a, b, o, r, &d);
        else
            code = right ? rm_algebras_octonion_div_rem_right(order, a, b, o, r, &d)
                         : rm_algebras_octonion_div_rem_left(order, a, b, o, r, &d);
        CHECK(nm, code, d);
        return pair(from_i64(o, dim), from_i64(r, dim));
    }
    Rf_error("ricemathalgebras: invalid_input: unknown function %s", nm);
    return R_NilValue;
}

/* Zero divisors; args: sig, side, v (and u, a, b, levels for the others). */
static SEXP zero_div(const char *nm, SEXP args)
{
    RmAlgebrasErrorDetail d;
    memset(&d, 0, sizeof d);
    int32_t code = 0;
    if (strcmp(nm, "zero_divisor_work_len") == 0 || strncmp(nm, "two_term_zero_divisor_", 22) == 0) {
        size_t levels = size_in(arg(args, 0), "levels");
        size_t w = 0, e = 0, p = 0;
        if (strcmp(nm, "zero_divisor_work_len") == 0) {
            code = rm_algebras_zero_divisor_work_len(levels, &w, &d);
            CHECK(nm, code, d);
            return one((double)w);
        }
        code = rm_algebras_two_term_zero_divisor_count(levels, &e, &p, &d);
        CHECK(nm, code, d);
        if (strcmp(nm, "two_term_zero_divisor_count") == 0) {
            double c[2] = {(double)e, (double)p};
            return from_f64(c, 2);
        }
        uint8_t *pl = (uint8_t *)R_alloc(2 * p + 2, 1);
        size_t total = 0;
        code = rm_algebras_two_term_zero_divisor_planes(levels, pl, p, &total, &d);
        CHECK(nm, code, d);
        SEXP o = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)(2 * p)));
        for (size_t k = 0; k < 2 * p; k++)
            REAL(o)[k] = (double)pl[k];
        UNPROTECT(1);
        return o;
    }
    if (strcmp(nm, "annihilator_angles") == 0 || strcmp(nm, "zero_divisor_from_octonions") == 0) {
        SEXP x = arg(args, 0), y = arg(args, 1);
        size_t xl = (size_t)XLENGTH(x), yl = (size_t)XLENGTH(y);
        double out[16];
        const double *xp = dbl_in(x, xl, "first argument");
        const double *yp = dbl_in(y, yl, "second argument");
        if (strcmp(nm, "annihilator_angles") == 0) {
            code = rm_algebras_annihilator_angles(xp, xl, yp, yl, out, 4, &d);
            CHECK(nm, code, d);
            return from_f64(out, 4);
        }
        code = rm_algebras_zero_divisor_from_octonions(xp, xl, yp, yl, out, 16, &d);
        CHECK(nm, code, d);
        return from_f64(out, 16);
    }
    size_t sl = 0;
    const int8_t *sg = sig_in(arg(args, 0), &sl);
    if (sl > 6)
        Rf_error("ricemathalgebras: invalid_input: the signature has at most 6 values");
    int32_t side = (int32_t)size_in(arg(args, 1), "side_code");
    size_t dim = (size_t)1 << sl, wl = 0;
    code = rm_algebras_zero_divisor_work_len(sl, &wl, &d);
    CHECK(nm, code, d);
    int fl = strcmp(nm, "is_zero_divisor_float_in") == 0 || strcmp(nm, "annihilator_float_in") == 0;
    int ann = strncmp(nm, "annihilator_", 12) == 0;
    int32_t flag = 0;
    size_t cnt = 0;
    if (fl) {
        const double *v = dbl_in(arg(args, 2), dim, "v");
        double *w = (double *)R_alloc(wl + 1, sizeof(double));
        if (!ann) {
            code = rm_algebras_is_zero_divisor_float_in(sg, sl, side, v, dim, w, wl, &flag, &d);
            CHECK(nm, code, d);
            return one(flag);
        }
        double *out = (double *)R_alloc(dim * dim + 1, sizeof(double));
        code = rm_algebras_annihilator_float_in(sg, sl, side, v, dim, w, wl, out, dim * dim, &cnt, &d);
        CHECK(nm, code, d);
        return from_f64(out, cnt * dim);
    }
    const int64_t *v = int_in(arg(args, 2), dim, "v");
    int64_t *w = (int64_t *)R_alloc(wl + 1, sizeof(int64_t));
    if (!ann) {
        code = rm_algebras_is_zero_divisor_in(sg, sl, side, v, dim, w, wl, &flag, &d);
        CHECK(nm, code, d);
        return one(flag);
    }
    int64_t *out = (int64_t *)R_alloc(dim * dim + 1, sizeof(int64_t));
    code = rm_algebras_annihilator_in(sg, sl, side, v, dim, w, wl, out, dim * dim, &cnt, &d);
    CHECK(nm, code, d);
    return from_i64(out, cnt * dim);
}

/* Octonion symmetries: the float form (T = double) and the exact form (T = int64_t). */
#define SYM_BODY(T, IN, FROM, SFX)                                                                  \
    do {                                                                                            \
        T out[896];                                                                                 \
        if (!strcmp(base, "derivation_matrix")) {                                                   \
            c = rm_algebras_derivation_matrix##SFX(IN(arg(args, 0), 8, "a"), IN(arg(args, 1), 8, "b"), out, &d); \
            CHECK(nm, c, d);                                                                        \
            return FROM(out, 64);                                                                   \
        }                                                                                           \
        if (!strcmp(base, "is_derivation") || !strcmp(base, "is_automorphism")) {                   \
            const T *m = IN(arg(args, 0), 64, "m");                                                 \
            c = base[3] == 'd' ? rm_algebras_is_derivation##SFX(m, &flag, &d)                       \
                               : rm_algebras_is_automorphism##SFX(m, &flag, &d);                    \
            CHECK(nm, c, d);                                                                        \
            return one(flag);                                                                       \
        }                                                                                           \
        if (!strcmp(base, "derivation_basis")) {                                                    \
            c = rm_algebras_derivation_basis##SFX(out, &d);                                         \
            CHECK(nm, c, d);                                                                        \
            return FROM(out, 896);                                                                  \
        }                                                                                           \
        if (!strcmp(base, "automorphism_from_triple")) {                                            \
            c = rm_algebras_automorphism_from_triple##SFX(IN(arg(args, 0), 24, "u"), out, &d);      \
            CHECK(nm, c, d);                                                                        \
            return FROM(out, 64);                                                                   \
        }                                                                                           \
        if (!strcmp(base, "triality_matrices")) {                                                   \
            c = rm_algebras_triality_matrices##SFX(IN(arg(args, 0), 24, "u"), out, &d);             \
            CHECK(nm, c, d);                                                                        \
            return FROM(out, 192);                                                                  \
        }                                                                                           \
        if (!strcmp(base, "triality_identity_holds")) {                                             \
            c = rm_algebras_triality_identity_holds##SFX(IN(arg(args, 0), 24, "u"), IN(arg(args, 1), 8, "x"), \
                                                         IN(arg(args, 2), 8, "y"), &flag, &d);      \
            CHECK(nm, c, d);                                                                        \
            return one(flag);                                                                       \
        }                                                                                           \
    } while (0)

static SEXP symmetry(const char *nm, SEXP args)
{
    RmAlgebrasErrorDetail d;
    memset(&d, 0, sizeof d);
    int32_t c = 0, flag = 0;
    size_t len = strlen(nm);
    int exact = len > 4 && strcmp(nm + len - 4, "_i64") == 0;
    char base[64];
    if (len >= sizeof base)
        Rf_error("ricemathalgebras: invalid_input: unknown function");
    memcpy(base, nm, len + 1);
    if (exact)
        base[len - 4] = 0;
    if (exact)
        SYM_BODY(int64_t, int_in, from_i64, _i64);
    else {
        SYM_BODY(double, dbl_in, from_f64, );
        double out[64];
        if (!strcmp(nm, "derivation_defect") || !strcmp(nm, "automorphism_defect")) {
            double x = 0;
            const double *m = dbl_in(arg(args, 0), 64, "m");
            c = nm[0] == 'd' ? rm_algebras_derivation_defect(m, &x, &d) : rm_algebras_automorphism_defect(m, &x, &d);
            CHECK(nm, c, d);
            return one(x);
        }
        if (!strcmp(nm, "automorphism_from_triple_float")) {
            double tol = dbl_in(arg(args, 1), 1, "tol")[0];
            c = rm_algebras_automorphism_from_triple_float(dbl_in(arg(args, 0), 24, "u"), tol, out, &d);
            CHECK(nm, c, d);
            return from_f64(out, 64);
        }
        if (!strcmp(nm, "exp_derivation")) {
            double df = 0;
            c = rm_algebras_exp_derivation(dbl_in(arg(args, 0), 64, "d"), out, &df, &d);
            CHECK(nm, c, d);
            return pair(from_f64(out, 64), one(df));
        }
    }
    Rf_error("ricemathalgebras: invalid_input: unknown function %s", nm);
    return R_NilValue;
}

SEXP rm_r_oct(SEXP group, SEXP name, SEXP args)
{
    if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1 || TYPEOF(group) != INTSXP || XLENGTH(group) != 1)
        Rf_error("ricemathalgebras: invalid_input: a function name is needed");
    const char *nm = CHAR(STRING_ELT(name, 0));
    switch (INTEGER(group)[0]) {
    case 0:
        return integral(nm, args);
    case 1:
        return zero_div(nm, args);
    default:
        return symmetry(nm, args);
    }
}

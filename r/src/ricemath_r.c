/* Copyright (c) 2026 Kevin J. Rice. .Call wrappers over the C library of ricemath-algebras. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <stdint.h>
#include <string.h>

#include "ricemath_algebras.h"

typedef void (*Generic)(void);
typedef int32_t (*FnSigA)(const int8_t *, size_t, const double *, size_t, double *, size_t,
                          RmAlgebrasErrorDetail *);
typedef int32_t (*FnSigAB)(const int8_t *, size_t, const double *, size_t, const double *, size_t,
                           double *, size_t, RmAlgebrasErrorDetail *);
typedef int32_t (*FnSigABC)(const int8_t *, size_t, const double *, size_t, const double *, size_t,
                            const double *, size_t, double *, size_t, RmAlgebrasErrorDetail *);
typedef int32_t (*FnSigAP)(const int8_t *, size_t, const double *, size_t, double, double *, size_t,
                           RmAlgebrasErrorDetail *);
typedef int32_t (*FnNorm)(const int8_t *, size_t, const double *, size_t, double *,
                          RmAlgebrasErrorDetail *);
typedef int32_t (*FnX)(const double *, size_t, double *, size_t, RmAlgebrasErrorDetail *);
typedef int32_t (*FnXP)(const double *, size_t, double, double *, size_t, RmAlgebrasErrorDetail *);
typedef int32_t (*FnZ)(const double *, double *, RmAlgebrasErrorDetail *);
typedef int32_t (*FnZZ)(const double *, const double *, double *, RmAlgebrasErrorDetail *);
typedef int32_t (*FnPolar)(double, double, double *, RmAlgebrasErrorDetail *);
typedef int32_t (*FnFlag)(const int8_t *, size_t, int32_t *, RmAlgebrasErrorDetail *);
typedef int32_t (*FnPair)(const int8_t *, size_t, const double *, size_t, const double *, size_t,
                          int32_t *, RmAlgebrasErrorDetail *);
typedef int32_t (*FnKind)(const double *, int8_t *, RmAlgebrasErrorDetail *);

enum Shape { SIG_A, SIG_AB, SIG_ABC, SIG_AP, NORM, X, XP, Z, ZZ, POLAR, FLAG, PAIR, KIND };

typedef struct {
    const char *name;
    enum Shape shape;
    Generic fn;
} Entry;

#define E(n, s, f) { n, s, (Generic)(f) }
static const Entry TABLE[] = {
    E("mul", SIG_AB, rm_algebras_cd_mul),
    E("conj", SIG_A, rm_algebras_cd_conj),
    E("norm", NORM, rm_algebras_cd_norm),
    E("inverse", SIG_A, rm_algebras_division_inverse),
    E("div_right", SIG_AB, rm_algebras_division_div_right),
    E("div_left", SIG_AB, rm_algebras_division_div_left),
    E("commutator", SIG_AB, rm_algebras_division_commutator),
    E("associator", SIG_ABC, rm_algebras_division_associator),
    E("moufang_left", SIG_ABC, rm_algebras_division_moufang_left),
    E("moufang_right", SIG_ABC, rm_algebras_division_moufang_right),
    E("moufang_middle", SIG_ABC, rm_algebras_division_moufang_middle),
    E("exp", SIG_A, rm_algebras_exp),
    E("ln", SIG_A, rm_algebras_ln),
    E("powf", SIG_AP, rm_algebras_powf),
    E("sin", SIG_A, rm_algebras_sin),
    E("cos", SIG_A, rm_algebras_cos),
    E("sinh", SIG_A, rm_algebras_sinh),
    E("cosh", SIG_A, rm_algebras_cosh),
    E("left_mul_matrix", SIG_A, rm_algebras_left_mul_matrix),
    E("right_mul_matrix", SIG_A, rm_algebras_right_mul_matrix),
    E("dual_sin", X, rm_algebras_dual_sin),
    E("dual_cos", X, rm_algebras_dual_cos),
    E("dual_tan", X, rm_algebras_dual_tan),
    E("dual_sinh", X, rm_algebras_dual_sinh),
    E("dual_cosh", X, rm_algebras_dual_cosh),
    E("dual_tanh", X, rm_algebras_dual_tanh),
    E("dual_atan", X, rm_algebras_dual_atan),
    E("dual_sqrt", X, rm_algebras_dual_sqrt),
    E("dual_asin", X, rm_algebras_dual_asin),
    E("dual_acos", X, rm_algebras_dual_acos),
    E("dual_asinh", X, rm_algebras_dual_asinh),
    E("dual_acosh", X, rm_algebras_dual_acosh),
    E("dual_atanh", X, rm_algebras_dual_atanh),
    E("dual_exp_m1", X, rm_algebras_dual_exp_m1),
    E("dual_ln_1p", X, rm_algebras_dual_ln_1p),
    E("dual_powf", XP, rm_algebras_dual_powf),
    E("cross7", ZZ, rm_algebras_cross7),
    E("split_polar", Z, rm_algebras_split_polar),
    E("to_null_basis", Z, rm_algebras_to_null_basis),
    E("from_null_basis", Z, rm_algebras_from_null_basis),
    E("split_sqrt", Z, rm_algebras_split_sqrt),
    E("split_sin", Z, rm_algebras_split_sin),
    E("split_cos", Z, rm_algebras_split_cos),
    E("split_quaternion_to_matrix", Z, rm_algebras_split_quaternion_to_matrix),
    E("split_quaternion_from_matrix", Z, rm_algebras_split_quaternion_from_matrix),
    E("split_from_polar", POLAR, rm_algebras_split_from_polar),
    E("split_quaternion_kind", KIND, rm_algebras_split_quaternion_kind),
    E("is_commutative", FLAG, rm_algebras_is_commutative),
    E("is_associative", FLAG, rm_algebras_is_associative),
    E("is_alternative", FLAG, rm_algebras_is_alternative),
    E("is_flexible", FLAG, rm_algebras_is_flexible),
    E("is_composition", FLAG, rm_algebras_is_composition),
    E("is_zero_divisor_pair", PAIR, rm_algebras_is_zero_divisor_pair),
};
#undef E

/* Stop the R call with a message that names the kind, the argument position and the reason. */
static void fail(const char *what, int32_t code, const RmAlgebrasErrorDetail *d)
{
    char reason[sizeof d->reason + 1];
    char field[sizeof d->field + 1];
    memcpy(reason, d->reason, sizeof d->reason);
    reason[sizeof d->reason] = 0;
    memcpy(field, d->field, sizeof d->field);
    field[sizeof d->field] = 0;
    int position = (int)(code >> 8);
    if (position > 0)
        Rf_error("ricemathalgebras: %s: %s (code %d, argument %d)%s%s%s%s", what,
                 rm_algebras_error_kind_name(code), (int)code, position,
                 field[0] ? ", field " : "", field, reason[0] ? ": " : "", reason);
    Rf_error("ricemathalgebras: %s: %s (code %d)%s%s%s%s", what, rm_algebras_error_kind_name(code),
             (int)code, field[0] ? ", field " : "", field, reason[0] ? ": " : "", reason);
}

static const double *dvec(SEXP list, R_xlen_t i, size_t *len)
{
    if (TYPEOF(list) != VECSXP || i >= XLENGTH(list))
        Rf_error("ricemathalgebras: internal error, argument list is too short");
    SEXP x = VECTOR_ELT(list, i);
    if (TYPEOF(x) != REALSXP)
        Rf_error("ricemathalgebras: an argument must be a numeric vector");
    *len = (size_t)XLENGTH(x);
    return REAL(x);
}

static const int8_t *gammas(SEXP sig, size_t *len)
{
    if (Rf_isNull(sig)) {
        *len = 0;
        return (const int8_t *)R_alloc(1, 1);
    }
    if (TYPEOF(sig) != INTSXP)
        Rf_error("ricemathalgebras: the signature must be an integer vector");
    R_xlen_t n = XLENGTH(sig);
    int8_t *g = (int8_t *)R_alloc((size_t)n + 1, 1);
    for (R_xlen_t k = 0; k < n; k++) {
        int v = INTEGER(sig)[k];
        if (v == NA_INTEGER || v < -128 || v > 127)
            Rf_error("ricemathalgebras: a signature value is out of range");
        g[k] = (int8_t)v;
    }
    *len = (size_t)n;
    return g;
}

static size_t out_size(SEXP outlen)
{
    if (TYPEOF(outlen) != INTSXP || XLENGTH(outlen) != 1 || INTEGER(outlen)[0] < 0)
        Rf_error("ricemathalgebras: internal error, bad output length");
    return (size_t)INTEGER(outlen)[0];
}

static void need(size_t len, size_t want)
{
    if (len != want)
        Rf_error("ricemathalgebras: invalid_input: the argument must have exactly %d values",
                 (int)want);
}

SEXP rm_r_call(SEXP name, SEXP sig, SEXP vecs, SEXP scalars, SEXP outlen)
{
    if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1)
        Rf_error("ricemathalgebras: internal error, bad function name");
    const char *nm = CHAR(STRING_ELT(name, 0));
    const Entry *e = NULL;
    for (size_t k = 0; k < sizeof TABLE / sizeof TABLE[0]; k++)
        if (strcmp(TABLE[k].name, nm) == 0)
            e = &TABLE[k];
    if (e == NULL)
        Rf_error("ricemathalgebras: unknown function %s", nm);
    if (TYPEOF(scalars) != REALSXP)
        Rf_error("ricemathalgebras: internal error, bad scalars");
    size_t n = out_size(outlen);
    size_t sl = 0, al = 0, bl = 0, cl = 0;
    const int8_t *s = gammas(sig, &sl);
    const double *a = NULL, *b = NULL, *c = NULL;
    if (XLENGTH(vecs) > 0)
        a = dvec(vecs, 0, &al);
    if (XLENGTH(vecs) > 1)
        b = dvec(vecs, 1, &bl);
    if (XLENGTH(vecs) > 2)
        c = dvec(vecs, 2, &cl);
    double p = XLENGTH(scalars) > 0 ? REAL(scalars)[0] : 0.0;
    double q = XLENGTH(scalars) > 1 ? REAL(scalars)[1] : 0.0;
    RmAlgebrasErrorDetail d;
    memset(&d, 0, sizeof d);
    int32_t code = 0;
    int is_int = (e->shape == FLAG || e->shape == PAIR || e->shape == KIND);
    SEXP out = PROTECT(Rf_allocVector(is_int ? INTSXP : REALSXP, is_int ? 1 : (R_xlen_t)n));
    double *o = is_int ? NULL : REAL(out);
    if (o != NULL)
        memset(o, 0, n * sizeof(double));
    switch (e->shape) {
    case SIG_A: code = ((FnSigA)e->fn)(s, sl, a, al, o, n, &d); break;
    case SIG_AB: code = ((FnSigAB)e->fn)(s, sl, a, al, b, bl, o, n, &d); break;
    case SIG_ABC: code = ((FnSigABC)e->fn)(s, sl, a, al, b, bl, c, cl, o, n, &d); break;
    case SIG_AP: code = ((FnSigAP)e->fn)(s, sl, a, al, p, o, n, &d); break;
    case NORM:
        need(n, 1);
        code = ((FnNorm)e->fn)(s, sl, a, al, o, &d);
        break;
    case X: code = ((FnX)e->fn)(a, al, o, n, &d); break;
    case XP: code = ((FnXP)e->fn)(a, al, p, o, n, &d); break;
    case Z:
        need(al, n);
        code = ((FnZ)e->fn)(a, o, &d);
        break;
    case ZZ:
        need(al, n);
        need(bl, n);
        code = ((FnZZ)e->fn)(a, b, o, &d);
        break;
    case POLAR:
        need(n, 2);
        code = ((FnPolar)e->fn)(p, q, o, &d);
        break;
    case FLAG: {
        int32_t r = 0;
        code = ((FnFlag)e->fn)(s, sl, &r, &d);
        INTEGER(out)[0] = (int)r;
        break;
    }
    case PAIR: {
        int32_t r = 0;
        code = ((FnPair)e->fn)(s, sl, a, al, b, bl, &r, &d);
        INTEGER(out)[0] = (int)r;
        break;
    }
    case KIND: {
        int8_t r = 0;
        need(al, 4);
        code = ((FnKind)e->fn)(a, &r, &d);
        INTEGER(out)[0] = (int)r;
        break;
    }
    }
    if (code != 0)
        fail(nm, code, &d);
    UNPROTECT(1);
    return out;
}

SEXP rm_r_basis_product(SEXP sig, SEXP ij)
{
    size_t sl = 0;
    const int8_t *s = gammas(sig, &sl);
    if (TYPEOF(ij) != REALSXP || XLENGTH(ij) != 2)
        Rf_error("ricemathalgebras: internal error, bad indexes");
    double di = REAL(ij)[0], dj = REAL(ij)[1];
    if (!(di >= 0 && dj >= 0 && di < 1e15 && dj < 1e15) || di != (double)(size_t)di ||
        dj != (double)(size_t)dj)
        Rf_error("ricemathalgebras: basis_product: invalid_input: an index is not a whole "
                 "number of 0 or more");
    int8_t sign = 0;
    size_t index = 0;
    RmAlgebrasErrorDetail d;
    memset(&d, 0, sizeof d);
    int32_t code = rm_algebras_basis_product(s, sl, (size_t)di, (size_t)dj, &sign, &index, &d);
    if (code != 0)
        fail("basis_product", code, &d);
    SEXP out = PROTECT(Rf_allocVector(REALSXP, 2));
    REAL(out)[0] = (double)sign;
    REAL(out)[1] = (double)index;
    UNPROTECT(1);
    return out;
}

SEXP rm_r_zero_divisors(SEXP sig)
{
    size_t sl = 0, total = 0;
    const int8_t *s = gammas(sig, &sl);
    RmAlgebrasErrorDetail d;
    memset(&d, 0, sizeof d);
    int8_t probe[1][6] = { { 0 } };
    int32_t code = rm_algebras_two_term_zero_divisors(s, sl, probe, 0, &total, &d);
    if (code != 0)
        fail("two_term_zero_divisors", code, &d);
    int8_t(*buf)[6] = (int8_t(*)[6])R_alloc(total + 1, 6);
    memset(buf, 0, (total + 1) * 6);
    size_t again = 0;
    code = rm_algebras_two_term_zero_divisors(s, sl, buf, total, &again, &d);
    if (code != 0)
        fail("two_term_zero_divisors", code, &d);
    SEXP out = PROTECT(Rf_allocVector(INTSXP, (R_xlen_t)(total * 6)));
    for (size_t k = 0; k < total; k++)
        for (size_t m = 0; m < 6; m++)
            INTEGER(out)[k * 6 + m] = (int)buf[k][m];
    UNPROTECT(1);
    return out;
}

SEXP rm_r_version(void)
{
    return Rf_mkString(rm_algebras_version());
}

SEXP rm_r_ratio(SEXP, SEXP);
SEXP rm_r_exact(SEXP, SEXP, SEXP, SEXP);
SEXP rm_r_big(SEXP, SEXP, SEXP);
SEXP rm_r_interval(SEXP, SEXP, SEXP, SEXP);
SEXP rm_r_brackets(SEXP, SEXP, SEXP, SEXP, SEXP, SEXP, SEXP);
SEXP rm_r_fast_mul(SEXP, SEXP, SEXP);
SEXP rm_r_rotation(SEXP, SEXP, SEXP, SEXP);
SEXP rm_r_rotation_conv(SEXP, SEXP, SEXP);
SEXP rm_r_rotation_u(SEXP, SEXP, SEXP, SEXP, SEXP);
SEXP rm_r_mul_u(SEXP, SEXP, SEXP, SEXP, SEXP);
SEXP rm_r_exact_more(SEXP, SEXP, SEXP, SEXP, SEXP);
SEXP rm_r_div_u(SEXP, SEXP, SEXP, SEXP, SEXP, SEXP);
SEXP rm_r_evaluate_u(SEXP, SEXP, SEXP, SEXP, SEXP);
SEXP rm_r_octonion_table(SEXP, SEXP);
SEXP rm_r_oct(SEXP, SEXP, SEXP);
SEXP rm_r_large(SEXP, SEXP);

static const R_CallMethodDef CALLS[] = {
    { "rm_r_ratio", (DL_FUNC)&rm_r_ratio, 2 },
    { "rm_r_exact", (DL_FUNC)&rm_r_exact, 4 },
    { "rm_r_big", (DL_FUNC)&rm_r_big, 3 },
    { "rm_r_interval", (DL_FUNC)&rm_r_interval, 4 },
    { "rm_r_brackets", (DL_FUNC)&rm_r_brackets, 7 },
    { "rm_r_fast_mul", (DL_FUNC)&rm_r_fast_mul, 3 },
    { "rm_r_rotation", (DL_FUNC)&rm_r_rotation, 4 },
    { "rm_r_rotation_conv", (DL_FUNC)&rm_r_rotation_conv, 3 },
    { "rm_r_rotation_u", (DL_FUNC)&rm_r_rotation_u, 5 },
    { "rm_r_mul_u", (DL_FUNC)&rm_r_mul_u, 5 },
    { "rm_r_exact_more", (DL_FUNC)&rm_r_exact_more, 5 },
    { "rm_r_div_u", (DL_FUNC)&rm_r_div_u, 6 },
    { "rm_r_evaluate_u", (DL_FUNC)&rm_r_evaluate_u, 5 },
    { "rm_r_octonion_table", (DL_FUNC)&rm_r_octonion_table, 2 },
    { "rm_r_oct", (DL_FUNC)&rm_r_oct, 3 },
    { "rm_r_large", (DL_FUNC)&rm_r_large, 2 },
    { "rm_r_call", (DL_FUNC)&rm_r_call, 5 },
    { "rm_r_basis_product", (DL_FUNC)&rm_r_basis_product, 2 },
    { "rm_r_zero_divisors", (DL_FUNC)&rm_r_zero_divisors, 1 },
    { "rm_r_version", (DL_FUNC)&rm_r_version, 0 },
    { NULL, NULL, 0 },
};

void R_init_ricemathalgebras(DllInfo *info)
{
    R_registerRoutines(info, NULL, CALLS, NULL, NULL);
    R_useDynamicSymbols(info, FALSE);
}

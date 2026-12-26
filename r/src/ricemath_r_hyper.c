/* Copyright (c) 2026 Kevin J. Rice. .Call wrappers of the exact, interval, rotation and table
 * functions of the C library of ricemath-algebras. A fraction is text "n/d" or "n". */
#include <R.h>
#include <Rinternals.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_algebras.h"
#include "ricemath_algebras_exact.h"

static void fail(const char *what, int32_t code, const RmAlgebrasErrorDetail *d)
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

static const int8_t *gam(SEXP sig, size_t *len)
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

/* Decimal text to a 128-bit integer; false when the text is not a whole number or is too big. */
static int parse_i128(const char *s, size_t len, rm_algebras_i128 *out)
{
    size_t k = 0;
    int neg = 0;
    if (k < len && (s[k] == '-' || s[k] == '+'))
        neg = s[k++] == '-';
    if (k == len)
        return 0;
    unsigned __int128 acc = 0;
    const unsigned __int128 limit = ((unsigned __int128)1 << 127) - 1;
    for (; k < len; k++) {
        if (s[k] < '0' || s[k] > '9')
            return 0;
        unsigned d = (unsigned)(s[k] - '0');
        if (acc > (limit - d) / 10)
            return 0;
        acc = acc * 10 + d;
    }
    *out = neg ? -(rm_algebras_i128)acc : (rm_algebras_i128)acc;
    return 1;
}

static RmAlgebrasRatio parse_ratio(SEXP x, R_xlen_t i)
{
    if (TYPEOF(x) != STRSXP || NA_STRING == STRING_ELT(x, i))
        Rf_error("ricemathalgebras: invalid_input: a fraction must be text \"n/d\"");
    const char *s = CHAR(STRING_ELT(x, i));
    const char *slash = strchr(s, '/');
    RmAlgebrasRatio r = { 0, 1 };
    size_t nl = slash ? (size_t)(slash - s) : strlen(s);
    if (!parse_i128(s, nl, &r.num) || (slash && !parse_i128(slash + 1, strlen(slash + 1), &r.den)))
        Rf_error("ricemathalgebras: invalid_input: bad fraction text \"%s\"", s);
    return r;
}

static void fmt_i128(rm_algebras_i128 v, char *buf)
{
    char tmp[48];
    size_t n = 0;
    int neg = v < 0;
    unsigned __int128 u = neg ? (unsigned __int128)0 - (unsigned __int128)v : (unsigned __int128)v;
    do {
        tmp[n++] = (char)('0' + (int)(u % 10));
        u /= 10;
    } while (u != 0);
    size_t o = 0;
    if (neg)
        buf[o++] = '-';
    while (n > 0)
        buf[o++] = tmp[--n];
    buf[o] = 0;
}

static SEXP mk_ratio(const RmAlgebrasRatio *r)
{
    char a[48], b[48], t[100];
    fmt_i128(r->num, a);
    fmt_i128(r->den, b);
    snprintf(t, sizeof t, "%s/%s", a, b);
    return Rf_mkChar(t);
}

/* R_alloc gives 8-byte alignment; a 128-bit integer needs 16. */
static RmAlgebrasRatio *alloc_ratios(size_t n)
{
    char *raw = R_alloc(n * sizeof(RmAlgebrasRatio) + 32, 1);
    uintptr_t p = ((uintptr_t)raw + 15u) & ~(uintptr_t)15u;
    return (RmAlgebrasRatio *)p;
}

static RmAlgebrasRatio *ratios(SEXP x, size_t *len)
{
    R_xlen_t n = TYPEOF(x) == STRSXP ? XLENGTH(x) : 0;
    if (TYPEOF(x) != STRSXP)
        Rf_error("ricemathalgebras: invalid_input: fractions must be a character vector");
    RmAlgebrasRatio *r = alloc_ratios((size_t)n + 1);
    for (R_xlen_t k = 0; k < n; k++)
        r[k] = parse_ratio(x, k);
    *len = (size_t)n;
    return r;
}

static SEXP ratio_vec(const RmAlgebrasRatio *r, size_t n)
{
    SEXP out = PROTECT(Rf_allocVector(STRSXP, (R_xlen_t)n));
    for (size_t k = 0; k < n; k++)
        SET_STRING_ELT(out, (R_xlen_t)k, mk_ratio(&r[k]));
    UNPROTECT(1);
    return out;
}

/* op: 0 new, 1 inverse. */
SEXP rm_r_ratio(SEXP op, SEXP x)
{
    size_t n = 0;
    RmAlgebrasRatio *a = ratios(x, &n);
    if (n != 1)
        Rf_error("ricemathalgebras: invalid_input: one fraction is needed");
    RmAlgebrasRatio o = { 0, 1 };
    RmAlgebrasErrorDetail d;
    memset(&d, 0, sizeof d);
    int32_t code = INTEGER(op)[0] == 0 ? rm_algebras_ratio_new(a, &o, &d)
                                       : rm_algebras_ratio_inverse(a, &o, &d);
    if (code != 0)
        fail(INTEGER(op)[0] == 0 ? "ratio_new" : "ratio_inverse", code, &d);
    return ratio_vec(&o, 1);
}

/* op: 0 mul, 1 conj, 2 norm. */
SEXP rm_r_exact(SEXP op, SEXP sig, SEXP a, SEXP b)
{
    size_t sl = 0, al = 0, bl = 0;
    const int8_t *s = gam(sig, &sl);
    RmAlgebrasRatio *x = ratios(a, &al);
    int k = INTEGER(op)[0];
    RmAlgebrasErrorDetail d;
    memset(&d, 0, sizeof d);
    int32_t code;
    size_t n = sl < 20 ? ((size_t)1 << sl) : 0;
    RmAlgebrasRatio *o = alloc_ratios(n + 1);
    memset(o, 0, (n + 1) * sizeof *o);
    if (k == 0) {
        RmAlgebrasRatio *y = ratios(b, &bl);
        code = rm_algebras_exact_mul(s, sl, x, al, y, bl, o, n, &d);
    } else if (k == 1) {
        code = rm_algebras_exact_conj(s, sl, x, al, o, n, &d);
    } else {
        n = 1;
        code = rm_algebras_exact_norm(s, sl, x, al, o, &d);
    }
    if (code != 0)
        fail(k == 0 ? "exact_mul" : k == 1 ? "exact_conj" : "exact_norm", code, &d);
    return ratio_vec(o, n);
}

/* op: 0 associator_exact(a,b,c), 1 inverse_exact(a), 2 div_right_exact(a,b), 3 div_left_exact(a,b),
 * 4 zero_divisor_quartic(a), 5 left_determinant(a). The fractions are text. */
SEXP rm_r_exact_more(SEXP op, SEXP sig, SEXP a, SEXP b, SEXP c)
{
    size_t sl = 0, al = 0, bl = 0, cl = 0;
    const int8_t *s = gam(sig, &sl);
    RmAlgebrasRatio *x = ratios(a, &al);
    int k = INTEGER(op)[0];
    RmAlgebrasErrorDetail d;
    memset(&d, 0, sizeof d);
    int32_t code = 0;
    const char *nm = "exact";
    size_t n = sl < 20 ? ((size_t)1 << sl) : 0;
    if (k >= 4)
        n = 1;
    RmAlgebrasRatio *o = alloc_ratios(n + 1);
    memset(o, 0, (n + 1) * sizeof *o);
    if (k == 0) {
        RmAlgebrasRatio *y = ratios(b, &bl);
        RmAlgebrasRatio *z = ratios(c, &cl);
        code = rm_algebras_associator_exact(s, sl, x, al, y, bl, z, cl, o, n, &d);
        nm = "associator_exact";
    } else if (k == 1) {
        code = rm_algebras_inverse_exact(s, sl, x, al, o, n, &d);
        nm = "inverse_exact";
    } else if (k == 2 || k == 3) {
        RmAlgebrasRatio *y = ratios(b, &bl);
        code = k == 2 ? rm_algebras_div_right_exact(s, sl, x, al, y, bl, o, n, &d)
                      : rm_algebras_div_left_exact(s, sl, x, al, y, bl, o, n, &d);
        nm = k == 2 ? "div_right_exact" : "div_left_exact";
    } else if (k == 4) {
        code = rm_algebras_zero_divisor_quartic(x, al, o, &d);
        nm = "zero_divisor_quartic";
    } else {
        code = rm_algebras_left_determinant(x, al, o, &d);
        nm = "left_determinant";
    }
    if (code != 0)
        fail(nm, code, &d);
    return ratio_vec(o, n);
}

/* op: 0 normalize, 1 quotient. The text of a big fraction has any length. */
SEXP rm_r_big(SEXP op, SEXP x, SEXP y)
{
    if (TYPEOF(x) != STRSXP || XLENGTH(x) != 1 || NA_STRING == STRING_ELT(x, 0))
        Rf_error("ricemathalgebras: invalid_input: a big fraction must be one text");
    int k = INTEGER(op)[0];
    const char *xs = CHAR(STRING_ELT(x, 0));
    const char *ys = NULL;
    if (k == 1) {
        if (TYPEOF(y) != STRSXP || XLENGTH(y) != 1 || NA_STRING == STRING_ELT(y, 0))
            Rf_error("ricemathalgebras: invalid_input: a big fraction must be one text");
        ys = CHAR(STRING_ELT(y, 0));
    }
    RmAlgebrasErrorDetail d;
    memset(&d, 0, sizeof d);
    size_t need = 0;
    int32_t code = k == 0 ? rm_algebras_big_ratio_normalize(xs, NULL, 0, &need, &d)
                          : rm_algebras_big_ratio_quotient(xs, ys, NULL, 0, &need, &d);
    if (code != 0)
        fail(k == 0 ? "big_ratio_normalize" : "big_ratio_quotient", code, &d);
    char *buf = R_alloc(need + 1, 1);
    memset(buf, 0, need + 1);
    size_t again = 0;
    code = k == 0 ? rm_algebras_big_ratio_normalize(xs, buf, need, &again, &d)
                  : rm_algebras_big_ratio_quotient(xs, ys, buf, need, &again, &d);
    if (code != 0)
        fail(k == 0 ? "big_ratio_normalize" : "big_ratio_quotient", code, &d);
    return Rf_ScalarString(Rf_mkChar(buf));
}

static const double *dv(SEXP x, size_t *len)
{
    if (TYPEOF(x) != REALSXP)
        Rf_error("ricemathalgebras: invalid_input: an argument must be a numeric vector");
    *len = (size_t)XLENGTH(x);
    return REAL(x);
}

static size_t want(SEXP x, size_t n)
{
    size_t l = 0;
    dv(x, &l);
    if (l != n)
        Rf_error("ricemathalgebras: invalid_input: the argument must have exactly %d values",
                 (int)n);
    return l;
}

/* Intervals are vectors lo1, hi1, lo2, hi2, ... (an n by 2 matrix read by row). op: 0 mul, 1 inverse,
 * 2 norm. */
SEXP rm_r_interval(SEXP op, SEXP sig, SEXP a, SEXP b)
{
    size_t sl = 0, al = 0, bl = 0;
    const int8_t *s = gam(sig, &sl);
    const double *x = dv(a, &al);
    int k = INTEGER(op)[0];
    if (al % 2 != 0)
        Rf_error("ricemathalgebras: invalid_input: an interval list holds pairs lo, hi");
    size_t n = sl < 20 ? ((size_t)1 << sl) : 0;
    RmAlgebrasErrorDetail d;
    memset(&d, 0, sizeof d);
    RmAlgebrasInterval *o = (RmAlgebrasInterval *)R_alloc(n + 1, sizeof *o);
    memset(o, 0, (n + 1) * sizeof *o);
    int32_t code;
    if (k == 0) {
        const double *y = dv(b, &bl);
        if (bl % 2 != 0)
            Rf_error("ricemathalgebras: invalid_input: an interval list holds pairs lo, hi");
        code = rm_algebras_interval_mul(s, sl, (const RmAlgebrasInterval *)x, al / 2,
                                        (const RmAlgebrasInterval *)y, bl / 2, o, n, &d);
    } else if (k == 1) {
        code = rm_algebras_interval_inverse(s, sl, (const RmAlgebrasInterval *)x, al / 2, o, n, &d);
    } else {
        n = 1;
        code = rm_algebras_interval_norm(s, sl, (const RmAlgebrasInterval *)x, al / 2, o, &d);
    }
    if (code != 0)
        fail(k == 0 ? "interval_mul" : k == 1 ? "interval_inverse" : "interval_norm", code, &d);
    SEXP out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)(2 * n)));
    for (size_t j = 0; j < n; j++) {
        REAL(out)[2 * j] = o[j].lo;
        REAL(out)[2 * j + 1] = o[j].hi;
    }
    UNPROTECT(1);
    return out;
}

typedef int32_t (*FnProd)(const double *, size_t, const double *, size_t, double *, size_t,
                          RmAlgebrasErrorDetail *);

/* op: 0 quaternion, 1 octonion, 2 split octonion. */
SEXP rm_r_fast_mul(SEXP op, SEXP a, SEXP b)
{
    static const FnProd F[3] = { rm_algebras_quaternion_mul, rm_algebras_octonion_mul,
                                 rm_algebras_split_octonion_mul };
    static const char *N[3] = { "quaternion_mul", "octonion_mul", "split_octonion_mul" };
    int k = INTEGER(op)[0];
    size_t n = k == 0 ? 4 : 8, al = 0, bl = 0;
    const double *x = dv(a, &al);
    const double *y = dv(b, &bl);
    SEXP out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n));
    memset(REAL(out), 0, n * sizeof(double));
    RmAlgebrasErrorDetail d;
    memset(&d, 0, sizeof d);
    int32_t code = F[k](x, al, y, bl, REAL(out), n, &d);
    if (code != 0)
        fail(N[k], code, &d);
    UNPROTECT(1);
    return out;
}

/* op: 0 rotate(q,v), 1 matrix(q), 2 axis_angle(axis, angle), 3 angle_between(a,b), 4 slerp(a,b,t).
 * Arguments: p1, p2 vectors; t scalar. */
SEXP rm_r_rotation(SEXP op, SEXP p1, SEXP p2, SEXP t)
{
    int k = INTEGER(op)[0];
    size_t l = 0;
    const double *x = dv(p1, &l);
    const double *y = NULL;
    size_t n = k == 0 ? 3 : k == 1 ? 9 : k == 2 ? 4 : k == 3 ? 1 : 4;
    RmAlgebrasErrorDetail d;
    memset(&d, 0, sizeof d);
    double o[9] = { 0 };
    double tv = Rf_isNull(t) ? 0.0 : REAL(t)[0];
    int32_t code = 0;
    const char *nm = "rotation";
    switch (k) {
    case 0:
        want(p1, 4);
        want(p2, 3);
        code = rm_algebras_rotate(x, REAL(p2), o, &d);
        nm = "rotate";
        break;
    case 1:
        want(p1, 4);
        code = rm_algebras_rotation_to_matrix(x, o, &d);
        nm = "rotation_to_matrix";
        break;
    case 2:
        want(p1, 3);
        code = rm_algebras_from_axis_angle(x, tv, o, &d);
        nm = "from_axis_angle";
        break;
    case 3:
        want(p1, 4);
        want(p2, 4);
        y = REAL(p2);
        code = rm_algebras_angle_between(x, y, o, &d);
        nm = "angle_between";
        break;
    default:
        want(p1, 4);
        want(p2, 4);
        y = REAL(p2);
        code = rm_algebras_slerp(x, y, tv, o, &d);
        nm = "slerp";
        break;
    }
    if (code != 0)
        fail(nm, code, &d);
    SEXP out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n));
    memcpy(REAL(out), o, n * sizeof(double));
    UNPROTECT(1);
    return out;
}

/* Conversions. op: 0 rotation_from_matrix(m9), 1 to_axis_angle(q), 2 from_rotation_vector(v),
 * 3 to_rotation_vector(q), 4 from_euler(angles, order), 5 to_euler(q, order),
 * 6 mean_rotation(quaternions 4n, weights n). Answers the numbers of the output; to_axis_angle ends
 * with the angle and to_euler with the gimbal flag (0 or 1). `order` is a number from 0 to 11. */
SEXP rm_r_rotation_conv(SEXP op, SEXP p1, SEXP p2)
{
    int k = INTEGER(op)[0];
    size_t l = 0;
    const double *x = dv(p1, &l);
    RmAlgebrasErrorDetail d;
    memset(&d, 0, sizeof d);
    double o[5] = { 0 };
    size_t n = 4;
    int32_t code = 0;
    const char *nm = "rotation_conv";
    int32_t order = 0;
    if (k == 4 || k == 5) {
        want(p2, 1);
        order = (int32_t)REAL(p2)[0];
        if (REAL(p2)[0] != (double)order)
            Rf_error("ricemathalgebras: invalid_input: order must be a whole number from 0 to 11");
    }
    switch (k) {
    case 0:
        want(p1, 9);
        code = rm_algebras_rotation_from_matrix(x, o, &d);
        nm = "rotation_from_matrix";
        break;
    case 1:
        want(p1, 4);
        code = rm_algebras_to_axis_angle(x, o, &o[3], &d);
        nm = "to_axis_angle";
        n = 4;
        break;
    case 2:
        want(p1, 3);
        code = rm_algebras_from_rotation_vector(x, o, &d);
        nm = "from_rotation_vector";
        break;
    case 3:
        want(p1, 4);
        code = rm_algebras_to_rotation_vector(x, o, &d);
        nm = "to_rotation_vector";
        n = 3;
        break;
    case 4:
        want(p1, 3);
        code = rm_algebras_from_euler(x, order, o, &d);
        nm = "from_euler";
        break;
    case 5: {
        int32_t g = 0;
        want(p1, 4);
        code = rm_algebras_to_euler(x, order, o, &g, &d);
        o[3] = (double)g;
        nm = "to_euler";
        n = 4;
        break;
    }
    default: {
        size_t lw = 0;
        const double *w = dv(p2, &lw);
        if (l != 4 * lw)
            Rf_error("ricemathalgebras: invalid_input: quaternions need 4 numbers each, one weight each");
        code = rm_algebras_mean_rotation(x, w, lw, o, &d);
        nm = "mean_rotation";
        break;
    }
    }
    if (code != 0)
        fail(nm, code, &d);
    SEXP out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n));
    memcpy(REAL(out), o, n * sizeof(double));
    UNPROTECT(1);
    return out;
}

/* op: 0 rotate_u(q,cq,v,cv), 1 compose_u(a,ca,b,cb), 2 inverse_rotation_u(q,cq). Answers a list of
 * the value and the covariance. */
SEXP rm_r_rotation_u(SEXP op, SEXP q, SEXP cq, SEXP v, SEXP cv)
{
    int k = INTEGER(op)[0];
    want(q, 4);
    want(cq, 9);
    if (k != 2) {
        want(v, k == 0 ? 3 : 4);
        want(cv, 9);
    }
    size_t nv = k == 0 ? 3 : 4;
    double o[4] = { 0 }, c[9] = { 0 };
    RmAlgebrasErrorDetail d;
    memset(&d, 0, sizeof d);
    int32_t code;
    const char *nm;
    if (k == 0) {
        code = rm_algebras_rotate_u(REAL(q), REAL(cq), REAL(v), REAL(cv), o, c, &d);
        nm = "rotate_u";
    } else if (k == 1) {
        code = rm_algebras_compose_u(REAL(q), REAL(cq), REAL(v), REAL(cv), o, c, &d);
        nm = "compose_u";
    } else {
        code = rm_algebras_inverse_rotation_u(REAL(q), REAL(cq), o, c, &d);
        nm = "inverse_rotation_u";
    }
    if (code != 0)
        fail(nm, code, &d);
    SEXP out = PROTECT(Rf_allocVector(VECSXP, 2));
    SEXP vo = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)nv));
    SEXP co = PROTECT(Rf_allocVector(REALSXP, 9));
    memcpy(REAL(vo), o, nv * sizeof(double));
    memcpy(REAL(co), c, 9 * sizeof(double));
    SET_VECTOR_ELT(out, 0, vo);
    SET_VECTOR_ELT(out, 1, co);
    UNPROTECT(3);
    return out;
}

SEXP rm_r_mul_u(SEXP sig, SEXP a, SEXP ca, SEXP b, SEXP cb)
{
    size_t sl = 0, al = 0;
    const int8_t *s = gam(sig, &sl);
    dv(a, &al);
    if (sl >= 8 || al != ((size_t)1 << sl))
        Rf_error("ricemathalgebras: invalid_input: the argument must have 2^n values");
    want(b, al);
    want(ca, al * al);
    want(cb, al * al);
    SEXP out = PROTECT(Rf_allocVector(VECSXP, 2));
    SEXP vo = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)al));
    SEXP co = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)(al * al)));
    memset(REAL(vo), 0, al * sizeof(double));
    memset(REAL(co), 0, al * al * sizeof(double));
    RmAlgebrasErrorDetail d;
    memset(&d, 0, sizeof d);
    int32_t code = rm_algebras_mul_u(s, sl, REAL(a), REAL(ca), REAL(b), REAL(cb), REAL(vo),
                                     REAL(co), &d);
    if (code != 0)
        fail("mul_u", code, &d);
    SET_VECTOR_ELT(out, 0, vo);
    SET_VECTOR_ELT(out, 1, co);
    UNPROTECT(3);
    return out;
}

/* op: 0 div_right_u, 1 div_left_u. Answers a list of the value and the covariance. */
SEXP rm_r_div_u(SEXP op, SEXP sig, SEXP a, SEXP ca, SEXP b, SEXP cb)
{
    size_t sl = 0, al = 0;
    const int8_t *s = gam(sig, &sl);
    dv(a, &al);
    if (sl >= 8 || al != ((size_t)1 << sl))
        Rf_error("ricemathalgebras: invalid_input: the argument must have 2^n values");
    want(b, al);
    want(ca, al * al);
    want(cb, al * al);
    SEXP out = PROTECT(Rf_allocVector(VECSXP, 2));
    SEXP vo = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)al));
    SEXP co = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)(al * al)));
    memset(REAL(vo), 0, al * sizeof(double));
    memset(REAL(co), 0, al * al * sizeof(double));
    RmAlgebrasErrorDetail d;
    memset(&d, 0, sizeof d);
    int k = INTEGER(op)[0];
    int32_t code = k == 0 ? rm_algebras_div_right_u(s, sl, REAL(a), REAL(ca), REAL(b), REAL(cb),
                                                    REAL(vo), REAL(co), &d)
                          : rm_algebras_div_left_u(s, sl, REAL(a), REAL(ca), REAL(b), REAL(cb),
                                                   REAL(vo), REAL(co), &d);
    if (code != 0)
        fail(k == 0 ? "div_right_u" : "div_left_u", code, &d);
    SET_VECTOR_ELT(out, 0, vo);
    SET_VECTOR_ELT(out, 1, co);
    UNPROTECT(3);
    return out;
}

/* evaluate_u: steps are integer codes, inputs and covs are the inputs one after the other. */
SEXP rm_r_evaluate_u(SEXP sig, SEXP steps, SEXP inputs, SEXP covs, SEXP count)
{
    size_t sl = 0, il = 0;
    const int8_t *s = gam(sig, &sl);
    if (TYPEOF(steps) != INTSXP)
        Rf_error("ricemathalgebras: invalid_input: steps must be whole numbers");
    dv(inputs, &il);
    if (sl >= 8)
        Rf_error("ricemathalgebras: invalid_input: the argument must have 2^n values");
    size_t n = (size_t)1 << sl;
    size_t k = (size_t)INTEGER(count)[0];
    if (il != k * n)
        Rf_error("ricemathalgebras: invalid_input: each input needs 2^n values");
    want(covs, k * n * n);
    SEXP out = PROTECT(Rf_allocVector(VECSXP, 2));
    SEXP vo = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n));
    SEXP co = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)(n * n)));
    memset(REAL(vo), 0, n * sizeof(double));
    memset(REAL(co), 0, n * n * sizeof(double));
    RmAlgebrasErrorDetail d;
    memset(&d, 0, sizeof d);
    int32_t code = rm_algebras_evaluate_u(s, sl, INTEGER(steps), (size_t)XLENGTH(steps),
                                          REAL(inputs), REAL(covs), k, REAL(vo), REAL(co), &d);
    if (code != 0)
        fail("evaluate_u", code, &d);
    SET_VECTOR_ELT(out, 0, vo);
    SET_VECTOR_ELT(out, 1, co);
    UNPROTECT(3);
    return out;
}

SEXP rm_r_octonion_table(SEXP table, SEXP ij)
{
    if (TYPEOF(table) != REALSXP || TYPEOF(ij) != REALSXP || XLENGTH(ij) != 2 ||
        XLENGTH(table) != 1)
        Rf_error("ricemathalgebras: invalid_input: the table and the indexes are numbers");
    double t = REAL(table)[0], di = REAL(ij)[0], dj = REAL(ij)[1];
    if (!(t >= 0 && t < 1e9 && di >= 0 && di < 1e9 && dj >= 0 && dj < 1e9) || t != (double)(int32_t)t ||
        di != (double)(size_t)di || dj != (double)(size_t)dj)
        Rf_error("ricemathalgebras: octonion_table_product: invalid_input: whole numbers of 0 or "
                 "more are needed");
    int8_t sign = 0;
    size_t index = 0;
    RmAlgebrasErrorDetail d;
    memset(&d, 0, sizeof d);
    int32_t code = rm_algebras_octonion_table_product((int32_t)t, (size_t)di, (size_t)dj, &sign,
                                                      &index, &d);
    if (code != 0)
        fail("octonion_table_product", code, &d);
    SEXP out = PROTECT(Rf_allocVector(REALSXP, 2));
    REAL(out)[0] = (double)sign;
    REAL(out)[1] = (double)index;
    UNPROTECT(1);
    return out;
}

/* Bracketed products and interval bounds. op: 0 check_expression, 1 left, 2 right, 3 balanced,
 * 4 count, 5 next, 6 conj_interval, 7 associator_interval, 8 evaluate_interval,
 * 9 product_all_orders_interval, 10 bracketing_length. count is n, input_count or factor_count.
 * steps is an integer vector of step codes; a, b, c are interval vectors lo1, hi1, lo2, hi2, ... */
SEXP rm_r_brackets(SEXP op, SEXP count, SEXP sig, SEXP steps, SEXP a, SEXP b, SEXP c)
{
    int k = INTEGER(op)[0];
    double cd = REAL(count)[0];
    if (!(cd >= 0 && cd < 9007199254740992.0))
        Rf_error("ricemathalgebras: invalid_input: count: a whole number from 0 is needed");
    size_t cnt = (size_t)cd, sl = 0, al = 0, bl = 0, cl = 0;
    RmAlgebrasErrorDetail d;
    memset(&d, 0, sizeof d);
    int32_t code = 0;
    const char *nm = "brackets";
    if (k <= 5 || k == 10) {
        size_t sn = Rf_isNull(steps) ? 0 : (size_t)XLENGTH(steps), len = 0, wr = 0;
        int32_t *w = (int32_t *)R_alloc(sn + 2 * cnt + 1, sizeof *w);
        for (size_t j = 0; j < sn; j++)
            w[j] = INTEGER(steps)[j];
        uint64_t num = 0;
        int32_t more = 0;
        if (k == 0) {
            nm = "check_expression";
            code = rm_algebras_check_expression(w, sn, cnt, &len, &d);
        } else if (k == 10) {
            nm = "bracketing_length";
            code = rm_algebras_bracketing_length(cnt, &len, &d);
        } else if (k == 4) {
            nm = "bracketing_count";
            code = rm_algebras_bracketing_count(cnt, &num, &d);
        } else if (k == 5) {
            nm = "next_bracketing";
            code = rm_algebras_next_bracketing(w, sn, &more, &d);
        } else {
            size_t room = 0;
            nm = k == 1 ? "left_bracketing" : k == 2 ? "right_bracketing" : "balanced_bracketing";
            code = rm_algebras_bracketing_length(cnt, &room, &d);
            if (code == 0) {
                int32_t *o = (int32_t *)R_alloc(room + 1, sizeof *o);
                code = (k == 1 ? rm_algebras_left_bracketing
                        : k == 2 ? rm_algebras_right_bracketing
                                 : rm_algebras_balanced_bracketing)(cnt, o, room, &wr, &d);
                if (code == 0) {
                    SEXP out = PROTECT(Rf_allocVector(INTSXP, (R_xlen_t)wr));
                    for (size_t j = 0; j < wr; j++)
                        INTEGER(out)[j] = (int)o[j];
                    UNPROTECT(1);
                    return out;
                }
            }
        }
        if (code != 0)
            fail(nm, code, &d);
        if (k == 5) {
            if (!more)
                return R_NilValue;
            SEXP out = PROTECT(Rf_allocVector(INTSXP, (R_xlen_t)sn));
            for (size_t j = 0; j < sn; j++)
                INTEGER(out)[j] = (int)w[j];
            UNPROTECT(1);
            return out;
        }
        return Rf_ScalarReal(k == 4 ? (double)num : (double)len);
    }
    const int8_t *s = gam(sig, &sl);
    const double *x = dv(a, &al);
    size_t n = sl < 20 ? ((size_t)1 << sl) : 0;
    if (al % 2 != 0)
        Rf_error("ricemathalgebras: invalid_input: an interval list holds pairs lo, hi");
    RmAlgebrasInterval *o = (RmAlgebrasInterval *)R_alloc(n + 1, sizeof *o);
    memset(o, 0, (n + 1) * sizeof *o);
    const RmAlgebrasInterval *ia = (const RmAlgebrasInterval *)x;
    if (k == 6) {
        nm = "conj_interval";
        code = rm_algebras_conj_interval(s, sl, ia, al / 2, o, n, &d);
    } else if (k == 7) {
        nm = "associator_interval";
        const double *y = dv(b, &bl);
        const double *z = dv(c, &cl);
        if (bl % 2 != 0 || cl % 2 != 0)
            Rf_error("ricemathalgebras: invalid_input: an interval list holds pairs lo, hi");
        code = rm_algebras_associator_interval(s, sl, ia, al / 2, (const RmAlgebrasInterval *)y,
                                               bl / 2, (const RmAlgebrasInterval *)z, cl / 2, o, n,
                                               &d);
    } else if (k == 8) {
        nm = "evaluate_interval";
        size_t sn = Rf_isNull(steps) ? 0 : (size_t)XLENGTH(steps);
        int32_t *w = (int32_t *)R_alloc(sn + 1, sizeof *w);
        for (size_t j = 0; j < sn; j++)
            w[j] = INTEGER(steps)[j];
        code = rm_algebras_evaluate_interval(s, sl, w, sn, ia, al / 2, cnt, o, n, &d);
    } else {
        nm = "product_all_orders_interval";
        code = rm_algebras_product_all_orders_interval(s, sl, ia, al / 2, cnt, o, n, &d);
    }
    if (code != 0)
        fail(nm, code, &d);
    SEXP out = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)(2 * n)));
    for (size_t j = 0; j < n; j++) {
        REAL(out)[2 * j] = o[j].lo;
        REAL(out)[2 * j + 1] = o[j].hi;
    }
    UNPROTECT(1);
    return out;
}

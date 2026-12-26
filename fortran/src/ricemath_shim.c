/* Copyright (c) 2026 Kevin J. Rice. Shim for the Fortran module: a fraction is a pair of 64-bit
 * integers here; the C library takes 128-bit integers. A result that needs more than 64 bits is the
 * error NO_VALUE with a reason. */
#include <stddef.h>
#include <stdint.h>
#include <string.h>

#include "ricemath_algebras_exact.h"

/* Prototypes of the entry points that the Fortran module binds to. */
int32_t rm_f_ratio(int32_t op, int64_t num, int64_t den, int64_t *onum, int64_t *oden,
                   RmAlgebrasErrorDetail *d);
int32_t rm_f_exact(int32_t op, const int8_t *sig, size_t sig_len, const int64_t *anum,
                   const int64_t *aden, size_t na, const int64_t *bnum, const int64_t *bden,
                   size_t nb, int64_t *onum, int64_t *oden, size_t n_out, RmAlgebrasErrorDetail *d);

static int fits64(rm_algebras_i128 v)
{
    return v >= (rm_algebras_i128)INT64_MIN && v <= (rm_algebras_i128)INT64_MAX;
}

static int32_t too_big(RmAlgebrasErrorDetail *d)
{
    static const char msg[] = "the result does not fit 64 bits";
    if (d != NULL) {
        memset(d, 0, sizeof *d);
        memcpy(d->reason, msg, sizeof msg - 1);
    }
    return RM_ALGEBRAS_NO_VALUE;
}

static int store(const RmAlgebrasRatio *r, size_t n, int64_t *num, int64_t *den)
{
    for (size_t k = 0; k < n; k++)
        if (!fits64(r[k].num) || !fits64(r[k].den))
            return 0;
    for (size_t k = 0; k < n; k++) {
        num[k] = (int64_t)r[k].num;
        den[k] = (int64_t)r[k].den;
    }
    return 1;
}

/* op 0: new, 1: inverse. */
int32_t rm_f_ratio(int32_t op, int64_t num, int64_t den, int64_t *onum, int64_t *oden,
                   RmAlgebrasErrorDetail *d)
{
    RmAlgebrasRatio x = { num, den }, o = { 0, 1 };
    int32_t c = op == 0 ? rm_algebras_ratio_new(&x, &o, d) : rm_algebras_ratio_inverse(&x, &o, d);
    if (c != 0)
        return c;
    return store(&o, 1, onum, oden) ? 0 : too_big(d);
}

/* op 0: mul, 1: conj, 2: norm. At most 2^7 = 128 components. */
int32_t rm_f_exact(int32_t op, const int8_t *sig, size_t sig_len, const int64_t *anum,
                   const int64_t *aden, size_t na, const int64_t *bnum, const int64_t *bden,
                   size_t nb, int64_t *onum, int64_t *oden, size_t n_out, RmAlgebrasErrorDetail *d)
{
    RmAlgebrasRatio a[128], b[128], o[128];
    if (na > 128 || nb > 128 || n_out > 128)
        return rm_algebras_exact_norm(sig, sig_len, NULL, 0, NULL, d);
    memset(o, 0, sizeof o);
    for (size_t k = 0; k < na; k++) {
        a[k].num = anum[k];
        a[k].den = aden[k];
    }
    for (size_t k = 0; k < nb; k++) {
        b[k].num = bnum[k];
        b[k].den = bden[k];
    }
    int32_t c;
    size_t n = n_out;
    if (op == 0)
        c = rm_algebras_exact_mul(sig, sig_len, a, na, b, nb, o, n_out, d);
    else if (op == 1)
        c = rm_algebras_exact_conj(sig, sig_len, a, na, o, n_out, d);
    else {
        n = 1;
        c = rm_algebras_exact_norm(sig, sig_len, a, na, o, d);
    }
    if (c != 0)
        return c;
    return store(o, n, onum, oden) ? 0 : too_big(d);
}

int32_t rm_f_exact_more(int32_t op, const int8_t *sig, size_t sig_len, const int64_t *anum,
                        const int64_t *aden, size_t na, const int64_t *bnum, const int64_t *bden,
                        size_t nb, const int64_t *cnum, const int64_t *cden, size_t nc,
                        int64_t *onum, int64_t *oden, size_t n_out, RmAlgebrasErrorDetail *d);

/* op 0: associator, 1: inverse, 2: right quotient, 3: left quotient, 4: zero divisor quartic,
 * 5: left determinant. At most 128 components; the last two answer one fraction. */
int32_t rm_f_exact_more(int32_t op, const int8_t *sig, size_t sig_len, const int64_t *anum,
                        const int64_t *aden, size_t na, const int64_t *bnum, const int64_t *bden,
                        size_t nb, const int64_t *cnum, const int64_t *cden, size_t nc,
                        int64_t *onum, int64_t *oden, size_t n_out, RmAlgebrasErrorDetail *d)
{
    RmAlgebrasRatio a[128], b[128], c[128], o[128];
    if (na > 128 || nb > 128 || nc > 128 || n_out > 128)
        return rm_algebras_exact_norm(sig, sig_len, NULL, 0, NULL, d);
    memset(o, 0, sizeof o);
    for (size_t k = 0; k < na; k++) {
        a[k].num = anum[k];
        a[k].den = aden[k];
    }
    for (size_t k = 0; k < nb; k++) {
        b[k].num = bnum[k];
        b[k].den = bden[k];
    }
    for (size_t k = 0; k < nc; k++) {
        c[k].num = cnum[k];
        c[k].den = cden[k];
    }
    int32_t code;
    size_t n = n_out;
    if (op == 0)
        code = rm_algebras_associator_exact(sig, sig_len, a, na, b, nb, c, nc, o, n_out, d);
    else if (op == 1)
        code = rm_algebras_inverse_exact(sig, sig_len, a, na, o, n_out, d);
    else if (op == 2)
        code = rm_algebras_div_right_exact(sig, sig_len, a, na, b, nb, o, n_out, d);
    else if (op == 3)
        code = rm_algebras_div_left_exact(sig, sig_len, a, na, b, nb, o, n_out, d);
    else if (op == 4) {
        n = 1;
        code = rm_algebras_zero_divisor_quartic(a, na, o, d);
    } else {
        n = 1;
        code = rm_algebras_left_determinant(a, na, o, d);
    }
    if (code != 0)
        return code;
    return store(o, n, onum, oden) ? 0 : too_big(d);
}

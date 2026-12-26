/* Bodies of the second UDF list. Included by xll.c after its helpers (slice, signature, row, number, failure). */
#include "ricemath_algebras_exact.h"
static XLOPER12 *rotate_udf(XLOPER12 *q, XLOPER12 *v) {
    double a[4]; double b[3]; double out[3] = {0}; size_t n = 0; size_t m = 0;
    if (!slice(q, a, 4, &n) || n != 4 || !slice(v, b, 3, &m) || m != 3) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = rm_algebras_rotate(a, b, out, NULL); return row(code, out, 3);
}
static XLOPER12 *qmat_udf(XLOPER12 *q) {
    double a[4]; double out[9] = {0}; size_t n = 0;
    if (!slice(q, a, 4, &n) || n != 4) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = rm_algebras_rotation_to_matrix(a, out, NULL); return row(code, out, 9);
}
static XLOPER12 *axang_udf(XLOPER12 *axis, double angle) {
    double a[3]; double out[4] = {0}; size_t n = 0;
    if (!slice(axis, a, 3, &n) || n != 3 || !finite(angle)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = rm_algebras_from_axis_angle(a, angle, out, NULL); return row(code, out, 4);
}
static XLOPER12 *qpair_udf(XLOPER12 *x, XLOPER12 *y) {
    double a[4]; double b[4]; double out = 0; size_t n = 0; size_t m = 0;
    if (!slice(x, a, 4, &n) || n != 4 || !slice(y, b, 4, &m) || m != 4) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = rm_algebras_angle_between(a, b, &out, NULL); return number(code, out);
}
static XLOPER12 *slerp_udf(XLOPER12 *x, XLOPER12 *y, double t) {
    double a[4]; double b[4]; double out[4] = {0}; size_t n = 0; size_t m = 0;
    if (!slice(x, a, 4, &n) || n != 4 || !slice(y, b, 4, &m) || m != 4 || !finite(t)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = rm_algebras_slerp(a, b, t, out, NULL); return row(code, out, 4);
}
/* An interval row holds lo, hi, lo, hi, ... one pair per part; 64 parts at most. */
static int intervals(XLOPER12 *input, RmAlgebrasInterval *out, size_t parts) {
    double v[128]; size_t n = 0;
    if (!slice(input, v, 128, &n) || n != 2 * parts) { return 0; }
    for (size_t i = 0; i < parts; ++i) { out[i].lo = v[2 * i]; out[i].hi = v[2 * i + 1]; }
    return 1;
}
static XLOPER12 *interval_row(int32_t code, const RmAlgebrasInterval *iv, size_t parts) {
    double flat[128] = {0};
    for (size_t i = 0; i < parts; ++i) { flat[2 * i] = iv[i].lo; flat[2 * i + 1] = iv[i].hi; }
    return row(code, flat, 2 * parts);
}
static XLOPER12 *ivmul_udf(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y) {
    int8_t sig[6]; size_t levels = 0; RmAlgebrasInterval a[64]; RmAlgebrasInterval b[64]; RmAlgebrasInterval out[64] = {{0, 0}};
    if (!signature(s, sig, &levels)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const size_t dim = (size_t)1 << levels;
    if (!intervals(x, a, dim) || !intervals(y, b, dim)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = rm_algebras_interval_mul(sig, levels, a, dim, b, dim, out, dim, NULL); return interval_row(code, out, dim);
}
static XLOPER12 *ivinv_udf(XLOPER12 *s, XLOPER12 *x) {
    int8_t sig[6]; size_t levels = 0; RmAlgebrasInterval a[64]; RmAlgebrasInterval out[64] = {{0, 0}};
    if (!signature(s, sig, &levels)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const size_t dim = (size_t)1 << levels;
    if (!intervals(x, a, dim)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = rm_algebras_interval_inverse(sig, levels, a, dim, out, dim, NULL); return interval_row(code, out, dim);
}
static XLOPER12 *ivnorm_udf(XLOPER12 *s, XLOPER12 *x) {
    int8_t sig[6]; size_t levels = 0; RmAlgebrasInterval a[64]; RmAlgebrasInterval out[1] = {{0, 0}};
    if (!signature(s, sig, &levels)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const size_t dim = (size_t)1 << levels;
    if (!intervals(x, a, dim)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = rm_algebras_interval_norm(sig, levels, a, dim, out, NULL); return interval_row(code, out, 1);
}
#define TEXT_MAX 2000
static _Thread_local XCHAR text_out[TEXT_MAX * 2 + 2];
/* Reads a text argument as ASCII; returns 0 when it is not text, not ASCII or too long. */
static int text_arg(XLOPER12 *input, char *out) {
    XLOPER12 coerced = {0}; XLOPER12 type = {.val.w = xltypeStr, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (callback == NULL || input == NULL || callback(xlCoerce, 2, args, &coerced) != xlretSuccess) { return 0; }
    int ok = 0;
    if ((coerced.xltype & 0x0fffU) == xltypeStr && coerced.val.str != NULL && coerced.val.str[0] <= TEXT_MAX) {
        ok = 1; const size_t n = coerced.val.str[0];
        for (size_t i = 0; i < n; ++i) { if (coerced.val.str[i + 1] == 0 || coerced.val.str[i + 1] > 127) { ok = 0; break; } out[i] = (char)coerced.val.str[i + 1]; }
        out[n] = '\0';
    }
    XLOPER12 *release[] = {&coerced}; (void)callback(xlFree, 1, release, NULL);
    return ok;
}
static XLOPER12 *text_result(int32_t code, const char *text, size_t needed) {
    if (code != 0) { return failure(code); }
    if (needed == 0 || needed > (size_t)TEXT_MAX * 2) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const size_t n = needed - 1;
    for (size_t i = 0; i < n; ++i) { text_out[i + 1] = (unsigned char)text[i]; }
    text_out[0] = (XCHAR)n; result.xltype = xltypeStr; result.val.str = text_out; return &result;
}
static XLOPER12 *big_udf(XLOPER12 *x, XLOPER12 *y, int quotient) {
    char a[TEXT_MAX + 1]; char b[TEXT_MAX + 1]; char out[TEXT_MAX * 2 + 1] = {0}; size_t needed = 0;
    if (!text_arg(x, a) || (quotient != 0 && !text_arg(y, b))) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = quotient != 0 ? rm_algebras_big_ratio_quotient(a, b, out, sizeof(out), &needed, NULL)
                                       : rm_algebras_big_ratio_normalize(a, out, sizeof(out), &needed, NULL);
    return text_result(code, out, needed);
}
#define MAKE_rot(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *y); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *y) { return rotate_udf(x, y); }
#define MAKE_qmat(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x) { return qmat_udf(x); }
#define MAKE_axang(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x, double t); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x, double t) { return axang_udf(x, t); }
#define MAKE_qpair(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *y); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *y) { return qpair_udf(x, y); }
#define MAKE_slerp(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *y, double t); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *y, double t) { return slerp_udf(x, y, t); }
#define MAKE_ivmul(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y) { return ivmul_udf(s, x, y); }
#define MAKE_ivinv(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x) { return ivinv_udf(s, x); }
#define MAKE_ivnorm(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x) { return ivnorm_udf(s, x); }
#define MAKE_bigone(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x) { return big_udf(x, NULL, 0); }
#define MAKE_bigtwo(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *y); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *y) { return big_udf(x, y, 1); }
typedef int32_t (*FastCore)(const double *, size_t, const double *, size_t, double *, size_t, RmAlgebrasErrorDetail *);
static XLOPER12 *fast_udf(FastCore core, XLOPER12 *x, XLOPER12 *y, size_t count) {
    double a[8]; double b[8]; double out[8] = {0}; size_t n = 0; size_t m = 0;
    if (!slice(x, a, count, &n) || n != count || !slice(y, b, count, &m) || m != count) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = core(a, n, b, m, out, count, NULL); return row(code, out, count);
}
typedef int32_t (*Div2Core)(const int8_t *, size_t, const double *, size_t, const double *, size_t, double *, size_t, RmAlgebrasErrorDetail *);
static XLOPER12 *div2_udf(Div2Core core, XLOPER12 *s, XLOPER12 *x, XLOPER12 *y) {
    int8_t sig[6]; size_t levels = 0; size_t n = 0; size_t m = 0; double a[64]; double b[64]; double out[64] = {0};
    if (!signature(s, sig, &levels) || !slice(x, a, 64, &n) || !slice(y, b, 64, &m)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const size_t dim = (size_t)1 << levels;
    const int32_t code = core(sig, levels, a, n, b, m, out, dim, NULL); return row(code, out, dim);
}
typedef int32_t (*Div3Core)(const int8_t *, size_t, const double *, size_t, const double *, size_t, const double *, size_t, double *, size_t, RmAlgebrasErrorDetail *);
static XLOPER12 *div3_udf(Div3Core core, XLOPER12 *s, XLOPER12 *x, XLOPER12 *y, XLOPER12 *z) {
    int8_t sig[6]; size_t levels = 0; size_t n = 0; size_t m = 0; size_t k = 0; double a[64]; double b[64]; double c[64]; double out[64] = {0};
    if (!signature(s, sig, &levels) || !slice(x, a, 64, &n) || !slice(y, b, 64, &m) || !slice(z, c, 64, &k)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const size_t dim = (size_t)1 << levels;
    const int32_t code = core(sig, levels, a, n, b, m, c, k, out, dim, NULL); return row(code, out, dim);
}
static XLOPER12 *tprod_udf(double table, double i, double j) {
    if (!finite(table) || !finite(i) || !finite(j) || table < 0 || table > 1 || i < 0 || i > 7 || j < 0 || j > 7
        || floor(table) != table || floor(i) != i || floor(j) != j) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    int8_t sign = 0; size_t index = 0;
    const int32_t code = rm_algebras_octonion_table_product((int32_t)table, (size_t)i, (size_t)j, &sign, &index, NULL);
    const double out[] = {(double)sign, (double)index}; return row(code, out, 2);
}
#define MAKE_fast4(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *y); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *y) { return fast_udf(rm_algebras_##c, x, y, 4); }
#define MAKE_fast8(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *y); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *y) { return fast_udf(rm_algebras_##c, x, y, 8); }
#define MAKE_div2(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y) { return div2_udf(rm_algebras_##c, s, x, y); }
#define MAKE_div3(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y, XLOPER12 *z); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y, XLOPER12 *z) { return div3_udf(rm_algebras_##c, s, x, y, z); }
#define MAKE_tprod(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double t, double i, double j); \
    XLOPER12 *WINAPI xll_##c(double t, double i, double j) { return tprod_udf(t, i, j); }
static _Thread_local double lg_a[4096];
static _Thread_local double lg_b[4096];
static _Thread_local double lg_out[4096];
static _Thread_local double lg_work[28656];
static int large_sig(XLOPER12 *input, int8_t sig[12], size_t *n) {
    double values[12];
    if (!slice(input, values, 12, n) || *n == 0) { return 0; }
    for (size_t i = 0; i < *n; ++i) {
        if (values[i] != -1.0 && values[i] != 1.0) { return 0; }
        sig[i] = (int8_t)values[i];
    }
    return 1;
}
static XLOPER12 *lwork_udf(double n) {
    if (!finite(n) || n < 0.0 || n > 4096.0 || floor(n) != n) { return number(0, 0.0); }
    size_t out = 0;
    const int32_t code = rm_algebras_large_work_len((size_t)n, &out, NULL);
    return number(code, (double)out);
}
typedef int32_t (*LargeCntCore)(const int8_t *, size_t, uint64_t *, RmAlgebrasErrorDetail *);
static XLOPER12 *lcnt_udf(LargeCntCore core, XLOPER12 *s) {
    int8_t sig[12]; size_t levels = 0; uint64_t out = 0;
    if (!large_sig(s, sig, &levels)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = core(sig, levels, &out, NULL);
    return number(code, (double)out);
}
typedef int32_t (*LargeMulCore)(const int8_t *, size_t, const double *, size_t, const double *, size_t, double *, size_t, double *, size_t, RmAlgebrasErrorDetail *);
static XLOPER12 *lmul_udf(LargeMulCore core, XLOPER12 *s, XLOPER12 *x, XLOPER12 *y) {
    int8_t sig[12]; size_t levels = 0; size_t na = 0; size_t nb = 0; size_t wlen = 0;
    if (!large_sig(s, sig, &levels) || !slice(x, lg_a, 4096, &na) || !slice(y, lg_b, 4096, &nb)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const size_t dim = (size_t)1 << levels;
    (void)rm_algebras_large_work_len(dim, &wlen, NULL);
    const int32_t code = core(sig, levels, lg_a, na, lg_b, nb, lg_out, dim, lg_work, wlen, NULL);
    return row(code, lg_out, dim);
}
static XLOPER12 *lmuld_udf(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y) {
    int8_t sig[12]; size_t levels = 0; size_t na = 0; size_t nb = 0;
    if (!large_sig(s, sig, &levels) || !slice(x, lg_a, 4096, &na) || !slice(y, lg_b, 4096, &nb)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const size_t dim = (size_t)1 << levels;
    const int32_t code = rm_algebras_mul_large_direct(sig, levels, lg_a, na, lg_b, nb, lg_out, dim, NULL);
    return row(code, lg_out, dim);
}
static XLOPER12 *lconj_udf(XLOPER12 *s, XLOPER12 *x) {
    int8_t sig[12]; size_t levels = 0; size_t na = 0;
    if (!large_sig(s, sig, &levels) || !slice(x, lg_a, 4096, &na)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const size_t dim = (size_t)1 << levels;
    const int32_t code = rm_algebras_conj_large(sig, levels, lg_a, na, lg_out, dim, NULL);
    return row(code, lg_out, dim);
}
static XLOPER12 *lnorm_udf(XLOPER12 *s, XLOPER12 *x) {
    int8_t sig[12]; size_t levels = 0; size_t na = 0; double out = 0.0;
    if (!large_sig(s, sig, &levels) || !slice(x, lg_a, 4096, &na)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = rm_algebras_norm_large(sig, levels, lg_a, na, &out, NULL);
    return number(code, out);
}
#define MAKE_lwork(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double n); \
    XLOPER12 *WINAPI xll_##c(double n) { return lwork_udf(n); }
#define MAKE_lcnt(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s) { return lcnt_udf(rm_algebras_##c, s); }
#define MAKE_lmul(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y) { return lmul_udf(rm_algebras_##c, s, x, y); }
#define MAKE_lmuld(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y) { return lmuld_udf(s, x, y); }
#define MAKE_lconj(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x) { return lconj_udf(s, x); }
#define MAKE_lnorm(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x) { return lnorm_udf(s, x); }
#define UDF(c, id, shape, help) MAKE_##shape(c)
#include "udf_exact.h"
#undef UDF

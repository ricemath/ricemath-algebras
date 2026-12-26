/* Bodies of the fourth UDF list: forms with an uncertainty (ending _U). Included by xll.c after exact_udf.h.
 * Each input has a row of standard deviations; the covariance is the diagonal matrix of their squares.
 * The result row is: value cells, standard deviation cells, then one text cell with the note. */
#include <math.h>
static XLOPER12 *unc_row(int32_t code, const double *value, const double *cov, size_t count, size_t side) {
    static _Thread_local XCHAR note[16];
    static const char text[] = "first order";
    if (code != 0) { return failure(code); }
    for (size_t i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = value[i]; }
    for (size_t i = 0; i < side; ++i) {
        const double variance = cov[i * side + i];
        cells[count + i].xltype = xltypeNum; cells[count + i].val.num = variance > 0.0 ? sqrt(variance) : 0.0;
    }
    note[0] = (XCHAR)(sizeof(text) - 1);
    for (size_t i = 0; i + 1 < sizeof(text); ++i) { note[i + 1] = (unsigned char)text[i]; }
    cells[count + side].xltype = xltypeStr; cells[count + side].val.str = note;
    result.xltype = xltypeMulti; result.val.array.lparray = cells; result.val.array.rows = 1;
    result.val.array.columns = (int32_t)(count + side + 1); return &result;
}
/* Reads a value row of `count` numbers and a standard deviation row of `side` numbers (finite, not negative). */
static int unc_input(XLOPER12 *x, XLOPER12 *s, size_t count, size_t side, double *value, double *cov) {
    double sd[64]; size_t n = 0; size_t m = 0;
    if (side > 64 || !slice(x, value, count, &n) || n != count || !slice(s, sd, side, &m) || m != side) { return 0; }
    for (size_t i = 0; i < side * side; ++i) { cov[i] = 0.0; }
    for (size_t i = 0; i < side; ++i) {
        if (!finite(sd[i]) || sd[i] < 0.0) { return 0; }
        cov[i * side + i] = sd[i] * sd[i];
    }
    return 1;
}
static XLOPER12 *rotate_u_udf(XLOPER12 *q, XLOPER12 *sq, XLOPER12 *v, XLOPER12 *sv) {
    double a[4]; double ca[9]; double b[3]; double cb[9]; double out[3] = {0}; double cov[9] = {0};
    if (!unc_input(q, sq, 4, 3, a, ca) || !unc_input(v, sv, 3, 3, b, cb)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = rm_algebras_rotate_u(a, ca, b, cb, out, cov, NULL); return unc_row(code, out, cov, 3, 3);
}
static XLOPER12 *compose_u_udf(XLOPER12 *q, XLOPER12 *sq, XLOPER12 *r, XLOPER12 *sr) {
    double a[4]; double ca[9]; double b[4]; double cb[9]; double out[4] = {0}; double cov[9] = {0};
    if (!unc_input(q, sq, 4, 3, a, ca) || !unc_input(r, sr, 4, 3, b, cb)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = rm_algebras_compose_u(a, ca, b, cb, out, cov, NULL); return unc_row(code, out, cov, 4, 3);
}
static XLOPER12 *inverse_rotation_u_udf(XLOPER12 *q, XLOPER12 *sq) {
    double a[4]; double ca[9]; double out[4] = {0}; double cov[9] = {0};
    if (!unc_input(q, sq, 4, 3, a, ca)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = rm_algebras_inverse_rotation_u(a, ca, out, cov, NULL); return unc_row(code, out, cov, 4, 3);
}
static XLOPER12 *mul_u_udf(XLOPER12 *s, XLOPER12 *x, XLOPER12 *sx, XLOPER12 *y, XLOPER12 *sy) {
    int8_t sig[6]; size_t levels = 0; double a[64]; double ca[4096]; double b[64]; double cb[4096];
    double out[64] = {0}; static _Thread_local double cov[4096];
    if (!signature(s, sig, &levels)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const size_t dim = (size_t)1 << levels;
    if (!unc_input(x, sx, dim, dim, a, ca) || !unc_input(y, sy, dim, dim, b, cb)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = rm_algebras_mul_u(sig, levels, a, ca, b, cb, out, cov, NULL); return unc_row(code, out, cov, dim, dim);
}
static XLOPER12 *div_right_u_udf(XLOPER12 *s, XLOPER12 *x, XLOPER12 *sx, XLOPER12 *y, XLOPER12 *sy) {
    int8_t sig[6]; size_t levels = 0; double a[64]; double ca[4096]; double b[64]; double cb[4096];
    double out[64] = {0}; static _Thread_local double cov[4096];
    if (!signature(s, sig, &levels)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const size_t dim = (size_t)1 << levels;
    if (!unc_input(x, sx, dim, dim, a, ca) || !unc_input(y, sy, dim, dim, b, cb)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = rm_algebras_div_right_u(sig, levels, a, ca, b, cb, out, cov, NULL); return unc_row(code, out, cov, dim, dim);
}
static XLOPER12 *div_left_u_udf(XLOPER12 *s, XLOPER12 *x, XLOPER12 *sx, XLOPER12 *y, XLOPER12 *sy) {
    int8_t sig[6]; size_t levels = 0; double a[64]; double ca[4096]; double b[64]; double cb[4096];
    double out[64] = {0}; static _Thread_local double cov[4096];
    if (!signature(s, sig, &levels)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const size_t dim = (size_t)1 << levels;
    if (!unc_input(x, sx, dim, dim, a, ca) || !unc_input(y, sy, dim, dim, b, cb)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = rm_algebras_div_left_u(sig, levels, a, ca, b, cb, out, cov, NULL); return unc_row(code, out, cov, dim, dim);
}
#define MAKE_unc4(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *sx, XLOPER12 *y, XLOPER12 *sy); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *sx, XLOPER12 *y, XLOPER12 *sy) { return c##_udf(x, sx, y, sy); }
#define MAKE_unc2(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *sx); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *sx) { return c##_udf(x, sx); }
#define MAKE_unc5(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *sx, XLOPER12 *y, XLOPER12 *sy); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *sx, XLOPER12 *y, XLOPER12 *sy) { return c##_udf(s, x, sx, y, sy); }
#define UDF(c, id, shape, help) MAKE_##shape(c)
#include "udf_unc.h"
#undef UDF

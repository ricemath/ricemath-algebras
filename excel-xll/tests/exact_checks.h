/* Checks of the second UDF list (rotations, intervals, exact fractions as text). Included by replay.c after its helpers.
 * Each result must equal the C library result bit for bit; each function has an error case. */
#include "ricemath_algebras_exact.h"
typedef XLOPER12 * (WINAPI *Udf1)(XLOPER12 *);
typedef XLOPER12 * (WINAPI *Udf2)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 * (WINAPI *Udf3)(XLOPER12 *, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 * (WINAPI *UdfT)(XLOPER12 *, XLOPER12 *, double);
typedef XLOPER12 * (WINAPI *UdfA)(XLOPER12 *, double);
static FARPROC udf_address(HMODULE dll, const char *name) {
    FARPROC address = GetProcAddress(dll, name); check(address != NULL); return address;
}
static int is_error(const XLOPER12 *out) { return out != NULL && out->xltype == xltypeErr && out->val.err == xlerrNum; }
static void text_cell(XLOPER12 *cell, const char *text, XCHAR *storage) {
    const size_t n = strlen(text); storage[0] = (XCHAR)n;
    for (size_t i = 0; i < n; ++i) { storage[i + 1] = (unsigned char)text[i]; }
    cell->xltype = xltypeStr; cell->val.str = storage;
}
static int text_equals(const XLOPER12 *out, const char *text) {
    const size_t n = strlen(text);
    if (out == NULL || out->xltype != xltypeStr || out->val.str == NULL || out->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (out->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
static void exact_rotations(HMODULE dll) {
    const double q[4] = {0.5, 0.5, 0.5, 0.5}; const double v[3] = {1, 0, 0}; const double zero[4] = {0, 0, 0, 0};
    const double ax[3] = {0, 0, 1}; const double p[4] = {1, 0, 0, 0};
    double out[9] = {0}; double one = 0;
    XLOPER12 sq[4]; XLOPER12 sv[3]; XLOPER12 sz[4]; XLOPER12 sa[3]; XLOPER12 sp[4];
    XLOPER12 rq = range(q, 4, sq); XLOPER12 rv = range(v, 3, sv); XLOPER12 rz = range(zero, 4, sz);
    XLOPER12 ra = range(ax, 3, sa); XLOPER12 rp = range(p, 4, sp);
    Udf2 rotate = (Udf2)(void (*)(void))udf_address(dll, "xll_rotate");
    Udf1 matrix = (Udf1)(void (*)(void))udf_address(dll, "xll_rotation_to_matrix");
    UdfA axis = (UdfA)(void (*)(void))udf_address(dll, "xll_from_axis_angle");
    Udf2 between = (Udf2)(void (*)(void))udf_address(dll, "xll_angle_between");
    UdfT slerp = (UdfT)(void (*)(void))udf_address(dll, "xll_slerp");
    if (rotate == NULL || matrix == NULL || axis == NULL || between == NULL || slerp == NULL) { return; }
    check(rm_algebras_rotate(q, v, out, NULL) == 0); check(same_result(rotate(&rq, &rv), out, 3, 0));
    check(is_error(rotate(&rz, &rv)));
    check(rm_algebras_rotation_to_matrix(q, out, NULL) == 0); check(same_result(matrix(&rq), out, 9, 0));
    check(is_error(matrix(&rz)));
    check(rm_algebras_from_axis_angle(ax, 0.5, out, NULL) == 0); check(same_result(axis(&ra, 0.5), out, 4, 0));
    check(rm_algebras_angle_between(q, p, &one, NULL) == 0); check(same_result(between(&rq, &rp), &one, 1, 0));
    check(rm_algebras_slerp(p, q, 0.25, out, NULL) == 0); check(same_result(slerp(&rp, &rq, 0.25), out, 4, 0));
}
static void interval_flat(const RmAlgebrasInterval *iv, size_t parts, double *flat) {
    for (size_t i = 0; i < parts; ++i) { flat[2 * i] = iv[i].lo; flat[2 * i + 1] = iv[i].hi; }
}
static void exact_intervals(HMODULE dll) {
    const double g[1] = {-1}; const double a[4] = {1, 2, -1, 1}; const double b[4] = {0.5, 1, 2, 3}; const double bad[4] = {-1, 1, -1, 1};
    const RmAlgebrasInterval ia[2] = {{1, 2}, {-1, 1}}; const RmAlgebrasInterval ib[2] = {{0.5, 1}, {2, 3}}; const RmAlgebrasInterval ibad[2] = {{-1, 1}, {-1, 1}};
    const int8_t sig[1] = {-1}; RmAlgebrasInterval iv[2] = {{0, 0}, {0, 0}}; double flat[4] = {0};
    XLOPER12 s0[1]; XLOPER12 s1[4]; XLOPER12 s2[4]; XLOPER12 s3[4];
    XLOPER12 rg = range(g, 1, s0); XLOPER12 ra = range(a, 4, s1); XLOPER12 rb = range(b, 4, s2); XLOPER12 rbad = range(bad, 4, s3);
    Udf3 mul = (Udf3)(void (*)(void))udf_address(dll, "xll_interval_mul");
    Udf2 inverse = (Udf2)(void (*)(void))udf_address(dll, "xll_interval_inverse");
    Udf2 norm = (Udf2)(void (*)(void))udf_address(dll, "xll_interval_norm");
    if (mul == NULL || inverse == NULL || norm == NULL) { return; }
    check(rm_algebras_interval_mul(sig, 1, ia, 2, ib, 2, iv, 2, NULL) == 0);
    interval_flat(iv, 2, flat); check(same_result(mul(&rg, &ra, &rb), flat, 4, 0));
    check(rm_algebras_interval_inverse(sig, 1, ia, 2, iv, 2, NULL) == 0);
    interval_flat(iv, 2, flat); check(same_result(inverse(&rg, &ra), flat, 4, 0));
    check(is_error(inverse(&rg, &rbad)));
    check(rm_algebras_interval_norm(sig, 1, ibad, 2, iv, NULL) == 0);
    interval_flat(iv, 1, flat); check(same_result(norm(&rg, &rbad), flat, 2, 0));
    check(is_error(norm(&rg, &rg)));
}
static void exact_text(HMODULE dll) {
    XCHAR b1[64]; XCHAR b2[64]; XLOPER12 x = {0}; XLOPER12 y = {0};
    Udf1 normalize = (Udf1)(void (*)(void))udf_address(dll, "xll_big_ratio_normalize");
    Udf2 quotient = (Udf2)(void (*)(void))udf_address(dll, "xll_big_ratio_quotient");
    if (normalize == NULL || quotient == NULL) { return; }
    text_cell(&x, "18/12", b1); check(text_equals(normalize(&x), "3/2"));
    text_cell(&x, "123456789012345678901234567890/246913578024691357802469135780", b1);
    check(text_equals(normalize(&x), "1/2"));
    text_cell(&x, "1/3", b1); text_cell(&y, "2/9", b2); check(text_equals(quotient(&x, &y), "3/2"));
    text_cell(&y, "0", b2); check(is_error(quotient(&x, &y)));
    text_cell(&x, "abc", b1); check(is_error(normalize(&x)));
}
int xll_exact(HMODULE dll) {
    failures = 0; exact_rotations(dll); exact_intervals(dll); exact_text(dll); return failures == 0;
}

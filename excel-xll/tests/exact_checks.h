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
typedef XLOPER12 * (WINAPI *Udf4)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 * (WINAPI *UdfD)(double, double, double);
/* Each new function is compared with the C library bit for bit, and has an error case. */
static void exact_new_functions(HMODULE dll) {
    const double g[1] = {-1}; const double a2[2] = {0.5, -1.5}; const double b2[2] = {2, 0.25}; const double c2[2] = {-3, 1};
    const double qa[4] = {1, 2, 3, 4}; const double qb[4] = {0.5, -1, 0.25, 2}; const double bad[3] = {1, 2, 3};
    const double oa[8] = {1, 2, 3, 4, 5, 6, 7, 8}; const double ob[8] = {-1, 0.5, 2, 0.25, 3, -2, 1, 4};
    const int8_t sig[1] = {-1}; double out[8] = {0};
    XLOPER12 s0[1]; XLOPER12 s1[2]; XLOPER12 s2[2]; XLOPER12 s3[2]; XLOPER12 s4[4]; XLOPER12 s5[4]; XLOPER12 s6[3]; XLOPER12 s7[8]; XLOPER12 s8[8];
    XLOPER12 rg = range(g, 1, s0); XLOPER12 ra = range(a2, 2, s1); XLOPER12 rb = range(b2, 2, s2); XLOPER12 rc = range(c2, 2, s3);
    XLOPER12 rqa = range(qa, 4, s4); XLOPER12 rqb = range(qb, 4, s5); XLOPER12 rbad = range(bad, 3, s6);
    XLOPER12 roa = range(oa, 8, s7); XLOPER12 rob = range(ob, 8, s8);
    Udf2 conj = (Udf2)(void (*)(void))udf_address(dll, "xll_cd_conj");
    Udf2 qmul = (Udf2)(void (*)(void))udf_address(dll, "xll_quaternion_mul");
    Udf2 smul = (Udf2)(void (*)(void))udf_address(dll, "xll_split_octonion_mul");
    Udf3 comm = (Udf3)(void (*)(void))udf_address(dll, "xll_division_commutator");
    Udf4 assoc = (Udf4)(void (*)(void))udf_address(dll, "xll_division_associator");
    Udf4 mleft = (Udf4)(void (*)(void))udf_address(dll, "xll_division_moufang_left");
    Udf4 mmid = (Udf4)(void (*)(void))udf_address(dll, "xll_division_moufang_middle");
    Udf4 mright = (Udf4)(void (*)(void))udf_address(dll, "xll_division_moufang_right");
    UdfD table = (UdfD)(void (*)(void))udf_address(dll, "xll_octonion_table_product");
    if (conj == NULL || qmul == NULL || smul == NULL || comm == NULL || assoc == NULL || mleft == NULL || mmid == NULL || mright == NULL || table == NULL) { return; }
    check(rm_algebras_cd_conj(sig, 1, a2, 2, out, 2, NULL) == 0); check(same_result(conj(&rg, &ra), out, 2, 0));
    check(is_error(conj(&rg, &rbad)));
    check(rm_algebras_quaternion_mul(qa, 4, qb, 4, out, 4, NULL) == 0); check(same_result(qmul(&rqa, &rqb), out, 4, 0));
    check(is_error(qmul(&rqa, &rbad)));
    check(rm_algebras_split_octonion_mul(oa, 8, ob, 8, out, 8, NULL) == 0); check(same_result(smul(&roa, &rob), out, 8, 0));
    check(is_error(smul(&roa, &rbad)));
    check(rm_algebras_division_commutator(sig, 1, a2, 2, b2, 2, out, 2, NULL) == 0); check(same_result(comm(&rg, &ra, &rb), out, 2, 0));
    check(is_error(comm(&rg, &ra, &rbad)));
    check(rm_algebras_division_associator(sig, 1, a2, 2, b2, 2, c2, 2, out, 2, NULL) == 0); check(same_result(assoc(&rg, &ra, &rb, &rc), out, 2, 0));
    check(is_error(assoc(&rg, &ra, &rb, &rbad)));
    check(rm_algebras_division_moufang_left(sig, 1, a2, 2, b2, 2, c2, 2, out, 2, NULL) == 0); check(same_result(mleft(&rg, &ra, &rb, &rc), out, 2, 0));
    check(is_error(mleft(&rg, &ra, &rb, &rbad)));
    check(rm_algebras_division_moufang_middle(sig, 1, a2, 2, b2, 2, c2, 2, out, 2, NULL) == 0); check(same_result(mmid(&rg, &ra, &rb, &rc), out, 2, 0));
    check(is_error(mmid(&rg, &ra, &rb, &rbad)));
    check(rm_algebras_division_moufang_right(sig, 1, a2, 2, b2, 2, c2, 2, out, 2, NULL) == 0); check(same_result(mright(&rg, &ra, &rb, &rc), out, 2, 0));
    check(is_error(mright(&rg, &ra, &rb, &rbad)));
    int8_t sign = 0; size_t index = 0;
    check(rm_algebras_octonion_table_product(1, 3, 5, &sign, &index, NULL) == 0);
    out[0] = (double)sign; out[1] = (double)index; check(same_result(table(1, 3, 5), out, 2, 0));
    check(is_error(table(0, 8, 0)));
}
/* Forms with an uncertainty: the row is the value cells, the standard deviation cells (square roots of the C diagonal), then the note. */
static int unc_row_equals(const XLOPER12 *out, const double *value, const double *cov, size_t count, size_t side) {
    if (out == NULL || out->xltype != xltypeMulti || out->val.array.rows != 1 || out->val.array.columns != (int32_t)(count + side + 1)) { return 0; }
    const XLOPER12 *cells = out->val.array.lparray;
    for (size_t i = 0; i < count; ++i) { if (cells[i].xltype != xltypeNum || !equal_bits(cells[i].val.num, value[i])) { return 0; } }
    for (size_t i = 0; i < side; ++i) {
        const double variance = cov[i * side + i]; const double sd = variance > 0.0 ? sqrt(variance) : 0.0;
        if (cells[count + i].xltype != xltypeNum || !equal_bits(cells[count + i].val.num, sd)) { return 0; }
    }
    return text_equals(&cells[count + side], "first order");
}
typedef XLOPER12 * (WINAPI *Udf5)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
static void exact_uncertain(HMODULE dll) {
    const double q[4] = {0.5, 0.5, 0.5, 0.5}; const double r[4] = {1, 0, 0, 0}; const double v[3] = {1, 2, 3};
    const double s3[3] = {0.01, 0.02, 0.03}; const double neg[3] = {-0.01, 0.02, 0.03}; const double s2[2] = {0.1, 0.2};
    const double g[1] = {-1}; const double a2[2] = {0.5, -1.5}; const double b2[2] = {2, 0.25}; const int8_t sig[1] = {-1};
    double c3[9] = {0}; double c3v[9] = {0}; double c2a[4] = {0}; double c2b[4] = {0}; double out[4] = {0}; double cov[9] = {0};
    for (size_t i = 0; i < 3; ++i) { c3[i * 3 + i] = s3[i] * s3[i]; c3v[i * 3 + i] = s3[i] * s3[i]; }
    for (size_t i = 0; i < 2; ++i) { c2a[i * 2 + i] = s2[i] * s2[i]; c2b[i * 2 + i] = s2[i] * s2[i]; }
    XLOPER12 t0[4]; XLOPER12 t1[3]; XLOPER12 t2[4]; XLOPER12 t3[3]; XLOPER12 t4[3]; XLOPER12 t5[1]; XLOPER12 t6[2]; XLOPER12 t7[2]; XLOPER12 t8[2];
    XLOPER12 rq = range(q, 4, t0); XLOPER12 rs = range(s3, 3, t1); XLOPER12 rr = range(r, 4, t2); XLOPER12 rv = range(v, 3, t3);
    XLOPER12 rneg = range(neg, 3, t4); XLOPER12 rg = range(g, 1, t5); XLOPER12 ra = range(a2, 2, t6); XLOPER12 rb = range(b2, 2, t7); XLOPER12 rsd = range(s2, 2, t8);
    Udf4 rotate = (Udf4)(void (*)(void))udf_address(dll, "xll_rotate_u");
    Udf4 compose = (Udf4)(void (*)(void))udf_address(dll, "xll_compose_u");
    Udf2 inverse = (Udf2)(void (*)(void))udf_address(dll, "xll_inverse_rotation_u");
    Udf5 mul = (Udf5)(void (*)(void))udf_address(dll, "xll_mul_u");
    Udf5 divr = (Udf5)(void (*)(void))udf_address(dll, "xll_div_right_u");
    Udf5 divl = (Udf5)(void (*)(void))udf_address(dll, "xll_div_left_u");
    if (rotate == NULL || compose == NULL || inverse == NULL || mul == NULL || divr == NULL || divl == NULL) { return; }
    check(rm_algebras_rotate_u(q, c3, v, c3v, out, cov, NULL) == 0); check(unc_row_equals(rotate(&rq, &rs, &rv, &rs), out, cov, 3, 3));
    check(is_error(rotate(&rq, &rneg, &rv, &rs)));
    check(rm_algebras_compose_u(q, c3, r, c3v, out, cov, NULL) == 0); check(unc_row_equals(compose(&rq, &rs, &rr, &rs), out, cov, 4, 3));
    check(is_error(compose(&rq, &rneg, &rr, &rs)));
    check(rm_algebras_inverse_rotation_u(q, c3, out, cov, NULL) == 0); check(unc_row_equals(inverse(&rq, &rs), out, cov, 4, 3));
    check(is_error(inverse(&rq, &rneg)));
    check(rm_algebras_mul_u(sig, 1, a2, c2a, b2, c2b, out, cov, NULL) == 0); check(unc_row_equals(mul(&rg, &ra, &rsd, &rb, &rsd), out, cov, 2, 2));
    check(is_error(mul(&rg, &ra, &rs, &rb, &rsd)));
    check(rm_algebras_div_right_u(sig, 1, a2, c2a, b2, c2b, out, cov, NULL) == 0); check(unc_row_equals(divr(&rg, &ra, &rsd, &rb, &rsd), out, cov, 2, 2));
    check(is_error(divr(&rg, &ra, &rs, &rb, &rsd)));
    check(rm_algebras_div_left_u(sig, 1, a2, c2a, b2, c2b, out, cov, NULL) == 0); check(unc_row_equals(divl(&rg, &ra, &rsd, &rb, &rsd), out, cov, 2, 2));
    check(is_error(divl(&rg, &ra, &rs, &rb, &rsd)));
}
typedef XLOPER12 * (WINAPI *UdfD1)(double);
static void exact_large(HMODULE dll) {
    const double g[3] = {-1, -1, -1}; const double badg[1] = {0}; const int8_t sig[3] = {-1, -1, -1};
    const double a[8] = {1, 2, -1, 0, 3, -2, 1, 4}; const double b[8] = {2, -1, 3, 1, -2, 0, 4, -1};
    double out[8] = {0}; double work[64] = {0}; double nrm = 0.0; size_t wlen = 0; uint64_t cnt = 0;
    XLOPER12 tg[3]; XLOPER12 tbg[1]; XLOPER12 ta[8]; XLOPER12 tb[8];
    XLOPER12 rg = range(g, 3, tg); XLOPER12 rbg = range(badg, 1, tbg); XLOPER12 ra = range(a, 8, ta); XLOPER12 rb = range(b, 8, tb);
    UdfD1 wl = (UdfD1)(void (*)(void))udf_address(dll, "xll_large_work_len");
    Udf3 mul = (Udf3)(void (*)(void))udf_address(dll, "xll_mul_large");
    Udf3 mulf = (Udf3)(void (*)(void))udf_address(dll, "xll_mul_large_fast");
    Udf3 muld = (Udf3)(void (*)(void))udf_address(dll, "xll_mul_large_direct");
    Udf2 conj = (Udf2)(void (*)(void))udf_address(dll, "xll_conj_large");
    Udf2 norm = (Udf2)(void (*)(void))udf_address(dll, "xll_norm_large");
    Udf1 cfast = (Udf1)(void (*)(void))udf_address(dll, "xll_large_fast_multiplication_count");
    Udf1 cmul = (Udf1)(void (*)(void))udf_address(dll, "xll_large_multiplication_count");
    if (wl == NULL || mul == NULL || mulf == NULL || muld == NULL || conj == NULL || norm == NULL || cfast == NULL || cmul == NULL) { return; }
    check(rm_algebras_large_work_len(8, &wlen, NULL) == 0);
    const double wld = (double)wlen; check(same_result(wl(8.0), &wld, 1, 0));
    check(rm_algebras_mul_large(sig, 3, a, 8, b, 8, out, 8, work, wlen, NULL) == 0);
    check(same_result(mul(&rg, &ra, &rb), out, 8, 0));
    check(same_result(mulf(&rg, &ra, &rb), out, 8, 0));
    check(same_result(muld(&rg, &ra, &rb), out, 8, 0));
    check(is_error(mul(&rbg, &ra, &rb)));
    check(rm_algebras_conj_large(sig, 3, a, 8, out, 8, NULL) == 0);
    check(same_result(conj(&rg, &ra), out, 8, 0));
    check(rm_algebras_norm_large(sig, 3, a, 8, &nrm, NULL) == 0);
    check(same_result(norm(&rg, &ra), &nrm, 1, 0));
    check(rm_algebras_large_fast_multiplication_count(sig, 3, &cnt, NULL) == 0);
    const double cd = (double)cnt;
    check(same_result(cfast(&rg), &cd, 1, 0));
    uint64_t cnt2 = 0; check(rm_algebras_large_multiplication_count(sig, 3, &cnt2, NULL) == 0);
    const double cd2 = (double)cnt2; check(same_result(cmul(&rg), &cd2, 1, 0));
    check(is_error(cmul(&rbg)));
}
#include "gap_checks.h"
int xll_exact(HMODULE dll) {
    failures = 0; exact_rotations(dll); exact_intervals(dll); exact_text(dll); exact_new_functions(dll); exact_uncertain(dll); exact_large(dll); gap_reals(dll); gap_rotations(dll); gap_expressions(dll); gap_intervals(dll); gap_exact_numbers(dll); return failures == 0;
}

/* Bodies of the third UDF list (udf_oct.h): integral octonions, zero divisors and octonion symmetries.
 * Included by xll.c after exact_udf.h. Whole numbers cross as doubles and must be exact (at most 2^53);
 * any slot that is not exact, any wrong count and any result beyond 2^53 is #NUM!, like the wasm bad call. */
#include "ricemath_algebras_octonion.h"
#define OCT_LIMIT 9007199254740992.0
#define OCT_CELLS 4096
typedef struct { double v[64]; size_t n; } Seg;
enum {
#define UDF(c, id, shape, help) OCT_##c,
#include "udf_oct.h"
#undef UDF
    OCT_COUNT
};
static XLOPER12 *bad(void) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
static int whole(double x, int64_t *out) {
    if (!finite(x) || floor(x) != x || fabs(x) > OCT_LIMIT) { return 0; }
    *out = (int64_t)x; return 1;
}
static int take_ints(const Seg *g, size_t n, int64_t *out) {
    if (g->n != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (!whole(g->v[i], &out[i])) { return 0; } }
    return 1;
}
static int take_size(const Seg *g, size_t *out) {
    int64_t k = 0;
    if (g->n != 1 || !whole(g->v[0], &k) || k < 0) { return 0; }
    *out = (size_t)k; return 1;
}
static int take_sig(const Seg *g, int8_t sig[6], size_t *levels) {
    if (g->n > 6) { return 0; }
    for (size_t i = 0; i < g->n; ++i) {
        if (g->v[i] != -1 && g->v[i] != 0 && g->v[i] != 1) { return 0; }
        sig[i] = (int8_t)g->v[i];
    }
    *levels = g->n; return 1;
}
static int take_side(const Seg *g, int32_t *side) {
    if (g->n != 1 || (g->v[0] != 0 && g->v[0] != 1)) { return 0; }
    *side = g->v[0] == 1 ? 1 : 0; return 1;
}
static XLOPER12 *int_row(int32_t code, const int64_t *v, size_t n) {
    double d[OCT_CELLS + 8] = {0};
    if (code != 0) { return failure(code); }
    if (n > OCT_CELLS) { return bad(); }
    for (size_t i = 0; i < n; ++i) { if (v[i] > (int64_t)OCT_LIMIT || v[i] < -(int64_t)OCT_LIMIT) { return bad(); } d[i] = (double)v[i]; }
    return row(code, d, n);
}
static XLOPER12 *int_number(int32_t code, int64_t v) {
    if (code != 0) { return failure(code); }
    if (v > (int64_t)OCT_LIMIT || v < -(int64_t)OCT_LIMIT) { return bad(); }
    return number(code, (double)v);
}
typedef struct { int64_t v[OCT_CELLS]; size_t n; size_t width; int over; } Collect;
static void collect(const int64_t *element, void *ctx) {
    Collect *c = (Collect *)ctx;
    if (c->over != 0 || c->n + c->width > OCT_CELLS) { c->over = 1; return; }
    memcpy(&c->v[c->n], element, c->width * sizeof(int64_t)); c->n += c->width;
}
/* Annihilator rows: the count, then count elements of dim values; the work length is dim squared. */
static XLOPER12 *annihilator_row(int32_t code, size_t count, size_t dim, const double *values) {
    double d[OCT_CELLS + 8] = {0};
    if (code != 0) { return failure(code); }
    if (count * dim > OCT_CELLS) { return bad(); }
    d[0] = (double)count;
    for (size_t i = 0; i < count * dim; ++i) { d[i + 1] = values[i]; }
    return row(code, d, count * dim + 1);
}
#define INTS(name, g, k) int64_t name[k]; if (!take_ints((g), (k), name)) { return bad(); }
#define FLOATS(name, g, k) if ((g)->n != (k)) { return bad(); } const double *name = (g)->v;
#define SIZE(name, g) size_t name = 0; if (!take_size((g), &name)) { return bad(); }
static XLOPER12 *oct_integral(unsigned id, const Seg *s) {
    int32_t flag = 0; int32_t code = 0;
    switch (id) {
    case OCT_is_hurwitz: { INTS(x, &s[0], 4) code = rm_algebras_is_hurwitz(x, &flag, NULL); return number(code, flag); }
    case OCT_is_integral_octonion: { SIZE(n, &s[0]) INTS(x, &s[1], 8) code = rm_algebras_is_integral_octonion(n, x, &flag, NULL); return number(code, flag); }
    case OCT_hurwitz_mul: { INTS(a, &s[0], 4) INTS(b, &s[1], 4) int64_t out[4] = {0}; code = rm_algebras_hurwitz_mul(a, b, out, NULL); return int_row(code, out, 4); }
    case OCT_hurwitz_norm: { INTS(a, &s[0], 4) int64_t out = 0; code = rm_algebras_hurwitz_norm(a, &out, NULL); return int_number(code, out); }
    case OCT_integral_octonion_mul: { SIZE(n, &s[0]) INTS(a, &s[1], 8) INTS(b, &s[2], 8) int64_t out[8] = {0}; code = rm_algebras_integral_octonion_mul(n, a, b, out, NULL); return int_row(code, out, 8); }
    case OCT_octonion_norm: { SIZE(n, &s[0]) INTS(a, &s[1], 8) int64_t out = 0; code = rm_algebras_octonion_norm(n, a, &out, NULL); return int_number(code, out); }
    case OCT_hurwitz_count: { SIZE(n, &s[0]) uint64_t out = 0; code = rm_algebras_hurwitz_count(n, &out, NULL); return out > (uint64_t)OCT_LIMIT ? bad() : int_number(code, (int64_t)out); }
    case OCT_octonion_count: { SIZE(n, &s[0]) uint64_t out = 0; code = rm_algebras_octonion_count(n, &out, NULL); return out > (uint64_t)OCT_LIMIT ? bad() : int_number(code, (int64_t)out); }
    case OCT_hurwitz_for_each: {
        SIZE(n, &s[0]) Collect c = {.n = 0, .width = 4, .over = 0};
        code = rm_algebras_hurwitz_for_each(n, collect, &c, NULL); return c.over != 0 ? bad() : int_row(code, c.v, c.n);
    }
    case OCT_octonion_for_each: {
        SIZE(order, &s[0]) SIZE(n, &s[1]) Collect c = {.n = 0, .width = 8, .over = 0};
        code = rm_algebras_octonion_for_each(order, n, collect, &c, NULL); return c.over != 0 ? bad() : int_row(code, c.v, c.n);
    }
    case OCT_hurwitz_unit: { SIZE(i, &s[0]) int64_t out[4] = {0}; code = rm_algebras_hurwitz_unit(i, out, NULL); return int_row(code, out, 4); }
    case OCT_octonion_unit: { SIZE(n, &s[0]) SIZE(i, &s[1]) int64_t out[8] = {0}; code = rm_algebras_octonion_unit(n, i, out, NULL); return int_row(code, out, 8); }
    case OCT_hurwitz_nearest: { FLOATS(p, &s[0], 4) int64_t out[4] = {0}; code = rm_algebras_hurwitz_nearest(p, out, NULL); return int_row(code, out, 4); }
    case OCT_hurwitz_nearest_exact: { INTS(a, &s[0], 4) INTS(b, &s[1], 4) int64_t out[4] = {0}; code = rm_algebras_hurwitz_nearest_exact(a, b, out, NULL); return int_row(code, out, 4); }
    case OCT_octonion_nearest: { SIZE(n, &s[0]) FLOATS(p, &s[1], 8) int64_t out[8] = {0}; code = rm_algebras_octonion_nearest(n, p, out, NULL); return int_row(code, out, 8); }
    case OCT_octonion_nearest_exact: { SIZE(n, &s[0]) INTS(a, &s[1], 8) INTS(b, &s[2], 8) int64_t out[8] = {0}; code = rm_algebras_octonion_nearest_exact(n, a, b, out, NULL); return int_row(code, out, 8); }
    case OCT_hurwitz_div_rem_right: { INTS(a, &s[0], 4) INTS(b, &s[1], 4) int64_t out[8] = {0}; code = rm_algebras_hurwitz_div_rem_right(a, b, out, out + 4, NULL); return int_row(code, out, 8); }
    case OCT_hurwitz_div_rem_left: { INTS(a, &s[0], 4) INTS(b, &s[1], 4) int64_t out[8] = {0}; code = rm_algebras_hurwitz_div_rem_left(a, b, out, out + 4, NULL); return int_row(code, out, 8); }
    case OCT_octonion_div_rem_right: { SIZE(n, &s[0]) INTS(a, &s[1], 8) INTS(b, &s[2], 8) int64_t out[16] = {0}; code = rm_algebras_octonion_div_rem_right(n, a, b, out, out + 8, NULL); return int_row(code, out, 16); }
    case OCT_octonion_div_rem_left: { SIZE(n, &s[0]) INTS(a, &s[1], 8) INTS(b, &s[2], 8) int64_t out[16] = {0}; code = rm_algebras_octonion_div_rem_left(n, a, b, out, out + 8, NULL); return int_row(code, out, 16); }
    default: return bad();
    }
}
static XLOPER12 *oct_divisors(unsigned id, const Seg *s) {
    int32_t code = 0; int8_t sig[6] = {0}; size_t levels = 0; int32_t side = 0; int32_t flag = 0;
    if (id == OCT_zero_divisor_work_len) {
        SIZE(n, &s[0]) size_t out = 0; code = rm_algebras_zero_divisor_work_len(n < 8 ? n : 8, &out, NULL); return int_number(code, (int64_t)out);
    }
    if (id == OCT_two_term_zero_divisor_count || id == OCT_two_term_zero_divisor_planes) {
        SIZE(n, &s[0]) size_t elements = 0; size_t planes = 0;
        code = rm_algebras_two_term_zero_divisor_count(n, &elements, &planes, NULL);
        if (code != 0) { return failure(code); }
        if (id == OCT_two_term_zero_divisor_count) { const double out[2] = {(double)elements, (double)planes}; return row(0, out, 2); }
        if (planes > OCT_CELLS / 2 - 1) { return bad(); }
        uint8_t found[OCT_CELLS] = {0}; size_t count = 0; double d[OCT_CELLS + 8] = {0};
        code = rm_algebras_two_term_zero_divisor_planes(n, found, planes, &count, NULL);
        if (code != 0) { return failure(code); }
        if (count > planes) { return bad(); }
        d[0] = (double)count; for (size_t i = 0; i < 2 * count; ++i) { d[i + 1] = found[i]; }
        return row(0, d, 2 * count + 1);
    }
    if (id == OCT_annihilator_angles) {
        FLOATS(v, &s[0], 16) FLOATS(u, &s[1], 16) double out[4] = {0};
        code = rm_algebras_annihilator_angles(v, 16, u, 16, out, 4, NULL); return row(code, out, 4);
    }
    if (id == OCT_zero_divisor_from_octonions) {
        FLOATS(a, &s[0], 7) FLOATS(b, &s[1], 7) double out[16] = {0};
        code = rm_algebras_zero_divisor_from_octonions(a, 7, b, 7, out, 16, NULL); return row(code, out, 16);
    }
    if (!take_sig(&s[0], sig, &levels) || !take_side(&s[1], &side)) { return bad(); }
    const size_t dim = (size_t)1 << levels; const size_t work = dim * dim;
    if (s[2].n != dim) { return bad(); }
    if (id == OCT_is_zero_divisor_in || id == OCT_annihilator_in) {
        int64_t v[64] = {0}; if (!take_ints(&s[2], dim, v)) { return bad(); } int64_t w[4096] = {0}; int64_t out[4096] = {0}; size_t count = 0;
        if (id == OCT_is_zero_divisor_in) { code = rm_algebras_is_zero_divisor_in(sig, levels, side, v, dim, w, work, &flag, NULL); return number(code, flag); }
        code = rm_algebras_annihilator_in(sig, levels, side, v, dim, w, work, out, work, &count, NULL);
        if (code == 0 && count * dim > work) { return bad(); }
        double d[4096] = {0}; for (size_t i = 0; i < work && code == 0; ++i) { if (out[i] > (int64_t)OCT_LIMIT || out[i] < -(int64_t)OCT_LIMIT) { return bad(); } d[i] = (double)out[i]; }
        return annihilator_row(code, count, dim, d);
    }
    double w[4096] = {0}; double out[4096] = {0}; size_t count = 0;
    if (id == OCT_is_zero_divisor_float_in) { code = rm_algebras_is_zero_divisor_float_in(sig, levels, side, s[2].v, dim, w, work, &flag, NULL); return number(code, flag); }
    code = rm_algebras_annihilator_float_in(sig, levels, side, s[2].v, dim, w, work, out, work, &count, NULL);
    if (code == 0 && count * dim > work) { return bad(); }
    return annihilator_row(code, count, dim, out);
}
static XLOPER12 *oct_symmetry_f64(unsigned id, const Seg *s) {
    int32_t code = 0; int32_t flag = 0; double out[896] = {0}; double defect = 0;
    switch (id) {
    case OCT_derivation_matrix: { FLOATS(a, &s[0], 8) FLOATS(b, &s[1], 8) code = rm_algebras_derivation_matrix(a, b, out, NULL); return row(code, out, 64); }
    case OCT_is_derivation: { FLOATS(m, &s[0], 64) code = rm_algebras_is_derivation(m, &flag, NULL); return number(code, flag); }
    case OCT_is_automorphism: { FLOATS(m, &s[0], 64) code = rm_algebras_is_automorphism(m, &flag, NULL); return number(code, flag); }
    case OCT_derivation_basis: { if (s[0].n != 0) { return bad(); } code = rm_algebras_derivation_basis(out, NULL); return row(code, out, 896); }
    case OCT_automorphism_from_triple: { FLOATS(u, &s[0], 24) code = rm_algebras_automorphism_from_triple(u, out, NULL); return row(code, out, 64); }
    case OCT_triality_matrices: { FLOATS(u, &s[0], 8) code = rm_algebras_triality_matrices(u, out, NULL); return row(code, out, 192); }
    case OCT_triality_identity_holds: { FLOATS(u, &s[0], 8) FLOATS(x, &s[1], 8) FLOATS(y, &s[2], 8) code = rm_algebras_triality_identity_holds(u, x, y, &flag, NULL); return number(code, flag); }
    case OCT_derivation_defect: { FLOATS(m, &s[0], 64) code = rm_algebras_derivation_defect(m, &defect, NULL); return number(code, defect); }
    case OCT_automorphism_defect: { FLOATS(m, &s[0], 64) code = rm_algebras_automorphism_defect(m, &defect, NULL); return number(code, defect); }
    case OCT_automorphism_from_triple_float: { FLOATS(u, &s[0], 24) if (s[1].n != 1) { return bad(); } code = rm_algebras_automorphism_from_triple_float(u, s[1].v[0], out, NULL); return row(code, out, 64); }
    case OCT_exp_derivation: { FLOATS(d, &s[0], 64) code = rm_algebras_exp_derivation(d, out, &defect, NULL); out[64] = defect; return row(code, out, 65); }
    default: return bad();
    }
}
static XLOPER12 *oct_symmetry_i64(unsigned id, const Seg *s) {
    int32_t code = 0; int32_t flag = 0; int64_t out[896] = {0};
    switch (id) {
    case OCT_derivation_matrix_i64: { INTS(a, &s[0], 8) INTS(b, &s[1], 8) code = rm_algebras_derivation_matrix_i64(a, b, out, NULL); return int_row(code, out, 64); }
    case OCT_is_derivation_i64: { INTS(m, &s[0], 64) code = rm_algebras_is_derivation_i64(m, &flag, NULL); return number(code, flag); }
    case OCT_is_automorphism_i64: { INTS(m, &s[0], 64) code = rm_algebras_is_automorphism_i64(m, &flag, NULL); return number(code, flag); }
    case OCT_derivation_basis_i64: { if (s[0].n != 0) { return bad(); } code = rm_algebras_derivation_basis_i64(out, NULL); return int_row(code, out, 896); }
    case OCT_automorphism_from_triple_i64: { INTS(u, &s[0], 24) code = rm_algebras_automorphism_from_triple_i64(u, out, NULL); return int_row(code, out, 64); }
    case OCT_triality_matrices_i64: { INTS(u, &s[0], 8) code = rm_algebras_triality_matrices_i64(u, out, NULL); return int_row(code, out, 192); }
    case OCT_triality_identity_holds_i64: { INTS(u, &s[0], 8) INTS(x, &s[1], 8) INTS(y, &s[2], 8) code = rm_algebras_triality_identity_holds_i64(u, x, y, &flag, NULL); return number(code, flag); }
    default: return bad();
    }
}
static XLOPER12 *oct_eval(unsigned id, const Seg *s) {
    if (id < OCT_zero_divisor_work_len) { return oct_integral(id, s); }
    if (id < OCT_derivation_matrix) { return oct_divisors(id, s); }
    if (id < OCT_derivation_matrix_i64 || id >= OCT_derivation_defect) { return oct_symmetry_f64(id, s); }
    return oct_symmetry_i64(id, s);
}
static int seg_number(Seg *g, double x) { if (!finite(x)) { return 0; } g->v[0] = x; g->n = 1; return 1; }
static int seg_array(Seg *g, XLOPER12 *x) { return slice(x, g->v, 64, &g->n); }
#define ARGS_o_none Seg s[3] = {{{0}, 0}, {{0}, 0}, {{0}, 0}};
#define OCT_FAIL(c) if (!(c)) { return bad(); }
#define MAKE_o_none(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(void); \
    XLOPER12 *WINAPI xll_##c(void) { ARGS_o_none return oct_eval(OCT_##c, s); }
#define MAKE_o_b(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double a); \
    XLOPER12 *WINAPI xll_##c(double a) { ARGS_o_none OCT_FAIL(seg_number(&s[0], a)) return oct_eval(OCT_##c, s); }
#define MAKE_o_bb(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double a, double b); \
    XLOPER12 *WINAPI xll_##c(double a, double b) { ARGS_o_none OCT_FAIL(seg_number(&s[0], a) && seg_number(&s[1], b)) return oct_eval(OCT_##c, s); }
#define MAKE_o_q(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x) { ARGS_o_none OCT_FAIL(seg_array(&s[0], x)) return oct_eval(OCT_##c, s); }
#define MAKE_o_bq(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double a, XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(double a, XLOPER12 *x) { ARGS_o_none OCT_FAIL(seg_number(&s[0], a) && seg_array(&s[1], x)) return oct_eval(OCT_##c, s); }
#define MAKE_o_qb(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x, double a); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x, double a) { ARGS_o_none OCT_FAIL(seg_array(&s[0], x) && seg_number(&s[1], a)) return oct_eval(OCT_##c, s); }
#define MAKE_o_qq(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *y); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *y) { ARGS_o_none OCT_FAIL(seg_array(&s[0], x) && seg_array(&s[1], y)) return oct_eval(OCT_##c, s); }
#define MAKE_o_bqq(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double a, XLOPER12 *x, XLOPER12 *y); \
    XLOPER12 *WINAPI xll_##c(double a, XLOPER12 *x, XLOPER12 *y) { ARGS_o_none OCT_FAIL(seg_number(&s[0], a) && seg_array(&s[1], x) && seg_array(&s[2], y)) return oct_eval(OCT_##c, s); }
#define MAKE_o_qqq(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *y, XLOPER12 *z); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *y, XLOPER12 *z) { ARGS_o_none OCT_FAIL(seg_array(&s[0], x) && seg_array(&s[1], y) && seg_array(&s[2], z)) return oct_eval(OCT_##c, s); }
#define MAKE_o_qbq(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x, double a, XLOPER12 *y); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x, double a, XLOPER12 *y) { ARGS_o_none OCT_FAIL(seg_array(&s[0], x) && seg_number(&s[1], a) && seg_array(&s[2], y)) return oct_eval(OCT_##c, s); }
#define UDF(c, id, shape, help) MAKE_##shape(c)
#include "udf_oct.h"
#undef UDF

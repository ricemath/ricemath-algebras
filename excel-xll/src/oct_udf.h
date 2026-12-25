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
/* The argument spec of each function, in the order of the list: n a whole number 0 or more, iK K whole numbers,
 * fK K finite numbers, d one finite number, s a signature, b a side 0 or 1, v whole numbers and w numbers of the
 * dimension of the signature. Parsing is done once here, so that the handlers have no checks of their own. */
static const char *const oct_spec[OCT_COUNT] = {
    "i4", "ni8", "i4i4", "i4", "ni8i8", "ni8", "n", "n", "n", "nn", "n", "nn", "f4", "i4i4", "nf8", "ni8i8",
    "i4i4", "i4i4", "ni8i8", "ni8i8", "n", "sbv", "sbw", "sbv", "sbw", "n", "n", "f16f16", "f7f7",
    "f8f8", "f64", "f64", "", "f24", "f8", "f8f8f8",
    "i8i8", "i64", "i64", "", "i24", "i8", "i8i8i8",
    "f64", "f64", "f24d", "f64"
};
typedef struct {
    size_t n[3]; int64_t i[3][64]; const double *f[3]; int8_t sig[6]; size_t levels; int32_t side;
} Parsed;
static int parse_one(char kind, size_t len, const Seg *g, size_t k, Parsed *p) {
    switch (kind) {
    case 'n': return take_size(g, &p->n[k]);
    case 'i': return take_ints(g, len, p->i[k]);
    case 'f': p->f[k] = g->v; return g->n == len;
    case 'd': p->f[k] = g->v; return g->n == 1;
    case 's': return take_sig(g, p->sig, &p->levels);
    case 'b': return take_side(g, &p->side);
    case 'v': return take_ints(g, (size_t)1 << p->levels, p->i[k]);
    case 'w': p->f[k] = g->v; return g->n == ((size_t)1 << p->levels);
    default: return 0;
    }
}
static int parse_args(const char *spec, const Seg *s, Parsed *p) {
    size_t k = 0;
    for (const char *c = spec; *c != '\0' && k < 3; ++k) {
        const char token = *c++; size_t len = 0;
        while (*c >= '0' && *c <= '9') { len = len * 10 + (size_t)(*c++ - '0'); }
        if (!parse_one(token, len, &s[k], k, p)) { return 0; }
    }
    return 1;
}
static XLOPER12 *count_number(int32_t code, uint64_t v) {
    return v > (uint64_t)OCT_LIMIT ? bad() : int_number(code, (int64_t)v);
}
static XLOPER12 *list_result(int32_t code, const Collect *c) {
    return c->over != 0 ? bad() : int_row(code, c->v, c->n);
}
static XLOPER12 *hurwitz_list(size_t n) {
    Collect c = {.n = 0, .width = 4, .over = 0}; const int32_t code = rm_algebras_hurwitz_for_each(n, collect, &c, NULL); return list_result(code, &c);
}
static XLOPER12 *octonion_list(size_t order, size_t n) {
    Collect c = {.n = 0, .width = 8, .over = 0}; const int32_t code = rm_algebras_octonion_for_each(order, n, collect, &c, NULL); return list_result(code, &c);
}
static XLOPER12 *hurwitz_total(size_t n) { uint64_t out = 0; const int32_t code = rm_algebras_hurwitz_count(n, &out, NULL); return count_number(code, out); }
static XLOPER12 *octonion_total(size_t n) { uint64_t out = 0; const int32_t code = rm_algebras_octonion_count(n, &out, NULL); return count_number(code, out); }
static XLOPER12 *oct_integral(unsigned id, const Parsed *p) {
    int32_t flag = 0; int32_t code = 0; int64_t out[16] = {0}; int64_t one = 0;
    switch (id) {
    case OCT_is_hurwitz: code = rm_algebras_is_hurwitz(p->i[0], &flag, NULL); return number(code, flag);
    case OCT_is_integral_octonion: code = rm_algebras_is_integral_octonion(p->n[0], p->i[1], &flag, NULL); return number(code, flag);
    case OCT_hurwitz_mul: code = rm_algebras_hurwitz_mul(p->i[0], p->i[1], out, NULL); return int_row(code, out, 4);
    case OCT_hurwitz_norm: code = rm_algebras_hurwitz_norm(p->i[0], &one, NULL); return int_number(code, one);
    case OCT_integral_octonion_mul: code = rm_algebras_integral_octonion_mul(p->n[0], p->i[1], p->i[2], out, NULL); return int_row(code, out, 8);
    case OCT_octonion_norm: code = rm_algebras_octonion_norm(p->n[0], p->i[1], &one, NULL); return int_number(code, one);
    case OCT_hurwitz_count: return hurwitz_total(p->n[0]);
    case OCT_octonion_count: return octonion_total(p->n[0]);
    case OCT_hurwitz_for_each: return hurwitz_list(p->n[0]);
    case OCT_octonion_for_each: return octonion_list(p->n[0], p->n[1]);
    case OCT_hurwitz_unit: code = rm_algebras_hurwitz_unit(p->n[0], out, NULL); return int_row(code, out, 4);
    case OCT_octonion_unit: code = rm_algebras_octonion_unit(p->n[0], p->n[1], out, NULL); return int_row(code, out, 8);
    case OCT_hurwitz_nearest: code = rm_algebras_hurwitz_nearest(p->f[0], out, NULL); return int_row(code, out, 4);
    case OCT_hurwitz_nearest_exact: code = rm_algebras_hurwitz_nearest_exact(p->i[0], p->i[1], out, NULL); return int_row(code, out, 4);
    case OCT_octonion_nearest: code = rm_algebras_octonion_nearest(p->n[0], p->f[1], out, NULL); return int_row(code, out, 8);
    case OCT_octonion_nearest_exact: code = rm_algebras_octonion_nearest_exact(p->n[0], p->i[1], p->i[2], out, NULL); return int_row(code, out, 8);
    case OCT_hurwitz_div_rem_right: code = rm_algebras_hurwitz_div_rem_right(p->i[0], p->i[1], out, out + 4, NULL); return int_row(code, out, 8);
    case OCT_hurwitz_div_rem_left: code = rm_algebras_hurwitz_div_rem_left(p->i[0], p->i[1], out, out + 4, NULL); return int_row(code, out, 8);
    case OCT_octonion_div_rem_right: code = rm_algebras_octonion_div_rem_right(p->n[0], p->i[1], p->i[2], out, out + 8, NULL); return int_row(code, out, 16);
    case OCT_octonion_div_rem_left: code = rm_algebras_octonion_div_rem_left(p->n[0], p->i[1], p->i[2], out, out + 8, NULL); return int_row(code, out, 16);
    default: return bad();
    }
}
static XLOPER12 *work_length(size_t levels) {
    size_t out = 0; const int32_t code = rm_algebras_zero_divisor_work_len(levels < 8 ? levels : 8, &out, NULL); return int_number(code, (int64_t)out);
}
static XLOPER12 *two_term_counts(size_t levels) {
    size_t elements = 0; size_t planes = 0; const int32_t code = rm_algebras_two_term_zero_divisor_count(levels, &elements, &planes, NULL);
    const double out[2] = {(double)elements, (double)planes}; return row(code, out, 2);
}
static XLOPER12 *two_term_planes(size_t levels) {
    size_t elements = 0; size_t planes = 0; uint8_t found[OCT_CELLS] = {0}; size_t count = 0; double d[OCT_CELLS + 8] = {0};
    int32_t code = rm_algebras_two_term_zero_divisor_count(levels, &elements, &planes, NULL);
    if (code != 0) { return failure(code); }
    if (planes > OCT_CELLS / 2 - 1) { return bad(); }
    code = rm_algebras_two_term_zero_divisor_planes(levels, found, planes, &count, NULL);
    if (code != 0) { return failure(code); }
    if (count > planes) { return bad(); }
    d[0] = (double)count;
    for (size_t i = 0; i < 2 * count; ++i) { d[i + 1] = found[i]; }
    return row(0, d, 2 * count + 1);
}
static int to_doubles(const int64_t *v, size_t n, double *d) {
    for (size_t i = 0; i < n; ++i) { if (v[i] > (int64_t)OCT_LIMIT || v[i] < -(int64_t)OCT_LIMIT) { return 0; } d[i] = (double)v[i]; }
    return 1;
}
static XLOPER12 *annihilate_int(const Parsed *p) {
    const size_t dim = (size_t)1 << p->levels; const size_t work = dim * dim;
    int64_t w[4096] = {0}; int64_t out[4096] = {0}; double d[4096] = {0}; size_t count = 0;
    const int32_t code = rm_algebras_annihilator_in(p->sig, p->levels, p->side, p->i[2], dim, w, work, out, work, &count, NULL);
    if (code != 0) { return failure(code); }
    if (!to_doubles(out, work, d)) { return bad(); }
    return annihilator_row(code, count, dim, d);
}
static XLOPER12 *annihilate_float(const Parsed *p) {
    const size_t dim = (size_t)1 << p->levels; const size_t work = dim * dim;
    double w[4096] = {0}; double out[4096] = {0}; size_t count = 0;
    const int32_t code = rm_algebras_annihilator_float_in(p->sig, p->levels, p->side, p->f[2], dim, w, work, out, work, &count, NULL);
    return annihilator_row(code, count, dim, out);
}
static XLOPER12 *test_int(const Parsed *p) {
    const size_t dim = (size_t)1 << p->levels; int64_t w[4096] = {0}; int32_t flag = 0;
    const int32_t code = rm_algebras_is_zero_divisor_in(p->sig, p->levels, p->side, p->i[2], dim, w, dim * dim, &flag, NULL); return number(code, flag);
}
static XLOPER12 *test_float(const Parsed *p) {
    const size_t dim = (size_t)1 << p->levels; double w[4096] = {0}; int32_t flag = 0;
    const int32_t code = rm_algebras_is_zero_divisor_float_in(p->sig, p->levels, p->side, p->f[2], dim, w, dim * dim, &flag, NULL); return number(code, flag);
}
static XLOPER12 *oct_divisors(unsigned id, const Parsed *p) {
    double out[16] = {0}; int32_t code = 0;
    switch (id) {
    case OCT_zero_divisor_work_len: return work_length(p->n[0]);
    case OCT_is_zero_divisor_in: return test_int(p);
    case OCT_is_zero_divisor_float_in: return test_float(p);
    case OCT_annihilator_in: return annihilate_int(p);
    case OCT_annihilator_float_in: return annihilate_float(p);
    case OCT_two_term_zero_divisor_count: return two_term_counts(p->n[0]);
    case OCT_two_term_zero_divisor_planes: return two_term_planes(p->n[0]);
    case OCT_annihilator_angles: code = rm_algebras_annihilator_angles(p->f[0], 16, p->f[1], 16, out, 4, NULL); return row(code, out, 4);
    case OCT_zero_divisor_from_octonions: code = rm_algebras_zero_divisor_from_octonions(p->f[0], 7, p->f[1], 7, out, 16, NULL); return row(code, out, 16);
    default: return bad();
    }
}
static XLOPER12 *oct_symmetry_f64(unsigned id, const Parsed *p) {
    int32_t code = 0; int32_t flag = 0; double out[896] = {0}; double defect = 0;
    switch (id) {
    case OCT_derivation_matrix: code = rm_algebras_derivation_matrix(p->f[0], p->f[1], out, NULL); return row(code, out, 64);
    case OCT_is_derivation: code = rm_algebras_is_derivation(p->f[0], &flag, NULL); return number(code, flag);
    case OCT_is_automorphism: code = rm_algebras_is_automorphism(p->f[0], &flag, NULL); return number(code, flag);
    case OCT_derivation_basis: code = rm_algebras_derivation_basis(out, NULL); return row(code, out, 896);
    case OCT_automorphism_from_triple: code = rm_algebras_automorphism_from_triple(p->f[0], out, NULL); return row(code, out, 64);
    case OCT_triality_matrices: code = rm_algebras_triality_matrices(p->f[0], out, NULL); return row(code, out, 192);
    case OCT_triality_identity_holds: code = rm_algebras_triality_identity_holds(p->f[0], p->f[1], p->f[2], &flag, NULL); return number(code, flag);
    case OCT_derivation_defect: code = rm_algebras_derivation_defect(p->f[0], &defect, NULL); return number(code, defect);
    case OCT_automorphism_defect: code = rm_algebras_automorphism_defect(p->f[0], &defect, NULL); return number(code, defect);
    case OCT_automorphism_from_triple_float: code = rm_algebras_automorphism_from_triple_float(p->f[0], p->f[1][0], out, NULL); return row(code, out, 64);
    case OCT_exp_derivation: code = rm_algebras_exp_derivation(p->f[0], out, &defect, NULL); out[64] = defect; return row(code, out, 65);
    default: return bad();
    }
}
static XLOPER12 *oct_symmetry_i64(unsigned id, const Parsed *p) {
    int32_t code = 0; int32_t flag = 0; int64_t out[896] = {0};
    switch (id) {
    case OCT_derivation_matrix_i64: code = rm_algebras_derivation_matrix_i64(p->i[0], p->i[1], out, NULL); return int_row(code, out, 64);
    case OCT_is_derivation_i64: code = rm_algebras_is_derivation_i64(p->i[0], &flag, NULL); return number(code, flag);
    case OCT_is_automorphism_i64: code = rm_algebras_is_automorphism_i64(p->i[0], &flag, NULL); return number(code, flag);
    case OCT_derivation_basis_i64: code = rm_algebras_derivation_basis_i64(out, NULL); return int_row(code, out, 896);
    case OCT_automorphism_from_triple_i64: code = rm_algebras_automorphism_from_triple_i64(p->i[0], out, NULL); return int_row(code, out, 64);
    case OCT_triality_matrices_i64: code = rm_algebras_triality_matrices_i64(p->i[0], out, NULL); return int_row(code, out, 192);
    case OCT_triality_identity_holds_i64: code = rm_algebras_triality_identity_holds_i64(p->i[0], p->i[1], p->i[2], &flag, NULL); return number(code, flag);
    default: return bad();
    }
}
static XLOPER12 *oct_eval(unsigned id, const Seg *s) {
    Parsed p = {{0}, {{0}}, {NULL}, {0}, 0, 0};
    if (!parse_args(oct_spec[id], s, &p)) { return bad(); }
    if (id < OCT_zero_divisor_work_len) { return oct_integral(id, &p); }
    if (id < OCT_derivation_matrix) { return oct_divisors(id, &p); }
    if (id < OCT_derivation_matrix_i64 || id >= OCT_derivation_defect) { return oct_symmetry_f64(id, &p); }
    return oct_symmetry_i64(id, &p);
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

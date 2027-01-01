/* Worksheet conversions for the remaining real, interval, expression and exact APIs. */
#include <stdio.h>
#include <stdlib.h>
#include <limits.h>
static XLOPER12 *gap_rotation(XLOPER12 *input, double order, int op) {
    double a[9]; double out[4] = {0}; size_t n = 0; int32_t gimbal = 0;
    size_t need = 4;
    if (op == 0) { need = 9; }
    if (op == 1 || op == 4) { need = 3; }
    if (!slice(input, a, need, &n) || n != need || !finite(order) || order < 0 || order > 11 || floor(order) != order) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    int32_t code = 0; size_t count = 4;
    switch (op) {
        case 0: code = rm_algebras_rotation_from_matrix(a, out, NULL); break;
        case 1: code = rm_algebras_from_rotation_vector(a, out, NULL); break;
        case 2: code = rm_algebras_to_rotation_vector(a, out, NULL); count = 3; break;
        case 3: code = rm_algebras_to_axis_angle(a, out, out + 3, NULL); break;
        case 4: code = rm_algebras_from_euler(a, (int32_t)order, out, NULL); break;
        default: code = rm_algebras_to_euler(a, (int32_t)order, out, &gimbal, NULL); out[3] = gimbal; break;
    }
    return row(code, out, count);
}
static XLOPER12 *gap_mean(XLOPER12 *quaternions, XLOPER12 *weights) {
    double q[256]; double w[64]; double out[4] = {0}; size_t nq = 0; size_t nw = 0;
    if (!slice(quaternions, q, 256, &nq) || !slice(weights, w, 64, &nw) || nq != 4 * nw) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = rm_algebras_mean_rotation(q, w, nw, out, NULL); return row(code, out, 4);
}
static int gap_steps(XLOPER12 *input, int32_t *steps, size_t *n) {
    double flat[4096];
    if (!slice(input, flat, 4096, n)) { return 0; }
    for (size_t i = 0; i < *n; ++i) {
        if (flat[i] < INT32_MIN || flat[i] > INT32_MAX || floor(flat[i]) != flat[i]) { return 0; }
        steps[i] = (int32_t)flat[i];
    }
    return 1;
}
static XLOPER12 *gap_bracket(double factors, int op, XLOPER12 *input) {
    int32_t word[4096] = {0}; double out[4097] = {0}; size_t n = 0; size_t written = 0; int32_t more = 0;
    if (!finite(factors) || factors < 0 || factors > 9007199254740991.0 || floor(factors) != factors) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    int32_t code = 0;
    if (op == 0 && factors > 4503599627370496.0) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    if (op == 0) { code = rm_algebras_bracketing_length((size_t)factors, &written, NULL); return number(code, (double)written); }
    if (op == 1) {
        uint64_t count = 0; char text[32]; code = rm_algebras_bracketing_count((size_t)factors, &count, NULL);
        const int length = snprintf(text, sizeof(text), "%llu", (unsigned long long)count);
        return text_result(code, text, (size_t)length + 1);
    }
    if (op >= 5) {
        if (!gap_steps(input, word, &n)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
        if (op == 5) { code = rm_algebras_check_expression(word, n, (size_t)factors, &written, NULL); return number(code, (double)written); }
        code = rm_algebras_next_bracketing(word, n, &more, NULL); written = n; out[0] = more;
    } else {
        if (factors > 2048) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
        switch (op) {
            case 2: code = rm_algebras_left_bracketing((size_t)factors, word, 4096, &written, NULL); break;
            case 3: code = rm_algebras_right_bracketing((size_t)factors, word, 4096, &written, NULL); break;
            default: code = rm_algebras_balanced_bracketing((size_t)factors, word, 4096, &written, NULL); break;
        }
    }
    if (code != 0) { return failure(code); }
    const size_t offset = op == 6 ? 1 : 0;
    for (size_t i = 0; i < written; ++i) { out[i + offset] = word[i]; }
    return row(0, out, written + offset);
}
static XLOPER12 *gap_interval(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y, XLOPER12 *z, int op) {
    int8_t sig[6]; size_t levels = 0; size_t flat_count = 0; size_t steps_n = 0;
    RmAlgebrasInterval a[2048] = {{0, 0}}; RmAlgebrasInterval b[64]; RmAlgebrasInterval c[64]; RmAlgebrasInterval out[64] = {{0, 0}};
    double flat[4096];
    if (!signature(s, sig, &levels)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const size_t dim = (size_t)1 << levels; int32_t code = 0;
    if (op < 2 && !intervals(x, a, dim)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    if (op == 0) {
        code = rm_algebras_conj_interval(sig, levels, a, dim, out, dim, NULL);
        return interval_row(code, out, dim);
    }
    if (op == 1) {
        if (!intervals(y, b, dim) || !intervals(z, c, dim)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
        code = rm_algebras_associator_interval(sig, levels, a, dim, b, dim, c, dim, out, dim, NULL);
        return interval_row(code, out, dim);
    }
    XLOPER12 *values = op == 2 ? y : x;
    if (!slice(values, flat, 4096, &flat_count) || flat_count % (2 * dim) != 0) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const size_t count = flat_count / 2;
    for (size_t i = 0; i < count; ++i) { a[i].lo = flat[2 * i]; a[i].hi = flat[2 * i + 1]; }
    if (op == 2) {
        int32_t steps[4096];
        if (!gap_steps(x, steps, &steps_n)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
        code = rm_algebras_evaluate_interval(sig, levels, steps, steps_n, a, count, count / dim, out, dim, NULL);
    } else { code = rm_algebras_product_all_orders_interval(sig, levels, a, count, count / dim, out, dim, NULL); }
    return interval_row(code, out, dim);
}
/* Accumulate negatively to accept the most negative signed 128-bit integer. */
static int gap_integer(const char **cursor, rm_algebras_i128 *value) {
    const char *p = *cursor; const int negative = *p == '-';
    if (*p == '-' || *p == '+') { ++p; }
    const rm_algebras_i128 maximum = (((rm_algebras_i128)1 << 126) - 1) * 2 + 1;
    const rm_algebras_i128 limit = negative != 0 ? -maximum - 1 : -maximum;
    rm_algebras_i128 v = 0; size_t digits = 0;
    while (*p >= '0' && *p <= '9') {
        const int digit = *p - '0';
        if (v < limit / 10 || (v == limit / 10 && digit > -(limit % 10))) { return 0; }
        v = v * 10 - digit; ++p; ++digits;
    }
    if (digits == 0) { return 0; }
    *value = negative != 0 ? v : -v; *cursor = p; return 1;
}
static int gap_ratios(XLOPER12 *input, RmAlgebrasRatio *out, size_t count) {
    char text[TEXT_MAX + 1]; if (!text_arg(input, text)) { return 0; }
    const char *p = text;
    for (size_t i = 0; i < count; ++i) {
        if (!gap_integer(&p, &out[i].num)) { return 0; }
        out[i].den = 1;
        if (*p == '/') { ++p; if (!gap_integer(&p, &out[i].den)) { return 0; } }
        if (i + 1 < count) { if (*p != ';') { return 0; } ++p; }
    }
    return *p == '\0';
}
static size_t gap_decimal(rm_algebras_i128 value, char *out) {
    char reverse[40]; size_t n = 0; size_t pos = 0; const int negative = value < 0;
    if (value > 0) { value = -value; }
    do { reverse[n] = (char)('0' - value % 10); ++n; value /= 10; } while (value != 0);
    if (negative != 0) { out[pos] = '-'; ++pos; }
    while (n != 0) { --n; out[pos] = reverse[n]; ++pos; }
    return pos;
}
static XLOPER12 *gap_exact(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y, XLOPER12 *z, int op) {
    int8_t sig[6]; size_t levels = 0; size_t dim = 1;
    RmAlgebrasRatio a[64]; RmAlgebrasRatio b[64]; RmAlgebrasRatio c[64]; RmAlgebrasRatio out[64] = {{0, 1}};
    if (op >= 2 && op <= 5) {
        if (!signature(s, sig, &levels)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
        dim = (size_t)1 << levels;
    } else if (op >= 6) { dim = 16; }
    if (!gap_ratios(x, a, dim) || (op >= 3 && op <= 5 && !gap_ratios(y, b, dim)) || (op == 5 && !gap_ratios(z, c, dim))) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    int32_t code = 0; size_t count = dim;
    switch (op) {
        case 0: code = rm_algebras_ratio_new(a, out, NULL); break;
        case 1: code = rm_algebras_ratio_inverse(a, out, NULL); break;
        case 2: code = rm_algebras_inverse_exact(sig, levels, a, dim, out, dim, NULL); break;
        case 3: code = rm_algebras_div_left_exact(sig, levels, a, dim, b, dim, out, dim, NULL); break;
        case 4: code = rm_algebras_div_right_exact(sig, levels, a, dim, b, dim, out, dim, NULL); break;
        case 5: code = rm_algebras_associator_exact(sig, levels, a, dim, b, dim, c, dim, out, dim, NULL); break;
        case 6: code = rm_algebras_zero_divisor_quartic(a, dim, out, NULL); count = 1; break;
        default: code = rm_algebras_left_determinant(a, dim, out, NULL); count = 1; break;
    }
    if (code != 0) { return failure(code); }
    static _Thread_local XCHAR buffers[64][82];
    for (size_t i = 0; i < count; ++i) {
        char text[81]; size_t n = gap_decimal(out[i].num, text); text[n] = '/'; ++n; n += gap_decimal(out[i].den, text + n);
        buffers[i][0] = (XCHAR)n;
        for (size_t j = 0; j < n; ++j) { buffers[i][j + 1] = (unsigned char)text[j]; }
        cells[i].xltype = xltypeStr; cells[i].val.str = buffers[i];
    }
    result.xltype = xltypeMulti; result.val.array.lparray = cells; result.val.array.rows = 1; result.val.array.columns = (int32_t)count;
    return &result;
}
static XLOPER12 *gap_norm(XLOPER12 *s, XLOPER12 *x) {
    int8_t sig[6]; size_t levels = 0; size_t n = 0; double a[64]; double out = 0;
    if (!signature(s, sig, &levels) || !slice(x, a, 64, &n)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = rm_algebras_cd_norm(sig, levels, a, n, &out, NULL); return number(code, out);
}

#define GAP_rotation_from_matrix 0
#define GAP_from_rotation_vector 1
#define GAP_to_rotation_vector 2
#define GAP_to_axis_angle 3
#define GAP_from_euler 4
#define GAP_to_euler 5
#define GAP_bracketing_length 0
#define GAP_bracketing_count 1
#define GAP_left_bracketing 2
#define GAP_right_bracketing 3
#define GAP_balanced_bracketing 4
#define GAP_check_expression 5
#define GAP_next_bracketing 6
#define GAP_ratio_new 0
#define GAP_ratio_inverse 1
#define GAP_inverse_exact 2
#define GAP_div_left_exact 3
#define GAP_div_right_exact 4
#define GAP_associator_exact 5
#define GAP_zero_divisor_quartic 6
#define GAP_left_determinant 7
#define MAKE_gnorm(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x) { return gap_norm(s, x); }
#define MAKE_gversion(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(void); \
    XLOPER12 *WINAPI xll_##c(void) { return text_result(0, rm_algebras_version(), strlen(rm_algebras_version()) + 1); }
#define MAKE_grot(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x) { return gap_rotation(x, 0, GAP_##c); }
#define MAKE_geuler(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x, double order); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x, double order) { return gap_rotation(x, order, GAP_##c); }
#define MAKE_gmean(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *y); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *y) { return gap_mean(x, y); }
#define MAKE_gbracket(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double n); \
    XLOPER12 *WINAPI xll_##c(double n) { return gap_bracket(n, GAP_##c, NULL); }
#define MAKE_gcheck(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x, double n); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x, double n) { return gap_bracket(n, 5, x); }
#define MAKE_gnext(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x) { return gap_bracket(0, 6, x); }
#define MAKE_gconj(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x) { return gap_interval(s, x, NULL, NULL, 0); }
#define MAKE_gassoc(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y, XLOPER12 *z); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y, XLOPER12 *z) { return gap_interval(s, x, y, z, 1); }
#define MAKE_geval(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y) { return gap_interval(s, x, y, NULL, 2); }
#define MAKE_gorders(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x) { return gap_interval(s, x, NULL, NULL, 3); }
#define MAKE_gratio(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x) { return gap_exact(NULL, x, NULL, NULL, GAP_##c); }
#define MAKE_gexact1(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x) { return gap_exact(s, x, NULL, NULL, GAP_##c); }
#define MAKE_gexact2(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y) { return gap_exact(s, x, y, NULL, GAP_##c); }
#define MAKE_gexact3(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y, XLOPER12 *z); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y, XLOPER12 *z) { return gap_exact(s, x, y, z, GAP_##c); }
#define UDF(c, id, shape, help) MAKE_##shape(c)
#include "udf_gaps.h"
#undef UDF

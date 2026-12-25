/* Replay native f64 wire rows through loaded UDFs. */
#include "replay.h"
#include "xll_abi.h"
#include "ricemath_algebras.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <errno.h>
#include <math.h>
#include <float.h>
typedef XLOPER12 * (WINAPI *Dual)(XLOPER12 *);
typedef XLOPER12 * (WINAPI *Basis)(XLOPER12 *, double, double);
static unsigned failures;
static void check(int ok) { if (!ok) { ++failures; } }
static const char *const required[] = {
    "basis_product", NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL,
    "dual_sin", "dual_cos", "dual_tan", "dual_sinh", "dual_cosh", "dual_tanh", "dual_atan", "dual_sqrt", "dual_powf", "dual_asin", "dual_acos", "dual_asinh", "dual_acosh", "dual_atanh", "dual_exp_m1", "dual_ln_1p",
    "exp", "ln", "powf", "sin", "cos", "sinh", "cosh", "left_mul_matrix", "right_mul_matrix", "cross7", "two_term_zero_divisors", "is_zero_divisor_pair",
    "is_commutative", "is_associative", "is_alternative", "is_flexible", "is_composition", "split_polar", "to_null_basis", "from_null_basis", "split_sqrt", "split_sin", "split_cos", "split_quaternion_to_matrix", "split_quaternion_from_matrix", "split_from_polar", "split_quaternion_kind"
};
#define FUNCTIONS 102
#define FIRST_OCT 55
static const char *const oct_names[] = {
#define UDF(c, id, shape, help) #c,
#include "udf_oct.h"
#undef UDF
};
static const char *const oct_shapes[] = {
#define UDF(c, id, shape, help) #shape,
#include "udf_oct.h"
#undef UDF
};
static const char *function_name(size_t function) {
    if (function >= FUNCTIONS) { return NULL; }
    return function >= FIRST_OCT ? oct_names[function - FIRST_OCT] : required[function];
}
static int listed(const char *name) {
    static const char *const names[] = {
#define UDF(c, id, shape, help) #c,
#include "udf_list.h"
#undef UDF
    };
    for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) { if (strcmp(name, names[i]) == 0) { return 1; } }
    for (size_t i = 0; i < sizeof(oct_names) / sizeof(oct_names[0]); ++i) { if (strcmp(name, oct_names[i]) == 0) { return 1; } }
    return 0;
}
static int decode(char *field, double *out, size_t capacity, size_t *count) {
    *count = 0;
    if (strcmp(field, "-") == 0) { return 1; }
    char *context = NULL;
    for (const char *token = strtok_s(field, ",", &context); token != NULL; token = strtok_s(NULL, ",", &context)) {
        char *end = NULL; errno = 0;
        const uint64_t bits = strtoull(token, &end, 16);
        if (strlen(token) != 16 || end == NULL || *end != '\0' || errno != 0 || *count == capacity) { return 0; }
        memcpy(&out[*count], &bits, sizeof(bits)); ++*count;
    }
    return *count != 0;
}
static XLOPER12 range(const double *values, size_t count, XLOPER12 *storage) {
    for (size_t i = 0; i < count; ++i) { storage[i].xltype = xltypeNum; storage[i].val.num = values[i]; }
    const XLOPER12 out = {.val.array = {storage, 1, (int32_t)count}, .xltype = xltypeMulti}; return out;
}
static const XLOPER12 *invoke_signature(FARPROC address, size_t function, XLOPER12 *sig, double *a, size_t n) {
    XLOPER12 storage[2][256]; XLOPER12 x = range(a, n, storage[0]);
    if (function == 0) { if (n != 2) { return NULL; } return ((Basis)(void (*)(void))address)(sig, a[0], a[1]); }
    if (function == 30 || function == 39) {
        if (n == 0 || !(a[0] >= -DBL_MAX && a[0] <= DBL_MAX) || a[0] < 0 || a[0] > (double)(n - 1) || floor(a[0]) != a[0]) { return NULL; }
        const size_t len = (size_t)a[0]; x = range(a + 1, len, storage[0]);
        if (function == 30) { if (len + 2 != n) { return NULL; } return ((XLOPER12 *(WINAPI *)(XLOPER12 *, XLOPER12 *, double))(void (*)(void))address)(sig, &x, a[n - 1]); }
        XLOPER12 y = range(a + 1 + len, n - 1 - len, storage[1]);
        return ((XLOPER12 *(WINAPI *)(XLOPER12 *, XLOPER12 *, XLOPER12 *))(void (*)(void))address)(sig, &x, &y);
    }
    if (function == 38) { if (n != 1) { return NULL; } return ((XLOPER12 *(WINAPI *)(XLOPER12 *, double))(void (*)(void))address)(sig, a[0]); }
    if (function >= 40 && function <= 44) { return ((Dual)(void (*)(void))address)(sig); }
    return ((XLOPER12 *(WINAPI *)(XLOPER12 *, XLOPER12 *))(void (*)(void))address)(sig, &x);
}
typedef XLOPER12 * (WINAPI *OctB)(double);
typedef XLOPER12 * (WINAPI *OctBB)(double, double);
typedef XLOPER12 * (WINAPI *OctBQ)(double, XLOPER12 *);
typedef XLOPER12 * (WINAPI *OctQB)(XLOPER12 *, double);
typedef XLOPER12 * (WINAPI *OctBQQ)(double, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 * (WINAPI *OctQBQ)(XLOPER12 *, double, XLOPER12 *);
typedef XLOPER12 * (WINAPI *Oct0)(void);
typedef XLOPER12 * (WINAPI *OctQQQ)(XLOPER12 *, XLOPER12 *, XLOPER12 *);
/* The wire slots of a function of numbers 55 and up are the arguments in order; a signature has its length first. */
static const XLOPER12 *invoke_oct_arrays(const char *shape, void (*raw)(void), const double *slots, size_t count, XLOPER12 storage[3][256]) {
    if (strcmp(shape, "o_q") == 0) { XLOPER12 x = range(slots, count, storage[0]); return ((Dual)raw)(&x); }
    if (strcmp(shape, "o_qq") == 0) { const size_t h = count / 2; XLOPER12 x = range(slots, h, storage[0]); XLOPER12 y = range(slots + h, count - h, storage[1]); return ((XLOPER12 *(WINAPI *)(XLOPER12 *, XLOPER12 *))raw)(&x, &y); }
    const size_t h = count / 3; XLOPER12 x = range(slots, h, storage[0]); XLOPER12 y = range(slots + h, h, storage[1]); XLOPER12 z = range(slots + 2 * h, count - 2 * h, storage[2]);
    return ((OctQQQ)raw)(&x, &y, &z);
}
static const XLOPER12 *invoke_oct_mixed(const char *shape, void (*raw)(void), const double *slots, size_t count, XLOPER12 storage[3][256]) {
    if (strcmp(shape, "o_bq") == 0) { XLOPER12 x = range(slots + 1, count - 1, storage[0]); return ((OctBQ)raw)(slots[0], &x); }
    if (strcmp(shape, "o_qb") == 0) { XLOPER12 x = range(slots, count - 1, storage[0]); return ((OctQB)raw)(&x, slots[count - 1]); }
    if (strcmp(shape, "o_bqq") == 0) { const size_t h = (count - 1) / 2; XLOPER12 x = range(slots + 1, h, storage[0]); XLOPER12 y = range(slots + 1 + h, count - 1 - h, storage[1]); return ((OctBQQ)raw)(slots[0], &x, &y); }
    const size_t n = (size_t)slots[0]; XLOPER12 x = range(slots + 1, n, storage[0]); XLOPER12 y = range(slots + n + 2, count - n - 2, storage[1]);
    return ((OctQBQ)raw)(&x, slots[n + 1], &y);
}
static int signature_ok(const char *shape, const double *slots, size_t count) {
    if (strcmp(shape, "o_qbq") != 0) { return 1; }
    return slots[0] >= 0 && slots[0] <= 6 && floor(slots[0]) == slots[0] && (size_t)slots[0] + 2 <= count;
}
static const XLOPER12 *invoke_oct(FARPROC address, size_t function, const double *slots, size_t count) {
    XLOPER12 storage[3][256]; const char *shape = oct_shapes[function - FIRST_OCT]; void (*raw)(void) = (void (*)(void))address;
    if (strcmp(shape, "o_none") == 0) { return count == 0 ? ((Oct0)raw)() : NULL; }
    if (strcmp(shape, "o_b") == 0) { return count == 1 ? ((OctB)raw)(slots[0]) : NULL; }
    if (strcmp(shape, "o_bb") == 0) { return count == 2 ? ((OctBB)raw)(slots[0], slots[1]) : NULL; }
    if (strcmp(shape, "o_q") == 0 || strcmp(shape, "o_qq") == 0 || strcmp(shape, "o_qqq") == 0) { return invoke_oct_arrays(shape, raw, slots, count, storage); }
    if (count == 0 || !signature_ok(shape, slots, count)) { return NULL; }
    return invoke_oct_mixed(shape, raw, slots, count, storage);
}
static int has_signature(size_t function) { return function == 0 || (function >= 28 && function <= 36) || (function >= 38 && function <= 44); }
static const XLOPER12 *invoke(FARPROC address, size_t function, double *slots, size_t count) {
    XLOPER12 storage[2][256];
    if (function >= FIRST_OCT) { return invoke_oct(address, function, slots, count); }
    if (has_signature(function)) {
        if (count == 0 || !(slots[0] >= -DBL_MAX && slots[0] <= DBL_MAX) || slots[0] < 0 || slots[0] > 6 || floor(slots[0]) != slots[0] || (size_t)slots[0] + 1 > count) { return NULL; }
        const size_t offset = (size_t)slots[0] + 1; XLOPER12 sig = range(slots + 1, offset - 1, storage[0]);
        return invoke_signature(address, function, &sig, slots + offset, count - offset);
    }
    XLOPER12 x = range(slots, count, storage[0]);
    if (function == 20) { if (count == 0) { return NULL; } x = range(slots, count - 1, storage[0]); return ((XLOPER12 *(WINAPI *)(XLOPER12 *, double))(void (*)(void))address)(&x, slots[count - 1]); }
    if (function == 37) { if (count != 14) { return NULL; } x = range(slots, 7, storage[0]); XLOPER12 y = range(slots + 7, 7, storage[1]); return ((XLOPER12 *(WINAPI *)(XLOPER12 *, XLOPER12 *))(void (*)(void))address)(&x, &y); }
    if (function == 53) { if (count != 2) { return NULL; } return ((XLOPER12 *(WINAPI *)(double, double))(void (*)(void))address)(slots[0], slots[1]); }
    return ((Dual)(void (*)(void))address)(&x);
}
static int equal_bits(double a, double b) {
    uint64_t left = 0; uint64_t right = 0; memcpy(&left, &a, sizeof(left)); memcpy(&right, &b, sizeof(right)); return left == right;
}
static int same_result(const XLOPER12 *out, const double *expected, size_t count, long status) {
    if (out == NULL) { return 0; }
    /* Native wire status 100 is BadCall (invalid argument shape), not a C error kind. */
    if (status != 0) { const long kind = status == 100 ? RM_ALGEBRAS_INVALID_INPUT : status & 255; return out->xltype == xltypeErr && out->val.err == (kind == 1 || kind == 2 ? xlerrNum : xlerrValue); }
    if (out->xltype == xltypeNum) { return count == 1 && equal_bits(out->val.num, expected[0]); }
    if (out->xltype != xltypeMulti || out->val.array.rows != 1 || out->val.array.columns != (int32_t)count || out->val.array.lparray == NULL) { return 0; }
    for (size_t i = 0; i < count; ++i) { const XLOPER12 *cell = &out->val.array.lparray[i]; if (cell->xltype != xltypeNum || !equal_bits(cell->val.num, expected[i])) { return 0; } }
    return 1;
}
static void sample(HMODULE dll, const char *name, double *slots, size_t n, const double *out, size_t count, int32_t code) {
    for (size_t i = 0; i < 55; ++i) {
        if (required[i] != NULL && strcmp(required[i], name) == 0) {
            char procedure[96]; (void)snprintf(procedure, sizeof(procedure), "xll_%s", name);
            FARPROC address = GetProcAddress(dll, procedure); check(code == 0 && address != NULL);
            if (address != NULL) { check(same_result(invoke(address, i, slots, n), out, count, 0)); } return;
        }
    }
    check(0);
}
int xll_samples(HMODULE dll) {
    failures = 0;
    const int8_t sig[] = {-1}; double out[4096] = {0}; int32_t code = 0; int32_t flag = 0; int8_t tag = 0;
    double a[] = {2, 0.25, 0.5, 0.75, 1, 2, 3}; double d[] = {0.5, 0.25, 1.5}; double e[] = {1, -1, 2, 0.25};
    double p[] = {1, -1, 2, 2, 0.25, 1.5}; double pair[] = {1, -1, 2, 2, 0.25, 2, 0.25}; double cross_args[14];
    for (size_t i = 0; i < 7; ++i) { cross_args[i] = a[i]; cross_args[i + 7] = a[i]; }
#define SAMPLE_dual(c) d[0] = strcmp(#c, "dual_acosh") == 0 ? 2 : 0.5; code = rm_algebras_##c(d, 2, out, 2, NULL); sample(dll, #c, d, 2, out, 2, code);
#define SAMPLE_dualpow(c) code = rm_algebras_##c(d, 2, d[2], out, 2, NULL); sample(dll, #c, d, 3, out, 2, code);
#define SAMPLE_element(c) code = rm_algebras_##c(sig, 1, a, 2, out, 2, NULL); sample(dll, #c, e, 4, out, 2, code);
#define SAMPLE_matrix(c) code = rm_algebras_##c(sig, 1, a, 2, out, 4, NULL); sample(dll, #c, e, 4, out, 4, code);
#define SAMPLE_power(c) code = rm_algebras_##c(sig, 1, a, 2, p[5], out, 2, NULL); sample(dll, #c, p, 6, out, 2, code);
#define SAMPLE_fixed2(c) code = rm_algebras_##c(a, out, NULL); sample(dll, #c, a, 2, out, 2, code);
#define SAMPLE_fixed4(c) code = rm_algebras_##c(a, out, NULL); sample(dll, #c, a, 4, out, 4, code);
#define SAMPLE_kind(c) code = rm_algebras_##c(a, &tag, NULL); out[0] = tag; sample(dll, #c, a, 4, out, 1, code);
#define SAMPLE_property(c) code = rm_algebras_##c(sig, 1, &flag, NULL); out[0] = flag; sample(dll, #c, e, 2, out, 1, code);
#define SAMPLE_predicate(c) code = rm_algebras_##c(sig, 1, a, 2, a, 2, &flag, NULL); out[0] = flag; sample(dll, #c, pair, 7, out, 1, code);
#define SAMPLE_cross(c) code = rm_algebras_##c(a, a, out, NULL); sample(dll, #c, cross_args, 14, out, 7, code);
#define SAMPLE_polar(c) code = rm_algebras_##c(a[0], a[1], out, NULL); sample(dll, #c, a, 2, out, 2, code);
#define SAMPLE_pairs(c) { int8_t entries[1][6] = {{0}}; size_t total = 0; double wire[] = {1, -1, 0}; code = rm_algebras_##c(sig, 1, entries, 0, &total, NULL); out[0] = (double)total; sample(dll, #c, wire, 3, out, 1, code); }
#define SAMPLE_basis(c) { size_t index = 0; double wire[] = {1, -1, 1, 1}; code = rm_algebras_##c(sig, 1, 1, 1, &tag, &index, NULL); out[0] = tag; out[1] = (double)index; sample(dll, #c, wire, 4, out, 2, code); }
#define UDF(c, id, shape, help) SAMPLE_##shape(c)
#include "udf_list.h"
#undef UDF
    return failures == 0;
}
static int replay_line(HMODULE dll, char *line, unsigned success[FUNCTIONS], unsigned *skipped) {
    char *fields[9]; char *context = NULL;
    for (size_t i = 0; i < 9; ++i) { fields[i] = strtok_s(i == 0 ? line : NULL, "\t\r\n", &context); if (fields[i] == NULL) { return 0; } }
    char *end = NULL; const unsigned long function = strtoul(fields[2], &end, 10);
    if (strcmp(fields[0], "R") != 0 || end == NULL || *end != '\0' || function >= FUNCTIONS) { return 0; }
    if (function_name(function) == NULL) { ++*skipped; return 1; }
    char procedure[96]; (void)snprintf(procedure, sizeof(procedure), "xll_%s", function_name(function));
    FARPROC address = GetProcAddress(dll, procedure);
    if (!listed(function_name(function)) || address == NULL || strcmp(fields[3], function_name(function)) != 0) { return 0; }
    double slots[256]; double expected[4096]; size_t n = 0; size_t count = 0;
    if (!decode(fields[5], slots, 256, &n) || !decode(fields[6], expected, 4096, &count)) { return 0; }
    const long status = strtol(fields[7], &end, 10); if (end == NULL || *end != '\0') { return 0; }
    const int ok = same_result(invoke(address, function, slots, n), expected, count, status);
    if (ok && status == 0) { ++success[function]; } return ok;
}
int xll_replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r"); if (file == NULL) { (void)fprintf(stderr, "Missing results file: %s\n", path); return 0; }
    char line[131072]; unsigned rows = 0; unsigned differences = 0; unsigned skipped = 0; unsigned success[FUNCTIONS] = {0}; unsigned end = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end += (unsigned)strtoul(line + 4, NULL, 10); continue; }
        ++rows; char label[160]; (void)snprintf(label, sizeof(label), "%.150s", line);
        if (!replay_line(dll, line, success, &skipped)) { if (differences < 10) { (void)fprintf(stderr, "Replay difference: %s\n", label); } ++differences; }
    }
    if (ferror(file) != 0 || end != rows || rows == 0) { ++differences; }
    (void)fclose(file);
    for (size_t i = 0; i < FUNCTIONS; ++i) { if (function_name(i) != NULL && (!listed(function_name(i)) || success[i] == 0)) { (void)fprintf(stderr, "Missing UDF row or valid replay: rm_algebras_%s\n", function_name(i)); ++differences; } }
    (void)printf("XLL replay: %u rows, %u replayed, %u unregistered, %u differences\n", rows, rows - skipped, skipped, differences);
    return differences == 0;
}
#include "exact_checks.h"

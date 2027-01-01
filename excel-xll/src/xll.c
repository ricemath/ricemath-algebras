/* Thin, allocation-free Excel binding; numerical work belongs to capi. */
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include "ricemath_algebras.h"
#include <math.h>
#include <float.h>
#include <string.h>
static int finite(double x) { return x >= -DBL_MAX && x <= DBL_MAX; }
static ExcelCallback callback;
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 cells[4104];
static XLOPER12 *failure(int32_t code) {
    const int32_t kind = rm_algebras_error_kind(code);
    result.xltype = xltypeErr;
    result.val.err = kind == RM_ALGEBRAS_INVALID_INPUT || kind == RM_ALGEBRAS_NO_VALUE ? xlerrNum : xlerrValue;
    return &result;
}
static XLOPER12 *row(int32_t code, const double *values, size_t count) {
    if (code != 0) { return failure(code); }
    for (size_t i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    result.xltype = xltypeMulti;
    result.val.array.lparray = cells; result.val.array.rows = 1; result.val.array.columns = (int32_t)count;
    return &result;
}
static int slice(XLOPER12 *input, double *out, size_t capacity, size_t *length) {
    XLOPER12 multi = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (callback == NULL || input == NULL || callback(xlCoerce, 2, args, &multi) != xlretSuccess) { return 0; }
    int ok = 0;
    if ((multi.xltype & 0x0fffU) == xltypeMulti && multi.val.array.rows > 0 && multi.val.array.columns >= 0 && multi.val.array.lparray != NULL) {
        const uint64_t n = (uint64_t)multi.val.array.rows * (uint64_t)multi.val.array.columns;
        if (n <= capacity) {
            ok = 1; *length = (size_t)n;
            for (size_t i = 0; i < *length; ++i) {
                const XLOPER12 *cell = &multi.val.array.lparray[i];
                if ((cell->xltype & 0x0fffU) != xltypeNum || !finite(cell->val.num)) { ok = 0; break; }
                out[i] = cell->val.num;
            }
        }
    }
    XLOPER12 *release[] = {&multi}; (void)callback(xlFree, 1, release, NULL);
    return ok;
}
typedef int32_t (*DualCore)(const double *, size_t, double *, size_t, RmAlgebrasErrorDetail *);
static XLOPER12 *dual(DualCore core, XLOPER12 *input) {
    double x[2] = {0}; double out[2] = {0}; size_t n = 0;
    if (!slice(input, x, 2, &n)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = core(x, n, out, 2, NULL); return row(code, out, 2);
}
static XLOPER12 *basis(XLOPER12 *input, double i, double j) {
    double values[6] = {0}; int8_t sig[6] = {0}; size_t n = 0;
    if (!slice(input, values, 6, &n) || !finite(i) || !finite(j) || i < 0 || i >= 64 || j < 0 || j >= 64 || floor(i) != i || floor(j) != j) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    for (size_t k = 0; k < n && k < 6; ++k) {
        if (values[k] != -1 && values[k] != 0 && values[k] != 1) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
        sig[k] = (int8_t)values[k];
    }
    int8_t sign = 0; size_t index = 0;
    const int32_t code = rm_algebras_basis_product(sig, n, (size_t)i, (size_t)j, &sign, &index, NULL);
    const double out[] = {(double)sign, (double)index}; return row(code, out, 2);
}
static int signature(XLOPER12 *input, int8_t sig[6], size_t *n) {
    double values[6]; if (!slice(input, values, 6, n)) { return 0; }
    for (size_t i = 0; i < *n; ++i) { if (values[i] != -1 && values[i] != 0 && values[i] != 1) { return 0; } sig[i] = (int8_t)values[i]; } return 1;
}
static XLOPER12 *number(int32_t code, double value) {
    if (code != 0) { return failure(code); } result.xltype = xltypeNum; result.val.num = value; return &result;
}
static XLOPER12 *dual_power(XLOPER12 *input, double p) {
    double x[2]; double out[2] = {0}; size_t n = 0;
    if (!slice(input, x, 2, &n)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = rm_algebras_dual_powf(x, n, p, out, 2, NULL); return row(code, out, 2);
}
typedef int32_t (*ElementCore)(const int8_t *, size_t, const double *, size_t, double *, size_t, RmAlgebrasErrorDetail *);
static XLOPER12 *element(ElementCore core, XLOPER12 *s, XLOPER12 *input, int matrix) {
    int8_t sig[6]; size_t levels = 0; size_t n = 0; double a[64]; double out[4096] = {0};
    if (!signature(s, sig, &levels) || !slice(input, a, 64, &n)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const size_t dim = (size_t)1 << levels; const size_t count = matrix != 0 ? dim * dim : dim;
    const int32_t code = core(sig, levels, a, n, out, count, NULL); return row(code, out, count);
}
static XLOPER12 *power(XLOPER12 *s, XLOPER12 *input, double p) {
    int8_t sig[6]; size_t levels = 0; size_t n = 0; double a[64]; double out[64] = {0};
    if (!signature(s, sig, &levels) || !slice(input, a, 64, &n)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const size_t dim = (size_t)1 << levels; const int32_t code = rm_algebras_powf(sig, levels, a, n, p, out, dim, NULL); return row(code, out, dim);
}
typedef int32_t (*FixedCore)(const double *, double *, RmAlgebrasErrorDetail *);
static XLOPER12 *fixed(FixedCore core, XLOPER12 *input, size_t count) {
    double a[4]; double out[4] = {0}; size_t n = 0;
    if (!slice(input, a, count, &n) || n != count) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = core(a, out, NULL); return row(code, out, count);
}
static XLOPER12 *kind(XLOPER12 *input) {
    double a[4]; size_t n = 0; int8_t out = 0;
    if (!slice(input, a, 4, &n) || n != 4) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = rm_algebras_split_quaternion_kind(a, &out, NULL); return number(code, out);
}
typedef int32_t (*PropertyCore)(const int8_t *, size_t, int32_t *, RmAlgebrasErrorDetail *);
static XLOPER12 *property(PropertyCore core, XLOPER12 *input) {
    int8_t sig[6]; size_t n = 0; int32_t out = 0;
    if (!signature(input, sig, &n)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = core(sig, n, &out, NULL); return number(code, out);
}
static XLOPER12 *cross(XLOPER12 *u, XLOPER12 *v) {
    double a[7]; double b[7]; double out[7] = {0}; size_t n = 0; size_t m = 0;
    if (!slice(u, a, 7, &n) || n != 7 || !slice(v, b, 7, &m) || m != 7) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = rm_algebras_cross7(a, b, out, NULL); return row(code, out, 7);
}
static XLOPER12 *predicate(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y) {
    int8_t sig[6]; size_t levels = 0; size_t n = 0; size_t m = 0; double a[64]; double b[64]; int32_t out = 0;
    if (!signature(s, sig, &levels) || !slice(x, a, 64, &n) || !slice(y, b, 64, &m)) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const int32_t code = rm_algebras_is_zero_divisor_pair(sig, levels, a, n, b, m, &out, NULL); return number(code, out);
}
static XLOPER12 *pairs(XLOPER12 *s, double capacity) {
    int8_t sig[6]; int8_t out[682][6] = {{0}}; size_t levels = 0; size_t total = 0; double values[4093] = {0};
    if (!signature(s, sig, &levels) || !finite(capacity) || capacity < 0 || capacity > 682 || floor(capacity) != capacity) { return failure(RM_ALGEBRAS_INVALID_INPUT); }
    const size_t limit = (size_t)capacity;
    const int32_t code = rm_algebras_two_term_zero_divisors(sig, levels, out, limit, &total, NULL);
    const size_t written = total < limit ? total : limit; values[0] = (double)total;
    for (size_t i = 0; i < written; ++i) { for (size_t j = 0; j < 6; ++j) { values[1 + 6 * i + j] = out[i][j]; } }
    return row(code, values, 1 + 6 * written);
}
static XLOPER12 *polar(double rho, double phi) {
    double out[2] = {0}; const int32_t code = rm_algebras_split_from_polar(rho, phi, out, NULL); return row(code, out, 2);
}
#define MAKE_dualpow(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x, double p); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x, double p) { return dual_power(x, p); }
#define MAKE_element(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x) { return element(rm_algebras_##c, s, x, 0); }
#define MAKE_matrix(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x) { return element(rm_algebras_##c, s, x, 1); }
#define MAKE_power(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, double p); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, double p) { return power(s, x, p); }
#define MAKE_fixed2(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x) { return fixed(rm_algebras_##c, x, 2); }
#define MAKE_fixed4(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x) { return fixed(rm_algebras_##c, x, 4); }
#define MAKE_kind(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x) { return kind(x); }
#define MAKE_property(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s) { return property(rm_algebras_##c, s); }
#define MAKE_predicate(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, XLOPER12 *x, XLOPER12 *y) { return predicate(s, x, y); }
#define MAKE_cross(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *y); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x, XLOPER12 *y) { return cross(x, y); }
#define MAKE_pairs(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *s, double capacity); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *s, double capacity) { return pairs(s, capacity); }
#define MAKE_polar(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(double rho, double phi); \
    XLOPER12 *WINAPI xll_##c(double rho, double phi) { return polar(rho, phi); }

#define MAKE_dual(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x) { return dual(rm_algebras_##c, x); }
#define MAKE_basis(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *sig, double i, double j); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *sig, double i, double j) { return basis(sig, i, j); }
#define UDF(c, id, shape, help) MAKE_##shape(c)
#include "udf_list.h"
#undef UDF
#include "exact_udf.h"
#include "oct_udf.h"
#include "unc_udf.h"
#include "gap_udf.h"
static XLOPER12 string(const char *text, XCHAR buffer[256]) {
    const size_t length = strlen(text);
    const size_t n = length < 255 ? length : 255;
    for (size_t i = 0; i < n; ++i) { buffer[i + 1] = (unsigned char)text[i]; }
    buffer[0] = (XCHAR)n;
    const XLOPER12 out = {.val.str = buffer, .xltype = xltypeStr}; return out;
}
static int registration(const XLOPER12 *module, const char *procedure, const char *type, const char *name, const char *help) {
    const char *texts[] = {procedure, type, name, "", "", "ricemath algebras", "", "", help};
    XCHAR buffers[9][256]; XLOPER12 args[10] = {0}; XLOPER12 registered = {0}; XLOPER12 *ptrs[10];
    args[0] = *module;
    for (size_t i = 0; i < 9; ++i) { args[i + 1] = string(texts[i], buffers[i]); }
    args[5].xltype = xltypeInt; args[5].val.w = 1;
    for (size_t i = 0; i < 10; ++i) { ptrs[i] = &args[i]; }
    return callback(xlfRegister, 10, ptrs, &registered) == xlretSuccess && registered.xltype == xltypeNum;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    callback = (ExcelCallback)(void (*)(void))GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (callback(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int ok = 1;
#define UDF(c, id, shape, help) ok = registration(&module, "xll_" #c, TYPE_##shape, "ALGEBRAS." #id, help) & ok;
#include "udf_list.h"
#include "udf_exact.h"
#include "udf_oct.h"
#include "udf_unc.h"
#include "udf_gaps.h"
#undef UDF
    XLOPER12 *args[] = {&module}; (void)callback(xlFree, 1, args, NULL); return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return failure(RM_ALGEBRAS_UNKNOWN_ERROR); }
    result = string("ricemath algebras", name); return &result;
}

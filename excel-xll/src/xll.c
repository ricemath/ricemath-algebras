/* Thin, allocation-free Excel binding; numerical work belongs to capi. */
#include "xll_abi.h"
#include <minwindef.h>
#include <windef.h>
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
static _Thread_local XLOPER12 cells[2];
static XLOPER12 *failure(int32_t code) {
    const int32_t kind = rm_algebras_error_kind(code);
    result.xltype = xltypeErr;
    result.val.err = kind == RM_ALGEBRAS_INVALID_INPUT || kind == RM_ALGEBRAS_NO_VALUE ? xlerrNum : xlerrValue;
    return &result;
}
static XLOPER12 *row(int32_t code, const double values[2]) {
    if (code != 0) { return failure(code); }
    for (size_t i = 0; i < 2; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    result.xltype = xltypeMulti;
    result.val.array.lparray = cells; result.val.array.rows = 1; result.val.array.columns = 2;
    return &result;
}
static int slice(XLOPER12 *input, double *out, size_t capacity, size_t *length) {
    XLOPER12 multi = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (callback == NULL || input == NULL || callback(xlCoerce, 2, args, &multi) != xlretSuccess) { return 0; }
    int ok = 0;
    if ((multi.xltype & 0x0fffU) == xltypeMulti && multi.val.array.rows > 0 && multi.val.array.columns > 0 && multi.val.array.lparray != NULL) {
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
    const int32_t code = core(x, n, out, 2, NULL); return row(code, out);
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
    const double out[] = {(double)sign, (double)index}; return row(code, out);
}
#define MAKE_dual(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *x); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *x) { return dual(rm_algebras_##c, x); }
#define MAKE_basis(c) __declspec(dllexport) XLOPER12 *WINAPI xll_##c(XLOPER12 *sig, double i, double j); \
    XLOPER12 *WINAPI xll_##c(XLOPER12 *sig, double i, double j) { return basis(sig, i, j); }
#define UDF(c, id, shape, help) MAKE_##shape(c)
#include "udf_list.h"
#undef UDF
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
#define UDF(c, id, shape, help) ok = registration(&module, "xll_" #c, TYPE_##shape, "ALGEBRAS." #id, help) && ok;
#include "udf_list.h"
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

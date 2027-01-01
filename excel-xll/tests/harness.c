/* Registration and bit-preserving UDF checks on 64-bit Windows. */
#include "replay.h"
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <winnls.h>
#include <stringapiset.h>
#include <errhandlingapi.h>
#include <stddef.h>
#include <stdint.h>
#include "ricemath_algebras.h"
#include <stdio.h>
#include <wchar.h>
#include <string.h>
static unsigned failures, registrations, frees;
static unsigned seen[160];
static void check(int ok) { if (!ok) { ++failures; } }
static int text_is(const XLOPER12 *x, const char *s) {
    const size_t n = strlen(s);
    if (x == NULL || x->xltype != xltypeStr || x->val.str == NULL || x->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (x->val.str[i + 1] != (unsigned char)s[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out) {
    static XCHAR name[] = {4, 't', 'e', 's', 't'};
    if (fn == xlGetName && count == 0 && out != NULL) { out->xltype = xltypeStr; out->val.str = name; return 0; }
    if (fn == xlFree && count == 1 && args != NULL) { ++frees; return 0; }
    if (fn == xlCoerce && count == 2 && args != NULL && out != NULL && args[0] != NULL && args[1] != NULL) {
        check(args[1]->xltype == xltypeInt && (args[1]->val.w == xltypeMulti || args[1]->val.w == xltypeStr));
        *out = *args[0]; return 0;
    }
    if (fn != xlfRegister || count != 10 || args == NULL || out == NULL) { ++failures; return 32; }
    ++registrations;
    static const struct { const char *procedure, *type, *name, *help; } expected[] = {
#define UDF(c, id, shape, help) {"xll_" #c, TYPE_##shape, "ALGEBRAS." #id, help},
#include "udf_list.h"
#include "udf_exact.h"
#include "udf_oct.h"
#include "udf_unc.h"
#include "udf_gaps.h"
#undef UDF
    };
    for (size_t row = 0; row < sizeof(expected) / sizeof(expected[0]); ++row) {
        if (text_is(args[1], expected[row].procedure)) {
            ++seen[row]; check(text_is(args[2], expected[row].type));
            check(text_is(args[3], expected[row].name)); check(text_is(args[9], expected[row].help));
        }
    }
    check(text_is(args[6], "ricemath algebras"));
    out->xltype = xltypeNum; out->val.num = registrations; return 0;
}
typedef XLOPER12 * (WINAPI *Dual)(XLOPER12 *);
typedef XLOPER12 * (WINAPI *Basis)(XLOPER12 *, double, double);
typedef int32_t (*CoreDual)(const double *, size_t, double *, size_t, RmAlgebrasErrorDetail *);
static void row_bits(const XLOPER12 *out, const double expected[2]) {
    check(out != NULL);
    if (out == NULL || out->xltype != xltypeMulti) { ++failures; return; }
    check(out->val.array.rows == 1 && out->val.array.columns == 2 && out->val.array.lparray != NULL);
    if (out->val.array.lparray == NULL) { return; }
    for (size_t i = 0; i < 2; ++i) { check(out->val.array.lparray[i].xltype == xltypeNum); uint64_t actual_bits = 0; uint64_t expected_bits = 0; memcpy(&actual_bits, &out->val.array.lparray[i].val.num, sizeof(actual_bits)); memcpy(&expected_bits, &expected[i], sizeof(expected_bits)); check(actual_bits == expected_bits); }
}
#ifdef __clang__
/* The gate links only harness.c and replay.c, so the gcc build includes docs.c here; the clang-tidy
 * check bugprone-suspicious-include rejects that include, so clang sees a declaration only. */
int xll_docs(HMODULE dll);
#else
#include "docs.c"
#endif
static void dual_check(HMODULE dll, const char *name, CoreDual core, XLOPER12 *input) {
    Dual udf = (Dual)(void (*)(void))GetProcAddress(dll, name);
    check(udf != NULL); if (udf == NULL) { return; }
    double expected[2]; const double values[] = {0.5, 2.0};
    check(core(values, 2, expected, 2, NULL) == 0); row_bits(udf(input), expected);
    input->val.array.columns = 1;
    const XLOPER12 *out = udf(input); check(out->xltype == xltypeErr && out->val.err == xlerrNum);
    input->val.array.columns = 2;
}
int main(int argc, char **argv) {
    if (argc < 3) { return 1; }
    wchar_t path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { (void)fprintf(stderr, "LoadLibraryW: %lu\n", GetLastError()); return 1; }
    typedef int (WINAPI *Auto)(void);
    Auto open = (Auto)(void (*)(void))GetProcAddress(dll, "xlAutoOpen");
    Auto close = (Auto)(void (*)(void))GetProcAddress(dll, "xlAutoClose");
    check(open != NULL && close != NULL);
    if (open != NULL) { check(open() == 1); }
    check(registrations == 156);
    for (size_t i = 0; i < 156; ++i) { check(seen[i] == 1); }
    check(xll_samples(dll));
    check(xll_replay(dll, argv[2]));
    check(xll_exact(dll));
    check(xll_docs(dll));

    XLOPER12 cells[2] = {{.val.num = 0.5, .xltype = xltypeNum}, {.val.num = 2, .xltype = xltypeNum}};
    XLOPER12 input = {.val.array = {cells, 1, 2}, .xltype = xltypeMulti};
    dual_check(dll, "xll_dual_sin", rm_algebras_dual_sin, &input);
    dual_check(dll, "xll_dual_cos", rm_algebras_dual_cos, &input);
    dual_check(dll, "xll_dual_tan", rm_algebras_dual_tan, &input);
    Basis basis = (Basis)(void (*)(void))GetProcAddress(dll, "xll_basis_product");
    check(basis != NULL);
    if (basis != NULL) {
        cells[0].val.num = -1; input.val.array.columns = 1;
        const int8_t sig[] = {-1}; int8_t sign = 0; size_t index = 0;
        check(rm_algebras_basis_product(sig, 1, 1, 1, &sign, &index, NULL) == 0);
        const double expected[] = {(double)sign, (double)index}; row_bits(basis(&input, 1, 1), expected);
        const XLOPER12 *out = basis(&input, -1, 1); check(out->xltype == xltypeErr && out->val.err == xlerrNum);
        out = basis(&input, 0.5, 1); check(out->xltype == xltypeErr && out->val.err == xlerrNum);
        XLOPER12 bad_cell = {.val.num = 2, .xltype = xltypeNum};
        XLOPER12 bad_sig = {.val.array = {&bad_cell, 1, 1}, .xltype = xltypeMulti};
        out = basis(&bad_sig, 0, 0); check(out->xltype == xltypeErr && out->val.err == xlerrNum);
    }
    if (close != NULL) { check(close() == 1); }
    check(frees >= 8);
    check(FreeLibrary(dll) != 0);
    (void)printf("XLL: %u registrations, %u failures\n", registrations, failures);
    return failures == 0 ? 0 : 1;
}

/* Check docs/excel-xll.md against the exported UDFs. Included by harness.c. */
#define DOC_PATH "docs/excel-xll.md"
#define DOC_MARKER "<!-- expected output of the XLL harness example -->"
#define DOC_LINES 4
#define DOC_WIDTH 160
typedef XLOPER12 * (WINAPI *DocUdf1)(XLOPER12 *);
typedef XLOPER12 * (WINAPI *DocUdf2)(XLOPER12 *, XLOPER12 *);
static void doc_format(char *line, const XLOPER12 *out, const char *call) {
    int used = snprintf(line, DOC_WIDTH, "%s =", call);
    if (out == NULL) { (void)snprintf(line, DOC_WIDTH, "%s = (null)", call); return; }
    if (out->xltype == xltypeErr) {
        (void)snprintf(line + used, (size_t)(DOC_WIDTH - used), " %s", out->val.err == xlerrNum ? "#NUM!" : "#VALUE!");
        return;
    }
    if (out->xltype != xltypeMulti || out->val.array.lparray == NULL) { return; }
    const int32_t n = out->val.array.rows * out->val.array.columns;
    for (int32_t i = 0; i < n && used > 0 && used < DOC_WIDTH; ++i) {
        used += snprintf(line + used, (size_t)(DOC_WIDTH - used), "%s%.12g", i == 0 ? " " : ", ", out->val.array.lparray[i].val.num);
    }
}
static void doc_lines(HMODULE dll, char lines[DOC_LINES][DOC_WIDTH]) {
    XLOPER12 one[2] = {{.val.num = 0.5, .xltype = xltypeNum}, {.val.num = 2, .xltype = xltypeNum}};
    XLOPER12 in_one = {.val.array = {one, 1, 2}, .xltype = xltypeMulti};
    XLOPER12 neg[2] = {{.val.num = -1, .xltype = xltypeNum}, {.val.num = 1, .xltype = xltypeNum}};
    XLOPER12 in_neg = {.val.array = {neg, 1, 2}, .xltype = xltypeMulti};
    XLOPER12 sp[2] = {{.val.num = 2, .xltype = xltypeNum}, {.val.num = 0.5, .xltype = xltypeNum}};
    XLOPER12 in_sp = {.val.array = {sp, 1, 2}, .xltype = xltypeMulti};
    XLOPER12 gamma = {.val.num = -1, .xltype = xltypeNum};
    XLOPER12 in_gamma = {.val.array = {&gamma, 1, 1}, .xltype = xltypeMulti};
    XLOPER12 elem[2] = {{.val.num = 0.5, .xltype = xltypeNum}, {.val.num = 1, .xltype = xltypeNum}};
    XLOPER12 in_elem = {.val.array = {elem, 1, 2}, .xltype = xltypeMulti};
    DocUdf1 dual_sin = (DocUdf1)(void (*)(void))GetProcAddress(dll, "xll_dual_sin");
    DocUdf1 split_polar = (DocUdf1)(void (*)(void))GetProcAddress(dll, "xll_split_polar");
    DocUdf1 dual_sqrt = (DocUdf1)(void (*)(void))GetProcAddress(dll, "xll_dual_sqrt");
    DocUdf2 exp_udf = (DocUdf2)(void (*)(void))GetProcAddress(dll, "xll_exp");
    check(dual_sin != NULL && split_polar != NULL && dual_sqrt != NULL && exp_udf != NULL);
    if (dual_sin == NULL || split_polar == NULL || dual_sqrt == NULL || exp_udf == NULL) { return; }
    doc_format(lines[0], dual_sin(&in_one), "=ALGEBRAS.DUAL_SIN({0.5, 2})");
    doc_format(lines[1], exp_udf(&in_gamma, &in_elem), "=ALGEBRAS.EXP({-1}, {0.5, 1})");
    doc_format(lines[2], split_polar(&in_sp), "=ALGEBRAS.SPLIT_POLAR({2, 0.5})");
    doc_format(lines[3], dual_sqrt(&in_neg), "=ALGEBRAS.DUAL_SQRT({-1, 1})");
}
static int doc_ids(const char *text) {
    int ok = 1;
    static const char *const ids[] = {
#define UDF(c, id, shape, help) "ALGEBRAS." #id,
#include "udf_list.h"
#include "udf_oct.h"
#undef UDF
    };
    for (size_t i = 0; i < sizeof(ids) / sizeof(ids[0]); ++i) {
        if (strstr(text, ids[i]) == NULL) { (void)fprintf(stderr, "docs: id missing: %s\n", ids[i]); ok = 0; }
    }
    /* The additional worksheet names are documented in the package README. */
    static char readme[16384];
    FILE *file = fopen("excel-xll/README.md", "rb");
    if (file == NULL) { return 0; }
    const size_t length = fread(readme, 1, sizeof(readme) - 1, file);
    (void)fclose(file); readme[length] = '\0';
    static const char *const added[] = {
#define UDF(c, id, shape, help) "ALGEBRAS." #id,
#include "udf_gaps.h"
#undef UDF
    };
    for (size_t i = 0; i < sizeof(added) / sizeof(added[0]); ++i) {
        if (strstr(readme, added[i]) == NULL) { (void)fprintf(stderr, "README: id absent: %s\n", added[i]); ok = 0; }
    }
    return ok;
}
static int xll_docs(HMODULE dll) {
    static char text[1 << 18];
    FILE *file = fopen(DOC_PATH, "rb");
    if (file == NULL) { (void)fprintf(stderr, "docs: cannot open %s\n", DOC_PATH); return 0; }
    const size_t length = fread(text, 1, sizeof(text) - 1, file);
    (void)fclose(file); text[length] = '\0';
    int ok = doc_ids(text) && strstr(text, "TODO") == NULL;
    char lines[DOC_LINES][DOC_WIDTH] = {{0}};
    doc_lines(dll, lines);
    const char *cursor = strstr(text, DOC_MARKER);
    if (cursor == NULL) { (void)fprintf(stderr, "docs: marker missing\n"); return 0; }
    cursor = strstr(cursor, "```text\n");
    if (cursor == NULL) { (void)fprintf(stderr, "docs: text block missing\n"); return 0; }
    cursor += strlen("```text\n");
    for (int i = 0; i < DOC_LINES; ++i) {
        const char *end = strchr(cursor, '\n');
        const size_t n = end == NULL ? strlen(cursor) : (size_t)(end - cursor);
        if (strlen(lines[i]) != n || strncmp(cursor, lines[i], n) != 0) {
            (void)fprintf(stderr, "docs: line %d differs\n  harness: %s\n  document: %.*s\n", i + 1, lines[i], (int)n, cursor);
            ok = 0; break;
        }
        cursor = end == NULL ? cursor + n : end + 1;
    }
    if (ok && strncmp(cursor, "```", 3) != 0) { (void)fprintf(stderr, "docs: extra lines in block\n"); ok = 0; }
    return ok;
}

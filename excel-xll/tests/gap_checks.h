/* Given worksheet arguments, compare the new bindings with C and existing pinned data. */
static void gap_pinned_result(const char *name, const XLOPER12 *out, size_t count, const char *p) {
    if (strcmp(name, "version") == 0) {
        const char *end = strrchr(p, '"');
        if (*p != '"' || end == p || end == NULL) { check(0); return; }
        const size_t length = (size_t)(end - p - 1); char version[64] = {0};
        if (length >= sizeof(version)) { check(0); return; }
        memcpy(version, p + 1, length); check(text_equals(out, version)); return;
    }
    double expected[9] = {0}; size_t n = 0;
    while (*p != '\0' && n < 9) {
        char *end = NULL; const double v = strtod(p, &end);
        if (end != p) { expected[n] = v; ++n; p = end; } else { ++p; }
    }
    if (strcmp(name, "to_euler") == 0 && n == 3) { expected[n] = 0; ++n; }
    check(n == count && same_result(out, expected, count, 0));
}
static void gap_pin(const char *name, const XLOPER12 *out, size_t count) {
    FILE *file = fopen("tests/data/plain_api.tsv", "r"); check(file != NULL); if (file == NULL) { return; }
    char line[8192]; int found = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        const size_t len = strlen(name);
        if (strncmp(line, name, len) != 0 || line[len] != ' ') { continue; }
        const char *p = strchr(line, '\t'); if (p == NULL) { break; }
        found = 1; gap_pinned_result(name, out, count, p + 1); break;
    }
    check(found); (void)fclose(file);
}
#define GAP_LOAD(type, name) type name = (type)(void (*)(void))udf_address(dll, "xll_" #name); if ((name) == NULL) { return; }
static void gap_reals(HMODULE dll) {
    const double g[] = {-1, -1}; const int8_t sig[] = {-1, -1};
    const double a[] = {0.7310585786, -1.2345678901, 0.3183008862, 2.2360679775};
    const double b[] = {-0.4142135624, 0.5772156649, 1.6180339887, -0.6931481806};
    const double bad[] = {0, 0, 0, 0}; double out[4] = {0};
    XLOPER12 sg[2]; XLOPER12 sa[4]; XLOPER12 sb[4]; XLOPER12 sz[4];
    XLOPER12 rg = range(g, 2, sg); XLOPER12 ra = range(a, 4, sa); XLOPER12 rb = range(b, 4, sb); XLOPER12 rz = range(bad, 4, sz);
    GAP_LOAD(Udf3, cd_mul) GAP_LOAD(Udf2, cd_norm) GAP_LOAD(Udf2, division_inverse)
    GAP_LOAD(Udf3, division_div_left) GAP_LOAD(Udf3, division_div_right)
    gap_pin("cd_mul", cd_mul(&rg, &ra, &rb), 4); gap_pin("cd_norm", cd_norm(&rg, &ra), 1);
    gap_pin("division_inverse", division_inverse(&rg, &ra), 4);
    gap_pin("division_div_left", division_div_left(&rg, &ra, &rb), 4);
    gap_pin("division_div_right", division_div_right(&rg, &ra, &rb), 4);
    check(rm_algebras_cd_mul(sig, 2, a, 4, b, 4, out, 4, NULL) == 0);
    check(same_result(cd_mul(&rg, &ra, &rb), out, 4, 0));
    check(is_error(cd_mul(&rg, &ra, &rg))); check(is_error(cd_norm(&rg, &rg)));
    check(is_error(division_inverse(&rg, &rz))); check(is_error(division_div_left(&rg, &ra, &rz)));
    check(is_error(division_div_right(&rg, &ra, &rz)));
    typedef XLOPER12 *(WINAPI *NoArgs)(void); GAP_LOAD(NoArgs, version) gap_pin("version", version(), 0);
}
static void gap_rotations(HMODULE dll) {
    const double q[] = {0.18257418584, 0.36514837167, 0.54772255751, 0.73029674334};
    const double v[] = {0.31, -0.27, 0.19}; double matrix[9] = {0}; double out[4] = {0};
    const double qs[] = {0.5, 0.5, 0.5, 0.5, 0.18257418584, 0.36514837167, 0.54772255751, 0.73029674334};
    const double weights[] = {0.3, 0.7};
    XLOPER12 sq[4]; XLOPER12 sv[3]; XLOPER12 sm[9]; XLOPER12 sw[2]; XLOPER12 ss[8];
    XLOPER12 rq = range(q, 4, sq); XLOPER12 rv = range(v, 3, sv);
    check(rm_algebras_rotation_to_matrix(q, matrix, NULL) == 0); XLOPER12 rm = range(matrix, 9, sm);
    XLOPER12 rw = range(weights, 2, sw); XLOPER12 rs = range(qs, 8, ss);
    GAP_LOAD(Udf1, rotation_from_matrix) GAP_LOAD(Udf1, to_axis_angle) GAP_LOAD(Udf1, from_rotation_vector)
    GAP_LOAD(Udf1, to_rotation_vector) GAP_LOAD(UdfA, from_euler) GAP_LOAD(UdfA, to_euler) GAP_LOAD(Udf2, mean_rotation)
    gap_pin("rotation_from_matrix", rotation_from_matrix(&rm), 4); gap_pin("to_axis_angle", to_axis_angle(&rq), 4);
    gap_pin("from_rotation_vector", from_rotation_vector(&rv), 4); gap_pin("to_rotation_vector", to_rotation_vector(&rq), 3);
    gap_pin("from_euler", from_euler(&rv, 0), 4); gap_pin("to_euler", to_euler(&rq, 0), 4);
    gap_pin("mean_rotation", mean_rotation(&rs, &rw), 4);
    for (int32_t order = 0; order < 12; ++order) {
        check(rm_algebras_from_euler(v, order, out, NULL) == 0); check(same_result(from_euler(&rv, order), out, 4, 0));
        int32_t lock = 0; check(rm_algebras_to_euler(q, order, out, &lock, NULL) == 0); out[3] = lock;
        check(same_result(to_euler(&rq, order), out, 4, 0));
    }
    check(is_error(rotation_from_matrix(&rq))); check(is_error(to_axis_angle(&rv)));
    check(is_error(from_rotation_vector(&rq))); check(is_error(to_rotation_vector(&rv)));
    check(is_error(from_euler(&rv, 0.5))); check(is_error(to_euler(&rq, 12)));
    check(is_error(mean_rotation(&rq, &rw)));
    const double gimbal_q[] = {0.5, 0.5, 0.5, -0.5};
    rq = range(gimbal_q, 4, sq); int32_t lock = 0;
    check(rm_algebras_to_euler(gimbal_q, 0, out, &lock, NULL) == 0); out[3] = lock;
    check(same_result(to_euler(&rq, 0), out, 4, 0));

}
static void gap_expressions(HMODULE dll) {
    typedef XLOPER12 *(WINAPI *Count)(double);
    GAP_LOAD(Count, bracketing_length) GAP_LOAD(Count, bracketing_count)
    GAP_LOAD(Count, left_bracketing) GAP_LOAD(Count, right_bracketing) GAP_LOAD(Count, balanced_bracketing)
    GAP_LOAD(UdfA, check_expression) GAP_LOAD(Udf1, next_bracketing)
    for (size_t n = 1; n <= 8; ++n) {
        size_t length = 0; uint64_t count = 0; int32_t word[16] = {0}; size_t written = 0; double flat[17] = {0}; char text[32];
        check(rm_algebras_bracketing_length(n, &length, NULL) == 0); flat[0] = (double)length;
        check(same_result(bracketing_length((double)n), flat, 1, 0));
        check(rm_algebras_bracketing_count(n, &count, NULL) == 0); (void)snprintf(text, sizeof(text), "%llu", (unsigned long long)count);
        check(text_equals(bracketing_count((double)n), text));
#define GAP_BRACKET(name) check(rm_algebras_##name(n, word, 16, &written, NULL) == 0); \
        for (size_t j = 0; j < written; ++j) { flat[j] = word[j]; } \
        check(same_result(name((double)n), flat, written, 0));
        GAP_BRACKET(left_bracketing) GAP_BRACKET(right_bracketing) GAP_BRACKET(balanced_bracketing)
#undef GAP_BRACKET
        XLOPER12 storage[16]; XLOPER12 rw = range(flat, written, storage); size_t stack = 0;
        check(rm_algebras_check_expression(word, written, n, &stack, NULL) == 0); const double expected_stack = (double)stack;
        check(same_result(check_expression(&rw, (double)n), &expected_stack, 1, 0));
        int32_t more = 0; check(rm_algebras_next_bracketing(word, written, &more, NULL) == 0); flat[0] = more;
        for (size_t j = 0; j < written; ++j) { flat[j + 1] = word[j]; }
        check(same_result(next_bracketing(&rw), flat, written + 1, 0));
    }
    check(is_error(bracketing_length(9007199254740991.0))); check(is_error(bracketing_length(0))); check(is_error(bracketing_count(0)));
    check(is_error(left_bracketing(2049))); check(is_error(right_bracketing(-1))); check(is_error(balanced_bracketing(0.5)));
    const double bad[] = {-1}; XLOPER12 cell[1]; XLOPER12 rb = range(bad, 1, cell);
    check(is_error(check_expression(&rb, 1))); check(is_error(next_bracketing(&rb)));
    const double fractional[] = {0.5}; rb = range(fractional, 1, cell); check(is_error(next_bracketing(&rb)));
}
static void gap_intervals(HMODULE dll) {
    const int8_t sig[] = {-1}; const double g[] = {-1}; const double values[] = {1, 2, -1, 1, 0.5, 1, 2, 3};
    const RmAlgebrasInterval a[] = {{1, 2}, {-1, 1}, {0.5, 1}, {2, 3}};
    const int32_t steps[] = {0, 1, -1}; const double codes[] = {0, 1, -1};
    RmAlgebrasInterval out[2] = {{0, 0}}; double flat[4] = {0};
    XLOPER12 sg[1]; XLOPER12 sa[8]; XLOPER12 sb[4]; XLOPER12 sc[3];
    XLOPER12 rg = range(g, 1, sg); XLOPER12 ra = range(values, 4, sa); XLOPER12 rb = range(values + 4, 4, sb); XLOPER12 rc = range(codes, 3, sc);
    GAP_LOAD(Udf2, conj_interval) GAP_LOAD(Udf4, associator_interval)
    GAP_LOAD(Udf3, evaluate_interval) GAP_LOAD(Udf2, product_all_orders_interval)
    check(rm_algebras_conj_interval(sig, 1, a, 2, out, 2, NULL) == 0); interval_flat(out, 2, flat);
    check(same_result(conj_interval(&rg, &ra), flat, 4, 0)); check(is_error(conj_interval(&rg, &rg)));
    check(rm_algebras_associator_interval(sig, 1, a, 2, a + 2, 2, a, 2, out, 2, NULL) == 0); interval_flat(out, 2, flat);
    check(same_result(associator_interval(&rg, &ra, &rb, &ra), flat, 4, 0)); check(is_error(associator_interval(&rg, &ra, &rb, &rg)));
    ra = range(values, 8, sa);
    check(rm_algebras_evaluate_interval(sig, 1, steps, 3, a, 4, 2, out, 2, NULL) == 0); interval_flat(out, 2, flat);
    check(same_result(evaluate_interval(&rg, &rc, &ra), flat, 4, 0)); check(is_error(evaluate_interval(&rg, &rg, &ra)));
    check(rm_algebras_product_all_orders_interval(sig, 1, a, 4, 2, out, 2, NULL) == 0); interval_flat(out, 2, flat);
    check(same_result(product_all_orders_interval(&rg, &ra), flat, 4, 0)); check(is_error(product_all_orders_interval(&rg, &rg)));
    const double zero[] = {0, 0, 0, 0}; const double inverse[] = {0, -6};
    ra = range(zero, 4, sa); rc = range(inverse, 2, sc); check(is_error(evaluate_interval(&rg, &rc, &ra)));
    const double reversed[] = {2, 1, 0, 0}; ra = range(reversed, 4, sa); check(is_error(conj_interval(&rg, &ra)));

}
static void gap_fraction_result(const XLOPER12 *got, const RmAlgebrasRatio *expected, size_t count) {
    check(got != NULL);
    if (got == NULL) { return; }
    check(got->xltype == xltypeMulti && got->val.array.columns == (int32_t)count);
    if (got->xltype != xltypeMulti || got->val.array.columns != (int32_t)count) { return; }
    for (size_t j = 0; j < count; ++j) {
        char text[96]; (void)snprintf(text, sizeof(text), "%lld/%lld", (long long)expected[j].num, (long long)expected[j].den);
        check(text_equals(&got->val.array.lparray[j], text));
    }
}
static void gap_exact_numbers(HMODULE dll) {
    const double g[] = {-1}; const int8_t sig[] = {-1}; const RmAlgebrasRatio a[] = {{1, 3}, {2, 9}}; RmAlgebrasRatio out[16] = {{0, 1}};
    XLOPER12 sg[1]; XLOPER12 rg = range(g, 1, sg); XLOPER12 x = {0}; XLOPER12 y = {0}; XCHAR sx[512]; XCHAR sy[512];
    GAP_LOAD(Udf1, ratio_new) GAP_LOAD(Udf1, ratio_inverse) GAP_LOAD(Udf2, inverse_exact)
    GAP_LOAD(Udf3, div_left_exact) GAP_LOAD(Udf3, div_right_exact) GAP_LOAD(Udf4, associator_exact)
    GAP_LOAD(Udf1, zero_divisor_quartic) GAP_LOAD(Udf1, left_determinant)
#define GAP_FRACTIONS(call, count) gap_fraction_result(call, out, count)
    text_cell(&x, "1/3", sx); check(rm_algebras_ratio_new(a, out, NULL) == 0); GAP_FRACTIONS(ratio_new(&x), 1);
    check(rm_algebras_ratio_inverse(a, out, NULL) == 0); GAP_FRACTIONS(ratio_inverse(&x), 1);
    text_cell(&x, "1/3;2/9", sx); text_cell(&y, "1/3;2/9", sy);
    check(rm_algebras_inverse_exact(sig, 1, a, 2, out, 2, NULL) == 0); GAP_FRACTIONS(inverse_exact(&rg, &x), 2);
    check(rm_algebras_div_left_exact(sig, 1, a, 2, a, 2, out, 2, NULL) == 0); GAP_FRACTIONS(div_left_exact(&rg, &x, &y), 2);
    check(rm_algebras_div_right_exact(sig, 1, a, 2, a, 2, out, 2, NULL) == 0); GAP_FRACTIONS(div_right_exact(&rg, &x, &y), 2);
    check(rm_algebras_associator_exact(sig, 1, a, 2, a, 2, a, 2, out, 2, NULL) == 0); GAP_FRACTIONS(associator_exact(&rg, &x, &y, &x), 2);
    RmAlgebrasRatio v[16]; for (size_t j = 0; j < 16; ++j) { v[j].num = j == 0 ? 1 : 0; v[j].den = 1; }
    text_cell(&x, "1;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0", sx);
    check(rm_algebras_zero_divisor_quartic(v, 16, out, NULL) == 0); GAP_FRACTIONS(zero_divisor_quartic(&x), 1);
    check(rm_algebras_left_determinant(v, 16, out, NULL) == 0); GAP_FRACTIONS(left_determinant(&x), 1);
    text_cell(&x, "bad", sx); check(is_error(ratio_new(&x))); check(is_error(ratio_inverse(&x)));
    check(is_error(inverse_exact(&rg, &x))); check(is_error(div_left_exact(&rg, &x, &y)));
    check(is_error(div_right_exact(&rg, &x, &y))); check(is_error(associator_exact(&rg, &x, &y, &y)));
    check(is_error(zero_divisor_quartic(&x))); check(is_error(left_determinant(&x)));
    text_cell(&x, "170141183460469231731687303715884105727", sx);
    const XLOPER12 *got = ratio_new(&x); check(got->xltype == xltypeMulti && text_equals(got->val.array.lparray, "170141183460469231731687303715884105727/1"));
    text_cell(&x, "-170141183460469231731687303715884105728", sx);
    got = ratio_new(&x); check(got->xltype == xltypeMulti && text_equals(got->val.array.lparray, "-170141183460469231731687303715884105728/1"));
    text_cell(&x, "170141183460469231731687303715884105728", sx); check(is_error(ratio_new(&x)));
    text_cell(&x, "-170141183460469231731687303715884105729", sx); check(is_error(ratio_new(&x)));
    text_cell(&x, "1/0", sx); check(is_error(ratio_new(&x)));
    text_cell(&x, "1/170141183460469231731687303715884105728", sx); check(is_error(ratio_new(&x)));
    text_cell(&x, "1/3;2/9;0", sx); check(is_error(inverse_exact(&rg, &x)));
    text_cell(&x, "0;0", sx); check(is_error(inverse_exact(&rg, &x)));
    check(is_error(div_left_exact(&rg, &y, &x))); check(is_error(div_right_exact(&rg, &y, &x)));

    text_cell(&x, "0", sx); check(is_error(ratio_inverse(&x)));
#undef GAP_FRACTIONS
}
#undef GAP_LOAD

/* C99 smoke test of the static library: layouts, values, return codes and the detail struct. */
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

#include "ricemath_algebras.h"

typedef RmAlgebrasErrorDetail Detail;

static int g_checks = 0;
static int g_failed = 0;

/* One macro writes the check function of each type, so both types share one report format. */
#define DEFINE_CHECK(NAME, TYPE, FMT)                                                         \
    static void NAME(const char *what, TYPE got, TYPE want)                                   \
    {                                                                                         \
        g_checks++;                                                                           \
        if (got != want) {                                                                    \
            g_failed = 1;                                                                     \
            printf("FAIL %s: got " FMT ", want " FMT "\n", what, got, want);                  \
        }                                                                                     \
    }

DEFINE_CHECK(check_int, long, "%ld")
DEFINE_CHECK(check_real, double, "%g")

static void check_text(const char *what, const char *got, const char *want)
{
    g_checks++;
    if (strcmp(got, want) != 0) {
        g_failed = 1;
        printf("FAIL %s: got \"%s\", want \"%s\"\n", what, got, want);
    }
}

static void check_layout(void)
{
    check_int("sizeof detail", (long)sizeof(Detail), 208);
    check_int("offsetof code", (long)offsetof(Detail, code), 0);
    check_int("offsetof set", (long)offsetof(Detail, set), 4);
    check_int("offsetof expected", (long)offsetof(Detail, expected), 8);
    check_int("offsetof found", (long)offsetof(Detail, found), 16);
    check_int("offsetof index", (long)offsetof(Detail, index), 24);
    check_int("offsetof expected_value", (long)offsetof(Detail, expected_value), 32);
    check_int("offsetof found_value", (long)offsetof(Detail, found_value), 40);
    check_int("offsetof field", (long)offsetof(Detail, field), 48);
    check_int("offsetof reason", (long)offsetof(Detail, reason), 80);
}

static void check_fixed(void)
{
    check_int("kind of 3+256*5", rm_algebras_error_kind(3 + 256 * 5), RM_ALGEBRAS_NULL_POINTER);
    check_int("kind of 0", rm_algebras_error_kind(0), RM_ALGEBRAS_OK);
    check_text("kind name 2", rm_algebras_error_kind_name(RM_ALGEBRAS_NO_VALUE), "no_value");
    check_text("kind name unknown", rm_algebras_error_kind_name(77), "unknown");
    check_int("version is text", rm_algebras_version() != NULL && rm_algebras_version()[0] != 0, 1);
}

static void check_basis_product(void)
{
    const int8_t g[2] = {-1, -1};
    int8_t sign = 99;
    size_t index = 99;
    Detail d;

    memset(&d, 0xAB, sizeof d);
    check_int("basis_product ok", rm_algebras_basis_product(g, 2, 0, 3, &sign, &index, &d), 0);
    check_int("basis_product sign", sign, 1);
    check_int("basis_product index", (long)index, 3);
    check_int("basis_product ok detail code", d.code, 0);
    check_int("basis_product ok detail set", d.set, 0);

    sign = 99;
    index = 99;
    check_int("basis_product i error", rm_algebras_basis_product(g, 2, 4, 0, &sign, &index, &d),
              1 + 256 * 3);
    check_int("error detail code", d.code, 1 + 256 * 3);
    check_text("error detail field", d.field, "i");
    check_text("error detail reason", d.reason, "must be below the dimension of the signature");
    check_int("error detail set bits", (long)(d.set & ~31u), 0);
    check_int("error leaves out_sign", sign, 99);
    check_int("error leaves out_index", (long)index, 99);

    check_int("null detail error", rm_algebras_basis_product(g, 2, 4, 0, &sign, &index, NULL),
              1 + 256 * 3);
    check_int("null out_index", rm_algebras_basis_product(g, 2, 0, 3, &sign, NULL, &d),
              3 + 256 * 6);
    check_text("null out_index field", d.field, "out_index");
    check_text("null out_index reason", d.reason, "the pointer is null");
    check_int("null out_sign", rm_algebras_basis_product(g, 2, 0, 3, NULL, &index, NULL),
              3 + 256 * 5);
    check_int("null gammas", rm_algebras_basis_product(NULL, 2, 0, 3, &sign, &index, &d), 3 + 256);
    check_text("null gammas field", d.field, "gammas");
}

static void check_cd(void)
{
    const int8_t g[2] = {-1, -1};
    const double one[4] = {1, 0, 0, 0};
    const double e1[4] = {0, 1, 0, 0};
    const double q[4] = {1, 2, 3, 4};
    double out[4] = {9, 9, 9, 9};
    double norm = 9;
    Detail d;

    check_int("cd_mul ok", rm_algebras_cd_mul(g, 2, e1, 4, e1, 4, out, 4, &d), 0);
    check_real("e1*e1 [0]", out[0], -1);
    check_real("e1*e1 [1]", out[1], 0);
    check_int("cd_mul one", rm_algebras_cd_mul(g, 2, one, 4, q, 4, out, 4, NULL), 0);
    check_real("1*q [3]", out[3], 4);
    check_int("cd_conj ok", rm_algebras_cd_conj(g, 2, q, 4, out, 4, &d), 0);
    check_real("conj [0]", out[0], 1);
    check_real("conj [2]", out[2], -3);
    check_int("cd_norm ok", rm_algebras_cd_norm(g, 2, one, 4, &norm, &d), 0);
    check_real("norm of one", norm, 1);
    check_int("division_inverse ok", rm_algebras_division_inverse(g, 2, one, 4, out, 4, &d), 0);
    check_real("inverse of one", out[0], 1);
    check_int("division_div_right ok", rm_algebras_division_div_right(g, 2, q, 4, one, 4, out, 4, &d), 0);
    check_real("q/1 [1]", out[1], 2);
    check_int("division_div_left ok", rm_algebras_division_div_left(g, 2, q, 4, one, 4, out, 4, &d), 0);
    check_real("1\\q [2]", out[2], 3);
    check_int("commutator ok", rm_algebras_division_commutator(g, 2, q, 4, q, 4, out, 4, &d), 0);
    check_real("commutator of q and q", out[1], 0);
    check_int("associator ok", rm_algebras_division_associator(g, 2, q, 4, q, 4, q, 4, out, 4, &d), 0);
    check_real("associator in quaternions", out[0], 0);
    check_int("moufang_left ok", rm_algebras_division_moufang_left(g, 2, q, 4, q, 4, q, 4, out, 4, &d), 0);
    check_int("moufang_right ok", rm_algebras_division_moufang_right(g, 2, q, 4, q, 4, q, 4, out, 4, &d), 0);
    check_int("moufang_middle ok", rm_algebras_division_moufang_middle(g, 2, q, 4, q, 4, q, 4, out, 4, &d), 0);
    out[0] = 9;
    check_int("cd_mul null out", rm_algebras_cd_mul(g, 2, one, 4, one, 4, NULL, 4, &d), 3 + 256 * 7);
    check_text("cd_mul null out field", d.field, "out");
    check_int("cd_mul short out", rm_algebras_cd_mul(g, 2, one, 4, one, 4, out, 2, &d), 1 + 256 * 8);
    check_real("short out unchanged", out[0], 9);
}

static void check_dual(void)
{
    const double zero_one[2] = {0, 1};
    const double four_one[2] = {4, 1};
    double out[2] = {9, 9};
    Detail d;

    check_int("dual_sin ok", rm_algebras_dual_sin(zero_one, 2, out, 2, &d), 0);
    check_real("sin 0", out[0], 0);
    check_real("sin' 0", out[1], 1);
    check_int("dual_cos ok", rm_algebras_dual_cos(zero_one, 2, out, 2, &d), 0);
    check_real("cos 0", out[0], 1);
    check_int("dual_sqrt ok", rm_algebras_dual_sqrt(four_one, 2, out, 2, &d), 0);
    check_real("sqrt 4", out[0], 2);
    check_real("sqrt' 4", out[1], 0.25);
    check_int("dual_powf ok", rm_algebras_dual_powf(four_one, 2, 2.0, out, 2, &d), 0);
    check_real("4^2", out[0], 16);
    check_real("(4^2)'", out[1], 8);
    check_int("dual_exp_m1 ok", rm_algebras_dual_exp_m1(zero_one, 2, out, 2, &d), 0);
    check_real("exp_m1 0", out[0], 0);
    check_real("exp_m1' 0", out[1], 1);
    check_int("dual_ln_1p ok", rm_algebras_dual_ln_1p(zero_one, 2, out, 2, &d), 0);
    check_real("ln_1p' 0", out[1], 1);
    check_int("dual_tan ok", rm_algebras_dual_tan(zero_one, 2, out, 2, &d), 0);
    check_int("dual_sinh ok", rm_algebras_dual_sinh(zero_one, 2, out, 2, &d), 0);
    check_int("dual_cosh ok", rm_algebras_dual_cosh(zero_one, 2, out, 2, &d), 0);
    check_int("dual_tanh ok", rm_algebras_dual_tanh(zero_one, 2, out, 2, &d), 0);
    check_int("dual_atan ok", rm_algebras_dual_atan(zero_one, 2, out, 2, &d), 0);
    check_int("dual_asin ok", rm_algebras_dual_asin(zero_one, 2, out, 2, &d), 0);
    check_int("dual_acos ok", rm_algebras_dual_acos(zero_one, 2, out, 2, &d), 0);
    check_int("dual_asinh ok", rm_algebras_dual_asinh(zero_one, 2, out, 2, &d), 0);
    check_int("dual_atanh ok", rm_algebras_dual_atanh(zero_one, 2, out, 2, &d), 0);

    out[0] = 9;
    out[1] = 9;
    check_int("dual null out", rm_algebras_dual_sin(zero_one, 2, NULL, 2, &d), 3 + 256 * 3);
    check_text("dual null out field", d.field, "out");
    check_int("dual null x", rm_algebras_dual_sin(NULL, 2, out, 2, &d), 3 + 256);
    check_text("dual null x field", d.field, "x");
    check_int("dual bad length", rm_algebras_dual_sin(zero_one, 1, out, 2, &d), 1 + 256);
    check_text("dual bad length field", d.field, "x");
    check_real("dual error leaves out", out[0], 9);
    check_int("dual powf null out", rm_algebras_dual_powf(zero_one, 2, 2.0, NULL, 2, NULL),
              3 + 256 * 4);
}

static void check_element(void)
{
    const int8_t g[2] = {-1, -1};
    const double one[4] = {1, 0, 0, 0};
    const double zero[4] = {0, 0, 0, 0};
    double out[4] = {9, 9, 9, 9};
    double mat[16];
    Detail d;

    check_int("exp ok", rm_algebras_exp(g, 2, zero, 4, out, 4, &d), 0);
    check_real("exp 0", out[0], 1);
    check_int("ln ok", rm_algebras_ln(g, 2, one, 4, out, 4, &d), 0);
    check_real("ln 1", out[0], 0);
    check_int("powf ok", rm_algebras_powf(g, 2, one, 4, 2.0, out, 4, &d), 0);
    check_real("1^2", out[0], 1);
    check_int("sin ok", rm_algebras_sin(g, 2, zero, 4, out, 4, &d), 0);
    check_real("sin 0", out[0], 0);
    check_int("cos ok", rm_algebras_cos(g, 2, zero, 4, out, 4, &d), 0);
    check_real("cos 0", out[0], 1);
    check_int("sinh ok", rm_algebras_sinh(g, 2, zero, 4, out, 4, &d), 0);
    check_int("cosh ok", rm_algebras_cosh(g, 2, zero, 4, out, 4, &d), 0);
    check_real("cosh 0", out[0], 1);
    check_int("left_mul_matrix ok", rm_algebras_left_mul_matrix(g, 2, one, 4, mat, 16, &d), 0);
    check_real("left matrix [0]", mat[0], 1);
    check_real("left matrix [1]", mat[1], 0);
    check_real("left matrix [5]", mat[5], 1);
    check_int("right_mul_matrix ok", rm_algebras_right_mul_matrix(g, 2, one, 4, mat, 16, &d), 0);
    check_real("right matrix [10]", mat[10], 1);
    check_int("exp null out", rm_algebras_exp(g, 2, zero, 4, NULL, 4, &d), 3 + 256 * 5);
    check_text("exp null out field", d.field, "out");
}

static void check_properties(void)
{
    const int8_t complex_sig[1] = {-1};
    const int8_t quaternion_sig[2] = {-1, -1};
    const int8_t bad_sig[1] = {5};
    int32_t out = 99;
    Detail d;

    check_int("commutative complex", rm_algebras_is_commutative(complex_sig, 1, &out, &d), 0);
    check_int("complex commutes", out, 1);
    check_int("commutative quaternion", rm_algebras_is_commutative(quaternion_sig, 2, &out, &d), 0);
    check_int("quaternion does not commute", out, 0);
    check_int("associative quaternion", rm_algebras_is_associative(quaternion_sig, 2, &out, &d), 0);
    check_int("quaternion associates", out, 1);
    check_int("alternative quaternion", rm_algebras_is_alternative(quaternion_sig, 2, &out, &d), 0);
    check_int("flexible quaternion", rm_algebras_is_flexible(quaternion_sig, 2, &out, &d), 0);
    check_int("composition quaternion", rm_algebras_is_composition(quaternion_sig, 2, &out, &d), 0);
    check_int("composition value", out, 1);
    out = 99;
    check_int("bad signature", rm_algebras_is_commutative(bad_sig, 1, &out, &d), 1 + 256);
    check_text("bad signature field", d.field, "gammas");
    check_int("bad signature leaves out", out, 99);
    check_int("null out", rm_algebras_is_commutative(complex_sig, 1, NULL, &d), 3 + 256 * 3);
    check_text("null out field", d.field, "out");
    check_int("null sig", rm_algebras_is_commutative(NULL, 1, &out, NULL), 3 + 256);
}

static void check_arrays(void)
{
    const double u[7] = {1, 0, 0, 0, 0, 0, 0};
    const double v[7] = {0, 1, 0, 0, 0, 0, 0};
    const double z[2] = {2, 0};
    const double m[4] = {1, 0, 0, 1};
    const int8_t g[1] = {-1};
    double out7[7];
    double out2[2] = {9, 9};
    double out4[4] = {9, 9, 9, 9};
    int8_t pairs[4][6];
    size_t count = 99;
    int8_t kind = 99;
    Detail d;

    memset(pairs, 99, sizeof pairs);
    check_int("cross7 ok", rm_algebras_cross7(u, v, out7, &d), 0);
    check_real("cross7 e1 x e2 has no e1 part", out7[1], 0);
    check_int("cross7 null out", rm_algebras_cross7(u, v, NULL, &d), 3 + 256 * 3);
    check_int("sq kind null out", rm_algebras_split_quaternion_kind(m, NULL, &d), 3 + 256 * 2);
    check_int("sq kind ok", rm_algebras_split_quaternion_kind(m, &kind, &d), 0);
    check_int("two_term ok", rm_algebras_two_term_zero_divisors(g, 1, pairs, 4, &count, &d), 0);
    check_int("two_term null count", rm_algebras_two_term_zero_divisors(g, 1, pairs, 4, NULL, NULL),
              3 + 256 * 5);
    check_int("split_polar null out", rm_algebras_split_polar(z, NULL, &d), 3 + 256 * 2);
    check_int("split_polar null z", rm_algebras_split_polar(NULL, out2, &d), 3 + 256);
    check_text("split_polar null z field", d.field, "z");
    check_int("split_from_polar ok", rm_algebras_split_from_polar(1.0, 0.0, out2, &d), 0);
    check_real("from_polar [0]", out2[0], 1);
    check_real("from_polar [1]", out2[1], 0);
    check_int("split_sqrt ok", rm_algebras_split_sqrt(z, out2, &d), 0);
    check_int("split_sin ok", rm_algebras_split_sin(z, out2, &d), 0);
    check_int("split_cos ok", rm_algebras_split_cos(z, out2, &d), 0);
    check_int("split_polar ok", rm_algebras_split_polar(z, out2, &d), 0);
    check_int("to_null_basis ok", rm_algebras_to_null_basis(z, out2, &d), 0);
    check_int("from_null_basis ok", rm_algebras_from_null_basis(out2, out2, &d), 0);
    check_int("sq to_matrix ok", rm_algebras_split_quaternion_to_matrix(m, out4, &d), 0);
    check_int("sq from_matrix ok", rm_algebras_split_quaternion_from_matrix(m, out4, &d), 0);
}

int main(void)
{
    check_layout();
    check_fixed();
    check_basis_product();
    check_cd();
    check_dual();
    check_element();
    check_properties();
    check_arrays();
    printf("checks: %d\n", g_checks);
    return g_failed;
}

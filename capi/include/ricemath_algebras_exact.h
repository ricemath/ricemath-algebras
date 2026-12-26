/*
 * Exact fractions, big fractions, interval bounds and fast products of ricemath-algebras.
 * Written by hand: tools/gen_capi.py reads only capi/src/lib.rs. The library must be built with
 * the feature `exact` (the default of capi/Cargo.toml). Return codes and detail: see
 * ricemath_algebras.h.
 */
#ifndef RICEMATH_ALGEBRAS_EXACT_H
#define RICEMATH_ALGEBRAS_EXACT_H
#include <stddef.h>
#include <stdint.h>
#include "ricemath_algebras.h"
#ifdef __cplusplus
extern "C" {
#endif
__extension__ typedef __int128 rm_algebras_i128;
/* An exact fraction num/den; the results are in lowest terms with den > 0. */
typedef struct RmAlgebrasRatio {
    rm_algebras_i128 num;
    rm_algebras_i128 den;
} RmAlgebrasRatio;
/* A closed interval [lo, hi] of finite doubles with lo <= hi. */
typedef struct RmAlgebrasInterval {
    double lo;
    double hi;
} RmAlgebrasInterval;
/* Normalizes x to lowest terms; den 0 or an overflow is an error. */
int32_t rm_algebras_ratio_new(const RmAlgebrasRatio *x, RmAlgebrasRatio *out, RmAlgebrasErrorDetail *detail);
/* Exact inverse 1/x (unit: inverse of the unit of x); zero is NO_VALUE. */
int32_t rm_algebras_ratio_inverse(const RmAlgebrasRatio *x, RmAlgebrasRatio *out, RmAlgebrasErrorDetail *detail);
/* Exact product of a and b in the algebra of sig; out holds 2^sig_len fractions (unit: product of the units). */
int32_t rm_algebras_exact_mul(const int8_t *sig, size_t sig_len, const RmAlgebrasRatio *a, size_t a_len, const RmAlgebrasRatio *b, size_t b_len, RmAlgebrasRatio *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Exact conjugate of a; out holds 2^sig_len fractions (same unit as a). */
int32_t rm_algebras_exact_conj(const int8_t *sig, size_t sig_len, const RmAlgebrasRatio *a, size_t a_len, RmAlgebrasRatio *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Exact norm of a (unit: square of the unit of a). */
int32_t rm_algebras_exact_norm(const int8_t *sig, size_t sig_len, const RmAlgebrasRatio *a, size_t a_len, RmAlgebrasRatio *out, RmAlgebrasErrorDetail *detail);
/* Big fraction in decimal text "p/q" or "p" -> lowest terms "p/q". The size with the 0 byte is written to needed; if out_cap < *needed the buffer is not filled (out[0] is 0 when out_cap > 0). out may be NULL when out_cap is 0. */
int32_t rm_algebras_big_ratio_normalize(const char *x, char *out, size_t out_cap, size_t *needed, RmAlgebrasErrorDetail *detail);
/* Exact quotient x/y of two big fractions in decimal text; same buffer rule; y = 0 is NO_VALUE. */
int32_t rm_algebras_big_ratio_quotient(const char *x, const char *y, char *out, size_t out_cap, size_t *needed, RmAlgebrasErrorDetail *detail);
/* Interval product: contains the product of every pair of elements of a and b (unit: product of the units). */
int32_t rm_algebras_interval_mul(const int8_t *sig, size_t sig_len, const RmAlgebrasInterval *a, size_t a_len, const RmAlgebrasInterval *b, size_t b_len, RmAlgebrasInterval *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Interval inverse; NO_VALUE when the norm interval holds 0 (unit: inverse of the unit of a). */
int32_t rm_algebras_interval_inverse(const int8_t *sig, size_t sig_len, const RmAlgebrasInterval *a, size_t a_len, RmAlgebrasInterval *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Interval norm (unit: square of the unit of a). */
int32_t rm_algebras_interval_norm(const int8_t *sig, size_t sig_len, const RmAlgebrasInterval *a, size_t a_len, RmAlgebrasInterval *out, RmAlgebrasErrorDetail *detail);
/* Bracketed products and interval bounds. A step of an expression is one int32_t: k >= 0 is input k; -1 Mul, -2 Add, -3 Sub, -4 Neg, -5 Conj, -6 Inv. Many inputs are one flat array of count * 2^sig_len intervals. */
/* Number of steps (2n - 1) of a bracketing of n factors; n = 0 is INVALID_INPUT. This is the length of the buffer of the three functions below. */
int32_t rm_algebras_bracketing_length(size_t n, size_t *out, RmAlgebrasErrorDetail *detail);
/* Checks the steps; *stack is the stack size in elements. A bad step is INVALID_INPUT (field steps). */
int32_t rm_algebras_check_expression(const int32_t *steps, size_t steps_len, size_t input_count, size_t *stack, RmAlgebrasErrorDetail *detail);
/* Step codes of ((x0 x1) x2) ... ; *written is the step count (2n - 1); a short out is INVALID_INPUT. */
int32_t rm_algebras_left_bracketing(size_t n, int32_t *out, size_t out_len, size_t *written, RmAlgebrasErrorDetail *detail);
/* Step codes of x0 (x1 (x2 ...)); same buffer rule. */
int32_t rm_algebras_right_bracketing(size_t n, int32_t *out, size_t out_len, size_t *written, RmAlgebrasErrorDetail *detail);
/* Step codes of the balanced bracketing; same buffer rule. */
int32_t rm_algebras_balanced_bracketing(size_t n, int32_t *out, size_t out_len, size_t *written, RmAlgebrasErrorDetail *detail);
/* Number of bracketings of n factors (Catalan number); n = 0 or an overflow of uint64_t is NO_VALUE. */
int32_t rm_algebras_bracketing_count(size_t n, uint64_t *out, RmAlgebrasErrorDetail *detail);
/* Replaces word by the next bracketing; *more is 1, or 0 when word was the last one (word is then unchanged). */
int32_t rm_algebras_next_bracketing(int32_t *word, size_t word_len, int32_t *more, RmAlgebrasErrorDetail *detail);
/* Interval conjugate; out holds 2^sig_len intervals. */
int32_t rm_algebras_conj_interval(const int8_t *sig, size_t sig_len, const RmAlgebrasInterval *a, size_t a_len, RmAlgebrasInterval *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Interval associator (a b) c - a (b c); out holds 2^sig_len intervals. */
int32_t rm_algebras_associator_interval(const int8_t *sig, size_t sig_len, const RmAlgebrasInterval *a, size_t a_len, const RmAlgebrasInterval *b, size_t b_len, const RmAlgebrasInterval *c, size_t c_len, RmAlgebrasInterval *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Evaluates a postfix expression; inputs holds input_count * 2^sig_len intervals; out holds 2^sig_len intervals. NO_VALUE when an inverse has a norm interval that holds 0. */
int32_t rm_algebras_evaluate_interval(const int8_t *sig, size_t sig_len, const int32_t *steps, size_t steps_len, const RmAlgebrasInterval *inputs, size_t inputs_len, size_t input_count, RmAlgebrasInterval *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Bound over every bracketing of the product of factor_count factors; factors holds factor_count * 2^sig_len intervals; out holds 2^sig_len intervals. */
int32_t rm_algebras_product_all_orders_interval(const int8_t *sig, size_t sig_len, const RmAlgebrasInterval *factors, size_t factors_len, size_t factor_count, RmAlgebrasInterval *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Fast quaternion product; a, b and out hold four doubles each. */
int32_t rm_algebras_quaternion_mul(const double *a, size_t a_len, const double *b, size_t b_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Fast octonion product; a, b and out hold eight doubles each. */
int32_t rm_algebras_octonion_mul(const double *a, size_t a_len, const double *b, size_t b_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Fast split-octonion product; a, b and out hold eight doubles each. */
int32_t rm_algebras_split_octonion_mul(const double *a, size_t a_len, const double *b, size_t b_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Rotations: q is (w,x,y,z); covariances are 3x3 (9 doubles, row by row), units of the angle squared. */
int32_t rm_algebras_rotate(const double *q, const double *v, double *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_rotation_to_matrix(const double *q, double *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_from_axis_angle(const double *axis, double angle, double *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_angle_between(const double *a, const double *b, double *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_slerp(const double *a, const double *b, double t, double *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_rotate_u(const double *q, const double *cq, const double *v, const double *cv, double *out, double *cov_out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_compose_u(const double *a, const double *ca, const double *b, const double *cb, double *out, double *cov_out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_inverse_rotation_u(const double *q, const double *cq, double *out, double *cov_out, RmAlgebrasErrorDetail *detail);
/* Conversions: q is (w,x,y,z); matrix is 9 doubles row by row; vector is a rotation vector (length = angle in radians).
   Euler order: 0 xyz, 1 xzy, 2 yxz, 3 yzx, 4 zxy, 5 zyx, 6 xyx, 7 xzx, 8 yxy, 9 yzy, 10 zxz, 11 zyz; other values give INVALID_INPUT.
   to_euler writes gimbal 1 at gimbal lock, else 0. mean_rotation: quaternions has 4*n doubles, weights n doubles, n at most 64. */
int32_t rm_algebras_rotation_from_matrix(const double *matrix, double *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_to_axis_angle(const double *q, double *axis, double *angle, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_from_rotation_vector(const double *vector, double *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_to_rotation_vector(const double *q, double *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_from_euler(const double *angles, int32_t order, double *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_to_euler(const double *q, int32_t order, double *angles, int32_t *gimbal, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_mean_rotation(const double *quaternions, const double *weights, size_t n, double *out, RmAlgebrasErrorDetail *detail);
/* Product with covariance; cov_a, cov_b, cov_out hold dim*dim doubles. */
int32_t rm_algebras_mul_u(const int8_t *sig, size_t sig_len, const double *a, const double *cov_a, const double *b, const double *cov_b, double *out, double *cov_out, RmAlgebrasErrorDetail *detail);
/* Exact associator (a b) c - a (b c); out holds 2^sig_len fractions (unit: product of the three units). */
int32_t rm_algebras_associator_exact(const int8_t *sig, size_t sig_len, const RmAlgebrasRatio *a, size_t a_len, const RmAlgebrasRatio *b, size_t b_len, const RmAlgebrasRatio *c, size_t c_len, RmAlgebrasRatio *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Exact inverse of a; out holds 2^sig_len fractions; a zero norm is NO_VALUE (unit: inverse of the unit of a). */
int32_t rm_algebras_inverse_exact(const int8_t *sig, size_t sig_len, const RmAlgebrasRatio *a, size_t a_len, RmAlgebrasRatio *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Exact right quotient a inverse(b); out holds 2^sig_len fractions; a zero norm of b is NO_VALUE (unit: unit of a over unit of b). */
int32_t rm_algebras_div_right_exact(const int8_t *sig, size_t sig_len, const RmAlgebrasRatio *a, size_t a_len, const RmAlgebrasRatio *b, size_t b_len, RmAlgebrasRatio *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Exact left quotient inverse(b) a; same buffer rule (unit: unit of a over unit of b). */
int32_t rm_algebras_div_left_exact(const int8_t *sig, size_t sig_len, const RmAlgebrasRatio *a, size_t a_len, const RmAlgebrasRatio *b, size_t b_len, RmAlgebrasRatio *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Quartic of a sedenion v (v_len = 16 fractions); written to *out (unit: fourth power of the unit of v). */
int32_t rm_algebras_zero_divisor_quartic(const RmAlgebrasRatio *v, size_t v_len, RmAlgebrasRatio *out, RmAlgebrasErrorDetail *detail);
/* Determinant of the left multiplication matrix of a sedenion v (v_len = 16 fractions); *out (unit: 16th power of the unit of v). */
int32_t rm_algebras_left_determinant(const RmAlgebrasRatio *v, size_t v_len, RmAlgebrasRatio *out, RmAlgebrasErrorDetail *detail);
/* Right quotient a inverse(b) with covariance; a, b, out hold 2^sig_len doubles; cov_a, cov_b, cov_out hold dim*dim doubles (row by row). */
int32_t rm_algebras_div_right_u(const int8_t *sig, size_t sig_len, const double *a, const double *cov_a, const double *b, const double *cov_b, double *out, double *cov_out, RmAlgebrasErrorDetail *detail);
/* Left quotient inverse(b) a with covariance; same buffer rule. */
int32_t rm_algebras_div_left_u(const int8_t *sig, size_t sig_len, const double *a, const double *cov_a, const double *b, const double *cov_b, double *out, double *cov_out, RmAlgebrasErrorDetail *detail);
/* Evaluates a postfix expression (step codes as above) with covariance. inputs holds input_count * dim doubles and covs holds input_count * dim * dim doubles, one input after the other; out holds dim doubles and cov_out dim * dim. */
int32_t rm_algebras_evaluate_u(const int8_t *sig, size_t sig_len, const int32_t *steps, size_t steps_len, const double *inputs, const double *covs, size_t input_count, double *out, double *cov_out, RmAlgebrasErrorDetail *detail);
/* Octonion table product; table 0 doubling, 1 cycling; i, j in 0..7. */
int32_t rm_algebras_octonion_table_product(int32_t table, size_t i, size_t j, int8_t *sign, size_t *index, RmAlgebrasErrorDetail *detail);
/* Large-dimension Cayley-Dickson products, conjugate, norm and multiplication counts (N = 2..4096, gammas in {-1, +1}). */
int32_t rm_algebras_large_work_len(size_t n, size_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_mul_large(const int8_t *gammas, size_t gammas_len, const double *a, size_t a_len, const double *b, size_t b_len, double *out, size_t out_len, double *work, size_t work_len, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_mul_large_f32(const int8_t *gammas, size_t gammas_len, const float *a, size_t a_len, const float *b, size_t b_len, float *out, size_t out_len, float *work, size_t work_len, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_mul_large_fast(const int8_t *gammas, size_t gammas_len, const double *a, size_t a_len, const double *b, size_t b_len, double *out, size_t out_len, double *work, size_t work_len, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_mul_large_fast_f32(const int8_t *gammas, size_t gammas_len, const float *a, size_t a_len, const float *b, size_t b_len, float *out, size_t out_len, float *work, size_t work_len, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_mul_large_direct(const int8_t *gammas, size_t gammas_len, const double *a, size_t a_len, const double *b, size_t b_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_mul_large_direct_f32(const int8_t *gammas, size_t gammas_len, const float *a, size_t a_len, const float *b, size_t b_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_conj_large(const int8_t *gammas, size_t gammas_len, const double *a, size_t a_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_conj_large_f32(const int8_t *gammas, size_t gammas_len, const float *a, size_t a_len, float *out, size_t out_len, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_norm_large(const int8_t *gammas, size_t gammas_len, const double *a, size_t a_len, double *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_norm_large_f32(const int8_t *gammas, size_t gammas_len, const float *a, size_t a_len, float *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_large_fast_multiplication_count(const int8_t *gammas, size_t gammas_len, uint64_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_large_multiplication_count(const int8_t *gammas, size_t gammas_len, uint64_t *out, RmAlgebrasErrorDetail *detail);
#ifdef __cplusplus
}
#endif
#endif

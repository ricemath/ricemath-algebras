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
/* Product with covariance; cov_a, cov_b, cov_out hold dim*dim doubles. */
int32_t rm_algebras_mul_u(const int8_t *sig, size_t sig_len, const double *a, const double *cov_a, const double *b, const double *cov_b, double *out, double *cov_out, RmAlgebrasErrorDetail *detail);
/* Octonion table product; table 0 doubling, 1 cycling; i, j in 0..7. */
int32_t rm_algebras_octonion_table_product(int32_t table, size_t i, size_t j, int8_t *sign, size_t *index, RmAlgebrasErrorDetail *detail);
/* Integral quaternions (Hurwitz, 4 int64_t, doubled coordinates) and octonions (8 int64_t); a flag is int32_t 0 or 1. */
typedef void (*RmAlgebrasElementCallback)(const int64_t *element, void *ctx);
int32_t rm_algebras_is_hurwitz(const int64_t *x, int32_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_is_integral_octonion(size_t order, const int64_t *x, int32_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_hurwitz_mul(const int64_t *a, const int64_t *b, int64_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_hurwitz_norm(const int64_t *a, int64_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_integral_octonion_mul(size_t order, const int64_t *a, const int64_t *b, int64_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_octonion_norm(size_t order, const int64_t *a, int64_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_hurwitz_count(uint64_t n, uint64_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_octonion_count(uint64_t n, uint64_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_hurwitz_for_each(uint64_t n, RmAlgebrasElementCallback callback, void *ctx, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_octonion_for_each(size_t order, uint64_t n, RmAlgebrasElementCallback callback, void *ctx, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_hurwitz_unit(size_t index, int64_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_octonion_unit(size_t order, size_t index, int64_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_hurwitz_nearest(const double *p, int64_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_hurwitz_nearest_exact(const int64_t *num, const int64_t *den, int64_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_octonion_nearest(size_t order, const double *p, int64_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_octonion_nearest_exact(size_t order, const int64_t *num, const int64_t *den, int64_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_hurwitz_div_rem_right(const int64_t *a, const int64_t *b, int64_t *quotient, int64_t *remainder, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_hurwitz_div_rem_left(const int64_t *a, const int64_t *b, int64_t *quotient, int64_t *remainder, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_octonion_div_rem_right(size_t order, const int64_t *a, const int64_t *b, int64_t *quotient, int64_t *remainder, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_octonion_div_rem_left(size_t order, const int64_t *a, const int64_t *b, int64_t *quotient, int64_t *remainder, RmAlgebrasErrorDetail *detail);
/* Zero divisors to dimension 64; side_code 0 is left, 1 is right; work holds at least zero_divisor_work_len entries. */
int32_t rm_algebras_zero_divisor_work_len(size_t levels, size_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_is_zero_divisor_in(const int8_t *sig, size_t sig_len, int32_t side_code, const int64_t *v, size_t v_len, int64_t *work, size_t work_len, int32_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_is_zero_divisor_float_in(const int8_t *sig, size_t sig_len, int32_t side_code, const double *v, size_t v_len, double *work, size_t work_len, int32_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_annihilator_in(const int8_t *sig, size_t sig_len, int32_t side_code, const int64_t *v, size_t v_len, int64_t *work, size_t work_len, int64_t *out, size_t out_len, size_t *out_count, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_annihilator_float_in(const int8_t *sig, size_t sig_len, int32_t side_code, const double *v, size_t v_len, double *work, size_t work_len, double *out, size_t out_len, size_t *out_count, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_two_term_zero_divisor_count(size_t levels, size_t *out_elements, size_t *out_planes, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_two_term_zero_divisor_planes(size_t levels, uint8_t *out, size_t out_len, size_t *out_count, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_annihilator_angles(const double *v, size_t v_len, const double *u, size_t u_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_zero_divisor_from_octonions(const double *a, size_t a_len, const double *b, size_t b_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
/* Octonion symmetries; a matrix is 64 values, row by row; the _i64 functions are exact. */
int32_t rm_algebras_derivation_matrix(const double *a, const double *b, double *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_is_derivation(const double *m, int32_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_is_automorphism(const double *m, int32_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_derivation_basis(double *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_automorphism_from_triple(const double *u, double *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_triality_matrices(const double *u, double *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_triality_identity_holds(const double *u, const double *x, const double *y, int32_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_derivation_matrix_i64(const int64_t *a, const int64_t *b, int64_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_is_derivation_i64(const int64_t *m, int32_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_is_automorphism_i64(const int64_t *m, int32_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_derivation_basis_i64(int64_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_automorphism_from_triple_i64(const int64_t *u, int64_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_triality_matrices_i64(const int64_t *u, int64_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_triality_identity_holds_i64(const int64_t *u, const int64_t *x, const int64_t *y, int32_t *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_derivation_defect(const double *m, double *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_automorphism_defect(const double *m, double *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_automorphism_from_triple_float(const double *u, double tol, double *out, RmAlgebrasErrorDetail *detail);
int32_t rm_algebras_exp_derivation(const double *d, double *out_m, double *out_defect, RmAlgebrasErrorDetail *detail);
#ifdef __cplusplus
}
#endif
#endif

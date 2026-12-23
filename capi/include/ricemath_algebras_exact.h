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
#ifdef __cplusplus
}
#endif
#endif

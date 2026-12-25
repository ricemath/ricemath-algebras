/*
 * Integral quaternions and octonions, zero divisors to dimension 64 and octonion symmetries.
 * Written by hand: tools/gen_capi.py reads only capi/src/lib.rs. These functions are in the
 * library that is built with the default features of capi/Cargo.toml. Return codes and detail:
 * see ricemath_algebras.h. An element goes in and out through caller arrays: int64_t for an
 * integral element (doubled coordinates: the value 1/2 is stored as 1), double for a float one.
 * A matrix is 64 values, row by row. A flag is int32_t 0 or 1.
 */
#ifndef RICEMATH_ALGEBRAS_OCTONION_H
#define RICEMATH_ALGEBRAS_OCTONION_H
#include <stddef.h>
#include <stdint.h>
#include "ricemath_algebras.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Integral quaternions (Hurwitz, 4 int64_t) and octonions (8 int64_t). */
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
/* Octonion symmetries; the _i64 functions are exact. */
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

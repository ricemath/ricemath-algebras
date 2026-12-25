\name{ricemathalgebras}
\alias{ricemathalgebras}
\alias{rm_associator}
\alias{rm_basis_product}
\alias{rm_commutator}
\alias{rm_conj}
\alias{rm_cos}
\alias{rm_cosh}
\alias{rm_cross7}
\alias{rm_div_left}
\alias{rm_div_right}
\alias{rm_dual_acos}
\alias{rm_dual_acosh}
\alias{rm_dual_asin}
\alias{rm_dual_asinh}
\alias{rm_dual_atan}
\alias{rm_dual_atanh}
\alias{rm_dual_cos}
\alias{rm_dual_cosh}
\alias{rm_dual_exp_m1}
\alias{rm_dual_ln_1p}
\alias{rm_dual_powf}
\alias{rm_dual_sin}
\alias{rm_dual_sinh}
\alias{rm_dual_sqrt}
\alias{rm_dual_tan}
\alias{rm_dual_tanh}
\alias{rm_exp}
\alias{rm_from_null_basis}
\alias{rm_inverse}
\alias{rm_is_alternative}
\alias{rm_is_associative}
\alias{rm_is_commutative}
\alias{rm_is_composition}
\alias{rm_is_flexible}
\alias{rm_is_zero_divisor_pair}
\alias{rm_left_mul_matrix}
\alias{rm_ln}
\alias{rm_moufang_left}
\alias{rm_moufang_middle}
\alias{rm_moufang_right}
\alias{rm_mul}
\alias{rm_norm}
\alias{rm_powf}
\alias{rm_right_mul_matrix}
\alias{rm_sin}
\alias{rm_sinh}
\alias{rm_split_cos}
\alias{rm_split_from_polar}
\alias{rm_split_polar}
\alias{rm_split_quaternion_from_matrix}
\alias{rm_split_quaternion_kind}
\alias{rm_split_quaternion_to_matrix}
\alias{rm_split_sin}
\alias{rm_split_sqrt}
\alias{rm_to_null_basis}
\alias{rm_two_term_zero_divisors}
\alias{rm_version}
\alias{rm_is_hurwitz}
\alias{rm_hurwitz_mul}
\alias{rm_hurwitz_norm}
\alias{rm_hurwitz_count}
\alias{rm_hurwitz_for_each}
\alias{rm_hurwitz_unit}
\alias{rm_hurwitz_nearest}
\alias{rm_hurwitz_nearest_exact}
\alias{rm_hurwitz_div_rem_right}
\alias{rm_hurwitz_div_rem_left}
\alias{rm_is_integral_octonion}
\alias{rm_integral_octonion_mul}
\alias{rm_octonion_norm}
\alias{rm_octonion_count}
\alias{rm_octonion_for_each}
\alias{rm_octonion_unit}
\alias{rm_octonion_nearest}
\alias{rm_octonion_nearest_exact}
\alias{rm_octonion_div_rem_right}
\alias{rm_octonion_div_rem_left}
\alias{rm_zero_divisor_work_len}
\alias{rm_is_zero_divisor_in}
\alias{rm_is_zero_divisor_float_in}
\alias{rm_annihilator_in}
\alias{rm_annihilator_float_in}
\alias{rm_two_term_zero_divisor_count}
\alias{rm_two_term_zero_divisor_planes}
\alias{rm_annihilator_angles}
\alias{rm_zero_divisor_from_octonions}
\alias{rm_derivation_matrix}
\alias{rm_is_derivation}
\alias{rm_is_automorphism}
\alias{rm_derivation_basis}
\alias{rm_automorphism_from_triple}
\alias{rm_triality_matrices}
\alias{rm_triality_identity_holds}
\alias{rm_derivation_matrix_i64}
\alias{rm_is_derivation_i64}
\alias{rm_is_automorphism_i64}
\alias{rm_derivation_basis_i64}
\alias{rm_automorphism_from_triple_i64}
\alias{rm_triality_matrices_i64}
\alias{rm_triality_identity_holds_i64}
\alias{rm_derivation_defect}
\alias{rm_automorphism_defect}
\alias{rm_automorphism_from_triple_float}
\alias{rm_exp_derivation}
\title{Cayley-Dickson and related algebras}
\description{
  Functions of the C library of ricemath-algebras. An element is a numeric vector of
  coefficients. A signature \code{sig} is a vector of whole numbers, each -1, 0 or 1.
  A call with an input that the library rejects stops with an error whose text names
  \code{invalid_input} or \code{no_value}.
}
\usage{
rm_is_hurwitz(x)
rm_hurwitz_mul(a, b)
rm_hurwitz_norm(a)
rm_hurwitz_count(n)
rm_hurwitz_for_each(n)
rm_hurwitz_unit(index)
rm_hurwitz_nearest(p)
rm_hurwitz_nearest_exact(num, den)
rm_hurwitz_div_rem_right(a, b)
rm_hurwitz_div_rem_left(a, b)
rm_is_integral_octonion(order, x)
rm_integral_octonion_mul(order, a, b)
rm_octonion_norm(order, a)
rm_octonion_count(n)
rm_octonion_for_each(order, n)
rm_octonion_unit(order, index)
rm_octonion_nearest(order, p)
rm_octonion_nearest_exact(order, num, den)
rm_octonion_div_rem_right(order, a, b)
rm_octonion_div_rem_left(order, a, b)
rm_zero_divisor_work_len(levels)
rm_is_zero_divisor_in(sig, side, v)
rm_is_zero_divisor_float_in(sig, side, v)
rm_annihilator_in(sig, side, v)
rm_annihilator_float_in(sig, side, v)
rm_two_term_zero_divisor_count(levels)
rm_two_term_zero_divisor_planes(levels)
rm_annihilator_angles(v, u)
rm_zero_divisor_from_octonions(a, b)
rm_derivation_matrix(a, b)
rm_is_derivation(m)
rm_is_automorphism(m)
rm_derivation_basis()
rm_automorphism_from_triple(u)
rm_triality_matrices(u)
rm_triality_identity_holds(u, x, y)
rm_derivation_matrix_i64(a, b)
rm_is_derivation_i64(m)
rm_is_automorphism_i64(m)
rm_derivation_basis_i64()
rm_automorphism_from_triple_i64(u)
rm_triality_matrices_i64(u)
rm_triality_identity_holds_i64(u, x, y)
rm_derivation_defect(m)
rm_automorphism_defect(m)
rm_automorphism_from_triple_float(u, tol)
rm_exp_derivation(d)
rm_associator(sig, a, b, c)
rm_basis_product(sig, i, j)
rm_commutator(sig, a, b)
rm_conj(sig, a)
rm_cos(sig, a)
rm_cosh(sig, a)
rm_cross7(u, v)
rm_div_left(sig, a, b)
rm_div_right(sig, a, b)
rm_dual_acos(x)
rm_dual_acosh(x)
rm_dual_asin(x)
rm_dual_asinh(x)
rm_dual_atan(x)
rm_dual_atanh(x)
rm_dual_cos(x)
rm_dual_cosh(x)
rm_dual_exp_m1(x)
rm_dual_ln_1p(x)
rm_dual_powf(x, p)
rm_dual_sin(x)
rm_dual_sinh(x)
rm_dual_sqrt(x)
rm_dual_tan(x)
rm_dual_tanh(x)
rm_exp(sig, a)
rm_from_null_basis(z)
rm_inverse(sig, a)
rm_is_alternative(sig)
rm_is_associative(sig)
rm_is_commutative(sig)
rm_is_composition(sig)
rm_is_flexible(sig)
rm_is_zero_divisor_pair(sig, a, b)
rm_left_mul_matrix(sig, a)
rm_ln(sig, a)
rm_moufang_left(sig, a, b, c)
rm_moufang_middle(sig, a, b, c)
rm_moufang_right(sig, a, b, c)
rm_mul(sig, a, b)
rm_norm(sig, a)
rm_powf(sig, a, p)
rm_right_mul_matrix(sig, a)
rm_sin(sig, a)
rm_sinh(sig, a)
rm_split_cos(z)
rm_split_from_polar(rho, phi)
rm_split_polar(z)
rm_split_quaternion_from_matrix(z)
rm_split_quaternion_kind(z)
rm_split_quaternion_to_matrix(z)
rm_split_sin(z)
rm_split_sqrt(z)
rm_to_null_basis(z)
rm_two_term_zero_divisors(sig)
rm_version()
}
\arguments{
  \item{sig}{whole numbers, each -1, 0 or 1.}
  \item{a, b, c, u, v, x, z, p, i, j, rho, phi}{numeric inputs; see the page of the library.}
}
\value{
  A numeric vector, a matrix, a logical value or a whole number.
}
\examples{
rm_mul(c(-1, -1), c(1, 3, -4, -3), c(7, -4, -1, 3))
}

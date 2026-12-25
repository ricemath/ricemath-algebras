# Copyright (c) 2026 Kevin J. Rice
# Integral quaternions and octonions, zero divisors to dimension 64 and octonion symmetries.
# Every function calls the C library; the C library checks the values.
# An integral element holds DOUBLED coordinates (the value 1/2 is the number 1), as whole numbers
# of at most 2^53: 4 numbers for a Hurwitz quaternion, 8 for an integral octonion. `order` is the
# order of the integral octonions (a whole number). A flag is TRUE or FALSE. A matrix of 8 by 8 is
# given as 64 numbers row by row, or as an 8 by 8 matrix, and is answered as an 8 by 8 matrix.
# Angles are in radians; every other value has no unit.

.oct <- function(group, name, ...) .Call(rm_r_oct, as.integer(group), name, list(...))

.ints <- function(x) {
  if (!is.numeric(x)) {
    stop("ricemathalgebras: invalid_input: an argument must be a numeric vector")
  }
  as.double(x)
}

.mat <- function(x) {
  if (is.matrix(x)) {
    x <- as.vector(t(x))
  }
  .num(x)
}

.as8 <- function(v) matrix(v, nrow = 8L, ncol = 8L, byrow = TRUE)

.rows <- function(v, dim) matrix(v, ncol = dim, byrow = TRUE)
rm_is_hurwitz <- function(x) .oct(0L, "is_hurwitz", .ints(x)) == 1
rm_hurwitz_mul <- function(a, b) .oct(0L, "hurwitz_mul", .ints(a), .ints(b))
rm_hurwitz_norm <- function(a) .oct(0L, "hurwitz_norm", .ints(a))
rm_hurwitz_count <- function(n) .oct(0L, "hurwitz_count", .ints(n))
rm_hurwitz_for_each <- function(n) .rows(.oct(0L, "hurwitz_for_each", .ints(n)), 4)
rm_hurwitz_unit <- function(index) .oct(0L, "hurwitz_unit", .ints(index))
rm_hurwitz_nearest <- function(p) .oct(0L, "hurwitz_nearest", .ints(p))
rm_hurwitz_nearest_exact <- function(num, den) .oct(0L, "hurwitz_nearest_exact", .ints(num), .ints(den))
rm_hurwitz_div_rem_right <- function(a, b) setNames(.oct(0L, "hurwitz_div_rem_right", .ints(a), .ints(b)), c("quotient", "remainder"))
rm_hurwitz_div_rem_left <- function(a, b) setNames(.oct(0L, "hurwitz_div_rem_left", .ints(a), .ints(b)), c("quotient", "remainder"))
rm_is_integral_octonion <- function(order, x) .oct(0L, "is_integral_octonion", .ints(order), .ints(x)) == 1
rm_integral_octonion_mul <- function(order, a, b) .oct(0L, "integral_octonion_mul", .ints(order), .ints(a), .ints(b))
rm_octonion_norm <- function(order, a) .oct(0L, "octonion_norm", .ints(order), .ints(a))
rm_octonion_count <- function(n) .oct(0L, "octonion_count", .ints(n))
rm_octonion_for_each <- function(order, n) .rows(.oct(0L, "octonion_for_each", .ints(order), .ints(n)), 8)
rm_octonion_unit <- function(order, index) .oct(0L, "octonion_unit", .ints(order), .ints(index))
rm_octonion_nearest <- function(order, p) .oct(0L, "octonion_nearest", .ints(order), .ints(p))
rm_octonion_nearest_exact <- function(order, num, den) .oct(0L, "octonion_nearest_exact", .ints(order), .ints(num), .ints(den))
rm_octonion_div_rem_right <- function(order, a, b) setNames(.oct(0L, "octonion_div_rem_right", .ints(order), .ints(a), .ints(b)), c("quotient", "remainder"))
rm_octonion_div_rem_left <- function(order, a, b) setNames(.oct(0L, "octonion_div_rem_left", .ints(order), .ints(a), .ints(b)), c("quotient", "remainder"))

.side <- function(side) {
  if (identical(side, "left")) return(0L)
  if (identical(side, "right")) return(1L)
  stop("ricemathalgebras: invalid_input: side must be \"left\" or \"right\"")
}

rm_zero_divisor_work_len <- function(levels) .oct(1L, "zero_divisor_work_len", .ints(levels))
rm_is_zero_divisor_in <- function(sig, side, v) .oct(1L, "is_zero_divisor_in", .sig(sig), .side(side), .ints(v)) == 1
# The answer is TRUE, FALSE or NA (the float test cannot decide).
rm_is_zero_divisor_float_in <- function(sig, side, v) {
  r <- .oct(1L, "is_zero_divisor_float_in", .sig(sig), .side(side), .num(v))
  if (r == 2) NA else r == 1
}
# The rows of the answer are the basis vectors of the annihilator.
rm_annihilator_in <- function(sig, side, v) .rows(.oct(1L, "annihilator_in", .sig(sig), .side(side), .ints(v)), length(v))
rm_annihilator_float_in <- function(sig, side, v) .rows(.oct(1L, "annihilator_float_in", .sig(sig), .side(side), .num(v)), length(v))
# The answer is c(elements, planes).
rm_two_term_zero_divisor_count <- function(levels) .oct(1L, "two_term_zero_divisor_count", .ints(levels))
rm_two_term_zero_divisor_planes <- function(levels) .rows(.oct(1L, "two_term_zero_divisor_planes", .ints(levels)), 2L)
# The four angles (radians) of the annihilators of two zero divisors of dimension 16.
rm_annihilator_angles <- function(v, u) .oct(1L, "annihilator_angles", .num(v), .num(u))
rm_zero_divisor_from_octonions <- function(a, b) .oct(1L, "zero_divisor_from_octonions", .num(a), .num(b))

rm_derivation_matrix <- function(a, b) .as8(.oct(2L, "derivation_matrix", .num(a), .num(b)))
rm_is_derivation <- function(m) .oct(2L, "is_derivation", .mat(m)) == 1
rm_is_automorphism <- function(m) .oct(2L, "is_automorphism", .mat(m)) == 1
# The 14 derivation matrices, as a list of 8 by 8 matrices.
rm_derivation_basis <- function() lapply(split(.oct(2L, "derivation_basis"), rep(1:14, each = 64L)), .as8)
rm_automorphism_from_triple <- function(u) .as8(.oct(2L, "automorphism_from_triple", .num(u)))
# The three triality matrices, as a list of 8 by 8 matrices.
rm_triality_matrices <- function(u) lapply(split(.oct(2L, "triality_matrices", .num(u)), rep(1:3, each = 64L)), .as8)
rm_triality_identity_holds <- function(u, x, y) .oct(2L, "triality_identity_holds", .num(u), .num(x), .num(y)) == 1
rm_derivation_matrix_i64 <- function(a, b) .as8(.oct(2L, "derivation_matrix_i64", .ints(a), .ints(b)))
rm_is_derivation_i64 <- function(m) .oct(2L, "is_derivation_i64", .ints(.mat(m))) == 1
rm_is_automorphism_i64 <- function(m) .oct(2L, "is_automorphism_i64", .ints(.mat(m))) == 1
rm_derivation_basis_i64 <- function() lapply(split(.oct(2L, "derivation_basis_i64"), rep(1:14, each = 64L)), .as8)
rm_automorphism_from_triple_i64 <- function(u) .as8(.oct(2L, "automorphism_from_triple_i64", .ints(u)))
rm_triality_matrices_i64 <- function(u) lapply(split(.oct(2L, "triality_matrices_i64", .ints(u)), rep(1:3, each = 64L)), .as8)
rm_triality_identity_holds_i64 <- function(u, x, y) .oct(2L, "triality_identity_holds_i64", .ints(u), .ints(x), .ints(y)) == 1
rm_derivation_defect <- function(m) .oct(2L, "derivation_defect", .mat(m))
rm_automorphism_defect <- function(m) .oct(2L, "automorphism_defect", .mat(m))
rm_automorphism_from_triple_float <- function(u, tol) .as8(.oct(2L, "automorphism_from_triple_float", .num(u), .num(tol)))
# The answer is list(matrix, defect).
rm_exp_derivation <- function(d) {
  r <- .oct(2L, "exp_derivation", .mat(d))
  setNames(list(.as8(r[[1]]), r[[2]]), c("matrix", "defect"))
}

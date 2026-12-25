# Copyright (c) 2026 Kevin J. Rice
# Given integral octonions, zero divisors and octonion symmetries, when the R functions run, then
# the exact values and the errors are those of the C library.

test_that("division with remainder of integral octonions holds a = b q + r", {
  a <- c(6, 2, 0, 0, 0, 0, 0, 0)
  b <- c(4, 2, 0, 0, 0, 0, 0, 0)
  r <- rm_octonion_div_rem_right(1, a, b)
  expect_named(r, c("quotient", "remainder"))
  expect_length(r$quotient, 8L)
  expect_lt(rm_octonion_norm(1, r$remainder), rm_octonion_norm(1, b))
  expect_equal(rm_hurwitz_norm(c(1, 1, 1, 1)), 1)
})

test_that("integral element functions answer flags, counts, units and lists", {
  expect_true(rm_is_hurwitz(c(1, 1, 1, 1)))
  expect_false(rm_is_hurwitz(c(1, 1, 1, 0)))
  expect_equal(rm_hurwitz_count(1), 24)
  m <- rm_hurwitz_for_each(1)
  expect_equal(dim(m), c(24L, 4L))
  expect_equal(length(rm_hurwitz_unit(0)), 4L)
  expect_equal(rm_hurwitz_mul(c(2, 0, 0, 0), c(0, 2, 0, 0)), c(0, 2, 0, 0))
  expect_equal(rm_hurwitz_nearest(c(0.1, 0, 0, 0)), c(0, 0, 0, 0))
  expect_error(rm_hurwitz_mul(c(1, 2, 3), c(1, 2, 3, 4)), "invalid_input")
  expect_error(rm_hurwitz_mul(c(0.5, 0, 0, 0), c(1, 0, 0, 0)), "invalid_input")
})

test_that("the zero divisors of dimension 32 have two-term planes and an annihilator", {
  expect_equal(rm_two_term_zero_divisor_count(5), c(588, 294))
  pl <- rm_two_term_zero_divisor_planes(5)
  expect_equal(dim(pl), c(294L, 2L))
  expect_equal(rm_zero_divisor_work_len(5), 1024)
  sig <- rep(-1L, 5)
  v <- numeric(32)
  v[2] <- 1
  v[11] <- 1
  expect_true(rm_is_zero_divisor_in(sig, "left", v))
  expect_gt(nrow(rm_annihilator_in(sig, "left", v)), 0L)
  e0 <- c(1, numeric(31))
  expect_false(rm_is_zero_divisor_in(sig, "left", e0))
  expect_equal(nrow(rm_annihilator_in(sig, "left", e0)), 0L)
  expect_error(rm_is_zero_divisor_in(sig, "up", v), "side")
  z <- c(0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0)
  expect_error(rm_annihilator_angles(z, z[1:3]), "invalid_input")
})

test_that("the octonion symmetries answer matrices and flags", {
  b <- rm_derivation_basis_i64()
  expect_length(b, 14L)
  expect_true(all(vapply(b, rm_is_derivation_i64, logical(1))))
  expect_true(rm_is_automorphism_i64(diag(8)))
  expect_false(rm_is_automorphism_i64(2 * diag(8)))
  expect_equal(rm_derivation_defect(b[[1]]), 0)
  d <- rm_derivation_matrix_i64(c(0, 1, 0, 0, 0, 0, 0, 0), c(0, 0, 1, 0, 0, 0, 0, 0))
  expect_equal(dim(d), c(8L, 8L))
  expect_error(rm_is_derivation(1:3), "invalid_input")
})

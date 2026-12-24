# Copyright (c) 2026 Kevin J. Rice
# Given input that the C library rejects, when a function is called, then the caller gets an R
# error and the process goes on.

test_that("the quick start example of the page gives the stated result", {
  expect_equal(rm_mul(c(-1, -1), c(1, 3, -4, -3), c(7, -4, -1, 3)), c(24, 2, -26, -37))
})

test_that("the version is a text with three numbers", {
  expect_match(rm_version(), "^[0-9]+\\.[0-9]+\\.[0-9]+")
})

test_that("a result that does not exist is an error that names no_value", {
  expect_error(rm_inverse(c(-1, -1), c(0, 0, 0, 0)), "ricemathalgebras: inverse: no_value")
})

test_that("a wrong input is an error that names invalid_input and the process goes on", {
  expect_error(rm_mul(c(-1, -1), c(1, 2), c(1, 2, 3, 4)), "invalid_input")
  expect_error(rm_conj(c(-1, -1), c(NaN, 0, 0, 0)), "invalid_input")
  expect_error(rm_conj(c(-1, 5), c(1, 0, 0, 0)), "invalid_input")
  expect_error(rm_conj(c(-1, 0.5), c(1, 0, 0, 0)), "invalid_input")
  expect_error(rm_basis_product(c(-1), 5, 0), "invalid_input")
  expect_error(rm_basis_product(c(-1), -1, 0), "invalid_input")
  expect_error(rm_split_polar(c(1, 2, 3)), "invalid_input")
  expect_error(rm_cross7(1:3, 1:7), "invalid_input")
  expect_error(rm_dual_sin(1), "invalid_input")
  expect_error(rm_mul(c(-1, -1), "a", c(1, 2, 3, 4)), "invalid_input")
  expect_error(rm_split_quaternion_kind(c(1, 2)), "invalid_input")
  r <- tryCatch(rm_inverse(c(-1, -1), c(0, 0, 0, 0)), error = function(e) "caught")
  expect_identical(r, "caught")
  expect_equal(rm_conj(c(-1, -1), c(1, 2, 3, 4)), c(1, -2, -3, -4))
})

test_that("the property tests and the matrix functions give R values", {
  expect_true(rm_is_associative(c(-1, -1)))
  expect_false(rm_is_commutative(c(-1, -1)))
  m <- rm_left_mul_matrix(c(-1, -1), c(1, 2, 3, 4))
  expect_equal(dim(m), c(4L, 4L))
  expect_equal(ncol(rm_two_term_zero_divisors(c(-1, -1, -1, -1))), 6L)
})

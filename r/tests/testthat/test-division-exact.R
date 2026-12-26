# Copyright (c) 2026 Kevin J. Rice
# Given the exact division, determinant and uncertain quotient functions, when they run on the
# rows of coefficients.tsv and sedenion.tsv (the data of the Python tests) and on bad input, then
# the results are equal and bad input raises the usual R errors.

dir_de <- function() {
  d <- Sys.getenv("RICEMATH_ALGEBRAS_FIXTURES", "")
  if (!nzchar(d)) {
    skip("RICEMATH_ALGEBRAS_FIXTURES is not set")
  }
  d
}

rows_de <- function(name) {
  lines <- readLines(file.path(dir_de(), name), encoding = "UTF-8")
  lines <- lines[!startsWith(lines, "#") & nzchar(lines)]
  strsplit(lines[-1], "\t", fixed = TRUE)
}

vec_de <- function(s) {
  vapply(strsplit(strsplit(s, ";", fixed = TRUE)[[1]], ",", fixed = TRUE), function(p) p[1], "")
}

same_de <- function(got, want) {
  frac <- function(x) vapply(strsplit(x, "/", fixed = TRUE), function(p) {
    as.numeric(p[1]) / (if (length(p) > 1L) as.numeric(p[2]) else 1)
  }, 0)
  expect_equal(frac(got), frac(want))
}

test_that("the coefficient rows replay for the exact inverse and quotients", {
  fns <- list(
    inverse_exact = function(sig, a, b) rm_inverse_exact(sig, b),
    div_right_exact = rm_div_right_exact,
    div_left_exact = rm_div_left_exact
  )
  count <- 0L
  for (r in rows_de("coefficients.tsv")) {
    if (r[2] != "0" || !(r[1] %in% names(fns))) next
    sig <- if (r[3] == "-") integer(0) else as.integer(strsplit(r[3], ",", fixed = TRUE)[[1]])
    a <- vec_de(r[4])
    b <- vec_de(r[5])
    if (r[6] == "NoValue") {
      expect_error(fns[[r[1]]](sig, a, b), "no_value")
    } else {
      same_de(fns[[r[1]]](sig, a, b), vec_de(r[6]))
    }
    count <- count + 1L
  }
  expect_gt(count, 20L)
})

test_that("the sedenion rows replay for the quartic and the determinant", {
  count <- 0L
  for (r in rows_de("sedenion.tsv")) {
    if (!(r[1] %in% c("zero_divisor_quartic", "left_determinant"))) next
    v <- paste0(strsplit(r[4], ";", fixed = TRUE)[[1]], "/1")
    got <- if (r[1] == "zero_divisor_quartic") rm_zero_divisor_quartic(v) else rm_left_determinant(v)
    same_de(got, paste0(r[6], "/1"))
    count <- count + 1L
  }
  expect_gt(count, 10L)
})

test_that("the associator is zero in a commutative algebra and bad input raises", {
  expect_equal(rm_associator_exact(-1L, c("1/1", "2/1"), c("3/1", "4/1"), c("5/1", "6/1")),
               c("0/1", "0/1"))
  expect_error(rm_left_determinant(c("1/1", "2/1", "3/1")), "invalid_input")
  expect_error(rm_zero_divisor_quartic("1/1"), "invalid_input")
  expect_error(rm_inverse_exact(-1L, c("0/1", "0/1")), "no_value")
})

test_that("uncertain quotients and expressions give the known covariance", {
  sig <- c(-1L, -1L)
  a <- c(1, 2, 3, 4)
  b <- c(0.5, -1, 2, 0.25)
  zero <- matrix(0, 4, 4)
  for (f in list(rm_div_right_u, rm_div_left_u)) {
    r <- f(sig, a, b, list(zero, zero))
    expect_true(all(r$covariance == 0))
  }
  expect_equal(rm_div_right_u(sig, a, b, list(zero, zero))$value, rm_div_right(sig, a, b))
  r <- rm_evaluate_u(integer(0), c(0L, 0L, -1L), list(2), list(matrix(0.25, 1, 1)))
  expect_equal(r$value, 4)
  expect_equal(r$covariance[1, 1], 4)
  expect_error(rm_evaluate_u(integer(0), -1L, list(2), list(matrix(0, 1, 1))), "invalid_input")
  expect_error(rm_div_right_u(sig, a, 1, list(zero, zero)), "invalid_input")
})

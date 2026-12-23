# Copyright (c) 2026 Kevin J. Rice
# Given exact fractions, big fractions, intervals, fast products, rotations and octonion tables,
# when they are called through the R package, then the results are the known values.

test_that("an exact inverse is exact", {
  expect_equal(rm_ratio_inverse("-3/8"), "-8/3")
  expect_equal(rm_ratio_new("2/-4"), "-1/2")
  expect_error(rm_ratio_inverse("0/1"), "no_value")
  expect_error(rm_ratio_new("1/0"), "invalid_input")
  expect_error(rm_ratio_new("x"), "invalid_input")
})

test_that("the exact product, conjugate and norm of quaternions are exact", {
  sig <- c(-1L, -1L)
  i <- c("0/1", "1/1", "0/1", "0/1")
  j <- c("0/1", "0/1", "1/1", "0/1")
  expect_equal(rm_exact_mul(sig, i, j), c("0/1", "0/1", "0/1", "1/1"))
  expect_equal(rm_exact_conj(sig, i), c("0/1", "-1/1", "0/1", "0/1"))
  expect_equal(rm_exact_norm(sig, c("1/2", "1/2", "1/2", "1/2")), "1/1")
  expect_error(rm_exact_mul(sig, i, "1/1"), "invalid_input")
})

test_that("big fractions are text and keep every digit", {
  expect_equal(rm_big_ratio_normalize("6/4"), "3/2")
  big <- paste0("1", strrep("0", 60))
  expect_equal(rm_big_ratio_normalize(paste0(big, "/", big)), "1/1")
  expect_equal(rm_big_ratio_quotient("1/3", "2/3"), "1/2")
  expect_error(rm_big_ratio_quotient("1", "0"), "no_value")
})

test_that("the interval product holds every product of the elements", {
  a <- matrix(c(1, 2), ncol = 2)
  b <- matrix(c(-3, 4), ncol = 2)
  r <- rm_interval_mul(NULL, a, b)
  expect_true(r[1, 1] <= -6 && r[1, 2] >= 8)
  inv <- rm_interval_inverse(NULL, matrix(c(2, 4), ncol = 2))
  expect_true(inv[1, 1] <= 0.25 && inv[1, 2] >= 0.5)
  expect_error(rm_interval_inverse(NULL, matrix(c(-1, 1), ncol = 2)), "no_value")
  n <- rm_interval_norm(c(-1L, -1L), matrix(rep(c(1, 1), 4), ncol = 2, byrow = TRUE))
  expect_true(n[1, 1] <= 4 && n[1, 2] >= 4)
})

test_that("the fast products agree with the general product", {
  q <- c(1, 2, 3, 4)
  p <- c(-2, 0.5, 1, 3)
  expect_equal(rm_quaternion_mul(q, p), rm_mul(c(-1L, -1L), q, p))
  o <- c(1, 2, 3, 4, 5, 6, 7, 8)
  r <- c(8, -7, 6, -5, 4, -3, 2, -1)
  expect_equal(rm_octonion_mul(o, r), rm_mul(c(-1L, -1L, -1L), o, r))
  expect_equal(rm_split_octonion_mul(o, r), rm_mul(c(-1L, -1L, 1L), o, r))
  expect_error(rm_quaternion_mul(1, 2), "invalid_input")
})

test_that("the octonion tables answer the basis products", {
  for (t in 0:1) {
    expect_equal(rm_octonion_table_product(t, 1, 1), c(-1, 0))
    expect_equal(rm_octonion_table_product(t, 0, 5), c(1, 5))
  }
  expect_error(rm_octonion_table_product(0, 8, 0), "invalid_input")
})

test_that("a rotation with uncertainty keeps the value and gives a covariance", {
  q <- rm_from_axis_angle(c(0, 0, 1), pi / 2)
  expect_equal(rm_rotate(q, c(1, 0, 0)), c(0, 1, 0), tolerance = 1e-12)
  expect_equal(rm_rotation_to_matrix(q)[2, 1], 1, tolerance = 1e-12)
  zero <- matrix(0, 3, 3)
  r <- rm_rotate(q, c(1, 0, 0), std_dev = list(zero, zero))
  expect_equal(r$value, c(0, 1, 0), tolerance = 1e-12)
  expect_length(r$covariance, 9)
  expect_true(all(abs(r$covariance) < 1e-15))
  s <- 0.01 * diag(3)
  u <- rm_rotate(q, c(1, 0, 0), std_dev = list(s, zero))
  expect_true(any(u$covariance > 0))
  id <- c(1, 0, 0, 0)
  expect_equal(rm_compose(id, id, std_dev = list(zero, zero))$value, id)
  expect_equal(rm_inverse_rotation(id), id)
  expect_equal(rm_angle_between(id, rm_from_axis_angle(c(0, 0, 1), pi)), pi, tolerance = 1e-12)
  expect_equal(rm_angle_between(id, rm_slerp(id, rm_from_axis_angle(c(0, 0, 1), pi), 0.5)),
               pi / 2, tolerance = 1e-12)
  expect_error(rm_rotate(q, c(1, 0, 0), std_dev = list(zero)), "invalid_input")
})

test_that("a product with std_dev equals the plain product", {
  i <- c(0, 1, 0, 0)
  j <- c(0, 0, 1, 0)
  z <- matrix(0, 4, 4)
  out <- rm_mul_std_dev(c(-1L, -1L), i, j, std_dev = list(z, z))
  expect_equal(out$value, c(0, 0, 0, 1))
  expect_length(out$covariance, 16)
})

test_that("the zero divisors of the sedenions are found and checked", {
  zd <- rm_two_term_zero_divisors(rep(-1L, 4))
  expect_gt(nrow(zd), 0)
})

test_that("every new public function of the C library has an R function", {
  header <- readLines(file.path(Sys.getenv("RICEMATH_ALGEBRAS_FIXTURES", "."), "..", "..",
                                "capi", "include", "ricemath_algebras_exact.h"))
  if (length(header) < 5) {
    skip("the header is not found")
  }
  names_c <- sub("^int32_t rm_algebras_([a-z0-9_]+)\\(.*$", "\\1", grep("^int32_t rm_algebras_", header, value = TRUE))
  # The exact product of fractions in the C header is named exact_*; the _u functions take std_dev.
  renamed <- c(mul_u = "mul_std_dev", rotate_u = "rotate", compose_u = "compose",
               inverse_rotation_u = "inverse_rotation")
  for (n in names_c) {
    r <- if (n %in% names(renamed)) renamed[[n]] else n
    expect_true(exists(paste0("rm_", r), envir = asNamespace("ricemathalgebras")), info = n)
  }
})

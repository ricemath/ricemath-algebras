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
  # These nine C exports are offered by the C library, C#, Java and Python only. The R package
  # has no wrapper for them (r/README.md, section "Functions the R package does not offer").
  # The list is exact: any other new export without an R function still fails this test.
  c_only <- c("associator_exact", "inverse_exact", "div_right_exact", "div_left_exact",
              "zero_divisor_quartic", "left_determinant", "div_right_u", "div_left_u", "evaluate_u")
  for (n in setdiff(names_c, c_only)) {
    # R numbers are double; the f32 forms of the large functions share the double R function.
    n <- sub("_f32$", "", n)
    r <- if (n %in% names(renamed)) renamed[[n]] else n
    expect_true(exists(paste0("rm_", r), envir = asNamespace("ricemathalgebras")), info = n)
  }
})

# Given the rotation conversions, when they run on the fixture rows and on bad input, then they match
# the reference data and raise the usual R errors.
test_that("conversions match rotation.tsv and reject invalid input", {
  dir <- Sys.getenv("RICEMATH_ALGEBRAS_FIXTURES", "")
  skip_if(dir == "", "no fixture directory")
  rows <- readLines(file.path(dir, "rotation.tsv"))
  rows <- strsplit(rows[!startsWith(rows, "#")], "\t")
  nums <- function(x) as.numeric(strsplit(x, ";")[[1]])
  same <- function(got, want, k) {
    if (got[1] * want[1] < 0) got <- -got
    expect_true(all(abs(got - want) <= k * .Machine$double.eps * pmax(abs(want), 1)))
  }
  count <- 0
  for (r in rows) {
    if (r[1] == "from_rotation_vector") {
      same(rm_from_rotation_vector(nums(r[2])), nums(r[3]), as.numeric(r[6]))
      count <- count + 1
    } else if (startsWith(r[1], "from_euler_")) {
      same(rm_from_euler(nums(r[2]), substring(r[1], 12)), nums(r[3]), as.numeric(r[6]))
      count <- count + 1
    } else if (r[1] == "mean_rotation") {
      parts <- strsplit(r[2], "|", fixed = TRUE)[[1]]
      qs <- rbind(nums(parts[1]), nums(parts[2]))
      same(rm_mean_rotation(qs, nums(parts[3])), nums(r[3]), as.numeric(r[6]))
      count <- count + 1
    }
  }
  expect_equal(count, 29)
  q <- c(0.5, 0.5, -0.5, 0.5)
  same(rm_rotation_from_matrix(rm_rotation_to_matrix(q)), q, 16)
  aa <- rm_to_axis_angle(q)
  same(rm_from_axis_angle(aa$axis, aa$angle), q, 16)
  same(rm_from_rotation_vector(rm_to_rotation_vector(q)), q, 16)
  e <- rm_to_euler(q, "zyx")
  expect_type(e$gimbal_lock, "logical")
  expect_error(rm_from_euler(c(0.1, 0.2, 0.3), "abc"), "invalid_input")
  expect_error(rm_rotation_from_matrix(matrix(1, 3, 3)), "invalid_input")
  expect_error(rm_mean_rotation(rbind(c(0, 0, 0, 0)), 1), "invalid_input")
})

test_that("bracketings and interval bounds agree with known values", {
  expect_equal(vapply(1:8, rm_bracketing_count, 0), c(1, 1, 2, 5, 14, 42, 132, 429))
  expect_equal(rm_bracketing_length(4), 7)
  expect_equal(rm_left_bracketing(3), c(0L, 1L, -1L, 2L, -1L))
  expect_equal(rm_right_bracketing(3), c(0L, 1L, 2L, -1L, -1L))
  word <- rm_right_bracketing(4)
  walked <- 1
  while (!is.null(word <- rm_next_bracketing(word))) walked <- walked + 1
  expect_equal(walked, 5)
  expect_equal(rm_check_expression(rm_balanced_bracketing(4), 4), 3)
  a <- matrix(c(1, 1, 2, 2), ncol = 2, byrow = TRUE)
  b <- matrix(c(3, 3, -4, -4), ncol = 2, byrow = TRUE)
  cj <- rm_conj_interval(-1L, a)
  expect_true(cj[2, 1] <= -2 && cj[2, 2] >= -2)
  ev <- rm_evaluate_interval(-1L, c(0L, 1L, -1L), list(a, b))
  expect_true(ev[1, 1] <= 11 && ev[1, 2] >= 11 && ev[2, 1] <= 2 && ev[2, 2] >= 2)
  all <- rm_product_all_orders_interval(-1L, list(a, b))
  expect_true(all[1, 1] <= 11 && all[1, 2] >= 11)
  as <- rm_associator_interval(-1L, a, b, a)
  expect_true(all(as[, 1] <= 0 & as[, 2] >= 0))
  expect_error(rm_bracketing_count(0), "no_value")
  expect_error(rm_left_bracketing(0), "invalid_input")
  expect_error(rm_check_expression(c(0L, 0L, -7L), 2), "invalid_input")
  expect_error(rm_evaluate_interval(-1L, c(0L, -6L), list(matrix(0, 2, 2))), "no_value")
})

# Copyright (c) 2026 Kevin J. Rice
# Exact fractions, big fractions, interval bounds, fast products, rotations with uncertainty and
# octonion tables. Every function calls the C library; the C library checks the values.
# A fraction is text "n/d" (or "n"). An interval list is a matrix with two columns (lo, hi), or a
# vector lo1, hi1, lo2, hi2, ... . The optional argument std_dev is a list of the covariances of the
# inputs (each one a 3 by 3 or n by n matrix, or its values row by row); with it the call answers
# list(value, covariance); the covariance has the unit of the input squared.

.text <- function(x) {
  if (!is.character(x)) {
    stop("ricemathalgebras: invalid_input: fractions must be a character vector")
  }
  x
}

.int <- function(x) as.integer(x)

.intervals <- function(x) {
  if (is.matrix(x)) {
    if (ncol(x) != 2L) {
      stop("ricemathalgebras: invalid_input: an interval matrix has two columns")
    }
    x <- as.vector(t(x))
  }
  .num(x)
}

.interval_matrix <- function(v) matrix(v, ncol = 2L, byrow = TRUE)

.cov <- function(c, n) {
  if (is.matrix(c)) {
    c <- as.vector(t(c))
  }
  c <- .num(c)
  if (length(c) != n * n) {
    stop("ricemathalgebras: invalid_input: std_dev: each covariance needs n*n values")
  }
  c
}

.std_pair <- function(std_dev) {
  if (!is.list(std_dev) || length(std_dev) != 2L) {
    stop("ricemathalgebras: invalid_input: std_dev: a list of two covariances is needed")
  }
  std_dev
}

.named <- function(r) {
  n <- as.integer(round(sqrt(length(r[[2]]))))
  list(value = r[[1]], covariance = matrix(r[[2]], nrow = n, ncol = n, byrow = TRUE))
}

rm_ratio_new <- function(x) .Call(rm_r_ratio, 0L, .text(x))
rm_ratio_inverse <- function(x) .Call(rm_r_ratio, 1L, .text(x))

rm_exact_mul <- function(sig, a, b) .Call(rm_r_exact, 0L, .sig(sig), .text(a), .text(b))
rm_exact_conj <- function(sig, a) .Call(rm_r_exact, 1L, .sig(sig), .text(a), NULL)
rm_exact_norm <- function(sig, a) .Call(rm_r_exact, 2L, .sig(sig), .text(a), NULL)

rm_associator_exact <- function(sig, a, b, c) {
  .Call(rm_r_exact_more, 0L, .sig(sig), .text(a), .text(b), .text(c))
}
rm_inverse_exact <- function(sig, a) .Call(rm_r_exact_more, 1L, .sig(sig), .text(a), NULL, NULL)
rm_div_right_exact <- function(sig, a, b) {
  .Call(rm_r_exact_more, 2L, .sig(sig), .text(a), .text(b), NULL)
}
rm_div_left_exact <- function(sig, a, b) {
  .Call(rm_r_exact_more, 3L, .sig(sig), .text(a), .text(b), NULL)
}
rm_zero_divisor_quartic <- function(v) .Call(rm_r_exact_more, 4L, .sig(NULL), .text(v), NULL, NULL)
rm_left_determinant <- function(v) .Call(rm_r_exact_more, 5L, .sig(NULL), .text(v), NULL, NULL)

rm_big_ratio_normalize <- function(x) .Call(rm_r_big, 0L, .text(x), NULL)
rm_big_ratio_quotient <- function(x, y) .Call(rm_r_big, 1L, .text(x), .text(y))

rm_interval_mul <- function(sig, a, b) {
  .interval_matrix(.Call(rm_r_interval, 0L, .sig(sig), .intervals(a), .intervals(b)))
}
rm_interval_inverse <- function(sig, a) {
  .interval_matrix(.Call(rm_r_interval, 1L, .sig(sig), .intervals(a), NULL))
}
rm_interval_norm <- function(sig, a) {
  .interval_matrix(.Call(rm_r_interval, 2L, .sig(sig), .intervals(a), NULL))
}

.brk <- function(op, count, sig = NULL, steps = NULL, a = NULL, b = NULL, c = NULL) {
  .Call(rm_r_brackets, as.integer(op), as.numeric(count), sig, steps, a, b, c)
}
.steps <- function(steps) as.integer(steps)
.flat <- function(items) unlist(lapply(items, .intervals), use.names = FALSE)

rm_bracketing_length <- function(n) .brk(10L, n)
rm_check_expression <- function(steps, input_count) .brk(0L, input_count, steps = .steps(steps))
rm_left_bracketing <- function(n) .brk(1L, n)
rm_right_bracketing <- function(n) .brk(2L, n)
rm_balanced_bracketing <- function(n) .brk(3L, n)
rm_bracketing_count <- function(n) .brk(4L, n)
rm_next_bracketing <- function(word) .brk(5L, 0, steps = .steps(word))
rm_conj_interval <- function(sig, a) {
  .interval_matrix(.brk(6L, 0, .sig(sig), a = .intervals(a)))
}
rm_associator_interval <- function(sig, a, b, c) {
  .interval_matrix(.brk(7L, 0, .sig(sig), a = .intervals(a), b = .intervals(b), c = .intervals(c)))
}
rm_evaluate_interval <- function(sig, steps, inputs) {
  .interval_matrix(.brk(8L, length(inputs), .sig(sig), .steps(steps), a = .flat(inputs)))
}
rm_product_all_orders_interval <- function(sig, factors) {
  .interval_matrix(.brk(9L, length(factors), .sig(sig), a = .flat(factors)))
}

rm_quaternion_mul <- function(a, b) .Call(rm_r_fast_mul, 0L, .num(a), .num(b))
rm_octonion_mul <- function(a, b) .Call(rm_r_fast_mul, 1L, .num(a), .num(b))
rm_split_octonion_mul <- function(a, b) .Call(rm_r_fast_mul, 2L, .num(a), .num(b))

rm_octonion_table_product <- function(table, i, j) {
  .Call(rm_r_octonion_table, .num(table), .num(c(i, j)))
}

rm_from_axis_angle <- function(axis, angle) {
  .Call(rm_r_rotation, 2L, .num(axis), NULL, .num(angle))
}
rm_rotation_to_matrix <- function(q) {
  matrix(.Call(rm_r_rotation, 1L, .num(q), NULL, NULL), nrow = 3L, byrow = TRUE)
}
.euler_orders <- c("xyz", "xzy", "yxz", "yzx", "zxy", "zyx", "xyx", "xzx", "yxy", "yzy", "zxz", "zyz")
.order <- function(order) {
  i <- match(order, .euler_orders)
  if (length(order) != 1L || is.na(i)) {
    stop("ricemathalgebras: invalid_input: order must be one of ", paste(.euler_orders, collapse = ", "))
  }
  .num(i - 1L)
}
rm_rotation_from_matrix <- function(matrix) {
  .Call(rm_r_rotation_conv, 0L, .num(t(matrix)), NULL)
}
rm_to_axis_angle <- function(q) {
  r <- .Call(rm_r_rotation_conv, 1L, .num(q), NULL)
  list(axis = r[1:3], angle = r[4])
}
rm_from_rotation_vector <- function(vector) .Call(rm_r_rotation_conv, 2L, .num(vector), NULL)
rm_to_rotation_vector <- function(q) .Call(rm_r_rotation_conv, 3L, .num(q), NULL)
rm_from_euler <- function(angles, order = "xyz") {
  .Call(rm_r_rotation_conv, 4L, .num(angles), .order(order))
}
rm_to_euler <- function(q, order = "xyz") {
  r <- .Call(rm_r_rotation_conv, 5L, .num(q), .order(order))
  list(angles = r[1:3], gimbal_lock = r[4] != 0)
}
rm_mean_rotation <- function(quaternions, weights) {
  if (is.matrix(quaternions)) {
    quaternions <- t(quaternions)
  }
  .Call(rm_r_rotation_conv, 6L, .num(as.vector(quaternions)), .num(weights))
}
rm_angle_between <- function(a, b) .Call(rm_r_rotation, 3L, .num(a), .num(b), NULL)
rm_slerp <- function(a, b, t) .Call(rm_r_rotation, 4L, .num(a), .num(b), .num(t))

rm_rotate <- function(q, v, std_dev = NULL) {
  if (is.null(std_dev)) {
    return(.Call(rm_r_rotation, 0L, .num(q), .num(v), NULL))
  }
  s <- .std_pair(std_dev)
  .named(.Call(rm_r_rotation_u, 0L, .num(q), .cov(s[[1]], 3L), .num(v), .cov(s[[2]], 3L)))
}

rm_compose <- function(a, b, std_dev = NULL) {
  if (is.null(std_dev)) {
    return(rm_quaternion_mul(a, b))
  }
  s <- .std_pair(std_dev)
  .named(.Call(rm_r_rotation_u, 1L, .num(a), .cov(s[[1]], 3L), .num(b), .cov(s[[2]], 3L)))
}

rm_inverse_rotation <- function(q, std_dev = NULL) {
  if (is.null(std_dev)) {
    zero <- numeric(9)
    return(.Call(rm_r_rotation_u, 2L, .num(q), zero, NULL, NULL)[[1]])
  }
  .named(.Call(rm_r_rotation_u, 2L, .num(q), .cov(std_dev, 3L), NULL, NULL))
}

rm_mul_std_dev <- function(sig, a, b, std_dev = NULL) {
  a <- .num(a)
  n <- length(a)
  if (is.null(std_dev)) {
    return(rm_mul(sig, a, b))
  }
  s <- .std_pair(std_dev)
  .named(.Call(rm_r_mul_u, .sig(sig), a, .cov(s[[1]], n), .num(b), .cov(s[[2]], n)))
}

.div_u <- function(op, sig, a, b, std_dev) {
  a <- .num(a)
  n <- length(a)
  s <- .std_pair(std_dev)
  .named(.Call(rm_r_div_u, op, .sig(sig), a, .cov(s[[1]], n), .num(b), .cov(s[[2]], n)))
}
rm_div_right_u <- function(sig, a, b, std_dev) .div_u(0L, sig, a, b, std_dev)
rm_div_left_u <- function(sig, a, b, std_dev) .div_u(1L, sig, a, b, std_dev)

# steps: k >= 0 pushes input k; -1 mul, -2 add, -3 sub, -4 neg, -5 conj, -6 inv.
rm_evaluate_u <- function(sig, steps, inputs, std_dev) {
  if (!is.list(inputs) || !is.list(std_dev) || length(std_dev) != length(inputs)) {
    stop("ricemathalgebras: invalid_input: std_dev: one covariance for each input is needed")
  }
  n <- length(.num(inputs[[1]]))
  covs <- unlist(lapply(std_dev, .cov, n = n), use.names = FALSE)
  .named(.Call(rm_r_evaluate_u, .sig(sig), .steps(steps), .num(unlist(inputs)), covs,
               length(inputs)))
}

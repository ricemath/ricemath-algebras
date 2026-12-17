# Copyright (c) 2026 Kevin J. Rice
# R functions over the C library of ricemath-algebras. Each call checks the type of its inputs
# and hands them to the C library; the C library checks the values and answers an error code,
# which stops the call with an R error that names the kind (invalid_input or no_value).

.sig <- function(sig) {
  if (is.null(sig)) {
    return(integer(0))
  }
  if (!is.numeric(sig) || anyNA(sig) || any(sig != trunc(sig)) || any(abs(sig) > 127)) {
    stop("ricemathalgebras: invalid_input: the signature must be whole numbers")
  }
  as.integer(sig)
}

.num <- function(x) {
  if (!is.numeric(x)) {
    stop("ricemathalgebras: invalid_input: an argument must be a numeric vector")
  }
  as.double(x)
}

.call <- function(name, sig, vecs, scalars, out_len) {
  .Call(rm_r_call, name, sig, vecs, as.double(scalars), as.integer(out_len))
}

.element <- function(name) {
  force(name)
  function(sig, a) {
    a <- .num(a)
    .call(name, .sig(sig), list(a), numeric(0), length(a))
  }
}

.binary <- function(name) {
  force(name)
  function(sig, a, b) {
    a <- .num(a)
    b <- .num(b)
    .call(name, .sig(sig), list(a, b), numeric(0), length(a))
  }
}

.ternary <- function(name) {
  force(name)
  function(sig, a, b, c) {
    a <- .num(a)
    b <- .num(b)
    c <- .num(c)
    .call(name, .sig(sig), list(a, b, c), numeric(0), length(a))
  }
}

.matrix_of <- function(name) {
  force(name)
  function(sig, a) {
    a <- .num(a)
    n <- length(a)
    v <- .call(name, .sig(sig), list(a), numeric(0), n * n)
    matrix(v, nrow = n, ncol = n, byrow = TRUE)
  }
}

.dual <- function(name) {
  force(name)
  function(x) {
    .call(name, NULL, list(.num(x)), numeric(0), 2L)
  }
}

.fixed <- function(name, size) {
  force(name)
  force(size)
  function(z) {
    .call(name, NULL, list(.num(z)), numeric(0), size)
  }
}

.flag <- function(name) {
  force(name)
  function(sig) {
    .call(name, .sig(sig), list(), numeric(0), 1L) == 1L
  }
}

rm_version <- function() .Call(rm_r_version)

rm_basis_product <- function(sig, i, j) {
  .Call(rm_r_basis_product, .sig(sig), .num(c(i, j)))
}

rm_mul <- .binary("mul")
rm_conj <- .element("conj")
rm_inverse <- .element("inverse")
rm_div_right <- .binary("div_right")
rm_div_left <- .binary("div_left")
rm_commutator <- .binary("commutator")
rm_associator <- .ternary("associator")
rm_moufang_left <- .ternary("moufang_left")
rm_moufang_right <- .ternary("moufang_right")
rm_moufang_middle <- .ternary("moufang_middle")

rm_norm <- function(sig, a) {
  .call("norm", .sig(sig), list(.num(a)), numeric(0), 1L)
}

rm_exp <- .element("exp")
rm_ln <- .element("ln")
rm_sin <- .element("sin")
rm_cos <- .element("cos")
rm_sinh <- .element("sinh")
rm_cosh <- .element("cosh")

rm_powf <- function(sig, a, p) {
  a <- .num(a)
  .call("powf", .sig(sig), list(a), .num(p), length(a))
}

rm_left_mul_matrix <- .matrix_of("left_mul_matrix")
rm_right_mul_matrix <- .matrix_of("right_mul_matrix")

rm_cross7 <- function(u, v) {
  .call("cross7", NULL, list(.num(u), .num(v)), numeric(0), 7L)
}

rm_two_term_zero_divisors <- function(sig) {
  matrix(.Call(rm_r_zero_divisors, .sig(sig)), ncol = 6L, byrow = TRUE)
}

rm_is_zero_divisor_pair <- function(sig, a, b) {
  .call("is_zero_divisor_pair", .sig(sig), list(.num(a), .num(b)), numeric(0), 1L) == 1L
}

rm_is_commutative <- .flag("is_commutative")
rm_is_associative <- .flag("is_associative")
rm_is_alternative <- .flag("is_alternative")
rm_is_flexible <- .flag("is_flexible")
rm_is_composition <- .flag("is_composition")

rm_dual_sin <- .dual("dual_sin")
rm_dual_cos <- .dual("dual_cos")
rm_dual_tan <- .dual("dual_tan")
rm_dual_sinh <- .dual("dual_sinh")
rm_dual_cosh <- .dual("dual_cosh")
rm_dual_tanh <- .dual("dual_tanh")
rm_dual_atan <- .dual("dual_atan")
rm_dual_sqrt <- .dual("dual_sqrt")
rm_dual_asin <- .dual("dual_asin")
rm_dual_acos <- .dual("dual_acos")
rm_dual_asinh <- .dual("dual_asinh")
rm_dual_acosh <- .dual("dual_acosh")
rm_dual_atanh <- .dual("dual_atanh")
rm_dual_exp_m1 <- .dual("dual_exp_m1")
rm_dual_ln_1p <- .dual("dual_ln_1p")

rm_dual_powf <- function(x, p) {
  .call("dual_powf", NULL, list(.num(x)), .num(p), 2L)
}

rm_split_polar <- .fixed("split_polar", 2L)
rm_to_null_basis <- .fixed("to_null_basis", 2L)
rm_from_null_basis <- .fixed("from_null_basis", 2L)
rm_split_sqrt <- .fixed("split_sqrt", 2L)
rm_split_sin <- .fixed("split_sin", 2L)
rm_split_cos <- .fixed("split_cos", 2L)
rm_split_quaternion_to_matrix <- .fixed("split_quaternion_to_matrix", 4L)
rm_split_quaternion_from_matrix <- .fixed("split_quaternion_from_matrix", 4L)

rm_split_from_polar <- function(rho, phi) {
  .call("split_from_polar", NULL, list(), c(.num(rho), .num(phi)), 2L)
}

rm_split_quaternion_kind <- function(q) {
  .call("split_quaternion_kind", NULL, list(.num(q)), numeric(0), 1L)
}

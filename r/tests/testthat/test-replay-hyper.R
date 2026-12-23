# Copyright (c) 2026 Kevin J. Rice
# Given the exact product rows of coefficients.tsv and the rotation rows of rotation.tsv, when they
# are replayed through the R package, then the exact values are equal and the floats are within the
# bound of the row. RICEMATH_ALGEBRAS_FIXTURES names the folder tests/fixtures.

fixtures_dir_h <- function() {
  d <- Sys.getenv("RICEMATH_ALGEBRAS_FIXTURES", "")
  if (!nzchar(d)) {
    skip("RICEMATH_ALGEBRAS_FIXTURES is not set")
  }
  d
}

rows_h <- function(name) {
  lines <- readLines(file.path(fixtures_dir_h(), name), encoding = "UTF-8")
  lines <- lines[!startsWith(lines, "#") & nzchar(lines)]
  strsplit(lines[-1], "\t", fixed = TRUE)
}

# One component is "re/den,im/den"; only rows whose imaginary parts are all 0/1 are real products.
real_parts <- function(s) {
  comps <- strsplit(s, ";", fixed = TRUE)[[1]]
  parts <- strsplit(comps, ",", fixed = TRUE)
  if (!all(vapply(parts, function(p) length(p) == 2L && p[2] == "0/1", logical(1)))) {
    return(NULL)
  }
  vapply(parts, function(p) p[1], character(1))
}

test_that("the exact product rows of coefficients.tsv replay with equal fractions", {
  checked <- 0L
  for (r in rows_h("coefficients.tsv")) {
    if (r[1] != "mul" || r[3] == "-") next
    sig <- as.integer(strsplit(r[3], ",", fixed = TRUE)[[1]])
    a <- real_parts(r[4])
    b <- real_parts(r[5])
    want <- real_parts(r[6])
    if (is.null(a) || is.null(b) || is.null(want) || length(a) != 2^length(sig)) next
    expect_equal(rm_exact_mul(sig, a, b), want, info = paste(r[4], r[5]))
    checked <- checked + 1L
  }
  expect_gt(checked, 10L)
})

test_that("the rotation rows of rotation.tsv replay within the bound of each row", {
  checked <- 0L
  nums <- function(s) as.numeric(strsplit(s, ";", fixed = TRUE)[[1]])
  for (r in rows_h("rotation.tsv")) {
    args <- lapply(strsplit(r[2], "|", fixed = TRUE)[[1]], nums)
    got <- switch(r[1],
      rotation_to_matrix = as.vector(t(rm_rotation_to_matrix(args[[1]]))),
      rotate = rm_rotate(args[[1]], args[[2]]),
      from_axis_angle = rm_from_axis_angle(args[[1]], args[[2]]),
      NULL
    )
    if (is.null(got)) next
    bound <- as.numeric(r[6]) * .Machine$double.eps * nums(r[5])
    expect_true(all(abs(got - nums(r[3])) <= bound), info = paste(r[1], r[2]))
    checked <- checked + 1L
  }
  expect_gt(checked, 10L)
})

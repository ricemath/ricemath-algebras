# Copyright (c) 2026 Kevin J. Rice
# Given the rows of annihilator_angles.tsv, when each pair is replayed through rm_annihilator_angles,
# then the four angles are within 1e-9 of the row. RICEMATH_ALGEBRAS_FIXTURES names tests/fixtures.

test_that("the rows of annihilator_angles.tsv replay", {
  d <- Sys.getenv("RICEMATH_ALGEBRAS_FIXTURES", "")
  if (!nzchar(d)) skip("RICEMATH_ALGEBRAS_FIXTURES is not set")
  lines <- readLines(file.path(d, "annihilator_angles.tsv"), encoding = "UTF-8")
  lines <- lines[!startsWith(lines, "#") & nzchar(lines)]
  nums <- function(s) as.numeric(strsplit(s, ";", fixed = TRUE)[[1]])
  checked <- 0L
  for (r in strsplit(lines[-1], "\t", fixed = TRUE)) {
    got <- rm_annihilator_angles(nums(r[2]), nums(r[3]))
    expect_true(all(abs(got - nums(r[4])) <= 1e-9), info = paste("case", r[1]))
    checked <- checked + 1L
  }
  expect_gt(checked, 100L)
})

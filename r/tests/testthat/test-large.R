test_that("large-dimension fixture replay and invalid inputs", {
  fixtures <- Sys.getenv("RICEMATH_ALGEBRAS_FIXTURES")
  expect_true(nzchar(fixtures))
  lines <- readLines(file.path(fixtures, "large.tsv"), warn = FALSE)
  rows <- 0L
  for (line in lines) {
    if (!nzchar(line) || startsWith(line, "#") || startsWith(line, "function\t")) next
    f <- strsplit(line, "\t", fixed = TRUE)[[1L]]
    fn <- f[[1L]]
    if (fn == "large_work_len") {
      expect_equal(rm_large_work_len(bitwShiftL(1L, as.integer(f[[2L]]))), as.numeric(f[[7L]]))
    } else {
      g <- as.integer(strsplit(f[[4L]], " ", fixed = TRUE)[[1L]])
      if (fn == "large_fast_multiplication_count") {
        expect_equal(rm_large_fast_multiplication_count(g), as.numeric(f[[7L]]))
      } else if (fn == "large_multiplication_count") {
        expect_equal(rm_large_multiplication_count(g), as.numeric(f[[7L]]))
      } else if (fn == "norm_large") {
        a <- as.numeric(strsplit(f[[5L]], " ", fixed = TRUE)[[1L]])
        expect_equal(rm_norm_large(g, a), as.numeric(f[[7L]]), tolerance = 1e-9)
      } else if (fn == "conj_large") {
        a <- as.numeric(strsplit(f[[5L]], " ", fixed = TRUE)[[1L]])
        want <- as.numeric(strsplit(f[[7L]], " ", fixed = TRUE)[[1L]])
        expect_equal(rm_conj_large(g, a), want, tolerance = 1e-9)
      } else {
        a <- as.numeric(strsplit(f[[5L]], " ", fixed = TRUE)[[1L]])
        b <- as.numeric(strsplit(f[[6L]], " ", fixed = TRUE)[[1L]])
        want <- as.numeric(strsplit(f[[7L]], " ", fixed = TRUE)[[1L]])
        got <- if (fn == "mul_large") rm_mul_large(g, a, b) else if (fn == "mul_large_fast") rm_mul_large_fast(g, a, b) else rm_mul_large_direct(g, a, b)
        expect_equal(got, want, tolerance = 1e-9)
      }
    }
    rows <- rows + 1L
  }
  expect_equal(rows, 162L)
  expect_error(rm_mul_large(0L, c(1, 2), c(3, 4)), "invalid_input")
  expect_error(rm_large_multiplication_count(integer(0)), "invalid_input")
})

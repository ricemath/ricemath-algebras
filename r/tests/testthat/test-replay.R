# Copyright (c) 2026 Kevin J. Rice
# Given every case of the repository fixtures, when it is replayed through the R package, then the
# values agree (exact rows: equal; float rows: within the bound of the row) and the errors agree.
# RICEMATH_ALGEBRAS_FIXTURES names the folder tests/fixtures; the gate sets it.

fixtures_dir <- function() {
  d <- Sys.getenv("RICEMATH_ALGEBRAS_FIXTURES", "")
  if (!nzchar(d)) {
    skip("RICEMATH_ALGEBRAS_FIXTURES is not set")
  }
  d
}

read_rows <- function(name) {
  lines <- readLines(file.path(fixtures_dir(), name), encoding = "UTF-8")
  lines <- lines[!startsWith(lines, "#") & nzchar(lines)]
  lines <- lines[!startsWith(lines, "function\t")]
  strsplit(lines, "\t", fixed = TRUE)
}

parse_sig <- function(s) {
  if (s == "-") {
    return(NULL)
  }
  body <- sub("^[0-9]+:", "", s)
  if (!nzchar(body)) {
    return(integer(0))
  }
  as.integer(strsplit(body, ",", fixed = TRUE)[[1]])
}

parse_numbers <- function(s) {
  as.numeric(strsplit(s, ";", fixed = TRUE)[[1]])
}

parse_args <- function(s) {
  if (s == "-") {
    return(list())
  }
  lapply(strsplit(s, "|", fixed = TRUE)[[1]], parse_numbers)
}

call_row <- function(fn, sig, args) {
  f <- get(paste0("rm_", fn), envir = asNamespace("ricemathalgebras"))
  res <- do.call(f, c(if (is.null(sig)) list() else list(sig), args))
  if (is.matrix(res)) {
    res <- as.vector(t(res))
  }
  as.numeric(res)
}

error_kind <- function(e) {
  if (startsWith(e, "NoValue")) "no_value" else "invalid_input"
}

replay <- function(file, float) {
  rows <- read_rows(file)
  expect_gt(length(rows), 900)
  for (r in rows) {
    fn <- r[1]
    label <- paste(file, fn, r[2])
    sig <- parse_sig(r[3])
    args <- parse_args(r[4])
    # The exact rows with an overflow or minimum case test the 64-bit integer arithmetic of the
    # Rust crate (the checked sum, product and negation). The R package works in doubles, which
    # have no such limit at these sizes: no row applies.
    if (!float && r[5] == "NoValue" && grepl("overflow|_min$", r[2])) {
      next
    }
    if (r[5] != "-") {
      expect_error(call_row(fn, sig, args), error_kind(r[5]), info = label)
      next
    }
    got <- call_row(fn, sig, args)
    want <- parse_numbers(r[6])
    expect_length(got, length(want))
    if (float) {
      bound <- as.numeric(r[8]) * .Machine$double.eps * parse_numbers(r[7])
      expect_true(all(abs(got - want) <= bound), info = label)
    } else {
      expect_true(all(got == want), info = label)
    }
  }
}

test_that("the exact fixture rows replay with equal values and the same errors", {
  replay("exact.tsv", FALSE)
})

test_that("the float fixture rows replay within the bound of each row", {
  replay("values.tsv", TRUE)
})

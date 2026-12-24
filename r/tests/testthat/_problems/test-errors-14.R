# Extracted from test-errors.R:14

# test -------------------------------------------------------------------------
expect_error(rm_inv(c(-1, -1), c(0, 0, 0, 0)), "ricemathalgebras: inv: no_value")

# Extracted from test-errors.R:14

# test -------------------------------------------------------------------------
expect_error(rm_norm(integer(0), 4294967296), "ricemathalgebras: norm: no_value")

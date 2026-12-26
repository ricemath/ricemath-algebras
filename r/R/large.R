# Copyright (c) 2026 Kevin J. Rice
# Large-dimension Cayley-Dickson products, conjugate, norm and multiplication counts (N = 2..4096).

.large <- function(name, ...) .Call(rm_r_large, name, list(...))

rm_large_work_len <- function(n) .large("large_work_len", as.double(n))
rm_mul_large <- function(gammas, a, b) .large("mul_large", as.integer(gammas), as.double(a), as.double(b))
rm_mul_large_fast <- function(gammas, a, b) .large("mul_large_fast", as.integer(gammas), as.double(a), as.double(b))
rm_mul_large_direct <- function(gammas, a, b) .large("mul_large_direct", as.integer(gammas), as.double(a), as.double(b))
rm_conj_large <- function(gammas, a) .large("conj_large", as.integer(gammas), as.double(a))
rm_norm_large <- function(gammas, a) .large("norm_large", as.integer(gammas), as.double(a))
rm_large_fast_multiplication_count <- function(gammas) .large("large_fast_multiplication_count", as.integer(gammas))
rm_large_multiplication_count <- function(gammas) .large("large_multiplication_count", as.integer(gammas))

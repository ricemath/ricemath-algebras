//! Zero divisors of the standard sedenions: an exact test, the annihilator and the 42 planes.
//!
//! Status: implemented. Row `ALGEBRAS-HYPER-SEDENION-ZERO-DIVISORS`. The functions live in
//! [`crate::matrix`] (the function module of the zero-divisor searches); this module is a short
//! path to them. Tests are in `tests/sedenion_zero_divisors.rs`, the specification in
//! `spec/sedenion_zero_divisors.yaml`.
//!
//! For `v = (v1, v2)` with octonion halves, let `N = |v|^2` (the sum of the 16 squares) and let
//! `a`, `b` be the imaginary parts (7 numbers each) of `v1` and `v2`. Then
//!
//! ```text
//! D2 = N^2 - 4 (|a|^2 |b|^2 - (a.b)^2)      det(L_v) = N^4 D2^2
//! ```
//!
//! and a nonzero `v` is a zero divisor exactly when `D2 = 0`. Both formulas were derived and
//! tested against the exact determinant of `left_mul_matrix`; the tests are the proof route.
//! `nearest_zero_divisor_distance` is not provided: no proof of its formula was found.

pub use crate::matrix::{
    ZeroDivisorTest, annihilator, annihilator_float, is_zero_divisor, is_zero_divisor_float,
    left_determinant, zero_divisor_planes, zero_divisor_quartic,
};

//! The matrices of left and right multiplication, and the cross product of seven dimensions.
//!
//! Status: planned. Row `MULTIPLICATION-MATRICES-AND-CROSS-PRODUCT` writes this module and its
//! test file `tests/matrix.rs`, and sets `status: implemented` in `spec/matrix.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! citations and the routes):
//!
//! ```text
//! pub fn left_mul_matrix<S: Scalar>(sig: &Signature, a: &[S], out: &mut [S]) -> Result<(), Error>
//! pub fn right_mul_matrix<S: Scalar>(sig: &Signature, a: &[S], out: &mut [S]) -> Result<(), Error>
//! pub fn cross7<S: Scalar>(u: &[S; 7], v: &[S; 7]) -> Result<[S; 7], Error>
//! ```
//!
//! Definitions (`n = sig.dim()`, matrices row-major in the first `n * n` values of `out`):
//! - `L_a` with `a x = L_a x` for every `x`: `L[k][j] = s(k ^ j, j) a_(k ^ j)`.
//! - `R_a` with `x a = R_a x` for every `x`: `R[k][j] = s(j, k ^ j) a_(k ^ j)`.
//! - `cross7(u, v)`: the imaginary part of `(0, u) (0, v)` in `Signature::OCTONION` (`u_1` is
//!   the coefficient of `e_1`, ...); it is orthogonal to `u` and `v`, and
//!   `|u x v|^2 = |u|^2 |v|^2 - (u . v)^2`.
//!
//! `s(i, j)` is `crate::cd::sign` (crate-internal). Input rules: `a` has `n` coefficients and
//! float coefficients are finite (`crate::error::check_element`, name `a`); `out` holds at least
//! `n * n` values (`InvalidInput` `out`); `u`, `v` finite (`InvalidInput` `u` or `v`). A negation
//! of `i64::MIN` or another overflow is `NoValue` (checked operations; `cross7` may call
//! `crate::cd::mul` on stack arrays of 8).

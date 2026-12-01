//! The split-complex (hyperbolic) numbers `z = z_0 + z_1 j`, `j^2 = 1`: the hyperbolic polar form
//! and the null basis.
//!
//! Status: planned. Row `SPLIT-COMPLEX-POLAR-AND-NULL-BASIS` writes this module and its test file
//! `tests/split_complex.rs`, and sets `status: implemented` in `spec/split_complex.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! citations and the routes):
//!
//! ```text
//! pub fn split_polar<T: Float>(z: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn split_from_polar<T: Float>(rho: T, phi: T) -> Result<[T; 2], Error>
//! pub fn to_null_basis<S: Scalar>(z: &[S; 2]) -> Result<[S; 2], Error>
//! pub fn from_null_basis<T: Float>(p: &[T; 2]) -> Result<[T; 2], Error>
//! ```
//!
//! Definitions (the algebra of `Signature::SPLIT_COMPLEX`):
//! - `split_polar(z) = [rho, phi]` with `z = rho (cosh phi + j sinh phi)`, `rho > 0`, for `z` in
//!   the right sector `z_0 > |z_1|` (else `NoValue`); `rho^2 = N(z) = z_0^2 - z_1^2`.
//! - `split_from_polar(rho, phi) = [rho cosh phi, rho sinh phi]`; `rho >= 0`.
//! - `to_null_basis(z) = [z_0 + z_1, z_0 - z_1]`, the coefficients of `z` in the idempotents
//!   `(1 + j) / 2` and `(1 - j) / 2`; the product is component-wise there. Exact for `i64`.
//! - `from_null_basis(p) = [(p_0 + p_1) / 2, (p_0 - p_1) / 2]`.
//!
//! Input rules: every float input is finite (`InvalidInput` with the argument name `z`, `rho`,
//! `phi` or `p`); `rho >= 0` (`InvalidInput` `rho`). A result that does not fit is `NoValue`.
//!
//! Method (the fixtures and the tolerances follow it: keep it):
//!
//! ```text
//! split_polar: z_0 <= |z_1| -> NoValue; d = z_0 - z_1; s = z_0 + z_1
//!              rho = sqrt(d) * sqrt(s); phi = 0.5 * ln_1p(2 z_1 / d)
//! split_from_polar: [rho * cosh(phi), rho * sinh(phi)]
//! to_null_basis: checked sums; from_null_basis: (p_0 + p_1) * 0.5, (p_0 - p_1) * 0.5
//! ```
//!
//! The naive `sqrt(z_0^2 - z_1^2)` loses the digits of the row `near_null`.

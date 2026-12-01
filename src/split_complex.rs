//! The split-complex (hyperbolic) numbers `z = z_0 + z_1 j`, `j^2 = 1`: the hyperbolic polar form
//! and the null basis.
//!
//! Status: implemented. Row `SPLIT-COMPLEX-POLAR-AND-NULL-BASIS` writes this module and its test file
//! `tests/split_complex.rs`, and sets `status: implemented` in `spec/split_complex.yaml`.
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

use crate::error::{Error, check_element, fit, invalid, no_value, overflow};
use crate::{Float, Scalar, Signature};

/// Returns `[rho, phi]` such that `z = rho (cosh(phi) + j sinh(phi))`.
///
/// Both coefficients must be finite, and `z_0 > |z_1|` (the right sector).
/// The radius uses `sqrt(z_0 - z_1) * sqrt(z_0 + z_1)` to retain near-null accuracy.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for a nonfinite `z`, or [`Error::NoValue`]
/// outside the right sector or when a result or intermediate value is nonfinite.
///
/// # Example
/// ```
/// let polar = ricemath_algebras::split_complex::split_polar(&[4.0_f64, 0.0])?;
/// assert!((polar[0] - 4.0).abs() < 1e-14 && polar[1].abs() < 1e-14);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
pub fn split_polar<T: Float>(z: &[T; 2]) -> Result<[T; 2], Error> {
    check_element(&Signature::SPLIT_COMPLEX, "z", z)?;
    let &[real, hyperbolic] = z;
    if real <= hyperbolic.abs() {
        return Err(no_value("z must lie in the right sector"));
    }
    let difference = fit(real.checked_sub(hyperbolic))?;
    let sum = fit(real.checked_add(hyperbolic))?;
    let rho = fit(difference.sqrt().checked_mul(sum.sqrt()))?;
    let numerator = fit(T::TWO.checked_mul(hyperbolic))?;
    let ratio = numerator / difference;
    if !ratio.is_finite() {
        return Err(overflow());
    }
    let phi = fit(T::HALF.checked_mul(ratio.ln_1p()))?;
    Ok([rho, phi])
}

/// Returns `[rho * cosh(phi), rho * sinh(phi)]` in the split-complex basis.
///
/// Both arguments must be finite, and `rho` must be nonnegative.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid `rho`, then for a nonfinite
/// `phi`. Returns [`Error::NoValue`] when a result or intermediate value is nonfinite.
///
/// # Example
/// ```
/// let z = ricemath_algebras::split_complex::split_from_polar(3.0_f64, 0.0)?;
/// assert!((z[0] - 3.0).abs() < 1e-14 && z[1].abs() < 1e-14);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
pub fn split_from_polar<T: Float>(rho: T, phi: T) -> Result<[T; 2], Error> {
    if !rho.is_valid() || rho < T::ZERO {
        return Err(invalid("rho", "must be finite and nonnegative"));
    }
    if !phi.is_valid() {
        return Err(invalid("phi", "must be finite"));
    }
    Ok([
        fit(rho.checked_mul(phi.cosh()))?,
        fit(rho.checked_mul(phi.sinh()))?,
    ])
}

/// Returns `[z_0 + z_1, z_0 - z_1]`, the coefficients in the null basis.
///
/// The basis consists of the idempotents `(1 + j) / 2` and `(1 - j) / 2`.
/// Floating coefficients must be finite; integer sums and differences are exact.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for a nonfinite coefficient of `z`, or
/// [`Error::NoValue`] when a sum or difference does not fit the scalar type.
///
/// # Example
/// ```
/// let p = ricemath_algebras::split_complex::to_null_basis(&[3_i64, 2])?;
/// assert_eq!(p, [5, 1]);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
pub fn to_null_basis<S: Scalar>(z: &[S; 2]) -> Result<[S; 2], Error> {
    check_element(&Signature::SPLIT_COMPLEX, "z", z)?;
    let &[real, hyperbolic] = z;
    Ok([
        fit(real.checked_add(hyperbolic))?,
        fit(real.checked_sub(hyperbolic))?,
    ])
}

/// Returns `[(p_0 + p_1) / 2, (p_0 - p_1) / 2]` from null-basis coefficients.
///
/// Both coefficients of `p` must be finite. The sum and difference are computed
/// before multiplication by one half.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for a nonfinite coefficient of `p`, or
/// [`Error::NoValue`] when a result or intermediate value is nonfinite.
///
/// # Example
/// ```
/// let z = ricemath_algebras::split_complex::from_null_basis(&[5.0_f64, 1.0])?;
/// assert!((z[0] - 3.0).abs() < 1e-14 && (z[1] - 2.0).abs() < 1e-14);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
pub fn from_null_basis<T: Float>(p: &[T; 2]) -> Result<[T; 2], Error> {
    check_element(&Signature::SPLIT_COMPLEX, "p", p)?;
    let &[plus, minus] = p;
    let sum = fit(plus.checked_add(minus))?;
    let difference = fit(plus.checked_sub(minus))?;
    Ok([
        fit(sum.checked_mul(T::HALF))?,
        fit(difference.checked_mul(T::HALF))?,
    ])
}

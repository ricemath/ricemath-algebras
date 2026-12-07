//! The split-complex (hyperbolic) numbers `z = z_0 + z_1 j`, `j^2 = 1`: the hyperbolic polar form
//! and the null basis.
//!
//! Status: implemented. Row `SPLIT-COMPLEX-POLAR-AND-NULL-BASIS` writes this module and its test file
//! `tests/split_complex.rs`, and sets `status: implemented` in `spec/split_complex.yaml`.
//!
//! Functions (signatures preserved; the spec file holds the formula, the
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
/// # Usage
///
/// Convert `[z_0, z_1]` to hyperbolic polar coordinates in the right sector
/// `z_0 > |z_1|`; both inputs must be finite and have the same units. The radius
/// `rho` retains those units; rapidity `phi` is dimensionless, not an ordinary
/// circular angle. Null elements, zero and the other sectors have no result here.
/// Use [`to_null_basis`] for coordinates that also accept those elements.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `z` for a nonfinite coefficient.
/// [`Error::NoValue`] means `z_0 <= |z_1|`, or a result or intermediate value
/// is nonfinite, including overflow in a sum, difference or ratio.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::split_polar;
/// let [rho, phi] = split_polar(&[4.0_f64, 0.0])?;
/// assert_eq!(rho.to_bits(), 4.0_f64.to_bits());
/// assert_eq!(phi.to_bits(), 0.0_f64.to_bits());
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
///
/// # See also
///
/// - [`split_from_polar`]: reconstruct Cartesian coefficients.
/// - [`to_null_basis`]: use idempotent coordinates, including null elements.
/// - [`norm`](crate::norm): compute the quadratic norm, equal to `rho^2` here.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Convert `[z_0, z_1]` to hyperbolic polar coordinates in the right sector `z_0 > |z_1|`; both inputs must be finite and have the same units. The radius `rho` retains those units; rapidity `phi` is dimensionless, not an ordinary circular angle. Null elements, zero and the other sectors have no result here. Use [`to_null_basis`] for coordinates that also accept those elements.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Convert `[z_0, z_1]` to hyperbolic polar coordinates in the right sector `z_0 > |z_1|`; both inputs must be finite and have the same units. The radius `rho` retains those units; rapidity `phi` is dimensionless, not an ordinary circular angle. Null elements, zero and the other sectors have no result here. Use [`to_null_basis`] for coordinates that also accept those elements.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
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
/// # Usage
///
/// Reconstruct split-complex coefficients from a finite radius `rho >= 0` and
/// finite dimensionless rapidity `phi`. Both output coefficients have the units
/// of `rho`. Use [`split_polar`] for the reverse direction. Rapidity is not a
/// circular angle; large magnitudes can overflow the hyperbolic functions.
/// A zero radius is allowed, although the zero element has no polar inverse.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `rho` if negative or nonfinite, then `phi`
/// if nonfinite. [`Error::NoValue`] means a result or intermediate value is
/// nonfinite, including hyperbolic-function overflow even with zero radius.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::split_from_polar;
/// let [real, hyperbolic] = split_from_polar(3.0_f64, 0.0)?;
/// assert_eq!(real.to_bits(), 3.0_f64.to_bits());
/// assert_eq!(hyperbolic.to_bits(), 0.0_f64.to_bits());
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
///
/// # See also
///
/// - [`split_polar`]: recover radius and rapidity in the right sector.
/// - [`from_null_basis`]: reconstruct from idempotent coordinates instead.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Reconstruct split-complex coefficients from a finite radius `rho >= 0` and finite dimensionless rapidity `phi`. Both output coefficients have the units of `rho`. Use [`split_polar`] for the reverse direction. Rapidity is not a circular angle; large magnitudes can overflow the hyperbolic functions. A zero radius is allowed, although the zero element has no polar inverse.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Reconstruct split-complex coefficients from a finite radius `rho >= 0` and finite dimensionless rapidity `phi`. Both output coefficients have the units of `rho`. Use [`split_polar`] for the reverse direction. Rapidity is not a circular angle; large magnitudes can overflow the hyperbolic functions. A zero radius is allowed, although the zero element has no polar inverse.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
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
/// # Usage
///
/// Convert `[z_0, z_1]` to coefficients of `(1 + j) / 2` and `(1 - j) / 2`;
/// products become component-wise in this basis. Inputs share units, retained
/// by the output, and float inputs must be finite; `i64` arithmetic is exact
/// when representable. Unlike [`split_polar`], all sectors and null elements
/// are accepted. Do not divide these output coefficients by two again.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `z` for a nonfinite coefficient.
/// [`Error::NoValue`] means a sum or difference overflows `i64` or is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::to_null_basis;
/// assert_eq!(to_null_basis(&[3_i64, 2])?, [5, 1]);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
///
/// # See also
///
/// - [`from_null_basis`]: convert back using floating-point arithmetic.
/// - [`split_polar`]: radius and rapidity restricted to the right sector.
/// - [`mul`](crate::mul): multiply in the original algebra basis.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Convert `[z_0, z_1]` to coefficients of `(1 + j) / 2` and `(1 - j) / 2`; products become component-wise in this basis. Inputs share units, retained by the output, and float inputs must be finite; `i64` arithmetic is exact when representable. Unlike [`split_polar`], all sectors and null elements are accepted. Do not divide these output coefficients by two again.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Convert `[z_0, z_1]` to coefficients of `(1 + j) / 2` and `(1 - j) / 2`; products become component-wise in this basis. Inputs share units, retained by the output, and float inputs must be finite; `i64` arithmetic is exact when representable. Unlike [`split_polar`], all sectors and null elements are accepted. Do not divide these output coefficients by two again.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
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
/// # Usage
///
/// Convert finite coefficients of `(1 + j) / 2` and `(1 - j) / 2` back to
/// `[z_0, z_1]`, retaining their shared units. Use [`to_null_basis`] for the
/// reverse direction, or [`split_from_polar`] for radius and rapidity inputs.
/// The sums are computed before halving, so intermediate overflow is possible
/// even when the final coefficients would fit. This function accepts floats only.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `p` for a nonfinite coefficient.
/// [`Error::NoValue`] means a sum, difference or result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::from_null_basis;
/// let [real, hyperbolic] = from_null_basis(&[5.0_f64, 1.0])?;
/// assert_eq!(real.to_bits(), 3.0_f64.to_bits());
/// assert_eq!(hyperbolic.to_bits(), 2.0_f64.to_bits());
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
///
/// # See also
///
/// - [`to_null_basis`]: compute the idempotent coefficients.
/// - [`split_from_polar`]: reconstruct from hyperbolic polar coordinates.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Convert finite coefficients of `(1 + j) / 2` and `(1 - j) / 2` back to `[z_0, z_1]`, retaining their shared units. Use [`to_null_basis`] for the reverse direction, or [`split_from_polar`] for radius and rapidity inputs. The sums are computed before halving, so intermediate overflow is possible even when the final coefficients would fit. This function accepts floats only.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Convert finite coefficients of `(1 + j) / 2` and `(1 - j) / 2` back to `[z_0, z_1]`, retaining their shared units. Use [`to_null_basis`] for the reverse direction, or [`split_from_polar`] for radius and rapidity inputs. The sums are computed before halving, so intermediate overflow is possible even when the final coefficients would fit. This function accepts floats only.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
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

/// Returns the principal split-complex square root, including the null lines.
/// # Usage
/// Use finite coefficients with `z_0 >= |z_1|`. The null-basis roots are
/// nonnegative; factored sums avoid squaring large or tiny coefficients.
/// # Errors
/// [`Error::InvalidInput`] names `z` for nonfinite input. [`Error::NoValue`]
/// means the input is outside the domain or an intermediate sum overflows.
/// # Examples
/// ```
/// use ricemath_algebras::split_complex::split_sqrt;
/// assert_eq!(split_sqrt(&[4.0_f64, 0.0])?[0].to_bits(), 2.0_f64.to_bits());
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # See also
/// [`to_null_basis`], [`split_sin`], [`split_cos`].
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Use finite coefficients with `z_0 >= |z_1|`. The null-basis roots are nonnegative; factored sums avoid squaring large or tiny coefficients.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Use finite coefficients with `z_0 >= |z_1|`. The null-basis roots are nonnegative; factored sums avoid squaring large or tiny coefficients.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
pub fn split_sqrt<T: Float>(z: &[T; 2]) -> Result<[T; 2], Error> {
    check_element(&Signature::SPLIT_COMPLEX, "z", z)?;
    let &[a, b] = z;
    if a < b.abs() {
        return Err(no_value("z must lie in the closed right sector"));
    }
    let s = fit(a.checked_add(b))?;
    let d = fit(a.checked_sub(b))?;
    let r = fit(s.sqrt().checked_add(d.sqrt()))?;
    if r <= T::ZERO {
        return Ok([T::ZERO; 2]);
    }
    let imaginary = b / r;
    if !imaginary.is_finite() {
        return Err(overflow());
    }
    Ok([fit(r.checked_mul(T::HALF))?, imaginary])
}

/// Returns the split-complex sine.
/// # Usage
/// For finite angles in radians, return `[sin(z_0) cos(z_1), cos(z_0) sin(z_1)]` in the basis `1, j`.
/// # Errors
/// Nonfinite `z` gives [`Error::InvalidInput`]; nonfinite results give [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_algebras::split_complex::split_sin;
/// assert_eq!(split_sin(&[0.0_f64, 0.0])?[0].to_bits(), 0.0_f64.to_bits());
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # See also
/// [`split_cos`], [`to_null_basis`].
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// For finite angles in radians, return `[sin(z_0) cos(z_1), cos(z_0) sin(z_1)]` in the basis `1, j`.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// For finite angles in radians, return `[sin(z_0) cos(z_1), cos(z_0) sin(z_1)]` in the basis `1, j`.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
pub fn split_sin<T: Float>(z: &[T; 2]) -> Result<[T; 2], Error> {
    check_element(&Signature::SPLIT_COMPLEX, "z", z)?;
    let &[a, b] = z;
    Ok([
        fit(a.sin().checked_mul(b.cos()))?,
        fit(a.cos().checked_mul(b.sin()))?,
    ])
}

/// Returns the split-complex cosine.
/// # Usage
/// For finite angles in radians, return `[cos(z_0) cos(z_1), -sin(z_0) sin(z_1)]` in the basis `1, j`.
/// # Errors
/// Nonfinite `z` gives [`Error::InvalidInput`]; nonfinite results give [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_algebras::split_complex::split_cos;
/// assert_eq!(split_cos(&[0.0_f64, 0.0])?[0].to_bits(), 1.0_f64.to_bits());
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # See also
/// [`split_sin`], [`to_null_basis`].
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// For finite angles in radians, return `[cos(z_0) cos(z_1), -sin(z_0) sin(z_1)]` in the basis `1, j`.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// For finite angles in radians, return `[cos(z_0) cos(z_1), -sin(z_0) sin(z_1)]` in the basis `1, j`.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
pub fn split_cos<T: Float>(z: &[T; 2]) -> Result<[T; 2], Error> {
    check_element(&Signature::SPLIT_COMPLEX, "z", z)?;
    let &[a, b] = z;
    Ok([
        fit(a.cos().checked_mul(b.cos()))?,
        fit(fit(a.sin().checked_mul(b.sin()))?.checked_neg())?,
    ])
}

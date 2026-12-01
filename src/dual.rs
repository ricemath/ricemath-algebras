//! Elementary functions of the dual numbers `x = a + b e`, `e^2 = 0`: `f(x) = f(a) + b f'(a) e`
//! (forward-mode derivatives).
//!
//! Status: implemented. Row `DUAL-NUMBER-FUNCTIONS` writes this module and its test file
//! `tests/dual.rs`, and sets `status: implemented` in `spec/dual.yaml`.
//! (`exp` and `ln` of the dual numbers are `crate::exp_log` with `Signature::DUAL`.)
//!
//! Functions (signatures kept exactly; the spec file holds the formula, the citations and the
//! routes):
//!
//! ```text
//! pub fn dual_sin<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_cos<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_tan<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_sinh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_cosh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_tanh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_atan<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_sqrt<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_powf<T: Float>(x: &[T; 2], p: T) -> Result<[T; 2], Error>
//! ```
//!
//! Input rules: `x` finite (`InvalidInput` `x`), `p` finite (`InvalidInput` `p`). `dual_sqrt`
//! and `dual_powf` need `a > 0` (else `NoValue`: the derivative does not exist or the power is
//! not real). A result that is not finite is `NoValue`.
//!
//! Method (`[value, derivative part]`; the fixtures and the tolerances follow it: keep it):
//!
//! ```text
//! sin:  [sin a, b * cos a]            cos:  [cos a, -(b * sin a)]
//! tan:  t = tan a; [t, b * (1 + t * t)]
//! sinh: [sinh a, b * cosh a]          cosh: [cosh a, b * sinh a]
//! tanh: h = 1 / cosh a (0 when cosh a overflows); [tanh a, b * (h * h)]
//! atan: |a| <= 1: d = 1 / (1 + a * a); |a| > 1: s = 1 / a, d = (s * s) / (1 + s * s);
//!       [atan a, b * d]
//! sqrt: s = sqrt a; [s, b / (2 s)]
//! powf: v = a^p (powf); [v, b * (p * (v / a))]
//! ```
//!
//! The naive derivatives `1 - tanh^2 a` and `1 / (1 + a^2)` fail the rows `large_a` (the first
//! gives 0, the second overflows to 0).

use crate::error::{Error, fit, invalid, no_value, overflow};
use crate::scalar::Float;

/// `x / y` when the quotient is finite.
///
/// `1 / infinity` is 0, which is the overflow case of `1 / cosh(a)`.
fn quot<T: Float>(x: T, y: T) -> Result<T, Error> {
    let q = x / y;
    if q.is_finite() {
        Ok(q)
    } else {
        Err(overflow())
    }
}

/// A libm value that is finite.
fn real<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(overflow())
    }
}

/// `[value, derivative]`, or [`Error::NoValue`] when either part is not finite.
fn pair<T: Float>(value: T, deriv: T) -> Result<[T; 2], Error> {
    if value.is_finite() && deriv.is_finite() {
        Ok([value, deriv])
    } else {
        Err(overflow())
    }
}

/// The two coefficients of `x`, both finite.
fn coefficients<T: Float>(x: &[T; 2]) -> Result<(T, T), Error> {
    let [a, b] = *x;
    if a.is_valid() && b.is_valid() {
        Ok((a, b))
    } else {
        Err(invalid("x", "a coefficient is NaN or infinite"))
    }
}

/// `a > 0`, required where the real derivative does not exist otherwise.
fn positive<T: Float>(a: T) -> Result<(), Error> {
    if a > T::ZERO {
        Ok(())
    } else {
        Err(no_value(
            "the derivative does not exist or the power is not real",
        ))
    }
}

/// `b * d` with a checked product.
fn scale<T: Float>(b: T, d: T) -> Result<T, Error> {
    fit(b.checked_mul(d))
}

/// Sine of a dual number: `sin(a + b e) = sin(a) + (b cos(a)) e`.
///
/// Both coefficients of `x` are finite.
///
/// # Usage
///
/// Use for sine with a forward derivative; use [`dual_cos`] for cosine.
/// `x = [a, b]` has finite coefficients: `a` is an angle in radians and `b` is its tangent
/// seed. The output is `[sin(a), b cos(a)]`; seed with `b = 1` for the derivative itself.
/// Do not pass degrees or interpret the second output as an unscaled derivative.
///
/// # Errors
///
/// [`Error::InvalidInput`] `x` when either coefficient is NaN or infinite.
/// [`Error::NoValue`] when an intermediate value or output coefficient is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::dual_sin;
/// // Unit seed measures the slope at angle zero, in radians.
/// let [s, d] = dual_sin(&[0.0_f64, 1.0]).unwrap();
/// assert_eq!([s, d].map(f64::to_bits), [0.0_f64, 1.0].map(f64::to_bits));
/// ```
///
/// # See also
///
/// [`dual_cos`] evaluates cosine and its derivative; [`dual_tan`] evaluates tangent.
pub fn dual_sin<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error> {
    let (a, b) = coefficients(x)?;
    pair(a.sin(), scale(b, a.cos())?)
}

/// Cosine of a dual number: `cos(a + b e) = cos(a) - (b sin(a)) e`.
///
/// Both coefficients of `x` are finite.
///
/// # Usage
///
/// Use for cosine with a forward derivative; use [`dual_sin`] for sine.
/// `x = [a, b]` has finite coefficients: `a` is in radians and `b` is the tangent seed.
/// The second output is `-b sin(a)`, not the derivative alone unless `b = 1`.
/// Do not pass degrees; the derivative includes a minus sign.
///
/// # Errors
///
/// [`Error::InvalidInput`] `x` when either coefficient is NaN or infinite.
/// [`Error::NoValue`] when an intermediate value or output coefficient is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::dual_cos;
/// let [c, d] = dual_cos(&[0.0_f64, 1.0]).unwrap();
/// assert_eq!(c.to_bits(), 1.0_f64.to_bits());
/// // The derivative at zero can carry a negative zero sign.
/// assert_eq!(d.abs().to_bits(), 0.0_f64.to_bits());
/// ```
///
/// # See also
///
/// [`dual_sin`] evaluates sine; [`dual_cosh`] is the hyperbolic counterpart.
pub fn dual_cos<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error> {
    let (a, b) = coefficients(x)?;
    let slope = fit(scale(b, a.sin())?.checked_neg())?;
    pair(a.cos(), slope)
}

/// Tangent of a dual number: `tan(a + b e) = t + b (1 + t * t) e` with `t = tan(a)`.
///
/// Both coefficients of `x` are finite.
///
/// # Usage
///
/// Use for tangent with a forward derivative; use [`dual_atan`] for inverse tangent.
/// `x = [a, b]` has finite coefficients: `a` is in radians and `b` is the tangent seed.
/// Avoid poles of tangent: even a finite `tan(a)` can overflow when squared for the
/// slope `b (1 + tan(a)^2)`. Do not pass degrees.
///
/// # Errors
///
/// [`Error::InvalidInput`] `x` when either coefficient is NaN or infinite.
/// [`Error::NoValue`] when an intermediate value or output coefficient is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::dual_tan;
/// let [t, d] = dual_tan(&[0.0_f64, 1.0]).unwrap();
/// assert_eq!([t, d].map(f64::to_bits), [0.0_f64, 1.0].map(f64::to_bits));
/// ```
///
/// # See also
///
/// [`dual_atan`] evaluates inverse tangent; [`dual_sin`] and [`dual_cos`] give its numerator
/// and denominator functions with derivatives.
pub fn dual_tan<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error> {
    let (a, b) = coefficients(x)?;
    let t = real(a.tan())?;
    let slope = scale(b, fit(T::ONE.checked_add(fit(t.checked_mul(t))?))?)?;
    pair(t, slope)
}

/// Hyperbolic sine of a dual number: `sinh(a + b e) = sinh(a) + (b cosh(a)) e`.
///
/// Both coefficients of `x` are finite.
///
/// # Usage
///
/// Use for hyperbolic sine with a forward derivative; use [`dual_sin`] for circular sine.
/// `x = [a, b]` has finite coefficients: `a` is dimensionless and `b` is the tangent seed.
/// The output is `[sinh(a), b cosh(a)]`. Large `|a|` can overflow `sinh` or `cosh`,
/// even when the seed is zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] `x` when either coefficient is NaN or infinite.
/// [`Error::NoValue`] when an intermediate value or output coefficient is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::dual_sinh;
/// let [s, d] = dual_sinh(&[0.0_f64, 1.0]).unwrap();
/// assert_eq!([s, d].map(f64::to_bits), [0.0_f64, 1.0].map(f64::to_bits));
/// ```
///
/// # See also
///
/// [`dual_cosh`] evaluates hyperbolic cosine; [`dual_tanh`] evaluates their bounded ratio.
pub fn dual_sinh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error> {
    let (a, b) = coefficients(x)?;
    pair(real(a.sinh())?, scale(b, real(a.cosh())?)?)
}

/// Hyperbolic cosine of a dual number: `cosh(a + b e) = cosh(a) + (b sinh(a)) e`.
///
/// Both coefficients of `x` are finite.
///
/// # Usage
///
/// Use for hyperbolic cosine with a forward derivative; use [`dual_cos`] for circular cosine.
/// `x = [a, b]` has finite coefficients: `a` is dimensionless and `b` is the tangent seed.
/// The output is `[cosh(a), b sinh(a)]`. Unlike circular cosine, hyperbolic cosine
/// can overflow for large `|a|`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `x` when either coefficient is NaN or infinite.
/// [`Error::NoValue`] when an intermediate value or output coefficient is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::dual_cosh;
/// let [c, d] = dual_cosh(&[0.0_f64, 1.0]).unwrap();
/// assert_eq!([c, d].map(f64::to_bits), [1.0_f64, 0.0].map(f64::to_bits));
/// ```
///
/// # See also
///
/// [`dual_sinh`] evaluates hyperbolic sine; [`dual_tanh`] evaluates their bounded ratio.
pub fn dual_cosh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error> {
    let (a, b) = coefficients(x)?;
    pair(real(a.cosh())?, scale(b, real(a.sinh())?)?)
}

/// Hyperbolic tangent of a dual number: `tanh(a + b e) = tanh(a) + b (h * h) e`.
///
/// `h = 1 / cosh(a)`, and `h` is 0 when `cosh(a)` overflows. Both coefficients of `x` are
/// finite. This is `sech(a)^2`, not `1 - tanh(a)^2`.
///
/// # Usage
///
/// Use for hyperbolic tangent with a forward derivative; use [`dual_tan`] for circular tangent.
/// `x = [a, b]` has finite coefficients: `a` is dimensionless and `b` is the tangent seed.
/// The second output is `b sech(a)^2`. Do not reconstruct it as `b (1 - tanh(a)^2)`:
/// that loses small slopes at large `|a|`. Overflow of `cosh(a)` gives a zero slope factor.
///
/// # Errors
///
/// [`Error::InvalidInput`] `x` when either coefficient is NaN or infinite.
/// [`Error::NoValue`] when an intermediate value or output coefficient is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::dual_tanh;
/// let [h, d] = dual_tanh(&[0.0_f64, 1.0]).unwrap();
/// assert_eq!([h, d].map(f64::to_bits), [0.0_f64, 1.0].map(f64::to_bits));
/// ```
///
/// # See also
///
/// [`dual_sinh`] and [`dual_cosh`] evaluate the separate hyperbolic functions;
/// [`dual_tan`] is the circular counterpart.
pub fn dual_tanh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error> {
    let (a, b) = coefficients(x)?;
    let h = quot(T::ONE, a.cosh())?;
    pair(real(a.tanh())?, scale(b, fit(h.checked_mul(h))?)?)
}

/// Arc tangent of a dual number: `atan(a + b e) = atan(a) + (b d) e`.
///
/// For `|a| <= 1`, `d = 1 / (1 + a * a)`. For `|a| > 1`, `s = 1 / a` and
/// `d = (s * s) / (1 + s * s)`. Both coefficients of `x` are finite.
///
/// # Usage
///
/// Use for inverse tangent with a forward derivative; use [`dual_tan`] for tangent.
/// `x = [a, b]` has finite coefficients: `a` is a dimensionless ratio and `b` is its tangent
/// seed. The value is in radians; the second output is `b / (1 + a^2)`.
/// Do not square large `a` yourself: this function uses a reciprocal form to avoid overflow.
///
/// # Errors
///
/// [`Error::InvalidInput`] `x` when either coefficient is NaN or infinite.
/// [`Error::NoValue`] when an intermediate value or output coefficient is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::dual_atan;
/// let [angle, slope] = dual_atan(&[0.0_f64, 1.0]).unwrap();
/// assert_eq!([angle, slope].map(f64::to_bits), [0.0_f64, 1.0].map(f64::to_bits));
/// ```
///
/// # See also
///
/// [`dual_tan`] evaluates tangent; [`dual_sin`] evaluates sine with a derivative.
pub fn dual_atan<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error> {
    let (a, b) = coefficients(x)?;
    let d = if a.abs() <= T::ONE {
        quot(T::ONE, fit(T::ONE.checked_add(fit(a.checked_mul(a))?))?)?
    } else {
        let s = quot(T::ONE, a)?;
        let sq = fit(s.checked_mul(s))?;
        quot(sq, fit(T::ONE.checked_add(sq))?)?
    };
    pair(real(a.atan())?, scale(b, d)?)
}

/// Square root of a dual number: `sqrt(a + b e) = s + b / (2 s) e` with `s = sqrt(a)`.
///
/// `a` must be positive. Both coefficients of `x` are finite.
///
/// # Usage
///
/// Use for a square root with a forward derivative; use [`dual_powf`] for other real powers.
/// `x = [a, b]` has finite coefficients with `a > 0`; `b` is the tangent seed.
/// The value has square-root units if `a` carries units; the tangent scales by `1 / (2 sqrt(a))`.
/// Zero is rejected even with a zero seed; its square-root derivative is not defined.
///
/// # Errors
///
/// [`Error::InvalidInput`] `x` when either coefficient is NaN or infinite.
/// [`Error::NoValue`] when `a <= 0` or an intermediate value or output is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::dual_sqrt;
/// let [root, slope] = dual_sqrt(&[4.0_f64, 2.0]).unwrap();
/// assert_eq!([root, slope].map(f64::to_bits), [2.0_f64, 0.5].map(f64::to_bits));
/// ```
///
/// # See also
///
/// [`dual_powf`] evaluates general real powers; [`crate::mul`] can square a dual element.
pub fn dual_sqrt<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error> {
    let (a, b) = coefficients(x)?;
    positive(a)?;
    let s = real(a.sqrt())?;
    pair(s, quot(b, fit(T::TWO.checked_mul(s))?)?)
}

/// Real power of a dual number: `(a + b e)^p = v + b (p (v / a)) e` with `v = a^p`.
///
/// `a` must be positive and `p` must be finite. Both coefficients of `x` are finite.
///
/// # Usage
///
/// Use for a real power with a forward derivative; use [`dual_sqrt`] for a square root.
/// `x = [a, b]` has finite coefficients with `a > 0`; `b` is the tangent seed and `p` is finite
/// and dimensionless. Output units are input units raised to `p`, with the corresponding tangent.
/// Zero and negative `a` are rejected even for integer `p` or `p = 0`; use [`crate::mul`]
/// for products that must accept those bases.
///
/// # Errors
///
/// [`Error::InvalidInput`] `x` for a NaN or infinite coefficient, then `p` if nonfinite.
/// [`Error::NoValue`] when `a <= 0` or an intermediate value or output is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::dual_powf;
/// let [value, slope] = dual_powf(&[4.0_f64, 1.0], 2.0).unwrap();
/// assert_eq!([value, slope].map(f64::to_bits), [16.0_f64, 8.0].map(f64::to_bits));
/// ```
///
/// # See also
///
/// [`dual_sqrt`] specializes the square root; [`crate::powf`] uses a signature and caller output;
/// [`crate::mul`] multiplies dual elements without the positive-base restriction.
pub fn dual_powf<T: Float>(x: &[T; 2], p: T) -> Result<[T; 2], Error> {
    let (a, b) = coefficients(x)?;
    if !p.is_valid() {
        return Err(invalid("p", "must be finite"));
    }
    positive(a)?;
    let v = real(a.powf(p))?;
    let slope = scale(b, scale(p, quot(v, a)?)?)?;
    pair(v, slope)
}

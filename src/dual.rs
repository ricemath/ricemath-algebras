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
//! pub fn dual_asin<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_acos<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_asinh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_acosh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_atanh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_exp_m1<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
//! pub fn dual_ln_1p<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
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
//! asin/acos: r = sqrt((1-a)*(1+a)); [atan2(a,r),b/r] or [atan2(r,a),-b/r].
//! asinh: t=|a|, h=hypot(1,t); v=ln1p(t+t*(t/(1+h))); restore sign; derivative b/h.
//! acosh: u=a-1; v=ln1p(u+sqrt(u)*sqrt(a+1)); derivative (b/a)/sqrt((1-1/a)*(1+1/a)).
//! For asinh/acosh above 1/sqrt(eps), v=ln(|a|)+ln(2); acosh otherwise divides b by
//! sqrt(a-1)*sqrt(a+1). These branches avoid overflowing squares, sums and derivatives.
//! atanh: [atanh(a),(b/(1+|a|))/(1-|a|)]; exp_m1: [expm1(a),b*exp(a)];
//! ln_1p: [ln1p(a),b/(1+a)]. asin/acos/atanh require |a|<1; acosh a>1; ln_1p a>-1.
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
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Use for sine with a forward derivative; use [`dual_cos`] for cosine. `x = [a, b]` has finite coefficients: `a` is an angle in radians and `b` is its tangent seed. The output is `[sin(a), b cos(a)]`; seed with `b = 1` for the derivative  <<cut 85 chars by kit>>
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Use for sine with a forward derivative; use [`dual_cos`] for cosine. `x = [a, b]` has finite coefficients: `a` is an angle in radians and `b` is its tangent seed. The output is `[sin(a), b cos(a)]`; seed with `b = 1` for the derivative itself. Do not pass degrees or interpret the second output as an unscaled derivative.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Use for sine with a forward derivative; use [`dual_cos`] for cosine. `x = [a, b]` has finite coefficients: `a` is an angle in radians and `b` is its tangent seed. The output is `[sin(a), b cos(a)]`; seed with `b = 1` for the derivative itself. Do not pass degrees or interpret the second output as an unscaled derivative.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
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
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Use for cosine with a forward derivative; use [`dual_sin`] for sine. `x = [a, b]` has finite coefficients: `a` is in radians and `b` is the tangent seed. The second output is `-b sin(a)`, not the derivative alone unless `b = 1`. Do not  <<cut 51 chars by kit>>
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Use for cosine with a forward derivative; use [`dual_sin`] for sine. `x = [a, b]` has finite coefficients: `a` is in radians and `b` is the tangent seed. The second output is `-b sin(a)`, not the derivative alone unless `b = 1`. Do not pass degrees; the derivative includes a minus sign.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Use for cosine with a forward derivative; use [`dual_sin`] for sine. `x = [a, b]` has finite coefficients: `a` is in radians and `b` is the tangent seed. The second output is `-b sin(a)`, not the derivative alone unless `b = 1`. Do not pass degrees; the derivative includes a minus sign.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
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
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Use for tangent with a forward derivative; use [`dual_atan`] for inverse tangent. `x = [a, b]` has finite coefficients: `a` is in radians and `b` is the tangent seed. Avoid poles of tangent: even a finite `tan(a)` can overflow when squa <<cut 58 chars by kit>>
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Use for tangent with a forward derivative; use [`dual_atan`] for inverse tangent. `x = [a, b]` has finite coefficients: `a` is in radians and `b` is the tangent seed. Avoid poles of tangent: even a finite `tan(a)` can overflow when squared for the slope `b (1 + tan(a)^2)`. Do not pass degrees.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Use for tangent with a forward derivative; use [`dual_atan`] for inverse tangent. `x = [a, b]` has finite coefficients: `a` is in radians and `b` is the tangent seed. Avoid poles of tangent: even a finite `tan(a)` can overflow when squared for the slope `b (1 + tan(a)^2)`. Do not pass degrees.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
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
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Use for hyperbolic sine with a forward derivative; use [`dual_sin`] for circular sine. `x = [a, b]` has finite coefficients: `a` is dimensionless and `b` is the tangent seed. The output is `[sinh(a), b cosh(a)]`. Large `|a|` can overflo <<cut 47 chars by kit>>
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Use for hyperbolic sine with a forward derivative; use [`dual_sin`] for circular sine. `x = [a, b]` has finite coefficients: `a` is dimensionless and `b` is the tangent seed. The output is `[sinh(a), b cosh(a)]`. Large `|a|` can overflow `sinh` or `cosh`, even when the seed is zero.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Use for hyperbolic sine with a forward derivative; use [`dual_sin`] for circular sine. `x = [a, b]` has finite coefficients: `a` is dimensionless and `b` is the tangent seed. The output is `[sinh(a), b cosh(a)]`. Large `|a|` can overflow `sinh` or `cosh`, even when the seed is zero.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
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
/// use ricemath_algebras::dual_co
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 18439 bytes)

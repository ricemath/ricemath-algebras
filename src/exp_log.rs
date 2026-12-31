//! The exponential, the logarithm and the real power of an element of any signature.
//!
//! Status: implemented.
//!
//! Functions (signatures preserved; the spec file holds the formula, the
//! citations and the routes):
//!
//! ```text
//! pub fn exp<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn ln<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn powf<T: Float>(sig: &Signature, a: &[T], p: T, out: &mut [T]) -> Result<(), Error>
//! pub fn sin<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn cos<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn sinh<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn cosh<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error>
//! ```
//!
//! Every Cayley-Dickson algebra is quadratic: write `a = r + v` (`r = a_0`, `v` the other
//! coefficients); then `v^2 = -q` with `q = N(v) = sum_(i>=1) w_i v_i^2` (`Signature::weight`,
//! crate-internal), so the series of `exp` sums in closed form for every signature.
//!
//! Input rules (in argument order): `a` has `sig.dim()` finite coefficients
//! (`crate::error::check_element`); `p` is finite (`InvalidInput` `p`); `out` holds at least
//! `sig.dim()` values.
//!
//! Method (the fixtures and the tolerances follow it: keep it; `e` is a binary exponent and
//! `x.scale2(k)` is exact):
//!
//! ```text
//! exp: m = max_(i>=1) |v_i|
//!      m == 0: C = 1, S = 1
//!      else e = m.exponent(); u_i = v_i.scale2(-e); qs = sum_(i>=1) w_i u_i^2 (i ascending)
//!        qs > 0: t = qs.sqrt().scale2(e); C = cos t;  S = sin t / t
//!        qs < 0: t = (-qs).sqrt().scale2(e); C = cosh t; S = sinh t / t
//!        qs = 0: C = 1, S = 1                     (a null or nilpotent v: exp = e^r (1 + v))
//!      E = exp(r); out_0 = E * C; out_i = E * (S * v_i)
//! ln:  m = max_i |a_i|; m == 0 -> NoValue
//!      e = m.exponent(); b = a.scale2(-e) (r', v'); qs = sum_(i>=1) w_i v'_i^2; L = e * ln 2
//!      qs > 0: t = qs.sqrt(); out_0 = 0.5 * ln(r'^2 + qs) + L; f = atan2(t, r') / t
//!      qs < 0: t = (-qs).sqrt(); r' <= t -> NoValue (outside the cone r > |v|)
//!              out_0 = 0.5 * (ln(r' - t) + ln(r' + t)) + L; f = atanh(t / r') / t
//!      qs = 0: r' <= 0 -> NoValue; out_0 = ln r' + L; f = 1 / r'
//!      out_i = f * v'_i
//! powf: L = ln(a) (as above, its errors), then exp of (p * L_i) (as above)
//! A result that is not finite -> NoValue. ln 2 is the constant `core::f64::consts::LN_2`
//! through `T::from_f64`.
//! ```
//!
//! The naive forms fail fixture rows: `sin t / t` without the branch `qs = 0` gives NaN for the
//! dual numbers and for a null `v` (`*_null_v`, `dual_*`); `q` without the scaling overflows
//! (`*_huge_v`, `ln *_big`) or underflows (`ln *_small`); `0.5 ln(r^2 - t^2)` loses the digits of
//! `split_complex_near_null`. The principal value: for `qs > 0` the angle `atan2(t, r)` is in
//! `[0, pi]`; a negative real (`v = 0`, `r < 0`) is `NoValue` (no unique logarithm).

//! Separating even/odd powers gives element sin/cos: for q>0,
//! `(C,S)=(cosh(t),sinh(t)/t)`; for q<0, `(cos(t),sin(t)/t)`.
//! Element sinh/cosh exchange these branches. Accumulate qs as exp above;
//! `t=sqrt(abs(qs)).scale2(e)`. At qs=0 use C=S=1, giving `f(r)+f'(r)v`.
//! Order: evaluate f(r), f'(r), C,S, then `out_0=f(r)*C`, `out_i=f'(r)*(S*v_i)`.
//! Check each step; the derivatives of cos and cosh are -sin and sinh respectively.

use crate::error::{check_element, check_out, fit, invalid, no_value, overflow};
use crate::{Error, Float, MAX_DIM, Signature};

fn finite<T: Float>(x: T) -> Result<T, Error> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err(overflow())
    }
}

// Sum the vector norm in ascending basis order after exact binary scaling.
fn vector_norm<T: Float>(sig: &Signature, a: &[T], e: i32) -> Result<T, Error> {
    let mut q = T::ZERO;
    for (i, &x) in a.iter().enumerate().skip(1) {
        let u = finite(x.scale2(-e))?;
        let square = fit(u.checked_mul(u))?;
        let term = fit(T::from_sign(sig.weight(i)).checked_mul(square))?;
        q = fit(q.checked_add(term))?;
    }
    Ok(q)
}

// Compare the two sides of N(a) > 0 before cancellation in the vector sum.
// In a hyperbolic plane this is the same cone condition as r > sqrt(-q).
fn positive_norm<T: Float>(sig: &Signature, a: &[T], e: i32) -> Result<bool, Error> {
    let (mut positive, mut negative) = (T::ZERO, T::ZERO);
    for (i, &x) in a.iter().enumerate() {
        let u = finite(x.scale2(-e))?;
        let square = fit(u.checked_mul(u))?;
        match sig.weight(i) {
            1 => positive = fit(positive.checked_add(square))?,
            -1 => negative = fit(negative.checked_add(square))?,
            _ => {}
        }
    }
    Ok(positive > negative)
}
fn vector_factors<T: Float>(sig: &Signature, a: &[T], hyper: bool) -> Result<(T, T), Error> {
    let m = a
        .iter()
        .skip(1)
        .fold(T::ZERO, |m, x| if x.abs() > m { x.abs() } else { m });
    Ok(if m > T::ZERO {
        let e = m.exponent();
        let q = vector_norm(sig, a, e)?;
        if q == T::ZERO {
            (T::ONE, T::ONE)
        } else if (q > T::ZERO) == hyper {
            let t = finite(q.abs().sqrt().scale2(e))?;
            (finite(t.cos())?, finite(t.sin() / t)?)
        } else {
            let t = finite(q.abs().sqrt().scale2(e))?;
            (finite(t.cosh())?, finite(finite(t.sinh())? / t)?)
        }
    } else {
        (T::ONE, T::ONE)
    })
}
/// Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.
///
/// Computes `exp(r + v) = exp(r) (C + S v)` using the sign of `N(v)`.
///
/// `a` must have `sig.dim()` finite coefficients; `out` must hold that many values.
/// The vector norm is scaled before squaring, with `C = S = 1` for a null vector.
///
/// **Precision:** Arithmetic and libm use the caller type, rounding each step. **Range:** see Usage and Errors below. Citation: definition above; read: none; locator: missing.
/// # Usage
///
/// Use for an algebra exponential; use [`powf`] to raise an element to a real power.
/// `a` has exactly `sig.dim()` finite, dimensionless coefficients; `out` needs at least that many.
/// The same call handles elliptic, hyperbolic and null vector parts, including dual numbers.
/// Do not divide by the vector norm yourself: the null case uses `exp(r) (1 + v)`.
/// Large real or hyperbolic parts can overflow even with finite inputs.
///
/// # Errors
///
/// [`Error::InvalidInput`] for wrong-length `a` or a NaN or infinite coefficient,
/// then for `out` shorter than `sig.dim()`.
/// [`Error::NoValue`] for a nonfinite intermediate value or output coefficient.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::{Signature, exp};
/// let mut out = [0.0_f64; 2];
/// exp(&Signature::DUAL, &[0.0, 2.0], &mut out).unwrap();
/// assert_eq!(out.map(f64::to_bits), [1.0_f64, 2.0].map(f64::to_bits));
/// ```
///
/// # References
///
/// - Baez 2001, The octonions; locator missing; not read by us; for the see-also
/// - Schafer 1966, An Introduction to Nonassociative Algebras; locator missing; not read by us; for the see-also
/// - method: `docs/methods/exp_log.md#exp`
///
/// # See also
///
/// [`ln`] is the principal inverse on its domain; [`powf`] composes logarithm and exponential.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [exponential function](https://en.wikipedia.org/wiki/Exponential_function).
pub fn exp<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error> {
    check_element(sig, "a", a)?;
    check_out(out, sig.dim())?;
    let (c, s) = vector_factors(sig, a, true)?;
    let r = a.first().copied().ok_or_else(overflow)?;
    let scale = finite(r.exp())?;
    for (i, (&x, dst)) in a.iter().zip(out.iter_mut()).enumerate() {
        *dst = if i == 0 {
            fit(scale.checked_mul(c))?
        } else {
            fit(scale.checked_mul(fit(s.checked_mul(x))?))?
        };
    }
    Ok(())
}

/// Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.
///
/// Computes the principal logarithm of `a = r + v` using a scaled vector norm.
///
/// `a` must have `sig.dim()` finite coefficients; `out` must hold that many values.
/// Elliptic vectors use an angle in `[0, pi]`; hyperbolic vectors require `r > sqrt(-N(v))`.
/// Null vectors require `r > 0`, including purely real elements.
///
/// **Precision:** Arithmetic and libm use the caller type, rounding each step. The logarithm converts the binary64 `LN_2` constant to `T` before multiplication; this is not f64 evaluation. **Range:** see Usage and Errors below. Citation: definition above; read: none; locator: missing.
/// # Usage
///
/// Use for the principal logarithm; use [`powf`] for a real power directly.
/// `a = r + v` has exactly `sig.dim()` finite, dimensionless coefficients; `out` needs that many.
/// For `q = N(v) > 0`, the angle is in `[0, pi]` radians. For `q < 0`, require
/// `r > sqrt(-q)`; for `q = 0`, require `r > 0`.
/// Zero and negative real elements are rejected, including in complex signatures:
/// a direction for a negative real's logarithm is not chosen automatically.
///
/// # Errors
///
/// [`Error::InvalidInput`] for wrong-length `a` or a NaN or infinite coefficient,
/// then for `out` shorter than `sig.dim()`.
/// [`Error::NoValue`] for zero, negative real elements, `q < 0` outside the positive
/// logarithm cone, `q = 0` with `r <= 0`, or nonfinite intermediate values or outputs.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::{Signature, ln};
/// let mut out = [0.0_f64; 2];
/// ln(&Signature::DUAL, &[1.0, 2.0], &mut out).unwrap();
/// assert_eq!(out.map(f64::to_bits), [0.0_f64, 2.0].map(f64::to_bits));
/// ```
///
/// # References
///
/// - Baez 2001, The octonions; locator missing; not read by us; for the see-also
/// - Schafer 1966, An Introduction to Nonassociative Algebras; locator missing; not read by us; for the see-also
/// - method: `docs/methods/exp_log.md#ln`
///
/// # See also
///
/// [`exp`] maps a logarithm back to an element; [`powf`] scales this logarithm before exponentiating.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [logarithm](https://en.wikipedia.org/wiki/Logarithm).
pub fn ln<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error> {
    check_element(sig, "a", a)?;
    check_out(out, sig.dim())?;
    let m = a
        .iter()
        .fold(T::ZERO, |m, x| if x.abs() > m { x.abs() } else { m });
    if m <= T::ZERO {
        return Err(no_value("zero has no logarithm"));
    }
    let e = m.exponent();
    let r = finite(a.first().copied().ok_or_else(overflow)?.scale2(-e))?;
    let q = vector_norm(sig, a, e)?;
    let shift = fit(T::from_f64(f64::from(e)).checked_mul(T::from_f64(core::f64::consts::LN_2)))?;
    let (real, factor) = if q > T::ZERO {
        let t = finite(q.sqrt())?;
        let norm = fit(fit(r.checked_mul(r))?.checked_add(q))?;
        (
            fit(T::HALF.checked_mul(finite(norm.ln())?))?,
            finite(t.atan2(r) / t)?,
        )
    } else if q < T::ZERO {
        let t = finite(fit(q.checked_neg())?.sqrt())?;
        if r <= t || !positive_norm(sig, a, e)? {
            return Err(no_value("outside the logarithm cone"));
        }
        let minus = finite(fit(r.checked_sub(t))?.ln())?;
        let plus = finite(fit(r.checked_add(t))?.ln())?;
        let real = fit(T::HALF.checked_mul(fit(minus.checked_add(plus))?))?;
        (real, finite(finite(finite(t / r)?.atanh())? / t)?)
    } else {
        if r <= T::ZERO {
            return Err(no_value("a null vector requires a positive real part"));
        }
        (finite(r.ln())?, finite(T::ONE / r)?)
    };
    let real = fit(real.checked_add(shift))?;
    for (i, (&x, dst)) in a.iter().zip(out.iter_mut()).enumerate() {
        *dst = if i == 0 {
            real
        } else {
            fit(factor.checked_mul(finite(x.scale2(-e))?))?
        };
    }
    Ok(())
}

/// Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.
///
/// Computes the real power `exp(p * ln(a))` using the principal logarithm.
///
/// `a` must have `sig.dim()` finite coefficients, `p` must be finite, and `out`
/// must hold at least `sig.dim()` values. The domain is that of [`ln`], even for `p = 0`.
///
/// **Precision:** Arithmetic and libm use the caller type, rounding each step. The logarithm converts the binary64 `LN_2` constant to `T` before multiplication; this is not f64 evaluation. **Range:** see Usage and Errors below. Citation: definition above; read: none; locator: missing.
/// # Usage
///
/// Use for a real power defined through the principal logarithm; use [`crate::mul`]
/// for a direct square without logarithm domain restrictions.
/// `a` has exactly `sig.dim()` finite, dimensionless coefficients; `p` is finite and
/// dimensionless; `out` needs at least `sig.dim()` entries. The domain is that of [`ln`].
/// Even integer powers and `p = 0` reject zero, negative real bases, and elements
/// outside the logarithm cone. This is not unrestricted repeated multiplication.
///
/// # Errors
///
/// [`Error::InvalidInput`] for wrong-length `a` or a NaN or infinite coefficient,
/// then nonfinite `p`, then an `out` shorter than `sig.dim()`.
/// [`Error::NoValue`] for any [`ln`] domain error, or a nonfinite logarithm,
/// scaled logarithm, exponential intermediate value or output.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::{Signature, powf};
/// let mut out = [0.0_f64; 2];
/// powf(&Signature::DUAL, &[1.0, 2.0], 2.0, &mut out).unwrap();
/// assert_eq!(out.map(f64::to_bits), [1.0_f64, 4.0].map(f64::to_bits));
/// ```
///
/// # References
///
/// - Baez 2001, The octonions; locator missing; not read by us; for the see-also
/// - Schafer 1966, An Introduction to Nonassociative Algebras; locator missing; not read by us; for the see-also
/// - method: `docs/methods/exp_log.md#powf`
///
/// # See also
///
/// [`ln`] defines the principal domain; [`exp`] completes the power calculation;
/// [`crate::dual_powf`] returns a two-coefficient dual power directly;
/// [`crate::mul`] computes products without a logarithm.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [exponentiation](https://en.wikipedia.org/wiki/Exponentiation).
pub fn powf<T: Float>(sig: &Signature, a: &[T], p: T, out: &mut [T]) -> Result<(), Error> {
    check_element(sig, "a", a)?;
    if !p.is_valid() {
        return Err(invalid("p", "must be finite"));
    }
    check_out(out, sig.dim())?;
    let mut logarithm = [T::ZERO; MAX_DIM];
    let work = logarithm.get_mut(..sig.dim()).ok_or_else(overflow)?;
    ln(sig, a, work)?;
    for x in work.iter_mut() {
        *x = fit(p.checked_mul(*x))?;
    }
    exp(sig, work, out)
}
fn element_trig<T: Float>(
    sig: &Signature,
    a: &[T],
    out: &mut [T],
    hyper: bool,
    odd: bool,
) -> Result<(), Error> {
    check_element(sig, "a", a)?;
    check_out(out, sig.dim())?;
    let r = a.first().copied().ok_or_else(overflow)?;
    let (sr, cr) = if hyper {
        (finite(r.sinh())?, finite(r.cosh())?)
    } else {
        (finite(r.sin())?, finite(r.cos())?)
    };
    let (real, derivative) = if odd {
        (sr, cr)
    } else if hyper {
        (cr, sr)
    } else {
        (cr, fit(sr.checked_neg())?)
    };
    let (c, s) = vector_factors(sig, a, hyper)?;
    let (first, rest) = out.split_first_mut().ok_or_else(overflow)?;
    *first = fit(real.checked_mul(c))?;
    for (&x, dst) in a.iter().skip(1).zip(rest) {
        *dst = fit(derivative.checked_mul(fit(s.checked_mul(x))?))?;
    }
    Ok(())
}
/// Computes element `sin` using the quadratic relation and scaled norm.
/// **Precision:** Arithmetic and libm use the caller type, rounding each step. **Range:** see Usage and Errors below. Citation: definition above; read: none; locator: missing.
/// # Usage
/// Give `sig.dim()` finite inputs and at least that many output slots; trailing slots stay intact.
/// # Errors
/// Invalid `a`, then short `out`: [`Error::InvalidInput`]; nonfinite arithmetic: [`Error::NoValue`].
/// # Examples
/// A dual input `[r, v]` gives `[sin(r), cos(r)*v]`.
/// ```
/// use ricemath_algebras::{Signature, exp_log::sin};
/// let mut out = [0.0_f64; 2];
/// sin(&Signature::DUAL, &[0.0, 1.0], &mut out)?;
/// assert_eq!(out.map(f64::to_bits), [0.0_f64, 1.0].map(f64::to_bits));
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - Baez 2001, The octonions; locator missing; not read by us; for the see-also
/// - Schafer 1966, An Introduction to Nonassociative Algebras; locator missing; not read by us; for the see-also
/// - method: `docs/methods/exp_log.md#sin`
///
/// # See also
/// [`exp`] uses the same quadratic decomposition; null vectors use `f(r)+f'(r)v`.
pub fn sin<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error> {
    element_trig(sig, a, out, false, true)
}
/// Computes element `cos` using the quadratic relation and scaled norm.
/// **Precision:** Arithmetic and libm use the caller type, rounding each step. **Range:** see Usage and Errors below. Citation: definition above; read: none; locator: missing.
/// # Usage
/// Give `sig.dim()` finite inputs and at least that many output slots; trailing slots stay intact.
/// # Errors
/// Invalid `a`, then short `out`: [`Error::InvalidInput`]; nonfinite arithmetic: [`Error::NoValue`].
/// # Examples
/// A dual input `[r, v]` gives `[cos(r), -sin(r)*v]`.
/// ```
/// use ricemath_algebras::{Signature, exp_log::cos};
/// let mut out = [0.0_f64; 2];
/// cos(&Signature::DUAL, &[0.0, 1.0], &mut out)?;
/// assert_eq!(out.map(f64::to_bits), [1.0_f64, -0.0].map(f64::to_bits));
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - Baez 2001, The octonions; locator missing; not read by us; for the see-also
/// - Schafer 1966, An Introduction to Nonassociative Algebras; locator missing; not read by us; for the see-also
/// - method: `docs/methods/exp_log.md#cos`
///
/// # See also
/// [`exp`] uses the same quadratic decomposition; null vectors use `f(r)+f'(r)v`.
pub fn cos<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error> {
    element_trig(sig, a, out, false, false)
}
/// Computes element `sinh` using the quadratic relation and scaled norm.
/// **Precision:** Arithmetic and libm use the caller type, rounding each step. **Range:** see Usage and Errors below. Citation: definition above; read: none; locator: missing.
/// # Usage
/// Give `sig.dim()` finite inputs and at least that many output slots; trailing slots stay intact.
/// # Errors
/// Invalid `a`, then short `out`: [`Error::InvalidInput`]; nonfinite arithmetic: [`Error::NoValue`].
/// # Examples
/// A dual input `[r, v]` gives `[sinh(r), cosh(r)*v]`.
/// ```
/// use ricemath_algebras::{Signature, exp_log::sinh};
/// let mut out = [0.0_f64; 2];
/// sinh(&Signature::DUAL, &[0.0, 1.0], &mut out)?;
/// assert_eq!(out.map(f64::to_bits), [0.0_f64, 1.0].map(f64::to_bits));
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - Baez 2001, The octonions; locator missing; not read by us; for the see-also
/// - Schafer 1966, An Introduction to Nonassociative Algebras; locator missing; not read by us; for the see-also
/// - method: `docs/methods/exp_log.md#sinh`
///
/// # See also
/// [`exp`] uses the same quadratic decomposition; null vectors use `f(r)+f'(r)v`.
pub fn sinh<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error> {
    element_trig(sig, a, out, true, true)
}
/// Computes element `cosh` using the quadratic relation and scaled norm.
/// **Precision:** Arithmetic and libm use the caller type, rounding each step. **Range:** see Usage and Errors below. Citation: definition above; read: none; locator: missing.
/// # Usage
/// Give `sig.dim()` finite inputs and at least that many output slots; trailing slots stay intact.
/// # Errors
/// Invalid `a`, then short `out`: [`Error::InvalidInput`]; nonfinite arithmetic: [`Error::NoValue`].
/// # Examples
/// A dual input `[r, v]` gives `[cosh(r), sinh(r)*v]`.
/// ```
/// use ricemath_algebras::{Signature, exp_log::cosh};
/// let mut out = [0.0_f64; 2];
/// cosh(&Signature::DUAL, &[0.0, 1.0], &mut out)?;
/// assert_eq!(out.map(f64::to_bits), [1.0_f64, 0.0].map(f64::to_bits));
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - Baez 2001, The octonions; locator missing; not read by us; for the see-also
/// - Schafer 1966, An Introduction to Nonassociative Algebras; locator missing; not read by us; for the see-also
/// - method: `docs/methods/exp_log.md#cosh`
///
/// # See also
/// [`exp`] uses the same quadratic decomposition; null vectors use `f(r)+f'(r)v`.
pub fn cosh<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error> {
    element_trig(sig, a, out, true, false)
}

#[rustfmt::skip]
#[path = "generated/exp_log.rs"]
mod forms;
pub use forms::*;

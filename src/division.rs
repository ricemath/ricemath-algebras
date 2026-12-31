//! The inverse, the two quotients, the commutator, the associator and the Moufang defects.
//!
//! Status: implemented. Row `INVERSE-DIVISION-COMMUTATOR-ASSOCIATOR`; tests in
//! `tests/division.rs`, specification in `spec/division.yaml`.
//!
//! Functions (signatures preserved; the spec file holds the formula, the
//! citations and the routes):
//!
//! ```text
//! pub fn inverse<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn div_right<T: Float>(sig: &Signature, a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn div_left<T: Float>(sig: &Signature, a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn commutator<S: Scalar>(sig: &Signature, a: &[S], b: &[S], out: &mut [S]) -> Result<(), Error>
//! pub fn associator<S: Scalar>(sig: &Signature, a: &[S], b: &[S], c: &[S], out: &mut [S]) -> Result<(), Error>
//! ```
//!
//! Definitions: `inverse(a) = a* / N(a)` (two-sided in every Cayley-Dickson algebra);
//! `div_right(a, b) = a b^-1`; `div_left(a, b) = b^-1 a`; `commutator(a, b) = a b - b a`;
//! `associator(a, b, c) = (a b) c - a (b c)`.
//!
//! Input rules (in argument order): each element has `sig.dim()` coefficients and float
//! coefficients are finite (`crate::error::check_element`, names `a`, `b`, `c`); `out` holds at
//! least `sig.dim()` values (`crate::error::check_out`).
//!
//! Method (the fixtures and the tolerances follow it: keep it):
//!
//! ```text
//! inverse: m = max_i |a_i|; m == 0 -> NoValue ("the element is 0")
//!          e = m.exponent(); y_i = a_i.scale2(-e)          (exact: the norm cannot overflow)
//!          n = sum_i w_i y_i^2 (crate::cd::norm on y); n == 0 -> NoValue ("the norm is 0")
//!          out_0 = (y_0 / n).scale2(-e); out_i = (-y_i / n).scale2(-e) for i >= 1
//!          a result that is not finite -> NoValue
//! div_right: inverse of b into a stack array [T; MAX_DIM], then crate::cd::mul(a, inv)
//! div_left:  inverse of b, then crate::cd::mul(inv, a)
//! commutator: crate::cd::mul twice into stack arrays, then the checked differences
//! associator: (a b) c and a (b c) by crate::cd::mul into stack arrays, then the differences
//! ```
//!
//! The naive inverse `a* / N(a)` without the scaling fails the fixture rows `*_big` (the norm
//! overflows) and `*_small` (it underflows to 0). Exact `i64` rows exist for the commutator and
//! the associator; every intermediate overflow is `NoValue`.

use crate::cd;
use crate::error::{check_element, check_out, fit, no_value, overflow};
use crate::{Error, Float, MAX_DIM, Scalar, Signature};

/// Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.
///
/// The inverse `a* / N(a)`, computed with power-of-two scaling.
/// `a` has `sig.dim()` finite coefficients; `out` holds at least that many values.
///
/// **Precision:** Arithmetic and libm use the caller type, rounding each step. **Range:** see Usage and Errors below. Citation: definition above; read: none; locator: missing.
/// # Usage
///
/// Use it to invert one element of a division algebra or any element with nonzero norm; the result satisfies `a * out = 1`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `a` or short `out`, and [`Error::NoValue`]
/// for a zero element, zero norm or nonfinite intermediate or result.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, division::inverse};
/// let mut out = [0.0_f64; 2];
/// inverse(&Signature::COMPLEX, &[2.0, 0.0], &mut out).unwrap();
/// assert_eq!(out[0].to_bits(), 0.5_f64.to_bits());
/// ```
///
/// # References
///
/// - Baez 2001, The octonions; locator missing; not read by us; for the see-also
/// - Schafer 1966, An Introduction to Nonassociative Algebras; locator missing; not read by us; for the see-also
/// - method: `docs/methods/division.md#inverse`
///
/// # See also
///
/// [`div_right`] and [`div_left`] divide by an element; [`crate::norm`] gives `N(a)`.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [multiplicative inverse](https://en.wikipedia.org/wiki/Multiplicative_inverse).
pub fn inverse<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error> {
    check_element(sig, "a", a)?;
    check_out(out, sig.dim())?;
    let m = a
        .iter()
        .fold(T::ZERO, |m, v| if v.abs() > m { v.abs() } else { m });
    if m == T::ZERO {
        return Err(no_value("the element is 0"));
    }
    let e = -m.exponent();
    let mut scaled = [T::ZERO; MAX_DIM];
    let y = scaled.get_mut(..sig.dim()).ok_or_else(overflow)?;
    for (v, &ai) in y.iter_mut().zip(a) {
        *v = ai.scale2(e);
    }
    let n = cd::norm(sig, y)?;
    if n == T::ZERO {
        return Err(no_value("the norm is 0"));
    }
    for (i, (o, &v)) in out.iter_mut().zip(y.iter()).enumerate() {
        let v = if i == 0 { v } else { fit(v.checked_neg())? };
        let q = v / n;
        if !q.is_finite() {
            return Err(overflow());
        }
        let value = q.scale2(e);
        if !value.is_finite() {
            return Err(overflow());
        }
        *o = value;
    }
    Ok(())
}

/// Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.
///
/// The right quotient `a inverse(b)`.
/// `a` and `b` have `sig.dim()` finite coefficients; `out` holds at least that many values.
///
/// **Precision:** Arithmetic and libm use the caller type, rounding each step. **Range:** see Usage and Errors below. Citation: definition above; read: none; locator: missing.
/// # Usage
///
/// Use it to solve `x b = a` for `x`; the order of the factors matters in a noncommutative algebra.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `a`, `b` or `out`, checked in that order.
/// Returns [`Error::NoValue`] if inversion or a checked product fails.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, division::div_right};
/// let mut out = [0.0_f64];
/// div_right(&Signature::REAL, &[6.0], &[2.0], &mut out).unwrap();
/// assert_eq!(out[0].to_bits(), 3.0_f64.to_bits());
/// ```
///
/// # References
///
/// - method: `docs/methods/division.md#div_right`
///
/// # See also
///
/// [`div_left`] is the left quotient; [`inverse`] gives the inverse of `b`; [`crate::mul`] multiplies.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [division](https://en.wikipedia.org/wiki/Division_%28mathematics%29).
pub fn div_right<T: Float>(sig: &Signature, a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error> {
    check_element(sig, "a", a)?;
    check_element(sig, "b", b)?;
    check_out(out, sig.dim())?;
    let mut inv = [T::ZERO; MAX_DIM];
    let inv = inv.get_mut(..sig.dim()).ok_or_else(overflow)?;
    inverse(sig, b, inv)?;
    cd::mul(sig, a, inv, out)
}

/// Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.
///
/// The left quotient `inverse(b) a`.
/// `a` and `b` have `sig.dim()` finite coefficients; `out` holds at least that many values.
///
/// **Precision:** Arithmetic and libm use the caller type, rounding each step. **Range:** see Usage and Errors below. Citation: definition above; read: none; locator: missing.
/// # Usage
///
/// Use it to solve `b x = a` for `x`; the order of the factors matters in a noncommutative algebra.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `a`, `b` or `out`, checked in that order.
/// Returns [`Error::NoValue`] if inversion or a checked product fails.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, division::div_left};
/// let mut out = [0.0_f64];
/// div_left(&Signature::REAL, &[6.0], &[2.0], &mut out).unwrap();
/// assert_eq!(out[0].to_bits(), 3.0_f64.to_bits());
/// ```
///
/// # References
///
/// - method: `docs/methods/division.md#div_left`
///
/// # See also
///
/// [`div_right`] is the right quotient; [`inverse`] gives the inverse of `b`; [`crate::mul`] multiplies.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [division](https://en.wikipedia.org/wiki/Division_%28mathematics%29).
pub fn div_left<T: Float>(sig: &Signature, a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error> {
    check_element(sig, "a", a)?;
    check_element(sig, "b", b)?;
    check_out(out, sig.dim())?;
    let mut inv = [T::ZERO; MAX_DIM];
    let inv = inv.get_mut(..sig.dim()).ok_or_else(overflow)?;
    inverse(sig, b, inv)?;
    cd::mul(sig, inv, a, out)
}

/// Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.
///
/// The commutator `a b - b a`.
/// `a` and `b` have `sig.dim()` valid coefficients; `out` holds at least that many values.
///
/// **Precision:** Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion. **Range:** see Usage and Errors below. Citation: definition above; read: none; locator: missing.
/// # Usage
///
/// Use it to measure how far `a` and `b` are from commuting; the result is zero when they commute. It works with exact integers and floats.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `a`, `b` or `out`, checked in that order.
/// Returns [`Error::NoValue`] if a product, sum or difference overflows or is nonfinite.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, division::commutator};
/// let mut out = [0_i64; 4];
/// commutator(&Signature::QUATERNION, &[0, 1, 0, 0], &[0, 0, 1, 0], &mut out).unwrap();
/// assert_eq!(out, [0, 0, 0, 2]);
/// ```
///
/// # References
///
/// - method: `docs/methods/division.md#commutator`
///
/// # See also
///
/// [`associator`] measures failure of associativity; [`crate::mul`] is the product.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [commutator](https://en.wikipedia.org/wiki/Commutator).
pub fn commutator<S: Scalar>(
    sig: &Signature,
    a: &[S],
    b: &[S],
    out: &mut [S],
) -> Result<(), Error> {
    check_element(sig, "a", a)?;
    check_element(sig, "b", b)?;
    check_out(out, sig.dim())?;
    let (mut ab, mut ba) = ([S::ZERO; MAX_DIM], [S::ZERO; MAX_DIM]);
    cd::mul(sig, a, b, &mut ab)?;
    cd::mul(sig, b, a, &mut ba)?;
    for ((o, &x), &y) in out.iter_mut().take(sig.dim()).zip(&ab).zip(&ba) {
        *o = fit(x.checked_sub(y))?;
    }
    Ok(())
}

/// Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.
///
/// The associator `(a b) c - a (b c)`.
/// `a`, `b`, `c` have `sig.dim()` valid coefficients; `out` holds at least that many values.
///
/// **Precision:** Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion. **Range:** see Usage and Errors below. Citation: definition above; read: none; locator: missing.
/// # Usage
///
/// Use it to measure how far `a`, `b` and `c` are from associating; the result is zero when they associate. It works with exact integers and floats.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `a`, `b`, `c` or `out`, checked in that order.
/// Returns [`Error::NoValue`] if a product, sum or difference overflows or is nonfinite.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, division::associator};
/// let mut out = [1_i64; 4];
/// let a = [1, 2, 3, 4];
/// associator(&Signature::QUATERNION, &a, &a, &a, &mut out).unwrap();
/// assert_eq!(out, [0; 4]);
/// ```
///
/// # References
///
/// - method: `docs/methods/division.md#associator`
///
/// # See also
///
/// [`commutator`] measures failure of commutativity; [`crate::mul`] is the product.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [associator](https://en.wikipedia.org/wiki/Associator).
pub fn associator<S: Scalar>(
    sig: &Signature,
    a: &[S],
    b: &[S],
    c: &[S],
    out: &mut [S],
) -> Result<(), Error> {
    check_element(sig, "a", a)?;
    check_element(sig, "b", b)?;
    check_element(sig, "c", c)?;
    check_out(out, sig.dim())?;
    let (mut ab, mut bc) = ([S::ZERO; MAX_DIM], [S::ZERO; MAX_DIM]);
    let (mut left, mut right) = ([S::ZERO; MAX_DIM], [S::ZERO; MAX_DIM]);
    cd::mul(sig, a, b, &mut ab)?;
    cd::mul(sig, ab.get(..sig.dim()).ok_or_else(overflow)?, c, &mut left)?;
    cd::mul(sig, b, c, &mut bc)?;
    cd::mul(
        sig,
        a,
        bc.get(..sig.dim()).ok_or_else(overflow)?,
        &mut right,
    )?;
    for ((o, &x), &y) in out.iter_mut().take(sig.dim()).zip(&left).zip(&right) {
        *o = fit(x.checked_sub(y))?;
    }
    Ok(())
}

/// The product `a b` in a stack array.
fn product<S: Scalar>(sig: &Signature, a: &[S], b: &[S]) -> Result<[S; MAX_DIM], Error> {
    let mut p = [S::ZERO; MAX_DIM];
    cd::mul(sig, a, b, &mut p)?;
    Ok(p)
}

/// The first `sig.dim()` values of a stack array.
fn head<'a, S>(sig: &Signature, v: &'a [S; MAX_DIM]) -> Result<&'a [S], Error> {
    v.get(..sig.dim()).ok_or_else(overflow)
}

/// The two sides of a Moufang identity.
type Sides<S> = ([S; MAX_DIM], [S; MAX_DIM]);

/// A function that gives the two sides of a Moufang identity.
type SidesFn<S> = fn(&Signature, &[S], &[S], &[S]) -> Result<Sides<S>, Error>;

/// Checks the three elements and `out`, then writes `left - right` into `out`.
fn defect<S: Scalar>(
    sig: &Signature,
    (x, y, z): (&[S], &[S], &[S]),
    out: &mut [S],
    sides: SidesFn<S>,
) -> Result<(), Error> {
    check_element(sig, "x", x)?;
    check_element(sig, "y", y)?;
    check_element(sig, "z", z)?;
    check_out(out, sig.dim())?;
    let (l, r) = sides(sig, x, y, z)?;
    for ((o, &a), &b) in out.iter_mut().take(sig.dim()).zip(&l).zip(&r) {
        *o = fit(a.checked_sub(b))?;
    }
    Ok(())
}

/// The left Moufang defect `z (x (z y)) - ((z x) z) y`.
/// `x`, `y`, `z` have `sig.dim()` valid coefficients; `out` holds at least that many values.
///
/// **Precision:** Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion. **Range:** see Usage and Errors below. Citation: definition above; read: none; locator: missing.
/// # Usage
///
/// Use it to measure how far three elements are from the left Moufang identity; the result is zero in every alternative algebra. It works with exact integers and floats.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `x`, `y`, `z` or `out`, checked in that order.
/// Returns [`Error::NoValue`] if a product or difference overflows or is nonfinite.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, division::moufang_left};
/// let mut out = [1_i64; 4];
/// let a = [1, 2, 3, 4];
/// moufang_left(&Signature::QUATERNION, &a, &a, &a, &mut out).unwrap();
/// assert_eq!(out, [0; 4]);
/// ```
///
/// # References
///
/// - method: `docs/methods/division.md#moufang_left`
///
/// # See also
///
/// [`moufang_right`] and [`moufang_middle`] are the other two identities; [`associator`] measures associativity.
pub fn moufang_left<S: Scalar>(
    sig: &Signature,
    x: &[S],
    y: &[S],
    z: &[S],
    out: &mut [S],
) -> Result<(), Error> {
    defect(sig, (x, y, z), out, |sig, x, y, z| {
        let zy = product(sig, z, y)?;
        let xzy = product(sig, x, head(sig, &zy)?)?;
        let left = product(sig, z, head(sig, &xzy)?)?;
        let zx = product(sig, z, x)?;
        let zxz = product(sig, head(sig, &zx)?, z)?;
        let right = product(sig, head(sig, &zxz)?, y)?;
        Ok((left, right))
    })
}

/// The right Moufang defect `x (z (y z)) - ((x z) y) z`.
/// `x`, `y`, `z` have `sig.dim()` valid coefficients; `out` holds at least that many values.
///
/// **Precision:** Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion. **Range:** see Usage and Errors below. Citation: definition above; read: none; locator: missing.
/// # Usage
///
/// Use it to measure how far three elements are from the right Moufang identity; the result is zero in every alternative algebra. It works with exact integers and floats.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `x`, `y`, `z` or `out`, checked in that order.
/// Returns [`Error::NoValue`] if a product or difference overflows or is nonfinite.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, division::moufang_right};
/// let mut out = [1_i64; 4];
/// let a = [1, 2, 3, 4];
/// moufang_right(&Signature::QUATERNION, &a, &a, &a, &mut out).unwrap();
/// assert_eq!(out, [0; 4]);
/// ```
///
/// # References
///
/// - method: `docs/methods/division.md#moufang_right`
///
/// # See also
///
/// [`moufang_left`] and [`moufang_middle`] are the other two identities; [`associator`] measures associativity.
pub fn moufang_right<S: Scalar>(
    sig: &Signature,
    x: &[S],
    y: &[S],
    z: &[S],
    out: &mut [S],
) -> Result<(), Error> {
    defect(sig, (x, y, z), out, |sig, x, y, z| {
        let yz = product(sig, y, z)?;
        let zyz = product(sig, z, head(sig, &yz)?)?;
        let left = product(sig, x, head(sig, &zyz)?)?;
        let xz = product(sig, x, z)?;
        let xzy = product(sig, head(sig, &xz)?, y)?;
        let right = product(sig, head(sig, &xzy)?, z)?;
        Ok((left, right))
    })
}

/// The middle Moufang defect `(z x) (y z) - (z (x y)) z`.
/// `x`, `y`, `z` have `sig.dim()` valid coefficients; `out` holds at least that many values.
///
/// **Precision:** Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion. **Range:** see Usage and Errors below. Citation: definition above; read: none; locator: missing.
/// # Usage
///
/// Use it to measure how far three elements are from the middle Moufang identity; the result is zero in every alternative algebra. It works with exact integers and floats.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `x`, `y`, `z` or `out`, checked in that order.
/// Returns [`Error::NoValue`] if a product or difference overflows or is nonfinite.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, division::moufang_middle};
/// let mut out = [1_i64; 4];
/// let a = [1, 2, 3, 4];
/// moufang_middle(&Signature::QUATERNION, &a, &a, &a, &mut out).unwrap();
/// assert_eq!(out, [0; 4]);
/// ```
///
/// # References
///
/// - method: `docs/methods/division.md#moufang_middle`
///
/// # See also
///
/// [`moufang_left`] and [`moufang_right`] are the other two identities; [`associator`] measures associativity.
pub fn moufang_middle<S: Scalar>(
    sig: &Signature,
    x: &[S],
    y: &[S],
    z: &[S],
    out: &mut [S],
) -> Result<(), Error> {
    defect(sig, (x, y, z), out, |sig, x, y, z| {
        let zx = product(sig, z, x)?;
        let yz = product(sig, y, z)?;
        let left = product(sig, head(sig, &zx)?, head(sig, &yz)?)?;
        let xy = product(sig, x, y)?;
        let zxy = product(sig, z, head(sig, &xy)?)?;
        let right = product(sig, head(sig, &zxy)?, z)?;
        Ok((left, right))
    })
}

/// The exact two-sided inverse `conj(a) / norm(a)`.
/// **Precision:** Exact checked arithmetic in the coefficient field.
/// **Range:** An unrepresentable intermediate or result returns `NoValue`.
/// Citation: mathematical definitions; read: none; locator: missing.
/// # Usage
/// Use rational or quadratic coefficients in any signature. Beyond alternative algebras,
/// multiplication by an inverse need not solve an arbitrary linear division equation.
/// # Errors
/// Checks `a`, then `out`; returns [`Error::InvalidInput`] for invalid lengths or coefficients.
/// Returns [`Error::NoValue`] for zero norm or an unrepresentable intermediate or result.
/// # Examples
/// ```
/// use ricemath_algebras::{Fraction, Scalar, Signature, division::inverse_exact};
/// let mut out = [Fraction::ZERO];
/// inverse_exact(&Signature::REAL, &[ricemath_algebras::exact::fraction(2, 3)?], &mut out)?;
/// assert_eq!(out[0], ricemath_algebras::exact::fraction(3, 2)?);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - Baez 2001, The octonions; locator missing; not read by us; for the see-also
/// - Schafer 1966, An Introduction to Nonassociative Algebras; locator missing; not read by us; for the see-also
/// - method: `docs/methods/division.md#inverse_exact`
///
/// # See also
/// [`div_right_exact`], [`div_left_exact`], [`crate::Exact`].
pub fn inverse_exact<S: crate::ExactScalar>(
    sig: &Signature,
    a: &[S],
    out: &mut [S],
) -> Result<(), Error> {
    crate::exact_scalar::check_exact(sig, "a", a)?;
    check_out(out, sig.dim())?;
    let norm = crate::exact_scalar::norm_exact(sig, a)?;
    if norm == S::exact_zero() {
        return Err(crate::exact_scalar::zero_norm());
    }
    // Divide before negating: a minimum signed numerator can have a fitting inverse.
    for (i, (value, dest)) in a.iter().zip(out.iter_mut()).enumerate() {
        let value = fit(value.exact_div(&norm))?;
        *dest = if i == 0 {
            value
        } else {
            fit(value.exact_neg())?
        };
    }
    Ok(())
}

/// The exact right quotient `a inverse(b)`.
/// **Precision:** Exact checked arithmetic in the coefficient field.
/// **Range:** An unrepresentable intermediate or result returns `NoValue`.
/// Citation: mathematical definitions; read: none; locator: missing.
/// # Usage
/// Preserve the factor order for noncommutative algebras. In nonalternative algebras
/// this formula does not promise that multiplying the quotient by `b` recovers `a`.
/// # Errors
/// Checks `a`, `b`, then `out`. Returns `InvalidInput` for invalid inputs and `NoValue`
/// for zero divisor norm or an unrepresentable intermediate/result.
/// # Examples
/// ```
/// use ricemath_algebras::{Fraction, Scalar, Signature, division::div_right_exact};
/// let mut out = [Fraction::ZERO];
/// div_right_exact(&Signature::REAL, &[ricemath_algebras::exact::fraction(3, 1)?], &[ricemath_algebras::exact::fraction(2, 1)?], &mut out)?;
/// assert_eq!(out[0], ricemath_algebras::exact::fraction(3, 2)?);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - same as `div_right`; see the sources of that function
///
/// # See also
/// [`div_left_exact`], [`inverse_exact`].
pub fn div_right_exact<S: crate::Exact>(
    sig: &Signature,
    a: &[S],
    b: &[S],
    out: &mut [S],
) -> Result<(), Error> {
    check_element(sig, "a", a)?;
    check_element(sig, "b", b)?;
    check_out(out, sig.dim())?;
    let mut inv = [S::ZERO; MAX_DIM];
    let inv = inv.get_mut(..sig.dim()).ok_or_else(overflow)?;
    inverse_exact(sig, b, inv)?;
    cd::mul(sig, a, inv, out)
}

/// The exact left quotient `inverse(b) a`.
/// **Precision:** Exact checked arithmetic in the coefficient field.
/// **Range:** An unrepresentable intermediate or result returns `NoValue`.
/// Citation: mathematical definitions; read: none; locator: missing.
/// # Usage
/// Use this order when the divisor acts on the left. In nonalternative algebras
/// the formula does not promise to solve every left multiplication equation.
/// # Errors
/// Checks `a`, `b`, then `out`. Returns `InvalidInput` for invalid inputs and `NoValue`
/// for zero divisor norm or an unrepresentable intermediate/result.
/// # Examples
/// ```
/// use ricemath_algebras::{Fraction, Scalar, Signature, division::div_left_exact};
/// let mut out = [Fraction::ZERO];
/// div_left_exact(&Signature::REAL, &[ricemath_algebras::exact::fraction(3, 1)?], &[ricemath_algebras::exact::fraction(2, 1)?], &mut out)?;
/// assert_eq!(out[0], ricemath_algebras::exact::fraction(3, 2)?);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - same as `div_left`; see the sources of that function
///
/// # See also
/// [`div_right_exact`], [`inverse_exact`].
pub fn div_left_exact<S: crate::Exact>(
    sig: &Signature,
    a: &[S],
    b: &[S],
    out: &mut [S],
) -> Result<(), Error> {
    check_element(sig, "a", a)?;
    check_element(sig, "b", b)?;
    check_out(out, sig.dim())?;
    let mut inv = [S::ZERO; MAX_DIM];
    let inv = inv.get_mut(..sig.dim()).ok_or_else(overflow)?;
    inverse_exact(sig, b, inv)?;
    cd::mul(sig, inv, a, out)
}

#[rustfmt::skip]
#[path = "generated/division.rs"]
mod forms;
pub use forms::*;

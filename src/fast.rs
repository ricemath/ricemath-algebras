//! Products with fewer multiplications for the quaternions, the octonions and the split
//! octonions. The results equal [`crate::cd::mul`] in exact arithmetic; in `f32` and `f64` the
//! rounding error is larger (see below).
//!
//! Method (derived here; citation: none, read: none, locator: missing). The product of the
//! doubling is `(a, b)(c, d) = (a c + g d* b, d a + b c*)`, with `g` the gamma of the top
//! level (rule of [`crate::cd::basis_product`]). A complex product uses 3 multiplications
//! (`k1 = c (a + b)`, `k2 = a (d - c)`, `k3 = b (c + d)`, `re = k1 - k3`, `im = k1 + k2`), so a
//! quaternion product uses 12 instead of 16, and an octonion or a split octonion product uses
//! 4 quaternion products, 48 instead of 64.
//!
//! **Rounding:** the sums before the multiplications make the rounding error larger than that of
//! [`crate::cd::mul`] (the error of one component grows with the largest coefficient product,
//! not with the component itself). Every operation is checked: a partial sum can overflow
//! although the result of `mul` does not.
//!
//! ```
//! use ricemath_algebras::{Signature, cd, fast};
//! let (a, b) = ([1_i64, 2, 3, 4], [5_i64, 6, 7, 8]);
//! let (mut x, mut y) = ([0_i64; 4], [0_i64; 4]);
//! fast::quaternion_mul(&a, &b, &mut x).unwrap();
//! cd::mul(&Signature::QUATERNION, &a, &b, &mut y).unwrap();
//! assert_eq!(x, y);
//! ```

use crate::error::{Error, check_element, check_out, fit};
use crate::scalar::Scalar;
use crate::signature::Signature;

fn add<S: Scalar>(a: S, b: S) -> Result<S, Error> {
    fit(a.checked_add(b))
}
fn sub<S: Scalar>(a: S, b: S) -> Result<S, Error> {
    fit(a.checked_sub(b))
}
fn mulc<S: Scalar>(a: S, b: S) -> Result<S, Error> {
    fit(a.checked_mul(b))
}
fn neg<S: Scalar>(a: S) -> Result<S, Error> {
    fit(a.checked_neg())
}

type Q<S> = [S; 4];

/// Complex product with 3 multiplications.
fn cm<S: Scalar>(x: [S; 2], y: [S; 2]) -> Result<[S; 2], Error> {
    let [a, b] = x;
    let [c, d] = y;
    let k1 = mulc(c, add(a, b)?)?;
    let k2 = mulc(a, sub(d, c)?)?;
    let k3 = mulc(b, add(c, d)?)?;
    Ok([sub(k1, k3)?, add(k1, k2)?])
}

fn cconj<S: Scalar>(x: [S; 2]) -> Result<[S; 2], Error> {
    let [a, b] = x;
    Ok([a, neg(b)?])
}

fn cadd<S: Scalar>(x: [S; 2], y: [S; 2], minus: bool) -> Result<[S; 2], Error> {
    let [a, b] = x;
    let [c, d] = y;
    if minus {
        Ok([sub(a, c)?, sub(b, d)?])
    } else {
        Ok([add(a, c)?, add(b, d)?])
    }
}

/// Quaternion product with 12 multiplications (the double of the complex numbers, g = -1).
fn qm<S: Scalar>(a: Q<S>, b: Q<S>) -> Result<Q<S>, Error> {
    let [a0, a1, a2, a3] = a;
    let [c0, c1, c2, c3] = b;
    let (x, y, z, w) = ([a0, a1], [a2, a3], [c0, c1], [c2, c3]);
    let lo = cadd(cm(x, z)?, cm(cconj(w)?, y)?, true)?;
    let hi = cadd(cm(w, x)?, cm(y, cconj(z)?)?, false)?;
    let [l0, l1] = lo;
    let [h0, h1] = hi;
    Ok([l0, l1, h0, h1])
}

fn qconj<S: Scalar>(a: Q<S>) -> Result<Q<S>, Error> {
    let [a0, a1, a2, a3] = a;
    Ok([a0, neg(a1)?, neg(a2)?, neg(a3)?])
}

fn qadd<S: Scalar>(x: Q<S>, y: Q<S>, minus: bool) -> Result<Q<S>, Error> {
    let [x0, x1, x2, x3] = x;
    let [y0, y1, y2, y3] = y;
    let f: fn(S, S) -> Result<S, Error> = if minus { sub } else { add };
    Ok([f(x0, y0)?, f(x1, y1)?, f(x2, y2)?, f(x3, y3)?])
}

/// The two quaternion halves of an element of 8 coefficients (or the first of 4).
fn halves<S: Scalar>(v: &[S]) -> (Q<S>, Q<S>) {
    let mut lo = [S::ZERO; 4];
    let mut hi = [S::ZERO; 4];
    for (o, &x) in lo.iter_mut().zip(v) {
        *o = x;
    }
    for (o, &x) in hi.iter_mut().zip(v.iter().skip(4)) {
        *o = x;
    }
    (lo, hi)
}

/// The product `out = a b` of two quaternions (4 coefficients each) with 12 multiplications.
///
/// **Precision:** checked arithmetic in the caller type; larger rounding error than
/// [`crate::cd::mul`]. **Range:** a partial sum may overflow where `mul` does not.
///
/// # Usage
///
/// Pass two 4-coefficient elements in the [`Signature::QUATERNION`] convention and
/// an output slice with at least 4 entries. Choose this method when its rounding and
/// intermediate overflow behavior suit the calculation.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::{Signature, cd, fast};
/// let a = [1_i64; 4];
/// let b = [2_i64; 4];
/// let (mut out, mut reference) = ([0_i64; 4], [0_i64; 4]);
/// fast::quaternion_mul(&a, &b, &mut out).unwrap();
/// cd::mul(&Signature::QUATERNION, &a, &b, &mut reference).unwrap();
/// assert_eq!(out, reference);
/// ```
///
/// # References
///
/// - method: `docs/methods/fast.md#quaternion_mul`
///
/// # See also
///
/// [`crate::cd::mul`], [`Signature::QUATERNION`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for a wrong length, a NaN or infinite coefficient or a short `out`;
/// [`Error::NoValue`] for an overflow or a non-finite value.
pub fn quaternion_mul<S: Scalar>(a: &[S], b: &[S], out: &mut [S]) -> Result<(), Error> {
    let sig = Signature::QUATERNION;
    check_element(&sig, "a", a)?;
    check_element(&sig, "b", b)?;
    check_out(out, 4)?;
    let (x, _) = halves(a);
    let (y, _) = halves(b);
    for (o, v) in out.iter_mut().zip(qm(x, y)?) {
        *o = v;
    }
    Ok(())
}

fn double_mul<S: Scalar>(
    sig: &Signature,
    g: i8,
    a: &[S],
    b: &[S],
    out: &mut [S],
) -> Result<(), Error> {
    check_element(sig, "a", a)?;
    check_element(sig, "b", b)?;
    check_out(out, 8)?;
    let ((a_lo, a_hi), (c_lo, c_hi)) = (halves(a), halves(b));
    let lo = qadd(qm(a_lo, c_lo)?, qm(qconj(c_hi)?, a_hi)?, g < 0)?;
    let hi = qadd(qm(c_hi, a_lo)?, qm(a_hi, qconj(c_lo)?)?, false)?;
    for (o, v) in out.iter_mut().zip(lo.into_iter().chain(hi)) {
        *o = v;
    }
    Ok(())
}

/// The product `out = a b` of two octonions (8 coefficients each) with 48 multiplications.
///
/// **Precision:** checked arithmetic in the caller type; larger rounding error than
/// [`crate::cd::mul`]. **Range:** a partial sum may overflow where `mul` does not.
///
/// # Usage
///
/// Pass two 8-coefficient elements in the [`Signature::OCTONION`] convention and
/// an output slice with at least 8 entries. Choose this method when its rounding and
/// intermediate overflow behavior suit the calculation.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::{Signature, cd, fast};
/// let a = [1_i64; 8];
/// let b = [2_i64; 8];
/// let (mut out, mut reference) = ([0_i64; 8], [0_i64; 8]);
/// fast::octonion_mul(&a, &b, &mut out).unwrap();
/// cd::mul(&Signature::OCTONION, &a, &b, &mut reference).unwrap();
/// assert_eq!(out, reference);
/// ```
///
/// # References
///
/// - method: `docs/methods/fast.md#octonion_mul`
///
/// # See also
///
/// [`crate::cd::mul`], [`Signature::OCTONION`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for a wrong length, a NaN or infinite coefficient or a short `out`;
/// [`Error::NoValue`] for an overflow or a non-finite value.
pub fn octonion_mul<S: Scalar>(a: &[S], b: &[S], out: &mut [S]) -> Result<(), Error> {
    double_mul(&Signature::OCTONION, -1, a, b, out)
}

/// The product `out = a b` of two split octonions (8 coefficients each) with 48
/// multiplications.
///
/// **Precision:** checked arithmetic in the caller type; larger rounding error than
/// [`crate::cd::mul`]. **Range:** a partial sum may overflow where `mul` does not.
///
/// # Usage
///
/// Pass two 8-coefficient elements in the [`Signature::SPLIT_OCTONION`] convention and
/// an output slice with at least 8 entries. Choose this method when its rounding and
/// intermediate overflow behavior suit the calculation.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::{Signature, cd, fast};
/// let a = [1_i64; 8];
/// let b = [2_i64; 8];
/// let (mut out, mut reference) = ([0_i64; 8], [0_i64; 8]);
/// fast::split_octonion_mul(&a, &b, &mut out).unwrap();
/// cd::mul(&Signature::SPLIT_OCTONION, &a, &b, &mut reference).unwrap();
/// assert_eq!(out, reference);
/// ```
///
/// # References
///
/// - method: `docs/methods/fast.md#split_octonion_mul`
///
/// # See also
///
/// [`crate::cd::mul`], [`Signature::SPLIT_OCTONION`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for a wrong length, a NaN or infinite coefficient or a short `out`;
/// [`Error::NoValue`] for an overflow or a non-finite value.
pub fn split_octonion_mul<S: Scalar>(a: &[S], b: &[S], out: &mut [S]) -> Result<(), Error> {
    double_mul(&Signature::SPLIT_OCTONION, 1, a, b, out)
}

//! Exact coefficients that need not be `Copy`: the trait [`ExactScalar`] and the functions
//! `mul_exact`, `conj_exact`, `norm_exact`, `associator_exact` and `inverse_exact`.
//!
//! The tests are in `tests/big.rs`, and the specification is in `spec/big.yaml`. The module allocates nothing: working arrays are `[S; MAX_DIM]` built with
//! `core::array::from_fn`, so it is part of the default build. [`crate::Scalar`] is unchanged
//! (it needs `Copy`); `BigRatio` (feature `exact`) implements this trait.

use crate::error::{check_out, fit, invalid, no_value, overflow};
use crate::{Error, Fraction, MAX_DIM, Scalar, Signature, Surd};
use core::fmt::Debug;

pub use crate::division::inverse_exact;

/// An exact coefficient field with checked operations and `Clone` (not `Copy`).
/// Implemented by `i64`, [`Fraction`], [`Surd`] and `BigRatio`. For `i64` a quotient exists only
/// when the division is exact.
pub trait ExactScalar: Clone + Debug + PartialEq {
    /// The value 0.
    fn exact_zero() -> Self;
    /// The value 1.
    fn exact_one() -> Self;
    /// `self + o`, or `None` when it does not fit.
    fn exact_add(&self, o: &Self) -> Option<Self>;
    /// `self - o`, or `None` when it does not fit.
    fn exact_sub(&self, o: &Self) -> Option<Self>;
    /// `self * o`, or `None` when it does not fit.
    fn exact_mul(&self, o: &Self) -> Option<Self>;
    /// `-self`, or `None` when it does not fit.
    fn exact_neg(&self) -> Option<Self>;
    /// `self / o`, or `None` for a zero divisor, an inexact `i64` quotient or a range failure.
    fn exact_div(&self, o: &Self) -> Option<Self>;
    /// True for a valid coefficient (a valid radicand for [`Surd`]).
    fn exact_valid(&self) -> bool {
        true
    }
}

impl ExactScalar for i64 {
    fn exact_zero() -> Self {
        0
    }
    fn exact_one() -> Self {
        1
    }
    fn exact_add(&self, o: &Self) -> Option<Self> {
        self.checked_add(*o)
    }
    fn exact_sub(&self, o: &Self) -> Option<Self> {
        self.checked_sub(*o)
    }
    fn exact_mul(&self, o: &Self) -> Option<Self> {
        self.checked_mul(*o)
    }
    fn exact_neg(&self) -> Option<Self> {
        self.checked_neg()
    }
    fn exact_div(&self, o: &Self) -> Option<Self> {
        if *o == 0 || self.checked_rem(*o)? != 0 {
            return None;
        }
        self.checked_div(*o)
    }
}

impl ExactScalar for Fraction {
    fn exact_zero() -> Self {
        Self::ZERO
    }
    fn exact_one() -> Self {
        Self::ONE
    }
    fn exact_add(&self, o: &Self) -> Option<Self> {
        Scalar::checked_add(*self, *o)
    }
    fn exact_sub(&self, o: &Self) -> Option<Self> {
        Scalar::checked_sub(*self, *o)
    }
    fn exact_mul(&self, o: &Self) -> Option<Self> {
        Scalar::checked_mul(*self, *o)
    }
    fn exact_neg(&self) -> Option<Self> {
        Scalar::checked_neg(*self)
    }
    fn exact_div(&self, o: &Self) -> Option<Self> {
        crate::Exact::checked_div(*self, *o)
    }
}

impl<const D: i32> ExactScalar for Surd<D> {
    fn exact_zero() -> Self {
        Self::ZERO
    }
    fn exact_one() -> Self {
        Self::ONE
    }
    fn exact_add(&self, o: &Self) -> Option<Self> {
        Scalar::checked_add(*self, *o)
    }
    fn exact_sub(&self, o: &Self) -> Option<Self> {
        Scalar::checked_sub(*self, *o)
    }
    fn exact_mul(&self, o: &Self) -> Option<Self> {
        Scalar::checked_mul(*self, *o)
    }
    fn exact_neg(&self) -> Option<Self> {
        Scalar::checked_neg(*self)
    }
    fn exact_div(&self, o: &Self) -> Option<Self> {
        crate::Exact::checked_div(*self, *o)
    }
    fn exact_valid(&self) -> bool {
        Scalar::is_valid(*self)
    }
}

/// Checks an input element: its length is `sig.dim()` and every coefficient is valid.
pub(crate) fn check_exact<S: ExactScalar>(
    sig: &Signature,
    name: &'static str,
    x: &[S],
) -> Result<(), Error> {
    if x.len() != sig.dim() {
        return Err(invalid(
            name,
            "the length must be the dimension of the signature",
        ));
    }
    if x.iter().all(ExactScalar::exact_valid) {
        Ok(())
    } else {
        Err(invalid(name, "a coefficient is NaN or infinite"))
    }
}

/// A zeroed working array.
pub(crate) fn zeros<S: ExactScalar>() -> [S; MAX_DIM] {
    core::array::from_fn(|_| S::exact_zero())
}

fn add_signed<S: ExactScalar>(acc: &S, s: i8, v: &S) -> Result<S, Error> {
    match s {
        1 => fit(acc.exact_add(v)),
        -1 => fit(acc.exact_sub(v)),
        _ => Ok(acc.clone()),
    }
}

fn product_into<S: ExactScalar>(
    sig: &Signature,
    a: &[S],
    b: &[S],
    out: &mut [S],
) -> Result<(), Error> {
    let mut acc: [S; MAX_DIM] = zeros();
    for (i, ai) in a.iter().enumerate() {
        for (j, bj) in b.iter().enumerate() {
            let s = crate::cd::sign(sig, i, j);
            if s == 0 {
                continue;
            }
            let p = fit(ai.exact_mul(bj))?;
            if let Some(slot) = acc.get_mut(i ^ j) {
                *slot = add_signed(slot, s, &p)?;
            }
        }
    }
    for (o, v) in out.iter_mut().zip(acc) {
        *o = v;
    }
    Ok(())
}

/// The product `out = a b` in the algebra of `sig`, for a coefficient type that is not `Copy`.
/// **Precision:** Exact checked arithmetic in the coefficient field. **Range:** an unrepresentable
/// intermediate or result returns `NoValue`; `BigRatio` never overflows. Citation: definition of
/// the Cayley-Dickson product; read: none; locator: missing.
/// # Usage
/// Same double sum as [`crate::mul`]; use it with `BigRatio` for long exact calculations.
/// # Errors
/// `InvalidInput` for a wrong length, invalid coefficient or short `out` (order `a`, `b`, `out`);
/// `NoValue` when a checked step fails.
/// # Examples
/// ```
/// use ricemath_algebras::{Fraction, Signature, exact_scalar::{ExactScalar, mul_exact}};
/// let h = ricemath_algebras::exact::fraction(1, 2)?;
/// let mut out = [Fraction::exact_zero(), Fraction::exact_zero()];
/// mul_exact(&Signature::COMPLEX, &[h, h], &[h, h], &mut out)?;
/// assert_eq!(out, [ricemath_algebras::exact::fraction(0, 1)?, ricemath_algebras::exact::fraction(1, 2)?]);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # See also
/// [`conj_exact`], [`norm_exact`], [`associator_exact`], [`inverse_exact`].
pub fn mul_exact<S: ExactScalar>(
    sig: &Signature,
    a: &[S],
    b: &[S],
    out: &mut [S],
) -> Result<(), Error> {
    check_exact(sig, "a", a)?;
    check_exact(sig, "b", b)?;
    check_out(out, sig.dim())?;
    product_into(sig, a, b, out)
}

/// The conjugate `out = a*`: the real coefficient is kept, the others change sign.
/// **Precision:** Exact checked arithmetic. **Range:** a negation that does not fit returns
/// `NoValue`. Citation: definition; read: none; locator: missing.
/// # Usage
/// Same rule as [`crate::conj`] for non-`Copy` exact coefficients.
/// # Errors
/// `InvalidInput` for wrong-length or invalid `a` or a short `out`; `NoValue` when a negation fails.
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, exact_scalar::conj_exact};
/// let mut out = [0_i64; 2];
/// conj_exact(&Signature::COMPLEX, &[3_i64, 4], &mut out)?;
/// assert_eq!(out, [3, -4]);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # See also
/// [`mul_exact`], [`norm_exact`].
pub fn conj_exact<S: ExactScalar>(sig: &Signature, a: &[S], out: &mut [S]) -> Result<(), Error> {
    check_exact(sig, "a", a)?;
    check_out(out, sig.dim())?;
    for (i, (o, v)) in out.iter_mut().zip(a).enumerate() {
        *o = if i == 0 {
            v.clone()
        } else {
            fit(v.exact_neg())?
        };
    }
    Ok(())
}

/// The norm `N(a) = sum_i w_i a_i^2`, with the weights of [`crate::norm`].
/// **Precision:** Exact checked arithmetic. **Range:** an overflow returns `NoValue`.
/// Citation: definition; read: none; locator: missing.
/// # Usage
/// Same quantity as [`crate::norm`] for non-`Copy` exact coefficients.
/// # Errors
/// `InvalidInput` for wrong-length or invalid `a`; `NoValue` when a step fails.
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, exact_scalar::norm_exact};
/// assert_eq!(norm_exact(&Signature::QUATERNION, &[1_i64, 2, 3, 4])?, 30);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # See also
/// [`conj_exact`], [`inverse_exact`].
pub fn norm_exact<S: ExactScalar>(sig: &Signature, a: &[S]) -> Result<S, Error> {
    check_exact(sig, "a", a)?;
    let mut acc = S::exact_zero();
    for (i, v) in a.iter().enumerate() {
        let w = sig.weight(i);
        if w != 0 {
            let sq = fit(v.exact_mul(v))?;
            acc = add_signed(&acc, w, &sq)?;
        }
    }
    Ok(acc)
}

/// The associator `(a b) c - a (b c)`.
/// **Precision:** Exact checked arithmetic. **Range:** an overflow returns `NoValue`.
/// Citation: definition; read: none; locator: missing.
/// # Usage
/// Zero in every associative algebra; same rule as [`crate::associator`].
/// # Errors
/// `InvalidInput` for a wrong-length or invalid `a`, `b`, `c` (that order) or a short `out`;
/// `NoValue` when a step fails.
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, exact_scalar::associator_exact};
/// let mut out = [0_i64; 2];
/// associator_exact(&Signature::COMPLEX, &[1_i64, 2], &[3, 4], &[5, 6], &mut out)?;
/// assert_eq!(out, [0, 0]);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # See also
/// [`mul_exact`].
pub fn associator_exact<S: ExactScalar>(
    sig: &Signature,
    a: &[S],
    b: &[S],
    c: &[S],
    out: &mut [S],
) -> Result<(), Error> {
    check_exact(sig, "a", a)?;
    check_exact(sig, "b", b)?;
    check_exact(sig, "c", c)?;
    check_out(out, sig.dim())?;
    let n = sig.dim();
    let (mut ab, mut bc, mut l, mut r): ([S; MAX_DIM], [S; MAX_DIM], [S; MAX_DIM], [S; MAX_DIM]) =
        (zeros(), zeros(), zeros(), zeros());
    let ab = ab.get_mut(..n).ok_or_else(overflow)?;
    let bc = bc.get_mut(..n).ok_or_else(overflow)?;
    let l = l.get_mut(..n).ok_or_else(overflow)?;
    let r = r.get_mut(..n).ok_or_else(overflow)?;
    product_into(sig, a, b, ab)?;
    product_into(sig, ab, c, l)?;
    product_into(sig, b, c, bc)?;
    product_into(sig, a, bc, r)?;
    for ((o, x), y) in out.iter_mut().zip(l.iter()).zip(r.iter()) {
        *o = fit(x.exact_sub(y))?;
    }
    Ok(())
}

/// The error of a zero norm.
pub(crate) fn zero_norm() -> Error {
    no_value("the norm is zero")
}

#[rustfmt::skip]
#[path = "generated/exact_scalar.rs"]
mod forms;
pub use forms::*;

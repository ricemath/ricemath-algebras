//! Reduced rational and quadratic coefficients, derived from their defining equations.
//!
//! No allocation or floating-point approximation is used. Arithmetic returns `None` if
//! a checked intermediate or the canonical result cannot fit. Citation: definitions;
//! read: none; locator: missing. See `spec/exact.yaml` and `tests/exact.rs`.

use core::cmp::Ordering;

use crate::error::{fit, invalid, overflow};
use crate::scalar::private::Sealed;
use crate::{Error, Scalar};

/// The shared exact fraction type of the number crate (`num_core`), exported from this crate.
/// A fraction is always reduced, its denominator is above zero and zero is `0/1`.
pub use num_core::Fraction;

/// The former name of [`Fraction`].
///
/// Code that names it still builds, with a deprecation warning:
/// ```
/// let old: ricemath_algebras::exact::Ratio = ricemath_algebras::exact::fraction(1, 2)?;
/// let new: ricemath_algebras::Fraction = old;
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// The warning is real: with `deny(deprecated)` the same code does not build.
/// ```compile_fail
/// #![deny(deprecated)]
/// let _old: Option<ricemath_algebras::exact::Ratio> = None;
/// ```
#[deprecated(
    since = "0.2.0",
    note = "use `Fraction`, the shared type of the number crate"
)]
pub type Ratio = Fraction;

/// Construct a reduced fraction with the error rules of this library.
/// # Usage
/// Supply an integer numerator and a nonzero denominator.
/// # Errors
/// Returns `InvalidInput` for zero denominator; `NoValue` if normalization does not fit.
/// # Examples
/// ```
/// use ricemath_algebras::exact::fraction;
/// assert_eq!(fraction(2, 4)?, fraction(1, 2)?);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/exact.md#fraction`
///
/// # See also
/// [`Fraction::new`], [`fraction_inverse`].
pub fn fraction(numerator: i128, denominator: i128) -> Result<Fraction, Error> {
    if denominator == 0 {
        return Err(invalid("denominator", "must be nonzero"));
    }
    fit(Fraction::new(numerator, denominator))
}

/// The reciprocal of a nonzero fraction, with the error rules of this library.
/// # Usage
/// Invert an exact coefficient.
/// # Errors
/// Returns `NoValue` for zero or a reciprocal outside the representation.
/// # Examples
/// ```
/// use ricemath_algebras::exact::{fraction, fraction_inverse};
/// assert_eq!(fraction_inverse(fraction(2, 3)?)?, fraction(3, 2)?);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/exact.md#fraction_inverse`
///
/// # See also
/// [`Fraction::recip`].
pub fn fraction_inverse(x: Fraction) -> Result<Fraction, Error> {
    fit(x.recip())
}

impl Sealed for Fraction {}
impl Scalar for Fraction {
    const ZERO: Self = Fraction::ZERO;
    const ONE: Self = Fraction::ONE;
    fn checked_add(self, o: Self) -> Option<Self> {
        Fraction::checked_add(self, o)
    }
    fn checked_sub(self, o: Self) -> Option<Self> {
        Fraction::checked_sub(self, o)
    }
    fn checked_mul(self, o: Self) -> Option<Self> {
        Fraction::checked_mul(self, o)
    }
    fn checked_neg(self) -> Option<Self> {
        Fraction::checked_neg(self)
    }
    fn is_valid(self) -> bool {
        true
    }
    fn from_sign(v: i8) -> Self {
        Fraction::from_int(i128::from(v))
    }
}

/// A sealed exact coefficient field with checked division.
/// Implemented by [`Fraction`] and [`Surd`], independently of floating-point arithmetic.
pub trait Exact: Scalar + crate::ExactScalar {
    /// Divide by `other`; `None` means zero divisor or an unrepresentable intermediate/result.
    fn checked_div(self, other: Self) -> Option<Self>;
}

impl Exact for Fraction {
    fn checked_div(self, other: Self) -> Option<Self> {
        Fraction::checked_div(self, other)
    }
}

/// The exact quadratic number `a + b sqrt(D)` with rational components.
/// `D` is a square-free signed 32-bit integer other than zero or one. Negative
/// radicands are allowed; real sign is available only for positive radicands.
/// The default is zero. For an invalid radicand, even trait constants fail `is_valid`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Surd<const D: i32> {
    a: Fraction,
    b: Fraction,
}

fn valid_radicand(d: i32) -> bool {
    if d == 0 || d == 1 {
        return false;
    }
    let mut n = i64::from(d).unsigned_abs();
    let mut p = 2;
    while p <= n / p {
        if n % p == 0 {
            n /= p;
            if n % p == 0 {
                return false;
            }
        }
        p += if p == 2 { 1 } else { 2 };
    }
    true
}

impl<const D: i32> Surd<D> {
    /// Construct `a + b sqrt(D)` after checking that `D` is square-free.
    /// # Usage
    /// Use rational coefficients; negative square-free radicands are accepted.
    /// # Errors
    /// Returns `InvalidInput` for zero, one or a radicand with a square factor.
    /// # Examples
    /// ```
    /// use ricemath_algebras::{Fraction, Scalar, Surd};
    /// let _ = Surd::<2>::new(Fraction::ONE, Fraction::ONE)?;
    /// # Ok::<(), ricemath_algebras::Error>(())
    /// ```
    /// # References
    ///
    /// - method: `docs/methods/exact.md#surdnew`
    ///
    /// # See also
    /// [`Surd::coefficients`], [`Surd::inverse`].
    pub fn new(a: Fraction, b: Fraction) -> Result<Self, Error> {
        if !valid_radicand(D) {
            return Err(invalid("D", "must be square-free and neither zero nor one"));
        }
        Ok(Self { a, b })
    }

    /// Return `(a, b)` in `a + b sqrt(D)`.
    /// # Usage
    /// Inspect the two reduced rational coefficients.
    /// # Examples
    /// ```
    /// use ricemath_algebras::{Fraction, Scalar, Surd};
    /// assert_eq!(Surd::<2>::default().coefficients(), (Fraction::ZERO, Fraction::ZERO));
    /// ```
    /// # References
    ///
    /// - method: `docs/methods/exact.md#surdcoefficients`
    ///
    /// # See also
    /// [`Surd::new`].
    #[must_use]
    pub const fn coefficients(self) -> (Fraction, Fraction) {
        (self.a, self.b)
    }

    /// Compute `(a - b sqrt(D)) / (a*a - D*b*b)`.
    /// # Usage
    /// Invert a nonzero quadratic coefficient exactly.
    /// # Errors
    /// Returns `NoValue` for zero, invalid radicand or an unrepresentable intermediate/result.
    /// # Examples
    /// ```
    /// use ricemath_algebras::{Fraction, Scalar, Surd};
    /// let x = Surd::<2>::new(Fraction::ONE, Fraction::ONE)?;
    /// assert_eq!(x.checked_mul(x.inverse()?), Some(Surd::<2>::ONE));
    /// # Ok::<(), ricemath_algebras::Error>(())
    /// ```
    /// # References
    ///
    /// - method: `docs/methods/exact.md#surdinverse`
    ///
    /// # See also
    /// [`Exact::checked_div`].
    pub fn inverse(self) -> Result<Self, Error> {
        fit(Exact::checked_div(Self::ONE, self))
    }

    /// Exact real sign: -1, 0 or 1, without squaring in `i128` or using a float.
    /// # Usage
    /// Compare against zero when `D > 0`. Bounded wide products compare `a*a` with `D*b*b`.
    /// # Errors
    /// Returns `InvalidInput` for a nonpositive or invalid radicand.
    /// # Examples
    /// ```
    /// use ricemath_algebras::{Fraction, Scalar, Surd};
    /// assert_eq!(Surd::<2>::new(Fraction::ONE, Fraction::ONE)?.sign()?, 1);
    /// # Ok::<(), ricemath_algebras::Error>(())
    /// ```
    /// # References
    ///
    /// - method: `docs/methods/exact.md#surdsign`
    ///
    /// # See also
    /// [`Surd::coefficients`].
    pub fn sign(self) -> Result<i8, Error> {
        if D <= 0 || !self.is_valid() {
            return Err(invalid(
                "D",
                "sign requires a positive square-free radicand",
            ));
        }
        let sa = self.a.numer().signum();
        let sb = self.b.numer().signum();
        let sign = if sa == 0 {
            sb
        } else if sb == 0 || sa == sb {
            sa
        } else {
            let a = self.a.numer().unsigned_abs();
            let b = self.b.numer().unsigned_abs();
            let c = self.a.denom().unsigned_abs();
            let d = self.b.denom().unsigned_abs();
            let lhs = wide_product(&[a, a, d, d])?;
            let rhs = wide_product(&[b, b, c, c, D.unsigned_abs().into()])?;
            match lhs.iter().rev().cmp(rhs.iter().rev()) {
                Ordering::Greater => sa,
                Ordering::Less => sb,
                Ordering::Equal => 0,
            }
        };
        i8::try_from(sign).map_err(|_| overflow())
    }
}

// Eighteen base-2^32 limbs hold four 128-bit factors and one 32-bit radicand.
// Multiplication uses u64: one limb product plus a limb plus carry fits exactly.
fn wide_product(factors: &[u128]) -> Result<[u32; 18], Error> {
    let mut out = [0_u32; 18];
    *out.first_mut().ok_or_else(overflow)? = 1;
    for &factor in factors {
        let mut next = [0_u32; 18];
        let bytes = factor.to_le_bytes();
        for (j, chunk) in bytes.chunks_exact(4).enumerate() {
            let digit = u32::from_le_bytes(chunk.try_into().map_err(|_| overflow())?);
            let mut carry = 0_u64;
            for (i, &v) in out.iter().enumerate().take(18 - j) {
                let cell = next.get_mut(i + j).ok_or_else(overflow)?;
                let sum = u64::from(v) * u64::from(digit) + u64::from(*cell) + carry;
                *cell = u32::try_from(sum & u64::from(u32::MAX)).map_err(|_| overflow())?;
                carry = sum >> 32;
            }
            if carry != 0 {
                return Err(overflow());
            }
        }
        out = next;
    }
    Ok(out)
}

impl<const D: i32> Sealed for Surd<D> {}
impl<const D: i32> Scalar for Surd<D> {
    const ZERO: Self = Self {
        a: Fraction::ZERO,
        b: Fraction::ZERO,
    };
    const ONE: Self = Self {
        a: Fraction::ONE,
        b: Fraction::ZERO,
    };
    fn checked_add(self, o: Self) -> Option<Self> {
        if !self.is_valid() {
            return None;
        }
        Some(Self {
            a: self.a.checked_add(o.a)?,
            b: self.b.checked_add(o.b)?,
        })
    }
    fn checked_sub(self, o: Self) -> Option<Self> {
        if !self.is_valid() {
            return None;
        }
        Some(Self {
            a: self.a.checked_sub(o.a)?,
            b: self.b.checked_sub(o.b)?,
        })
    }
    fn checked_mul(self, o: Self) -> Option<Self> {
        if !self.is_valid() {
            return None;
        }
        let d = Fraction::from_int(i128::from(D));
        Some(Self {
            a: self
                .a
                .checked_mul(o.a)?
                .checked_add(self.b.checked_mul(o.b)?.checked_mul(d)?)?,
            b: self
                .a
                .checked_mul(o.b)?
                .checked_add(self.b.checked_mul(o.a)?)?,
        })
    }
    fn checked_neg(self) -> Option<Self> {
        if !self.is_valid() {
            return None;
        }
        Some(Self {
            a: self.a.checked_neg()?,
            b: self.b.checked_neg()?,
        })
    }
    fn is_valid(self) -> bool {
        valid_radicand(D)
    }
    fn from_sign(v: i8) -> Self {
        Self {
            a: Fraction::from_sign(v),
            b: Fraction::ZERO,
        }
    }
}
impl<const D: i32> Exact for Surd<D> {
    fn checked_div(self, other: Self) -> Option<Self> {
        if !self.is_valid() {
            return None;
        }
        let d = Fraction::from_int(i128::from(D));
        let norm = other
            .a
            .checked_mul(other.a)?
            .checked_sub(other.b.checked_mul(other.b)?.checked_mul(d)?)?;
        let a = self
            .a
            .checked_mul(other.a)?
            .checked_sub(self.b.checked_mul(other.b)?.checked_mul(d)?)?;
        let b = self
            .b
            .checked_mul(other.a)?
            .checked_sub(self.a.checked_mul(other.b)?)?;
        Some(Self {
            a: a.checked_div(norm)?,
            b: b.checked_div(norm)?,
        })
    }
}

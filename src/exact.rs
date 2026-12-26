//! Reduced rational and quadratic coefficients, derived from their defining equations.
//!
//! No allocation or floating-point approximation is used. Arithmetic returns `None` if
//! a checked intermediate or the canonical result cannot fit. Citation: definitions;
//! read: none; locator: missing. See `spec/exact.yaml` and `tests/exact.rs`.

use core::cmp::Ordering;

use crate::error::{fit, invalid, overflow};
use crate::scalar::private::Sealed;
use crate::{Error, Scalar};

/// A reduced fraction with an `i128` numerator and a strictly positive `i128` denominator.
/// Private fields preserve normalization; the default value is zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ratio {
    num: i128,
    den: i128,
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

impl Default for Ratio {
    fn default() -> Self {
        Self::ZERO
    }
}

impl Ratio {
    /// Construct a reduced fraction, including when either argument is `i128::MIN`.
    /// # Usage
    /// Supply an integer numerator and a nonzero denominator.
    /// # Errors
    /// Returns `InvalidInput` for zero denominator; `NoValue` if normalization does not fit.
    /// # Examples
    /// ```
    /// use ricemath_algebras::Ratio;
    /// assert_eq!(Ratio::new(2, 4)?, Ratio::new(1, 2)?);
    /// # Ok::<(), ricemath_algebras::Error>(())
    /// ```
    /// # References
    ///
    /// - method: `docs/methods/exact.md#rationew`
    ///
    /// # See also
    /// [`Ratio::numerator`], [`Ratio::denominator`].
    pub fn new(numerator: i128, denominator: i128) -> Result<Self, Error> {
        if denominator == 0 {
            return Err(invalid("denominator", "must be nonzero"));
        }
        fit(Self::from_parts(
            numerator.unsigned_abs(),
            denominator.unsigned_abs(),
            (numerator < 0) != (denominator < 0),
        ))
    }

    fn from_parts(num: u128, den: u128, negative: bool) -> Option<Self> {
        if den == 0 {
            return None;
        }
        let g = gcd(num, den);
        let magnitude = num.checked_div(g)?;
        let den = i128::try_from(den.checked_div(g)?).ok()?;
        let num = if negative {
            if magnitude == i128::MIN.unsigned_abs() {
                i128::MIN
            } else {
                i128::try_from(magnitude).ok()?.checked_neg()?
            }
        } else {
            i128::try_from(magnitude).ok()?
        };
        Some(Self { num, den })
    }

    /// The reduced numerator.
    /// # Usage
    /// Inspect the signed integer part of the canonical fraction.
    /// # Examples
    /// ```
    /// assert_eq!(ricemath_algebras::Ratio::new(2, 4)?.numerator(), 1);
    /// # Ok::<(), ricemath_algebras::Error>(())
    /// ```
    /// # References
    ///
    /// - method: `docs/methods/exact.md#rationumerator`
    ///
    /// # See also
    /// [`Ratio::denominator`].
    #[must_use]
    pub const fn numerator(self) -> i128 {
        self.num
    }

    /// The positive reduced denominator.
    /// # Usage
    /// Inspect the canonical denominator, which is one for zero.
    /// # Examples
    /// ```
    /// assert_eq!(ricemath_algebras::Ratio::new(2, 4)?.denominator(), 2);
    /// # Ok::<(), ricemath_algebras::Error>(())
    /// ```
    /// # References
    ///
    /// - method: `docs/methods/exact.md#ratiodenominator`
    ///
    /// # See also
    /// [`Ratio::numerator`].
    #[must_use]
    pub const fn denominator(self) -> i128 {
        self.den
    }

    /// The reciprocal of a nonzero fraction.
    /// # Usage
    /// Invert an exact coefficient.
    /// # Errors
    /// Returns `NoValue` for zero or a reciprocal outside the representation.
    /// # Examples
    /// ```
    /// use ricemath_algebras::Ratio;
    /// assert_eq!(Ratio::new(2, 3)?.inverse()?, Ratio::new(3, 2)?);
    /// # Ok::<(), ricemath_algebras::Error>(())
    /// ```
    /// # References
    ///
    /// - method: `docs/methods/exact.md#ratioinverse`
    ///
    /// # See also
    /// [`Exact::checked_div`].
    pub fn inverse(self) -> Result<Self, Error> {
        fit(Self::ONE.checked_div(self))
    }

    fn sum(self, other: Self, subtract: bool) -> Option<Self> {
        let g = gcd(self.den.unsigned_abs(), other.den.unsigned_abs());
        let left = self
            .num
            .unsigned_abs()
            .checked_mul(other.den.unsigned_abs() / g)?;
        let right = other
            .num
            .unsigned_abs()
            .checked_mul(self.den.unsigned_abs() / g)?;
        let left_negative = self.num < 0;
        let right_negative = (other.num < 0) != subtract;
        let (num, negative) = if left_negative == right_negative {
            (left.checked_add(right)?, left_negative)
        } else if left >= right {
            (left - right, left_negative)
        } else {
            (right - left, right_negative)
        };
        // A common numerator factor of g cancels before the denominator product.
        let cancel = gcd(num, g);
        let den = (self.den.unsigned_abs() / g).checked_mul(other.den.unsigned_abs() / cancel)?;
        Self::from_parts(num / cancel, den, negative)
    }

    fn product(self, other: Self, divide: bool) -> Option<Self> {
        let (mut a, mut b) = (self.num.unsigned_abs(), self.den.unsigned_abs());
        let (mut c, mut d) = (other.num.unsigned_abs(), other.den.unsigned_abs());
        if divide {
            core::mem::swap(&mut c, &mut d);
        }
        if d == 0 {
            return None;
        }
        let g = gcd(a, d);
        a /= g;
        d /= g;
        let g = gcd(c, b);
        c /= g;
        b /= g;
        Self::from_parts(
            a.checked_mul(c)?,
            b.checked_mul(d)?,
            (self.num < 0) != (other.num < 0),
        )
    }
}

impl Sealed for Ratio {}
impl Scalar for Ratio {
    const ZERO: Self = Self { num: 0, den: 1 };
    const ONE: Self = Self { num: 1, den: 1 };
    fn checked_add(self, o: Self) -> Option<Self> {
        self.sum(o, false)
    }
    fn checked_sub(self, o: Self) -> Option<Self> {
        self.sum(o, true)
    }
    fn checked_mul(self, o: Self) -> Option<Self> {
        self.product(o, false)
    }
    fn checked_neg(self) -> Option<Self> {
        Some(Self {
            num: self.num.checked_neg()?,
            den: self.den,
        })
    }
    fn is_valid(self) -> bool {
        true
    }
    fn from_sign(v: i8) -> Self {
        Self {
            num: i128::from(v),
            den: 1,
        }
    }
}

/// A sealed exact coefficient field with checked division.
/// Implemented by [`Ratio`] and [`Surd`], independently of floating-point arithmetic.
pub trait Exact: Scalar + crate::ExactScalar {
    /// Divide by `other`; `None` means zero divisor or an unrepresentable intermediate/result.
    fn checked_div(self, other: Self) -> Option<Self>;
}

impl Exact for Ratio {
    fn checked_div(self, other: Self) -> Option<Self> {
        self.product(other, true)
    }
}

/// The exact quadratic number `a + b sqrt(D)` with rational components.
/// `D` is a square-free signed 32-bit integer other than zero or one. Negative
/// radicands are allowed; real sign is available only for positive radicands.
/// The default is zero. For an invalid radicand, even trait constants fail `is_valid`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Surd<const D: i32> {
    a: Ratio,
    b: Ratio,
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
    /// use ricemath_algebras::{Ratio, Scalar, Surd};
    /// let _ = Surd::<2>::new(Ratio::ONE, Ratio::ONE)?;
    /// # Ok::<(), ricemath_algebras::Error>(())
    /// ```
    /// # References
    ///
    /// - method: `docs/methods/exact.md#surdnew`
    ///
    /// # See also
    /// [`Surd::coefficients`], [`Surd::inverse`].
    pub fn new(a: Ratio, b: Ratio) -> Result<Self, Error> {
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
    /// use ricemath_algebras::{Ratio, Scalar, Surd};
    /// assert_eq!(Surd::<2>::default().coefficients(), (Ratio::ZERO, Ratio::ZERO));
    /// ```
    /// # References
    ///
    /// - method: `docs/methods/exact.md#surdcoefficients`
    ///
    /// # See also
    /// [`Surd::new`].
    #[must_use]
    pub const fn coefficients(self) -> (Ratio, Ratio) {
        (self.a, self.b)
    }

    /// Compute `(a - b sqrt(D)) / (a*a - D*b*b)`.
    /// # Usage
    /// Invert a nonzero quadratic coefficient exactly.
    /// # Errors
    /// Returns `NoValue` for zero, invalid radicand or an unrepresentable intermediate/result.
    /// # Examples
    /// ```
    /// use ricemath_algebras::{Ratio, Scalar, Surd};
    /// let x = Surd::<2>::new(Ratio::ONE, Ratio::ONE)?;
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
        fit(Self::ONE.checked_div(self))
    }

    /// Exact real sign: -1, 0 or 1, without squaring in `i128` or using a float.
    /// # Usage
    /// Compare against zero when `D > 0`. Bounded wide products compare `a*a` with `D*b*b`.
    /// # Errors
    /// Returns `InvalidInput` for a nonpositive or invalid radicand.
    /// # Examples
    /// ```
    /// use ricemath_algebras::{Ratio, Scalar, Surd};
    /// assert_eq!(Surd::<2>::new(Ratio::ONE, Ratio::ONE)?.sign()?, 1);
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
        let sa = self.a.num.signum();
        let sb = self.b.num.signum();
        let sign = if sa == 0 {
            sb
        } else if sb == 0 || sa == sb {
            sa
        } else {
            let a = self.a.num.unsigned_abs();
            let b = self.b.num.unsigned_abs();
            let c = self.a.den.unsigned_abs();
            let d = self.b.den.unsigned_abs();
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
        a: Ratio::ZERO,
        b: Ratio::ZERO,
    };
    const ONE: Self = Self {
        a: Ratio::ONE,
        b: Ratio::ZERO,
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
        let d = Ratio {
            num: i128::from(D),
            den: 1,
        };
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
            a: Ratio::from_sign(v),
            b: Ratio::ZERO,
        }
    }
}
impl<const D: i32> Exact for Surd<D> {
    fn checked_div(self, other: Self) -> Option<Self> {
        if !self.is_valid() {
            return None;
        }
        let d = Ratio {
            num: i128::from(D),
            den: 1,
        };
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

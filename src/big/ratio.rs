//! `BigRatio`: a reduced fraction with a big numerator and a big positive denominator.

use super::int::Int;
use super::uint::Nat;
use crate::error::{invalid, no_value};
use crate::exact_scalar::ExactScalar;
use crate::{Error, Fraction};
use alloc::string::String;
use core::cmp::Ordering;
use core::fmt;
use core::ops::{Add, Mul, Neg, Sub};

/// A reduced fraction of any size: a signed numerator and a positive denominator, both without
/// a size limit (memory is the limit). Private fields keep the fraction reduced; zero is `0/1`.
/// Available with the feature `exact`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BigRatio {
    num: Int,
    den: Nat,
}

impl Default for BigRatio {
    fn default() -> Self {
        Self::from_i64(0)
    }
}

fn reduced(num: Int, den: Nat) -> BigRatio {
    let g = num.gcd(&Int::new(false, den.clone()));
    if g.is_zero() || g == Nat::from_u128(1) {
        let den = if den.is_zero() {
            Nat::from_u128(1)
        } else {
            den
        };
        return BigRatio { num, den };
    }
    let n = num.divrem(&Int::new(false, g.clone()));
    let d = den.divrem(&g);
    match (n, d) {
        (Some((n, _)), Some((d, _))) => BigRatio { num: n, den: d },
        _ => BigRatio { num, den },
    }
}

fn pow2(bits: usize) -> Nat {
    Nat::from_u128(1).shl(bits)
}

impl BigRatio {
    /// The fraction `v / 1`.
    /// # Usage
    /// Use it to start a long exact calculation from a machine integer.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::BigRatio;
    /// assert_eq!(BigRatio::from_i64(-3).numerator_decimal(), "-3");
    /// # }
    /// ```
    /// # References
    ///
    /// - method: `docs/methods/ratio.md#bigratiofrom_i64`
    ///
    /// # See also
    /// [`BigRatio::from_ratio`], [`BigRatio::from_f64`].
    #[must_use]
    pub fn from_i64(v: i64) -> Self {
        Self {
            num: Int::from_i128(i128::from(v)),
            den: Nat::from_u128(1),
        }
    }

    /// The same value as a [`Fraction`] (always possible).
    /// # Usage
    /// Use it to move an `i128` fraction into the unlimited type.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::{BigRatio, Fraction};
    /// let r = BigRatio::from_ratio(Fraction::new(2, -6).unwrap());
    /// assert_eq!(r.to_string(), "-1/3");
    /// # }
    /// ```
    /// # References
    ///
    /// - method: `docs/methods/ratio.md#bigratiofrom_ratio`
    ///
    /// # See also
    /// [`BigRatio::to_ratio`].
    #[must_use]
    pub fn from_ratio(r: Fraction) -> Self {
        Self {
            num: Int::from_i128(r.numer()),
            den: Nat::from_u128(r.denom().unsigned_abs()),
        }
    }

    /// The same value as a [`Fraction`].
    /// # Usage
    /// Use it to go back to the fixed-size type when the value fits.
    /// # Errors
    /// `NoValue` when the numerator or denominator does not fit `i128`.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::{BigRatio, Fraction};
    /// let r = Fraction::new(5, 7).unwrap();
    /// assert_eq!(BigRatio::from_ratio(r).to_ratio(), Ok(r));
    /// # }
    /// ```
    /// # References
    ///
    /// - method: `docs/methods/ratio.md#bigratioto_ratio`
    ///
    /// # See also
    /// [`BigRatio::from_ratio`].
    pub fn to_ratio(&self) -> Result<Fraction, Error> {
        let n = self.num.to_i128();
        let d = self.den.to_u128().and_then(|d| i128::try_from(d).ok());
        match (n, d) {
            (Some(n), Some(d)) => crate::exact::fraction(n, d),
            _ => Err(no_value("the fraction does not fit a Fraction")),
        }
    }

    /// The exact value of a finite `f64`.
    /// # Usage
    /// Every finite `f64` is a dyadic fraction `m / 2^k`; the result is exact. `-0.0` gives 0.
    /// # Errors
    /// `InvalidInput` for NaN or an infinity.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::BigRatio;
    /// assert_eq!(BigRatio::from_f64(0.75).unwrap().to_string(), "3/4");
    /// # }
    /// ```
    /// # References
    ///
    /// - method: `docs/methods/ratio.md#bigratiofrom_f64`
    ///
    /// # See also
    /// [`BigRatio::to_f64`].
    pub fn from_f64(x: f64) -> Result<Self, Error> {
        if !x.is_finite() {
            return Err(invalid("x", "must be finite"));
        }
        let bits = x.to_bits();
        let field = (bits >> 52) & 0x7FF;
        let frac = bits & ((1_u64 << 52) - 1);
        let (m, e) = if field == 0 {
            (frac, -1074_i64)
        } else {
            (
                frac | (1_u64 << 52),
                i64::try_from(field).unwrap_or(0) - 1075,
            )
        };
        if m == 0 {
            return Ok(Self::default());
        }
        let tz = m.trailing_zeros();
        let (m, e) = (m >> tz, e + i64::from(tz));
        let neg = bits >> 63 == 1;
        let m = Nat::from_u128(u128::from(m));
        let shift = usize::try_from(e.unsigned_abs()).unwrap_or(0);
        Ok(if e >= 0 {
            Self {
                num: Int::new(neg, m.shl(shift)),
                den: Nat::from_u128(1),
            }
        } else {
            Self {
                num: Int::new(neg, m),
                den: pow2(shift),
            }
        })
    }

    /// The nearest `f64`, ties to even; an overflow gives an infinity.
    /// # Usage
    /// The result is the correctly rounded value of `numerator / denominator`, including
    /// subnormal results. A negative value that rounds to zero gives `-0.0`.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::BigRatio;
    /// assert_eq!(BigRatio::from_f64(0.1).unwrap().to_f64().to_bits(), 0.1_f64.to_bits());
    /// # }
    /// ```
    /// # References
    ///
    /// - method: `docs/methods/ratio.md#bigratioto_f64`
    ///
    /// # See also
    /// [`BigRatio::from_f64`].
    #[must_use]
    pub fn to_f64(&self) -> f64 {
        let n = self.num.magnitude();
        if n.is_zero() {
            return 0.0;
        }
        let nb = i64::try_from(n.bit_len()).unwrap_or(i64::MAX);
        let db = i64::try_from(self.den.bit_len()).unwrap_or(i64::MAX);
        // n * 2^k / d has 55 or 56 bits.
        let k = 55 - (nb - db);
        let shift = usize::try_from(k.unsigned_abs()).unwrap_or(0);
        let (n2, d2) = if k >= 0 {
            (n.shl(shift), self.den.clone())
        } else {
            (n.clone(), self.den.shl(shift))
        };
        let Some((q, r)) = n2.divrem(&d2) else {
            return 0.0;
        };
        let bits = i64::try_from(q.bit_len()).unwrap_or(0);
        let top = bits - 1 - k;
        let keep = if top >= -1022 { 53 } else { top + 1075 };
        let value = if keep < 0 {
            0.0
        } else {
            let drop = usize::try_from(bits - keep).unwrap_or(0);
            let mut kept = q.shr(drop).to_u64().unwrap_or(0);
            let rest = q.any_below(drop.saturating_sub(1)) || !r.is_zero();
            if q.bit(drop.saturating_sub(1)) && (rest || kept & 1 == 1) {
                kept += 1;
            }
            let exp = (i64::try_from(drop).unwrap_or(0) - k).clamp(-4000, 4000);
            let hi = f64::from(u32::try_from(kept >> 32).unwrap_or(0));
            let lo = f64::from(u32::try_from(kept & 0xFFFF_FFFF).unwrap_or(0));
            libm::ldexp(hi * 4_294_967_296.0 + lo, i32::try_from(exp).unwrap_or(0))
        };
        if self.num.is_negative() {
            -value
        } else {
            value
        }
    }

    /// The fraction `numerator / denominator` from decimal text (optional leading `-`).
    /// # Usage
    /// Use it to read big numbers from text; the result is reduced.
    /// # Errors
    /// `InvalidInput` when a text is not a decimal integer, or when the denominator is 0 or
    /// negative.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::BigRatio;
    /// let r = BigRatio::from_decimal("-10", "4").unwrap();
    /// assert_eq!(r.to_string(), "-5/2");
    /// # }
    /// ```
    /// # References
    ///
    /// - method: `docs/methods/ratio.md#bigratiofrom_decimal`
    ///
    /// # See also
    /// [`BigRatio::numerator_decimal`], [`BigRatio::denominator_decimal`].
    pub fn from_decimal(numerator: &str, denominator: &str) -> Result<Self, Error> {
        let n =
            Int::parse(numerator).ok_or_else(|| invalid("numerator", "not a decimal integer"))?;
        let d = Int::parse(denominator)
            .ok_or_else(|| invalid("denominator", "not a decimal integer"))?;
        if d.is_zero() || d.is_negative() {
            return Err(invalid("denominator", "must be positive"));
        }
        Ok(reduced(n, d.magnitude().clone()))
    }

    /// The numerator as decimal text, with `-` when negative.
    /// # Usage
    /// Use it to print or compare big values.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::BigRatio;
    /// assert_eq!(BigRatio::from_i64(42).numerator_decimal(), "42");
    /// # }
    /// ```
    /// # References
    ///
    /// - method: `docs/methods/ratio.md#bigrationumerator_decimal`
    ///
    /// # See also
    /// [`BigRatio::denominator_decimal`].
    #[must_use]
    pub fn numerator_decimal(&self) -> String {
        self.num.to_decimal()
    }

    /// The denominator as decimal text.
    /// # Usage
    /// Use it to print or compare big values.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::BigRatio;
    /// assert_eq!(BigRatio::from_i64(42).denominator_decimal(), "1");
    /// # }
    /// ```
    /// # References
    ///
    /// - method: `docs/methods/ratio.md#bigratiodenominator_decimal`
    ///
    /// # See also
    /// [`BigRatio::numerator_decimal`].
    #[must_use]
    pub fn denominator_decimal(&self) -> String {
        self.den.to_decimal()
    }

    /// The quotient `self / o`.
    /// # Usage
    /// The only operation that can fail: the divisor must not be zero.
    /// # Errors
    /// `NoValue` for a zero divisor.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::BigRatio;
    /// let q = BigRatio::from_i64(1).quotient(&BigRatio::from_i64(3)).unwrap();
    /// assert_eq!(q.to_string(), "1/3");
    /// # }
    /// ```
    /// # References
    ///
    /// - method: `docs/methods/ratio.md#bigratioquotient`
    ///
    /// # See also
    /// [`BigRatio::from_decimal`].
    pub fn quotient(&self, o: &Self) -> Result<Self, Error> {
        if o.num.is_zero() {
            return Err(no_value("the divisor is zero"));
        }
        let num = self.num.mul(&Int::new(o.num.is_negative(), o.den.clone()));
        let den = self.den.mul(o.num.magnitude());
        Ok(reduced(num, den))
    }
}

impl Add for &BigRatio {
    type Output = BigRatio;
    fn add(self, o: &BigRatio) -> BigRatio {
        let l = self.num.mul(&Int::new(false, o.den.clone()));
        let r = o.num.mul(&Int::new(false, self.den.clone()));
        reduced(l.add(&r), self.den.mul(&o.den))
    }
}

impl Sub for &BigRatio {
    type Output = BigRatio;
    fn sub(self, o: &BigRatio) -> BigRatio {
        self + &(-o)
    }
}

impl Mul for &BigRatio {
    type Output = BigRatio;
    fn mul(self, o: &BigRatio) -> BigRatio {
        reduced(self.num.mul(&o.num), self.den.mul(&o.den))
    }
}

impl Neg for &BigRatio {
    type Output = BigRatio;
    fn neg(self) -> BigRatio {
        BigRatio {
            num: self.num.neg(),
            den: self.den.clone(),
        }
    }
}

impl Ord for BigRatio {
    fn cmp(&self, o: &Self) -> Ordering {
        let l = self.num.mul(&Int::new(false, o.den.clone()));
        let r = o.num.mul(&Int::new(false, self.den.clone()));
        l.cmp_int(&r)
    }
}

impl PartialOrd for BigRatio {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl fmt::Display for BigRatio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == Nat::from_u128(1) {
            write!(f, "{}", self.num.to_decimal())
        } else {
            write!(f, "{}/{}", self.num.to_decimal(), self.den.to_decimal())
        }
    }
}

impl ExactScalar for BigRatio {
    fn exact_zero() -> Self {
        Self::default()
    }
    fn exact_one() -> Self {
        Self::from_i64(1)
    }
    fn exact_add(&self, o: &Self) -> Option<Self> {
        Some(self + o)
    }
    fn exact_sub(&self, o: &Self) -> Option<Self> {
        Some(self - o)
    }
    fn exact_mul(&self, o: &Self) -> Option<Self> {
        Some(self * o)
    }
    fn exact_neg(&self) -> Option<Self> {
        Some(-self)
    }
    fn exact_div(&self, o: &Self) -> Option<Self> {
        self.quotient(o).ok()
    }
}

//! Private signed big integer: a sign and a [`Nat`] magnitude. Zero is never negative.

use super::uint::Nat;
use alloc::string::String;
use core::cmp::Ordering;

/// A signed integer of any size.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Int {
    neg: bool,
    mag: Nat,
}

impl Int {
    pub(crate) fn new(neg: bool, mag: Nat) -> Self {
        Self {
            neg: neg && !mag.is_zero(),
            mag,
        }
    }

    pub(crate) fn zero() -> Self {
        Self::default()
    }

    pub(crate) fn from_i128(v: i128) -> Self {
        Self::new(v < 0, Nat::from_u128(v.unsigned_abs()))
    }

    pub(crate) fn to_i128(&self) -> Option<i128> {
        let m = self.mag.to_u128()?;
        if self.neg {
            if m == 1_u128 << 127 {
                Some(i128::MIN)
            } else {
                i128::try_from(m).ok().map(|x| -x)
            }
        } else {
            i128::try_from(m).ok()
        }
    }

    pub(crate) fn is_zero(&self) -> bool {
        self.mag.is_zero()
    }

    pub(crate) fn is_negative(&self) -> bool {
        self.neg
    }

    pub(crate) fn magnitude(&self) -> &Nat {
        &self.mag
    }

    pub(crate) fn neg(&self) -> Self {
        Self::new(!self.neg, self.mag.clone())
    }

    pub(crate) fn add(&self, o: &Self) -> Self {
        if self.neg == o.neg {
            return Self::new(self.neg, self.mag.add(&o.mag));
        }
        match self.mag.cmp_nat(&o.mag) {
            Ordering::Equal => Self::zero(),
            Ordering::Greater => Self::new(self.neg, self.mag.sub(&o.mag)),
            Ordering::Less => Self::new(o.neg, o.mag.sub(&self.mag)),
        }
    }

    #[cfg(test)]
    pub(crate) fn sub(&self, o: &Self) -> Self {
        self.add(&o.neg())
    }

    pub(crate) fn mul(&self, o: &Self) -> Self {
        Self::new(self.neg != o.neg, self.mag.mul(&o.mag))
    }

    /// Quotient truncated toward zero and the remainder (sign of `self`); `None` for zero `o`.
    pub(crate) fn divrem(&self, o: &Self) -> Option<(Self, Self)> {
        let (q, r) = self.mag.divrem(&o.mag)?;
        Some((Self::new(self.neg != o.neg, q), Self::new(self.neg, r)))
    }

    pub(crate) fn gcd(&self, o: &Self) -> Nat {
        self.mag.gcd(&o.mag)
    }

    pub(crate) fn cmp_int(&self, o: &Self) -> Ordering {
        match (self.neg, o.neg) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => self.mag.cmp_nat(&o.mag),
            (true, true) => o.mag.cmp_nat(&self.mag),
        }
    }

    /// Decimal text with an optional leading `-`; `None` when it is not a number.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        match text.strip_prefix('-') {
            Some(rest) => Some(Self::new(true, Nat::parse(rest)?)),
            None => Some(Self::new(false, Nat::parse(text)?)),
        }
    }

    pub(crate) fn to_decimal(&self) -> String {
        let digits = self.mag.to_decimal();
        if self.neg {
            alloc::format!("-{digits}")
        } else {
            digits
        }
    }
}

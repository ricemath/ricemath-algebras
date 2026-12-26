//! The scalar traits of the crate: [`Scalar`] (integers, exact fields and floats) and
//! [`Float`] (`f32`, `f64`, with the elementary functions of `libm`).
//!
//! Design points C1 and C2 (`PLAN.md`). Both traits are sealed. Every arithmetic step of the
//! crate goes through the checked operations of [`Scalar`]: for `i64` a result that does not fit
//! is `None`; for `f32` and `f64` a result that is not finite (an overflow to infinity, or NaN)
//! is `None`. A function turns `None` into [`Error::NoValue`](crate::Error::NoValue), so a value
//! is never a wrapped integer or an infinity. The elementary functions go through the crate
//! `libm`, so a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

pub(crate) mod private {
    pub trait Sealed {}
    impl Sealed for i64 {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A checked coefficient type: `i64`, [`crate::Fraction`], [`crate::Surd`], `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Scalar: Copy + Debug + Default + PartialEq + private::Sealed {
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;

    /// `self + o`, or `None` when a checked intermediate/result does not fit or is nonfinite.
    fn checked_add(self, o: Self) -> Option<Self>;
    /// `self - o`, or `None` as for [`Scalar::checked_add`].
    fn checked_sub(self, o: Self) -> Option<Self>;
    /// `self * o`, or `None` as for [`Scalar::checked_add`].
    fn checked_mul(self, o: Self) -> Option<Self>;
    /// `-self`, or `None` when the negation does not fit (floats: always a value).
    fn checked_neg(self) -> Option<Self>;
    /// True for valid coefficients: finite floats, valid quadratic radicands, all integers/fractions.
    fn is_valid(self) -> bool;
    /// The value of `v` in {-1, 0, 1} (the sign of a basis product).
    fn from_sign(v: i8) -> Self;
}

impl Scalar for i64 {
    const ZERO: Self = 0;
    const ONE: Self = 1;

    #[inline]
    fn checked_add(self, o: Self) -> Option<Self> {
        i64::checked_add(self, o)
    }
    #[inline]
    fn checked_sub(self, o: Self) -> Option<Self> {
        i64::checked_sub(self, o)
    }
    #[inline]
    fn checked_mul(self, o: Self) -> Option<Self> {
        i64::checked_mul(self, o)
    }
    #[inline]
    fn checked_neg(self) -> Option<Self> {
        i64::checked_neg(self)
    }
    #[inline]
    fn is_valid(self) -> bool {
        true
    }
    #[inline]
    fn from_sign(v: i8) -> Self {
        i64::from(v)
    }
}

macro_rules! impl_scalar_float {
    ($t:ty) => {
        impl Scalar for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;

            #[inline]
            fn checked_add(self, o: Self) -> Option<Self> {
                finite(self + o)
            }
            #[inline]
            fn checked_sub(self, o: Self) -> Option<Self> {
                finite(self - o)
            }
            #[inline]
            fn checked_mul(self, o: Self) -> Option<Self> {
                finite(self * o)
            }
            #[inline]
            fn checked_neg(self) -> Option<Self> {
                Some(-self)
            }
            #[inline]
            fn is_valid(self) -> bool {
                <$t>::is_finite(self)
            }
            #[inline]
            fn from_sign(v: i8) -> Self {
                <$t>::from(v)
            }
        }
    };
}

impl_scalar_float!(f32);
impl_scalar_float!(f64);

/// `Some(v)` when `v` is finite, else `None`.
#[inline]
fn finite<T: Float>(v: T) -> Option<T> {
    if v.is_finite() { Some(v) } else { None }
}

/// A binary floating-point coefficient type: `f32` or `f64`. The elementary functions go
/// through `libm`.
///
/// **Precision:** Arithmetic stays in the caller type. Elementary methods call the
/// `libm` f32 entry points for f32 and f64 entry points for f64; they do not promote
/// f32 evaluation. Constants are represented in that same type.
/// **Range:** Coefficients are dimensionless; circular angles use radians. These
/// raw methods return IEEE floating values, including NaN or infinity for domain
/// errors or overflow. The algebra functions validate inputs and convert undefined
/// or nonfinite results into [`crate::Error`]. Underflow can produce zero.
/// Citation: mathematical definitions; read: none; locator: missing.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Scalar
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
{
    /// 1/2.
    const HALF: Self;
    /// 2.
    const TWO: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// pi.
    const PI: Self;

    /// The value nearest to `v`.
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
    /// The square root (libm); nonnegative inputs give real values.
    /// Negative inputs give NaN. Evaluation uses the caller type; see [`Float`].
    ///
    /// ```
    /// use ricemath_algebras::Float;
    /// assert_eq!(Float::sqrt(4.0_f32).to_bits(), 2.0_f32.to_bits());
    /// ```
    #[must_use]
    fn sqrt(self) -> Self;
    /// `sqrt(self^2 + o^2)` without overflow in the squares (libm).
    #[must_use]
    fn hypot(self, o: Self) -> Self;
    /// `e^self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// `e^self - 1`, accurate near 0 (libm).
    #[must_use]
    fn exp_m1(self) -> Self;
    /// The natural logarithm (libm): positive input, zero gives -infinity, negative gives NaN.
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, accurate near 0 (libm); input above -1, -1 gives -infinity.
    #[must_use]
    fn ln_1p(self) -> Self;
    /// `self^p` (libm).
    #[must_use]
    fn powf(self, p: Self) -> Self;
    /// The sine (libm).
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine (libm).
    #[must_use]
    fn cos(self) -> Self;
    /// The tangent (libm).
    #[must_use]
    fn tan(self) -> Self;
    /// The hyperbolic sine (libm).
    #[must_use]
    fn sinh(self) -> Self;
    /// The hyperbolic cosine (libm).
    #[must_use]
    fn cosh(self) -> Self;
    /// The hyperbolic tangent (libm).
    #[must_use]
    fn tanh(self) -> Self;
    /// The arc tangent (libm).
    #[must_use]
    fn atan(self) -> Self;
    /// The arc tangent of `self / x` in the quadrant of `(x, self)` (libm).
    #[must_use]
    fn atan2(self, x: Self) -> Self;
    /// The inverse hyperbolic tangent (libm); real finite values require `|self| < 1`.
    #[must_use]
    fn atanh(self) -> Self;
    /// `self * 2^e`, exact while the result is normal (libm `scalbn`).
    #[must_use]
    fn scale2(self, e: i32) -> Self;
    /// The binary exponent `e` of a finite nonzero value, `2^e <= |self| < 2^(e+1)` (libm
    /// `ilogb`).
    fn exponent(self) -> i32;
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $f:ident) => {
        const HALF: Self = 0.5;
        const TWO: Self = 2.0;
        const EPSILON: Self = <$t>::EPSILON;
        const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;
        const MAX: Self = <$t>::MAX;
        const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
        const PI: Self = core::$f::consts::PI;

        #[inline]
        fn abs(self) -> Self {
            <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
        }
        #[inline]
        fn is_finite(self) -> bool {
            <$t>::is_finite(self)
        }
    };
}

/// Extract the low 32 bits of `v` without a truncating `as` cast.
#[inline]
fn low_u32(v: u64) -> u32 {
    let [b0, b1, b2, b3, ..] = v.to_le_bytes();
    u32::from_le_bytes([b0, b1, b2, b3])
}

/// Round `v` to the nearest `f32` (IEEE 754 round-to-nearest-ties-to-even).
#[inline]
fn f64_to_f32(v: f64) -> f32 {
    let bits = v.to_bits();
    let sign = low_u32(bits >> 32) & 0x8000_0000;
    let exp64 = low_u32((bits >> 52) & 0x7FF);
    let frac64 = bits & 0x000F_FFFF_FFFF_FFFF;

    let mag = if exp64 == 0x7FF {
        if frac64 == 0 {
            0x7F80_0000
        } else {
            0x7FC0_0000 | low_u32(frac64 >> 29)
        }
    } else if exp64 >= 1151 {
        0x7F80_0000
    } else if exp64 >= 897 {
        let exp32 = exp64 - 896;
        let frac32 = low_u32(frac64 >> 29);
        let rem = frac64 & ((1_u64 << 29) - 1);
        let half = 1_u64 << 28;
        let round = rem > half || (rem == half && (frac32 & 1) != 0);
        ((exp32 << 23) | frac32) + u32::from(round)
    } else if exp64 >= 873 {
        let shift = 926 - exp64;
        let sig = (1_u64 << 52) | frac64;
        let frac32 = low_u32(sig >> shift);
        let rem = sig & ((1_u64 << shift) - 1);
        let half = 1_u64 << (shift - 1);
        let round = rem > half || (rem == half && (frac32 & 1) != 0);
        frac32 + u32::from(round)
    } else {
        0
    };
    f32::from_bits(sign | mag)
}

impl Float for f32 {
    impl_float!(f32, u32, f32);

    #[inline]
    fn from_f64(v: f64) -> Self {
        f64_to_f32(v)
    }
    #[inline]
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
    #[inline]
    fn sqrt(self) -> Self {
        libm::sqrtf(self)
    }
    #[inline]
    fn hypot(self, o: Self) -> Self {
        libm::hypotf(self, o)
    }
    #[inline]
    fn exp(self) -> Self {
        libm::expf(self)
    }
    #[inline]
    fn exp_m1(self) -> Self {
        libm::expm1f(self)
    }
    #[inline]
    fn ln(self) -> Self {
        libm::logf(self)
    }
    #[inline]
    fn ln_1p(self) -> Self {
        libm::log1pf(self)
    }
    #[inline]
    fn powf(self, p: Self) -> Self {
        libm::powf(self, p)
    }
    #[inline]
    fn sin(self) -> Self {
        libm::sinf(self)
    }
    #[inline]
    fn cos(self) -> Self {
        libm::cosf(self)
    }
    #[inline]
    fn tan(self) -> Self {
        libm::tanf(self)
    }
    #[inline]
    fn sinh(self) -> Self {
        libm::sinhf(self)
    }
    #[inline]
    fn cosh(self) -> Self {
        libm::coshf(self)
    }
    #[inline]
    fn tanh(self) -> Self {
        libm::tanhf(self)
    }
    #[inline]
    fn atan(self) -> Self {
        libm::atanf(self)
    }
    #[inline]
    fn atan2(self, x: Self) -> Self {
        libm::atan2f(self, x)
    }
    #[inline]
    fn atanh(self) -> Self {
        libm::atanhf(self)
    }
    #[inline]
    fn scale2(self, e: i32) -> Self {
        libm::scalbnf(self, e)
    }
    #[inline]
    fn exponent(self) -> i32 {
        libm::ilogbf(self)
    }
}

impl Float for f64 {
    impl_float!(f64, u64, f64);

    #[inline]
    fn from_f64(v: f64) -> Self {
        v
    }
    #[inline]
    fn to_f64(self) -> f64 {
        self
    }
    #[inline]
    fn sqrt(self) -> Self {
        libm::sqrt(self)
    }
    #[inline]
    fn hypot(self, o: Self) -> Self {
        libm::hypot(self, o)
    }
    #[inline]
    fn exp(self) -> Self {
        libm::exp(self)
    }
    #[inline]
    fn exp_m1(self) -> Self {
        libm::expm1(self)
    }
    #[inline]
    fn ln(self) -> Self {
        libm::log(self)
    }
    #[inline]
    fn ln_1p(self) -> Self {
        libm::log1p(self)
    }
    #[inline]
    fn powf(self, p: Self) -> Self {
        libm::pow(self, p)
    }
    #[inline]
    fn sin(self) -> Self {
        libm::sin(self)
    }
    #[inline]
    fn cos(self) -> Self {
        libm::cos(self)
    }
    #[inline]
    fn tan(self) -> Self {
        libm::tan(self)
    }
    #[inline]
    fn sinh(self) -> Self {
        libm::sinh(self)
    }
    #[inline]
    fn cosh(self) -> Self {
        libm::cosh(self)
    }
    #[inline]
    fn tanh(self) -> Self {
        libm::tanh(self)
    }
    #[inline]
    fn atan(self) -> Self {
        libm::atan(self)
    }
    #[inline]
    fn atan2(self, x: Self) -> Self {
        libm::atan2(self, x)
    }
    #[inline]
    fn atanh(self) -> Self {
        libm::atanh(self)
    }
    #[inline]
    fn scale2(self, e: i32) -> Self {
        libm::scalbn(self, e)
    }
    #[inline]
    fn exponent(self) -> i32 {
        libm::ilogb(self)
    }
}

#[cfg(test)]
mod tests {
    use super::{Float, Scalar};

    fn same<T: Float>(a: T, b: T) -> bool {
        a.to_f64().to_bits() == b.to_f64().to_bits()
    }

    #[test]
    fn checked_operations() {
        assert_eq!(Scalar::checked_add(i64::MAX, 1), None);
        assert_eq!(Scalar::checked_sub(i64::MIN, 1), None);
        assert_eq!(Scalar::checked_mul(1_i64 << 40, 1 << 30), None);
        assert_eq!(Scalar::checked_neg(i64::MIN), None);
        assert_eq!(Scalar::checked_mul(6_i64, 7), Some(42));
        assert_eq!(Scalar::checked_mul(f64::MAX, 2.0), None);
        assert_eq!(Scalar::checked_add(f32::MAX, f32::MAX), None);
        assert_eq!(Scalar::checked_sub(1.5_f64, 0.5), Some(1.0));
        assert_eq!(Scalar::checked_neg(2.0_f32), Some(-2.0));
        assert!(Scalar::is_valid(i64::MIN) && Scalar::is_valid(1.0_f64));
        assert!(!Scalar::is_valid(f64::NAN) && !Scalar::is_valid(f32::INFINITY));
        assert_eq!(<i64 as Scalar>::from_sign(-1), -1);
        assert!(same(<f64 as Scalar>::from_sign(1), 1.0));
        assert_eq!(<i64 as Scalar>::ZERO + <i64 as Scalar>::ONE, 1);
    }

    #[test]
    fn libm_functions_are_used() {
        assert!(same(Float::sqrt(4.0_f64), 2.0));
        assert!(same(Float::sqrt(9.0_f32), 3.0));
        assert!(same(Float::exp(0.0_f64), 1.0));
        assert!(same(Float::ln(1.0_f32), 0.0));
        assert!(same(Float::hypot(3.0_f64, 4.0), 5.0));
        assert!(same(Float::scale2(1.5_f64, 3), 12.0));
        assert_eq!(Float::exponent(12.0_f32), 3);
        assert!(same(Float::atan2(0.0_f64, 1.0), 0.0));
        assert!(same(Float::sin(0.0_f32) + Float::tanh(0.0_f32), 0.0));
        assert!(same(Float::cos(0.0_f64) * Float::cosh(0.0_f64), 1.0));
        assert!(same(
            Float::exp_m1(0.0_f64) + Float::ln_1p(0.0) + Float::sinh(0.0),
            0.0
        ));
        assert!(same(Float::powf(2.0_f64, 10.0), 1024.0));
        assert!(same(
            Float::atan(0.0_f32) + Float::atanh(0.0) + Float::tan(0.0),
            0.0
        ));
    }

    #[test]
    fn conversions_and_constants() {
        assert!(same(<f32 as Float>::from_f64(0.5), 0.5_f32));
        assert!(same(Float::to_f64(0.5_f32), 0.5));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert!(same(<f32 as Float>::EPSILON, f32::EPSILON));
        assert!(same(<f64 as Float>::HALF * <f64 as Float>::TWO, 1.0));
        assert!(same(<f64 as Float>::MAX, f64::MAX));
        assert!(same(<f32 as Float>::MIN_POSITIVE, f32::MIN_POSITIVE));
        assert!(same(<f64 as Float>::PI, core::f64::consts::PI));
        assert!(same(Float::abs(-2.5_f32), 2.5));
        assert!(same(Float::abs(-0.0_f64), 0.0));
        assert!(Float::is_finite(1.0_f64) && !Float::is_finite(f32::NAN));
    }

    #[test]
    fn from_f64_rounding_edges() {
        let cases: [(f64, u32); 18] = [
            (0.0, 0.0_f32.to_bits()),
            (-0.0, (-0.0_f32).to_bits()),
            (1.0, 1.0_f32.to_bits()),
            (-1.5, (-1.5_f32).to_bits()),
            (f64::INFINITY, f32::INFINITY.to_bits()),
            (f64::NEG_INFINITY, f32::NEG_INFINITY.to_bits()),
            // Normal ties-to-even: 1 + 2^-24 ties between 1.0 (even) and 1 + 2^-23 (odd).
            (f64::from_bits(0x3FF0_0000_1000_0000), 0x3F80_0000),
            // Just above tie -> rounds up.
            (f64::from_bits(0x3FF0_0000_1000_0001), 0x3F80_0001),
            // Odd LSB tie -> rounds up to even.
            (f64::from_bits(0x3FF0_0000_3000_0000), 0x3F80_0002),
            // Underflow to signed zero and exact half-min-subnormal (2^-150, tie to 0).
            (f64::MIN_POSITIVE, 0x0000_0000),
            (-f64::MIN_POSITIVE, 0x8000_0000),
            (f64::from_bits(873_u64 << 52), 0x0000_0000),
            (f64::from_bits((873_u64 << 52) | 1), 0x0000_0001),
            // Subnormal tie-to-even: 1.5 * 2^-149 -> 2 * 2^-149; 2.5 * 2^-149 -> 2 * 2^-149.
            (f64::from_bits((874_u64 << 52) | (1_u64 << 51)), 0x0000_0002),
            (f64::from_bits((875_u64 << 52) | (1_u64 << 50)), 0x0000_0002),
            // Subnormal rounding up into f32::MIN_POSITIVE (0x0080_0000).
            (
                f64::from_bits((896_u64 << 52) | 0x000F_FFFF_E000_0000),
                f32::MIN_POSITIVE.to_bits(),
            ),
            // Largest finite f32 and overflow boundary.
            (f64::from(f32::MAX), f32::MAX.to_bits()),
            (
                f64::from_bits(f64::from(f32::MAX).to_bits() | (1_u64 << 28)),
                f32::INFINITY.to_bits(),
            ),
        ];
        for (input, want) in cases {
            assert_eq!(<f32 as Float>::from_f64(input).to_bits(), want);
        }
        assert!(<f32 as Float>::from_f64(f64::NAN).is_nan());
        assert!(<f32 as Float>::from_f64(-f64::NAN).is_nan());
    }
}

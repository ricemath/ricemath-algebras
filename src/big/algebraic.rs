//! Exact coefficients from a real number field `Q(t)`: [`NumberField`] and [`Algebraic`].
//!
//! Status: implemented. Row `ALGEBRAS-ALGEBRAIC-NUMBER-COEFFICIENTS-RS`; tests in
//! `tests/algebraic.rs`, specification in `spec/algebraic.yaml`. Available with the feature
//! `exact` (it allocates, as `BigRatio` does). The code is written from the definitions of
//! polynomial arithmetic over `Q`: the Euclid method, the extended Euclid method, the Sturm
//! sequence and interval halving (read: none; locator: missing).

use super::ratio::BigRatio;
use crate::Error;
use crate::error::{invalid, no_value};
use crate::exact_scalar::ExactScalar;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::fmt;

type Poly = Vec<BigRatio>;

/// The degree limit of a field.
const MAX_DEGREE: usize = 8;
/// The limit of interval halvings of one sign or conversion.
const MAX_HALVINGS: usize = 20_000;

fn zero() -> BigRatio {
    BigRatio::default()
}

fn one() -> BigRatio {
    BigRatio::from_i64(1)
}

fn is_zero(x: &BigRatio) -> bool {
    *x == zero()
}

fn sgn(x: &BigRatio) -> i32 {
    match x.cmp(&zero()) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

fn half() -> BigRatio {
    BigRatio::from_decimal("1", "2").unwrap_or_default()
}

fn trim(p: &mut Poly) {
    while p.last().is_some_and(is_zero) {
        p.pop();
    }
}

fn padd(a: &[BigRatio], b: &[BigRatio], subtract: bool) -> Poly {
    let n = a.len().max(b.len());
    let mut out: Poly = (0..n)
        .map(|i| {
            let x = a.get(i).cloned().unwrap_or_default();
            let y = b.get(i).cloned().unwrap_or_default();
            if subtract { &x - &y } else { &x + &y }
        })
        .collect();
    trim(&mut out);
    out
}

fn pmul(a: &[BigRatio], b: &[BigRatio]) -> Poly {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut out: Poly = vec![zero(); a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            if let Some(slot) = out.get_mut(i + j) {
                *slot = &*slot + &(x * y);
            }
        }
    }
    trim(&mut out);
    out
}

/// Quotient and remainder of `a / b` over `Q`; `None` when `b` is zero.
fn pdivrem(a: &[BigRatio], b: &[BigRatio]) -> Option<(Poly, Poly)> {
    let mut bt = b.to_vec();
    trim(&mut bt);
    let lead_b = bt.last()?.clone();
    let mut r = a.to_vec();
    trim(&mut r);
    let mut q: Poly = vec![zero(); (r.len() + 1).saturating_sub(bt.len())];
    while r.len() >= bt.len() {
        let lead = r.last()?.quotient(&lead_b).ok()?;
        let shift = r.len() - bt.len();
        if let Some(slot) = q.get_mut(shift) {
            *slot = lead.clone();
        }
        for (i, bc) in bt.iter().enumerate() {
            if let Some(slot) = r.get_mut(shift + i) {
                *slot = &*slot - &(&lead * bc);
            }
        }
        // The top coefficient is now exactly zero.
        trim(&mut r);
    }
    trim(&mut q);
    Some((q, r))
}

fn monic(p: &[BigRatio]) -> Poly {
    match p.last() {
        Some(l) => p
            .iter()
            .map(|c| c.quotient(l).unwrap_or_default())
            .collect(),
        None => Vec::new(),
    }
}

fn pgcd(a: &[BigRatio], b: &[BigRatio]) -> Poly {
    let mut x = a.to_vec();
    let mut y = b.to_vec();
    trim(&mut x);
    trim(&mut y);
    while !y.is_empty() {
        let Some((_, r)) = pdivrem(&x, &y) else {
            break;
        };
        x = y;
        y = r;
    }
    monic(&x)
}

fn peval(p: &[BigRatio], x: &BigRatio) -> BigRatio {
    p.iter().rev().fold(zero(), |acc, c| &(&acc * x) + c)
}

fn pderiv(p: &[BigRatio]) -> Poly {
    let mut out: Poly = p
        .iter()
        .enumerate()
        .skip(1)
        .map(|(i, c)| &BigRatio::from_i64(i64::try_from(i).unwrap_or(0)) * c)
        .collect();
    trim(&mut out);
    out
}

fn sturm_changes(seq: &[Poly], x: &BigRatio) -> usize {
    let mut prev = 0;
    let mut changes = 0;
    for s in seq {
        let v = sgn(&peval(s, x));
        if v == 0 {
            continue;
        }
        if prev != 0 && v != prev {
            changes += 1;
        }
        prev = v;
    }
    changes
}

/// The number of distinct roots of `p` in `(lo, hi]`, by a Sturm sequence.
fn count_roots(p: &[BigRatio], lo: &BigRatio, hi: &BigRatio) -> usize {
    let mut pp = p.to_vec();
    trim(&mut pp);
    let mut seq: Vec<Poly> = vec![pp.clone(), pderiv(&pp)];
    while let [.., a, b] = seq.as_slice() {
        if b.is_empty() {
            seq.pop();
            break;
        }
        let Some((_, r)) = pdivrem(a, b) else {
            break;
        };
        if r.is_empty() {
            break;
        }
        let neg: Poly = r.iter().map(|c| -c).collect();
        seq.push(neg);
    }
    sturm_changes(&seq, lo).saturating_sub(sturm_changes(&seq, hi))
}

type Interval = (BigRatio, BigRatio);

fn interval_mul(a: &Interval, b: &Interval) -> Interval {
    let c = [&a.0 * &b.0, &a.0 * &b.1, &a.1 * &b.0, &a.1 * &b.1];
    let lo = c.iter().min().cloned().unwrap_or_default();
    let hi = c.iter().max().cloned().unwrap_or_default();
    (lo, hi)
}

/// An interval that holds `q(x)` for every `x` in `[lo, hi]`.
fn interval_eval(q: &[BigRatio], x: &Interval) -> Interval {
    let mut acc = (zero(), zero());
    let mut pw = (one(), one());
    for c in q {
        let term = if sgn(c) >= 0 {
            (c * &pw.0, c * &pw.1)
        } else {
            (c * &pw.1, c * &pw.0)
        };
        acc = (&acc.0 + &term.0, &acc.1 + &term.1);
        pw = interval_mul(&pw, x);
    }
    acc
}

/// A real number field `Q(t)`: `t` is the only real root of a monic polynomial in an interval.
///
/// The polynomial may be reducible; the field is `Q(t)` for the root `t` that the interval
/// selects. Available with the feature `exact`. Hold it in an [`Arc`]: every [`Algebraic`]
/// value shares it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumberField {
    poly: Poly,
    low: BigRatio,
    high: BigRatio,
}

impl NumberField {
    /// The field `Q(t)` for the root `t` of `poly` in `(low, high)`.
    ///
    /// **Units:** none (exact numbers). **Range:** `poly` lists the coefficients from the
    /// constant term up, with the leading coefficient 1 included, so its length is 2 to 9
    /// (degree 1 to 8). The polynomial has no repeated root, and exactly one real root lies in
    /// `(low, high)`; `low < high` and neither end is a root.
    /// # Usage
    /// Use it to build the exact object from checked input.
    /// # Errors
    /// `InvalidInput` (`poly`) for a length outside 2 to 9, a leading coefficient that is not 1
    /// or a repeated root; (`low`, `high`) for an interval that is empty, has an end that is a
    /// root, or does not hold exactly one root.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::{BigRatio, NumberField};
    /// let r = BigRatio::from_i64;
    /// // t^3 - 2 = 0: the cube root of 2 lies in (1, 2).
    /// let f = NumberField::new(&[r(-2), r(0), r(0), r(1)], r(1), r(2)).unwrap();
    /// assert_eq!(f.degree(), 3);
    /// # }
    /// ```
    /// # See also
    /// [`NumberField::square_roots`], [`Algebraic::new`].
    pub fn new(poly: &[BigRatio], low: BigRatio, high: BigRatio) -> Result<Self, Error> {
        if poly.len() < 2 || poly.len() > MAX_DEGREE + 1 {
            return Err(invalid("poly", "the degree must be 1 to 8"));
        }
        if poly.last() != Some(&one()) {
            return Err(invalid("poly", "the polynomial must be monic"));
        }
        if low >= high {
            return Err(invalid("low", "the interval must not be empty"));
        }
        if is_zero(&peval(poly, &low)) {
            return Err(invalid("low", "the lower end is a root"));
        }
        if is_zero(&peval(poly, &high)) {
            return Err(invalid("high", "the upper end is a root"));
        }
        if pgcd(poly, &pderiv(poly)).len() != 1 {
            return Err(invalid("poly", "the polynomial has a repeated root"));
        }
        if count_roots(poly, &low, &high) != 1 {
            return Err(invalid("low", "the interval must hold exactly one root"));
        }
        Ok(Self {
            poly: poly.to_vec(),
            low,
            high,
        })
    }

    /// The degree `d` of the polynomial; a value has `d` coefficients.
    /// # Usage
    /// Use it to read the degree of the field polynomial.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::{BigRatio, NumberField};
    /// let r = BigRatio::from_i64;
    /// let f = NumberField::new(&[r(-2), r(0), r(1)], r(1), r(2)).unwrap();
    /// assert_eq!(f.degree(), 2);
    /// # }
    /// ```
    /// # See also
    /// [`NumberField::polynomial`].
    #[must_use]
    pub fn degree(&self) -> usize {
        self.poly.len() - 1
    }

    /// The polynomial, from the constant term up, with the leading 1.
    /// # Usage
    /// Use it to read the defining polynomial.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::{BigRatio, NumberField};
    /// let r = BigRatio::from_i64;
    /// let f = NumberField::new(&[r(-2), r(0), r(1)], r(1), r(2)).unwrap();
    /// assert_eq!(f.polynomial().len(), 3);
    /// # }
    /// ```
    /// # See also
    /// [`NumberField::interval`].
    #[must_use]
    pub fn polynomial(&self) -> &[BigRatio] {
        &self.poly
    }

    /// The interval `(low, high)` that selects the root.
    /// # Usage
    /// Use it to read the isolating interval.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::{BigRatio, NumberField};
    /// let r = BigRatio::from_i64;
    /// let f = NumberField::new(&[r(-2), r(0), r(1)], r(1), r(2)).unwrap();
    /// assert_eq!(f.interval().0.to_string(), "1");
    /// # }
    /// ```
    /// # See also
    /// [`NumberField::polynomial`].
    #[must_use]
    pub fn interval(&self) -> (&BigRatio, &BigRatio) {
        (&self.low, &self.high)
    }

    /// The generator `t` as a value of this field.
    /// # Usage
    /// Use it to get the root `t` as a value, the base of all other values.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use std::sync::Arc;
    /// use ricemath_algebras::{BigRatio, NumberField};
    /// let r = BigRatio::from_i64;
    /// let f = Arc::new(NumberField::new(&[r(-2), r(0), r(1)], r(1), r(2)).unwrap());
    /// let t = NumberField::generator(&f).unwrap();
    /// assert!((t.to_f64() - 2.0_f64.sqrt()).abs() < 1e-15);
    /// # }
    /// ```
    /// # Errors
    /// `NoValue` never for a valid field; kept for a uniform signature.
    /// # See also
    /// [`Algebraic::new`].
    pub fn generator(field: &Arc<Self>) -> Result<Algebraic, Error> {
        Algebraic::new(field, &[zero(), one()])
    }

    /// The field of `sqrt(a) + sqrt(b)` with its two roots: returns `(field, sqrt(a), sqrt(b))`.
    ///
    /// The polynomial is `x^4 - 2 (a + b) x^2 + (a - b)^2`, and `sqrt(a) = (t^2 + a - b) / (2 t)`,
    /// `sqrt(b) = (t^2 - a + b) / (2 t)` (derived for this row; read: via the task text).
    /// **Range:** `a > 0`, `b > 0`, and none of `a`, `b`, `a b` is a perfect square.
    /// # Usage
    /// Use it to work with sqrt(a) and sqrt(b) together, exactly.
    /// # Errors
    /// `InvalidInput` (`a` or `b`) for a value that is not positive or a square, (`b`) when
    /// `a b` is a square.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::NumberField;
    /// let (_, sa, sb) = NumberField::square_roots(2, 3).unwrap();
    /// assert!((sa.to_f64() - 2.0_f64.sqrt()).abs() < 1e-15);
    /// assert!((sb.to_f64() - 3.0_f64.sqrt()).abs() < 1e-15);
    /// # }
    /// ```
    /// # See also
    /// [`NumberField::new`].
    pub fn square_roots(a: i64, b: i64) -> Result<(Arc<Self>, Algebraic, Algebraic), Error> {
        if a <= 0 {
            return Err(invalid("a", "must be positive"));
        }
        if b <= 0 {
            return Err(invalid("b", "must be positive"));
        }
        let (ra, rb) = (isqrt(i128::from(a)), isqrt(i128::from(b)));
        if ra * ra == i128::from(a) {
            return Err(invalid("a", "must not be a perfect square"));
        }
        if rb * rb == i128::from(b) {
            return Err(invalid("b", "must not be a perfect square"));
        }
        let ab = i128::from(a) * i128::from(b);
        let rab = isqrt(ab);
        if rab * rab == ab {
            return Err(invalid("b", "a b must not be a perfect square"));
        }
        let (fa, fb) = (BigRatio::from_i64(a), BigRatio::from_i64(b));
        let sum = &fa + &fb;
        let diff = &fa - &fb;
        let poly = vec![
            &diff * &diff,
            zero(),
            &BigRatio::from_i64(-2) * &sum,
            zero(),
            one(),
        ];
        let m = isqrt(i128::from(a.max(b)));
        let low = BigRatio::from_decimal(&(m + 1).to_string(), "1")?;
        let high = BigRatio::from_decimal(&(ra + rb + 2).to_string(), "1")?;
        let field = Arc::new(Self::new(&poly, low, high)?);
        let t = Self::generator(&field)?;
        let t2 = t.try_mul(&t)?;
        let two_t_inv = t.try_mul(&Algebraic::from_i64(2))?.inverse()?;
        let ca = Algebraic::from_ratio(&diff);
        let sqrt_a = t2.try_add(&ca)?.try_mul(&two_t_inv)?;
        let sqrt_b = t2.try_sub(&ca)?.try_mul(&two_t_inv)?;
        Ok((field, sqrt_a, sqrt_b))
    }
}

fn isqrt(n: i128) -> i128 {
    if n < 2 {
        return n;
    }
    let mut x = n;
    let mut y = n / 2 + 1;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

/// A value `c_0 + c_1 t + ... + c_(d-1) t^(d-1)` of a [`NumberField`], with `BigRatio`
/// coefficients, or a plain fraction that belongs to no field yet.
///
/// A plain fraction meets any field in a sum or a product (it is promoted). Two values of
/// different fields give an error. Equality is exact: two values are equal when their
/// difference is zero in `Q(t)`, even if their coefficient lists differ (the polynomial may be
/// reducible). Available with the feature `exact`.
#[derive(Clone, Debug)]
pub struct Algebraic {
    field: Option<Arc<NumberField>>,
    c: Poly,
}

fn join(a: &Algebraic, b: &Algebraic) -> Result<Option<Arc<NumberField>>, Error> {
    match (&a.field, &b.field) {
        (Some(x), Some(y)) => {
            if Arc::ptr_eq(x, y) || x == y {
                Ok(Some(Arc::clone(x)))
            } else {
                Err(invalid(
                    "field",
                    "the values belong to different number fields",
                ))
            }
        }
        (Some(x), None) | (None, Some(x)) => Ok(Some(Arc::clone(x))),
        (None, None) => Ok(None),
    }
}

impl Algebraic {
    fn build(field: Option<Arc<NumberField>>, c: Poly) -> Self {
        let mut c = match &field {
            Some(f) => pdivrem(&c, &f.poly).map_or(c, |(_, r)| r),
            None => c,
        };
        let width = field.as_ref().map_or(1, |f| f.degree());
        c.resize(width, zero());
        Self { field, c }
    }

    /// The value with the given coefficients (constant term first) in `field`.
    /// **Range:** at most `degree` coefficients.
    /// # Usage
    /// Use it to build the exact object from checked input.
    /// # Errors
    /// `InvalidInput` (`coeffs`) when there are more coefficients than the degree.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use std::sync::Arc;
    /// use ricemath_algebras::{Algebraic, BigRatio, NumberField};
    /// let r = BigRatio::from_i64;
    /// let f = Arc::new(NumberField::new(&[r(-2), r(0), r(1)], r(1), r(2)).unwrap());
    /// let v = Algebraic::new(&f, &[r(1), r(1)]).unwrap(); // 1 + t
    /// assert!((v.to_f64() - (1.0 + 2.0_f64.sqrt())).abs() < 1e-15);
    /// # }
    /// ```
    /// # See also
    /// [`NumberField::generator`], [`Algebraic::from_ratio`].
    pub fn new(field: &Arc<NumberField>, coeffs: &[BigRatio]) -> Result<Self, Error> {
        if coeffs.len() > field.degree() {
            return Err(invalid("coeffs", "more coefficients than the degree"));
        }
        let mut c = coeffs.to_vec();
        trim(&mut c);
        Ok(Self::build(Some(Arc::clone(field)), c))
    }

    /// A plain fraction with no field yet.
    /// # Usage
    /// Use it to embed a plain fraction in the field.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::{Algebraic, BigRatio};
    /// assert_eq!(Algebraic::from_ratio(&BigRatio::from_i64(3)).sign(), 1);
    /// # }
    /// ```
    /// # See also
    /// [`Algebraic::from_i64`].
    #[must_use]
    pub fn from_ratio(r: &BigRatio) -> Self {
        Self::build(None, vec![r.clone()])
    }

    /// A plain integer with no field yet.
    /// # Usage
    /// Use it to embed an integer in the field.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::Algebraic;
    /// assert_eq!(Algebraic::from_i64(-3).sign(), -1);
    /// # }
    /// ```
    /// # See also
    /// [`Algebraic::from_ratio`].
    #[must_use]
    pub fn from_i64(v: i64) -> Self {
        Self::from_ratio(&BigRatio::from_i64(v))
    }

    /// The field, or `None` for a plain fraction.
    /// # Usage
    /// Use it to read the shared field of a value.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::Algebraic;
    /// assert!(Algebraic::from_i64(1).field().is_none());
    /// # }
    /// ```
    /// # See also
    /// [`Algebraic::coefficients`].
    #[must_use]
    pub fn field(&self) -> Option<&Arc<NumberField>> {
        self.field.as_ref()
    }

    /// The coefficients, constant term first (`degree` of them, or one for a plain fraction).
    /// # Usage
    /// Use it to read the coefficients, constant term first.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::Algebraic;
    /// assert_eq!(Algebraic::from_i64(5).coefficients().len(), 1);
    /// # }
    /// ```
    /// # See also
    /// [`Algebraic::field`].
    #[must_use]
    pub fn coefficients(&self) -> &[BigRatio] {
        &self.c
    }

    /// `self + o`.
    /// # Usage
    /// Use it to add two values of one field exactly.
    /// # Errors
    /// `InvalidInput` (`field`) when the fields differ.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::Algebraic;
    /// let s = Algebraic::from_i64(1).try_add(&Algebraic::from_i64(2)).unwrap();
    /// assert_eq!(s, Algebraic::from_i64(3));
    /// # }
    /// ```
    /// # See also
    /// [`Algebraic::try_sub`].
    pub fn try_add(&self, o: &Self) -> Result<Self, Error> {
        Ok(Self::build(join(self, o)?, padd(&self.c, &o.c, false)))
    }

    /// `self - o`.
    /// # Usage
    /// Use it to subtract two values of one field exactly.
    /// # Errors
    /// `InvalidInput` (`field`) when the fields differ.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::Algebraic;
    /// let s = Algebraic::from_i64(1).try_sub(&Algebraic::from_i64(2)).unwrap();
    /// assert_eq!(s, Algebraic::from_i64(-1));
    /// # }
    /// ```
    /// # See also
    /// [`Algebraic::try_add`].
    pub fn try_sub(&self, o: &Self) -> Result<Self, Error> {
        Ok(Self::build(join(self, o)?, padd(&self.c, &o.c, true)))
    }

    /// `-self`.
    /// # Usage
    /// Use it to get the exact negative of a value.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::Algebraic;
    /// assert_eq!(Algebraic::from_i64(1).negated(), Algebraic::from_i64(-1));
    /// # }
    /// ```
    /// # See also
    /// [`Algebraic::try_sub`].
    #[must_use]
    pub fn negated(&self) -> Self {
        Self::build(self.field.clone(), self.c.iter().map(|x| -x).collect())
    }

    /// `self * o`, reduced by the polynomial of the field.
    /// # Usage
    /// Use it to multiply two values of one field exactly.
    /// # Errors
    /// `InvalidInput` (`field`) when the fields differ.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use std::sync::Arc;
    /// use ricemath_algebras::{Algebraic, BigRatio, NumberField};
    /// let r = BigRatio::from_i64;
    /// let f = Arc::new(NumberField::new(&[r(-2), r(0), r(1)], r(1), r(2)).unwrap());
    /// let t = NumberField::generator(&f).unwrap();
    /// assert_eq!(t.try_mul(&t).unwrap(), Algebraic::from_i64(2));
    /// # }
    /// ```
    /// # See also
    /// [`Algebraic::inverse`].
    pub fn try_mul(&self, o: &Self) -> Result<Self, Error> {
        Ok(Self::build(join(self, o)?, pmul(&self.c, &o.c)))
    }

    /// The inverse `1 / self`, by the extended Euclid method on polynomials.
    /// # Usage
    /// Use it to get the exact inverse of a non-zero value.
    /// # Errors
    /// `NoValue` when the value is zero (a zero divisor).
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::Algebraic;
    /// let h = Algebraic::from_i64(2).inverse().unwrap();
    /// assert_eq!(h.coefficients()[0].to_string(), "1/2");
    /// assert!(Algebraic::from_i64(0).inverse().is_err());
    /// # }
    /// ```
    /// # See also
    /// [`Algebraic::try_div`].
    pub fn inverse(&self) -> Result<Self, Error> {
        if self.is_zero_value() {
            return Err(no_value("division by a zero divisor"));
        }
        let Some(f) = &self.field else {
            let c = self.c.first().map_or_else(zero, Clone::clone);
            return Ok(Self::from_ratio(&one().quotient(&c)?));
        };
        let mut q = self.c.clone();
        trim(&mut q);
        let g = pgcd(&q, &f.poly);
        let (h, _) = pdivrem(&f.poly, &g).ok_or_else(|| no_value("division by a zero divisor"))?;
        let (_, q_red) = pdivrem(&q, &h).ok_or_else(|| no_value("division by a zero divisor"))?;
        let (mut old_r, mut r) = (h, q_red);
        let (mut old_s, mut s): (Poly, Poly) = (Vec::new(), vec![one()]);
        while !r.is_empty() {
            let (quo, rem) = pdivrem(&old_r, &r).ok_or_else(|| no_value("zero divisor"))?;
            old_r = core::mem::replace(&mut r, rem);
            let next = padd(&old_s, &pmul(&quo, &s), true);
            old_s = core::mem::replace(&mut s, next);
        }
        let [lead] = old_r.as_slice() else {
            return Err(no_value("division by a zero divisor"));
        };
        let scaled: Poly = old_s
            .iter()
            .map(|x| x.quotient(lead))
            .collect::<Result<_, _>>()?;
        Ok(Self::build(self.field.clone(), scaled))
    }

    /// `self / o`.
    /// # Usage
    /// Use it to divide two values of one field exactly.
    /// # Errors
    /// `InvalidInput` (`field`) when the fields differ; `NoValue` when `o` is zero.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::Algebraic;
    /// let q = Algebraic::from_i64(1).try_div(&Algebraic::from_i64(4)).unwrap();
    /// assert_eq!(q.coefficients()[0].to_string(), "1/4");
    /// # }
    /// ```
    /// # See also
    /// [`Algebraic::inverse`].
    pub fn try_div(&self, o: &Self) -> Result<Self, Error> {
        join(self, o)?;
        self.try_mul(&o.inverse()?)
    }

    fn is_zero_value(&self) -> bool {
        let mut q = self.c.clone();
        trim(&mut q);
        if q.is_empty() {
            return true;
        }
        let Some(f) = &self.field else {
            return false;
        };
        let g = pgcd(&q, &f.poly);
        g.len() > 1 && count_roots(&g, &f.low, &f.high) == 1
    }

    /// Halves the interval of `t` until `stop` holds for the interval of the value.
    fn refine(&self, f: &NumberField, stop: impl Fn(&BigRatio, &BigRatio) -> bool) -> Interval {
        let (mut lo, mut hi) = (f.low.clone(), f.high.clone());
        let lo_sign = sgn(&peval(&f.poly, &lo));
        let mut value = interval_eval(&self.c, &(lo.clone(), hi.clone()));
        for _ in 0..MAX_HALVINGS {
            if stop(&value.0, &value.1) {
                break;
            }
            let mid = &(&lo + &hi) * &half();
            let at_mid = sgn(&peval(&f.poly, &mid));
            if at_mid == 0 {
                let v = peval(&self.c, &mid);
                return (v.clone(), v);
            }
            if at_mid == lo_sign {
                lo = mid;
            } else {
                hi = mid;
            }
            value = interval_eval(&self.c, &(lo.clone(), hi.clone()));
        }
        value
    }

    /// The exact sign of the value: -1, 0 or 1. Zero is found by the gcd with the polynomial of
    /// the field, so a value that is zero in the field but not as a list gives 0.
    /// # Usage
    /// Use it to get the exact sign (-1, 0 or 1) of a value.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use std::sync::Arc;
    /// use ricemath_algebras::{Algebraic, BigRatio, NumberField};
    /// let r = BigRatio::from_i64;
    /// let f = Arc::new(NumberField::new(&[r(-2), r(0), r(1)], r(1), r(2)).unwrap());
    /// let t = NumberField::generator(&f).unwrap();
    /// assert_eq!(t.try_sub(&Algebraic::from_i64(1)).unwrap().sign(), 1);
    /// # }
    /// ```
    /// # See also
    /// [`Algebraic::compare`].
    #[must_use]
    pub fn sign(&self) -> i32 {
        if self.is_zero_value() {
            return 0;
        }
        let Some(f) = &self.field else {
            return self.c.first().map_or(0, sgn);
        };
        let (lo, hi) = self.refine(f, |l, h| sgn(l) > 0 || sgn(h) < 0);
        if sgn(&lo) > 0 {
            1
        } else if sgn(&hi) < 0 {
            -1
        } else {
            0
        }
    }

    /// The exact order of two values.
    /// # Usage
    /// Use it to order two values of one field exactly.
    /// # Errors
    /// `InvalidInput` (`field`) when the fields differ.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use core::cmp::Ordering;
    /// use ricemath_algebras::Algebraic;
    /// let c = Algebraic::from_i64(1).compare(&Algebraic::from_i64(2)).unwrap();
    /// assert_eq!(c, Ordering::Less);
    /// # }
    /// ```
    /// # See also
    /// [`Algebraic::sign`].
    pub fn compare(&self, o: &Self) -> Result<Ordering, Error> {
        Ok(self.try_sub(o)?.sign().cmp(&0))
    }

    /// The value as an `f64`, correctly rounded when the halving limit is not reached (error at
    /// most 1 unit in the last place). **Range:** a result beyond the `f64` range is not
    /// meaningful.
    /// # Usage
    /// Use it to get a float within 1 unit in the last place.
    /// # Examples
    /// ```
    /// # #[cfg(feature = "exact")] {
    /// use ricemath_algebras::Algebraic;
    /// assert_eq!(Algebraic::from_i64(3).to_f64().to_bits(), 3.0_f64.to_bits());
    /// # }
    /// ```
    /// # See also
    /// [`BigRatio::to_f64`].
    #[must_use]
    pub fn to_f64(&self) -> f64 {
        let Some(f) = &self.field else {
            return self.c.first().map_or(0.0, BigRatio::to_f64);
        };
        if self.is_zero_value() {
            return 0.0;
        }
        let (lo, hi) = self.refine(f, |l, h| {
            (sgn(l) > 0 || sgn(h) < 0) && l.to_f64().to_bits() == h.to_f64().to_bits()
        });
        (&(&lo + &hi) * &half()).to_f64()
    }
}

impl PartialEq for Algebraic {
    fn eq(&self, o: &Self) -> bool {
        self.try_sub(o).is_ok_and(|d| d.is_zero_value())
    }
}

impl fmt::Display for Algebraic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut parts: Vec<String> = Vec::new();
        for (k, c) in self.c.iter().enumerate() {
            if is_zero(c) {
                continue;
            }
            let t = match k {
                0 => String::new(),
                1 => "t".into(),
                _ => alloc::format!("t^{k}"),
            };
            parts.push(if k == 0 {
                alloc::format!("{c}")
            } else if *c == one() {
                t
            } else {
                alloc::format!("{c}*{t}")
            });
        }
        if parts.is_empty() {
            write!(f, "0")
        } else {
            write!(f, "{}", parts.join(" + "))
        }
    }
}

impl ExactScalar for Algebraic {
    fn exact_zero() -> Self {
        Self::from_i64(0)
    }
    fn exact_one() -> Self {
        Self::from_i64(1)
    }
    fn exact_add(&self, o: &Self) -> Option<Self> {
        self.try_add(o).ok()
    }
    fn exact_sub(&self, o: &Self) -> Option<Self> {
        self.try_sub(o).ok()
    }
    fn exact_mul(&self, o: &Self) -> Option<Self> {
        self.try_mul(o).ok()
    }
    fn exact_neg(&self) -> Option<Self> {
        Some(self.negated())
    }
    fn exact_div(&self, o: &Self) -> Option<Self> {
        self.try_div(o).ok()
    }
}

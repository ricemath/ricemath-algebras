//! Guaranteed interval bounds: `Interval`, the products and norms on intervals, a bound for one
//! bracketing, a bound for every bracketing, and `is_zero`.
//!
//! The tests are in `tests/interval.rs`.
//!
//! Citations: none (`read: none`); every formula is derived here and tested exactly.
//!
//! # Interval
//! An [`Interval`] holds a lower and an upper end, both finite floats. Each operation rounds
//! outward: the result holds every value that the exact operation gives for exact values inside
//! the inputs. `libm` has no directed rounding, so an end that is not shown exact moves by one step
//! to the next float below (lower end) or above (upper end). The step is
//! `max(|x| EPSILON, MIN_POSITIVE EPSILON)`: at least one unit in the last place and at most two.
//! An end is not moved when the operation is shown exact (a sum by the two-sum error, a product by
//! the Dekker split, a quotient by its product back). Inputs that are small integers therefore
//! give intervals of width 0.
//!
//! # A bound is not a standard uncertainty
//! A bound holds with certainty; it is not a spread of a distribution. See
//! `docs/guide/bounds-and-standard-uncertainty.md`.
//!
//! # One bracketing, and all bracketings
//! [`evaluate_interval`] bounds the expression with the brackets that it has: the bound holds for
//! that bracketing only. From the octonions on, `(ab)c` and `a(bc)` differ, so the bound of one
//! bracketing does not hold for another. [`product_all_orders_interval`] gives one bound for every
//! bracketing of a product of `n` factors in the given order. For each run of neighbours it takes
//! the hull over each split of the product of the two hulls: `n^3` interval products, and no list
//! of the Catalan number of trees. This bound is safe, but it can be wider than the true spread of
//! the bracketings, because the hull of a run forgets which values go together.
//!
//! # Zero
//! [`is_zero`] answers certainly zero, certainly not zero, or not decided.

use crate::error::{invalid, no_value, overflow};
use crate::expression::{Step, check_expression};
use crate::{Error, Float, MAX_DIM, Signature, cd};

/// A closed interval `[lo, hi]` of finite floats, `lo <= hi`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval<T> {
    lo: T,
    hi: T,
}

/// The answer of [`is_zero`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zeroness {
    /// Every component is exactly the interval `[0, 0]`.
    Zero,
    /// At least one component interval does not hold 0.
    NonZero,
    /// Every component holds 0, and one is wider than a point.
    Unknown,
}

fn finite<T: Float>(x: T) -> Result<T, Error> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err(overflow())
    }
}

fn is_zero_f<T: Float>(x: T) -> bool {
    x.abs() <= T::ZERO
}

fn step_size<T: Float>(x: T) -> T {
    let tiny = T::MIN_POSITIVE * T::EPSILON;
    let d = x.abs() * T::EPSILON;
    if d > tiny { d } else { tiny }
}

/// `(next below, next above)` of `v`, or `(v, v)` when the operation is exact.
fn pair<T: Float>(v: T, exact: bool) -> Result<(T, T), Error> {
    let v = finite(v)?;
    if exact {
        return Ok((v, v));
    }
    let d = step_size(v);
    Ok((finite(v - d)?, finite(v + d)?))
}

fn add_pair<T: Float>(a: T, b: T) -> Result<(T, T), Error> {
    let s = a + b;
    let bb = s - a;
    let err = (a - (s - bb)) + (b - bb);
    pair(s, is_zero_f(err))
}

fn split<T: Float>(a: T) -> (T, T) {
    let factor = T::from_f64(f64::from(1u32 << T::MANTISSA_DIGITS.div_ceil(2)) + 1.0);
    let c = factor * a;
    let hi = c - (c - a);
    (hi, a - hi)
}

/// `(a b, true)` when the float product is exact.
fn mul_exact_flag<T: Float>(a: T, b: T) -> (T, bool) {
    let p = a * b;
    if is_zero_f(a) || is_zero_f(b) {
        return (p, true);
    }
    let floor = T::MIN_POSITIVE / (T::EPSILON * T::EPSILON);
    if !p.is_finite() || p.abs() < floor {
        return (p, false);
    }
    let (ah, al) = split(a);
    let (bh, bl) = split(b);
    let err = ((ah * bh - p) + ah * bl + al * bh) + al * bl;
    (p, err.is_finite() && is_zero_f(err))
}

fn mul_pair<T: Float>(a: T, b: T) -> Result<(T, T), Error> {
    let (p, ex) = mul_exact_flag(a, b);
    pair(p, ex)
}

fn div_pair<T: Float>(a: T, b: T) -> Result<(T, T), Error> {
    let q = finite(a / b)?;
    if is_zero_f(a) {
        return Ok((q, q));
    }
    let (p, ex) = mul_exact_flag(q, b);
    pair(q, ex && is_zero_f(p - a))
}

fn lower_upper<T: Float>(c: [(T, T); 4]) -> (T, T) {
    let mut lo = c[0].0;
    let mut hi = c[0].1;
    for (l, h) in c {
        if l < lo {
            lo = l;
        }
        if h > hi {
            hi = h;
        }
    }
    (lo, hi)
}

impl<T: Float> Interval<T> {
    /// The interval `[lo, hi]`.
    ///
    /// # Usage
    ///
    /// Build an interval from two finite ends with `lo <= hi`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_algebras::interval::Interval;
    /// let x = Interval::new(1.0f64, 2.0).unwrap();
    /// assert_eq!(x.hi(), 2.0);
    /// assert!(Interval::new(2.0f64, 1.0).is_err());
    /// ```
    ///
    /// # References
    ///
    /// - method: `docs/methods/interval.md#intervalnew`
    ///
    /// # See also
    ///
    /// [`Interval::point`].
    ///
    /// # Errors
    /// [`Error::InvalidInput`] when an end is not finite or `lo > hi`.
    pub fn new(lo: T, hi: T) -> Result<Self, Error> {
        if !lo.is_finite() || !hi.is_finite() {
            return Err(invalid("lo", "an end is not finite"));
        }
        if lo > hi {
            return Err(invalid("lo", "the lower end is above the upper end"));
        }
        Ok(Self { lo, hi })
    }

    /// The interval `[x, x]`; `x` must be finite for a meaningful value.
    ///
    /// # Usage
    ///
    /// Lift an exact number to an interval of width 0.
    ///
    /// # Examples
    /// ```
    /// use ricemath_algebras::interval::Interval;
    /// let x = Interval::point(3.0f64);
    /// assert_eq!(x.lo(), x.hi());
    /// ```
    ///
    /// # References
    ///
    /// - method: `docs/methods/interval.md#intervalpoint`
    ///
    /// # See also
    ///
    /// [`Interval::new`].
    #[must_use]
    pub fn point(x: T) -> Self {
        Self { lo: x, hi: x }
    }

    /// The lower end.
    ///
    /// # Usage
    ///
    /// Read the lower end of the interval.
    ///
    /// # Examples
    /// ```
    /// use ricemath_algebras::interval::Interval;
    /// assert_eq!(Interval::new(1.0f64, 2.0).unwrap().lo(), 1.0);
    /// ```
    ///
    /// # References
    ///
    /// - method: `docs/methods/interval.md#intervallo`
    ///
    /// # See also
    ///
    /// [`Interval::hi`].
    #[must_use]
    pub fn lo(&self) -> T {
        self.lo
    }

    /// The upper end.
    ///
    /// # Usage
    ///
    /// Read the upper end of the interval.
    ///
    /// # Examples
    /// ```
    /// use ricemath_algebras::interval::Interval;
    /// assert_eq!(Interval::new(1.0f64, 2.0).unwrap().hi(), 2.0);
    /// ```
    ///
    /// # References
    ///
    /// - method: `docs/methods/interval.md#intervalhi`
    ///
    /// # See also
    ///
    /// [`Interval::lo`].
    #[must_use]
    pub fn hi(&self) -> T {
        self.hi
    }

    /// `hi - lo` (rounded to nearest; for information, not a bound).
    ///
    /// # Usage
    ///
    /// Read the size of the interval, for display only.
    ///
    /// # Examples
    /// ```
    /// use ricemath_algebras::interval::Interval;
    /// assert_eq!(Interval::new(1.0f64, 3.0).unwrap().width(), 2.0);
    /// ```
    ///
    /// # References
    ///
    /// - method: `docs/methods/interval.md#intervalwidth`
    ///
    /// # See also
    ///
    /// [`Interval::contains`].
    #[must_use]
    pub fn width(&self) -> T {
        self.hi - self.lo
    }

    /// True when `lo <= x <= hi`.
    ///
    /// # Usage
    ///
    /// Test whether a number is inside the interval.
    ///
    /// # Examples
    /// ```
    /// use ricemath_algebras::interval::Interval;
    /// let x = Interval::new(1.0f64, 2.0).unwrap();
    /// assert!(x.contains(1.5));
    /// assert!(!x.contains(2.5));
    /// ```
    ///
    /// # References
    ///
    /// - method: `docs/methods/interval.md#intervalcontains`
    ///
    /// # See also
    ///
    /// [`Interval::width`].
    #[must_use]
    pub fn contains(&self, x: T) -> bool {
        self.lo <= x && x <= self.hi
    }

    fn hull(self, o: Self) -> Self {
        Self {
            lo: if o.lo < self.lo { o.lo } else { self.lo },
            hi: if o.hi > self.hi { o.hi } else { self.hi },
        }
    }

    fn neg(self) -> Self {
        Self {
            lo: -self.hi,
            hi: -self.lo,
        }
    }

    pub(crate) fn add(self, o: Self) -> Result<Self, Error> {
        Ok(Self {
            lo: add_pair(self.lo, o.lo)?.0,
            hi: add_pair(self.hi, o.hi)?.1,
        })
    }

    pub(crate) fn sub(self, o: Self) -> Result<Self, Error> {
        self.add(o.neg())
    }

    pub(crate) fn mul(self, o: Self) -> Result<Self, Error> {
        let (lo, hi) = lower_upper([
            mul_pair(self.lo, o.lo)?,
            mul_pair(self.lo, o.hi)?,
            mul_pair(self.hi, o.lo)?,
            mul_pair(self.hi, o.hi)?,
        ]);
        Ok(Self { lo, hi })
    }

    /// The square: nonnegative, and tighter than `self.mul(self)`.
    pub(crate) fn sqr(self) -> Result<Self, Error> {
        let (a, b) = (mul_pair(self.lo, self.lo)?, mul_pair(self.hi, self.hi)?);
        if self.lo >= T::ZERO {
            Ok(Self { lo: a.0, hi: b.1 })
        } else if self.hi <= T::ZERO {
            Ok(Self { lo: b.0, hi: a.1 })
        } else {
            Ok(Self {
                lo: T::ZERO,
                hi: if a.1 > b.1 { a.1 } else { b.1 },
            })
        }
    }

    fn holds_zero(self) -> bool {
        self.lo <= T::ZERO && self.hi >= T::ZERO
    }

    /// Quotient by an interval that does not hold 0.
    fn div(self, o: Self) -> Result<Self, Error> {
        if o.holds_zero() {
            return Err(no_value("the divisor interval holds 0"));
        }
        let (lo, hi) = lower_upper([
            div_pair(self.lo, o.lo)?,
            div_pair(self.lo, o.hi)?,
            div_pair(self.hi, o.lo)?,
            div_pair(self.hi, o.hi)?,
        ]);
        Ok(Self { lo, hi })
    }
}

fn check_iv<T: Float>(sig: &Signature, name: &'static str, x: &[Interval<T>]) -> Result<(), Error> {
    if x.len() == sig.dim() {
        Ok(())
    } else {
        Err(invalid(
            name,
            "length is not the dimension of the signature",
        ))
    }
}

fn check_room<T>(out: &[Interval<T>], n: usize) -> Result<(), Error> {
    if out.len() >= n {
        Ok(())
    } else {
        Err(invalid(
            "out",
            "must hold at least the dimension of the signature",
        ))
    }
}

fn zeros<T: Float>() -> [Interval<T>; MAX_DIM] {
    [Interval::point(T::ZERO); MAX_DIM]
}

fn head<T>(x: &[T], n: usize) -> Result<&[T], Error> {
    x.get(..n).ok_or_else(|| invalid("sig", "too large"))
}

fn copy_out<T: Float>(src: &[Interval<T>], out: &mut [Interval<T>]) -> Result<(), Error> {
    check_room(out, src.len())?;
    for (o, s) in out.iter_mut().zip(src) {
        *o = *s;
    }
    Ok(())
}

fn mul_core<T: Float>(
    sig: &Signature,
    a: &[Interval<T>],
    b: &[Interval<T>],
    out: &mut [Interval<T>],
) -> Result<(), Error> {
    let mut acc = zeros::<T>();
    for (i, ai) in a.iter().enumerate() {
        for (j, bj) in b.iter().enumerate() {
            let s = cd::sign(sig, i, j);
            if s == 0 {
                continue;
            }
            let p = ai.mul(*bj)?;
            if let Some(slot) = acc.get_mut(i ^ j) {
                *slot = if s > 0 { slot.add(p)? } else { slot.sub(p)? };
            }
        }
    }
    copy_out(head(&acc, sig.dim())?, out)
}

/// The product `a b` with outward rounding: each component of the exact product of any elements
/// inside `a` and `b` is inside the component of `out`.
///
/// Method: the terms `s_ij a_i b_j` of [`crate::cd::mul`], each an interval product, summed with
/// interval sums.
///
/// # Usage
///
/// Multiply two elements given by intervals; `out` gets one interval per component.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, interval::{Interval, mul_interval}};
/// let a = [Interval::point(2.0f64)];
/// let b = [Interval::point(3.0f64)];
/// let mut out = [Interval::point(0.0f64)];
/// mul_interval(&Signature::REAL, &a, &b, &mut out).unwrap();
/// assert!(out[0].contains(6.0));
/// ```
///
/// # References
///
/// - method: `docs/methods/interval.md#mul_interval`
///
/// # See also
///
/// [`associator_interval`], [`product_all_orders_interval`].
///
/// # Errors
/// [`Error::InvalidInput`] for a wrong length or a short `out`; [`Error::NoValue`] when an end
/// is not finite.
pub fn mul_interval<T: Float>(
    sig: &Signature,
    a: &[Interval<T>],
    b: &[Interval<T>],
    out: &mut [Interval<T>],
) -> Result<(), Error> {
    check_iv(sig, "a", a)?;
    check_iv(sig, "b", b)?;
    check_room(out, sig.dim())?;
    mul_core(sig, a, b, out)
}

fn conj_core<T: Float>(a: &[Interval<T>], out: &mut [Interval<T>]) -> Result<(), Error> {
    check_room(out, a.len())?;
    for (i, (o, v)) in out.iter_mut().zip(a).enumerate() {
        *o = if i == 0 { *v } else { v.neg() };
    }
    Ok(())
}

/// The conjugate `a*`: the interval of `e_0` is kept, the others change sign (exact).
///
/// # Usage
///
/// Conjugate an element given by intervals; no rounding is needed.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, interval::{Interval, conj_interval}};
/// let a = [Interval::point(2.0f64)];
/// let mut out = [Interval::point(0.0f64)];
/// conj_interval(&Signature::REAL, &a, &mut out).unwrap();
/// assert!(out[0].contains(2.0));
/// ```
///
/// # References
///
/// - method: `docs/methods/interval.md#conj_interval`
///
/// # See also
///
/// [`norm_interval`], [`inverse_interval`].
///
/// # Errors
/// [`Error::InvalidInput`] for a wrong length or a short `out`.
pub fn conj_interval<T: Float>(
    sig: &Signature,
    a: &[Interval<T>],
    out: &mut [Interval<T>],
) -> Result<(), Error> {
    check_iv(sig, "a", a)?;
    conj_core(a, out)
}

fn norm_core<T: Float>(sig: &Signature, a: &[Interval<T>]) -> Result<Interval<T>, Error> {
    let mut acc = Interval::point(T::ZERO);
    for (i, v) in a.iter().enumerate() {
        let w = sig.weight(i);
        if w != 0 {
            let sq = v.sqr()?;
            acc = if w > 0 { acc.add(sq)? } else { acc.sub(sq)? };
        }
    }
    Ok(acc)
}

/// The norm `N(a) = sum_i w_i a_i^2` as an interval. Each square is the square of an interval
/// (nonnegative, tight when the interval holds 0), not the product of two intervals.
///
/// # Usage
///
/// Bound the norm of an element given by intervals.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, interval::{Interval, norm_interval}};
/// let a = [Interval::point(3.0f64)];
/// let n = norm_interval(&Signature::REAL, &a).unwrap();
/// assert!(n.contains(9.0));
/// ```
///
/// # References
///
/// - method: `docs/methods/interval.md#norm_interval`
///
/// # See also
///
/// [`inverse_interval`], [`is_zero`].
///
/// # Errors
/// [`Error::InvalidInput`] for a wrong length; [`Error::NoValue`] when an end is not finite.
pub fn norm_interval<T: Float>(sig: &Signature, a: &[Interval<T>]) -> Result<Interval<T>, Error> {
    check_iv(sig, "a", a)?;
    norm_core(sig, a)
}

fn inverse_core<T: Float>(
    sig: &Signature,
    a: &[Interval<T>],
    out: &mut [Interval<T>],
) -> Result<(), Error> {
    let n = norm_core(sig, a)?;
    if n.holds_zero() {
        return Err(no_value("the norm interval holds 0"));
    }
    let mut c = zeros::<T>();
    let cs = c
        .get_mut(..a.len())
        .ok_or_else(|| invalid("sig", "too large"))?;
    conj_core(a, cs)?;
    check_room(out, a.len())?;
    for (o, v) in out.iter_mut().zip(cs.iter()) {
        *o = v.div(n)?;
    }
    Ok(())
}

/// The inverse `a* / N(a)` as an interval.
///
/// # Usage
///
/// Bound the inverse of an element given by intervals; it fails when the element may be zero.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, interval::{Interval, inverse_interval}};
/// let a = [Interval::point(4.0f64)];
/// let mut out = [Interval::point(0.0f64)];
/// inverse_interval(&Signature::REAL, &a, &mut out).unwrap();
/// assert!(out[0].contains(0.25));
/// let z = [Interval::new(-1.0f64, 1.0).unwrap()];
/// assert!(inverse_interval(&Signature::REAL, &z, &mut out).is_err());
/// ```
///
/// # References
///
/// - method: `docs/methods/interval.md#inverse_interval`
///
/// # See also
///
/// [`norm_interval`], [`conj_interval`].
///
/// # Errors
/// [`Error::InvalidInput`] for a wrong length or a short `out`; [`Error::NoValue`] when the norm
/// interval holds 0 (the inverse may not exist) or an end is not finite.
pub fn inverse_interval<T: Float>(
    sig: &Signature,
    a: &[Interval<T>],
    out: &mut [Interval<T>],
) -> Result<(), Error> {
    check_iv(sig, "a", a)?;
    inverse_core(sig, a, out)
}

/// The associator `(a b) c - a (b c)` as an interval; it holds for exact elements inside the
/// inputs.
///
/// # Usage
///
/// Bound the failure of associativity for three elements given by intervals.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, interval::{Interval, associator_interval}};
/// let x = [Interval::point(2.0f64)];
/// let mut out = [Interval::point(1.0f64)];
/// associator_interval(&Signature::REAL, &x, &x, &x, &mut out).unwrap();
/// assert!(out[0].contains(0.0));
/// ```
///
/// # References
///
/// - method: `docs/methods/interval.md#associator_interval`
///
/// # See also
///
/// [`mul_interval`], [`product_all_orders_interval`].
///
/// # Errors
/// [`Error::InvalidInput`] for a wrong length or a short `out`; [`Error::NoValue`] when an end
/// is not finite.
pub fn associator_interval<T: Float>(
    sig: &Signature,
    a: &[Interval<T>],
    b: &[Interval<T>],
    c: &[Interval<T>],
    out: &mut [Interval<T>],
) -> Result<(), Error> {
    check_iv(sig, "a", a)?;
    check_iv(sig, "b", b)?;
    check_iv(sig, "c", c)?;
    let n = sig.dim();
    check_room(out, n)?;
    let (mut t1, mut t2) = (zeros::<T>(), zeros::<T>());
    let (mut l, mut r) = (zeros::<T>(), zeros::<T>());
    mul_core(sig, a, b, &mut t1)?;
    mul_core(sig, head(&t1, n)?, c, &mut l)?;
    mul_core(sig, b, c, &mut t2)?;
    mul_core(sig, a, head(&t2, n)?, &mut r)?;
    for ((o, x), y) in out.iter_mut().zip(l.iter()).zip(r.iter()).take(n) {
        *o = x.sub(*y)?;
    }
    Ok(())
}

fn slot<T>(stack: &[T], k: usize, dim: usize) -> Result<&[T], Error> {
    stack
        .get(k * dim..(k + 1) * dim)
        .ok_or_else(|| invalid("stack", "too small"))
}

fn slot_mut<T>(stack: &mut [T], k: usize, dim: usize) -> Result<&mut [T], Error> {
    stack
        .get_mut(k * dim..(k + 1) * dim)
        .ok_or_else(|| invalid("stack", "too small"))
}

/// Evaluates an expression of [`crate::expression`] on intervals.
///
/// The bound holds for **that bracketing only**: the expression keeps its brackets, and another
/// bracketing of the same factors can give a value outside the bound (from the octonions on).
/// Use [`product_all_orders_interval`] for a bound over every bracketing.
///
/// `stack` holds `depth * dim` intervals, where `depth` is the value of
/// [`crate::expression::check_expression`].
///
/// # Usage
///
/// Bound an expression with its own brackets, on inputs given by intervals.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, expression::{Step, check_expression}};
/// use ricemath_algebras::interval::{Interval, evaluate_interval};
/// let steps = [Step::Input(0), Step::Input(1), Step::Mul];
/// let depth = check_expression(&steps, 2).unwrap();
/// let a = [Interval::point(2.0f64)];
/// let b = [Interval::point(3.0f64)];
/// let mut stack = vec![Interval::point(0.0f64); depth];
/// let mut out = [Interval::point(0.0f64)];
/// evaluate_interval(&Signature::REAL, &steps, &[&a, &b], &mut stack, &mut out).unwrap();
/// assert!(out[0].contains(6.0));
/// ```
///
/// # References
///
/// - method: `docs/methods/interval.md#evaluate_interval`
///
/// # See also
///
/// [`product_all_orders_interval`], [`crate::expression::evaluate`].
///
/// # Errors
/// [`Error::InvalidInput`] for a bad expression, a short stack or output, a missing input or an
/// input of the wrong length; [`Error::NoValue`] when an end is not finite or an inverse has a
/// norm interval that holds 0.
pub fn evaluate_interval<T: Float>(
    sig: &Signature,
    steps: &[Step],
    inputs: &[&[Interval<T>]],
    stack: &mut [Interval<T>],
    out: &mut [Interval<T>],
) -> Result<(), Error> {
    let dim = sig.dim();
    let depth = check_expression(steps, inputs.len()).map_err(|e| invalid("steps", e.reason))?;
    check_room(out, dim)?;
    if stack.len() < depth * dim {
        return Err(invalid("stack", "too small for the expression"));
    }
    for x in inputs {
        check_iv(sig, "inputs", x)?;
    }
    let mut sp = 0usize;
    let mut tmp = zeros::<T>();
    for s in steps {
        match *s {
            Step::Input(k) => {
                let x = inputs.get(k).ok_or_else(|| invalid("inputs", "missing"))?;
                slot_mut(stack, sp, dim)?.copy_from_slice(x);
                sp += 1;
            }
            Step::Mul | Step::Add | Step::Sub => {
                let a = slot(stack, sp - 2, dim)?;
                let b = slot(stack, sp - 1, dim)?;
                let t = tmp
                    .get_mut(..dim)
                    .ok_or_else(|| invalid("sig", "too large"))?;
                match *s {
                    Step::Mul => mul_core(sig, a, b, t)?,
                    Step::Add => {
                        for ((o, x), y) in t.iter_mut().zip(a).zip(b) {
                            *o = x.add(*y)?;
                        }
                    }
                    _ => {
                        for ((o, x), y) in t.iter_mut().zip(a).zip(b) {
                            *o = x.sub(*y)?;
                        }
                    }
                }
                sp -= 1;
                slot_mut(stack, sp - 1, dim)?.copy_from_slice(t);
            }
            Step::Neg | Step::Conj | Step::Inv => {
                let a = slot(stack, sp - 1, dim)?;
                let t = tmp
                    .get_mut(..dim)
                    .ok_or_else(|| invalid("sig", "too large"))?;
                match *s {
                    Step::Neg => {
                        for (o, x) in t.iter_mut().zip(a) {
                            *o = x.neg();
                        }
                    }
                    Step::Conj => conj_core(a, t)?,
                    _ => inverse_core(sig, a, t)?,
                }
                slot_mut(stack, sp - 1, dim)?.copy_from_slice(t);
            }
        }
    }
    copy_out(slot(stack, 0, dim)?, out)
}

/// One bound that holds for every bracketing of the product `f_0 f_1 ... f_{n-1}` in the given
/// order, for exact factors inside the given intervals.
///
/// Method: `H(i, i)` is the factor `i`. For a run `i..=j`, `H(i, j)` is the componentwise hull over
/// the splits `k` of `H(i, k) H(k + 1, j)` (interval products). That is `n^3` interval products,
/// and no list of the Catalan number of trees. The bound is safe: every bracketing of the run is a
/// product of a bracketing of each part, and the interval product is monotone. It can be wider
/// than the true spread, because the hull of a part forgets which values go together. When every
/// product is exact (small integers), the width is 0 in an associative algebra.
///
/// `work` holds `n * n * dim` intervals (the run `i..=j` is at `(i * n + j) * dim`). `out` gets
/// `H(0, n - 1)`.
///
/// # Usage
///
/// Get one bound that holds for every bracketing of a product of `n` factors in the given order.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, interval::{Interval, product_all_orders_interval}};
/// let f = [Interval::point(2.0f64)];
/// let mut work = vec![Interval::point(0.0f64); 9];
/// let mut out = [Interval::point(0.0f64)];
/// product_all_orders_interval(&Signature::REAL, &[&f, &f, &f], &mut work, &mut out).unwrap();
/// assert!(out[0].contains(8.0));
/// ```
///
/// # References
///
/// - method: `docs/methods/interval.md#product_all_orders_interval`
///
/// # See also
///
/// [`evaluate_interval`], [`associator_interval`].
///
/// # Errors
/// [`Error::InvalidInput`] for no factor, a factor of the wrong length, or a short `work` or `out`;
/// [`Error::NoValue`] when an end is not finite.
pub fn product_all_orders_interval<T: Float>(
    sig: &Signature,
    factors: &[&[Interval<T>]],
    work: &mut [Interval<T>],
    out: &mut [Interval<T>],
) -> Result<(), Error> {
    let dim = sig.dim();
    let n = factors.len();
    if n == 0 {
        return Err(invalid("factors", "at least one factor is needed"));
    }
    for f in factors {
        check_iv(sig, "factors", f)?;
    }
    check_room(out, dim)?;
    let need = n
        .checked_mul(n)
        .and_then(|v| v.checked_mul(dim))
        .ok_or_else(overflow)?;
    if work.len() < need {
        return Err(invalid("work", "must hold n * n * dim intervals"));
    }
    for (i, f) in factors.iter().enumerate() {
        slot_mut(work, i * n + i, dim)?.copy_from_slice(f);
    }
    for len in 2..=n {
        for i in 0..=(n - len) {
            let j = i + len - 1;
            let mut best = zeros::<T>();
            let mut p = zeros::<T>();
            for k in i..j {
                let l = slot(work, i * n + k, dim)?;
                let r = slot(work, (k + 1) * n + j, dim)?;
                mul_core(sig, l, r, &mut p)?;
                for (b, v) in best.iter_mut().zip(p.iter()).take(dim) {
                    *b = if k == i { *v } else { b.hull(*v) };
                }
            }
            slot_mut(work, i * n + j, dim)?.copy_from_slice(head(&best, dim)?);
        }
    }
    copy_out(slot(work, n - 1, dim)?, out)
}

/// Whether an element given by intervals is zero: [`Zeroness::Zero`] when every component is the
/// point interval `[0, 0]`, [`Zeroness::NonZero`] when a component interval does not hold 0, and
/// [`Zeroness::Unknown`] otherwise.
///
/// # Usage
///
/// Decide whether a result is certainly zero, certainly not zero, or not decided.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, interval::{Interval, Zeroness, is_zero}};
/// let z = [Interval::point(0.0f64)];
/// assert_eq!(is_zero(&Signature::REAL, &z).unwrap(), Zeroness::Zero);
/// let p = [Interval::new(1.0f64, 2.0).unwrap()];
/// assert_eq!(is_zero(&Signature::REAL, &p).unwrap(), Zeroness::NonZero);
/// ```
///
/// # References
///
/// - method: `docs/methods/interval.md#is_zero`
///
/// # See also
///
/// [`norm_interval`], [`Zeroness`].
///
/// # Errors
/// [`Error::InvalidInput`] for a wrong length.
pub fn is_zero<T: Float>(sig: &Signature, a: &[Interval<T>]) -> Result<Zeroness, Error> {
    check_iv(sig, "a", a)?;
    let mut all_zero = true;
    for v in a {
        if !v.holds_zero() {
            return Ok(Zeroness::NonZero);
        }
        if !(is_zero_f(v.lo) && is_zero_f(v.hi)) {
            all_zero = false;
        }
    }
    Ok(if all_zero {
        Zeroness::Zero
    } else {
        Zeroness::Unknown
    })
}

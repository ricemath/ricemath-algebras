//! Integral quaternions (the Hurwitz order) and integral octonions (the E8 lattice).
//!
//! The tests are in `tests/integral.rs`, and the specification is in `spec/integral.yaml`.
//!
//! An element is an array of doubled coordinates (`[i64; 4]` or `[i64; 8]`): the value 1/2 is
//! stored as 1. Every step is checked; an overflow is `Error::NoValue`.
//!
//! Method (derived here; citation: none, read: none, locator: missing).
//! * Hurwitz quaternions: the doubled coordinates are all even or all odd.
//! * Integral octonions: the doubled coordinates are all even, or all odd, or odd exactly on the
//!   set `{0}` plus a line `{i, j, i xor j}` of the table of this crate, or odd exactly on the 4
//!   places left. This set `S` is not closed under the product. For `order` k from 1 to 7 let
//!   `swap_k` exchange the places 0 and k; the order is `{x : swap_k(x) in S}`. A test checks with
//!   all 240 x 240 products that it is closed for each k, and that `S` itself is not.
//! * Nearest element: the set is a union of cosets of the whole-number lattice (4 for the
//!   quaternions, 16 for the octonions). In each coset each coordinate is rounded alone; the
//!   coset with the least squared distance wins. Equal distances: a coordinate at equal distance
//!   goes to the larger value (round half up); equal cosets go to the first in the order of
//!   `coset_code` (whole coordinates first). The squared distance is at most 1/2.
//! * Division with remainder: `q = nearest(a b^-1)`, `r = a - q b` (left: `q = nearest(b^-1 a)`,
//!   `r = a - b q`), so `norm(r) <= norm(b)/2`.
//! * Counts: `24 * (sum of the odd divisors of n)` and `240 * (sum of the cubes of the divisors)`.
//!
//! ```
//! use ricemath_algebras::integral::{hurwitz_mul, hurwitz_norm};
//! // (1 + i + j + k)/2 times itself, doubled coordinates.
//! let w = [1_i64, 1, 1, 1];
//! let w2 = hurwitz_mul(&w, &w)?;
//! assert_eq!(hurwitz_norm(&w2)?, 1);
//! # Ok::<(), ricemath_algebras::Error>(())
//! ```

use crate::cd::mul;
use crate::error::{Error, fit, invalid, no_value};
use crate::exact::Fraction;
use crate::scalar::Scalar;
use crate::signature::Signature;

/// The seven lines `{a, b, a xor b}` of the table, as masks of the places (bit i is place i).
const LINES: [u8; 7] = [
    0b0000_1110,
    0b0011_0010,
    0b1100_0010,
    0b0101_0100,
    0b1010_0100,
    0b1001_1000,
    0b0110_1000,
];

/// The odd-place mask of the coset number `c` (0 to 15): whole coordinates, all halves, the
/// place 0 with a line, then the 4 places left.
fn coset_code(c: usize) -> u8 {
    match c {
        0 => 0,
        1 => 0xFF,
        2..=8 => LINES.get(c - 2).map_or(0, |l| l | 1),
        _ => LINES.get(c - 9).map_or(0, |l| !(l | 1)),
    }
}

fn odd_mask<const N: usize>(x: &[i64; N]) -> u8 {
    let mut m = 0_u8;
    for (i, v) in x.iter().enumerate() {
        if v & 1 != 0 {
            m |= 1_u8 << i;
        }
    }
    m
}

fn swapped(x: &[i64; 8], order: usize) -> [i64; 8] {
    let mut y = *x;
    if let Some(&b) = x.get(order) {
        if let Some(c) = y.first_mut() {
            *c = b;
        }
        if let Some(d) = y.get_mut(order) {
            *d = x.first().copied().unwrap_or(0);
        }
    }
    y
}

fn check_order(order: usize) -> Result<(), Error> {
    if (1..=7).contains(&order) {
        Ok(())
    } else {
        Err(invalid("order", "must be from 1 to 7"))
    }
}

/// True when `x` is in the set `S` (before the exchange of places).
fn in_s(x: &[i64; 8]) -> bool {
    let m = odd_mask(x);
    (0..16).any(|c| coset_code(c) == m)
}

/// Whether `x` is a Hurwitz quaternion: all doubled coordinates have the same parity.
///
/// # References
///
/// - method: `docs/methods/integral.md#is_hurwitz`
#[must_use]
/// # Usage
/// Pass doubled coordinates (the value 1/2 is stored as 1).
/// # Examples
/// ```
/// use ricemath_algebras::integral::is_hurwitz;
/// assert!(is_hurwitz(&[1, 1, 1, 1]));
/// assert!(!is_hurwitz(&[1, 0, 0, 0]));
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # See also
/// [`hurwitz_mul`], [`hurwitz_norm`], [`hurwitz_nearest`].
pub fn is_hurwitz(x: &[i64; 4]) -> bool {
    let m = odd_mask(x);
    m == 0 || m == 0b1111
}

/// Whether `x` is an integral octonion of the order `order` (1 to 7).
/// # Usage
/// Pass doubled coordinates (the value 1/2 is stored as 1).
/// # Errors
/// `InvalidInput` when `order` is not from 1 to 7.
/// # Examples
/// ```
/// use ricemath_algebras::integral::is_integral_octonion;
/// assert!(is_integral_octonion(1, &[2, 0, 0, 0, 0, 0, 0, 0])?);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/integral.md#is_integral_octonion`
///
/// # See also
/// [`integral_octonion_mul`], [`octonion_norm`], [`octonion_nearest`].
pub fn is_integral_octonion(order: usize, x: &[i64; 8]) -> Result<bool, Error> {
    check_order(order)?;
    Ok(in_s(&swapped(x, order)))
}

fn halve(v: i64) -> Result<i64, Error> {
    if v & 1 != 0 {
        return Err(invalid("a", "product is not integral"));
    }
    Ok(v / 2)
}

/// The product of two Hurwitz quaternions, in doubled coordinates.
/// # Usage
/// Pass doubled coordinates (the value 1/2 is stored as 1).
/// # Errors
/// `InvalidInput` for an input that is not a Hurwitz quaternion; `NoValue` on overflow.
/// # Examples
/// ```
/// use ricemath_algebras::integral::hurwitz_mul;
/// assert_eq!(hurwitz_mul(&[0, 2, 0, 0], &[0, 0, 2, 0])?, [0, 0, 0, 2]);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/integral.md#hurwitz_mul`
///
/// # See also
/// [`hurwitz_mul`], [`hurwitz_norm`], [`hurwitz_nearest`].
pub fn hurwitz_mul(a: &[i64; 4], b: &[i64; 4]) -> Result<[i64; 4], Error> {
    if !is_hurwitz(a) || !is_hurwitz(b) {
        return Err(invalid("a", "not a Hurwitz quaternion"));
    }
    let mut p = [0_i64; 4];
    mul(&Signature::QUATERNION, a, b, &mut p)?;
    for v in &mut p {
        *v = halve(*v)?;
    }
    Ok(p)
}

/// The norm of a Hurwitz quaternion (a whole number).
/// # Usage
/// Pass doubled coordinates (the value 1/2 is stored as 1).
/// # Errors
/// `InvalidInput` for a non-member; `NoValue` on overflow.
/// # Examples
/// ```
/// use ricemath_algebras::integral::hurwitz_norm;
/// assert_eq!(hurwitz_norm(&[1, 1, 1, 1])?, 1);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/integral.md#hurwitz_norm`
///
/// # See also
/// [`hurwitz_mul`], [`hurwitz_norm`], [`hurwitz_nearest`].
pub fn hurwitz_norm(a: &[i64; 4]) -> Result<i64, Error> {
    if !is_hurwitz(a) {
        return Err(invalid("a", "not a Hurwitz quaternion"));
    }
    Ok(sum_squares(a)? / 4)
}

fn sum_squares(a: &[i64]) -> Result<i64, Error> {
    let mut s = 0_i64;
    for &v in a {
        s = fit(s.checked_add(fit(v.checked_mul(v))?))?;
    }
    Ok(s)
}

/// The product of two integral octonions of the order `order`, in doubled coordinates.
/// # Usage
/// Pass doubled coordinates (the value 1/2 is stored as 1).
/// # Errors
/// `InvalidInput` for a bad order or a non-member; `NoValue` on overflow.
/// # Examples
/// ```
/// use ricemath_algebras::integral::integral_octonion_mul;
/// let one = [2, 0, 0, 0, 0, 0, 0, 0];
/// assert_eq!(integral_octonion_mul(1, &one, &one)?, one);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/integral.md#integral_octonion_mul`
///
/// # See also
/// [`integral_octonion_mul`], [`octonion_norm`], [`octonion_nearest`].
pub fn integral_octonion_mul(order: usize, a: &[i64; 8], b: &[i64; 8]) -> Result<[i64; 8], Error> {
    if !is_integral_octonion(order, a)? || !is_integral_octonion(order, b)? {
        return Err(invalid("a", "not an integral octonion of this order"));
    }
    let mut p = [0_i64; 8];
    mul(&Signature::OCTONION, a, b, &mut p)?;
    for v in &mut p {
        *v = halve(*v)?;
    }
    Ok(p)
}

/// The norm of an integral octonion (a whole number).
/// # Usage
/// Pass doubled coordinates (the value 1/2 is stored as 1).
/// # Errors
/// `InvalidInput` for a bad order or a non-member; `NoValue` on overflow.
/// # Examples
/// ```
/// use ricemath_algebras::integral::octonion_norm;
/// assert_eq!(octonion_norm(1, &[2, 0, 0, 0, 0, 0, 0, 0])?, 1);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/integral.md#octonion_norm`
///
/// # See also
/// [`integral_octonion_mul`], [`octonion_norm`], [`octonion_nearest`].
pub fn octonion_norm(order: usize, a: &[i64; 8]) -> Result<i64, Error> {
    if !is_integral_octonion(order, a)? {
        return Err(invalid("a", "not an integral octonion of this order"));
    }
    Ok(sum_squares(a)? / 4)
}

/// Number of Hurwitz quaternions of norm `n`: 24 times the sum of the odd divisors of `n`.
/// # Usage
/// Pass doubled coordinates (the value 1/2 is stored as 1).
/// # Errors
/// `InvalidInput` for `n = 0`; `NoValue` on overflow.
/// # Examples
/// ```
/// use ricemath_algebras::integral::hurwitz_count;
/// assert_eq!(hurwitz_count(3)?, 96);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/integral.md#hurwitz_count`
///
/// # See also
/// [`hurwitz_mul`], [`hurwitz_norm`], [`hurwitz_nearest`].
pub fn hurwitz_count(n: u64) -> Result<u64, Error> {
    if n == 0 {
        return Err(invalid("n", "must be positive"));
    }
    let mut s = 0_u64;
    let mut d = 1_u64;
    while d <= n {
        if n % d == 0 && d % 2 == 1 {
            s = fit(s.checked_add(d))?;
        }
        d += 1;
    }
    fit(s.checked_mul(24))
}

/// Number of integral octonions of norm `n`: 240 times the sum of the cubes of the divisors.
/// # Usage
/// Pass doubled coordinates (the value 1/2 is stored as 1).
/// # Errors
/// `InvalidInput` for `n = 0`; `NoValue` on overflow.
/// # Examples
/// ```
/// use ricemath_algebras::integral::octonion_count;
/// assert_eq!(octonion_count(1)?, 240);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/integral.md#octonion_count`
///
/// # See also
/// [`integral_octonion_mul`], [`octonion_norm`], [`octonion_nearest`].
pub fn octonion_count(n: u64) -> Result<u64, Error> {
    if n == 0 {
        return Err(invalid("n", "must be positive"));
    }
    let mut s = 0_u64;
    let mut d = 1_u64;
    while d <= n {
        if n % d == 0 {
            s = fit(s.checked_add(fit(d.checked_mul(d).and_then(|x| x.checked_mul(d)))?))?;
        }
        d += 1;
    }
    fit(s.checked_mul(240))
}

/// Call `f` once for each Hurwitz quaternion of norm `n` (doubled coordinates).
/// # Usage
/// Pass doubled coordinates (the value 1/2 is stored as 1).
/// # Errors
/// `InvalidInput` for `n = 0`; `NoValue` when `4 n` does not fit.
/// # Examples
/// ```
/// use ricemath_algebras::integral::hurwitz_for_each;
/// let mut n = 0;
/// hurwitz_for_each(1, &mut |_| n += 1)?;
/// assert_eq!(n, 24);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/integral.md#hurwitz_for_each`
///
/// # See also
/// [`hurwitz_mul`], [`hurwitz_norm`], [`hurwitz_nearest`].
pub fn hurwitz_for_each(n: u64, f: &mut dyn FnMut(&[i64; 4])) -> Result<(), Error> {
    let target = target_of(n)?;
    let mut x = [0_i64; 4];
    walk(&mut x, 0, target, f, &|v: &[i64; 4]| is_hurwitz(v));
    Ok(())
}

/// Call `f` once for each integral octonion of the order `order` with norm `n`.
/// # Usage
/// Pass doubled coordinates (the value 1/2 is stored as 1).
/// # Errors
/// `InvalidInput` for a bad order or `n = 0`; `NoValue` when `4 n` does not fit.
/// # Examples
/// ```
/// use ricemath_algebras::integral::octonion_for_each;
/// let mut n = 0;
/// octonion_for_each(1, 1, &mut |_| n += 1)?;
/// assert_eq!(n, 240);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/integral.md#octonion_for_each`
///
/// # See also
/// [`integral_octonion_mul`], [`octonion_norm`], [`octonion_nearest`].
pub fn octonion_for_each(order: usize, n: u64, f: &mut dyn FnMut(&[i64; 8])) -> Result<(), Error> {
    check_order(order)?;
    let target = target_of(n)?;
    let mut x = [0_i64; 8];
    walk(&mut x, 0, target, f, &|v: &[i64; 8]| {
        in_s(&swapped(v, order))
    });
    Ok(())
}

fn target_of(n: u64) -> Result<i64, Error> {
    if n == 0 {
        return Err(invalid("n", "must be positive"));
    }
    i64::try_from(n)
        .ok()
        .and_then(|v| v.checked_mul(4))
        .ok_or_else(|| no_value("norm does not fit"))
}

/// Depth-first walk over doubled vectors with the sum of squares `rest`.
fn walk<const N: usize>(
    x: &mut [i64; N],
    i: usize,
    rest: i64,
    f: &mut dyn FnMut(&[i64; N]),
    member: &dyn Fn(&[i64; N]) -> bool,
) {
    if i == N {
        if rest == 0 && member(x) {
            f(x);
        }
        return;
    }
    let mut v = 0_i64;
    while v * v <= rest {
        for s in [v, -v] {
            if let Some(c) = x.get_mut(i) {
                *c = s;
            }
            walk(x, i + 1, rest - v * v, f, member);
            if v == 0 {
                break;
            }
        }
        v += 1;
    }
    if let Some(c) = x.get_mut(i) {
        *c = 0;
    }
}

/// The `index`-th Hurwitz unit (0 to 23), in the order of `hurwitz_for_each`.
/// # Usage
/// Pass doubled coordinates (the value 1/2 is stored as 1).
/// # Errors
/// `InvalidInput` when `index` is 24 or more.
/// # Examples
/// ```
/// use ricemath_algebras::integral::{hurwitz_norm, hurwitz_unit};
/// assert_eq!(hurwitz_norm(&hurwitz_unit(5)?)?, 1);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/integral.md#hurwitz_unit`
///
/// # See also
/// [`hurwitz_mul`], [`hurwitz_norm`], [`hurwitz_nearest`].
pub fn hurwitz_unit(index: usize) -> Result<[i64; 4], Error> {
    let mut k = 0_usize;
    let mut out = None;
    hurwitz_for_each(1, &mut |u| {
        if k == index {
            out = Some(*u);
        }
        k += 1;
    })?;
    out.ok_or_else(|| invalid("index", "must be below 24"))
}

/// The `index`-th unit (0 to 239) of the order `order`, in the order of `octonion_for_each`.
/// # Usage
/// Pass doubled coordinates (the value 1/2 is stored as 1).
/// # Errors
/// `InvalidInput` for a bad order or when `index` is 240 or more.
/// # Examples
/// ```
/// use ricemath_algebras::integral::{octonion_norm, octonion_unit};
/// assert_eq!(octonion_norm(2, &octonion_unit(2, 100)?)?, 1);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/integral.md#octonion_unit`
///
/// # See also
/// [`integral_octonion_mul`], [`octonion_norm`], [`octonion_nearest`].
pub fn octonion_unit(order: usize, index: usize) -> Result<[i64; 8], Error> {
    let mut k = 0_usize;
    let mut out = None;
    octonion_for_each(order, 1, &mut |u| {
        if k == index {
            out = Some(*u);
        }
        k += 1;
    })?;
    out.ok_or_else(|| invalid("index", "must be below 240"))
}

/// A coordinate type for the nearest-point search: `f64` or `Fraction`.
trait Point: Scalar {
    /// The nearest whole number, halves going up.
    fn round_up(self) -> Result<i64, Error>;
    fn less(self, o: Self) -> bool;
    fn from_half(odd: bool) -> Self;
}

impl Point for f64 {
    fn round_up(self) -> Result<i64, Error> {
        let r = libm::floor(self + 0.5);
        if !(-4.0e18..4.0e18).contains(&r) {
            return Err(no_value("coordinate too large"));
        }
        // r is a whole number in range: rebuild it bit by bit (no cast).
        let mut rest = r.abs();
        let mut m = 0_i64;
        for k in (0..62_i32).rev() {
            let p = libm::ldexp(1.0, k);
            if rest >= p {
                rest -= p;
                m |= 1_i64 << k;
            }
        }
        Ok(if r < 0.0 { -m } else { m })
    }
    fn less(self, o: Self) -> bool {
        self < o
    }
    fn from_half(odd: bool) -> Self {
        if odd { 0.5 } else { 0.0 }
    }
}

impl Point for Fraction {
    fn round_up(self) -> Result<i64, Error> {
        // floor(x + 1/2) = floor((2 num + den) / (2 den))
        let n = fit(self.numer().checked_mul(2))?;
        let n = fit(n.checked_add(self.denom()))?;
        let d = fit(self.denom().checked_mul(2))?;
        i64::try_from(n.div_euclid(d)).map_err(|_| no_value("coordinate too large"))
    }
    fn less(self, o: Self) -> bool {
        self.checked_sub(o).is_some_and(|d| d.numer() < 0)
    }
    fn from_half(odd: bool) -> Self {
        if odd {
            Fraction::new(1, 2).unwrap_or(Fraction::ZERO)
        } else {
            Fraction::ZERO
        }
    }
}

/// Nearest point of the union of cosets with the odd masks `masks`.
fn nearest<S: Point, const N: usize>(
    p: &[S; N],
    masks: &mut dyn Iterator<Item = u8>,
) -> Result<[i64; N], Error> {
    let mut best: Option<(S, [i64; N])> = None;
    for mask in masks {
        let mut dist = S::ZERO;
        let mut cand = [0_i64; N];
        for (i, (&c, slot)) in p.iter().zip(cand.iter_mut()).enumerate() {
            let odd = (mask >> i) & 1 == 1;
            let h = S::from_half(odd);
            let t = fit(c.checked_sub(h))?;
            let m = t.round_up()?;
            let mm: S = small(m)?;
            let d = fit(t.checked_sub(mm))?;
            dist = fit(dist.checked_add(fit(d.checked_mul(d))?))?;
            *slot = fit(fit(m.checked_mul(2))?.checked_add(i64::from(odd)))?;
        }
        let better = best.as_ref().is_none_or(|(bd, _)| dist.less(*bd));
        if better {
            best = Some((dist, cand));
        }
    }
    best.map(|(_, c)| c).ok_or_else(|| no_value("no coset"))
}

/// A whole number as a coordinate, by binary expansion with checked steps.
fn small<S: Scalar>(m: i64) -> Result<S, Error> {
    let mut acc = S::ZERO;
    let mut bit = S::ONE;
    let mut u = m.unsigned_abs();
    while u != 0 {
        if u & 1 == 1 {
            acc = fit(acc.checked_add(bit))?;
        }
        bit = fit(bit.checked_add(bit))?;
        u >>= 1;
    }
    if m < 0 {
        fit(acc.checked_neg())
    } else {
        Ok(acc)
    }
}

/// The nearest Hurwitz quaternion to a float point (doubled coordinates of the result).
/// Equal distances: see the module doc.
/// # Usage
/// Pass doubled coordinates (the value 1/2 is stored as 1).
/// # Errors
/// `InvalidInput` for a point that is not finite; `NoValue` when a coordinate is too large.
/// # Examples
/// ```
/// use ricemath_algebras::integral::hurwitz_nearest;
/// assert_eq!(hurwitz_nearest(&[0.5, 0.5, 0.5, 0.5])?, [1, 1, 1, 1]);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/integral.md#hurwitz_nearest`
///
/// # See also
/// [`hurwitz_mul`], [`hurwitz_norm`], [`hurwitz_nearest`].
pub fn hurwitz_nearest(p: &[f64; 4]) -> Result<[i64; 4], Error> {
    nearest(p, &mut [0_u8, 0b1111].into_iter())
}

/// The nearest Hurwitz quaternion to an exact point.
/// # Usage
/// Pass doubled coordinates (the value 1/2 is stored as 1).
/// # Errors
/// `NoValue` on overflow.
/// # Examples
/// ```
/// use ricemath_algebras::{Fraction, integral::hurwitz_nearest_exact};
/// let half = ricemath_algebras::exact::fraction(1, 2)?;
/// assert_eq!(hurwitz_nearest_exact(&[half; 4])?, [1, 1, 1, 1]);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/integral.md#hurwitz_nearest_exact`
///
/// # See also
/// [`hurwitz_mul`], [`hurwitz_norm`], [`hurwitz_nearest`].
pub fn hurwitz_nearest_exact(p: &[Fraction; 4]) -> Result<[i64; 4], Error> {
    nearest(p, &mut [0_u8, 0b1111].into_iter())
}

fn check_finite(p: &[f64]) -> Result<(), Error> {
    if p.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(invalid("p", "must be finite"))
    }
}

fn octonion_masks() -> impl Iterator<Item = u8> {
    (0..16).map(coset_code)
}

fn octonion_nearest_with<S: Point>(order: usize, p: &[S; 8]) -> Result<[i64; 8], Error> {
    check_order(order)?;
    let q = swapped_generic(p, order);
    let r = nearest(&q, &mut octonion_masks())?;
    Ok(swapped(&r, order))
}

fn swapped_generic<S: Copy>(x: &[S; 8], order: usize) -> [S; 8] {
    let mut y = *x;
    if let (Some(&a), Some(&b)) = (x.first(), x.get(order)) {
        if let Some(c) = y.first_mut() {
            *c = b;
        }
        if let Some(d) = y.get_mut(order) {
            *d = a;
        }
    }
    y
}

/// The nearest integral octonion of the order `order` to a float point.
/// # Usage
/// Pass doubled coordinates (the value 1/2 is stored as 1).
/// # Errors
/// `InvalidInput` for a bad order or a point that is not finite; `NoValue` when too large.
/// # Examples
/// ```
/// use ricemath_algebras::integral::octonion_nearest;
/// assert_eq!(octonion_nearest(1, &[0.0; 8])?, [0; 8]);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/integral.md#octonion_nearest`
///
/// # See also
/// [`integral_octonion_mul`], [`octonion_norm`], [`octonion_nearest`].
pub fn octonion_nearest(order: usize, p: &[f64; 8]) -> Result<[i64; 8], Error> {
    check_finite(p)?;
    octonion_nearest_with(order, p)
}

/// The nearest integral octonion of the order `order` to an exact point.
/// # Usage
/// Pass doubled coordinates (the value 1/2 is stored as 1).
/// # Errors
/// `InvalidInput` for a bad order; `NoValue` on overflow.
/// # Examples
/// ```
/// use ricemath_algebras::{Fraction, Scalar, integral::octonion_nearest_exact};
/// assert_eq!(octonion_nearest_exact(1, &[Fraction::ZERO; 8])?, [0; 8]);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/integral.md#octonion_nearest_exact`
///
/// # See also
/// [`integral_octonion_mul`], [`octonion_norm`], [`octonion_nearest`].
pub fn octonion_nearest_exact(order: usize, p: &[Fraction; 8]) -> Result<[i64; 8], Error> {
    octonion_nearest_with(order, p)
}

fn conj_doubled<const N: usize>(a: &[i64; N]) -> Result<[i64; N], Error> {
    let mut c = *a;
    for v in c.iter_mut().skip(1) {
        *v = fit(v.checked_neg())?;
    }
    Ok(c)
}

fn ratio_point<const N: usize>(p: &[i64; N], den: i64) -> Result<[Fraction; N], Error> {
    let mut out = [Fraction::ZERO; N];
    for (o, &v) in out.iter_mut().zip(p.iter()) {
        *o = crate::exact::fraction(i128::from(v), i128::from(den))?;
    }
    Ok(out)
}

fn quotient_den(n: i64) -> Result<i64, Error> {
    if n == 0 {
        return Err(invalid("b", "must not be zero"));
    }
    fit(n.checked_mul(4))
}

/// Division with remainder of Hurwitz quaternions from the right: `a = q b + r`, `2 norm(r) <= norm(b)`.
/// Returns `(q, r)` in doubled coordinates.
/// # Usage
/// Pass doubled coordinates (the value 1/2 is stored as 1).
/// # Errors
/// `InvalidInput` for a non-member or `b = 0`; `NoValue` on overflow.
/// # Examples
/// ```
/// use ricemath_algebras::integral::hurwitz_div_rem_right;
/// let (q, r) = hurwitz_div_rem_right(&[2, 0, 0, 0], &[2, 0, 0, 0])?;
/// assert_eq!((q, r), ([2, 0, 0, 0], [0; 4]));
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/integral.md#hurwitz_div_rem_right`
///
/// # See also
/// [`hurwitz_mul`], [`hurwitz_norm`], [`hurwitz_nearest`].
pub fn hurwitz_div_rem_right(a: &[i64; 4], b: &[i64; 4]) -> Result<([i64; 4], [i64; 4]), Error> {
    let den = quotient_den(hurwitz_norm(b)?)?;
    hurwitz_norm(a)?;
    let mut t = [0_i64; 4];
    mul(&Signature::QUATERNION, a, &conj_doubled(b)?, &mut t)?;
    let q = hurwitz_nearest_exact(&ratio_point(&t, den)?)?;
    let qb = hurwitz_mul(&q, b)?;
    Ok((q, sub(a, &qb)?))
}

/// Division with remainder from the left: `a = b q + r`, `2 norm(r) <= norm(b)`.
/// # Usage
/// Pass doubled coordinates (the value 1/2 is stored as 1).
/// # Errors
/// As [`hurwitz_div_rem_right`].
/// # Examples
/// ```
/// use ricemath_algebras::integral::hurwitz_div_rem_left;
/// let (q, r) = hurwitz_div_rem_left(&[2, 0, 0, 0], &[2, 0, 0, 0])?;
/// assert_eq!((q, r), ([2, 0, 0, 0], [0; 4]));
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/integral.md#hurwitz_div_rem_left`
///
/// # See also
/// [`hurwitz_mul`], [`hurwitz_norm`], [`hurwitz_nearest`].
pub fn hurwitz_div_rem_left(a: &[i64; 4], b: &[i64; 4]) -> Result<([i64; 4], [i64; 4]), Error> {
    let den = quotient_den(hurwitz_norm(b)?)?;
    hurwitz_norm(a)?;
    let mut t = [0_i64; 4];
    mul(&Signature::QUATERNION, &conj_doubled(b)?, a, &mut t)?;
    let q = hurwitz_nearest_exact(&ratio_point(&t, den)?)?;
    let bq = hurwitz_mul(b, &q)?;
    Ok((q, sub(a, &bq)?))
}

/// Division with remainder of integral octonions from the right: `a = q b + r`, `2 norm(r) <= norm(b)`.
/// # Usage
/// Pass doubled coordinates (the value 1/2 is stored as 1).
/// # Errors
/// `InvalidInput` for a bad order, a non-member or `b = 0`; `NoValue` on overflow.
/// # Examples
/// ```
/// use ricemath_algebras::integral::octonion_div_rem_right;
/// let one = [2, 0, 0, 0, 0, 0, 0, 0];
/// let (q, r) = octonion_div_rem_right(1, &one, &one)?;
/// assert_eq!((q, r), (one, [0; 8]));
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/integral.md#octonion_div_rem_right`
///
/// # See also
/// [`integral_octonion_mul`], [`octonion_norm`], [`octonion_nearest`].
pub fn octonion_div_rem_right(
    order: usize,
    a: &[i64; 8],
    b: &[i64; 8],
) -> Result<([i64; 8], [i64; 8]), Error> {
    let den = quotient_den(octonion_norm(order, b)?)?;
    octonion_norm(order, a)?;
    let mut t = [0_i64; 8];
    mul(&Signature::OCTONION, a, &conj_doubled(b)?, &mut t)?;
    let q = octonion_nearest_exact(order, &ratio_point(&t, den)?)?;
    let qb = integral_octonion_mul(order, &q, b)?;
    Ok((q, sub(a, &qb)?))
}

/// Division with remainder from the left: `a = b q + r`, `2 norm(r) <= norm(b)`.
/// # Usage
/// Pass doubled coordinates (the value 1/2 is stored as 1).
/// # Errors
/// As [`octonion_div_rem_right`].
/// # Examples
/// ```
/// use ricemath_algebras::integral::octonion_div_rem_left;
/// let one = [2, 0, 0, 0, 0, 0, 0, 0];
/// let (q, r) = octonion_div_rem_left(1, &one, &one)?;
/// assert_eq!((q, r), (one, [0; 8]));
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/integral.md#octonion_div_rem_left`
///
/// # See also
/// [`integral_octonion_mul`], [`octonion_norm`], [`octonion_nearest`].
pub fn octonion_div_rem_left(
    order: usize,
    a: &[i64; 8],
    b: &[i64; 8],
) -> Result<([i64; 8], [i64; 8]), Error> {
    let den = quotient_den(octonion_norm(order, b)?)?;
    octonion_norm(order, a)?;
    let mut t = [0_i64; 8];
    mul(&Signature::OCTONION, &conj_doubled(b)?, a, &mut t)?;
    let q = octonion_nearest_exact(order, &ratio_point(&t, den)?)?;
    let bq = integral_octonion_mul(order, b, &q)?;
    Ok((q, sub(a, &bq)?))
}

fn sub<const N: usize>(a: &[i64; N], b: &[i64; N]) -> Result<[i64; N], Error> {
    let mut out = [0_i64; N];
    for ((o, &x), &y) in out.iter_mut().zip(a.iter()).zip(b.iter()) {
        *o = fit(x.checked_sub(y))?;
    }
    Ok(out)
}

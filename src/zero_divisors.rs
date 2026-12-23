//! Zero divisors of the standard sedenions: an exact test, the annihilator and the 42 planes.
//!
//! Status: implemented. Row `ALGEBRAS-HYPER-SEDENION-ZERO-DIVISORS`; tests in
//! `tests/sedenion_zero_divisors.rs`, specification in `spec/sedenion_zero_divisors.yaml`.
//!
//! For `v = (v1, v2)` with octonion halves, let `N = |v|^2` (the sum of the 16 squares) and let
//! `a`, `b` be the imaginary parts (7 numbers each) of `v1` and `v2`. Then
//!
//! ```text
//! D2 = N^2 - 4 (|a|^2 |b|^2 - (a.b)^2)      det(L_v) = N^4 D2^2
//! ```
//!
//! and a nonzero `v` is a zero divisor exactly when `D2 = 0`. Both formulas were derived and
//! tested against the exact determinant of `left_mul_matrix`; the tests are the proof route.
//! `nearest_zero_divisor_distance` is not provided: no proof of its formula was found.

use crate::error::{check_out, fit, invalid};
use crate::exact_scalar::{ExactScalar, check_exact};
use crate::interval::Interval;
use crate::{Error, Float, Signature};

const DIM: usize = 16;

/// The answer of a float test that carries rounding: certain yes, certain no, or undecided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZeroDivisorTest {
    /// `D2` is exactly `[0, 0]` and `v` is not zero.
    Yes,
    /// `v` is zero, or the interval of `D2` does not hold 0.
    No,
    /// The interval of `D2` holds 0 and is wider than a point.
    Unknown,
}

/// Checked ring operations shared by the exact types and by intervals.
trait Ring: Sized {
    fn zero() -> Self;
    fn r_add(&self, o: &Self) -> Result<Self, Error>;
    fn r_sub(&self, o: &Self) -> Result<Self, Error>;
    fn r_mul(&self, o: &Self) -> Result<Self, Error>;
}

impl<S: ExactScalar> Ring for S {
    fn zero() -> Self {
        S::exact_zero()
    }
    fn r_add(&self, o: &Self) -> Result<Self, Error> {
        fit(self.exact_add(o))
    }
    fn r_sub(&self, o: &Self) -> Result<Self, Error> {
        fit(self.exact_sub(o))
    }
    fn r_mul(&self, o: &Self) -> Result<Self, Error> {
        fit(self.exact_mul(o))
    }
}

impl<T: Float> Ring for Interval<T> {
    fn zero() -> Self {
        Interval::point(T::ZERO)
    }
    fn r_add(&self, o: &Self) -> Result<Self, Error> {
        Interval::add(*self, *o)
    }
    fn r_sub(&self, o: &Self) -> Result<Self, Error> {
        Interval::sub(*self, *o)
    }
    fn r_mul(&self, o: &Self) -> Result<Self, Error> {
        Interval::mul(*self, *o)
    }
}

/// Computes `D2` for 16 coefficients.
fn quartic<R: Ring>(v: &[R]) -> Result<R, Error> {
    if v.len() != DIM {
        return Err(invalid("v", "the length must be 16"));
    }
    let (mut n, mut aa, mut bb, mut ab) = (R::zero(), R::zero(), R::zero(), R::zero());
    for (i, (x, y)) in v.iter().zip(v.iter().skip(8)).enumerate() {
        let (xx, yy) = (x.r_mul(x)?, y.r_mul(y)?);
        n = n.r_add(&xx)?.r_add(&yy)?;
        if i > 0 {
            aa = aa.r_add(&xx)?;
            bb = bb.r_add(&yy)?;
            ab = ab.r_add(&x.r_mul(y)?)?;
        }
    }
    let t = aa.r_mul(&bb)?.r_sub(&ab.r_mul(&ab)?)?;
    let t2 = t.r_add(&t)?;
    let t4 = t2.r_add(&t2)?;
    n.r_mul(&n)?.r_sub(&t4)
}

/// The squared norm `N` of 16 coefficients.
fn norm_sq<S: ExactScalar>(v: &[S]) -> Result<S, Error> {
    v.iter().try_fold(S::exact_zero(), |acc, x| {
        acc.r_add(&x.r_mul(x)?)
    })
}

fn check16<S: ExactScalar>(v: &[S]) -> Result<(), Error> {
    check_exact(&Signature::SEDENION, "v", v)
}

/// The quartic `D2 = N^2 - 4 (|a|^2 |b|^2 - (a.b)^2)` of a sedenion `v`.
/// **Precision:** exact checked arithmetic. **Range:** an overflow gives `NoValue`.
/// Citation: derived here and tested exactly; read: none; locator: missing.
/// # Usage
/// `v` has 16 coefficients. A nonzero `v` is a zero divisor exactly when the result is 0.
/// # Errors
/// `InvalidInput` `v` for a wrong length; `NoValue` for an overflow.
/// # Examples
/// ```
/// use ricemath_algebras::zero_divisors::zero_divisor_quartic;
/// let mut v = [0_i64; 16];
/// v[1] = 1;
/// v[10] = 1;
/// assert_eq!(zero_divisor_quartic(&v)?, 0);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # See also
/// [`left_determinant`], [`is_zero_divisor`].
pub fn zero_divisor_quartic<S: ExactScalar>(v: &[S]) -> Result<S, Error> {
    check16(v)?;
    quartic(v)
}

/// The determinant of the left multiplication matrix, `N^4 D2^2`.
/// **Precision:** exact checked arithmetic. **Range:** an overflow gives `NoValue`.
/// Citation: derived here and tested exactly; read: none; locator: missing.
/// # Usage
/// Some lists give `N^4 D2`; that is wrong, the exact tests show the square.
/// # Errors
/// `InvalidInput` `v` for a wrong length; `NoValue` for an overflow.
/// # Examples
/// ```
/// use ricemath_algebras::zero_divisors::left_determinant;
/// let mut v = [0_i64; 16];
/// v[0] = 1;
/// assert_eq!(left_determinant(&v)?, 1);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # See also
/// [`zero_divisor_quartic`].
pub fn left_determinant<S: ExactScalar>(v: &[S]) -> Result<S, Error> {
    check16(v)?;
    let n = norm_sq(v)?;
    let n2 = n.r_mul(&n)?;
    let n4 = n2.r_mul(&n2)?;
    let d = quartic(v)?;
    n4.r_mul(&d.r_mul(&d)?)
}

/// Tests exactly whether a sedenion is a nonzero zero divisor.
/// **Precision:** exact for `i64`, `Ratio` and `Surd`. **Range:** an overflow gives `NoValue`.
/// Citation: derived here and tested exactly; read: none; locator: missing.
/// # Usage
/// The zero element is not a zero divisor.
/// # Errors
/// `InvalidInput` `v` for a wrong length; `NoValue` for an overflow.
/// # Examples
/// ```
/// use ricemath_algebras::zero_divisors::is_zero_divisor;
/// let mut v = [0_i64; 16];
/// v[1] = 1;
/// v[10] = 1;
/// assert!(is_zero_divisor(&v)?);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # See also
/// [`is_zero_divisor_float`], [`annihilator`].
pub fn is_zero_divisor<S: ExactScalar>(v: &[S]) -> Result<bool, Error> {
    check16(v)?;
    if v.iter().all(|x| *x == S::exact_zero()) {
        return Ok(false);
    }
    Ok(quartic(v)? == S::exact_zero())
}

/// Three-way zero-divisor test for floats, from the interval of `D2`.
/// **Precision:** guaranteed bounds. **Range:** nonfinite input is `InvalidInput`.
/// Citation: derived here and tested exactly; read: none; locator: missing.
/// # Usage
/// `Yes` only when `D2` is exactly 0; `No` when its interval excludes 0; else `Unknown`.
/// # Errors
/// `InvalidInput` `v` for a wrong length or a nonfinite value; `NoValue` for an overflow.
/// # Examples
/// ```
/// use ricemath_algebras::zero_divisors::{ZeroDivisorTest, is_zero_divisor_float};
/// let mut v = [0.0_f64; 16];
/// v[1] = 1.0;
/// v[10] = 1.0;
/// assert_eq!(is_zero_divisor_float(&v)?, ZeroDivisorTest::Yes);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # See also
/// [`is_zero_divisor`].
pub fn is_zero_divisor_float<T: Float>(v: &[T]) -> Result<ZeroDivisorTest, Error> {
    if v.len() != DIM || !v.iter().all(|x| x.is_finite()) {
        return Err(invalid("v", "16 finite coefficients are needed"));
    }
    if v.iter().all(|x| *x == T::ZERO) {
        return Ok(ZeroDivisorTest::No);
    }
    let mut iv = [Interval::point(T::ZERO); DIM];
    for (slot, &x) in iv.iter_mut().zip(v) {
        *slot = Interval::point(x);
    }
    let d = quartic(&iv)?;
    Ok(if !d.contains(T::ZERO) {
        ZeroDivisorTest::No
    } else if d.lo() == T::ZERO && d.hi() == T::ZERO {
        ZeroDivisorTest::Yes
    } else {
        ZeroDivisorTest::Unknown
    })
}

type Matrix<S> = [[S; DIM]; DIM];

fn entry<S: ExactScalar>(m: &Matrix<S>, r: usize, c: usize) -> S {
    m.get(r)
        .and_then(|row| row.get(c))
        .cloned()
        .unwrap_or_else(S::exact_zero)
}

fn put<S>(m: &mut Matrix<S>, r: usize, c: usize, value: S) {
    if let Some(slot) = m.get_mut(r).and_then(|row| row.get_mut(c)) {
        *slot = value;
    }
}

/// The matrix `L_v` with `L[k][j] = s(k ^ j, j) v_(k ^ j)`.
fn left_matrix<S: ExactScalar>(v: &[S]) -> Result<Matrix<S>, Error> {
    let mut m: Matrix<S> = core::array::from_fn(|_| core::array::from_fn(|_| S::exact_zero()));
    for k in 0..DIM {
        for j in 0..DIM {
            let i = k ^ j;
            if let Some(x) = v.get(i) {
                let value = if crate::cd::sign(&Signature::SEDENION, i, j) < 0 {
                    fit(x.exact_neg())?
                } else {
                    x.clone()
                };
                put(&mut m, k, j, value);
            }
        }
    }
    Ok(m)
}

/// Bareiss Gauss-Jordan elimination (every division is exact): at the end each pivot row holds
/// the same value `P` in its pivot column and 0 in the other pivot columns.
/// Returns the pivot columns in row order, the rank and `P`.
fn eliminate<S: ExactScalar>(m: &mut Matrix<S>) -> Result<([usize; DIM], usize, S), Error> {
    let zero = S::exact_zero();
    let mut prev = S::exact_one();
    let mut pivots = [0_usize; DIM];
    let mut rank = 0;
    for c in 0..DIM {
        let Some(r) = (rank..DIM).find(|&r| entry(m, r, c) != zero) else {
            continue;
        };
        m.swap(r, rank);
        let p = entry(m, rank, c);
        for i in 0..DIM {
            let f = entry(m, i, c);
            if i == rank || f == zero {
                continue;
            }
            for j in 0..DIM {
                let value = fit(
                    p.exact_mul(&entry(m, i, j))
                        .and_then(|x| x.exact_sub(&f.exact_mul(&entry(m, rank, j))?)),
                )?;
                put(m, i, j, value);
            }
        }
        if let Some(slot) = pivots.get_mut(rank) {
            *slot = c;
        }
        rank += 1;
    }
    Ok((pivots, rank))
}

/// A basis of all `w` with `v w = 0` (the right annihilator), exact.
/// **Precision:** exact checked arithmetic. **Range:** an overflow gives `NoValue`.
/// Citation: derived here and tested exactly; read: none; locator: missing.
/// # Usage
/// Writes the basis to `out` and returns its size: 4 for each nonzero zero divisor, 0 for other
/// nonzero `v`, 16 for `v = 0`. The vectors are the kernel of `L_v`, scaled to avoid division.
/// # Errors
/// `InvalidInput` `v` for a wrong length; `InvalidInput` `out` when it is too short for the
/// basis; `NoValue` for an overflow.
/// # Examples
/// ```
/// use ricemath_algebras::zero_divisors::annihilator;
/// let mut v = [0_i64; 16];
/// v[1] = 1;
/// v[10] = 1;
/// let mut out = [[0_i64; 16]; 4];
/// assert_eq!(annihilator(&v, &mut out)?, 4);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # See also
/// [`annihilator_float`], [`is_zero_divisor`].
pub fn annihilator<S: ExactScalar>(v: &[S], out: &mut [[S; DIM]]) -> Result<usize, Error> {
    check16(v)?;
    let mut m = left_matrix(v)?;
    let (pivots, rank) = eliminate(&mut m)?;
    let count = DIM - rank;
    check_out(out, count)?;
    let used = pivots.get(..rank).unwrap_or(&[]);
    let free: [bool; DIM] = core::array::from_fn(|c| !used.contains(&c));
    // P = product of the pivot values; w_free = P, w_pivot_r = -M[r][free] * P / p_r.
    let mut scale = S::exact_one();
    let mut others: [S; DIM] = core::array::from_fn(|_| S::exact_one());
    for (r, &c) in used.iter().enumerate() {
        let p = entry(&m, r, c);
        scale = fit(scale.exact_mul(&p))?;
        for (s, other) in others.iter_mut().enumerate().take(rank) {
            if s != r {
                *other = fit(other.exact_mul(&p))?;
            }
        }
    }
    let mut written = 0;
    for f in (0..DIM).filter(|&c| free.get(c) == Some(&true)) {
        let mut w: [S; DIM] = core::array::from_fn(|_| S::exact_zero());
        if let Some(slot) = w.get_mut(f) {
            *slot = scale.clone();
        }
        for (r, &c) in used.iter().enumerate() {
            let q = others.get(r).cloned().unwrap_or_else(S::exact_one);
            let value = fit(entry(&m, r, f).exact_mul(&q).and_then(|x| x.exact_neg()))?;
            if let Some(slot) = w.get_mut(c) {
                *slot = value;
            }
        }
        if let Some(slot) = out.get_mut(written) {
            *slot = w;
        }
        written += 1;
    }
    Ok(written)
}

fn dot<T: Float>(a: &[T; DIM], b: &[T; DIM]) -> T {
    a.iter().zip(b).fold(T::ZERO, |s, (&x, &y)| s + x * y)
}

/// The part of `x` orthogonal to the first `m` vectors of `q` (two passes).
fn residual<T: Float>(x: &[T; DIM], q: &[[T; DIM]; DIM], m: usize) -> [T; DIM] {
    let mut r = *x;
    for _ in 0..2 {
        for b in q.iter().take(m) {
            let c = dot(&r, b);
            for (ri, &bi) in r.iter_mut().zip(b) {
                *ri = *ri - c * bi;
            }
        }
    }
    r
}

/// Appends the best candidate with a residual above `tol`; returns false when none exists.
fn extend<T: Float>(
    cands: &[[T; DIM]; DIM],
    q: &mut [[T; DIM]; DIM],
    m: &mut usize,
    tol: T,
) -> bool {
    let mut best: Option<([T; DIM], T)> = None;
    for cand in cands {
        let r = residual(cand, q, *m);
        let n = dot(&r, &r).sqrt();
        if best.as_ref().is_none_or(|(_, bn)| n > *bn) {
            best = Some((r, n));
        }
    }
    match best {
        Some((r, n)) if n > tol => {
            if let Some(slot) = q.get_mut(*m) {
                *slot = r.map(|x| x / n);
            }
            *m += 1;
            true
        }
        _ => false,
    }
}

/// An orthonormal basis of all `w` with `v w = 0`, for floats.
/// **Precision:** Gram-Schmidt with two passes; rank cut at `1024 eps |v|`. **Range:** finite `v`.
/// Citation: derived here; read: none; locator: missing.
/// # Usage
/// Returns the size of the basis (4 for a zero divisor, 0 for other nonzero `v`) and writes the
/// vectors to `out`.
/// # Errors
/// `InvalidInput` `v` for a wrong length or a nonfinite value; `InvalidInput` `out` when too short.
/// # Examples
/// ```
/// use ricemath_algebras::zero_divisors::annihilator_float;
/// let mut v = [0.0_f64; 16];
/// v[1] = 1.0;
/// v[10] = 1.0;
/// let mut out = [[0.0_f64; 16]; 4];
/// assert_eq!(annihilator_float(&v, &mut out)?, 4);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # See also
/// [`annihilator`].
pub fn annihilator_float<T: Float>(v: &[T], out: &mut [[T; DIM]]) -> Result<usize, Error> {
    if v.len() != DIM || !v.iter().all(|x| x.is_finite()) {
        return Err(invalid("v", "16 finite coefficients are needed"));
    }
    let mut rows = [[T::ZERO; DIM]; DIM];
    for (k, row) in rows.iter_mut().enumerate() {
        for (j, slot) in row.iter_mut().enumerate() {
            let i = k ^ j;
            if let Some(&x) = v.get(i) {
                *slot = if crate::cd::sign(&Signature::SEDENION, i, j) < 0 {
                    -x
                } else {
                    x
                };
            }
        }
    }
    let norm = v.iter().fold(T::ZERO, |s, &x| s + x * x).sqrt();
    let tol = norm * T::EPSILON * T::from_f64(1024.0);
    let mut q = [[T::ZERO; DIM]; DIM];
    let mut m = 0;
    while m < DIM && extend(&rows, &mut q, &mut m, tol) {}
    let rank = m;
    let mut unit = [[T::ZERO; DIM]; DIM];
    for (k, row) in unit.iter_mut().enumerate() {
        if let Some(slot) = row.get_mut(k) {
            *slot = T::ONE;
        }
    }
    let half = T::HALF;
    while m < DIM && extend(&unit, &mut q, &mut m, half * half) {}
    let count = m - rank;
    check_out(out, count)?;
    for (slot, vector) in out.iter_mut().zip(q.iter().skip(rank).take(count)) {
        *slot = *vector;
    }
    Ok(count)
}

/// The 42 coordinate planes `(i, j)` that hold the 84 two-term zero divisors `e_i + e_j` and
/// `e_i - e_j`, in the order of [`crate::matrix::two_term_zero_divisors`].
/// **Precision:** exact. **Range:** none.
/// Citation: derived here and tested exactly; read: none; locator: missing.
/// # Usage
/// Entry `[i, j]` with `i < j`; the order is by `i`, then `j`.
/// # Errors
/// None.
/// # Examples
/// ```
/// use ricemath_algebras::zero_divisors::zero_divisor_planes;
/// assert_eq!(zero_divisor_planes().len(), 42);
/// ```
/// # See also
/// [`crate::matrix::two_term_zero_divisors`].
#[must_use]
pub fn zero_divisor_planes() -> [[u8; 2]; 42] {
    let mut planes = [[0_u8; 2]; 42];
    let mut count = 0;
    for i in 0..DIM {
        for j in i + 1..DIM {
            let hit = [1_i64, -1].iter().all(|&s| {
                let mut v = [0_i64; DIM];
                if let Some(slot) = v.get_mut(i) {
                    *slot = 1;
                }
                if let Some(slot) = v.get_mut(j) {
                    *slot = s;
                }
                is_zero_divisor(&v).unwrap_or(false)
            });
            if hit {
                if let (Some(slot), Ok(a), Ok(b)) =
                    (planes.get_mut(count), u8::try_from(i), u8::try_from(j))
                {
                    *slot = [a, b];
                }
                count += 1;
            }
        }
    }
    planes
}

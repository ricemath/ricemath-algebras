//! Zero divisors of the standard sedenions and of every dimension up to 64: an exact test, the
//! annihilator and the planes.
//!
//! The sedenion functions are in [`crate::matrix`], and this module re-exports them.
//! This module also holds the functions for every dimension up to 64 (`is_zero_divisor_in`,
//! `annihilator_in`, `two_term_zero_divisor_count` and others, see below). The tests are in
//! `tests/sedenion_zero_divisors.rs` and `tests/zero_divisors_any_dim.rs`, and the specification
//! is in `spec/sedenion_zero_divisors.yaml`.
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

pub use crate::matrix::{
    ZeroDivisorTest, annihilator, annihilator_float, is_zero_divisor, is_zero_divisor_float,
    left_determinant, zero_divisor_planes, zero_divisor_quartic,
};

// ---------------------------------------------------------------------------------------------
// Any signature: exact test, annihilator basis, two-term counts and planes.
//
// Citation: derived here and tested
// exactly; read: none; locator: missing. The test is the matrix of left (or right) multiplication
// by `v`: `v` is a zero divisor of that side when the matrix is singular. The elimination is
// fraction-free Gauss-Jordan (Bareiss): each new entry is `(p a - b c) / previous pivot`, and the
// division is exact for integer matrices, so `i64` needs no fractions. No allocation.
//
// Two-term counts, from a full enumeration of 2026-12-24 (`tests/zero_divisors_any_dim.rs`):
// dimension 16: 84 elements in 42 planes; 32: 588 in 294; 64: 3036 in 1518. The formula
// `(2^n-2)(2^n-4)(2^n-8)/16` gives 84, 1260, 13020 and does not count these elements for n > 4;
// no closed formula was found, so the function counts.

use crate::error::{Error, check_element, fit, invalid, no_value};
use crate::exact_scalar::ExactScalar;
use crate::scalar::Float;
use crate::signature::Signature;

/// The side of the product: `Left` means the elements `w` with `v w = 0`, `Right` with `w v = 0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Left multiplication by `v`.
    Left,
    /// Right multiplication by `v`.
    Right,
}

/// The length of the caller work slice for `levels` doublings: `dim * dim = 4^levels`.
/// # Usage
/// Give a slice of at least this length to the `_in` functions.
/// # Examples
/// ```
/// assert_eq!(ricemath_algebras::zero_divisors::zero_divisor_work_len(5), 1024);
/// ```
/// # References
///
/// - method: `docs/methods/zero_divisors.md#zero_divisor_work_len`
///
/// # See also
/// [`is_zero_divisor_in`].
#[must_use]
pub const fn zero_divisor_work_len(levels: usize) -> usize {
    1 << (2 * levels)
}

/// Checked read of one cell.
fn cell<S: Clone>(w: &[S], i: usize) -> Result<S, Error> {
    w.get(i)
        .cloned()
        .ok_or_else(|| no_value("an index is out of range"))
}

/// Checked write of one cell.
fn put<S>(w: &mut [S], i: usize, x: S) -> Result<(), Error> {
    *w.get_mut(i)
        .ok_or_else(|| no_value("an index is out of range"))? = x;
    Ok(())
}

fn check_work<S>(n: usize, work: &[S]) -> Result<(), Error> {
    if work.len() < n * n {
        return Err(invalid("work", "must hold dim * dim entries"));
    }
    Ok(())
}

/// The sign (as a Scalar sign) of the coefficient of `w_j` in the product row `k`.
fn entry_sign(sig: &Signature, side: Side, k: usize, j: usize) -> i8 {
    let i = k ^ j;
    if side == Side::Left {
        crate::cd::sign(sig, i, j)
    } else {
        crate::cd::sign(sig, j, i)
    }
}

fn fill<S: ExactScalar>(
    sig: &Signature,
    side: Side,
    v: &[S],
    work: &mut [S],
) -> Result<usize, Error> {
    if v.len() != sig.dim() {
        return Err(invalid(
            "v",
            "the length must be the dimension of the signature",
        ));
    }
    if !v.iter().all(ExactScalar::exact_valid) {
        return Err(invalid("v", "a coefficient is NaN or infinite"));
    }
    let n = sig.dim();
    check_work(n, work)?;
    for k in 0..n {
        for j in 0..n {
            let x = cell(v, k ^ j)?;
            let x = if entry_sign(sig, side, k, j) >= 0 {
                x
            } else {
                fit(x.exact_neg())?
            };
            put(work, k * n + j, x)?;
        }
    }
    Ok(n)
}

/// Fraction-free Gauss-Jordan; returns the rank and the last pivot, and fills `pivots`.
fn eliminate<S: ExactScalar>(
    work: &mut [S],
    n: usize,
    pivots: &mut [usize; 64],
) -> Result<(usize, S), Error> {
    let mut prev = S::exact_one();
    let mut rank = 0;
    for col in 0..n {
        let mut found = None;
        for r in rank..n {
            if cell(work, r * n + col)? != S::exact_zero() {
                found = Some(r);
                break;
            }
        }
        let Some(p) = found else { continue };
        if p != rank {
            for j in 0..n {
                work.swap(p * n + j, rank * n + j);
            }
        }
        let piv = cell(work, rank * n + col)?;
        for i in (0..n).filter(|&i| i != rank) {
            let a = cell(work, i * n + col)?;
            for j in 0..n {
                let t1 = fit(piv.exact_mul(&cell(work, i * n + j)?))?;
                let t2 = fit(a.exact_mul(&cell(work, rank * n + j)?))?;
                let d = fit(t1.exact_sub(&t2))?;
                put(work, i * n + j, fit(d.exact_div(&prev))?)?;
            }
        }
        put(pivots, rank, col)?;
        prev = piv;
        rank += 1;
    }
    Ok((rank, prev))
}

/// Exact test: is `v` a zero divisor of the given side in the algebra of `sig`?
///
/// **Precision:** exact. **Range:** an overflow of `i64` is [`Error::NoValue`]. Citation: derived
/// here and tested exactly; read: none; locator: missing.
/// # Usage
/// `work` needs [`zero_divisor_work_len`] entries. The zero element gives false.
/// # Errors
/// [`Error::InvalidInput`] for a wrong length of `v` or `work`; [`Error::NoValue`] for overflow.
/// # Examples
/// ```
/// use ricemath_algebras::Signature;
/// use ricemath_algebras::zero_divisors::{Side, is_zero_divisor_in};
/// let sig = Signature::standard(5)?;
/// let mut v = [0_i64; 32];
/// v[1] = 1;
/// v[10] = 1;
/// let mut work = [0_i64; 1024];
/// assert!(is_zero_divisor_in(&sig, Side::Left, &v, &mut work)?);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/zero_divisors.md#is_zero_divisor_in`
///
/// # See also
/// [`annihilator_in`], [`is_zero_divisor_float_in`].
pub fn is_zero_divisor_in<S: ExactScalar>(
    sig: &Signature,
    side: Side,
    v: &[S],
    work: &mut [S],
) -> Result<bool, Error> {
    let n = fill(sig, side, v, work)?;
    if v.iter().all(|x| *x == S::exact_zero()) {
        return Ok(false);
    }
    let mut pivots = [0_usize; 64];
    Ok(eliminate(work, n, &mut pivots)?.0 < n)
}

/// A basis of all `w` with `v w = 0` (`Left`) or `w v = 0` (`Right`), exact.
///
/// **Precision:** exact; the vectors are scaled to the common pivot, not normalized. Citation:
/// derived here and tested exactly; read: none; locator: missing.
/// # Usage
/// `out` holds `dim` entries per vector. Returns the number of vectors (the dimension of the
/// annihilator), also when `out` is too short; only the vectors that fit are written.
/// # Errors
/// As [`is_zero_divisor_in`].
/// # Examples
/// ```
/// use ricemath_algebras::Signature;
/// use ricemath_algebras::zero_divisors::{Side, annihilator_in};
/// let sig = Signature::standard(5)?;
/// let mut v = [0_i64; 32];
/// v[1] = 1;
/// v[10] = 1;
/// let (mut work, mut out) = ([0_i64; 1024], [0_i64; 1024]);
/// assert!(annihilator_in(&sig, Side::Left, &v, &mut work, &mut out)? > 0);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/zero_divisors.md#annihilator_in`
///
/// # See also
/// [`annihilator_float_in`].
pub fn annihilator_in<S: ExactScalar>(
    sig: &Signature,
    side: Side,
    v: &[S],
    work: &mut [S],
    out: &mut [S],
) -> Result<usize, Error> {
    let n = fill(sig, side, v, work)?;
    let mut pivots = [0_usize; 64];
    let (rank, d) = eliminate(work, n, &mut pivots)?;
    let mut is_pivot = [false; 64];
    for &c in pivots.iter().take(rank) {
        put(&mut is_pivot, c, true)?;
    }
    let mut count = 0;
    for f in 0..n {
        if cell(&is_pivot, f)? {
            continue;
        }
        if let Some(slot) = out.get_mut(count * n..(count + 1) * n) {
            slot.fill(S::exact_zero());
            put(slot, f, d.clone())?;
            for (r, &c) in pivots.iter().take(rank).enumerate() {
                put(slot, c, fit(cell(work, r * n + f)?.exact_neg())?)?;
            }
        }
        count += 1;
    }
    Ok(count)
}

/// The scale-aware tolerance of the float elimination.
fn float_tol<T: Float>(work: &[T], n: usize) -> T {
    let big = work
        .iter()
        .take(n * n)
        .fold(T::ZERO, |m, &x| if x.abs() > m { x.abs() } else { m });
    big * T::EPSILON * T::from_f64(16.0 * f64::from(u8::try_from(n).unwrap_or(64)))
}

/// Gauss-Jordan with column pivoting; returns the rank, the smallest accepted pivot magnitude
/// and the largest rejected one.
fn eliminate_float<T: Float>(
    work: &mut [T],
    n: usize,
    pivots: &mut [usize; 64],
) -> Result<(usize, T, T), Error> {
    let tol = float_tol(work, n);
    let mut rank = 0;
    let mut smallest = T::MAX;
    let mut rejected = T::ZERO;
    for col in 0..n {
        let mut best = rank;
        let mut mag = T::ZERO;
        for r in rank..n {
            let m = cell(work, r * n + col)?.abs();
            if m > mag {
                mag = m;
                best = r;
            }
        }
        if mag <= tol {
            if mag > rejected {
                rejected = mag;
            }
            continue;
        }
        for j in 0..n {
            work.swap(best * n + j, rank * n + j);
        }
        let p = cell(work, rank * n + col)?;
        for j in 0..n {
            put(work, rank * n + j, cell(work, rank * n + j)? / p)?;
        }
        for i in (0..n).filter(|&i| i != rank) {
            let a = cell(work, i * n + col)?;
            for j in 0..n {
                let x = cell(work, i * n + j)? - a * cell(work, rank * n + j)?;
                put(work, i * n + j, x)?;
            }
        }
        if mag < smallest {
            smallest = mag;
        }
        put(pivots, rank, col)?;
        rank += 1;
    }
    Ok((rank, smallest, rejected))
}

fn float_fill<T: Float>(
    sig: &Signature,
    side: Side,
    v: &[T],
    work: &mut [T],
) -> Result<usize, Error> {
    check_element(sig, "v", v)?;
    let n = sig.dim();
    check_work(n, work)?;
    for k in 0..n {
        for j in 0..n {
            let x = cell(v, k ^ j)? * T::from_sign(entry_sign(sig, side, k, j));
            put(work, k * n + j, x)?;
        }
    }
    Ok(n)
}

/// Three-way float test: `Yes` when the elimination finds a pivot column that is exactly zero
/// and every accepted pivot is far above the tolerance; `No` when all pivots are far above the
/// tolerance; otherwise `Unknown`. The tolerance is `16 n eps` times the largest entry.
///
/// # Usage
/// `work` needs `dim * dim` entries. The zero element gives `No`.
///
/// **Precision:** a scaled bound, not an interval proof. Citation: derived here; read: none;
/// locator: missing.
/// # Errors
/// [`Error::InvalidInput`] for a wrong length or nonfinite value.
/// # Examples
/// ```
/// use ricemath_algebras::Signature;
/// use ricemath_algebras::zero_divisors::{Side, ZeroDivisorTest, is_zero_divisor_float_in};
/// let sig = Signature::standard(5)?;
/// let mut v = [0.0_f64; 32];
/// v[1] = 1.0;
/// v[10] = 1.0;
/// let mut work = [0.0_f64; 1024];
/// assert_eq!(is_zero_divisor_float_in(&sig, Side::Left, &v, &mut work)?, ZeroDivisorTest::Yes);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/zero_divisors.md#is_zero_divisor_float_in`
///
/// # See also
/// [`is_zero_divisor_in`].
pub fn is_zero_divisor_float_in<T: Float>(
    sig: &Signature,
    side: Side,
    v: &[T],
    work: &mut [T],
) -> Result<ZeroDivisorTest, Error> {
    let n = float_fill(sig, side, v, work)?;
    if v.iter().all(|x| *x == T::ZERO) {
        return Ok(ZeroDivisorTest::No);
    }
    let tol = float_tol(work, n);
    let mut pivots = [0_usize; 64];
    let (rank, smallest, rejected) = eliminate_float(work, n, &mut pivots)?;
    let clear = T::from_f64(1024.0);
    Ok(if rank == n {
        if smallest > tol * clear {
            ZeroDivisorTest::No
        } else {
            ZeroDivisorTest::Unknown
        }
    } else if rejected * clear < smallest {
        ZeroDivisorTest::Yes
    } else {
        ZeroDivisorTest::Unknown
    })
}

/// An orthonormal basis of the annihilator of `v` for floats; returns the number of vectors.
///
/// # Usage
/// `work` needs `dim * dim` entries; `out` holds `dim` entries per vector. Returns the count.
///
/// **Precision:** rank decided with the tolerance of [`is_zero_divisor_float_in`]; vectors are
/// orthonormalized by two Gram-Schmidt passes. Citation: derived here; read: none; locator:
/// missing.
/// # Errors
/// [`Error::InvalidInput`] for a wrong length or nonfinite value.
/// # Examples
/// ```
/// use ricemath_algebras::Signature;
/// use ricemath_algebras::zero_divisors::{Side, annihilator_float_in};
/// let sig = Signature::standard(5)?;
/// let mut v = [0.0_f64; 32];
/// v[1] = 1.0;
/// v[10] = 1.0;
/// let (mut work, mut out) = ([0.0_f64; 1024], [0.0_f64; 1024]);
/// assert!(annihilator_float_in(&sig, Side::Left, &v, &mut work, &mut out)? > 0);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/zero_divisors.md#annihilator_float_in`
///
/// # See also
/// [`annihilator_in`].
pub fn annihilator_float_in<T: Float>(
    sig: &Signature,
    side: Side,
    v: &[T],
    work: &mut [T],
    out: &mut [T],
) -> Result<usize, Error> {
    let n = float_fill(sig, side, v, work)?;
    let mut pivots = [0_usize; 64];
    let (rank, _, _) = eliminate_float(work, n, &mut pivots)?;
    let mut is_pivot = [false; 64];
    for &c in pivots.iter().take(rank) {
        put(&mut is_pivot, c, true)?;
    }
    let mut count = 0;
    for f in 0..n {
        if cell(&is_pivot, f)? {
            continue;
        }
        if let Some(slot) = out.get_mut(count * n..(count + 1) * n) {
            slot.fill(T::ZERO);
            put(slot, f, T::ONE)?;
            for (r, &c) in pivots.iter().take(rank).enumerate() {
                put(slot, c, -cell(work, r * n + f)?)?;
            }
        }
        count += 1;
    }
    for a in 0..count.min(out.len() / n) {
        for _ in 0..2 {
            for b in 0..a {
                let mut dot = T::ZERO;
                for i in 0..n {
                    dot = dot + cell(out, a * n + i)? * cell(out, b * n + i)?;
                }
                for i in 0..n {
                    put(
                        out,
                        a * n + i,
                        cell(out, a * n + i)? - dot * cell(out, b * n + i)?,
                    )?;
                }
            }
        }
        let mut sum = T::ZERO;
        for i in 0..n {
            sum = sum + cell(out, a * n + i)? * cell(out, a * n + i)?;
        }
        let norm = sum.sqrt();
        if norm == T::ZERO {
            return Err(no_value("the annihilator basis is degenerate"));
        }
        for i in 0..n {
            put(out, a * n + i, cell(out, a * n + i)? / norm)?;
        }
    }
    Ok(count)
}

/// True when `(e_i + s e_j)(e_k + t e_l) = 0` in the standard algebra of `sig`.
fn vanishes(sig: &Signature, i: usize, j: usize, s: i8, k: usize, l: usize, t: i8) -> bool {
    use crate::cd::sign;
    let terms = [
        (i ^ k, sign(sig, i, k)),
        (i ^ l, t * sign(sig, i, l)),
        (j ^ k, s * sign(sig, j, k)),
        (j ^ l, s * t * sign(sig, j, l)),
    ];
    terms.iter().all(|&(x, _)| {
        terms
            .iter()
            .map(|&(y, c)| if x == y { c } else { 0 })
            .sum::<i8>()
            == 0
    })
}

/// Marks the two-term elements `e_i + s e_j` (bit 0 for `s = 1`, bit 1 for `s = -1`) that are a
/// left factor of a zero product with another two-term element. Index `i * 64 + j`.
fn mark(sig: &Signature, flags: &mut [u8; 4096]) {
    let n = sig.dim();
    for i in 0..n {
        for j in i + 1..n {
            for (bit, s) in [1_i8, -1].into_iter().enumerate() {
                'search: for k in 0..n {
                    for l in k + 1..n {
                        for t in [1_i8, -1] {
                            if (k, l, t) != (i, j, s) && vanishes(sig, i, j, s, k, l, t) {
                                if let Some(f) = flags.get_mut(i * 64 + j) {
                                    *f |= 1 << bit;
                                }
                                break 'search;
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Counts the two-term elements `e_i + e_j` and `e_i - e_j` (`i < j`) of the standard algebra
/// with `levels` doublings that are zero divisors of another two-term element, and the planes
/// `(i, j)` that hold them. Returns `(elements, planes)`.
///
/// **Precision:** exact count by full enumeration. Citation: enumeration of 2026-12-24; read:
/// none; locator: missing. Values: 16: (84, 42); 32: (588, 294); 64: (3036, 1518).
/// # Usage
/// `levels` is 1 to 6; the work is a full enumeration, so dimension 64 takes about a second.
/// # Errors
/// [`Error::InvalidInput`] when `levels` is above 6.
/// # Examples
/// ```
/// use ricemath_algebras::zero_divisors::two_term_zero_divisor_count;
/// assert_eq!(two_term_zero_divisor_count(4)?, (84, 42));
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/zero_divisors.md#two_term_zero_divisor_count`
///
/// # See also
/// [`two_term_zero_divisor_planes`].
pub fn two_term_zero_divisor_count(levels: usize) -> Result<(usize, usize), Error> {
    let sig = Signature::standard(levels)?;
    let mut flags = [0_u8; 4096];
    mark(&sig, &mut flags);
    let elements = flags.iter().map(|f| f.count_ones() as usize).sum();
    let planes = flags.iter().filter(|&&f| f != 0).count();
    Ok((elements, planes))
}

/// Writes the planes `[i, j]` (`i < j`) that hold a two-term zero divisor into `out`, in order,
/// and returns the number of planes, also when `out` is too short.
/// # Usage
/// Use 42, 294 or 1518 slots for 16, 32 or 64 dimensions.
/// # Errors
/// [`Error::InvalidInput`] when `levels` is above 6.
/// # Examples
/// ```
/// use ricemath_algebras::zero_divisors::two_term_zero_divisor_planes;
/// let mut out = [[0_u8; 2]; 42];
/// assert_eq!(two_term_zero_divisor_planes(4, &mut out)?, 42);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/zero_divisors.md#two_term_zero_divisor_planes`
///
/// # See also
/// [`two_term_zero_divisor_count`].
pub fn two_term_zero_divisor_planes(levels: usize, out: &mut [[u8; 2]]) -> Result<usize, Error> {
    let sig = Signature::standard(levels)?;
    let mut flags = [0_u8; 4096];
    mark(&sig, &mut flags);
    let mut count = 0;
    for (idx, _) in flags.iter().enumerate().filter(|(_, f)| **f != 0) {
        if let Some(slot) = out.get_mut(count) {
            *slot = [
                u8::try_from(idx / 64).unwrap_or(0),
                u8::try_from(idx % 64).unwrap_or(0),
            ];
        }
        count += 1;
    }
    Ok(count)
}

// ---------------------------------------------------------------------------------------------
// Principal angles between the annihilators of two sedenion zero divisors.
//
// Citation: derived here and tested;
// read: none; locator: missing. Let `A` and `B` be the orthonormal bases (4 vectors in R^16) of
// the annihilators. The cosines of the principal angles are the singular values of the 4 x 4
// matrix `M = A B^T`. The sines are the singular values of the residual `R = B - M^T A`
// (4 vectors), which shares the right singular vectors of `M` because `R R^T = I - M^T M`.
// A one-sided Jacobi method turns the columns of `M` orthogonal; the same rotations are applied to
// the columns of `R`. Angle `i` is `atan2(|R column i|, |M column i|)`, so a small angle keeps its
// relative digits down to the rounding error of `R` (about one `eps`, absolute).

const ANGLES: usize = 4;
const STACK: usize = 4 + DIM_SED;
const DIM_SED: usize = 16;

fn jacobi_angles<T: Float>(cols: &mut [[T; STACK]; ANGLES]) -> Result<(), Error> {
    let tiny = T::EPSILON;
    let floor = tiny * tiny;
    for _ in 0..60 {
        let mut rotated = false;
        for p in 0..ANGLES {
            for q in p + 1..ANGLES {
                let (cp, cq) = (cell(cols, p)?, cell(cols, q)?);
                let (mut alpha, mut beta, mut gamma) = (T::ZERO, T::ZERO, T::ZERO);
                for k in 0..4 {
                    let (x, y) = (cell(&cp, k)?, cell(&cq, k)?);
                    alpha = alpha + x * x;
                    beta = beta + y * y;
                    gamma = gamma + x * y;
                }
                if gamma == T::ZERO
                    || gamma.abs() <= tiny * (alpha * beta).sqrt()
                    || (alpha <= floor && beta <= floor)
                {
                    continue;
                }
                rotated = true;
                let zeta = (beta - alpha) / (T::TWO * gamma);
                let sign = if zeta < T::ZERO { -T::ONE } else { T::ONE };
                let t = sign / (zeta.abs() + (T::ONE + zeta * zeta).sqrt());
                let c = T::ONE / (T::ONE + t * t).sqrt();
                let s = c * t;
                for k in 0..STACK {
                    let (x, y) = (cell(&cp, k)?, cell(&cq, k)?);
                    put(cell_mut(cols, p)?, k, c * x - s * y)?;
                    put(cell_mut(cols, q)?, k, s * x + c * y)?;
                }
            }
        }
        if !rotated {
            return Ok(());
        }
    }
    Err(no_value("the Jacobi sweeps did not converge"))
}

fn cell_mut<X>(s: &mut [X], i: usize) -> Result<&mut X, Error> {
    s.get_mut(i).ok_or_else(|| no_value("index out of range"))
}

/// The four principal angles between the annihilators of the zero divisors `v` and `u`, from the
/// smallest to the largest, in `[0, pi/2]`.
///
/// **Precision:** about `64 eps` absolute for angles near 1; a small angle keeps its relative
/// digits down to about `eps` absolute (the sine part is used). Citation: derived here; read:
/// none; locator: missing. **Range:** `v` and `u` finite sedenion zero divisors.
/// # Usage
/// `out` holds at least 4 entries. The first 4 are written. `u = v` or `u = 3 v` gives zeros.
/// # Errors
/// [`Error::InvalidInput`] for a wrong length, a nonfinite value, a short `out`, or an input that
/// is not a zero divisor; [`Error::NoValue`] when the test cannot decide.
/// # Examples
/// ```
/// use ricemath_algebras::zero_divisors::annihilator_angles;
/// let mut v = [0.0_f64; 16];
/// v[1] = 1.0;
/// v[10] = 1.0;
/// let mut out = [1.0_f64; 4];
/// annihilator_angles(&v, &v, &mut out)?;
/// assert!(out.iter().all(|a| *a < 1e-12));
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/zero_divisors.md#annihilator_angles`
///
/// # See also
/// [`annihilator_float`], [`zero_divisor_from_octonions`].
pub fn annihilator_angles<T: Float>(v: &[T], u: &[T], out: &mut [T]) -> Result<(), Error> {
    if out.len() < ANGLES {
        return Err(invalid("out", "4 entries are needed"));
    }
    let mut bases = [[[T::ZERO; DIM_SED]; DIM_SED]; 2];
    for (x, basis) in [v, u].into_iter().zip(bases.iter_mut()) {
        if is_zero_divisor_float(x)? == ZeroDivisorTest::No {
            return Err(invalid("v", "the input is not a zero divisor"));
        }
        if annihilator_float(x, basis)? != ANGLES {
            return Err(no_value(
                "the test cannot decide that the input is a zero divisor",
            ));
        }
    }
    let [a, b] = &bases;
    let mut cols = [[T::ZERO; STACK]; ANGLES];
    for (j, col) in cols.iter_mut().enumerate() {
        let bj = cell(b, j)?;
        let bj = &bj;
        for i in 0..ANGLES {
            let ai = cell(a, i)?;
            let m = ai
                .iter()
                .zip(bj.iter())
                .fold(T::ZERO, |s, (&x, &y)| s + x * y);
            put(col, i, m)?;
        }
        for k in 0..DIM_SED {
            let mut r = cell(bj, k)?;
            for i in 0..ANGLES {
                r = r - cell(col, i)? * cell(&cell(a, i)?, k)?;
            }
            put(col, ANGLES + k, r)?;
        }
    }
    jacobi_angles(&mut cols)?;
    let mut found = [T::ZERO; ANGLES];
    for (slot, col) in found.iter_mut().zip(&cols) {
        let norm = |range: core::ops::Range<usize>| {
            col.get(range).map_or(T::ZERO, |s| {
                s.iter().fold(T::ZERO, |t, &x| t + x * x).sqrt()
            })
        };
        *slot = norm(ANGLES..STACK).atan2(norm(0..ANGLES));
    }
    for i in 1..ANGLES {
        let mut j = i;
        while j > 0 && cell(&found, j - 1)? > cell(&found, j)? {
            found.swap(j - 1, j);
            j -= 1;
        }
    }
    for (slot, x) in out.iter_mut().zip(found) {
        *slot = x;
    }
    Ok(())
}

/// The sedenion zero divisor `(a, b)` made of two orthonormal imaginary octonions `a` and `b`
/// (7 numbers each): in `out`, entries 1 to 7 are `a` and entries 9 to 15 are `b`.
///
/// **Precision:** exact copy. Citation: derived here (`N = 2` and `|a|^2 |b|^2 - (a.b)^2 = 1` give
/// `D2 = 0`) and tested; read: none; locator: missing. **Range:** `a`, `b` orthonormal within
/// `1024 eps`.
/// # Usage
/// `out` holds 16 entries.
/// # Errors
/// [`Error::InvalidInput`] for a wrong length, a nonfinite value, or vectors that are not
/// orthonormal.
/// # Examples
/// ```
/// use ricemath_algebras::zero_divisors::zero_divisor_from_octonions;
/// let (mut a, mut b) = ([0.0_f64; 7], [0.0_f64; 7]);
/// a[0] = 1.0;
/// b[1] = 1.0;
/// let mut v = [0.0_f64; 16];
/// zero_divisor_from_octonions(&a, &b, &mut v)?;
/// assert!(v[1] == 1.0 && v[10] == 1.0);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/zero_divisors.md#zero_divisor_from_octonions`
///
/// # See also
/// [`annihilator_angles`].
pub fn zero_divisor_from_octonions<T: Float>(a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error> {
    if a.len() != 7 || b.len() != 7 || out.len() < DIM_SED {
        return Err(invalid(
            "a",
            "7 + 7 coefficients and 16 output entries are needed",
        ));
    }
    if !a.iter().chain(b).all(|x| x.is_finite()) {
        return Err(invalid("a", "finite coefficients are needed"));
    }
    let dot = |x: &[T], y: &[T]| x.iter().zip(y).fold(T::ZERO, |s, (&p, &q)| s + p * q);
    let tol = T::EPSILON * T::from_f64(1024.0);
    if (dot(a, a) - T::ONE).abs() > tol || (dot(b, b) - T::ONE).abs() > tol || dot(a, b).abs() > tol
    {
        return Err(invalid("a", "a and b must be orthonormal"));
    }
    out.iter_mut().take(DIM_SED).for_each(|x| *x = T::ZERO);
    for (i, (&x, &y)) in a.iter().zip(b).enumerate() {
        put(out, 1 + i, x)?;
        put(out, 9 + i, y)?;
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/zero_divisors.rs"]
mod forms;
pub use forms::*;

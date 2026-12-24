//! Zero divisors of the standard sedenions: an exact test, the annihilator and the 42 planes.
//!
//! Status: implemented. Row `ALGEBRAS-HYPER-SEDENION-ZERO-DIVISORS`. The functions live in
//! [`crate::matrix`] (the function module of the zero-divisor searches); this module is a short
//! path to them. Tests are in `tests/sedenion_zero_divisors.rs`, the specification in
//! `spec/sedenion_zero_divisors.yaml`.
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
// Row `ALGEBRAS-OCT-ZERO-DIVISORS-IN-DIMENSION-32-AND-64`. Citation: derived here and tested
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
use crate::scalar::{Float, Scalar};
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
/// # See also
/// [`is_zero_divisor_in`].
#[must_use]
pub const fn zero_divisor_work_len(levels: usize) -> usize {
    1 << (2 * levels)
}

fn fill<S: Scalar>(sig: &Signature, side: Side, v: &[S], work: &mut [S]) -> Result<usize, Error> {
    check_element(sig, "v", v)?;
    let n = sig.dim();
    if work.len() < n * n {
        return Err(invalid("work", "must hold dim * dim entries"));
    }
    for k in 0..n {
        for j in 0..n {
            let i = k ^ j;
            let (a, b) = if side == Side::Left { (i, j) } else { (j, i) };
            let s = S::from_sign(crate::cd::sign(sig, a, b));
            // Left: (v w)_k = sum v_i w_j sign(i, j); right: (w v)_k = sum w_j v_i sign(j, i).
            work[k * n + j] = fit(v[i].checked_mul(s))?;
        }
    }
    Ok(n)
}

/// Fraction-free Gauss-Jordan; returns the rank and fills `pivots` (column per pivot row).
fn eliminate<S: ExactScalar>(
    work: &mut [S],
    n: usize,
    pivots: &mut [usize; 64],
) -> Result<(usize, S), Error> {
    let mut prev = S::exact_one();
    let mut rank = 0;
    for col in 0..n {
        let Some(p) = (rank..n).find(|&r| work[r * n + col] != S::exact_zero()) else {
            continue;
        };
        if p != rank {
            for j in 0..n {
                work.swap(p * n + j, rank * n + j);
            }
        }
        let piv = work[rank * n + col].clone();
        for i in 0..n {
            if i == rank {
                continue;
            }
            let a = work[i * n + col].clone();
            for j in 0..n {
                let t1 = fit(piv.exact_mul(&work[i * n + j]))?;
                let t2 = fit(a.exact_mul(&work[rank * n + j]))?;
                let d = fit(t1.exact_sub(&t2))?;
                work[i * n + j] = fit(d.exact_div(&prev))?;
            }
        }
        pivots[rank] = col;
        prev = piv;
        rank += 1;
    }
    Ok((rank, prev))
}

fn exact_input<S: ExactScalar>(v: &[S]) -> Result<(), Error> {
    if v.iter().all(ExactScalar::exact_valid) {
        Ok(())
    } else {
        Err(invalid("v", "a coefficient is NaN or infinite"))
    }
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
/// # See also
/// [`annihilator_in`], [`is_zero_divisor_float_in`].
pub fn is_zero_divisor_in<S: ExactScalar>(
    sig: &Signature,
    side: Side,
    v: &[S],
    work: &mut [S],
) -> Result<bool, Error> {
    exact_input(v)?;
    if v.iter().all(|x| *x == S::exact_zero()) {
        check_element_len(sig, v)?;
        return Ok(false);
    }
    let n = fill_exact(sig, side, v, work)?;
    let mut pivots = [0_usize; 64];
    Ok(eliminate(work, n, &mut pivots)?.0 < n)
}

fn check_element_len<S>(sig: &Signature, v: &[S]) -> Result<(), Error> {
    if v.len() == sig.dim() {
        Ok(())
    } else {
        Err(invalid(
            "v",
            "the length must be the dimension of the signature",
        ))
    }
}

fn fill_exact<S: ExactScalar>(
    sig: &Signature,
    side: Side,
    v: &[S],
    work: &mut [S],
) -> Result<usize, Error> {
    check_element_len(sig, v)?;
    let n = sig.dim();
    if work.len() < n * n {
        return Err(invalid("work", "must hold dim * dim entries"));
    }
    for k in 0..n {
        for j in 0..n {
            let i = k ^ j;
            let (a, b) = if side == Side::Left { (i, j) } else { (j, i) };
            work[k * n + j] = if crate::cd::sign(sig, a, b) >= 0 {
                v[i].clone()
            } else {
                fit(v[i].exact_neg())?
            };
        }
    }
    Ok(n)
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
/// # See also
/// [`annihilator_float_in`].
pub fn annihilator_in<S: ExactScalar>(
    sig: &Signature,
    side: Side,
    v: &[S],
    work: &mut [S],
    out: &mut [S],
) -> Result<usize, Error> {
    exact_input(v)?;
    let n = fill_exact(sig, side, v, work)?;
    let mut pivots = [0_usize; 64];
    let (rank, d) = eliminate(work, n, &mut pivots)?;
    let mut count = 0;
    let mut is_pivot = [false; 64];
    for &c in pivots.iter().take(rank) {
        is_pivot[c] = true;
    }
    for f in (0..n).filter(|&f| !is_pivot[f]) {
        if let Some(slot) = out.get_mut(count * n..(count + 1) * n) {
            for x in slot.iter_mut() {
                *x = S::exact_zero();
            }
            slot[f] = d.clone();
            for (r, &c) in pivots.iter().take(rank).enumerate() {
                slot[c] = fit(work[r * n + f].exact_neg())?;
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
    big * T::EPSILON * T::from_f64(16.0 * n as f64)
}

/// Gauss-Jordan with column pivoting; returns the rank, the pivot columns and the smallest pivot
/// magnitude that was accepted.
fn eliminate_float<T: Float>(work: &mut [T], n: usize, pivots: &mut [usize; 64]) -> (usize, T, T) {
    let tol = float_tol(work, n);
    let mut rank = 0;
    let mut smallest = T::MAX;
    let mut largest_rejected = T::ZERO;
    for col in 0..n {
        let mut best = rank;
        let mut mag = T::ZERO;
        for r in rank..n {
            if work[r * n + col].abs() > mag {
                mag = work[r * n + col].abs();
                best = r;
            }
        }
        if rank == n || mag <= tol {
            if mag > largest_rejected {
                largest_rejected = mag;
            }
            continue;
        }
        for j in 0..n {
            work.swap(best * n + j, rank * n + j);
        }
        let p = work[rank * n + col];
        for j in 0..n {
            work[rank * n + j] = work[rank * n + j] / p;
        }
        for i in 0..n {
            if i != rank {
                let a = work[i * n + col];
                for j in 0..n {
                    work[i * n + j] = work[i * n + j] - a * work[rank * n + j];
                }
            }
        }
        if mag < smallest {
            smallest = mag;
        }
        pivots[rank] = col;
        rank += 1;
    }
    (rank, smallest, largest_rejected)
}

fn float_fill<T: Float>(
    sig: &Signature,
    side: Side,
    v: &[T],
    work: &mut [T],
) -> Result<usize, Error> {
    if v.len() != sig.dim() || !v.iter().all(|x| x.is_finite()) {
        return Err(invalid("v", "dim finite coefficients are needed"));
    }
    check_element(sig, "v", v)?;
    let n = sig.dim();
    if work.len() < n * n {
        return Err(invalid("work", "must hold dim * dim entries"));
    }
    fill(sig, side, v, work)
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
    let (rank, smallest, rejected) = eliminate_float(work, n, &mut pivots);
    let clear = T::from_f64(1024.0);
    if rank == n {
        return Ok(if smallest > tol * clear {
            ZeroDivisorTest::No
        } else {
            ZeroDivisorTest::Unknown
        });
    }
    Ok(if rejected == T::ZERO && smallest > tol * clear {
        ZeroDivisorTest::Yes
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
    let (rank, _, _) = eliminate_float(work, n, &mut pivots);
    let mut is_pivot = [false; 64];
    for &c in pivots.iter().take(rank) {
        is_pivot[c] = true;
    }
    let mut count = 0;
    for f in (0..n).filter(|&f| !is_pivot[f]) {
        if let Some(slot) = out.get_mut(count * n..(count + 1) * n) {
            slot.fill(T::ZERO);
            slot[f] = T::ONE;
            for (r, &c) in pivots.iter().take(rank).enumerate() {
                slot[c] = -work[r * n + f];
            }
        }
        count += 1;
    }
    let kept = count.min(out.len() / n);
    for a in 0..kept {
        for _ in 0..2 {
            for b in 0..a {
                let dot = (0..n).fold(T::ZERO, |s, i| s + out[a * n + i] * out[b * n + i]);
                for i in 0..n {
                    out[a * n + i] = out[a * n + i] - dot * out[b * n + i];
                }
            }
        }
        let norm = (0..n)
            .fold(T::ZERO, |s, i| s + out[a * n + i] * out[a * n + i])
            .sqrt();
        if norm == T::ZERO {
            return Err(no_value("the annihilator basis is degenerate"));
        }
        for i in 0..n {
            out[a * n + i] = out[a * n + i] / norm;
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

/// Marks the two-term elements `e_i + s e_j` (`s = 1` slot 0, `s = -1` slot 1) that are a left
/// factor of a zero product with another two-term element. Index `i * 64 + j`.
fn mark(sig: &Signature, flags: &mut [[bool; 2]; 4096]) {
    let n = sig.dim();
    for i in 0..n {
        for j in i + 1..n {
            for (slot, s) in [1_i8, -1].into_iter().enumerate() {
                'search: for k in 0..n {
                    for l in k + 1..n {
                        for t in [1_i8, -1] {
                            if (k, l, t) != (i, j, s) && vanishes(sig, i, j, s, k, l, t) {
                                flags[i * 64 + j][slot] = true;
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
/// # See also
/// [`two_term_zero_divisor_planes`].
pub fn two_term_zero_divisor_count(levels: usize) -> Result<(usize, usize), Error> {
    let sig = Signature::standard(levels)?;
    let mut flags = [[false; 2]; 4096];
    mark(&sig, &mut flags);
    let elements = flags
        .iter()
        .map(|f| usize::from(f[0]) + usize::from(f[1]))
        .sum();
    let planes = flags.iter().filter(|f| f[0] || f[1]).count();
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
/// # See also
/// [`two_term_zero_divisor_count`].
pub fn two_term_zero_divisor_planes(levels: usize, out: &mut [[u8; 2]]) -> Result<usize, Error> {
    let sig = Signature::standard(levels)?;
    let mut flags = [[false; 2]; 4096];
    mark(&sig, &mut flags);
    let mut count = 0;
    for (idx, f) in flags.iter().enumerate() {
        if f[0] || f[1] {
            if let Some(slot) = out.get_mut(count) {
                *slot = [
                    u8::try_from(idx / 64).unwrap_or(0),
                    u8::try_from(idx % 64).unwrap_or(0),
                ];
            }
            count += 1;
        }
    }
    Ok(count)
}

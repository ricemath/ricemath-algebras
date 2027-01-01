//! The matrices of left and right multiplication, and the cross product of seven dimensions.
//!
//! Status: implemented. Row `MULTIPLICATION-MATRICES-AND-CROSS-PRODUCT` supplies this module,
//! its test file `tests/matrix.rs`, and the spec `spec/matrix.yaml`.
//!
//! Functions (signatures preserved; the spec file holds the formula, the
//! citations and the routes):
//!
//! ```text
//! pub fn left_mul_matrix<S: Scalar>(sig: &Signature, a: &[S], out: &mut [S]) -> Result<(), Error>
//! pub fn right_mul_matrix<S: Scalar>(sig: &Signature, a: &[S], out: &mut [S]) -> Result<(), Error>
//! pub fn cross7<S: Scalar>(u: &[S; 7], v: &[S; 7]) -> Result<[S; 7], Error>
//! ```
//!
//! Definitions (`n = sig.dim()`, matrices row-major in the first `n * n` values of `out`):
//! - `L_a` with `a x = L_a x` for every `x`: `L[k][j] = s(k ^ j, j) a_(k ^ j)`.
//! - `R_a` with `x a = R_a x` for every `x`: `R[k][j] = s(j, k ^ j) a_(k ^ j)`.
//! - `cross7(u, v)`: the imaginary part of `(0, u) (0, v)` in `Signature::OCTONION` (`u_1` is
//!   the coefficient of `e_1`, ...); it is orthogonal to `u` and `v`, and
//!   `|u x v|^2 = |u|^2 |v|^2 - (u . v)^2`.
//!
//! `s(i, j)` is `crate::cd::sign` (crate-internal). Input rules: `a` has `n` coefficients and
//! float coefficients are finite (`crate::error::check_element`, name `a`); `out` holds at least
//! `n * n` values (`InvalidInput` `out`); `u`, `v` finite (`InvalidInput` `u` or `v`). A negation
//! of `i64::MIN` or another overflow is `NoValue` (checked operations; `cross7` may call
//! `crate::cd::mul` on stack arrays of 8).

use crate::error::{Error, check_element, check_out, fit, invalid};
use crate::exact_scalar::{ExactScalar, check_exact};
use crate::interval::Interval;
use crate::scalar::{Float, Scalar};
use crate::signature::Signature;

/// Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.
///
/// The row-major matrix `L_a` such that `a x = L_a x`.
///
/// **Precision:** Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion. **Range:** see Usage and Errors below. Citation: definition above; read: none; locator: missing.
/// # Usage
///
/// Use this for the linear map `x -> a x`; use [`right_mul_matrix`] for `x -> x a`.
/// For any signature, `a` has `n = sig.dim()` finite coefficients in basis order.
/// `out` needs at least `n * n` entries; the matrix is row-major and later entries stay.
/// Coefficients retain the units of `a`. Do not confuse rows with basis columns or
/// swap the multiplication side in a noncommutative algebra.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `a` for a wrong length or nonfinite coefficient,
/// then `out` for fewer than `n * n` entries. [`Error::NoValue`] means arithmetic
/// overflow, including a required negation of `i64::MIN`.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::{Signature, left_mul_matrix};
/// let mut out = [0_i64; 4];
/// left_mul_matrix(&Signature::COMPLEX, &[1, 2], &mut out)?;
/// assert_eq!(out, [1, -2, 2, 1]);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
///
/// # References
///
/// - method: `docs/methods/matrix.md#left_mul_matrix`
///
/// # See also
///
/// - [`right_mul_matrix`]: matrix for multiplication on the other side.
/// - [`mul`](crate::mul): apply a product directly without forming a matrix.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [matrix](https://en.wikipedia.org/wiki/Matrix_%28mathematics%29).
pub fn left_mul_matrix<S: Scalar>(sig: &Signature, a: &[S], out: &mut [S]) -> Result<(), Error> {
    multiplication_matrix(sig, a, out, true)
}

/// Gives the matrix that multiplies by `a` on the right.
///
/// The row-major matrix `R_a` such that `x a = R_a x`.
///
/// **Precision:** Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion. **Range:** see Usage and Errors below. Citation: definition above; read: none; locator: missing.
/// # Usage
///
/// Use this for the linear map `x -> x a`; use [`left_mul_matrix`] for `x -> a x`.
/// For any signature, `a` has `n = sig.dim()` finite coefficients in basis order.
/// `out` needs at least `n * n` entries; the matrix is row-major and later entries stay.
/// Coefficients retain the units of `a`. Do not assume the left and right matrices
/// agree in a noncommutative algebra or read the output as column-major.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `a` for a wrong length or nonfinite coefficient,
/// then `out` for fewer than `n * n` entries. [`Error::NoValue`] means arithmetic
/// overflow, including a required negation of `i64::MIN`.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::{Signature, right_mul_matrix};
/// let mut out = [0_i64; 4];
/// right_mul_matrix(&Signature::DUAL, &[1, 2], &mut out)?;
/// assert_eq!(out, [1, 0, 2, 1]);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
///
/// # References
///
/// - method: `docs/methods/matrix.md#right_mul_matrix`
///
/// # See also
///
/// - [`left_mul_matrix`]: matrix for multiplication on the other side.
/// - [`mul`](crate::mul): compute `x a` directly.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [matrix](https://en.wikipedia.org/wiki/Matrix_%28mathematics%29).
pub fn right_mul_matrix<S: Scalar>(sig: &Signature, a: &[S], out: &mut [S]) -> Result<(), Error> {
    multiplication_matrix(sig, a, out, false)
}

/// Fills each row using the coefficient index `i = k xor j`.
fn multiplication_matrix<S: Scalar>(
    sig: &Signature,
    a: &[S],
    out: &mut [S],
    left: bool,
) -> Result<(), Error> {
    check_element(sig, "a", a)?;
    let n = sig.dim();
    check_out(out, n * n)?;
    for (k, row) in out.chunks_mut(n).take(n).enumerate() {
        for (j, slot) in row.iter_mut().enumerate() {
            let i = k ^ j;
            let sign = if left {
                crate::cd::sign(sig, i, j)
            } else {
                crate::cd::sign(sig, j, i)
            };
            if let Some(&value) = a.get(i) {
                *slot = fit(value.checked_mul(S::from_sign(sign)))?;
            }
        }
    }
    Ok(())
}

/// Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.
///
/// The imaginary part of `(0, u)(0, v)` in the standard octonions.
///
/// **Precision:** Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion. **Range:** see Usage and Errors below. Citation: definition above; read: none; locator: missing.
/// # Usage
///
/// Use this for a seven-dimensional cross product in the standard octonion basis.
/// Each input holds seven finite coefficients, ordered `e_1` through `e_7`; output
/// units are the product of the input units. Use [`mul`](crate::mul) for the full
/// octonion product, including its real part. Do not prepend a real coefficient
/// or substitute a three-dimensional cross-product convention.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `u`, then `v`, for a nonfinite coefficient.
/// [`Error::NoValue`] means a product or partial sum overflows or is nonfinite,
/// including intermediate arithmetic for the full octonion product.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::cross7;
/// let u = [1_i64, 0, 0, 0, 0, 0, 0];
/// let v = [0, 1, 0, 0, 0, 0, 0];
/// assert_eq!(cross7(&u, &v)?, [0, 0, 1, 0, 0, 0, 0]);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
///
/// # References
///
/// - method: `docs/methods/matrix.md#cross7`
///
/// # See also
///
/// - [`mul`](crate::mul): full product for any signature.
/// - [`commutator`](crate::commutator): difference of the two product orders.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [seven-dimensional cross product](https://en.wikipedia.org/wiki/Seven-dimensional_cross_product).
pub fn cross7<S: Scalar>(u: &[S; 7], v: &[S; 7]) -> Result<[S; 7], Error> {
    for (name, input) in [("u", u), ("v", v)] {
        if !input.iter().all(|x| x.is_valid()) {
            return Err(invalid(name, "a coefficient is NaN or infinite"));
        }
    }
    let mut a = [S::ZERO; 8];
    let mut b = [S::ZERO; 8];
    for (slot, &value) in a.iter_mut().skip(1).zip(u) {
        *slot = value;
    }
    for (slot, &value) in b.iter_mut().skip(1).zip(v) {
        *slot = value;
    }
    let mut product = [S::ZERO; 8];
    crate::cd::mul(&Signature::OCTONION, &a, &b, &mut product)?;
    let mut result = [S::ZERO; 7];
    for (slot, &value) in result.iter_mut().zip(product.iter().skip(1)) {
        *slot = value;
    }
    Ok(result)
}

/// Enumerates ordered two-term zero-divisor pairs in basis order.
/// **Precision:** Exact basis-sign arithmetic; no floating-point approximation or promotion. **Range:** see Usage and Errors below. Citation: definition above; read: none; locator: missing.
/// # Usage
/// Searches `(e_i + s e_j)(e_k + t e_l) = 0`, with `i < j`, `k < l`.
/// Loops run in order `i, j, s, k, l, t`, with signs `1, -1`.
/// Writes `[i, j, s, k, l, t]` into the available output slots and returns
/// the total count even when `out` is empty or truncated. Unused slots stay.
/// This searches only two-term elements, not every possible zero divisor.
/// # Errors
/// None: four signed basis terms and their sums fit in `i8` for every valid signature.
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, matrix::two_term_zero_divisors};
/// let mut pairs = [[0; 6]; 4];
/// assert!(two_term_zero_divisors(&Signature::SPLIT_COMPLEX, &mut pairs) > 0);
/// ```
/// # References
///
/// - method: `docs/methods/matrix.md#two_term_zero_divisors`
///
/// # See also
/// [`is_zero_divisor_pair`] checks elements; [`crate::cd::basis_product`] gives basis products.
pub fn two_term_zero_divisors(sig: &Signature, out: &mut [[i8; 6]]) -> usize {
    // The dimension bound makes every basis index representable in i8.
    let n = i8::try_from(sig.dim()).unwrap_or(64);
    let index = |v: i8| usize::from(v.unsigned_abs());
    let mut count = 0;
    for i in 0..n {
        for j in i + 1..n {
            for s in [1, -1] {
                for k in 0..n {
                    for l in k + 1..n {
                        let signs = [(i, k), (i, l), (j, k), (j, l)]
                            .map(|(a, b)| crate::cd::sign(sig, index(a), index(b)));
                        for t in [1, -1] {
                            let [a, b, c, d] = signs;
                            let terms = [
                                (i ^ k, a),
                                (i ^ l, t * b),
                                (j ^ k, s * c),
                                (j ^ l, s * t * d),
                            ];
                            if terms.iter().all(|&(index, _)| {
                                terms.iter().fold(0_i8, |sum, &(other, v)| {
                                    sum + if other == index { v } else { 0 }
                                }) == 0
                            }) {
                                if let Some(slot) = out.get_mut(count) {
                                    *slot = [i, j, s, k, l, t];
                                }
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    count
}

/// Tests whether two nonzero elements have ordered product zero.
/// **Precision:** Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion. **Range:** see Usage and Errors below. Citation: definition above; read: none; locator: missing.
/// # Usage
/// Each element has `sig.dim()` finite coefficients. Zero equality is exact, also for floats.
/// Either zero operand gives false. The product order is `a b`.
/// # Errors
/// [`Error::InvalidInput`] names `a`, then `b`, for wrong lengths or nonfinite coefficients.
/// [`Error::NoValue`] means a product or partial sum overflowed.
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, matrix::is_zero_divisor_pair};
/// assert!(is_zero_divisor_pair(&Signature::SPLIT_COMPLEX, &[1_i64, 1], &[1, -1])?);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/matrix.md#is_zero_divisor_pair`
///
/// # See also
/// [`two_term_zero_divisors`] searches basis pairs; [`crate::cd::mul`] computes products.
pub fn is_zero_divisor_pair<S: Scalar>(sig: &Signature, a: &[S], b: &[S]) -> Result<bool, Error> {
    check_element(sig, "a", a)?;
    check_element(sig, "b", b)?;
    if a.iter().all(|&x| x == S::ZERO) || b.iter().all(|&x| x == S::ZERO) {
        return Ok(false);
    }
    let mut product = [S::ZERO; crate::MAX_DIM];
    crate::cd::mul(sig, a, b, &mut product)?;
    Ok(product.iter().take(sig.dim()).all(|&x| x == S::ZERO))
}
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
    v.iter()
        .try_fold(S::exact_zero(), |acc, x| acc.r_add(&x.r_mul(x)?))
}

fn check16<S: ExactScalar>(v: &[S]) -> Result<(), Error> {
    check_exact(&Signature::SEDENION, "v", v)
}

/// The quartic `D2 = N^2 - 4 (|a|^2 |b|^2 - (a.b)^2)` of a sedenion `v`.
/// **Precision:** exact checked arithmetic. **Range:** an overflow gives [`Error::NoValue`].
/// Citation: derived here and tested exactly; read: none; locator: missing.
/// # Usage
/// `v` has 16 coefficients. A nonzero `v` is a zero divisor exactly when the result is 0.
/// # Errors
/// [`Error::InvalidInput`] `v` for a wrong length; [`Error::NoValue`] for an overflow.
/// # Examples
/// ```
/// use ricemath_algebras::zero_divisors::zero_divisor_quartic;
/// let mut v = [0_i64; 16];
/// v[1] = 1;
/// v[10] = 1;
/// assert_eq!(zero_divisor_quartic(&v)?, 0);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/matrix.md#zero_divisor_quartic`
///
/// # See also
/// [`left_determinant`], [`is_zero_divisor`].
pub fn zero_divisor_quartic<S: ExactScalar>(v: &[S]) -> Result<S, Error> {
    check16(v)?;
    quartic(v)
}

/// The determinant of the left multiplication matrix, `N^4 D2^2`.
/// **Precision:** exact checked arithmetic. **Range:** an overflow gives [`Error::NoValue`].
/// Citation: derived here and tested exactly; read: none; locator: missing.
/// # Usage
/// Some lists give `N^4 D2`; that is wrong, the exact tests show the square.
/// # Errors
/// [`Error::InvalidInput`] `v` for a wrong length; [`Error::NoValue`] for an overflow.
/// # Examples
/// ```
/// use ricemath_algebras::zero_divisors::left_determinant;
/// let mut v = [0_i64; 16];
/// v[0] = 1;
/// assert_eq!(left_determinant(&v)?, 1);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/matrix.md#left_determinant`
///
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
/// **Precision:** exact for `i64`, `Fraction` and `Surd`. **Range:** an overflow gives [`Error::NoValue`].
/// Citation: derived here and tested exactly; read: none; locator: missing.
/// # Usage
/// The zero element is not a zero divisor.
/// # Errors
/// [`Error::InvalidInput`] `v` for a wrong length; [`Error::NoValue`] for an overflow.
/// # Examples
/// ```
/// use ricemath_algebras::zero_divisors::is_zero_divisor;
/// let mut v = [0_i64; 16];
/// v[1] = 1;
/// v[10] = 1;
/// assert!(is_zero_divisor(&v)?);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/matrix.md#is_zero_divisor`
///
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
/// **Precision:** guaranteed bounds. **Range:** nonfinite input is [`Error::InvalidInput`].
/// Citation: derived here and tested exactly; read: none; locator: missing.
/// # Usage
/// `Yes` only when `D2` is exactly 0; `No` when its interval excludes 0; else `Unknown`.
/// # Errors
/// [`Error::InvalidInput`] `v` for a wrong length or a nonfinite value; [`Error::NoValue`] for an overflow.
/// # Examples
/// ```
/// use ricemath_algebras::zero_divisors::{ZeroDivisorTest, is_zero_divisor_float};
/// let mut v = [0.0_f64; 16];
/// v[1] = 1.0;
/// v[10] = 1.0;
/// assert_eq!(is_zero_divisor_float(&v)?, ZeroDivisorTest::Yes);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
/// # References
///
/// - method: `docs/methods/matrix.md#is_zero_divisor_float`
///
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
            if i == rank {
                continue;
            }
            for j in 0..DIM {
                let value = fit(p
                    .exact_mul(&entry(m, i, j))
                    .and_then(|x| x.exact_sub(&f.exact_mul(&entry(m, rank, j))?))
                    .and_then(|x| x.exact_div(&prev)))?;
                put(m, i, j, value);
            }
        }
        if let Some(slot) = pivots.get_mut(rank) {
            *slot = c;
        }
        prev = p;
        rank += 1;
    }
    Ok((pivots, rank, prev))
}

/// A basis of all `w` with `v w = 0` (the right annihilator), exact.
/// **Precision:** exact checked arithmetic. **Range:** an overflow gives [`Error::NoValue`].
/// Citation: derived here and tested exactly; read: none; locator: missing.
/// # Usage
/// Writes the basis to `out` and returns its size: 4 for each nonzero zero divisor, 0 for other
/// nonzero `v`, 16 for `v = 0`. The vectors are the kernel of `L_v`, scaled to avoid division.
/// # Errors
/// [`Error::InvalidInput`] `v` for a wrong length; [`Error::InvalidInput`] `out` when it is too short for the
/// basis; [`Error::NoValue`] for an overflow.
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
/// # References
///
/// - method: `docs/methods/matrix.md#annihilator`
///
/// # See also
/// [`annihilator_float`], [`is_zero_divisor`].
pub fn annihilator<S: ExactScalar>(v: &[S], out: &mut [[S; DIM]]) -> Result<usize, Error> {
    check16(v)?;
    // D2 != 0 means det(L_v) != 0: the kernel is empty, and no elimination can overflow.
    if quartic(v)? != S::exact_zero() {
        return Ok(0);
    }
    let mut m = left_matrix(v)?;
    let (pivots, rank, scale) = eliminate(&mut m)?;
    let count = DIM - rank;
    check_out(out, count)?;
    let used = pivots.get(..rank).unwrap_or(&[]);
    let free: [bool; DIM] = core::array::from_fn(|c| !used.contains(&c));
    // Every pivot value is `scale`: w_free = scale, w_pivot_r = -M[r][free].
    let mut written = 0;
    for f in (0..DIM).filter(|&c| free.get(c) == Some(&true)) {
        let mut w: [S; DIM] = core::array::from_fn(|_| S::exact_zero());
        if let Some(slot) = w.get_mut(f) {
            *slot = scale.clone();
        }
        for (r, &c) in used.iter().enumerate() {
            let value = fit(entry(&m, r, f).exact_neg())?;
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
/// [`Error::InvalidInput`] `v` for a wrong length or a nonfinite value; [`Error::InvalidInput`] `out` when too short.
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
/// # References
///
/// - method: `docs/methods/matrix.md#annihilator_float`
///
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
/// # References
///
/// - method: `docs/methods/matrix.md#zero_divisor_planes`
///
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

#[rustfmt::skip]
#[path = "generated/matrix.rs"]
mod forms;
pub use forms::*;

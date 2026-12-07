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
use crate::scalar::Scalar;
use crate::signature::Signature;

/// The row-major matrix `L_a` such that `a x = L_a x`.
///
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
/// # See also
///
/// - [`right_mul_matrix`]: matrix for multiplication on the other side.
/// - [`mul`](crate::mul): apply a product directly without forming a matrix.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use this for the linear map `x -> a x`; use [`right_mul_matrix`] for `x -> x a`. For any signature, `a` has `n = sig.dim()` finite coefficients in basis order. `out` needs at least `n * n` entries; the matrix is row-major and later entr <<cut 147 chars by kit>>
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use this for the linear map `x -> a x`; use [`right_mul_matrix`] for `x -> x a`. For any signature, `a` has `n = sig.dim()` finite coefficients in basis order. `out` needs at least `n * n` entries; the matrix is row-major and later entries stay. Coefficients retain the units of `a`. Do not confuse rows with basis columns or swap the multiplication side in a noncommutative algebra.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use this for the linear map `x -> a x`; use [`right_mul_matrix`] for `x -> x a`. For any signature, `a` has `n = sig.dim()` finite coefficients in basis order. `out` needs at least `n * n` entries; the matrix is row-major and later entries stay. Coefficients retain the units of `a`. Do not confuse rows with basis columns or swap the multiplication side in a noncommutative algebra.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
pub fn left_mul_matrix<S: Scalar>(sig: &Signature, a: &[S], out: &mut [S]) -> Result<(), Error> {
    multiplication_matrix(sig, a, out, true)
}

/// The row-major matrix `R_a` such that `x a = R_a x`.
///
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
/// # See also
///
/// - [`left_mul_matrix`]: matrix for multiplication on the other side.
/// - [`mul`](crate::mul): compute `x a` directly.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use this for the linear map `x -> x a`; use [`left_mul_matrix`] for `x -> a x`. For any signature, `a` has `n = sig.dim()` finite coefficients in basis order. `out` needs at least `n * n` entries; the matrix is row-major and later entri <<cut 158 chars by kit>>
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use this for the linear map `x -> x a`; use [`left_mul_matrix`] for `x -> a x`. For any signature, `a` has `n = sig.dim()` finite coefficients in basis order. `out` needs at least `n * n` entries; the matrix is row-major and later entries stay. Coefficients retain the units of `a`. Do not assume the left and right matrices agree in a noncommutative algebra or read the output as column-major.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use this for the linear map `x -> x a`; use [`left_mul_matrix`] for `x -> a x`. For any signature, `a` has `n = sig.dim()` finite coefficients in basis order. `out` needs at least `n * n` entries; the matrix is row-major and later entries stay. Coefficients retain the units of `a`. Do not assume the left and right matrices agree in a noncommutative algebra or read the output as column-major.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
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

/// The imaginary part of `(0, u)(0, v)` in the standard octonions.
///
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
/// # See also
///
/// - [`mul`](crate::mul): full product for any signature.
/// - [`commutator`](crate::commutator): difference of the two product orders.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use this for a seven-dimensional cross product in the standard octonion basis. Each input holds seven finite coefficients, ordered `e_1` through `e_7`; output units are the product of the input units. Use [`mul`](crate::mul) for the ful <<cut 138 chars by kit>>
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use this for a seven-dimensional cross product in the standard octonion basis. Each input holds seven finite coefficients, ordered `e_1` through `e_7`; output units are the product of the input units. Use [`mul`](crate::mul) for the full octonion product, including its real part. Do not prepend a real coefficient or substitute a three-dimensional cross-product convention.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use this for a seven-dimensional cross product in the standard octonion basis. Each input holds seven finite coefficients, ordered `e_1` through `e_7`; output units are the product of the input units. Use [`mul`](crate::mul) for the full octonion product, including its real part. Do not prepend a real coefficient or substitute a three-dimensional cross-product convention.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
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
/// # See also
/// [`is_zero_divisor_pair`] checks elements; [`crate::cd::basis_product`] gives basis products.
///
/// # Precision
/// Exact basis-sign arithmetic; no floating-point approximation or promotion.
/// # Range
/// Searches `(e_i + s e_j)(e_k + t e_l) = 0`, with `i < j`, `k < l`. Loops run in order `i, j, s, k, l, t`, with signs `1, -1`. Writes `[i, j, s, k, l, t]` into the available output slots and returns the total count even when `out` is empt <<cut 105 chars by kit>>
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Exact basis-sign arithmetic; no floating-point approximation or promotion.
/// # Range
/// Searches `(e_i + s e_j)(e_k + t e_l) = 0`, with `i < j`, `k < l`. Loops run in order `i, j, s, k, l, t`, with signs `1, -1`. Writes `[i, j, s, k, l, t]` into the available output slots and returns the total count even when `out` is empty or truncated. Unused slots stay. This searches only two-term elements, not every possible zero divisor.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Exact basis-sign arithmetic; no floating-point approximation or promotion.
/// # Range
/// Searches `(e_i + s e_j)(e_k + t e_l) = 0`, with `i < j`, `k < l`. Loops run in order `i, j, s, k, l, t`, with signs `1, -1`. Writes `[i, j, s, k, l, t]` into the available output slots and returns the total count even when `out` is empty or truncated. Unused slots stay. This searches only two-term elements, not every possible zero divisor.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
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
/// # See also
/// [`two_term_zero_divisors`] searches ba
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 1328 bytes)

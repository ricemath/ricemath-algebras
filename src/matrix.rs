//! The matrices of left and right multiplication, and the cross product of seven dimensions.
//!
//! Status: implemented. Row `MULTIPLICATION-MATRICES-AND-CROSS-PRODUCT` supplies this module,
//! its test file `tests/matrix.rs`, and the spec `spec/matrix.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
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
/// `a` has `sig.dim()` finite coefficients. The first `n * n` entries of `out`
/// receive `L[k][j] = s(k ^ j, j) a_(k ^ j)`; later entries are kept.
///
/// # Errors
///
/// [`Error::InvalidInput`] `a` for a wrong length or a nonfinite coefficient,
/// then `out` if fewer than `n * n` entries. [`Error::NoValue`] on overflow,
/// including a required negation of `i64::MIN`.
///
/// # Example
///
/// ```
/// use ricemath_algebras::{Signature, matrix::left_mul_matrix};
/// let mut out = [0_i64; 4];
/// left_mul_matrix(&Signature::COMPLEX, &[1, 2], &mut out).unwrap();
/// assert_eq!(out, [1, -2, 2, 1]);
/// ```
pub fn left_mul_matrix<S: Scalar>(sig: &Signature, a: &[S], out: &mut [S]) -> Result<(), Error> {
    multiplication_matrix(sig, a, out, true)
}

/// The row-major matrix `R_a` such that `x a = R_a x`.
///
/// `a` has `sig.dim()` finite coefficients. The first `n * n` entries of `out`
/// receive `R[k][j] = s(j, k ^ j) a_(k ^ j)`; later entries are kept.
///
/// # Errors
///
/// [`Error::InvalidInput`] `a` for a wrong length or a nonfinite coefficient,
/// then `out` if fewer than `n * n` entries. [`Error::NoValue`] on overflow,
/// including a required negation of `i64::MIN`.
///
/// # Example
///
/// ```
/// use ricemath_algebras::{Signature, matrix::right_mul_matrix};
/// let mut out = [0_i64; 4];
/// right_mul_matrix(&Signature::DUAL, &[1, 2], &mut out).unwrap();
/// assert_eq!(out, [1, 0, 2, 1]);
/// ```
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
    // The spec requires NoValue whenever a coefficient has no negative (`i64::MIN`).
    for &value in a {
        fit(value.checked_mul(S::from_sign(-1)))?;
    }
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
/// Both arrays contain seven finite coefficients in basis order `e_1` to `e_7`.
/// The product uses stack arrays and the checked octonion multiplication rule.
///
/// # Errors
///
/// [`Error::InvalidInput`] `u`, then `v`, for a nonfinite coefficient.
/// [`Error::NoValue`] if any product or partial sum overflows or is nonfinite.
///
/// # Example
///
/// ```
/// use ricemath_algebras::matrix::cross7;
/// assert_eq!(cross7(&[1_i64, 0, 0, 0, 0, 0, 0], &[0, 1, 0, 0, 0, 0, 0]),
///            Ok([0, 0, 1, 0, 0, 0, 0]));
/// ```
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

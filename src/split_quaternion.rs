//! The split-quaternions (coquaternions) as 2 x 2 real matrices, and the kind of an element.
//!
//! Status: implemented. Row `SPLIT-QUATERNION-MATRIX-FORM` writes this module and its test file
//! `tests/split_quaternion.rs`, and sets `status: implemented` in `spec/split_quaternion.yaml`.
//!
//! Public functions (the spec file holds the formula, the
//! citations and the routes):
//!
//! ```text
//! pub fn split_quaternion_to_matrix<S: Scalar>(q: &[S; 4]) -> Result<[S; 4], Error>
//! pub fn split_quaternion_from_matrix<T: Float>(m: &[T; 4]) -> Result<[T; 4], Error>
//! pub fn split_quaternion_kind<S: Scalar + PartialOrd>(q: &[S; 4]) -> Result<i8, Error>
//! ```
//!
//! The algebra is `Signature::SPLIT_QUATERNION` (`e_1^2 = -1`, `e_2^2 = e_3^2 = 1`,
//! `e_3 = e_1 e_2`). The map `M(q) = q_0 I + q_1 M_1 + q_2 M_2 + q_3 M_1 M_2` with
//! `M_1 = [[0, 1], [-1, 0]]` and `M_2 = [[0, 1], [1, 0]]` is an isomorphism onto the real 2 x 2
//! matrices: `M(q r) = M(q) M(r)` and `det M(q) = N(q)`. Row-major:
//!
//! ```text
//! split_quaternion_to_matrix(q) = [q_0 + q_3, q_1 + q_2, q_2 - q_1, q_0 - q_3]
//! split_quaternion_from_matrix(m) = [(m_0 + m_3) / 2, (m_1 - m_2) / 2, (m_1 + m_2) / 2, (m_0 - m_3) / 2]
//! split_quaternion_kind(q) = the sign of N(v) = q_1^2 - q_2^2 - q_3^2 (v = the vector part):
//!     1 elliptic (v^2 < 0), 0 parabolic (v^2 = 0, also v = 0), -1 hyperbolic (v^2 > 0)
//! ```
//!
//! Input rules: float inputs are finite (`InvalidInput` `q` or `m`). Every sum, difference and
//! square is checked: an `i64` overflow or a float result that is not finite is `NoValue`.
//! Compute `(a + b) * 0.5` for the halves of `from_matrix`.

use crate::error::{Error, check_element, fit};
use crate::{Float, Scalar, Signature};

/// Returns the row-major matrix `[q0 + q3, q1 + q2, q2 - q1, q0 - q3]`.
///
/// This map preserves split-quaternion multiplication and maps the norm to the
/// determinant. All floating coefficients of `q` must be finite.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for a nonfinite coefficient of `q`, or
/// [`Error::NoValue`] when a sum or difference does not fit the scalar type.
///
/// # Example
/// ```
/// let m = ricemath_algebras::split_quaternion::split_quaternion_to_matrix(&[1_i64, 2, 3, 4])?;
/// assert_eq!(m, [5, 5, 1, -3]);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
pub fn split_quaternion_to_matrix<S: Scalar>(q: &[S; 4]) -> Result<[S; 4], Error> {
    check_element(&Signature::SPLIT_QUATERNION, "q", q)?;
    let &[real, elliptic, hyperbolic, mixed] = q;
    Ok([
        fit(real.checked_add(mixed))?,
        fit(elliptic.checked_add(hyperbolic))?,
        fit(hyperbolic.checked_sub(elliptic))?,
        fit(real.checked_sub(mixed))?,
    ])
}

/// Returns `[(m0 + m3)/2, (m1 - m2)/2, (m1 + m2)/2, (m0 - m3)/2]`.
///
/// The input is a row-major real 2 x 2 matrix with finite coefficients.
/// Each sum or difference is computed before multiplication by one half.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for a nonfinite coefficient of `m`, or
/// [`Error::NoValue`] when a result or intermediate value is nonfinite.
///
/// # Example
/// ```
/// let q = ricemath_algebras::split_quaternion::split_quaternion_from_matrix(&[5.0_f64, 5.0, 1.0, -3.0])?;
/// assert_eq!(q.map(f64::to_bits), [1.0_f64, 2.0, 3.0, 4.0].map(f64::to_bits));
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
pub fn split_quaternion_from_matrix<T: Float>(m: &[T; 4]) -> Result<[T; 4], Error> {
    check_element(&Signature::SPLIT_QUATERNION, "m", m)?;
    let &[a, b, c, d] = m;
    Ok([
        fit(fit(a.checked_add(d))?.checked_mul(T::HALF))?,
        fit(fit(b.checked_sub(c))?.checked_mul(T::HALF))?,
        fit(fit(b.checked_add(c))?.checked_mul(T::HALF))?,
        fit(fit(a.checked_sub(d))?.checked_mul(T::HALF))?,
    ])
}

/// Returns the sign of the vector norm `q1^2 - q2^2 - q3^2`.
///
/// The kind is 1 for elliptic, 0 for parabolic (including a zero vector part),
/// and -1 for hyperbolic elements. All floating coefficients of `q` must be finite.
/// Every square and subtraction is checked before comparing the norm with zero.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for a nonfinite coefficient of `q`, or
/// [`Error::NoValue`] when an intermediate value does not fit the scalar type.
///
/// # Example
/// ```
/// let kind = ricemath_algebras::split_quaternion::split_quaternion_kind(&[0_i64, 1, 0, 0])?;
/// assert_eq!(kind, 1);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
pub fn split_quaternion_kind<S: Scalar + PartialOrd>(q: &[S; 4]) -> Result<i8, Error> {
    check_element(&Signature::SPLIT_QUATERNION, "q", q)?;
    let &[_, elliptic, hyperbolic, mixed] = q;
    let positive = fit(elliptic.checked_mul(elliptic))?;
    let negative = fit(hyperbolic.checked_mul(hyperbolic))?;
    let mixed_square = fit(mixed.checked_mul(mixed))?;
    let norm = fit(fit(positive.checked_sub(negative))?.checked_sub(mixed_square))?;
    if norm > S::ZERO {
        Ok(1)
    } else if norm < S::ZERO {
        Ok(-1)
    } else {
        Ok(0)
    }
}

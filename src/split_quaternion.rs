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
/// # Usage
/// Use this isomorphism to perform split-quaternion multiplication with real
/// 2 x 2 matrices; use [`split_quaternion_from_matrix`] to convert back.
/// `q` contains `[q0, q1, q2, q3]` in the [`Signature::SPLIT_QUATERNION`] basis;
/// no physical units are prescribed. It accepts `i64`, `f32`, or `f64`
/// coefficients, with finite inputs required for floats and checked arithmetic.
/// The determinant equals the full norm. Keep the returned entries in row-major
/// order; this is not the matrix representation of ordinary quaternions.
///
/// # Errors
/// Returns [`Error::InvalidInput`] if any coefficient of `q` is NaN or infinite.
/// Returns [`Error::NoValue`] if any sum or difference overflows `i64` or
/// produces a nonfinite floating result.
///
/// # Examples
/// ```
/// use ricemath_algebras::split_quaternion_to_matrix;
///
/// fn main() -> Result<(), ricemath_algebras::Error> {
///     let matrix = split_quaternion_to_matrix(&[1_i64, 2, 3, 4])?;
///     assert_eq!(matrix, [5, 5, 1, -3]);
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`split_quaternion_from_matrix`] converts a matrix back to coefficients.
/// - [`split_quaternion_kind`] classifies the vector part.
/// - [`norm`](crate::norm) computes the full norm directly from coefficients.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Use this isomorphism to perform split-quaternion multiplication with real 2 x 2 matrices; use [`split_quaternion_from_matrix`] to convert back. `q` contains `[q0, q1, q2, q3]` in the [`Signature::SPLIT_QUATERNION`] basis; no physical units are prescribed. It accepts `i64`, `f32`, or `f64` coefficients, with finite inputs required for floats and checked arithmetic. The determinant equals the full norm. Keep the returned entries in row-major order; this is not the matrix representation of ordinary quaternions.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Use this isomorphism to perform split-quaternion multiplication with real 2 x 2 matrices; use [`split_quaternion_from_matrix`] to convert back. `q` contains `[q0, q1, q2, q3]` in the [`Signature::SPLIT_QUATERNION`] basis; no physical units are prescribed. It accepts `i64`, `f32`, or `f64` coefficients, with finite inputs required for floats and checked arithmetic. The determinant equals the full norm. Keep the returned entries in row-major order; this is not the matrix representation of ordinary quaternions.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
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
/// # Usage
/// Use this inverse isomorphism to recover split-quaternion coefficients from
/// a real 2 x 2 matrix; use [`split_quaternion_to_matrix`] for the forward map.
/// `m` contains finite `f32` or `f64` entries `[m00, m01, m10, m11]` in row-major
/// order; no physical units are prescribed. The result is `[q0, q1, q2, q3]`
/// in the [`Signature::SPLIT_QUATERNION`] basis. Integer inputs are not accepted
/// because the inverse takes halves. Do not pass column-major entries.
/// Sums and differences must remain finite before multiplication by one half,
/// even when the final coefficient would fit.
///
/// # Errors
/// Returns [`Error::InvalidInput`] if any entry of `m` is NaN or infinite.
/// Returns [`Error::NoValue`] if a sum, difference, or result is nonfinite,
/// including an intermediate overflow before halving.
///
/// # Examples
/// ```
/// use ricemath_algebras::split_quaternion_from_matrix;
///
/// fn main() -> Result<(), ricemath_algebras::Error> {
///     let q = split_quaternion_from_matrix(&[5.0_f64, 5.0, 1.0, -3.0])?;
///     assert_eq!(q.map(f64::to_bits), [1.0_f64, 2.0, 3.0, 4.0].map(f64::to_bits));
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`split_quaternion_to_matrix`] converts coefficients to a row-major matrix.
/// - [`split_quaternion_kind`] classifies the recovered vector part.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Use this inverse isomorphism to recover split-quaternion coefficients from a real 2 x 2 matrix; use [`split_quaternion_to_matrix`] for the forward map. `m` contains finite `f32` or `f64` entries `[m00, m01, m10, m11]` in row-major order; no physical units are prescribed. The result is `[q0, q1, q2, q3]` in the [`Signature::SPLIT_QUATERNION`] basis. Integer inputs are not accepted because the inverse takes halves. Do not pass column-major entries. Sums and differences must remain finite before multiplication by one half, even when the final coefficient would fit.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// All arithmetic and libm calls use the caller type (`f32` or `f64`), with rounding at each step.
/// # Range
/// Use this inverse isomorphism to recover split-quaternion coefficients from a real 2 x 2 matrix; use [`split_quaternion_to_matrix`] for the forward map. `m` contains finite `f32` or `f64` entries `[m00, m01, m10, m11]` in row-major order; no physical units are prescribed. The result is `[q0, q1, q2, q3]` in the [`Signature::SPLIT_QUATERNION`] basis. Integer inputs are not accepted because the inverse takes halves. Do not pass column-major entries. Sums and differences must remain finite before multiplication by one half, even when the final coefficient would fit.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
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
/// # Usage
/// Use this to classify the vector part: 1 is elliptic, 0 is parabolic (including
/// a zero vector part), and -1 is hyperbolic. Use [`norm`](crate::norm) for the
/// full norm instead; the scalar coefficient does not affect the kind.
/// `q` contains `[q0, q1, q2, q3]` in the [`Signature::SPLIT_QUATERNION`] basis;
/// no physical units are prescribed. It accepts `i64`, `f32`, or `f64`, with
/// every floating coefficient finite, including `q0`. Squares and subtractions
/// must fit the type before cancellation. Floating comparisons use zero
/// directly, so nearly null vector parts can be sensitive to rounding.
///
/// # Errors
/// Returns [`Error::InvalidInput`] if any coefficient of `q` is NaN or infinite.
/// Returns [`Error::NoValue`] if any square or subtraction overflows `i64` or
/// produces a nonfinite floating result, even if the final norm would fit.
///
/// # Examples
/// ```
/// use ricemath_algebras::split_quaternion_kind;
///
/// fn main() -> Result<(), ricemath_algebras::Error> {
///     let kind = split_quaternion_kind(&[0_i64, 1, 0, 0])?;
///     assert_eq!(kind, 1); // Elliptic vector part.
///     Ok(())
/// }
/// ```
///
/// # See also
/// - [`split_quaternion_to_matrix`] gives the matrix whose determinant is the full norm.
/// - [`norm`](crate::norm) includes the scalar coefficient in the full norm.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use this to classify the vector part: 1 is elliptic, 0 is parabolic (including a zero vector part), and -1 is hyperbolic. Use [`norm`](crate::norm) for the full norm instead; the scalar coefficient does not affect the kind. `q` contains `[q0, q1, q2, q3]` in the [`Signature::SPLIT_QUATERNION`] basis; no physical units are prescribed. It accepts `i64`, `f32`, or `f64`, with every floating coefficient finite, including `q0`. Squares and subtractions must fit the type before cancellation. Floating comparisons use zero directly, so nearly null vector parts can be sensitive to rounding.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use this to classify the vector part: 1 is elliptic, 0 is parabolic (including a zero vector part), and -1 is hyperbolic. Use [`norm`](crate::norm) for the full norm instead; the scalar coefficient does not affect the kind. `q` contains `[q0, q1, q2, q3]` in the [`Signature::SPLIT_QUATERNION`] basis; no physical units are prescribed. It accepts `i64`, `f32`, or `f64`, with every floating coefficient finite, including `q0`. Squares and subtractions must fit the type before cancellation. Floating comparisons use zero directly, so nearly null vector parts can be sensitive to rounding.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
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

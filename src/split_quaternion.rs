//! The split-quaternions (coquaternions) as 2 x 2 real matrices, and the kind of an element.
//!
//! Status: planned. Row `SPLIT-QUATERNION-MATRIX-FORM` writes this module and its test file
//! `tests/split_quaternion.rs`, and sets `status: implemented` in `spec/split_quaternion.yaml`.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! citations and the routes):
//!
//! ```text
//! pub fn split_quaternion_to_matrix<S: Scalar>(q: &[S; 4]) -> Result<[S; 4], Error>
//! pub fn split_quaternion_from_matrix<T: Float>(m: &[T; 4]) -> Result<[T; 4], Error>
//! pub fn split_quaternion_kind<S: Scalar>(q: &[S; 4]) -> Result<i8, Error>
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

//! The properties of the algebra of a signature, decided exactly on the basis: commutative,
//! associative, alternative, flexible, composition.
//!
//! Status: implemented. Row `ALGEBRA-PROPERTIES` writes this module and its test file
//! `tests/properties.rs`, and sets `status: implemented` in `spec/properties.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! citations and the routes):
//!
//! ```text
//! pub fn is_commutative(sig: &Signature) -> bool
//! pub fn is_associative(sig: &Signature) -> bool
//! pub fn is_alternative(sig: &Signature) -> bool
//! pub fn is_flexible(sig: &Signature) -> bool
//! pub fn is_composition(sig: &Signature) -> bool
//! ```
//!
//! Each property is a polynomial identity, so it holds for all elements exactly when it holds on
//! the basis (the identities are multilinear after linearization; the field has characteristic
//! 0). Use `crate::cd::sign(sig, i, j)` (crate-internal; `e_i e_j = s e_(i xor j)`) and
//! `Signature::weight` (crate-internal; the norm weight `w_i`). `n = sig.dim()`; all loops over
//! `0..n`. In integers (`i32`):
//!
//! ```text
//! s(i, j) = sign(sig, i, j)
//! A(i, j, k) = s(i, j) s(i ^ j, k) - s(j, k) s(i, j ^ k)    (the associator of e_i, e_j, e_k;
//!                                                          both products are at index i^j^k)
//! commutative:  s(i, j) == s(j, i) for all i, j
//! associative:  A(i, j, k) == 0 for all i, j, k
//! alternative:  A(i, j, k) + A(j, i, k) == 0 and A(k, i, j) + A(k, j, i) == 0 for all i, j, k
//! flexible:     A(i, j, k) + A(k, j, i) == 0 for all i, j, k
//! composition:  N(x y) = N(x) N(y) as polynomials:
//!     w(i ^ j) s(i, j)^2 == w(i) w(j) for all i, j, and
//!     w(i ^ j) s(i, j) s(i2, j2) + w(i ^ j2) s(i, j2) s(i2, j) == 0
//!         for all i < i2 and j < j2 with i ^ i2 == j ^ j2
//! ```
//!
//! Return at the first failure. Cost: `n^3` sign pairs (`n = 64`: 262144); no allocation (no
//! table is stored). Expected: the reals, complex, dual and split-complex numbers have all five;
//! the quaternions and split-quaternions are not commutative; the octonions and split-octonions
//! are not associative but alternative and composition; the sedenions are only flexible (every
//! Cayley-Dickson algebra is flexible).

use crate::cd::sign;
use crate::signature::Signature;

/// The associator coefficient; each sign is in {-1, 0, 1}, so the result is in [-2, 2].
fn associator(sig: &Signature, i: usize, j: usize, k: usize) -> i32 {
    i32::from(sign(sig, i, j)) * i32::from(sign(sig, i ^ j, k))
        - i32::from(sign(sig, j, k)) * i32::from(sign(sig, i, j ^ k))
}

/// Whether `x y = y x` for all elements of the algebra of `sig`.
///
/// Accepts every valid signature. Compares the exact basis product signs.
///
/// # Errors
///
/// Cannot fail: the signature is already validated.
///
/// # Example
///
/// ```
/// use ricemath_algebras::{Signature, properties::is_commutative};
/// assert!(is_commutative(&Signature::COMPLEX));
/// assert!(!is_commutative(&Signature::QUATERNION));
/// ```
#[must_use]
pub fn is_commutative(sig: &Signature) -> bool {
    for i in 0..sig.dim() {
        for j in 0..sig.dim() {
            if sign(sig, i, j) != sign(sig, j, i) {
                return false;
            }
        }
    }
    true
}

/// Whether `(x y) z = x (y z)` for all elements of the algebra of `sig`.
///
/// Accepts every valid signature. Checks that every basis associator is zero.
///
/// # Errors
///
/// Cannot fail: the integer coefficients are bounded by 2 in absolute value.
///
/// # Example
///
/// ```
/// use ricemath_algebras::{Signature, properties::is_associative};
/// assert!(is_associative(&Signature::QUATERNION));
/// assert!(!is_associative(&Signature::OCTONION));
/// ```
#[must_use]
pub fn is_associative(sig: &Signature) -> bool {
    for i in 0..sig.dim() {
        for j in 0..sig.dim() {
            for k in 0..sig.dim() {
                if associator(sig, i, j, k) != 0 {
                    return false;
                }
            }
        }
    }
    true
}

/// Whether `(x x) y = x (x y)` and `y (x x) = (y x) x` for all elements of `sig`.
///
/// Accepts every valid signature. Checks both linearized alternative identities on the basis.
///
/// # Errors
///
/// Cannot fail: the integer sums are bounded by 4 in absolute value.
///
/// # Example
///
/// ```
/// use ricemath_algebras::{Signature, properties::is_alternative};
/// assert!(is_alternative(&Signature::OCTONION));
/// assert!(!is_alternative(&Signature::SEDENION));
/// ```
#[must_use]
pub fn is_alternative(sig: &Signature) -> bool {
    for i in 0..sig.dim() {
        for j in 0..sig.dim() {
            for k in 0..sig.dim() {
                if associator(sig, i, j, k) + associator(sig, j, i, k) != 0
                    || associator(sig, k, i, j) + associator(sig, k, j, i) != 0
                {
                    return false;
                }
            }
        }
    }
    true
}

/// Whether `(x y) x = x (y x)` for all elements of the algebra of `sig`.
///
/// Accepts every valid signature. Checks the linearized flexible identity on the basis.
///
/// # Errors
///
/// Cannot fail: the integer sums are bounded by 4 in absolute value.
///
/// # Example
///
/// ```
/// use ricemath_algebras::{Signature, properties::is_flexible};
/// assert!(is_flexible(&Signature::SEDENION));
/// ```
#[must_use]
pub fn is_flexible(sig: &Signature) -> bool {
    for i in 0..sig.dim() {
        for j in 0..sig.dim() {
            for k in 0..sig.dim() {
                if associator(sig, i, j, k) + associator(sig, k, j, i) != 0 {
                    return false;
                }
            }
        }
    }
    true
}

/// Whether `N(x y) = N(x) N(y)` for all elements of the algebra of `sig`.
///
/// Accepts every valid signature, including degenerate norms. Checks the square and cross
/// coefficients of the norm identity exactly, without requiring a nondegenerate norm.
///
/// # Errors
///
/// Cannot fail: signs and weights are in {-1, 0, 1}, and sums are bounded by 2.
///
/// # Example
///
/// ```
/// use ricemath_algebras::{Signature, properties::is_composition};
/// assert!(is_composition(&Signature::SPLIT_OCTONION));
/// assert!(!is_composition(&Signature::SEDENION));
/// ```
#[must_use]
pub fn is_composition(sig: &Signature) -> bool {
    let n = sig.dim();
    for i in 0..n {
        for j in 0..n {
            let s = i32::from(sign(sig, i, j));
            if i32::from(sig.weight(i ^ j)) * s * s
                != i32::from(sig.weight(i)) * i32::from(sig.weight(j))
            {
                return false;
            }
        }
    }
    for i in 0..n {
        for i2 in (i + 1)..n {
            for j in 0..n {
                // The XOR constraint fixes j2; all indices remain below the power-of-two n.
                let j2 = i ^ i2 ^ j;
                if j < j2
                    && i32::from(sig.weight(i ^ j))
                        * i32::from(sign(sig, i, j))
                        * i32::from(sign(sig, i2, j2))
                        + i32::from(sig.weight(i ^ j2))
                            * i32::from(sign(sig, i, j2))
                            * i32::from(sign(sig, i2, j))
                        != 0
                {
                    return false;
                }
            }
        }
    }
    true
}

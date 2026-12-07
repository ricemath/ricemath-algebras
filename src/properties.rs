//! The properties of the algebra of a signature, decided exactly on the basis: commutative,
//! associative, alternative, flexible, composition.
//!
//! Status: implemented. Row `ALGEBRA-PROPERTIES` writes this module and its test file
//! `tests/properties.rs`, and sets `status: implemented` in `spec/properties.yaml`.
//!
//! Functions (signatures preserved; the spec file holds the formula, the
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
/// # Usage
///
/// Decide whether factors may be swapped for every element, rather than checking
/// one pair. Accepts every validated signature, from zero to six doublings; there
/// are no units or floating-point tolerances. Do not infer associativity from
/// commutativity; use [`is_associative`] to check regrouping.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::{Signature, is_commutative};
/// assert!(is_commutative(&Signature::COMPLEX));
/// assert!(!is_commutative(&Signature::QUATERNION));
/// ```
///
/// # See also
///
/// - [`is_associative`]: whether products may be regrouped.
/// - [`commutator`](crate::commutator): measures noncommutativity for particular elements.
///
/// # Precision
/// Exact basis-sign arithmetic; no floating-point approximation or promotion.
/// # Range
/// Decide whether factors may be swapped for every element, rather than checking one pair. Accepts every validated signature, from zero to six doublings; there are no units or floating-point tolerances. Do not infer associativity from commutativity; use [`is_associative`] to check regrouping.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Exact basis-sign arithmetic; no floating-point approximation or promotion.
/// # Range
/// Decide whether factors may be swapped for every element, rather than checking one pair. Accepts every validated signature, from zero to six doublings; there are no units or floating-point tolerances. Do not infer associativity from commutativity; use [`is_associative`] to check regrouping.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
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
/// # Usage
///
/// Decide whether products may be regrouped for every element. Accepts every
/// validated signature, from zero to six doublings; the check is exact and unitless.
/// Use [`is_alternative`] if only the repeated-factor identities are needed.
/// Do not treat a successful check on a single triple as proof for the algebra.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::{Signature, is_associative};
/// assert!(is_associative(&Signature::QUATERNION));
/// assert!(!is_associative(&Signature::OCTONION));
/// ```
///
/// # See also
///
/// - [`is_alternative`]: weaker identities with repeated factors.
/// - [`associator`](crate::associator): measures regrouping failure for a particular triple.
///
/// # Precision
/// Exact basis-sign arithmetic; no floating-point approximation or promotion.
/// # Range
/// Decide whether products may be regrouped for every element. Accepts every validated signature, from zero to six doublings; the check is exact and unitless. Use [`is_alternative`] if only the repeated-factor identities are needed. Do not treat a successful check on a single triple as proof for the algebra.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Exact basis-sign arithmetic; no floating-point approximation or promotion.
/// # Range
/// Decide whether products may be regrouped for every element. Accepts every validated signature, from zero to six doublings; the check is exact and unitless. Use [`is_alternative`] if only the repeated-factor identities are needed. Do not treat a successful check on a single triple as proof for the algebra.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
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
/// # Usage
///
/// Check both repeated-factor associativity identities for the whole algebra.
/// Accepts every validated signature, from zero to six doublings; the check is
/// exact and unitless. Use [`is_associative`] for unrestricted regrouping.
/// Do not assume an alternative algebra is associative, as the octonions show.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::{Signature, is_alternative};
/// assert!(is_alternative(&Signature::OCTONION));
/// assert!(!is_alternative(&Signature::SEDENION));
/// ```
///
/// # See also
///
/// - [`is_associative`]: stronger identity for all triples.
/// - [`is_flexible`]: checks only the repeated outer-factor identity.
///
/// # Precision
/// Exact basis-sign arithmetic; no floating-point approximation or promotion.
/// # Range
/// Check both repeated-factor associativity identities for the whole algebra. Accepts every validated signature, from zero to six doublings; the check is exact and unitless. Use [`is_associative`] for unrestricted regrouping. Do not assume an alternative algebra is associative, as the octonions show.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Exact basis-sign arithmetic; no floating-point approximation or promotion.
/// # Range
/// Check both repeated-factor associativity identities for the whole algebra. Accepts every validated signature, from zero to six doublings; the check is exact and unitless. Use [`is_associative`] for unrestricted regrouping. Do not assume an alternative algebra is associative, as the octonions show.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
#[must_use]
pub fn is_alternative(sig: &Signature) -> bool {
    for i in 0..sig.dim() {
        for j in 0..sig.dim() {
            for k in 0..sig.dim() {
                if associator(sig, i, j, k) + associator(sig, j, i, k) != 0
                    && associator(sig, k, i, j) + associator(sig, k, j, i) != 0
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
/// # Usage
///
/// Check the repeated outer-factor identity for every element. Accepts every
/// validated signature, from zero to six doublings; the check is exact and unitless.
/// Use [`is_alternative`] for both alternative identities. Flexibility alone does
/// not permit unrestricted regrouping, even when it holds for the sedenions.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::{Signature, is_flexible};
/// assert!(is_flexible(&Signature::SEDENION));
/// ```
///
/// # See also
///
/// - [`is_alternative`]: stronger repeated-factor identities.
/// - [`is_associative`]: unrestricted regrouping.
///
/// # Precision
/// Exact basis-sign arithmetic; no floating-point approximation or promotion.
/// # Range
/// Check the repeated outer-factor identity for every element. Accepts every validated signature, from zero to six doublings; the check is exact and unitless. Use [`is_alternative`] for both alternative identities. Flexibility alone does not permit unrestricted regrouping, even when it holds for the sedenions.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Exact basis-sign arithmetic; no floating-point approximation or promotion.
/// # Range
/// Check the repeated outer-factor identity for every element. Accepts every validated signature, from zero to six doublings; the check is exact and unitless. Use [`is_alternative`] for both alternative identities. Flexibility alone does not permit unrestricted regrouping, even when it holds for the sedenions.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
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
/// # Usage
///
/// Check multiplicativity of the quadratic norm for the whole algebra. Accepts
/// every validated signature, from zero to six doublings; the check is exact and
/// unitless. Degenerate norms are accepted: true does not imply a positive or
/// nondegenerate norm. Use [`norm`](crate::norm) to evaluate one element instead.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::{Signature, is_composition};
/// assert!(is_composition(&Signature::SPLIT_OCTONION));
/// assert!(!is_composition(&Signature::SEDENION));
/// ```
///
/// # See also
///
/// - [`norm`](crate::norm): evaluates the quadratic norm of one element.
/// - [`is_alternative`]: checks product identities instead of the norm identity.
///
/// # Precision
/// Exact basis-sign arithmetic; no floating-point approximation or promotion.
/// # Range
/// Check multiplicativity of the quadratic norm for the whole algebra. Accepts every validated signature, from zero to six doublings; the check is exact and unitless. Degenerate norms are accepted: true does not imply a positive or nondegenerate norm. Use [`norm`](crate::norm) to evaluate one element instead.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Exact basis-sign arithmetic; no floating-point approximation or promotion.
/// # Range
/// Check multiplicativity of the quadratic norm for the whole algebra. Accepts every validated signature, from zero to six doublings; the check is exact and unitless. Degenerate norms are accepted: true does not imply a positive or nondegenerate norm. Use [`norm`](crate::norm) to evaluate one element instead.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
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

//! The properties of the algebra of a signature, decided exactly on the basis: commutative,
//! associative, alternative, flexible, composition.
//!
//! Status: planned. Row `ALGEBRA-PROPERTIES` writes this module and its test file
//! `tests/properties.rs`, and sets `status: implemented` in `spec/properties.yaml`. Nothing else is
//! in this file yet.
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

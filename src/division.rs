//! The inverse, the two quotients, the commutator and the associator.
//!
//! Status: planned. Row `INVERSE-DIVISION-COMMUTATOR-ASSOCIATOR` writes this module and its test
//! file `tests/division.rs`, and sets `status: implemented` in `spec/division.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! citations and the routes):
//!
//! ```text
//! pub fn inverse<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn div_right<T: Float>(sig: &Signature, a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn div_left<T: Float>(sig: &Signature, a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error>
//! pub fn commutator<S: Scalar>(sig: &Signature, a: &[S], b: &[S], out: &mut [S]) -> Result<(), Error>
//! pub fn associator<S: Scalar>(sig: &Signature, a: &[S], b: &[S], c: &[S], out: &mut [S]) -> Result<(), Error>
//! ```
//!
//! Definitions: `inverse(a) = a* / N(a)` (two-sided in every Cayley-Dickson algebra);
//! `div_right(a, b) = a b^-1`; `div_left(a, b) = b^-1 a`; `commutator(a, b) = a b - b a`;
//! `associator(a, b, c) = (a b) c - a (b c)`.
//!
//! Input rules (in argument order): each element has `sig.dim()` coefficients and float
//! coefficients are finite (`crate::error::check_element`, names `a`, `b`, `c`); `out` holds at
//! least `sig.dim()` values (`crate::error::check_out`).
//!
//! Method (the fixtures and the tolerances follow it: keep it):
//!
//! ```text
//! inverse: m = max_i |a_i|; m == 0 -> NoValue ("the element is 0")
//!          e = m.exponent(); y_i = a_i.scale2(-e)          (exact: the norm cannot overflow)
//!          n = sum_i w_i y_i^2 (crate::cd::norm on y); n == 0 -> NoValue ("the norm is 0")
//!          out_0 = (y_0 / n).scale2(-e); out_i = (-y_i / n).scale2(-e) for i >= 1
//!          a result that is not finite -> NoValue
//! div_right: inverse of b into a stack array [T; MAX_DIM], then crate::cd::mul(a, inv)
//! div_left:  inverse of b, then crate::cd::mul(inv, a)
//! commutator: crate::cd::mul twice into stack arrays, then the checked differences
//! associator: (a b) c and a (b c) by crate::cd::mul into stack arrays, then the differences
//! ```
//!
//! The naive inverse `a* / N(a)` without the scaling fails the fixture rows `*_big` (the norm
//! overflows) and `*_small` (it underflows to 0). Exact `i64` rows exist for the commutator and
//! the associator; every intermediate overflow is `NoValue`.

//! Cayley-Dickson algebras in Rust: the complex numbers, quaternions, octonions, sedenions and
//! their split and degenerate forms (split-complex, dual, split-quaternion, split-octonion
//! numbers) from one rule, with exact `i64` arithmetic and `f32`/`f64` arithmetic.
//!
//! An algebra is a [`Signature`]: one gamma in {-1, 0, 1} per doubling (at most
//! [`MAX_LEVELS`] = 6 doublings, dimension at most [`MAX_DIM`] = 64). An element is a slice of
//! `sig.dim()` coefficients; results go into a caller slice. The coefficient types are `i64`
//! (exact; an overflow is an error, never a wrapped value) and `f32`/`f64` (a result that is not
//! finite is an error).
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it. Today
//! the module [`cd`] (the basis product, the product, the conjugate and the norm) is written.
//! Each other module holds the description of the functions that a row writes; functions are
//! called by their module path, for example `ricemath_algebras::cd::mul`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. The
//! elementary functions go through `libm`, so a function gives the same bits on every platform.
//!
//! ```
//! use ricemath_algebras::{Signature, cd};
//! // Two octonion units that do not associate: (e1 e2) e4 = -e1 (e2 e4).
//! let o = Signature::OCTONION;
//! let (s12, k12) = cd::basis_product(&o, 1, 2).unwrap();
//! let (s, _) = cd::basis_product(&o, k12, 4).unwrap();
//! let (s24, k24) = cd::basis_product(&o, 2, 4).unwrap();
//! let (t, _) = cd::basis_product(&o, 1, k24).unwrap();
//! assert_eq!(s12 * s, -(s24 * t));
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
mod scalar;
mod signature;

pub mod cd;
pub mod division;
pub mod dual;
pub mod exp_log;
pub mod matrix;
pub mod properties;
pub mod split_complex;
pub mod split_quaternion;

pub use error::Error;
pub use scalar::{Float, Scalar};
pub use signature::{MAX_DIM, MAX_LEVELS, Signature};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use cd::{basis_product, conj, mul, norm};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.contains('.'));
    }
}

//! Cayley-Dickson algebras in Rust: the complex numbers, quaternions, octonions, sedenions and
//! their split and degenerate forms (split-complex, dual, split-quaternion, split-octonion
//! numbers) from one rule, with exact `i64` arithmetic and `f32`/`f64` arithmetic.
//!
//! An algebra is a [`Signature`]: one gamma in {-1, 0, 1} per doubling (at most
//! [`MAX_LEVELS`] = 6 doublings, dimension at most [`MAX_DIM`] = 64). An element is a slice of
//! `sig.dim()` coefficients; results go into a caller slice. The coefficient types are `i64`
//! (exact; an overflow is an error, never a wrapped value) and `f32`/`f64` (a result that is not
//! finite is an error). [`Fraction`] and [`Surd`] supply checked exact fractions and quadratic
//! coefficients; [`division::inverse_exact`], [`division::div_right_exact`] and [`division::div_left_exact`] preserve exactness.
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The crate provides products, algebra properties, division, elementary functions, split
//! coordinates and multiplication matrices. All 58 functions are available through their modules;
//! 36 of them are also re-exported at the crate root.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. It depends on
//! `libm` for elementary functions and `ricemath-core` for shared exact fractions. Fixture
//! bounds describe tested accuracy.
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
//!
//! Each function module is also available through the root exports:
//! ```
//! use ricemath_algebras as a;
//! let s = a::Signature::COMPLEX;
//! assert!(a::is_commutative(&s));
//! let mut out = [0.0_f64; 2];
//! a::inverse(&s, &[1.0, 0.0], &mut out)?;
//! a::exp(&s, &[0.0, 0.0], &mut out)?;
//! let _ = a::split_polar(&[2.0_f64, 1.0])?;
//! let _ = a::split_quaternion_kind(&[1_i64, 0, 0, 0])?;
//! let _ = a::dual_sin(&[0.0_f64, 1.0])?;
//! let mut matrix = [0_i64; 4];
//! a::left_mul_matrix(&s, &[1, 0], &mut matrix)?;
//! # Ok::<(), a::Error>(())
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
#[cfg(feature = "exact")]
extern crate alloc;
#[cfg(feature = "exact")]
mod big;
pub mod exact_scalar;
pub mod expression;
mod number;
mod numeric_slope;
mod scalar;
mod signature;

pub mod cd;
pub mod division;
pub mod dual;
pub mod exact;
pub mod exp_log;
pub mod fast;
pub mod integral;
pub mod interval;
pub mod large;
pub mod matrix;
pub mod octonion_symmetry;
pub mod octonion_table;
pub mod properties;
/// Active quaternion rotations and small-angle covariance propagation.
pub mod rotation;
pub mod split_complex;
pub mod split_quaternion;
pub mod uncertain;
pub mod uncertainty;
pub mod zero_divisors;

#[cfg(feature = "exact")]
pub use big::{Algebraic, BigRatio, NumberField};
pub use error::Error;
pub use exact::{Exact, Fraction, Surd};
pub use exact_scalar::ExactScalar;
pub use number::ExactNumber;
pub use scalar::{Float, Scalar};
pub use signature::{MAX_DIM, MAX_LEVELS, Signature};

/// The former name of [`Fraction`].
#[deprecated(
    since = "0.2.0",
    note = "use `Fraction`, the shared type of the number crate"
)]
pub type Ratio = Fraction;

// Root-level exports of the release functions.
pub use cd::{basis_product, conj, conj_ratio, mul, mul_ratio, norm, norm_ratio};
pub use division::{
    associator, associator_ratio, commutator, commutator_ratio, div_left, div_left_ratio,
    div_right, div_right_ratio, inverse, inverse_ratio,
};
pub use dual::{
    dual_atan, dual_cos, dual_cosh, dual_powf, dual_powf_ratio, dual_sin, dual_sinh, dual_sqrt, dual_tan, dual_tanh,
};
pub use exp_log::{exp, exp_ratio, ln, ln_ratio, powf, powf_ratio};
pub use matrix::{cross7, left_mul_matrix, right_mul_matrix};
pub use properties::{is_alternative, is_associative, is_commutative, is_composition, is_flexible};
pub use split_complex::{from_null_basis, split_from_polar, split_polar, to_null_basis};
pub use split_quaternion::{
    split_quaternion_from_matrix, split_quaternion_kind, split_quaternion_to_matrix,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION, "0.1.2");
        let manifest = include_str!("../Cargo.toml");
        assert!(manifest.contains("version = \"0.1.2\""));
        assert!(!manifest.lines().any(|line| line == "publish = false"));
        assert!(
            include_str!("../Cargo.lock")
                .contains("name = \"ricemath-algebras\"\nversion = \"0.1.2\"")
        );
        assert!(
            include_str!("../CITATION.cff")
                .lines()
                .any(|s| s == "version: 0.1.2")
        );

        let readme = include_str!("../README.md");
        let index = readme
            .split_once("| Function |")
            .and_then(|(_, tail)| tail.split_once("\n### `"))
            .map(|(table, _)| table)
            .expect("README function index");
        let report = include_str!("../docs/validation-report.json");
        let entries = report.lines().filter(|s| s.starts_with("  \""));
        assert_eq!(
            index.lines().filter(|s| s.starts_with("| `")).count(),
            entries.clone().count()
        );
        for entry in entries {
            let name = entry.split('\u{22}').nth(1).expect("report function name");
            assert_eq!(
                index
                    .lines()
                    .filter(|row| row.split('`').nth(1) == Some(name))
                    .count(),
                1,
                "report function missing or repeated in README index: {name}"
            );
            assert_eq!(
                readme
                    .lines()
                    .filter(|line| {
                        line.strip_prefix("### `")
                            .and_then(|tail| tail.strip_suffix('`'))
                            == Some(name)
                    })
                    .count(),
                1,
                "report function missing or repeated in README sections: {name}"
            );
            assert!(index.lines().any(|line| {
                line.split_once("[details](#")
                    .and_then(|(_, tail)| tail.split_once(')'))
                    .map(|(anchor, _)| anchor)
                    == Some(name)
            }));
        }
        assert!(readme.contains(
            "https://github.com/ricemath/ricemath-algebras/blob/main/docs/validation-report.json"
        ));

        let checklist = include_str!("../docs/release-checklist-0.1.md");
        for command in [
            "cat LICENSE-MIT LICENSE-APACHE NOTICE PROVENANCE.md",
            "cargo package --list --allow-dirty --offline",
            "publish = false",
            "cargo publish --dry-run",
            "git tag -a v0.1.0",
            "git push origin v0.1.0",
            "tools/gate.sh",
            "Result: exit 0.",
            "missing: none",
        ] {
            assert!(checklist.contains(command), "owner command missing");
        }
    }
}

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
//! The crate provides products, algebra properties, division, elementary functions, split
//! coordinates and multiplication matrices. All 55 functions are available through their modules;
//! 36 of them are also re-exported at the crate root.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. The
//! elementary functions go through `libm` in the caller type; fixture bounds describe tested accuracy.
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

// Root-level exports of the release functions.
pub use cd::{basis_product, conj, mul, norm};
pub use division::{associator, commutator, div_left, div_right, inverse};
pub use dual::{
    dual_atan, dual_cos, dual_cosh, dual_powf, dual_sin, dual_sinh, dual_sqrt, dual_tan, dual_tanh,
};
pub use exp_log::{exp, ln, powf};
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
        assert_eq!(super::VERSION, "0.1.1");
        let manifest = include_str!("../Cargo.toml");
        assert!(manifest.contains("version = \"0.1.1\""));
        assert!(manifest.contains("publish = false"));
        assert!(
            include_str!("../Cargo.lock")
                .contains("name = \"ricemath-algebras\"\nversion = \"0.1.1\"")
        );
        assert!(
            include_str!("../CITATION.cff")
                .lines()
                .any(|s| s == "version: 0.1.1")
        );

        let readme = include_str!("../README.md");
        assert_eq!(readme.lines().filter(|s| s.starts_with("| `")).count(), 55);
        let report = include_str!("../docs/validation-report.json");
        for entry in report.lines().filter(|s| s.starts_with("  \"")) {
            let name = entry.split('"').nth(1);
            let row = readme
                .lines()
                .find(|s| s.starts_with("| `") && s.split('`').nth(1) == name);
            assert!(row.is_some(), "report function missing from README");
            assert_eq!(row.map(|s| s.split('|').count()), Some(8));
            for (cell, kind) in row.into_iter().flat_map(|s| s.split('|')).skip(4).zip([
                "\"exact\": {",
                "\"f64\": {",
                "\"f32\": {",
            ]) {
                if let Some((_, tail)) = entry.split_once(kind) {
                    let section = tail.split('}').next().unwrap_or("");
                    let field = |key| {
                        section
                            .split_once(key)
                            .and_then(|(_, value)| value.split([',', '}']).next().map(str::trim))
                    };
                    if kind == "\"exact\": {" {
                        assert_eq!(Some(cell.trim()), field("\"equal_o\": "));
                    } else {
                        let mut values = cell.trim().split(" / ");
                        assert_eq!(values.next(), field("\"worst_o\": "));
                        assert_eq!(values.next(), field("\"max_k\": "));
                        assert_eq!(values.next(), None);
                    }
                } else {
                    assert_eq!(cell.trim(), "—");
                }
            }
        }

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

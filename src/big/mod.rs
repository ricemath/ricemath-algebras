//! Fractions of any size behind the feature `exact`.
//!
//! Status: implemented. Row `ALGEBRAS-HYPER-BIG-FRACTIONS`; tests in `tests/big.rs` and in the
//! unit tests of this folder, specification in `spec/big.yaml`. The big integer is private
//! (`uint.rs`, `int.rs`); [`BigRatio`] (`ratio.rs`) is the public type.

mod int;
mod ratio;
#[cfg(test)]
mod tests;
mod uint;

pub use ratio::BigRatio;

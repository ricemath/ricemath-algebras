//! Fractions of any size behind the feature `exact`.
//!
//! The tests are in `tests/big.rs` and in the unit tests of this folder, and the specification
//! is in `spec/big.yaml`. The big integer is private
//! (`uint.rs`, `int.rs`); [`BigRatio`] (`ratio.rs`) is the public type.

mod algebraic;
mod int;
mod ratio;
#[cfg(test)]
mod tests;
mod uint;

pub use algebraic::{Algebraic, NumberField};
pub use ratio::BigRatio;

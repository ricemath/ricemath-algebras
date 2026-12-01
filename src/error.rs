//! The error type of every function, and the shared input checks.
//!
//! Design point C4 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error.

use core::fmt;

use crate::scalar::Scalar;
use crate::signature::Signature;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: a gamma that is not -1, 0 or 1, too many levels, a slice whose
    /// length is not the dimension of the signature, an output slice that is too short, a basis
    /// index out of range, a float input that is NaN or infinite, or a signature that a
    /// function does not accept.
    InvalidInput {
        /// The name of the argument, as in the signature of the function.
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the result does not exist (for example the inverse of an
    /// element of norm 0), or the result or an intermediate value does not fit the scalar type
    /// (an `i64` overflow, or a float result that is not finite).
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error [`Error::InvalidInput`] of the argument `name`.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The error [`Error::NoValue`].
pub(crate) fn no_value(reason: &'static str) -> Error {
    Error::NoValue { reason }
}

/// The error [`Error::NoValue`] of a value that does not fit the scalar type.
pub(crate) fn overflow() -> Error {
    no_value("the result or an intermediate value does not fit the scalar type")
}

/// Turns the `None` of a checked operation into [`overflow`].
pub(crate) fn fit<S>(v: Option<S>) -> Result<S, Error> {
    v.ok_or_else(overflow)
}

/// Checks an input element `x` (argument `name`): its length is `sig.dim()` and every
/// coefficient is valid (finite for floats).
pub(crate) fn check_element<S: Scalar>(
    sig: &Signature,
    name: &'static str,
    x: &[S],
) -> Result<(), Error> {
    if x.len() != sig.dim() {
        return Err(invalid(
            name,
            "the length must be the dimension of the signature",
        ));
    }
    if x.iter().all(|v| v.is_valid()) {
        Ok(())
    } else {
        Err(invalid(name, "a coefficient is NaN or infinite"))
    }
}

/// Checks that an output slice `out` holds at least `n` values.
pub(crate) fn check_out<S>(out: &[S], n: usize) -> Result<(), Error> {
    if out.len() >= n {
        Ok(())
    } else {
        Err(invalid(
            "out",
            "must hold at least the dimension of the signature",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_element, check_out, fit, invalid, no_value, overflow};
    use crate::signature::Signature;

    #[test]
    fn checks() {
        let q = Signature::QUATERNION;
        assert_eq!(check_element(&q, "a", &[1_i64, 2, 3, 4]), Ok(()));
        assert!(matches!(
            check_element(&q, "a", &[1_i64, 2, 3]),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            check_element(&q, "b", &[1.0, f64::NAN, 0.0, 0.0]),
            Err(Error::InvalidInput { name: "b", .. })
        ));
        assert_eq!(check_out(&[0.0_f64; 3], 3), Ok(()));
        assert!(matches!(
            check_out(&[0_i64; 2], 3),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        assert_eq!(
            invalid("x", "y"),
            Error::InvalidInput {
                name: "x",
                reason: "y"
            }
        );
        assert_eq!(no_value("r"), Error::NoValue { reason: "r" });
        assert!(matches!(overflow(), Error::NoValue { .. }));
        assert_eq!(fit(Some(3_i64)), Ok(3));
        assert!(fit::<i64>(None).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = Error::InvalidInput {
            name: "a",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input a: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}

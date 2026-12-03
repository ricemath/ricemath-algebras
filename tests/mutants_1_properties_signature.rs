//! Observable regressions for signature constants and scalar trait implementations.
#[cfg(test)]
mod common;

use ricemath_algebras::{Float, Signature, dual::dual_asinh};

#[test]
fn sedenion_constant_has_four_negative_gammas() {
    // Given the named sedenions, when inspected, then each doubling is elliptic.
    assert_eq!(Signature::SEDENION.gammas(), &[-1, -1, -1, -1]);
    assert_eq!(Signature::SEDENION.levels(), 4);
    assert_eq!(Signature::SEDENION.dim(), 16);
}

#[test]
fn float_hypot_has_exact_pythagorean_result() {
    // Given a 3-4-5 triangle, when using the trait, then its hypotenuse is exactly 5.
    for (a, b) in [(3.0_f32, 4.0_f32), (-3.0, 4.0), (4.0, -3.0)] {
        assert_eq!(<f32 as Float>::hypot(a, b).to_bits(), 5.0_f32.to_bits());
    }
}

#[test]
fn float_exp_m1_preserves_nonzero_tiny_inputs() {
    // Given tiny signed inputs, when expm1 is rounded, then the result rounds to x.
    // The next Taylor term x²/2 is below half an ulp for these exact powers of two.
    for x in [f32::EPSILON / 4.0, -f32::EPSILON / 4.0] {
        assert_eq!(<f32 as Float>::exp_m1(x).to_bits(), x.to_bits());
    }
    for x in [f64::EPSILON / 4.0, -f64::EPSILON / 4.0] {
        assert_eq!(<f64 as Float>::exp_m1(x).to_bits(), x.to_bits());
    }
}

#[test]
fn dual_asinh_accepts_maximum_finite_inputs_with_zero_seed() {
    // Given a finite extreme, when taking asinh, then value and zero tangent exist.
    // Asinh grows logarithmically; doubling the input as an intermediate can overflow.
    for a in [f32::MAX, -f32::MAX] {
        let [value, tangent] = dual_asinh(&[a, 0.0]).unwrap();
        assert!(value.is_finite());
        assert_eq!(value.is_sign_negative(), a.is_sign_negative());
        assert_eq!(tangent.to_bits(), 0.0_f32.to_bits());
    }
    for a in [f64::MAX, -f64::MAX] {
        let [value, tangent] = dual_asinh(&[a, 0.0]).unwrap();
        assert!(value.is_finite());
        assert_eq!(value.is_sign_negative(), a.is_sign_negative());
        assert_eq!(tangent.to_bits(), 0.0_f64.to_bits());
    }
}

//! Regressions for the dual inverse hyperbolic sine at its switch point and at zero.
use ricemath_algebras::dual::dual_asinh;

#[test]
fn asinh_at_the_switch_point_uses_the_log_form() {
    // Given a = 2^26 = 1/sqrt(EPSILON) exactly, when dual_asinh runs, then the value is
    // log1p(a + a * a / (1 + hypot(1, a))) in the last bit (the small-argument form: the limit itself
    // is not yet "large") and the slope is b / hypot(1, a).
    let a = 67_108_864.0_f64;
    let out = dual_asinh(&[a, 1.0]).unwrap();
    let expected = libm::log1p(a + a * (a / (1.0 + libm::hypot(1.0, a))));
    assert_eq!(out[0].to_bits(), expected.to_bits());
    assert!((out[1] * libm::hypot(1.0, a) - 1.0).abs() < 1e-15);
}

#[test]
fn asinh_of_negative_zero_keeps_the_sign() {
    // Given a = -0.0, when dual_asinh runs, then the value is -0.0 in the sign bit (asinh is odd).
    let out = dual_asinh(&[-0.0_f64, 1.0]).unwrap();
    assert_eq!(out[0].to_bits(), (-0.0_f64).to_bits());
    assert_eq!(out[1].to_bits(), 1.0_f64.to_bits());
    let out = dual_asinh(&[0.0_f64, 1.0]).unwrap();
    assert_eq!(out[0].to_bits(), 0.0_f64.to_bits());
}

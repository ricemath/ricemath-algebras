//! Boundary regression for the dual inverse hyperbolic sine switch point.
use ricemath_algebras::dual::dual_asinh;

#[test]
fn asinh_at_the_switch_point_uses_the_log_form() {
    // Given a = 2^26 = 1/sqrt(EPSILON) exactly, when dual_asinh runs, then the value is
    // ln(a) + ln(2) in the last bit (the large-argument form) and the slope is b / hypot(1, a).
    let a = 67_108_864.0_f64;
    let out = dual_asinh(&[a, 1.0]).unwrap();
    let expected = libm::log(a) + libm::log(2.0);
    assert_eq!(out[0].to_bits(), expected.to_bits());
    assert!((out[1] * libm::hypot(1.0, a) - 1.0).abs() < 1e-15);
}

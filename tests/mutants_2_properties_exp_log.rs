//! Observable regressions for the exp/log zero-vector branch.
use ricemath_algebras::{Signature, exp_log::exp};

#[test]
fn exp_of_pure_real_element_is_exact_in_every_plane() {
    // Given an element with a zero vector part, when exponentiated, then the
    // result is exp(r) in the real slot and exactly zero elsewhere, with no panic.
    for sig in [
        Signature::COMPLEX,
        Signature::SPLIT_COMPLEX,
        Signature::DUAL,
        Signature::QUATERNION,
    ] {
        let n = sig.dim();
        let mut a = vec![0.0_f64; n];
        let mut out = vec![9.0_f64; n];
        exp(&sig, &a, &mut out).unwrap();
        assert_eq!(out[0].to_bits(), 1.0_f64.to_bits());
        assert!(out[1..].iter().all(|v| v.to_bits() == 0.0_f64.to_bits()));
        a[0] = 1.0;
        exp(&sig, &a, &mut out).unwrap();
        assert!((out[0] - core::f64::consts::E).abs() < 1e-15);
        assert!(out[1..].iter().all(|v| v.to_bits() == 0.0_f64.to_bits()));
    }
}

#[test]
fn exp_of_pure_real_f32_element_is_exact() {
    // Given an f32 element with zero vector part, when exponentiated, then the vector part is +0.
    let mut out = [9.0_f32; 2];
    exp(&Signature::COMPLEX, &[0.0_f32, 0.0], &mut out).unwrap();
    assert_eq!(out.map(f32::to_bits), [1.0_f32, 0.0].map(f32::to_bits));
}

//! Mutant regressions for `exp`: an element with a zero vector part, where the largest vector
//! coefficient is exactly 0 (the boundary of the `m > 0` test in `vector_factors`).
use ricemath_algebras::{Signature, exp};

/// `exp` of `[r, 0, ..., 0]` for each given signature, as bit patterns.
fn exp_bits(sig: &Signature, r: f64) -> Vec<u64> {
    let mut a = vec![0.0_f64; sig.dim()];
    a[0] = r;
    let mut out = vec![f64::NAN; sig.dim()];
    exp(sig, &a, &mut out).unwrap();
    out.iter().map(|v| v.to_bits()).collect()
}

#[test]
fn exp_of_zero_is_exactly_one_in_every_named_algebra() {
    // Given the element 0 of an algebra with a vector part, when exp runs, then the result is
    // exactly 1: exp(0) = 1 and the vector part stays +0 (exact mathematics, no tolerance).
    for sig in [
        Signature::COMPLEX,
        Signature::DUAL,
        Signature::SPLIT_COMPLEX,
        Signature::QUATERNION,
        Signature::OCTONION,
        Signature::SEDENION,
    ] {
        let mut want = vec![0.0_f64.to_bits(); sig.dim()];
        want[0] = 1.0_f64.to_bits();
        assert_eq!(
            exp_bits(&sig, 0.0),
            want,
            "signature of dimension {}",
            sig.dim()
        );
    }
}

#[test]
fn exp_of_a_pure_real_element_keeps_a_zero_vector_part() {
    // Given [r, 0, 0, 0] with r = ln 2 rounded, when exp runs in the quaternions, then the real
    // part equals the scalar exp of the same r and every vector coefficient is exactly +0.
    let r = core::f64::consts::LN_2;
    let got = exp_bits(&Signature::QUATERNION, r);
    let mut scalar = [0.0_f64; 1];
    exp(&Signature::new(&[]).unwrap(), &[r], &mut scalar).unwrap();
    assert_eq!(got[0], scalar[0].to_bits());
    assert_eq!(&got[1..], &[0.0_f64.to_bits(); 3]);
}

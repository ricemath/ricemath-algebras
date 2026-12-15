//! Evidence for the equivalent mutants listed in `docs/mutants/7-properties-exp-log.md`, checked
//! through the public API only.
use ricemath_algebras::dual::dual_asinh;
use ricemath_algebras::matrix::two_term_zero_divisors;
use ricemath_algebras::{
    Signature, basis_product, exp, inverse, is_composition, is_flexible, ln, mul,
};

#[test]
fn equal_magnitude_components_give_the_same_result_for_a_tie() {
    // Given an element whose components tie for the largest magnitude, when inverse, exp and ln run,
    // then the results are exact or inverse to each other, so a tie in the max scan changes nothing.
    let sig = Signature::QUATERNION;
    let a = [2.0_f64, -2.0, 2.0, -2.0];
    let mut inv = [0.0; 4];
    inverse(&sig, &a, &mut inv).unwrap();
    assert_eq!(inv, [0.125, 0.125, -0.125, 0.125]);
    let v = [0.0_f64, 1.0, -1.0, 1.0];
    let mut e = [0.0; 4];
    exp(&sig, &v, &mut e).unwrap();
    let mut back = [0.0; 4];
    ln(&sig, &e, &mut back).unwrap();
    for (x, y) in v.iter().zip(back) {
        assert!((x - y).abs() < 1e-12);
    }
}

#[test]
fn asinh_of_a_zero_real_part_keeps_the_zero() {
    // Given the dual number [0, b], when dual_asinh runs, then the real part is +0 and the dual part is b.
    let r = dual_asinh(&[0.0_f64, 3.0]).unwrap();
    assert_eq!(r[0].to_bits(), 0.0_f64.to_bits());
    assert_eq!(r[1], 3.0);
}

#[test]
fn zero_divisor_terms_are_signed_unit_cancellations() {
    // Given split-complex and sedenion signatures, when two_term_zero_divisors runs, then each entry
    // multiplies to the zero element, so the cancellation test accepts only true cancellations.
    for sig in [
        Signature::SPLIT_COMPLEX,
        Signature::SPLIT_QUATERNION,
        Signature::SEDENION,
    ] {
        let mut out = vec![[0_i8; 6]; 4096];
        let count = two_term_zero_divisors(&sig, &mut out);
        assert!(count > 0 || sig == Signature::SPLIT_COMPLEX);
        for e in out.iter().take(count.min(out.len())) {
            let n = sig.dim();
            let [i, j, s, k, l, t] = e.map(|v| usize::from(v.unsigned_abs()));
            let sign = |v: i8| if v < 0 { -1.0_f64 } else { 1.0 };
            let mut a = vec![0.0_f64; n];
            let mut b = vec![0.0_f64; n];
            a[i] = 1.0;
            a[j] = sign(e[2]);
            b[k] = 1.0;
            b[l] = sign(e[5]);
            let _ = (s, t);
            let mut p = vec![0.0_f64; n];
            mul(&sig, &a, &b, &mut p).unwrap();
            assert!(p.iter().all(|v| *v == 0.0));
        }
    }
}

#[test]
fn composition_and_flexibility_hold_for_the_standard_chain() {
    // Given the standard signatures, when is_composition runs, then it is true up to the octonions and
    // false for the sedenions; is_flexible is true for all of them.
    for levels in 0..=3 {
        assert!(is_composition(&Signature::standard(levels).unwrap()));
    }
    assert!(!is_composition(&Signature::SEDENION));
    for levels in 0..=4 {
        assert!(is_flexible(&Signature::standard(levels).unwrap()));
    }
    assert!(basis_product(&Signature::OCTONION, 1, 2).is_ok());
}

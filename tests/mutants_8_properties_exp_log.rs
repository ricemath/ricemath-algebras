//! Evidence for the equivalent mutants listed in `docs/mutants/8-properties-exp-log.md`, checked
//! through the public API only.
use ricemath_algebras::dual::dual_asinh;
use ricemath_algebras::matrix::two_term_zero_divisors;
use ricemath_algebras::{
    Signature, exp, inverse, is_alternative, is_composition, is_flexible, ln, mul,
};

#[test]
fn ties_for_the_largest_component_give_exact_bits() {
    // Given elements whose components tie for the largest magnitude, when inverse, exp and ln run,
    // then the bits are the exact ones, so a tie in the maximum scan changes nothing.
    let a = [1.0_f64, -1.0, 1.0, -1.0];
    let mut inv = [0.0; 4];
    inverse(&Signature::QUATERNION, &a, &mut inv).unwrap();
    assert_eq!(inv, [0.25, 0.25, -0.25, 0.25]);
    let unit = [0.0_f64, 1.0, 0.0, 0.0];
    let mut e = [0.0; 4];
    exp(&Signature::QUATERNION, &unit, &mut e).unwrap();
    let mut back = [0.0; 4];
    ln(&Signature::QUATERNION, &e, &mut back).unwrap();
    for (x, y) in unit.iter().zip(back) {
        assert!((x - y).abs() < 1e-14);
    }
    let v = [0.0_f64, 1.0, 1.0, 1.0];
    exp(&Signature::QUATERNION, &v, &mut e).unwrap();
    ln(&Signature::QUATERNION, &e, &mut back).unwrap();
    for (x, y) in v.iter().zip(back) {
        assert!((x - y).abs() < 1e-12);
    }
}

#[test]
fn asinh_is_odd_and_keeps_a_zero_real_part() {
    // Given dual numbers [a, b], when dual_asinh runs, then a = 0 gives real +0 and dual b,
    // and the real part is odd in a, so the sign branch never sees a zero.
    let z = dual_asinh(&[0.0_f64, 3.0]).unwrap();
    assert_eq!(z[0].to_bits(), 0.0_f64.to_bits());
    assert_eq!(z[1], 3.0);
    let p = dual_asinh(&[0.75_f64, 1.0]).unwrap();
    let n = dual_asinh(&[-0.75_f64, 1.0]).unwrap();
    assert_eq!(p[0].to_bits(), (-n[0]).to_bits());
    assert_eq!(p[1].to_bits(), n[1].to_bits());
}

#[test]
fn zero_divisor_entries_multiply_to_zero() {
    // Given split and Cayley-Dickson signatures, when two_term_zero_divisors runs, then every entry
    // is a pair of two-term elements whose product is the zero element.
    for sig in [Signature::SPLIT_QUATERNION, Signature::SEDENION] {
        let mut out = vec![[0_i8; 6]; 4096];
        let count = two_term_zero_divisors(&sig, &mut out);
        assert!(count > 0);
        let n = sig.dim();
        for e in out.iter().take(count.min(out.len())) {
            let [i, j, k, l] = [e[0], e[1], e[3], e[4]].map(|v| usize::from(v.unsigned_abs()));
            let sg = |v: i8| if v < 0 { -1.0_f64 } else { 1.0 };
            let (mut a, mut b, mut p) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
            a[i] = 1.0;
            a[j] = sg(e[2]);
            b[k] = 1.0;
            b[l] = sg(e[5]);
            mul(&sig, &a, &b, &mut p).unwrap();
            assert!(
                p.iter().all(
                    |v| v.to_bits() == 0.0_f64.to_bits() || v.to_bits() == (-0.0_f64).to_bits()
                )
            );
        }
    }
}

#[test]
fn identity_checks_follow_the_known_chain() {
    // Given the standard signatures, when the property checks run, then flexibility holds for all of
    // them, alternativity holds up to the octonions, and composition holds up to the octonions.
    for levels in 0..=5 {
        let sig = Signature::standard(levels).unwrap();
        assert!(is_flexible(&sig));
        assert_eq!(is_alternative(&sig), levels <= 3);
        assert_eq!(is_composition(&sig), levels <= 3);
    }
    assert!(is_alternative(&Signature::SPLIT_OCTONION));
    assert!(is_composition(&Signature::SPLIT_OCTONION));
}

//! The split-octonion product with 28 multiplications equals `cd::mul` (exact types), and its
//! count of multiplications is the count of the note.
use ricemath_algebras::{Fraction, Signature, cd, fast};

fn lcg(s: &mut u64) -> i64 {
    *s = s
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    i64::try_from((*s >> 33) % 41).unwrap() - 20
}

#[test]
fn given_64_unit_pairs_when_multiplied_then_equal_to_cd_mul_over_i64_and_ratio() {
    for i in 0..8 {
        for j in 0..8 {
            let (mut a, mut b) = ([0_i64; 8], [0_i64; 8]);
            a[i] = 1;
            b[j] = 1;
            let (mut x, mut y) = ([0_i64; 8], [0_i64; 8]);
            fast::split_octonion_mul_28(&a, &b, &mut x).unwrap();
            cd::mul(&Signature::SPLIT_OCTONION, &a, &b, &mut y).unwrap();
            assert_eq!(x, y, "units {i} {j}");
            let ra = a.map(|v| Fraction::new(i128::from(v), 1).unwrap());
            let rb = b.map(|v| Fraction::new(i128::from(v), 1).unwrap());
            let (mut rx, mut ry) = ([Fraction::default(); 8], [Fraction::default(); 8]);
            fast::split_octonion_mul_28(&ra, &rb, &mut rx).unwrap();
            cd::mul(&Signature::SPLIT_OCTONION, &ra, &rb, &mut ry).unwrap();
            assert_eq!(rx, ry, "ratio units {i} {j}");
        }
    }
}

#[test]
fn given_300_fixed_pairs_when_multiplied_then_equal_to_cd_mul_over_i64_and_ratio() {
    let mut s = 12345_u64;
    for _ in 0..300 {
        let a: [i64; 8] = core::array::from_fn(|_| lcg(&mut s));
        let b: [i64; 8] = core::array::from_fn(|_| lcg(&mut s));
        let (mut x, mut y) = ([0_i64; 8], [0_i64; 8]);
        fast::split_octonion_mul_28(&a, &b, &mut x).unwrap();
        cd::mul(&Signature::SPLIT_OCTONION, &a, &b, &mut y).unwrap();
        assert_eq!(x, y);
        let den = 7_i128;
        let ra = a.map(|v| Fraction::new(i128::from(v), den).unwrap());
        let rb = b.map(|v| Fraction::new(i128::from(v), 3).unwrap());
        let (mut rx, mut ry) = ([Fraction::default(); 8], [Fraction::default(); 8]);
        fast::split_octonion_mul_28(&ra, &rb, &mut rx).unwrap();
        cd::mul(&Signature::SPLIT_OCTONION, &ra, &rb, &mut ry).unwrap();
        assert_eq!(rx, ry);
    }
}

#[test]
fn given_a_counted_call_when_run_then_28_multiplications() {
    let mut out = [0_i64; 8];
    let n = fast::split_octonion_mul_28_counted(&[3; 8], &[5; 8], &mut out).unwrap();
    assert_eq!(n, 28);
    let mut o = [0.0_f64; 8];
    assert_eq!(
        fast::split_octonion_mul_28_counted(&[0.5; 8], &[1.5; 8], &mut o).unwrap(),
        28
    );
}

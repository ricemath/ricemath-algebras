//! Zero divisors in dimension 16, 32 and 64: counts, agreement with the sedenion functions, exact annihilators.

use ricemath_algebras::zero_divisors::{
    Side, ZeroDivisorTest, annihilator, annihilator_float_in, annihilator_in, is_zero_divisor,
    is_zero_divisor_float_in, is_zero_divisor_in, two_term_zero_divisor_count,
    two_term_zero_divisor_planes, zero_divisor_work_len,
};
use ricemath_algebras::{Signature, cd};

struct Lcg(u64);
impl Lcg {
    fn next(&mut self, span: i64) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        i64::try_from((self.0 >> 33) % u64::try_from(2 * span + 1).unwrap()).unwrap() - span
    }
}

#[test]
fn counts_and_planes() {
    for (levels, elements, planes) in [(4, 84, 42), (5, 588, 294), (6, 3036, 1518)] {
        assert_eq!(
            two_term_zero_divisor_count(levels).unwrap(),
            (elements, planes)
        );
        let mut out = vec![[0_u8; 2]; planes];
        assert_eq!(
            two_term_zero_divisor_planes(levels, &mut out).unwrap(),
            planes
        );
        assert!(out.windows(2).all(|w| w[0] < w[1]) && out.iter().all(|p| p[0] < p[1]));
    }
}

#[test]
fn agrees_with_sedenion_functions() {
    let sig = Signature::standard(4).unwrap();
    let mut rng = Lcg(7);
    let mut work = vec![0_i64; zero_divisor_work_len(4)];
    let (mut yes, mut no) = (0, 0);
    for round in 0..200 {
        let mut v = [0_i64; 16];
        if round % 2 == 0 {
            // zero divisors: e_a +- e_b scaled, or a sum with a known annihilator
            let mut planes = [[0_u8; 2]; 42];
            two_term_zero_divisor_planes(4, &mut planes).unwrap();
            let p = planes[usize::try_from(rng.next(20) + 20).unwrap() % 42];
            v[usize::from(p[0])] = 1;
            v[usize::from(p[1])] = if rng.next(1) >= 0 { 1 } else { -1 };
            if !is_zero_divisor(&v).unwrap() {
                v[usize::from(p[1])] = -v[usize::from(p[1])];
            }
        } else {
            for x in &mut v {
                *x = if rng.next(2) > 0 { rng.next(1) } else { 0 };
            }
        }
        let old = is_zero_divisor(&v).unwrap();
        assert_eq!(
            is_zero_divisor_in(&sig, Side::Left, &v, &mut work).unwrap(),
            old,
            "{v:?}"
        );
        if old {
            yes += 1;
            let mut out = [[0_i64; 16]; 16];
            let k = annihilator(&v, &mut out).unwrap();
            let mut flat = vec![0_i64; 16 * 16];
            let k2 = annihilator_in(&sig, Side::Left, &v, &mut work, &mut flat).unwrap();
            assert_eq!(k, k2);
        } else {
            no += 1;
        }
        let f: Vec<f64> = v
            .iter()
            .map(|&x| f64::from(i32::try_from(x).unwrap()))
            .collect();
        let mut fw = vec![0.0_f64; 256];
        let t = is_zero_divisor_float_in(&sig, Side::Left, &f, &mut fw).unwrap();
        if v.iter().all(|&x| x == 0) {
            assert_eq!(t, ZeroDivisorTest::No);
        } else {
            assert!(t != ZeroDivisorTest::Yes || old);
            assert!(t != ZeroDivisorTest::No || !old);
        }
    }
    assert!(yes > 20 && no > 20, "{yes} {no}");
}

fn check_annihilator(levels: usize, side: Side, v: &[i64]) -> usize {
    let sig = Signature::standard(levels).unwrap();
    let n = sig.dim();
    let mut work = vec![0_i64; zero_divisor_work_len(levels)];
    let mut out = vec![0_i64; n * n];
    let k = annihilator_in(&sig, side, v, &mut work, &mut out).unwrap();
    for w in out.chunks(n).take(k) {
        assert!(w.iter().any(|&x| x != 0));
        let mut p = [0_i64; 64];
        if side == Side::Left {
            cd::mul(&sig, v, w, &mut p).unwrap();
        } else {
            cd::mul(&sig, w, v, &mut p).unwrap();
        }
        assert!(p.iter().all(|&x| x == 0), "{w:?}");
    }
    k
}

#[test]
fn exact_annihilator_dimension_32_and_64() {
    for levels in [5, 6] {
        let sig = Signature::standard(levels).unwrap();
        let n = sig.dim();
        let mut planes = vec![[0_u8; 2]; 1518];
        let count = two_term_zero_divisor_planes(levels, &mut planes).unwrap();
        let mut work = vec![0_i64; n * n];
        let mut found = 0;
        for p in planes.iter().take(count).step_by(count / 6) {
            for s in [1_i64, -1] {
                let mut v = vec![0_i64; n];
                v[usize::from(p[0])] = 1;
                v[usize::from(p[1])] = s;
                for side in [Side::Left, Side::Right] {
                    let sd = is_zero_divisor_in(&sig, side, &v, &mut work).unwrap();
                    let k = check_annihilator(levels, side, &v);
                    assert_eq!(sd, k > 0);
                    found += usize::from(sd);
                }
            }
        }
        assert!(found > 0);
        // a unit element is no zero divisor on either side
        let mut one = vec![0_i64; n];
        one[0] = 1;
        assert!(!is_zero_divisor_in(&sig, Side::Left, &one, &mut work).unwrap());
        assert_eq!(check_annihilator(levels, Side::Right, &one), 0);
    }
}

#[test]
fn float_basis_is_orthonormal() {
    let sig = Signature::standard(5).unwrap();
    let mut planes = vec![[0_u8; 2]; 294];
    two_term_zero_divisor_planes(5, &mut planes).unwrap();
    let mut v = vec![0.0_f64; 32];
    v[usize::from(planes[3][0])] = 1.0;
    v[usize::from(planes[3][1])] = 1.0;
    let (mut work, mut out) = (vec![0.0; 1024], vec![0.0; 1024]);
    let t = is_zero_divisor_float_in(&sig, Side::Left, &v, &mut work).unwrap();
    let k = annihilator_float_in(&sig, Side::Left, &v, &mut work, &mut out).unwrap();
    assert_eq!(t == ZeroDivisorTest::Yes, k > 0);
    for a in 0..k {
        for b in 0..=a {
            let d: f64 = (0..32).map(|i| out[a * 32 + i] * out[b * 32 + i]).sum();
            assert!((d - f64::from(u8::from(a == b))).abs() < 1e-12);
        }
        let mut p = [0.0_f64; 64];
        cd::mul(&sig, &v, &out[a * 32..a * 32 + 32], &mut p).unwrap();
        assert!(p.iter().all(|x| x.abs() < 1e-12));
    }
}

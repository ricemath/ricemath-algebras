//! Integral quaternions and octonions: closure, counts, nearest points, division with remainder.

use ricemath_algebras::integral::{
    hurwitz_count, hurwitz_div_rem_left, hurwitz_div_rem_right, hurwitz_for_each, hurwitz_mul,
    hurwitz_nearest, hurwitz_nearest_exact, hurwitz_norm, hurwitz_unit, is_hurwitz,
    is_integral_octonion, octonion_count, octonion_div_rem_left, octonion_div_rem_right,
    octonion_for_each, octonion_mul, octonion_nearest, octonion_nearest_exact, octonion_norm,
    octonion_unit,
};
use ricemath_algebras::{Error, Ratio};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> i64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        i64::try_from(self.0 >> 33).unwrap_or(0)
    }
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + self.next() % (hi - lo + 1)
    }
}

fn units8(k: usize) -> Vec<[i64; 8]> {
    (0..240).map(|i| octonion_unit(k, i).unwrap()).collect()
}

#[test]
fn units_are_closed_under_product_for_each_exchange() {
    for k in 1..=7 {
        let u = units8(k);
        assert_eq!(u.len(), 240);
        for a in &u {
            assert_eq!(octonion_norm(k, a), Ok(1));
            for b in &u {
                let p = octonion_mul(k, a, b).unwrap();
                assert!(u.contains(&p), "k={k}");
            }
        }
    }
}

#[test]
fn without_exchange_the_set_is_not_closed() {
    // The set with no exchange is the order of the units of the order k = 1 moved back.
    let swap = |x: &[i64; 8], k: usize| {
        let mut y = *x;
        y.swap(0, k);
        y
    };
    let u: Vec<[i64; 8]> = units8(1).iter().map(|x| swap(x, 1)).collect();
    let mut bad = false;
    let mut out = [0_i64; 8];
    for a in &u {
        for b in &u {
            ricemath_algebras::cd::mul(&ricemath_algebras::Signature::OCTONION, a, b, &mut out)
                .unwrap();
            let p: Vec<i64> = out.iter().map(|v| v / 2).collect();
            if !out.iter().all(|v| v % 2 == 0) || !u.iter().any(|x| x.as_slice() == p.as_slice()) {
                bad = true;
            }
        }
    }
    assert!(bad);
}

#[test]
fn hurwitz_units_and_product() {
    let u: Vec<[i64; 4]> = (0..24).map(|i| hurwitz_unit(i).unwrap()).collect();
    for a in &u {
        assert!(is_hurwitz(a));
        for b in &u {
            assert!(u.contains(&hurwitz_mul(a, b).unwrap()));
        }
    }
    assert!(hurwitz_unit(24).is_err());
    assert_eq!(hurwitz_mul(&[1, 0, 0, 0], &[2, 0, 0, 0]), Err(Error::InvalidInput { name: "a", reason: "not a Hurwitz quaternion" }));
    assert!(matches!(hurwitz_norm(&[i64::MAX - 1, 0, 0, 0]), Err(Error::NoValue { .. })));
    assert!(octonion_unit(0, 0).is_err());
    assert!(!is_integral_octonion(1, &[1, 0, 0, 0, 0, 0, 0, 0]).unwrap());
}

#[test]
fn counts_match_the_divisor_formulas() {
    for n in 1..=6_u64 {
        let mut c = 0_u64;
        hurwitz_for_each(n, &mut |_| c += 1).unwrap();
        assert_eq!(c, hurwitz_count(n).unwrap());
        for k in [1, 4, 7] {
            let mut c = 0_u64;
            octonion_for_each(k, n, &mut |x| {
                assert_eq!(octonion_norm(k, x), Ok(i64::try_from(n).unwrap()));
                c += 1;
            })
            .unwrap();
            assert_eq!(c, octonion_count(n).unwrap());
        }
    }
    assert_eq!(hurwitz_count(2), Ok(24));
    assert_eq!(hurwitz_count(3), Ok(96));
    assert_eq!(octonion_count(2), Ok(240 * 9));
    assert!(hurwitz_count(0).is_err() && octonion_count(0).is_err());
}

fn dist4(p: &[Ratio; 4], x: &[i64; 4]) -> Ratio {
    let mut s = Ratio::ZERO;
    for (a, &b) in p.iter().zip(x) {
        let d = a.checked_sub_for_test(Ratio::new(i128::from(b), 2).unwrap());
        s = s + d * d;
    }
    s
}

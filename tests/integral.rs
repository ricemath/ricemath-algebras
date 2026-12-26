//! Integral quaternions and octonions: closure, counts, nearest points, division with remainder.

use ricemath_algebras::integral::{
    hurwitz_count, hurwitz_div_rem_left, hurwitz_div_rem_right, hurwitz_for_each, hurwitz_mul,
    hurwitz_nearest, hurwitz_nearest_exact, hurwitz_norm, hurwitz_unit, integral_octonion_mul,
    is_hurwitz, is_integral_octonion, octonion_count, octonion_div_rem_left,
    octonion_div_rem_right, octonion_for_each, octonion_nearest, octonion_nearest_exact,
    octonion_norm, octonion_unit,
};
use ricemath_algebras::{Error, Fraction, Scalar};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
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
                let p = integral_octonion_mul(k, a, b).unwrap();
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
    assert_eq!(
        hurwitz_mul(&[1, 0, 0, 0], &[2, 0, 0, 0]),
        Err(Error::InvalidInput {
            name: "a",
            reason: "not a Hurwitz quaternion"
        })
    );
    assert!(matches!(
        hurwitz_norm(&[i64::MAX - 1, 0, 0, 0]),
        Err(Error::NoValue { .. })
    ));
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

fn dist<const N: usize>(p: &[Fraction; N], x: &[i64; N]) -> Fraction {
    let mut s = Fraction::ZERO;
    for (a, &b) in p.iter().zip(x) {
        let d = a
            .checked_sub(Fraction::new(i128::from(b), 2).unwrap())
            .unwrap();
        s = s.checked_add(d.checked_mul(d).unwrap()).unwrap();
    }
    s
}

fn at_most_half(r: Fraction) -> bool {
    2 * r.numerator() <= r.denominator()
}

fn random_point<const N: usize>(rng: &mut Rng) -> [Fraction; N] {
    let mut p = [Fraction::ZERO; N];
    for v in &mut p {
        *v = Fraction::new(i128::from(rng.range(-60, 60)), i128::from(rng.range(1, 9))).unwrap();
    }
    p
}

#[test]
fn nearest_is_within_half() {
    let mut rng = Rng(7);
    for _ in 0..300 {
        let p: [Fraction; 4] = random_point(&mut rng);
        let x = hurwitz_nearest_exact(&p).unwrap();
        assert!(is_hurwitz(&x) && at_most_half(dist(&p, &x)));
        for k in 1..=7 {
            let p: [Fraction; 8] = random_point(&mut rng);
            let x = octonion_nearest_exact(k, &p).unwrap();
            assert!(is_integral_octonion(k, &x).unwrap() && at_most_half(dist(&p, &x)));
        }
    }
}

#[test]
fn nearest_float_and_ties() {
    assert_eq!(hurwitz_nearest(&[0.5, 0.5, 0.5, 0.5]), Ok([1, 1, 1, 1]));
    // Equal distance between the whole and the half lattice: the whole lattice wins.
    assert_eq!(hurwitz_nearest(&[0.25, 0.25, 0.25, 0.25]), Ok([0, 0, 0, 0]));
    assert_eq!(hurwitz_nearest(&[2.4, -0.1, 0.0, 0.0]), Ok([4, 0, 0, 0]));
    assert_eq!(octonion_nearest(3, &[0.0; 8]), Ok([0; 8]));
    assert!(octonion_nearest(0, &[0.0; 8]).is_err());
    assert!(octonion_nearest(1, &[f64::NAN; 8]).is_err());
    assert!(matches!(
        hurwitz_nearest(&[1e30, 0.0, 0.0, 0.0]),
        Err(Error::NoValue { .. })
    ));
    let x = octonion_nearest(2, &[0.4, 0.5, 0.4, 0.5, 0.5, 0.4, 0.6, 0.5]).unwrap();
    assert!(is_integral_octonion(2, &x).unwrap());
}

fn random_member4(rng: &mut Rng) -> [i64; 4] {
    hurwitz_nearest_exact(&random_point(rng)).unwrap()
}

fn random_member8(rng: &mut Rng, k: usize) -> [i64; 8] {
    octonion_nearest_exact(k, &random_point(rng)).unwrap()
}

fn add4(a: &[i64; 4], b: &[i64; 4]) -> [i64; 4] {
    let mut o = *a;
    for (x, y) in o.iter_mut().zip(b) {
        *x += y;
    }
    o
}

fn add8(a: &[i64; 8], b: &[i64; 8]) -> [i64; 8] {
    let mut o = *a;
    for (x, y) in o.iter_mut().zip(b) {
        *x += y;
    }
    o
}

#[test]
fn division_with_remainder_1000_pairs() {
    let mut rng = Rng(2026);
    let mut n = 0;
    while n < 500 {
        let (a, b) = (random_member4(&mut rng), random_member4(&mut rng));
        if b == [0; 4] {
            continue;
        }
        n += 1;
        let (q, r) = hurwitz_div_rem_right(&a, &b).unwrap();
        assert_eq!(add4(&hurwitz_mul(&q, &b).unwrap(), &r), a);
        assert!(2 * hurwitz_norm(&r).unwrap() <= hurwitz_norm(&b).unwrap());
        let (q, r) = hurwitz_div_rem_left(&a, &b).unwrap();
        assert_eq!(add4(&hurwitz_mul(&b, &q).unwrap(), &r), a);
        assert!(2 * hurwitz_norm(&r).unwrap() <= hurwitz_norm(&b).unwrap());
    }
    let mut n = 0;
    while n < 500 {
        let k = usize::try_from(rng.range(1, 7)).unwrap();
        let (a, b) = (random_member8(&mut rng, k), random_member8(&mut rng, k));
        if b == [0; 8] {
            continue;
        }
        n += 1;
        let (q, r) = octonion_div_rem_right(k, &a, &b).unwrap();
        assert_eq!(add8(&integral_octonion_mul(k, &q, &b).unwrap(), &r), a);
        assert!(2 * octonion_norm(k, &r).unwrap() <= octonion_norm(k, &b).unwrap());
        let (q, r) = octonion_div_rem_left(k, &a, &b).unwrap();
        assert_eq!(add8(&integral_octonion_mul(k, &b, &q).unwrap(), &r), a);
        assert!(2 * octonion_norm(k, &r).unwrap() <= octonion_norm(k, &b).unwrap());
    }
    assert!(hurwitz_div_rem_right(&[2, 0, 0, 0], &[0; 4]).is_err());
}

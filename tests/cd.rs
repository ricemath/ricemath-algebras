//! Tests of the seed module `cd`: the replay of every fixture row (routes O and X) and the
//! route P properties of the spec `spec/cd.yaml`.

#[cfg(test)]
mod common;

use ricemath_algebras::cd::{basis_product, conj, mul, norm};
use ricemath_algebras::{Error, Float, Signature};

fn replay_exact_all() -> [(usize, usize); 4] {
    let bp = common::replay_exact("basis_product", |s, a| {
        let i = usize::try_from(a[0][0]).unwrap();
        let j = usize::try_from(a[1][0]).unwrap();
        basis_product(s, i, j).map(|(sg, k)| vec![i128::from(sg), i128::try_from(k).unwrap()])
    });
    let m = common::replay_exact("mul", |s, a| {
        common::binary(s, &a[0], &a[1], mul::<i64>).map(|v| common::wide(&v))
    });
    let c = common::replay_exact("conj", |s, a| {
        common::unary(s, &a[0], s.dim(), conj::<i64>).map(|v| common::wide(&v))
    });
    let n = common::replay_exact("norm", |s, a| norm(s, &a[0]).map(|v| common::wide(&[v])));
    [bp, m, c, n].map(|r| (r.rows, r.error_rows))
}

#[test]
fn exact_rows_replay() {
    assert_eq!(
        replay_exact_all(),
        [(311, 26), (91, 39), (77, 25), (78, 26)]
    );
}

fn replay_float_all<T: Float>() -> [(usize, usize); 3] {
    let m = common::replay_float::<T, _>("mul", |s, a| common::binary(s, &a[0], &a[1], mul::<T>));
    let c =
        common::replay_float::<T, _>("conj", |s, a| common::unary(s, &a[0], s.dim(), conj::<T>));
    let n = common::replay_float::<T, _>("norm", |s, a| norm(s, &a[0]).map(|v| vec![v]));
    [m, c, n].map(|r| (r.rows, r.error_rows))
}

#[test]
fn f64_rows_replay() {
    assert_eq!(replay_float_all::<f64>(), [(91, 26), (78, 13), (78, 13)]);
}

#[test]
fn f32_rows_replay() {
    assert_eq!(replay_float_all::<f32>(), [(91, 26), (78, 13), (78, 13)]);
}

/// A seeded sequence of small integers (no dependency).
fn ints(seed: u64, n: usize) -> Vec<i64> {
    let mut x = seed;
    (0..n)
        .map(|_| {
            x = x
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            i64::try_from(x >> 60).unwrap() - 8
        })
        .collect()
}

fn product(s: &Signature, a: &[i64], b: &[i64]) -> Vec<i64> {
    common::binary(s, a, b, mul::<i64>).unwrap()
}

#[test]
fn element_times_conjugate_is_the_norm() {
    for s in [
        Signature::COMPLEX,
        Signature::QUATERNION,
        Signature::SPLIT_QUATERNION,
        Signature::OCTONION,
        Signature::SPLIT_OCTONION,
        Signature::SEDENION,
        Signature::new(&[1, 0, -1, 1, -1, 0]).unwrap(),
    ] {
        let a = ints(u64::try_from(s.dim()).unwrap(), s.dim());
        let c = common::unary(&s, &a, s.dim(), conj::<i64>).unwrap();
        let mut want = vec![0; s.dim()];
        want[0] = norm(&s, &a).unwrap();
        assert_eq!(product(&s, &a, &c), want);
        assert_eq!(product(&s, &c, &a), want);
    }
}

#[test]
fn norm_is_multiplicative_up_to_the_octonions() {
    for s in [
        Signature::COMPLEX,
        Signature::DUAL,
        Signature::QUATERNION,
        Signature::SPLIT_QUATERNION,
        Signature::OCTONION,
        Signature::SPLIT_OCTONION,
    ] {
        for t in 0..5 {
            let a = ints(17 + t, s.dim());
            let b = ints(91 + t, s.dim());
            let ab = product(&s, &a, &b);
            assert_eq!(
                norm(&s, &ab).unwrap(),
                norm(&s, &a).unwrap() * norm(&s, &b).unwrap()
            );
        }
    }
    // The sedenions have zero divisors of the form (e_i + e_j)(e_k + t e_l), t = 1 or -1.
    let s = Signature::SEDENION;
    let mut found = 0;
    for i in 1..16 {
        for j in (i + 1)..16 {
            for k in 1..16 {
                for l in (k + 1)..16 {
                    for t in [1, -1] {
                        let mut a = vec![0; 16];
                        let mut b = vec![0; 16];
                        a[i] = 1;
                        a[j] = 1;
                        b[k] = 1;
                        b[l] = t;
                        if product(&s, &a, &b).iter().all(|&v| v == 0) {
                            found += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(found > 0);
}

#[test]
fn units_and_special_elements() {
    let o = Signature::OCTONION;
    for u in 1..8 {
        assert_eq!(basis_product(&o, u, u), Ok((-1, 0)));
        for v in 1..8 {
            if u != v {
                let (s1, k1) = basis_product(&o, u, v).unwrap();
                let (s2, k2) = basis_product(&o, v, u).unwrap();
                assert_eq!((s1, k1), (-s2, k2));
            }
        }
    }
    assert_eq!(basis_product(&Signature::DUAL, 1, 1), Ok((0, 0)));
    assert_eq!(basis_product(&Signature::SPLIT_COMPLEX, 1, 1), Ok((1, 0)));
    assert_eq!(norm(&Signature::SPLIT_COMPLEX, &[3_i64, 5]), Ok(-16));
    assert_eq!(norm(&Signature::SPLIT_COMPLEX, &[2_i64, 2]), Ok(0));
    let mut f = [0.0_f64; 4];
    mul(
        &Signature::QUATERNION,
        &[0.5, 0.5, 0.5, 0.5],
        &[0.5, -0.5, -0.5, -0.5],
        &mut f,
    )
    .unwrap();
    assert!(common::close(f[0], 1.0, 1.0) && f[1..].iter().all(|v| v.abs() < 1e-15));
    assert!(matches!(
        norm(&Signature::COMPLEX, &[f32::NAN, 0.0]),
        Err(Error::InvalidInput { name: "a", .. })
    ));
}

#[test]
fn product_is_bilinear_for_floats() {
    let s = Signature::SPLIT_OCTONION;
    let a: Vec<f64> = ints(5, 8)
        .iter()
        .map(|&v| f64::from(i32::try_from(v).unwrap()) * 0.25)
        .collect();
    let b: Vec<f64> = ints(6, 8)
        .iter()
        .map(|&v| f64::from(i32::try_from(v).unwrap()) * 0.5)
        .collect();
    let two_a: Vec<f64> = a.iter().map(|v| 2.0 * v).collect();
    let ab = common::binary(&s, &a, &b, mul::<f64>).unwrap();
    let ab2 = common::binary(&s, &two_a, &b, mul::<f64>).unwrap();
    for (x, y) in ab.iter().zip(&ab2) {
        assert!(common::close(2.0 * x, *y, 0.0));
    }
}

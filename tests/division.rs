//! Fixture replay and algebraic properties of division, commutators and associators.
#[cfg(test)]
mod common;

use ricemath_algebras::cd::mul;
use ricemath_algebras::division::{associator, commutator, div_left, div_right, inverse};
use ricemath_algebras::{Error, Float, Signature};

#[test]
fn exact_rows_replay() {
    let r = common::replay_exact("commutator", |s, a| {
        common::binary(s, &a[0], &a[1], commutator::<i64>).map(|v| common::wide(&v))
    });
    assert_eq!((r.rows, r.error_rows), (48, 22));
    let r = common::replay_exact("associator", |s, a| {
        common::ternary(s, &a[0], &a[1], &a[2], associator::<i64>).map(|v| common::wide(&v))
    });
    assert_eq!((r.rows, r.error_rows), (52, 26));
}

fn replay_float_all<T: Float>() -> [(usize, usize); 5] {
    let i = common::replay_float::<T, _>("inverse", |s, a| {
        common::unary(s, &a[0], s.dim(), inverse::<T>)
    });
    let r = common::replay_float::<T, _>("div_right", |s, a| {
        common::binary(s, &a[0], &a[1], div_right::<T>)
    });
    let l = common::replay_float::<T, _>("div_left", |s, a| {
        common::binary(s, &a[0], &a[1], div_left::<T>)
    });
    let c = common::replay_float::<T, _>("commutator", |s, a| {
        common::binary(s, &a[0], &a[1], commutator::<T>)
    });
    let a = common::replay_float::<T, _>("associator", |s, a| {
        common::ternary(s, &a[0], &a[1], &a[2], associator::<T>)
    });
    [i, r, l, c, a].map(|r| (r.rows, r.error_rows))
}

#[test]
fn f64_rows_replay() {
    assert_eq!(
        replay_float_all::<f64>(),
        [(94, 30), (54, 16), (54, 16), (78, 13), (65, 13)]
    );
}

#[test]
fn f32_rows_replay() {
    assert_eq!(
        replay_float_all::<f32>(),
        [(88, 30), (53, 16), (53, 16), (78, 13), (65, 13)]
    );
}

fn element<T: Float>(n: usize, seed: i32) -> Vec<T> {
    (0..n)
        .map(|i| T::from_f64(f64::from((i32::try_from(i).unwrap() + seed) % 7 - 3) / 8.0))
        .collect()
}

fn inverse_identities<T: Float>() {
    for s in [
        Signature::QUATERNION,
        Signature::OCTONION,
        Signature::SPLIT_QUATERNION,
        Signature::SEDENION,
    ] {
        for seed in 0..5 {
            let mut a = element::<T>(s.dim(), seed);
            a[0] = T::from_f64(4.0);
            let inv = common::unary(&s, &a, s.dim(), inverse::<T>).unwrap();
            for p in [
                common::binary(&s, &a, &inv, mul::<T>),
                common::binary(&s, &inv, &a, mul::<T>),
            ] {
                for (i, v) in p.unwrap().into_iter().enumerate() {
                    let want = if i == 0 { 1.0 } else { 0.0 };
                    assert!(common::close::<T>(v, T::from_f64(want), 64.0));
                }
            }
        }
    }
    let s = Signature::OCTONION;
    for seed in 0..5 {
        let a = element::<T>(s.dim(), seed);
        let mut b = element::<T>(s.dim(), seed + 1);
        b[0] = T::TWO;
        let q = common::binary(&s, &a, &b, div_right::<T>).unwrap();
        let p = common::binary(&s, &q, &b, mul::<T>).unwrap();
        for (v, want) in p.iter().zip(&a) {
            assert!(common::close::<T>(*v, *want, 64.0));
        }
    }
}

#[test]
fn inverse_and_quotient_identities() {
    inverse_identities::<f32>();
    inverse_identities::<f64>();
}

#[test]
fn bracket_identities() {
    for s in [
        Signature::COMPLEX,
        Signature::DUAL,
        Signature::QUATERNION,
        Signature::OCTONION,
    ] {
        let a: Vec<i64> = (0..s.dim())
            .map(|i| i64::try_from(i).unwrap() - 2)
            .collect();
        let b: Vec<i64> = a.iter().map(|v| (v * v + 3) % 7 - 3).collect();
        let c: Vec<i64> = a.iter().map(|v| (v * 3 + 1) % 5 - 2).collect();
        let ab = common::binary(&s, &a, &b, commutator::<i64>).unwrap();
        let ba = common::binary(&s, &b, &a, commutator::<i64>).unwrap();
        assert_eq!(ab, ba.iter().map(|v| -v).collect::<Vec<_>>());
        if s.dim() == 2 {
            assert_eq!(ab, vec![0; s.dim()]);
        }
        let repeated = common::ternary(&s, &a, &a, &b, associator::<i64>).unwrap();
        assert_eq!(repeated, vec![0; s.dim()]);
        if s.dim() == 4 {
            assert_eq!(
                common::ternary(&s, &a, &b, &c, associator::<i64>).unwrap(),
                vec![0; s.dim()]
            );
        }
    }
}

#[test]
fn large_inverse_and_null_element() {
    let mut out = [0.0_f64; 2];
    inverse(&Signature::COMPLEX, &[1e300, 1e300], &mut out).unwrap();
    assert!(out.iter().all(|v| v.is_finite()));
    assert!(out[0] > 0.0 && out[1] < 0.0);
    assert!(matches!(
        inverse(&Signature::SPLIT_COMPLEX, &[1.0, 1.0], &mut out),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn real_associator_accepts_valid_lengths_and_checks_arguments_in_order() {
    let s = Signature::REAL;
    let mut out = [9_i64; 2];
    associator(&s, &[1], &[1], &[1], &mut out).unwrap();
    assert_eq!(out, [0, 9]);
    for (a, b, c, name) in [
        (&[][..], &[][..], &[][..], "a"),
        (&[1][..], &[][..], &[][..], "b"),
        (&[1][..], &[1][..], &[][..], "c"),
    ] {
        assert!(
            matches!(associator(&s, a, b, c, &mut []), Err(Error::InvalidInput { name: n, .. }) if n == name)
        );
    }
    assert!(matches!(
        associator(&s, &[1], &[1], &[1], &mut []),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    let mut floats = [7.0_f64; 3];
    inverse(&Signature::COMPLEX, &[1.0, 0.0], &mut floats).unwrap();
    assert_eq!(floats[2].to_bits(), 7.0_f64.to_bits());
    for f in [div_right::<f64>, div_left::<f64>] {
        assert!(matches!(
            f(&s, &[], &[f64::NAN], &mut []),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            f(&s, &[1.0], &[f64::NAN], &mut []),
            Err(Error::InvalidInput { name: "b", .. })
        ));
        assert!(matches!(
            f(&s, &[1.0], &[0.0], &mut []),
            Err(Error::InvalidInput { name: "out", .. })
        ));
    }
}

//! Fixture replay and matrix isomorphism properties for split-quaternions.

#[cfg(test)]
mod common;

use ricemath_algebras::split_quaternion::{
    split_quaternion_from_matrix, split_quaternion_kind, split_quaternion_to_matrix,
};
use ricemath_algebras::{Error, Float, Signature, cd};

#[test]
fn exact_rows_replay() {
    let r = common::replay_exact("split_quaternion_to_matrix", |_, a| {
        split_quaternion_to_matrix(&common::arr(&a[0])).map(|v| common::wide(&v))
    });
    assert_eq!((r.rows, r.error_rows), (16, 1));
    let r = common::replay_exact("split_quaternion_kind", |_, a| {
        split_quaternion_kind(&common::arr(&a[0])).map(common::small)
    });
    assert_eq!((r.rows, r.error_rows), (16, 1));
}

fn float_rows_replay<T: Float>() {
    let r = common::replay_float::<T, _>("split_quaternion_to_matrix", |_, a| {
        split_quaternion_to_matrix(&common::arr(&a[0])).map(|v| v.to_vec())
    });
    assert_eq!((r.rows, r.error_rows), (5, 1));
    let r = common::replay_float::<T, _>("split_quaternion_from_matrix", |_, a| {
        split_quaternion_from_matrix(&common::arr(&a[0])).map(|v| v.to_vec())
    });
    assert_eq!((r.rows, r.error_rows), (7, 1));
    let r = common::replay_float::<T, _>("split_quaternion_kind", |_, a| {
        split_quaternion_kind(&common::arr(&a[0])).map(|k| vec![T::from_f64(f64::from(k))])
    });
    assert_eq!((r.rows, r.error_rows), (5, 1));
}

#[test]
fn f64_rows_replay() {
    float_rows_replay::<f64>();
}

#[test]
fn f32_rows_replay() {
    float_rows_replay::<f32>();
}

fn element(seed: i32) -> [i64; 4] {
    [seed - 4, seed % 3 - 1, 5 - seed, seed % 5 - 2].map(i64::from)
}

#[test]
fn matrix_map_preserves_products_and_norms() {
    for seed in 0..10 {
        let q = element(seed);
        let r = element(9 - seed);
        let mut product = [0_i64; 4];
        cd::mul(&Signature::SPLIT_QUATERNION, &q, &r, &mut product).unwrap();
        let [a, b, c, d] = split_quaternion_to_matrix(&q).unwrap();
        let [e, f, g, h] = split_quaternion_to_matrix(&r).unwrap();
        assert_eq!(
            split_quaternion_to_matrix(&product).unwrap(),
            [a * e + b * g, a * f + b * h, c * e + d * g, c * f + d * h]
        );
        assert_eq!(
            a * d - b * c,
            cd::norm(&Signature::SPLIT_QUATERNION, &q).unwrap()
        );
    }
}

#[test]
fn matrix_map_preserves_identity() {
    assert_eq!(
        split_quaternion_to_matrix(&[1_i64, 0, 0, 0]).unwrap(),
        [1, 0, 0, 1]
    );
}

#[test]
fn matrix_round_trip_is_exact_for_small_integers() {
    for seed in 0..10 {
        let q = element(seed).map(|v| f64::from(i32::try_from(v).unwrap()));
        let matrix = split_quaternion_to_matrix(&q).unwrap();
        let recovered = split_quaternion_from_matrix(&matrix).unwrap();
        assert_eq!(recovered.map(f64::to_bits), q.map(f64::to_bits));
    }
}

#[test]
fn kinds_distinguish_vector_norm_signs() {
    // Given a real element, kind is parabolic even though its full norm is positive.
    let real = [7_i64, 0, 0, 0];
    assert_eq!(split_quaternion_kind(&real).unwrap(), 0);
    assert_eq!(cd::norm(&Signature::SPLIT_QUATERNION, &real).unwrap(), 49);
    let [a, b, c, d] = split_quaternion_to_matrix(&real).unwrap();
    assert_eq!(a * d - b * c, 49);
    for (q, expected) in [
        ([0_i64, 1, 0, 0], 1),
        ([0, 1, 1, 0], 0),
        ([0, 0, 1, 0], -1),
        ([7, 0, 0, 0], 0),
    ] {
        assert_eq!(split_quaternion_kind(&q).unwrap(), expected);
    }
}

#[test]
fn invalid_inputs_are_checked_before_arithmetic() {
    for position in 0..4 {
        for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut q = [f64::MAX; 4];
            q[position] = invalid;
            assert!(matches!(
                split_quaternion_to_matrix(&q),
                Err(Error::InvalidInput { name: "q", .. })
            ));
            assert!(matches!(
                split_quaternion_from_matrix(&q),
                Err(Error::InvalidInput { name: "m", .. })
            ));
            assert!(matches!(
                split_quaternion_kind(&q),
                Err(Error::InvalidInput { name: "q", .. })
            ));
        }
    }
}

#[test]
fn intermediate_overflow_is_no_value() {
    assert!(matches!(
        split_quaternion_to_matrix(&[i64::MAX, 0, 0, 1]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        split_quaternion_from_matrix(&[f64::MAX, 0.0, 0.0, f64::MAX]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        split_quaternion_kind(&[0_i64, i64::MAX, i64::MAX, 0]),
        Err(Error::NoValue { .. })
    ));
}

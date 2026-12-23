//! Quaternion rotation conversions, edge cases and uncertainty properties.
#[cfg(test)]
mod common;

use ricemath_algebras::{Error, rotation::*};

fn close(a: f64, b: f64, bound: f64) {
    assert!((a - b).abs() <= bound, "{a} != {b}, bound {bound}");
}
fn same(a: &[f64; 4], b: &[f64; 4], bound: f64) {
    close(angle_between(a, b).unwrap(), 0.0, bound);
}
fn random(seed: &mut u32) -> f64 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    f64::from(*seed) / f64::from(u32::MAX) * 2.0 - 1.0
}
const ORDERS: [EulerOrder; 12] = [
    EulerOrder::Xyz,
    EulerOrder::Xzy,
    EulerOrder::Yxz,
    EulerOrder::Yzx,
    EulerOrder::Zxy,
    EulerOrder::Zyx,
    EulerOrder::Xyx,
    EulerOrder::Xzx,
    EulerOrder::Yxy,
    EulerOrder::Yzy,
    EulerOrder::Zxz,
    EulerOrder::Zyz,
];

#[test]
fn given_random_quaternions_when_converted_then_same_rotation() {
    let mut seed = 719;
    for _ in 0..200 {
        let q = core::array::from_fn(|_| random(&mut seed));
        same(
            &q,
            &rotation_from_matrix(&rotation_to_matrix(&q).unwrap()).unwrap(),
            3e-14,
        );
        let (axis, angle) = to_axis_angle(&q).unwrap();
        same(&q, &from_axis_angle(&axis, angle).unwrap(), 3e-14);
        same(
            &q,
            &from_rotation_vector(&to_rotation_vector(&q).unwrap()).unwrap(),
            3e-14,
        );
        for order in ORDERS {
            let (angles, locked) = to_euler(&q, order).unwrap();
            assert!(!locked);
            same(&q, &from_euler(&angles, order).unwrap(), 4e-14);
        }
    }
}

#[test]
fn given_small_and_pi_angles_when_converted_then_relative_accuracy() {
    for angle in [
        1e-300,
        1e-15,
        1e-8,
        core::f64::consts::PI - 1e-14,
        core::f64::consts::PI,
    ] {
        let q = from_axis_angle(&[0.0, 0.0, 1.0], angle).unwrap();
        let (_, actual) = to_axis_angle(&q).unwrap();
        close(actual / angle, 1.0, 2e-15);
        let vector = to_rotation_vector(&q).unwrap();
        close(vector[2] / angle, 1.0, 2e-15);
        same(&q, &from_rotation_vector(&vector).unwrap(), 2e-15);
        same(
            &q,
            &rotation_from_matrix(&rotation_to_matrix(&q).unwrap()).unwrap(),
            2e-15,
        );
    }
    for axis in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] {
        let q = from_axis_angle(&axis, core::f64::consts::PI).unwrap();
        same(
            &q,
            &rotation_from_matrix(&rotation_to_matrix(&q).unwrap()).unwrap(),
            2e-15,
        );
    }
}

#[test]
fn given_lock_and_interpolation_edges_when_run_then_documented_choice() {
    for (index, order) in ORDERS.into_iter().enumerate() {
        let middle = if index < 6 {
            core::f64::consts::FRAC_PI_2
        } else {
            0.0
        };
        for b in [middle, -middle, core::f64::consts::PI - middle] {
            let q = from_euler(&[0.7, b, -0.4], order).unwrap();
            let (angles, locked) = to_euler(&q, order).unwrap();
            assert!(locked);
            close(angles[2], 0.0, 0.0);
            same(&q, &from_euler(&angles, order).unwrap(), 3e-14);
        }
    }
    let q = from_axis_angle(&[1.0, 2.0, 3.0], 0.8).unwrap();
    let minus = q.map(|x| -x);
    same(&q, &slerp(&q, &minus, 0.5).unwrap(), 1e-15);
    let nearby = from_axis_angle(&[1.0, 2.0, 3.0], 0.8 + 1e-12).unwrap();
    close(
        angle_between(&q, &slerp(&q, &nearby, 0.5).unwrap()).unwrap(),
        5e-13,
        5e-16,
    );
    let identity = [1.0, 0.0, 0.0, 0.0];
    let half = slerp(&identity, &q, 0.5).unwrap();
    close(angle_between(&identity, &half).unwrap(), 0.4, 1e-15);
    same(&q, &mean_rotation(&[q, minus], &[1.0, 2.0]).unwrap(), 2e-14);
    same(
        &half,
        &mean_rotation(&[identity, q], &[1.0, 1.0]).unwrap(),
        2e-14,
    );
    // The largest eigenvector can be orthogonal to the identity quaternion.
    same(
        &[0.0, 1.0, 0.0, 0.0],
        &mean_rotation(&[[0.0, 2.0, 0.0, 0.0]], &[1.0]).unwrap(),
        0.0,
    );
}

#[test]
fn given_invalid_or_scaled_inputs_when_run_then_checked_results() {
    let identity = [1.0, 0.0, 0.0, 0.0];
    let q = from_axis_angle(&[1e300, 0.0, 0.0], 0.8).unwrap();
    for scale in [1e-300, 1e300] {
        same(&q, &q.map(|x| x * scale), 1e-15);
    }
    assert!(rotate(&[0.0; 4], &[1.0, 0.0, 0.0]).is_err());
    assert!(rotate(&[f64::NAN; 4], &[1.0, 0.0, 0.0]).is_err());
    assert!(from_axis_angle(&[0.0; 3], 1.0).is_err());
    assert!(rotation_from_matrix(&[1.0; 9]).is_err());
    assert!(rotation_from_matrix(&[-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]).is_err());
    assert!(slerp(&identity, &q, f64::NAN).is_err());
    assert!(mean_rotation(&[q], &[-1.0]).is_err());
    assert!(mean_rotation(&[q], &[0.0]).is_err());
    assert!(mean_rotation::<f64>(&[], &[]).is_err());
    let zero = [0.0; 9];
    let bad = [1.0, 0.9, 0.9, 0.9, 1.0, -0.9, 0.9, -0.9, 1.0];
    assert!(rotate_u(&q, &bad, &[1.0, 0.0, 0.0], &zero).is_err());
    assert!(rotate(&identity, &[f64::MAX; 3]).is_ok());
    let actual = rotate(
        &from_axis_angle(&[0.0, 0.0, 1.0], core::f64::consts::FRAC_PI_2).unwrap(),
        &[1.0, 0.0, 0.0],
    )
    .unwrap();
    for (a, b) in actual.into_iter().zip([0.0, 1.0, 0.0]) {
        close(a, b, 1e-15);
    }
    let (_, c) = inverse_rotation_u(&identity, &zero).unwrap();
    assert!(c.into_iter().all(|x| x.to_bits() == 0));
    assert!(matches!(
        rotate(&identity, &[f64::INFINITY, 0.0, 0.0]),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
fn given_f32_quaternions_when_converted_then_same_rotation() {
    for order in ORDERS {
        let q = from_euler(&[0.3_f32, 0.6, -0.9], order).unwrap();
        let (a, _) = to_euler(&q, order).unwrap();
        assert!(angle_between(&q, &from_euler(&a, order).unwrap()).unwrap() < 3e-6);
        let back = rotation_from_matrix(&rotation_to_matrix(&q).unwrap()).unwrap();
        assert!(angle_between(&q, &back).unwrap() < 3e-6);
    }
    let angle = 1e-30_f32;
    let q = from_rotation_vector(&[angle, 0.0, 0.0]).unwrap();
    close(
        f64::from(to_rotation_vector(&q).unwrap()[0] / angle),
        1.0,
        3e-7,
    );
}

#[test]
fn given_seeded_samples_when_propagated_then_covariances_match_sampling_error() {
    let mut seed = 17;
    let q = from_euler(&[0.3, -0.4, 0.6], EulerOrder::Xyz).unwrap();
    let p = from_euler(&[-0.2, 0.7, 0.1], EulerOrder::Zyx).unwrap();
    let v = [1.0, -0.5, 0.8];
    let variance = 1e-8_f64;
    let covariance = [
        variance,
        0.3 * variance,
        0.0,
        0.3 * variance,
        4.09 * variance,
        0.4 * variance,
        0.0,
        0.4 * variance,
        0.53 * variance,
    ];
    let other = [
        0.25 * variance,
        0.1 * variance,
        0.0,
        0.1 * variance,
        1.04 * variance,
        0.3 * variance,
        0.0,
        0.3 * variance,
        2.34 * variance,
    ];
    let (nominal, expected) = rotate_u(&q, &covariance, &v, &other).unwrap();
    let (composition, expected_comp) = compose_u(&q, &covariance, &p, &other).unwrap();
    let (inverse, expected_inv) = inverse_rotation_u(&q, &covariance).unwrap();
    let mut sum = [[0.0; 3]; 3];
    let mut products = [[0.0; 9]; 3];
    let count = 30_000;
    for _ in 0..count {
        // Uniform independent perturbations: variance = amplitude^2 / 3.
        let a: [f64; 3] = core::array::from_fn(|_| random(&mut seed) * (3.0 * variance).sqrt());
        let b: [f64; 3] = core::array::from_fn(|_| random(&mut seed) * (3.0 * variance).sqrt());
        let a = [a[0], 0.3 * a[0] + 2.0 * a[1], 0.2 * a[1] + 0.7 * a[2]];
        let b = [0.5 * b[0], 0.2 * b[0] + b[1], 0.3 * b[1] + 1.5 * b[2]];
        let delta = from_rotation_vector(&a).unwrap();
        let noise = from_rotation_vector(&b).unwrap();
        let zero = [0.0; 9];
        let qa = compose_u(&delta, &zero, &q, &zero).unwrap().0;
        let pb = compose_u(&noise, &zero, &p, &zero).unwrap().0;
        let displaced = core::array::from_fn(|i| v[i] + b[i]);
        let y = rotate(&qa, &displaced).unwrap();
        let value = compose_u(&qa, &zero, &pb, &zero).unwrap().0;
        let conjugate = [
            composition[0],
            -composition[1],
            -composition[2],
            -composition[3],
        ];
        let residual = compose_u(&value, &zero, &conjugate, &zero).unwrap().0;
        let inverted = inverse_rotation_u(&qa, &zero).unwrap().0;
        let undo = [inverse[0], -inverse[1], -inverse[2], -inverse[3]];
        let inverse_residual = compose_u(&inverted, &zero, &undo, &zero).unwrap().0;
        let samples = [
            core::array::from_fn(|i| y[i] - nominal[i]),
            to_rotation_vector(&residual).unwrap(),
            to_rotation_vector(&inverse_residual).unwrap(),
        ];
        for k in 0..3 {
            for i in 0..3 {
                sum[k][i] += samples[k][i];
                for j in 0..3 {
                    products[k][i * 3 + j] += samples[k][i] * samples[k][j];
                }
            }
        }
    }
    assert_sampling(
        sum,
        products,
        [expected, expected_comp, expected_inv],
        count,
    );
}

fn assert_sampling(
    sum: [[f64; 3]; 3],
    products: [[f64; 9]; 3],
    covariances: [[f64; 9]; 3],
    count: i32,
) {
    for (k, expected) in covariances.into_iter().enumerate() {
        for i in 0..3 {
            for j in 0..3 {
                let empirical = products[k][i * 3 + j] / f64::from(count)
                    - sum[k][i] * sum[k][j] / f64::from(count).powi(2);
                close(
                    empirical,
                    expected[i * 3 + j],
                    0.06 * (expected[i * 3 + i] * expected[j * 3 + j]).sqrt(),
                );
            }
        }
    }
}

fn oracle_replay<T: ricemath_algebras::Float>(file: &str) {
    let table = common::Table::read_file(file);
    for row in &table.rows {
        let name = &row[table.col("function")];
        let args: Vec<Vec<T>> = row[table.col("args")]
            .split('|')
            .map(|s| common::nums(s).into_iter().map(T::from_f64).collect())
            .collect();
        let actual: Vec<T> = match name.as_str() {
            "rotate" => rotate(&common::arr(&args[0]), &common::arr(&args[1]))
                .unwrap()
                .to_vec(),
            "rotation_to_matrix" => rotation_to_matrix(&common::arr(&args[0])).unwrap().to_vec(),
            "from_axis_angle" => from_axis_angle(&common::arr(&args[0]), args[1][0])
                .unwrap()
                .to_vec(),
            "from_rotation_vector" => from_rotation_vector(&common::arr(&args[0]))
                .unwrap()
                .to_vec(),
            "mean_rotation" => {
                mean_rotation(&[common::arr(&args[0]), common::arr(&args[1])], &args[2])
                    .unwrap()
                    .to_vec()
            }
            _ => {
                let orders = [
                    "xyz", "xzy", "yxz", "yzx", "zxy", "zyx", "xyx", "xzx", "yxy", "yzy", "zxz",
                    "zyz",
                ];
                let index = orders.iter().position(|s| name.ends_with(s)).unwrap();
                from_euler(&common::arr(&args[0]), ORDERS[index])
                    .unwrap()
                    .to_vec()
            }
        };
        for column in ["o", "x"] {
            let expected = common::nums(&row[table.col(column)]);
            let scales = common::nums(&row[table.col("scale")]);
            let factor = common::num(&row[table.col("k")]);
            let sign = if actual.len() == 4
                && actual
                    .iter()
                    .zip(&expected)
                    .map(|(a, b)| a.to_f64() * b)
                    .sum::<f64>()
                    < 0.0
            {
                -1.0
            } else {
                1.0
            };
            for ((a, b), scale) in actual.iter().zip(expected).zip(scales) {
                close(a.to_f64() * sign, b, factor * T::EPSILON.to_f64() * scale);
            }
        }
    }
    assert_eq!(table.rows.len(), 47);
}

#[test]
fn oracle_rows() {
    oracle_replay::<f64>("rotation.tsv");
    oracle_replay::<f32>("rotation_f32.tsv");
}

#[test]
fn given_public_rotation_functions_when_spec_checked_then_every_signature_is_present() {
    let source = include_str!("../src/rotation.rs");
    let spec = include_str!("../spec/rotation.md");
    let mut count = 0;
    for line in source.lines().filter(|line| line.starts_with("pub fn ")) {
        let name = line.split('<').next().unwrap();
        assert!(spec.contains(name), "missing signature {name}");
        count += 1;
    }
    assert_eq!(count, 15);
    assert!(spec.contains("status: implemented"));
}

#[test]
fn given_integer_quaternions_when_rotated_then_exact_hamilton_action() {
    use ricemath_algebras::{Signature, cd};
    for q in [[1_i32, 2, 3, 4], [0, 1, 2, 3], [2, -3, 1, 4], [0, 0, 0, 2]] {
        let v = [1_i32, -2, 3];
        let mut pure = [0_i64; 4];
        let mut result = pure;
        let integer = q.map(i64::from);
        let conjugate = [integer[0], -integer[1], -integer[2], -integer[3]];
        cd::mul(&Signature::QUATERNION, &integer, &[0, 1, -2, 3], &mut pure).unwrap();
        cd::mul(&Signature::QUATERNION, &pure, &conjugate, &mut result).unwrap();
        assert_eq!(result[0], 0);
        let norm = q.iter().map(|x| x * x).sum::<i32>();
        let actual = rotate(&q.map(f64::from), &v.map(f64::from)).unwrap();
        for (a, r) in actual.into_iter().zip(result.into_iter().skip(1)) {
            close(
                a * f64::from(norm),
                f64::from(i32::try_from(r).unwrap()),
                2e-13,
            );
        }
    }
}

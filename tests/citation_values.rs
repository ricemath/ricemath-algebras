//! Checks of the starting equations used by the citation derivations.
#[cfg(test)]
mod common;

use ricemath_algebras::fast::{octonion_mul, quaternion_mul, split_octonion_mul};
use ricemath_algebras::rotation::{
    EulerOrder, angle_between, from_axis_angle, from_euler, mean_rotation, rotate,
    rotation_from_matrix, rotation_to_matrix, slerp, to_euler,
};
use ricemath_algebras::split_complex::{split_cos, split_polar, split_sin, split_sqrt};
use ricemath_algebras::{Error, Fraction, Scalar, Signature, Surd, cd, exp_log};

type Product = fn(&[i64], &[i64], &mut [i64]) -> Result<(), Error>;

fn close(got: &[f64], want: &[f64], bound: f64) {
    assert_eq!(got.len(), want.len());
    for (&g, &w) in got.iter().zip(want) {
        assert!(common::within((g - w).abs(), bound), "{g} != {w}");
    }
}

fn derivations(module: &str, names: &[&str]) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    // Published crate packages omit the bibliography; mathematical checks still run.
    if !root
        .join("docs/bibliography/functions.d/_frame.toml")
        .is_file()
    {
        return;
    }
    let text = std::fs::read_to_string(root.join(format!("docs/methods/{module}.md"))).unwrap();
    for name in names {
        let heading = format!("## {name}\n");
        let section = text
            .split_once(&heading)
            .unwrap()
            .1
            .split("\n## ")
            .next()
            .unwrap();
        assert!(
            section.contains("**Derivation:**"),
            "missing derivation for {name}"
        );
    }
}

#[test]
fn given_doubling_halves_when_multiplied_then_the_supplied_convention_map_holds() {
    derivations("cd", &["basis_product", "basis_sign", "mul"]);
    derivations(
        "fast",
        &["quaternion_mul", "octonion_mul", "split_octonion_mul"],
    );
    // Evaluate the supplied alternative doubling directly over complex halves.
    let cm = |[a, b]: [i64; 2], [c, d]: [i64; 2]| [a * c - b * d, a * d + b * c];
    let conj = |[a, b]: [i64; 2]| [a, -b];
    for i in 0..4 {
        for j in 0..4 {
            let mut x = [0_i64; 4];
            let mut y = [0_i64; 4];
            x[i] = 1;
            y[j] = 1;
            let ((a, b), (c, d)) = (([x[0], x[1]], [x[2], x[3]]), ([y[0], y[1]], [y[2], y[3]]));
            let (ac, db, ad, cb) = (cm(a, c), cm(d, conj(b)), cm(conj(a), d), cm(c, b));
            let mapped = [ac[0] - db[0], ac[1] - db[1], ad[0] + cb[0], -ad[1] - cb[1]];
            x[3] = -x[3];
            y[3] = -y[3];
            let mut got = [0_i64; 4];
            quaternion_mul(&x, &y, &mut got).unwrap();
            assert_eq!(got, mapped);
            cd::mul(&Signature::QUATERNION, &x, &y, &mut got).unwrap();
            assert_eq!(got, mapped);
        }
    }
    let products: [(Signature, Product); 2] = [
        (Signature::OCTONION, octonion_mul::<i64>),
        (Signature::SPLIT_OCTONION, split_octonion_mul::<i64>),
    ];
    for (sig, fast) in products {
        for i in 0..8 {
            for j in 0..8 {
                let mut a = [0_i64; 8];
                let mut b = [0_i64; 8];
                a[i] = 1;
                b[j] = 1;
                let mut got = [0_i64; 8];
                fast(&a, &b, &mut got).unwrap();
                let (sign, index) = cd::basis_product(&sig, i, j).unwrap();
                assert_eq!(cd::basis_sign(sig.gammas(), i, j), sign);
                let mut want = [0_i64; 8];
                want[index] = i64::from(sign);
                assert_eq!(got, want);
            }
        }
    }
}

#[test]
fn given_a_higher_doubling_when_inverted_then_both_starting_products_are_one() {
    derivations("division", &["inverse", "inverse_exact"]);
    let sig = Signature::SEDENION;
    let mut a = [0.0_f64; 16];
    for (i, slot) in (1_i32..).zip(&mut a) {
        *slot = f64::from(i);
    }
    let mut inverse = [0.0; 16];
    ricemath_algebras::inverse(&sig, &a, &mut inverse).unwrap();
    let mut got = [0.0; 16];
    let mut one = [0.0; 16];
    one[0] = 1.0;
    for (left, right) in [(&a, &inverse), (&inverse, &a)] {
        cd::mul(&sig, left, right, &mut got).unwrap();
        close(&got, &one, 64.0 * f64::EPSILON);
    }
}

#[test]
fn given_each_vector_square_sign_when_exponentiated_then_the_series_ode_holds() {
    derivations(
        "exp_log",
        &["exp", "ln", "sin", "cos", "sinh", "cosh", "powf"],
    );
    let step = 1.0 / 65_536.0;
    for sig in [
        Signature::COMPLEX,
        Signature::SPLIT_COMPLEX,
        Signature::DUAL,
    ] {
        let vector = [0.0, 0.5];
        let mut square = [0.0; 2];
        cd::mul(&sig, &vector, &vector, &mut square).unwrap();
        close(&square, &[-cd::norm(&sig, &vector).unwrap(), 0.0], 0.0);
        let mut plus = [0.0; 2];
        let mut minus = [0.0; 2];
        let mut center = [0.0; 2];
        exp_log::exp(&sig, &[0.0, (1.0 + step) * vector[1]], &mut plus).unwrap();
        exp_log::exp(&sig, &[0.0, (1.0 - step) * vector[1]], &mut minus).unwrap();
        exp_log::exp(&sig, &vector, &mut center).unwrap();
        let derivative = [
            (plus[0] - minus[0]) / (2.0 * step),
            (plus[1] - minus[1]) / (2.0 * step),
        ];
        let mut rhs = [0.0; 2];
        cd::mul(&sig, &vector, &center, &mut rhs).unwrap();
        close(&derivative, &rhs, step * step);
        let mut log = [0.0; 2];
        exp_log::ln(&sig, &center, &mut log).unwrap();
        close(&log, &vector, 64.0 * f64::EPSILON);
    }
}

#[test]
fn given_an_axis_rotation_when_applied_then_the_sandwich_and_rodrigues_agree() {
    derivations(
        "rotation",
        &[
            "rotate",
            "rotation_to_matrix",
            "rotation_from_matrix",
            "to_axis_angle",
            "from_rotation_vector",
            "to_rotation_vector",
            "angle_between",
        ],
    );
    let angle = 0.75_f64;
    let q = from_axis_angle(&[0.0, 0.0, 1.0], angle).unwrap();
    let vector = [1.0, 2.0, 3.0];
    let want = [
        angle.cos() - 2.0 * angle.sin(),
        angle.sin() + 2.0 * angle.cos(),
        3.0,
    ];
    close(&rotate(&q, &vector).unwrap(), &want, 64.0 * f64::EPSILON);
    let mut left = [0.0; 4];
    let mut sandwich = [0.0; 4];
    cd::mul(&Signature::QUATERNION, &q, &[0.0, 1.0, 2.0, 3.0], &mut left).unwrap();
    cd::mul(
        &Signature::QUATERNION,
        &left,
        &[q[0], -q[1], -q[2], -q[3]],
        &mut sandwich,
    )
    .unwrap();
    close(&sandwich[1..], &want, 64.0 * f64::EPSILON);
    let matrix = rotation_to_matrix(&q).unwrap();
    let recovered = rotation_from_matrix(&matrix).unwrap();
    assert!(angle_between(&q, &recovered).unwrap() < 64.0 * f64::EPSILON);
}

#[test]
fn given_a_geodesic_and_euler_orders_when_evaluated_then_the_rotation_equations_hold() {
    derivations(
        "rotation",
        &["slerp", "from_euler", "to_euler", "mean_rotation"],
    );
    let identity = [1.0_f64, 0.0, 0.0, 0.0];
    let end = from_axis_angle(&[0.0, 1.0, 0.0], 1.0).unwrap();
    let halfway = slerp(&identity, &end, 0.5).unwrap();
    assert!(common::within(
        (angle_between(&identity, &halfway).unwrap() - 0.5).abs(),
        64.0 * f64::EPSILON
    ));
    let mean = mean_rotation(&[identity, end], &[1.0, 1.0]).unwrap();
    assert!(angle_between(&mean, &halfway).unwrap() < 128.0 * f64::EPSILON);
    for order in [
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
    ] {
        let q = from_euler(&[0.25, 0.5, -0.75], order).unwrap();
        let (angles, lock) = to_euler(&q, order).unwrap();
        assert!(!lock);
        let rebuilt = from_euler(&angles, order).unwrap();
        assert!(angle_between(&q, &rebuilt).unwrap() < 128.0 * f64::EPSILON);
    }
}

#[test]
fn given_repeated_euler_axes_when_the_middle_angle_is_zero_or_pi_then_lock_is_reported() {
    derivations("rotation", &["to_euler"]);
    for order in [
        EulerOrder::Xyx,
        EulerOrder::Xzx,
        EulerOrder::Yxy,
        EulerOrder::Yzy,
        EulerOrder::Zxz,
        EulerOrder::Zyz,
    ] {
        for middle in [0.0, core::f64::consts::PI] {
            let q = from_euler(&[0.25, middle, -0.75], order).unwrap();
            let (angles, lock) = to_euler(&q, order).unwrap();
            assert!(lock);
            let rebuilt = from_euler(&angles, order).unwrap();
            assert!(angle_between(&q, &rebuilt).unwrap() < 128.0 * f64::EPSILON);
        }
    }
}

#[test]
fn given_split_coordinates_when_functions_are_evaluated_then_idempotent_rules_hold() {
    derivations(
        "split_complex",
        &["split_cos", "split_sin", "split_sqrt", "split_polar"],
    );
    derivations(
        "split_quaternion",
        &["split_quaternion_to_matrix", "split_quaternion_from_matrix"],
    );
    for z in [[2.0_f64, 0.5], [1.0, 1.0], [0.0, 0.0]] {
        let root = split_sqrt(&z).unwrap();
        close(
            &[
                root[0] * root[0] + root[1] * root[1],
                2.0 * root[0] * root[1],
            ],
            &z,
            64.0 * f64::EPSILON,
        );
        let sine = split_sin(&z).unwrap();
        let cosine = split_cos(&z).unwrap();
        for sign in [-1.0, 1.0] {
            let coordinate = z[0] + sign * z[1];
            close(
                &[sine[0] + sign * sine[1], cosine[0] + sign * cosine[1]],
                &[coordinate.sin(), coordinate.cos()],
                64.0 * f64::EPSILON,
            );
        }
    }
    let z = [2.0_f64, 0.5];
    let [rho, phi] = split_polar(&z).unwrap();
    close(
        &[rho * phi.cosh(), rho * phi.sinh()],
        &z,
        64.0 * f64::EPSILON,
    );
}

#[test]
fn given_a_quadratic_number_when_inverted_then_the_conjugate_identity_holds() {
    derivations("exact", &["Surd::inverse"]);
    let number = Surd::<2>::new(Fraction::ONE, Fraction::ONE).unwrap();
    let inverse = number.inverse().unwrap();
    assert_eq!(number.checked_mul(inverse), Some(Surd::<2>::ONE));
    assert!(Surd::<2>::ZERO.inverse().is_err());
}

#[cfg(feature = "exact")]
#[test]
fn given_binary_fractions_when_rounded_then_subnormal_and_even_tie_rules_hold() {
    use ricemath_algebras::BigRatio;

    derivations("ratio", &["BigRatio::from_f64", "BigRatio::to_f64"]);
    for bits in [
        1,
        (1_u64 << 52) - 1,
        1_u64 << 52,
        1.0_f64.to_bits(),
        f64::MAX.to_bits(),
    ] {
        let x = f64::from_bits(bits);
        assert_eq!(BigRatio::from_f64(x).unwrap().to_f64().to_bits(), bits);
    }
    // Construct halfway values arithmetically; no expected fixture is typed here.
    let half_ulp = BigRatio::from_f64(f64::EPSILON / 2.0).unwrap();
    let one = BigRatio::from_i64(1);
    assert_eq!((&one + &half_ulp).to_f64().to_bits(), 1.0_f64.to_bits());
    let next = BigRatio::from_f64(f64::from_bits(1.0_f64.to_bits() + 1)).unwrap();
    assert_eq!(
        (&next + &half_ulp).to_f64().to_bits(),
        1.0_f64.to_bits() + 2
    );
    let least = BigRatio::from_f64(f64::from_bits(1)).unwrap();
    let half_least = least.quotient(&BigRatio::from_i64(2)).unwrap();
    assert_eq!(half_least.to_f64().to_bits(), 0.0_f64.to_bits());
    let negative_half = half_least.quotient(&BigRatio::from_i64(-1)).unwrap();
    assert_eq!(negative_half.to_f64().to_bits(), (-0.0_f64).to_bits());
    let maximum = BigRatio::from_f64(f64::MAX).unwrap();
    let half_ulp_at_maximum = BigRatio::from_f64(libm::ldexp(1.0, 970)).unwrap();
    assert_eq!(
        (&maximum + &half_ulp_at_maximum).to_f64().to_bits(),
        f64::INFINITY.to_bits()
    );
}

fn pseudo(seed: &mut u64) -> i64 {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    i64::try_from((*seed >> 33) % 7).unwrap_or(0) - 3
}

fn assoc(sig: &Signature, a: &[i64], b: &[i64], c: &[i64]) -> Vec<i64> {
    let n = sig.dim();
    let (mut ab, mut bc, mut l, mut r) = (vec![0; n], vec![0; n], vec![0; n], vec![0; n]);
    cd::mul(sig, a, b, &mut ab).unwrap();
    cd::mul(sig, b, c, &mut bc).unwrap();
    cd::mul(sig, &ab, c, &mut l).unwrap();
    cd::mul(sig, a, &bc, &mut r).unwrap();
    l.iter().zip(&r).map(|(x, y)| x - y).collect()
}

#[test]
fn given_each_signature_when_laws_are_polarised_then_the_basis_test_matches_random_elements() {
    use ricemath_algebras::properties::{
        is_alternative, is_associative, is_commutative, is_flexible,
    };
    derivations(
        "properties",
        &[
            "is_associative",
            "is_alternative",
            "is_commutative",
            "is_flexible",
            "is_composition",
        ],
    );
    let mut seed = 7_u64;
    for sig in [
        Signature::REAL,
        Signature::COMPLEX,
        Signature::QUATERNION,
        Signature::OCTONION,
        Signature::SEDENION,
    ] {
        let n = sig.dim();
        let (mut assoc_all, mut alt_all, mut flex_all, mut comm_all) = (true, true, true, true);
        for _ in 0..40 {
            let x: Vec<i64> = (0..n).map(|_| pseudo(&mut seed)).collect();
            let y: Vec<i64> = (0..n).map(|_| pseudo(&mut seed)).collect();
            let z: Vec<i64> = (0..n).map(|_| pseudo(&mut seed)).collect();
            assoc_all &= assoc(&sig, &x, &y, &z).iter().all(|&v| v == 0);
            alt_all &= assoc(&sig, &x, &x, &y).iter().all(|&v| v == 0)
                && assoc(&sig, &y, &x, &x).iter().all(|&v| v == 0);
            flex_all &= assoc(&sig, &x, &y, &x).iter().all(|&v| v == 0);
            let (mut xy, mut yx) = (vec![0; n], vec![0; n]);
            cd::mul(&sig, &x, &y, &mut xy).unwrap();
            cd::mul(&sig, &y, &x, &mut yx).unwrap();
            comm_all &= xy == yx;
        }
        assert_eq!(is_associative(&sig), assoc_all);
        assert_eq!(is_alternative(&sig), alt_all);
        assert_eq!(is_flexible(&sig), flex_all);
        assert_eq!(is_commutative(&sig), comm_all);
    }
}

#[test]
fn given_hurwitz_quotients_when_divided_then_remainder_norm_is_at_most_half() {
    use ricemath_algebras::integral::{
        hurwitz_div_rem_right, hurwitz_mul, hurwitz_norm, hurwitz_unit,
    };
    derivations(
        "integral",
        &[
            "hurwitz_norm",
            "hurwitz_mul",
            "hurwitz_nearest",
            "hurwitz_nearest_exact",
            "hurwitz_div_rem_left",
            "hurwitz_div_rem_right",
            "hurwitz_unit",
        ],
    );
    let mut units = Vec::new();
    for k in 0..24 {
        let u = hurwitz_unit(k).unwrap();
        assert_eq!(hurwitz_norm(&u).unwrap(), 1);
        units.push(u);
    }
    assert!(hurwitz_unit(24).is_err());
    let h = [1_i64, 1, 1, 1];
    let hh = hurwitz_mul(&h, &h).unwrap();
    assert_eq!(hh, [-1, 1, 1, 1]); // h^2 = h - 1 in doubled coordinates
    let mut seed = 11_u64;
    for round in 0..60 {
        let a = [
            2 * pseudo(&mut seed),
            2 * pseudo(&mut seed),
            2 * pseudo(&mut seed),
            2 * pseudo(&mut seed),
        ];
        let mut b = [
            pseudo(&mut seed) * 2 + 1,
            2 * pseudo(&mut seed) + 1,
            2 * pseudo(&mut seed) + 1,
            2 * pseudo(&mut seed) + 1,
        ];
        if round % 2 == 0 {
            b = [2 * pseudo(&mut seed), 2, 2 * pseudo(&mut seed), 0];
        }
        let (q, r) = hurwitz_div_rem_right(&a, &b).unwrap();
        let qb = hurwitz_mul(&q, &b).unwrap();
        for i in 0..4 {
            assert_eq!(qb[i] + r[i], a[i]);
        }
        assert!(2 * hurwitz_norm(&r).unwrap() <= hurwitz_norm(&b).unwrap());
    }
}

#[test]
fn given_n_factors_when_counted_then_the_catalan_recurrence_holds() {
    use ricemath_algebras::expression::bracketing_count;
    derivations(
        "expression",
        &[
            "bracketing_count",
            "left_bracketing",
            "right_bracketing",
            "balanced_bracketing",
            "next_bracketing",
        ],
    );
    let mut c = vec![1_u64];
    for m in 0..15 {
        let next: u64 = (0..=m).map(|i| c[i] * c[m - i]).sum();
        c.push(next);
    }
    for (m, &want) in c.iter().enumerate() {
        assert_eq!(bracketing_count(m + 1), Some(want));
    }
    assert_eq!(bracketing_count(0), None);
}

#[test]
fn given_independent_errors_when_multiplied_then_covariance_is_the_sum_of_jacobian_sandwiches() {
    use ricemath_algebras::uncertainty::{Uncertainty, mul_u};
    derivations(
        "uncertainty",
        &[
            "mul_u",
            "norm_u",
            "inverse_u",
            "div_left_u",
            "div_right_u",
            "exp_u",
            "ln_u",
            "evaluate_u",
        ],
    );
    let sig = Signature::OCTONION;
    let n = 8;
    let a: Vec<f64> = (0..8_u8).map(|i| 0.5 + 0.25 * f64::from(i)).collect();
    let b: Vec<f64> = (0..8_u8).map(|i| 1.0 - 0.125 * f64::from(i)).collect();
    let ua: Vec<f64> = (1..=8_u8).map(|i| 0.01 * f64::from(i)).collect();
    let ub: Vec<f64> = (1..=8_u8).rev().map(|i| 0.02 * f64::from(i)).collect();
    let (mut out, mut cov) = (vec![0.0; n], vec![0.0; n * n]);
    mul_u(
        &sig,
        &a,
        &Uncertainty::StdDev(&ua),
        &b,
        &Uncertainty::StdDev(&ub),
        &mut out,
        &mut cov,
    )
    .unwrap();
    // The product is bilinear, so the column k of each Jacobian is the product with a basis unit.
    let mut want = vec![0.0; n * n];
    for k in 0..n {
        let mut e = vec![0.0; n];
        e[k] = 1.0;
        let (mut ca, mut cb) = (vec![0.0; n], vec![0.0; n]);
        cd::mul(&sig, &e, &b, &mut ca).unwrap();
        cd::mul(&sig, &a, &e, &mut cb).unwrap();
        for i in 0..n {
            for j in 0..n {
                want[i * n + j] += ua[k] * ua[k] * ca[i] * ca[j] + ub[k] * ub[k] * cb[i] * cb[j];
            }
        }
    }
    close(&cov, &want, 1e-12);
}

#[test]
fn given_a_left_turn_when_the_rotation_is_perturbed_then_the_result_moves_by_e_cross_y() {
    use ricemath_algebras::rotation::rotate_u;
    derivations("rotation", &["rotate_u", "compose_u", "inverse_rotation_u"]);
    let q = [0.5_f64, 0.5, 0.5, 0.5];
    let v = [1.0_f64, 2.0, 3.0];
    let y = rotate(&q, &v).unwrap();
    let eps = 1e-6;
    let mut cq = [0.0_f64; 9];
    let mut want = [0.0_f64; 9];
    for k in 0..3 {
        let mut e = [0.0_f64; 3];
        e[k] = 1.0;
        let p = [1.0, 0.5 * eps * e[0], 0.5 * eps * e[1], 0.5 * eps * e[2]];
        let mut qp = [0.0_f64; 4];
        cd::mul(&Signature::QUATERNION, &p, &q, &mut qp).unwrap();
        let yp = rotate(&qp, &v).unwrap();
        let cross = [
            e[1] * y[2] - e[2] * y[1],
            e[2] * y[0] - e[0] * y[2],
            e[0] * y[1] - e[1] * y[0],
        ];
        let moved: Vec<f64> = (0..3).map(|i| (yp[i] - y[i]) / eps).collect();
        close(&moved, &cross, 1e-5);
        cq[k * 4] = 0.04;
        for i in 0..3 {
            for j in 0..3 {
                want[i * 3 + j] += 0.04 * cross[i] * cross[j];
            }
        }
    }
    let (_, cov) = rotate_u(&q, &cq, &v, &[0.0; 9]).unwrap();
    close(&cov, &want, 1e-12);
}

#[test]
fn given_interval_boxes_when_multiplied_then_corner_products_are_inside() {
    use ricemath_algebras::interval::{Interval, mul_interval};
    derivations(
        "interval",
        &[
            "norm_interval",
            "mul_interval",
            "inverse_interval",
            "associator_interval",
            "evaluate_interval",
            "product_all_orders_interval",
        ],
    );
    let sig = Signature::QUATERNION;
    let lo = [0.9_f64, -0.1, 0.4, -0.6];
    let hi = [1.1_f64, 0.1, 0.6, -0.4];
    let a: Vec<Interval<f64>> = lo
        .iter()
        .zip(&hi)
        .map(|(&l, &h)| Interval::new(l, h).unwrap())
        .collect();
    let mut out = vec![Interval::point(0.0_f64); 4];
    mul_interval(&sig, &a, &a, &mut out).unwrap();
    for corner in 0..16_u32 {
        let x: Vec<f64> = (0..4)
            .map(|i| if corner >> i & 1 == 1 { hi[i] } else { lo[i] })
            .collect();
        let mut p = vec![0.0; 4];
        cd::mul(&sig, &x, &x, &mut p).unwrap();
        for (iv, &v) in out.iter().zip(&p) {
            assert!(iv.lo() <= v && v <= iv.hi());
        }
    }
}

#[test]
fn given_the_octonion_table_and_zero_divisors_when_listed_then_sections_have_derivations() {
    derivations(
        "octonion_table",
        &[
            "OctonionTable::validate",
            "OctonionTable::to_crate",
            "OctonionTable::from_crate",
        ],
    );
    derivations(
        "zero_divisors",
        &[
            "annihilator_in",
            "is_zero_divisor_in",
            "annihilator_float_in",
            "is_zero_divisor_float_in",
            "annihilator_angles",
        ],
    );
    derivations(
        "matrix",
        &["annihilator", "annihilator_float", "is_zero_divisor_pair"],
    );
    derivations("interval", &["is_zero"]);
}

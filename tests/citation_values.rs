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
    if !root.join("docs/bibliography/functions.toml").is_file() {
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

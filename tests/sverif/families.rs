//! Independent added-family audit probes and explicit boundary contracts.
use super::common;
use ricemath_algebras::{Error, Fraction, Signature, integral, interval, rotation, uncertainty};
use rotation::EulerOrder;

fn orders(name: &str) -> EulerOrder {
    match name {
        "xyz" => EulerOrder::Xyz,
        "xzy" => EulerOrder::Xzy,
        "yxz" => EulerOrder::Yxz,
        "yzx" => EulerOrder::Yzx,
        "zxy" => EulerOrder::Zxy,
        "zyx" => EulerOrder::Zyx,
        "xyx" => EulerOrder::Xyx,
        "xzx" => EulerOrder::Xzx,
        "yxy" => EulerOrder::Yxy,
        "yzy" => EulerOrder::Yzy,
        "zxz" => EulerOrder::Zxz,
        "zyz" => EulerOrder::Zyz,
        _ => panic!("unknown Euler order"),
    }
}
fn input(t: &common::Table, row: &[String], col: &str) -> Vec<f64> {
    common::nums(&row[t.col(col)])
}
fn integer(x: f64) -> i64 {
    x.to_string().parse().unwrap()
}
fn check(got: &[f64], expected: &[f64]) {
    assert_eq!(got.len(), expected.len());
    for (g, e) in got.iter().zip(expected) {
        assert!(
            (g - e).abs() <= 256.0 * f64::EPSILON * e.abs().max(1.0),
            "{g} != {e}"
        );
    }
}

// Given fresh independent rows, when all added families run, then their values
// agree with exact Hamilton arithmetic, fractions and 50-digit differentiation.
#[test]
fn independent_family_values() {
    let t = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    let mut seen = std::collections::BTreeSet::new();
    for r in t.rows.iter().filter(|r| r[0] == "family") {
        let a = input(&t, r, "a");
        let b = input(&t, r, "b");
        let expected = input(&t, r, "o");
        let name = r[1].as_str();
        seen.insert(name);
        match name {
            "euler_all" => {
                let order = orders(&r[2]);
                let q = rotation::from_euler(&common::arr(&a), order).unwrap();
                check(&q, &expected);
                let (angles, lock) = rotation::to_euler(&q, order).unwrap();
                assert!(!lock);
                check(&rotation::from_euler(&angles, order).unwrap(), &q);
                let middle = if r[2].as_bytes()[0] == r[2].as_bytes()[2] {
                    0.0
                } else {
                    core::f64::consts::FRAC_PI_2
                };
                let q = rotation::from_euler(&[0.2, middle, -0.4], order).unwrap();
                let (angles, lock) = rotation::to_euler(&q, order).unwrap();
                assert!(lock);
                assert_eq!(angles[2].abs().to_bits(), 0.0_f64.to_bits());
                check(
                    &rotation::rotation_to_matrix(&rotation::from_euler(&angles, order).unwrap())
                        .unwrap(),
                    &rotation::rotation_to_matrix(&q).unwrap(),
                );
            }
            "mean_rotation" => {
                let mut q =
                    rotation::mean_rotation(&[common::arr(&a), common::arr(&b)], &[1.0, 2.0])
                        .unwrap();
                if q.iter().zip(&expected).map(|(x, y)| x * y).sum::<f64>() < 0.0 {
                    q = q.map(|x| -x);
                }
                check(&q, &expected);
                let q = rotation::mean_rotation(&[common::arr(&a)], &[1.0]).unwrap();
                check(
                    &rotation::rotation_to_matrix(&q).unwrap(),
                    &rotation::rotation_to_matrix(&common::arr(&a)).unwrap(),
                );
            }
            "hurwitz_mul" => {
                let ai: [i64; 4] = common::arr(&a.iter().map(|x| integer(*x)).collect::<Vec<_>>());
                let bi: [i64; 4] = common::arr(&b.iter().map(|x| integer(*x)).collect::<Vec<_>>());
                let got = integral::hurwitz_mul(&ai, &bi).unwrap();
                assert_eq!(
                    got.to_vec(),
                    expected.iter().map(|x| integer(*x)).collect::<Vec<_>>()
                );
                assert_eq!(
                    integral::hurwitz_norm(&got).unwrap(),
                    integral::hurwitz_norm(&ai).unwrap() * integral::hurwitz_norm(&bi).unwrap()
                );
            }
            "exact_mul" => {
                let f = |v: &[f64]| {
                    v.iter()
                        .map(|x| Fraction::new(i128::from(integer(*x)), 1).unwrap())
                        .collect::<Vec<_>>()
                };
                let mut out = [Fraction::default(); 4];
                ricemath_algebras::exact_scalar::mul_exact(
                    &Signature::QUATERNION,
                    &f(&a),
                    &f(&b),
                    &mut out,
                )
                .unwrap();
                assert_eq!(out.to_vec(), f(&expected));
            }
            "interval_mul" => {
                let f = |v: &[f64]| {
                    v.iter()
                        .map(|x| interval::Interval::new(*x - 0.125, *x + 0.125).unwrap())
                        .collect::<Vec<_>>()
                };
                let mut out = [interval::Interval::point(0.0); 4];
                interval::mul_interval(&Signature::QUATERNION, &f(&a), &f(&b), &mut out).unwrap();
                for (iv, e) in out.iter().zip(&expected) {
                    assert!(iv.contains(*e));
                }
            }
            "big_quotient" => {
                #[cfg(feature = "exact")]
                {
                    use ricemath_algebras::BigRatio;
                    let f = |v: &[f64]| {
                        BigRatio::from_decimal(
                            &integer(v[0]).to_string(),
                            &integer(v[1]).to_string(),
                        )
                        .unwrap();
                    };
                    let got = f(&a).quotient(&f(&b)).unwrap();
                    assert_eq!(got.numerator_decimal(), integer(expected[0]).to_string());
                    assert_eq!(got.denominator_decimal(), integer(expected[1]).to_string());
                }
            }
            "expression_count" => {
                assert_eq!(
                    ricemath_algebras::expression::bracketing_count(
                        a[0].to_string().parse().unwrap()
                    ),
                    Some(expected[0].to_string().parse().unwrap())
                );
            }
            _ => {
                let (mut out, mut cov) = ([0.0], [0.0]);
                let u = uncertainty::Uncertainty::Covariance(&[0.015_625]);
                let zero = uncertainty::Uncertainty::Covariance(&[0.0]);
                match name {
                    "mul_u" => {
                        uncertainty::mul_u(&Signature::REAL, &a, &u, &b, &zero, &mut out, &mut cov)
                            .unwrap();
                    }
                    "div_right_u" => uncertainty::div_right_u(
                        &Signature::REAL,
                        &a,
                        &u,
                        &b,
                        &zero,
                        &mut out,
                        &mut cov,
                    )
                    .unwrap(),
                    "div_left_u" => uncertainty::div_left_u(
                        &Signature::REAL,
                        &a,
                        &u,
                        &b,
                        &zero,
                        &mut out,
                        &mut cov,
                    )
                    .unwrap(),
                    "inverse_u" => {
                        uncertainty::inverse_u(&Signature::REAL, &a, &u, &mut out, &mut cov)
                            .unwrap();
                    }
                    "exp_u" => {
                        uncertainty::exp_u(&Signature::REAL, &a, &u, &mut out, &mut cov).unwrap();
                    }
                    "ln_u" => {
                        uncertainty::ln_u(&Signature::REAL, &a, &u, &mut out, &mut cov).unwrap();
                    }
                    "norm_u" => {
                        out[0] = uncertainty::norm_u(&Signature::REAL, &a, &u, &mut cov).unwrap();
                    }
                    _ => panic!("unknown family {name}"),
                }
                let scales = input(&t, r, "scale");
                check(&out, &expected[..1]);
                assert!(
                    (cov[0] - expected[1]).abs() <= 256.0 * f64::EPSILON * scales[1],
                    "{name}: {cov:?} {expected:?}"
                );
            }
        }
    }
    assert_eq!(seen.len(), 14);
}

// Given invalid or boundary inputs in each added family, when called, then the
// named error variant or exact zero result follows the documented contract.
#[test]
fn family_errors_and_edges() {
    assert!(matches!(
        rotation::mean_rotation::<f64>(&[], &[]),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        integral::hurwitz_count(0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        integral::hurwitz_norm(&[i64::MAX; 4]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        integral::is_integral_octonion(0, &[0; 8]),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        interval::Interval::new(f64::NAN, 0.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        interval::Interval::new(1.0, 0.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        interval::Interval::new(0.0, f64::INFINITY),
        Err(Error::InvalidInput { .. })
    ));
    let z = interval::Interval::point(0.0_f64);
    assert_eq!(z.width().to_bits(), 0.0_f64.to_bits());
    assert!(matches!(
        interval::inverse_interval(
            &Signature::REAL,
            &[interval::Interval::new(-1.0, 1.0).unwrap()],
            &mut [z]
        ),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        ricemath_algebras::exact::fraction(1, 0),
        Err(Error::InvalidInput { .. } | Error::NoValue { .. })
    ));
    let mut steps = [ricemath_algebras::expression::Step::Mul; 16];
    for text in ["(x0", "unknown"] {
        assert!(ricemath_algebras::expression::parse_expression(text, &mut steps).is_err());
    }
}

// Given bad covariance matrices, when propagation runs, then it rejects shape,
// nonfinite, asymmetric and negative variance inputs with the named variant.
#[test]
fn invalid_covariance_variants() {
    let mut out = [0.0_f64; 2];
    let mut cov = [0.0; 4];
    for bad in [
        &[1.0, 1.0, 0.0, 1.0][..],
        &[f64::NAN, 0.0, 0.0, 1.0],
        &[1.0],
        &[-1.0, 0.0, 0.0, 1.0],
    ] {
        assert!(matches!(
            uncertainty::inverse_u(
                &Signature::COMPLEX,
                &[1.0, 0.0],
                &uncertainty::Uncertainty::Covariance(bad),
                &mut out,
                &mut cov
            ),
            Err(Error::InvalidInput { .. })
        ));
    }
}

// Given advertised scratch lengths, when called with one fewer entry or the
// full length, then the boundary returns InvalidInput or succeeds (D3.24).
#[test]
fn scratch_lengths_are_sufficient_and_necessary() {
    use ricemath_algebras::{expression::Step, large, zero_divisors};
    let mut out = [0_i64; 8];
    let mut work = vec![0_i64; large::large_work_len(8)];
    let short = work.len() - 1;
    assert!(matches!(
        large::mul_large_fast(&[-1; 3], &[1; 8], &[2; 8], &mut out, &mut work[..short]),
        Err(Error::InvalidInput { .. })
    ));
    large::mul_large_fast(&[-1; 3], &[1; 8], &[2; 8], &mut out, &mut work).unwrap();
    let sig = Signature::COMPLEX;
    let mut work = vec![Fraction::default(); zero_divisors::zero_divisor_work_len(sig.levels())];
    let a = [Fraction::new(1, 1).unwrap(), Fraction::default()];
    assert!(matches!(
        zero_divisors::is_zero_divisor_in(&sig, zero_divisors::Side::Left, &a, &mut work[..3]),
        Err(Error::InvalidInput { .. })
    ));
    assert!(
        !zero_divisors::is_zero_divisor_in(&sig, zero_divisors::Side::Left, &a, &mut work).unwrap()
    );
    let steps = [Step::Input(0), Step::Input(0), Step::Mul];
    let n = uncertainty::evaluate_u_work_len(&sig, &steps, 1).unwrap();
    let mut work = vec![0.0; n];
    let u = [uncertainty::Uncertainty::StdDev(&[0.0; 2])];
    let (mut out, mut cov, mut stack) = ([0.0_f64; 2], [0.0_f64; 4], [0.0_f64; 4]);
    assert!(matches!(
        uncertainty::evaluate_u(
            &sig,
            &steps,
            &[&[1.0, 0.0]],
            &u,
            &mut stack,
            &mut work[..n - 1],
            &mut out,
            &mut cov
        ),
        Err(Error::InvalidInput { .. })
    ));
    uncertainty::evaluate_u(
        &sig,
        &steps,
        &[&[1.0, 0.0]],
        &u,
        &mut stack,
        &mut work,
        &mut out,
        &mut cov,
    )
    .unwrap();
    assert!(cov.iter().all(|v| v.to_bits() == 0));
    let q = rotation::from_euler(&[0.2, 0.4, -0.6], EulerOrder::Zyx).unwrap();
    let (inv, _) = rotation::inverse_rotation_u(&q, &[0.0; 9]).unwrap();
    let (id, cov) = rotation::compose_u(&q, &[0.0; 9], &inv, &[0.0; 9]).unwrap();
    check(&id, &[1.0, 0.0, 0.0, 0.0]);
    assert!(cov.iter().all(|v| v.to_bits() == 0));
}

// Given the repair record, when its dispositions are checked, then every
// formerly unchecked statement has evidence and the added guides resolve.
#[test]
fn repair_documentation_is_accounted_for() {
    let report = include_str!("../../docs/sverif/report.md");
    let followups = include_str!("../../docs/sverif/followups.md");
    for prefix in [
        "D2.28", "D2.29", "D2.30", "D2.31", "D2.32", "D2.33", "D2.34", "D2.35", "D3.20", "D3.21",
        "D3.22", "D3.23", "D3.24", "D3.25", "D4.26", "D4.27", "D4.28", "D4.29", "D5.15", "D5.16",
        "D6.9", "D6.10", "D6.11", "D7.9",
    ] {
        let row = report
            .lines()
            .find(|line| line.starts_with(&format!("| `{prefix}` |")))
            .unwrap();
        assert!(!row.contains("SKIPPED"), "{row}");
        assert!(followups.contains(prefix), "missing followup {prefix}");
    }
    assert!(followups.contains("F5 — repaired"));
    assert!(followups.contains("F6 — repaired"));
    let index = include_str!("../../docs/guide/index.md");
    for name in [
        "rotation",
        "integral",
        "uncertainty",
        "interval",
        "expression",
        "big",
        "large",
        "fast",
        "octonion_symmetry",
        "zero_divisors",
    ] {
        assert!(index.contains(&format!("`{name}`:")), "{name}");
    }
    for page in [
        "rotation.md",
        "methods/ratio.md",
        "expansion/algebraic-number-coefficients.md",
        "methods/integral.md",
        "methods/uncertainty.md",
        "methods/interval.md",
        "methods/expression.md",
        "methods/large.md",
        "methods/fast.md",
        "methods/octonion_symmetry.md",
        "methods/zero_divisors.md",
    ] {
        assert!(std::path::Path::new("docs").join(page).is_file(), "{page}");
    }
}

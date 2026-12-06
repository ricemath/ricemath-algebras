//! Fresh independent oracle replay and focused release audit evidence.
#[cfg(test)]
mod common;
use ricemath_algebras::{
    Error, Float, Signature, cd, division, dual, exp_log, matrix, properties, split_complex,
    split_quaternion,
};
fn call<T: Float>(name: &str, s: &Signature, a: &[Vec<T>]) -> Result<Vec<T>, Error> {
    let n = s.dim();
    match name {
        "mul" => common::binary(s, &a[0], &a[1], cd::mul::<T>),
        "div_right" => common::binary(s, &a[0], &a[1], division::div_right::<T>),
        "div_left" => common::binary(s, &a[0], &a[1], division::div_left::<T>),
        "commutator" => common::binary(s, &a[0], &a[1], division::commutator::<T>),
        "conj" => common::unary(s, &a[0], n, cd::conj::<T>),
        "inverse" => common::unary(s, &a[0], n, division::inverse::<T>),
        "exp" => common::unary(s, &a[0], n, exp_log::exp::<T>),
        "ln" => common::unary(s, &a[0], n, exp_log::ln::<T>),
        "sin" => common::unary(s, &a[0], n, exp_log::sin::<T>),
        "cos" => common::unary(s, &a[0], n, exp_log::cos::<T>),
        "sinh" => common::unary(s, &a[0], n, exp_log::sinh::<T>),
        "cosh" => common::unary(s, &a[0], n, exp_log::cosh::<T>),
        "associator" => common::ternary(s, &a[0], &a[1], &a[2], division::associator::<T>),
        "moufang_left" => common::ternary(s, &a[0], &a[1], &a[2], division::moufang_left::<T>),
        "moufang_middle" => common::ternary(s, &a[0], &a[1], &a[2], division::moufang_middle::<T>),
        "moufang_right" => common::ternary(s, &a[0], &a[1], &a[2], division::moufang_right::<T>),
        "dual_sin" => dual::dual_sin(&common::arr(&a[0])).map(|v| v.to_vec()),
        "dual_cos" => dual::dual_cos(&common::arr(&a[0])).map(|v| v.to_vec()),
        "dual_tan" => dual::dual_tan(&common::arr(&a[0])).map(|v| v.to_vec()),
        "dual_sinh" => dual::dual_sinh(&common::arr(&a[0])).map(|v| v.to_vec()),
        "dual_cosh" => dual::dual_cosh(&common::arr(&a[0])).map(|v| v.to_vec()),
        "dual_tanh" => dual::dual_tanh(&common::arr(&a[0])).map(|v| v.to_vec()),
        "dual_atan" => dual::dual_atan(&common::arr(&a[0])).map(|v| v.to_vec()),
        "dual_sqrt" => dual::dual_sqrt(&common::arr(&a[0])).map(|v| v.to_vec()),
        "dual_asin" => dual::dual_asin(&common::arr(&a[0])).map(|v| v.to_vec()),
        "dual_acos" => dual::dual_acos(&common::arr(&a[0])).map(|v| v.to_vec()),
        "dual_asinh" => dual::dual_asinh(&common::arr(&a[0])).map(|v| v.to_vec()),
        "dual_acosh" => dual::dual_acosh(&common::arr(&a[0])).map(|v| v.to_vec()),
        "dual_atanh" => dual::dual_atanh(&common::arr(&a[0])).map(|v| v.to_vec()),
        "dual_exp_m1" => dual::dual_exp_m1(&common::arr(&a[0])).map(|v| v.to_vec()),
        "dual_ln_1p" => dual::dual_ln_1p(&common::arr(&a[0])).map(|v| v.to_vec()),
        "split_polar" => split_complex::split_polar(&common::arr(&a[0])).map(|v| v.to_vec()),
        "to_null_basis" => split_complex::to_null_basis(&common::arr(&a[0])).map(|v| v.to_vec()),
        "from_null_basis" => {
            split_complex::from_null_basis(&common::arr(&a[0])).map(|v| v.to_vec())
        }
        "split_sqrt" => split_complex::split_sqrt(&common::arr(&a[0])).map(|v| v.to_vec()),
        "split_sin" => split_complex::split_sin(&common::arr(&a[0])).map(|v| v.to_vec()),
        "split_cos" => split_complex::split_cos(&common::arr(&a[0])).map(|v| v.to_vec()),
        "split_quaternion_to_matrix" => {
            split_quaternion::split_quaternion_to_matrix(&common::arr(&a[0])).map(|v| v.to_vec())
        }
        "split_quaternion_from_matrix" => {
            split_quaternion::split_quaternion_from_matrix(&common::arr(&a[0])).map(|v| v.to_vec())
        }
        "left_mul_matrix" => common::unary(s, &a[0], n * n, matrix::left_mul_matrix::<T>),
        "right_mul_matrix" => common::unary(s, &a[0], n * n, matrix::right_mul_matrix::<T>),
        "is_commutative" => Ok(vec![T::from_f64(f64::from(u8::from(
            properties::is_commutative(s),
        )))]),
        "is_associative" => Ok(vec![T::from_f64(f64::from(u8::from(
            properties::is_associative(s),
        )))]),
        "is_alternative" => Ok(vec![T::from_f64(f64::from(u8::from(
            properties::is_alternative(s),
        )))]),
        "is_flexible" => Ok(vec![T::from_f64(f64::from(u8::from(
            properties::is_flexible(s),
        )))]),
        "is_composition" => Ok(vec![T::from_f64(f64::from(u8::from(
            properties::is_composition(s),
        )))]),
        "norm" => cd::norm(s, &a[0]).map(|v| vec![v]),
        "powf" => {
            let mut out = vec![T::ZERO; n];
            exp_log::powf(s, &a[0], a[1][0], &mut out).map(|()| out)
        }
        "dual_powf" => dual::dual_powf(&common::arr(&a[0]), a[1][0]).map(|v| v.to_vec()),
        "split_from_polar" => split_complex::split_from_polar(a[0][0], a[1][0]).map(|v| v.to_vec()),
        "split_quaternion_kind" => split_quaternion::split_quaternion_kind(&common::arr(&a[0]))
            .map(|v| vec![T::from_f64(f64::from(v))]),
        "cross7" => matrix::cross7(&common::arr(&a[0]), &common::arr(&a[1])).map(|v| v.to_vec()),
        "is_zero_divisor_pair" => matrix::is_zero_divisor_pair(s, &a[0], &a[1])
            .map(|v| vec![T::from_f64(f64::from(u8::from(v)))]),
        "two_term_zero_divisors" => Ok(vec![T::from_f64(f64::from(
            u32::try_from(matrix::two_term_zero_divisors(s, &mut [])).unwrap(),
        ))]),
        "basis_product" => {
            let (sign, i) = cd::basis_product(
                s,
                a[0][0].to_f64().to_string().parse().unwrap(),
                a[1][0].to_f64().to_string().parse().unwrap(),
            )?;
            Ok(vec![
                T::from_f64(f64::from(sign)),
                T::from_f64(f64::from(u32::try_from(i).unwrap())),
            ])
        }
        _ => panic!("unknown function {name}"),
    }
}
fn fresh<T: Float>(kind: &str) {
    let table = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    let mut names = std::collections::BTreeSet::new();
    for r in table.rows.iter().filter(|r| r[0] == kind) {
        names.insert(&r[1]);
        let s = common::sig(&r[3]);
        let got = call::<T>(&r[1], &s, &common::float_args(&r[4])).unwrap();
        for source in [&r[6], &r[9]] {
            if source == "-" {
                continue;
            }
            let expected = common::nums(source);
            assert_eq!(got.len(), expected.len());
            for ((v, o), scale) in got.iter().zip(expected).zip(common::nums(&r[7])) {
                assert!(
                    common::within(
                        (v.to_f64() - o).abs(),
                        common::num(&r[8]) * common::eps::<T>() * scale
                    ),
                    "{kind}: {r:?}: {} expected {o}",
                    v.to_f64()
                );
            }
        }
    }
    assert_eq!(names.len(), 55);
}
#[test]
fn fresh_f64() {
    fresh::<f64>("f64");
}
#[test]
fn fresh_f32() {
    fresh::<f32>("f32");
}
#[test]
fn manifest_covers_every_statement() {
    let dod = include_str!("../docs/sverif/dod.md");
    let report = include_str!("../docs/sverif/report.md");
    for line in dod.lines().filter(|l| l.starts_with("| D")) {
        let id = line.split('|').nth(1).unwrap().trim();
        assert!(report.contains(&format!("| {id} |")), "missing {id}");
    }
}
// Given finite seeds, when monotone functions run, then their values increase (D4.11).
#[test]
fn monotone_real_and_dual() {
    let mut previous = [f64::NEG_INFINITY; 5];
    for k in 0..100 {
        let a = f64::from(k) / 20.0 - 2.0;
        let mut e = [0.0];
        let mut l = [0.0];
        exp_log::exp(&Signature::REAL, &[a], &mut e).unwrap();
        exp_log::ln(&Signature::REAL, &[a + 3.0], &mut l).unwrap();
        let current = [
            e[0],
            l[0],
            dual::dual_sinh(&[a, 1.0]).unwrap()[0],
            dual::dual_tanh(&[a, 1.0]).unwrap()[0],
            dual::dual_atan(&[a, 1.0]).unwrap()[0],
        ];
        for (p, c) in previous.iter().zip(current) {
            assert!(*p < c);
        }
        previous = current;
    }
}
// Given invalid and undefined inputs, when called, then both error variants display (D3.13).
#[test]
fn error_variants_display() {
    for error in [
        cd::norm(&Signature::REAL, &[f64::NAN]).unwrap_err(),
        cd::norm(&Signature::REAL, &[f64::MAX]).unwrap_err(),
    ] {
        let as_error: &dyn core::error::Error = &error;
        assert!(!as_error.to_string().is_empty());
    }
}

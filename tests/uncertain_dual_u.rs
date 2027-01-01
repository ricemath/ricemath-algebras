//! Tests of the `dual_*_u` forms: value bit for bit, standard deviation against the analytic slope.
#![cfg(test)]

#[cfg(test)]
mod common;

use num_core::measured::Measured;
use ricemath_algebras::{dual, uncertain};

fn rel(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * b.abs().max(1e-12)
}

#[test]
fn dual_sin_u_matches_the_analytic_slope() {
    let a = 0.5_f64;
    let b = 1.5_f64;
    let (sa, sb) = (0.01_f64, 0.02_f64);
    let d = a.cos();
    let r = uncertain::dual_sin_u(&[Measured::new(a, sa).unwrap(), Measured::exact(b)]).unwrap();
    let plain = dual::dual_sin(&[a, b]).unwrap();
    assert_eq!(r[0].value.to_bits(), plain[0].to_bits());
    assert_eq!(r[1].value.to_bits(), plain[1].to_bits());
    assert!(
        rel(r[0].std_dev, d.abs() * sa),
        "{} {}",
        r[0].std_dev,
        d.abs() * sa
    );
    let r = uncertain::dual_sin_u(&[Measured::exact(a), Measured::new(b, sb).unwrap()]).unwrap();
    assert!(
        rel(r[1].std_dev, d.abs() * sb),
        "{} {}",
        r[1].std_dev,
        d.abs() * sb
    );
}

#[test]
fn dual_cos_u_matches_the_analytic_slope() {
    let a = 0.5_f64;
    let b = 1.5_f64;
    let (sa, sb) = (0.01_f64, 0.02_f64);
    let d = -a.sin();
    let r = uncertain::dual_cos_u(&[Measured::new(a, sa).unwrap(), Measured::exact(b)]).unwrap();
    let plain = dual::dual_cos(&[a, b]).unwrap();
    assert_eq!(r[0].value.to_bits(), plain[0].to_bits());
    assert_eq!(r[1].value.to_bits(), plain[1].to_bits());
    assert!(
        rel(r[0].std_dev, d.abs() * sa),
        "{} {}",
        r[0].std_dev,
        d.abs() * sa
    );
    let r = uncertain::dual_cos_u(&[Measured::exact(a), Measured::new(b, sb).unwrap()]).unwrap();
    assert!(
        rel(r[1].std_dev, d.abs() * sb),
        "{} {}",
        r[1].std_dev,
        d.abs() * sb
    );
}

#[test]
fn dual_sinh_u_matches_the_analytic_slope() {
    let a = 0.5_f64;
    let b = 1.5_f64;
    let (sa, sb) = (0.01_f64, 0.02_f64);
    let d = a.cosh();
    let r = uncertain::dual_sinh_u(&[Measured::new(a, sa).unwrap(), Measured::exact(b)]).unwrap();
    let plain = dual::dual_sinh(&[a, b]).unwrap();
    assert_eq!(r[0].value.to_bits(), plain[0].to_bits());
    assert_eq!(r[1].value.to_bits(), plain[1].to_bits());
    assert!(
        rel(r[0].std_dev, d.abs() * sa),
        "{} {}",
        r[0].std_dev,
        d.abs() * sa
    );
    let r = uncertain::dual_sinh_u(&[Measured::exact(a), Measured::new(b, sb).unwrap()]).unwrap();
    assert!(
        rel(r[1].std_dev, d.abs() * sb),
        "{} {}",
        r[1].std_dev,
        d.abs() * sb
    );
}

#[test]
fn dual_cosh_u_matches_the_analytic_slope() {
    let a = 0.5_f64;
    let b = 1.5_f64;
    let (sa, sb) = (0.01_f64, 0.02_f64);
    let d = a.sinh();
    let r = uncertain::dual_cosh_u(&[Measured::new(a, sa).unwrap(), Measured::exact(b)]).unwrap();
    let plain = dual::dual_cosh(&[a, b]).unwrap();
    assert_eq!(r[0].value.to_bits(), plain[0].to_bits());
    assert_eq!(r[1].value.to_bits(), plain[1].to_bits());
    assert!(
        rel(r[0].std_dev, d.abs() * sa),
        "{} {}",
        r[0].std_dev,
        d.abs() * sa
    );
    let r = uncertain::dual_cosh_u(&[Measured::exact(a), Measured::new(b, sb).unwrap()]).unwrap();
    assert!(
        rel(r[1].std_dev, d.abs() * sb),
        "{} {}",
        r[1].std_dev,
        d.abs() * sb
    );
}

#[test]
fn dual_atan_u_matches_the_analytic_slope() {
    let a = 0.5_f64;
    let b = 1.5_f64;
    let (sa, sb) = (0.01_f64, 0.02_f64);
    let d = 1.0 / (1.0 + a * a);
    let r = uncertain::dual_atan_u(&[Measured::new(a, sa).unwrap(), Measured::exact(b)]).unwrap();
    let plain = dual::dual_atan(&[a, b]).unwrap();
    assert_eq!(r[0].value.to_bits(), plain[0].to_bits());
    assert_eq!(r[1].value.to_bits(), plain[1].to_bits());
    assert!(
        rel(r[0].std_dev, d.abs() * sa),
        "{} {}",
        r[0].std_dev,
        d.abs() * sa
    );
    let r = uncertain::dual_atan_u(&[Measured::exact(a), Measured::new(b, sb).unwrap()]).unwrap();
    assert!(
        rel(r[1].std_dev, d.abs() * sb),
        "{} {}",
        r[1].std_dev,
        d.abs() * sb
    );
}

#[test]
fn dual_sqrt_u_matches_the_analytic_slope() {
    let a = 2.0_f64;
    let b = 1.5_f64;
    let (sa, sb) = (0.01_f64, 0.02_f64);
    let d = 0.5 / a.sqrt();
    let r = uncertain::dual_sqrt_u(&[Measured::new(a, sa).unwrap(), Measured::exact(b)]).unwrap();
    let plain = dual::dual_sqrt(&[a, b]).unwrap();
    assert_eq!(r[0].value.to_bits(), plain[0].to_bits());
    assert_eq!(r[1].value.to_bits(), plain[1].to_bits());
    assert!(
        rel(r[0].std_dev, d.abs() * sa),
        "{} {}",
        r[0].std_dev,
        d.abs() * sa
    );
    let r = uncertain::dual_sqrt_u(&[Measured::exact(a), Measured::new(b, sb).unwrap()]).unwrap();
    assert!(
        rel(r[1].std_dev, d.abs() * sb),
        "{} {}",
        r[1].std_dev,
        d.abs() * sb
    );
}

#[test]
fn dual_asin_u_matches_the_analytic_slope() {
    let a = 0.5_f64;
    let b = 1.5_f64;
    let (sa, sb) = (0.01_f64, 0.02_f64);
    let d = 1.0 / (1.0 - a * a).sqrt();
    let r = uncertain::dual_asin_u(&[Measured::new(a, sa).unwrap(), Measured::exact(b)]).unwrap();
    let plain = dual::dual_asin(&[a, b]).unwrap();
    assert_eq!(r[0].value.to_bits(), plain[0].to_bits());
    assert_eq!(r[1].value.to_bits(), plain[1].to_bits());
    assert!(
        rel(r[0].std_dev, d.abs() * sa),
        "{} {}",
        r[0].std_dev,
        d.abs() * sa
    );
    let r = uncertain::dual_asin_u(&[Measured::exact(a), Measured::new(b, sb).unwrap()]).unwrap();
    assert!(
        rel(r[1].std_dev, d.abs() * sb),
        "{} {}",
        r[1].std_dev,
        d.abs() * sb
    );
}

#[test]
fn dual_acos_u_matches_the_analytic_slope() {
    let a = 0.5_f64;
    let b = 1.5_f64;
    let (sa, sb) = (0.01_f64, 0.02_f64);
    let d = -1.0 / (1.0 - a * a).sqrt();
    let r = uncertain::dual_acos_u(&[Measured::new(a, sa).unwrap(), Measured::exact(b)]).unwrap();
    let plain = dual::dual_acos(&[a, b]).unwrap();
    assert_eq!(r[0].value.to_bits(), plain[0].to_bits());
    assert_eq!(r[1].value.to_bits(), plain[1].to_bits());
    assert!(
        rel(r[0].std_dev, d.abs() * sa),
        "{} {}",
        r[0].std_dev,
        d.abs() * sa
    );
    let r = uncertain::dual_acos_u(&[Measured::exact(a), Measured::new(b, sb).unwrap()]).unwrap();
    assert!(
        rel(r[1].std_dev, d.abs() * sb),
        "{} {}",
        r[1].std_dev,
        d.abs() * sb
    );
}

#[test]
fn dual_asinh_u_matches_the_analytic_slope() {
    let a = 0.5_f64;
    let b = 1.5_f64;
    let (sa, sb) = (0.01_f64, 0.02_f64);
    let d = 1.0 / (1.0 + a * a).sqrt();
    let r = uncertain::dual_asinh_u(&[Measured::new(a, sa).unwrap(), Measured::exact(b)]).unwrap();
    let plain = dual::dual_asinh(&[a, b]).unwrap();
    assert_eq!(r[0].value.to_bits(), plain[0].to_bits());
    assert_eq!(r[1].value.to_bits(), plain[1].to_bits());
    assert!(
        rel(r[0].std_dev, d.abs() * sa),
        "{} {}",
        r[0].std_dev,
        d.abs() * sa
    );
    let r = uncertain::dual_asinh_u(&[Measured::exact(a), Measured::new(b, sb).unwrap()]).unwrap();
    assert!(
        rel(r[1].std_dev, d.abs() * sb),
        "{} {}",
        r[1].std_dev,
        d.abs() * sb
    );
}

#[test]
fn dual_acosh_u_matches_the_analytic_slope() {
    let a = 2.0_f64;
    let b = 1.5_f64;
    let (sa, sb) = (0.01_f64, 0.02_f64);
    let d = 1.0 / (a * a - 1.0).sqrt();
    let r = uncertain::dual_acosh_u(&[Measured::new(a, sa).unwrap(), Measured::exact(b)]).unwrap();
    let plain = dual::dual_acosh(&[a, b]).unwrap();
    assert_eq!(r[0].value.to_bits(), plain[0].to_bits());
    assert_eq!(r[1].value.to_bits(), plain[1].to_bits());
    assert!(
        rel(r[0].std_dev, d.abs() * sa),
        "{} {}",
        r[0].std_dev,
        d.abs() * sa
    );
    let r = uncertain::dual_acosh_u(&[Measured::exact(a), Measured::new(b, sb).unwrap()]).unwrap();
    assert!(
        rel(r[1].std_dev, d.abs() * sb),
        "{} {}",
        r[1].std_dev,
        d.abs() * sb
    );
}

#[test]
fn dual_atanh_u_matches_the_analytic_slope() {
    let a = 0.5_f64;
    let b = 1.5_f64;
    let (sa, sb) = (0.01_f64, 0.02_f64);
    let d = 1.0 / (1.0 - a * a);
    let r = uncertain::dual_atanh_u(&[Measured::new(a, sa).unwrap(), Measured::exact(b)]).unwrap();
    let plain = dual::dual_atanh(&[a, b]).unwrap();
    assert_eq!(r[0].value.to_bits(), plain[0].to_bits());
    assert_eq!(r[1].value.to_bits(), plain[1].to_bits());
    assert!(
        rel(r[0].std_dev, d.abs() * sa),
        "{} {}",
        r[0].std_dev,
        d.abs() * sa
    );
    let r = uncertain::dual_atanh_u(&[Measured::exact(a), Measured::new(b, sb).unwrap()]).unwrap();
    assert!(
        rel(r[1].std_dev, d.abs() * sb),
        "{} {}",
        r[1].std_dev,
        d.abs() * sb
    );
}

#[test]
fn dual_exp_m1_u_matches_the_analytic_slope() {
    let a = 0.5_f64;
    let b = 1.5_f64;
    let (sa, sb) = (0.01_f64, 0.02_f64);
    let d = a.exp();
    let r = uncertain::dual_exp_m1_u(&[Measured::new(a, sa).unwrap(), Measured::exact(b)]).unwrap();
    let plain = dual::dual_exp_m1(&[a, b]).unwrap();
    assert_eq!(r[0].value.to_bits(), plain[0].to_bits());
    assert_eq!(r[1].value.to_bits(), plain[1].to_bits());
    assert!(
        rel(r[0].std_dev, d.abs() * sa),
        "{} {}",
        r[0].std_dev,
        d.abs() * sa
    );
    let r = uncertain::dual_exp_m1_u(&[Measured::exact(a), Measured::new(b, sb).unwrap()]).unwrap();
    assert!(
        rel(r[1].std_dev, d.abs() * sb),
        "{} {}",
        r[1].std_dev,
        d.abs() * sb
    );
}

#[test]
fn dual_ln_1p_u_matches_the_analytic_slope() {
    let a = 0.5_f64;
    let b = 1.5_f64;
    let (sa, sb) = (0.01_f64, 0.02_f64);
    let d = 1.0 / (1.0 + a);
    let r = uncertain::dual_ln_1p_u(&[Measured::new(a, sa).unwrap(), Measured::exact(b)]).unwrap();
    let plain = dual::dual_ln_1p(&[a, b]).unwrap();
    assert_eq!(r[0].value.to_bits(), plain[0].to_bits());
    assert_eq!(r[1].value.to_bits(), plain[1].to_bits());
    assert!(
        rel(r[0].std_dev, d.abs() * sa),
        "{} {}",
        r[0].std_dev,
        d.abs() * sa
    );
    let r = uncertain::dual_ln_1p_u(&[Measured::exact(a), Measured::new(b, sb).unwrap()]).unwrap();
    assert!(
        rel(r[1].std_dev, d.abs() * sb),
        "{} {}",
        r[1].std_dev,
        d.abs() * sb
    );
}

#[test]
fn conj_u_keeps_the_standard_deviations_and_flips_the_sign() {
    use num_core::measured::Uncertain;
    let a = [
        Measured::new(2.0, 0.1).unwrap(),
        Measured::new(0.5, 0.2).unwrap(),
    ];
    let mut out = [Uncertain {
        value: 0.0,
        std_dev: 0.0,
        warning: None,
    }; 2];
    uncertain::conj_u(&ricemath_algebras::Signature::COMPLEX, &a, &mut out).unwrap();
    assert_eq!(out[0].value.to_bits(), 2.0_f64.to_bits());
    assert_eq!(out[1].value.to_bits(), (-0.5_f64).to_bits());
    assert_eq!(out[0].std_dev, 0.1);
    assert_eq!(out[1].std_dev, 0.2);
    let mut short = [out[0]; 1];
    assert!(uncertain::conj_u(&ricemath_algebras::Signature::COMPLEX, &a, &mut short).is_err());
}

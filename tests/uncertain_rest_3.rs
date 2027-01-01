//! Analytic checks for the measured forms of the remaining dual and large functions.
#![cfg(test)]

#[cfg(test)]
mod common;

use num_core::measured::{Measured, Uncertain};
use ricemath_algebras::{dual, large, uncertain};

fn measured(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn dual_tangents_match_analytic_derivatives_and_plain_bits() {
    for a in [-2.0_f64, -0.5, 0.0, 0.5, 2.0] {
        for b in [-1.5_f64, 0.0, 1.5] {
            for (sa, sb) in [(0.01, 0.02), (0.0, 0.02), (0.01, 0.0), (0.0, 0.0)] {
                let x = [measured(a, sa), measured(b, sb)];
                for hyperbolic in [false, true] {
                    let (r, plain, d, dd) = if hyperbolic {
                        let d = 1.0 / a.cosh().powi(2);
                        (
                            uncertain::dual_tanh_u(&x).unwrap(),
                            dual::dual_tanh(&[a, b]).unwrap(),
                            d,
                            -2.0 * a.tanh() * d,
                        )
                    } else {
                        let d = 1.0 + a.tan().powi(2);
                        (
                            uncertain::dual_tan_u(&x).unwrap(),
                            dual::dual_tan(&[a, b]).unwrap(),
                            d,
                            2.0 * a.tan() * d,
                        )
                    };
                    let expected = [(d * sa).abs(), (b * dd * sa).hypot(d * sb)];
                    for ((got, value), std_dev) in r.iter().zip(plain).zip(expected) {
                        assert_eq!(got.value.to_bits(), value.to_bits());
                        assert!(
                            (got.std_dev - std_dev).abs()
                                <= 1e-6 * std_dev.abs().max(f64::MIN_POSITIVE),
                            "{got:?} {std_dev}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn dual_tangents_preserve_plain_errors_and_large_tanh_slope() {
    let x = [Measured::exact(f64::NAN), Measured::exact(1.0)];
    assert!(uncertain::dual_tan_u(&x).is_err());
    assert!(uncertain::dual_tanh_u(&x).is_err());
    let x = [measured(30.0, 0.01), measured(1.0, 0.02)];
    let r = uncertain::dual_tanh_u(&x).unwrap();
    assert!(r[0].std_dev > 0.0);
    let d = 1.0 / 30.0_f64.cosh().powi(2);
    assert!((r[0].std_dev / (d * 0.01) - 1.0).abs() <= 1e-6);
}

#[test]
fn large_forms_match_plain_bits_and_analytic_derivatives() {
    for gammas in [vec![-1_i8; 1], vec![1; 3], vec![-1; 7], vec![1; 12]] {
        let n = 1_usize << gammas.len();
        let a: Vec<_> = (0..n)
            .map(|i| measured(if i % 2 == 0 { 0.5 } else { -1.0 }, 0.01))
            .collect();
        let values: Vec<_> = a.iter().map(Measured::value).collect();
        let mut work = vec![42.0; n + 1];
        let r = uncertain::norm_large_u(&gammas, &a, &mut work).unwrap();
        assert_eq!(
            r.value.to_bits(),
            large::norm_large(&gammas, &values).unwrap().to_bits()
        );
        let expected = a
            .iter()
            .map(|m| (2.0 * m.value() * m.std_dev()).powi(2))
            .sum::<f64>()
            .sqrt();
        assert!((r.std_dev / expected - 1.0).abs() <= 1e-6);
        assert_eq!(work[n].to_bits(), 42.0_f64.to_bits());
        let sentinel = Uncertain {
            value: 42.0,
            std_dev: 42.0,
            warning: None,
        };
        let mut out = vec![sentinel; n + 1];
        let mut conj_work = vec![42.0; 2 * n + 1];
        uncertain::conj_large_u(&gammas, &a, &mut out, &mut conj_work).unwrap();
        assert_eq!(conj_work[2 * n].to_bits(), 42.0_f64.to_bits());
        let mut plain = vec![0.0; n];
        large::conj_large(&gammas, &values, &mut plain).unwrap();
        for ((r, v), m) in out.iter().zip(plain).zip(&a) {
            assert_eq!(r.value.to_bits(), v.to_bits());
            assert_eq!(r.std_dev.to_bits(), m.std_dev().to_bits());
        }
        assert_eq!(out[n].value.to_bits(), sentinel.value.to_bits());
    }
}

#[test]
fn large_forms_reject_short_buffers_bad_signatures_and_nonfinite_inputs() {
    let a = [measured(1.0, 0.01); 2];
    let mut work = [0.0; 2];
    let mut out = [Uncertain {
        value: 0.0,
        std_dev: 0.0,
        warning: None,
    }; 2];
    assert!(uncertain::norm_large_u(&[0], &a, &mut work).is_err());
    assert!(uncertain::norm_large_u(&[-1], &a[..1], &mut work).is_err());
    assert!(uncertain::norm_large_u(&[-1], &a, &mut work[..1]).is_err());
    assert!(uncertain::conj_large_u(&[-1], &a, &mut out[..1], &mut work).is_err());
    assert!(uncertain::conj_large_u(&[-1], &a, &mut out, &mut work[..1]).is_err());
    let bad = [Measured::exact(f64::INFINITY); 2];
    assert!(uncertain::norm_large_u(&[-1], &bad, &mut work).is_err());
    assert!(uncertain::conj_large_u(&[-1], &bad, &mut out, &mut work).is_err());
}

#[test]
fn propagation_overflow_is_an_error_and_zero_norm_has_zero_first_order_deviation() {
    let huge = [measured(1.0, f64::MAX); 2];
    assert!(uncertain::dual_tan_u(&huge).is_err());
    assert!(uncertain::norm_large_u(&[-1], &huge, &mut [0.0; 2]).is_err());
    let zero = [measured(0.0, 0.01); 2];
    let r = uncertain::norm_large_u(&[-1], &zero, &mut [0.0; 2]).unwrap();
    assert_eq!(r.value.to_bits(), 0.0_f64.to_bits());
    assert_eq!(r.std_dev.to_bits(), 0.0_f64.to_bits());
    let exact = [Measured::exact(-0.0); 2];
    let mut out = [Uncertain {
        value: 0.0,
        std_dev: 0.0,
        warning: None,
    }; 2];
    uncertain::conj_large_u(&[-1], &exact, &mut out, &mut [0.0; 4]).unwrap();
    assert_eq!(out[0].value.to_bits(), (-0.0_f64).to_bits());
    assert_eq!(out[1].value.to_bits(), 0.0_f64.to_bits());
    assert!(out.iter().all(|r| r.std_dev.to_bits() == 0.0_f64.to_bits()));
}

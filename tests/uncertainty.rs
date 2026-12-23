//! Tests of the standard-uncertainty functions (`*_u`): zero input uncertainty, Monte Carlo
//! agreement with a fixed seed, the `x * conj(x)` identity, covariance input and bad `std_dev`.

use ricemath_algebras::expression::Step;
use ricemath_algebras::uncertainty::{
    Uncertainty, div_left_u, div_right_u, evaluate_u, evaluate_u_work_len, exp_u, inverse_u, ln_u,
    mul_u, norm_u, std_devs,
};
use ricemath_algebras::{Error, Signature, cd, division, exp_log};

const Q: Signature = Signature::QUATERNION;
const SIGMA: f64 = 1e-3;

struct Rng(u64);

impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(self.0 >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    }

    fn normal(&mut self) -> f64 {
        let (u, v) = (self.uniform(), self.uniform());
        (-2.0 * u.ln()).sqrt() * (2.0 * core::f64::consts::PI * v).cos()
    }
}

/// The sample covariance of `f` over inputs `xs` perturbed with `SIGMA` each.
fn monte_carlo<F: Fn(&[Vec<f64>]) -> Vec<f64>>(xs: &[Vec<f64>], f: F) -> Vec<f64> {
    let samples = 40_000;
    let mut rng = Rng(12345);
    let mut outs: Vec<Vec<f64>> = Vec::new();
    for _ in 0..samples {
        let p: Vec<Vec<f64>> = xs
            .iter()
            .map(|x| x.iter().map(|v| v + SIGMA * rng.normal()).collect())
            .collect();
        outs.push(f(&p));
    }
    let m = outs.first().map_or(0, Vec::len);
    let mut mean = vec![0.0; m];
    for o in &outs {
        for (s, v) in mean.iter_mut().zip(o) {
            *s += v / f64::from(samples);
        }
    }
    let mut cov = vec![0.0; m * m];
    for o in &outs {
        for i in 0..m {
            for j in 0..m {
                cov[i * m + j] += (o[i] - mean[i]) * (o[j] - mean[j]) / f64::from(samples - 1);
            }
        }
    }
    cov
}

/// Entries agree within the sampling error: 6 percent of the largest diagonal entry (the
/// relative sd of a variance estimate from 40000 samples is 0.7 percent).
fn agree(cov: &[f64], mc: &[f64], n: usize) {
    let top = (0..n).map(|i| cov[i * n + i]).fold(0.0_f64, f64::max);
    for i in 0..n {
        for j in 0..n {
            let (a, b) = (cov[i * n + j], mc[i * n + j]);
            assert!(
                (a - b).abs() <= 0.06 * top,
                "entry {i},{j}: first order {a:e}, Monte Carlo {b:e}"
            );
        }
    }
}

const A: [f64; 4] = [1.2, -0.7, 0.4, 0.9];
const B: [f64; 4] = [0.5, 1.1, -0.8, 0.3];
const S: [f64; 4] = [SIGMA; 4];

fn sd() -> Uncertainty<'static, f64> {
    Uncertainty::StdDev(&S)
}

type Two = fn(&Signature, &[f64], &[f64], &mut [f64]) -> Result<(), Error>;
type One = fn(&Signature, &[f64], &mut [f64]) -> Result<(), Error>;

fn two(f: Two) -> impl Fn(&[Vec<f64>]) -> Vec<f64> {
    move |p| {
        let mut o = [0.0; 4];
        f(&Q, &p[0], &p[1], &mut o).unwrap();
        o.to_vec()
    }
}

fn one(f: One) -> impl Fn(&[Vec<f64>]) -> Vec<f64> {
    move |p| {
        let mut o = [0.0; 4];
        f(&Q, &p[0], &mut o).unwrap();
        o.to_vec()
    }
}

#[test]
fn product_and_quotients_match_monte_carlo() {
    let (mut out, mut cov) = ([0.0; 4], [0.0; 16]);
    let ab = [A.to_vec(), B.to_vec()];
    mul_u(&Q, &A, &sd(), &B, &sd(), &mut out, &mut cov).unwrap();
    agree(&cov, &monte_carlo(&ab, two(cd::mul::<f64>)), 4);
    div_right_u(&Q, &A, &sd(), &B, &sd(), &mut out, &mut cov).unwrap();
    agree(&cov, &monte_carlo(&ab, two(division::div_right::<f64>)), 4);
    div_left_u(&Q, &A, &sd(), &B, &sd(), &mut out, &mut cov).unwrap();
    agree(&cov, &monte_carlo(&ab, two(division::div_left::<f64>)), 4);
}

#[test]
fn inverse_norm_exp_ln_match_monte_carlo() {
    let (mut out, mut cov) = ([0.0; 4], [0.0; 16]);
    let a = [A.to_vec()];
    inverse_u(&Q, &A, &sd(), &mut out, &mut cov).unwrap();
    agree(&cov, &monte_carlo(&a, one(division::inverse::<f64>)), 4);
    exp_u(&Q, &A, &sd(), &mut out, &mut cov).unwrap();
    agree(&cov, &monte_carlo(&a, one(exp_log::exp::<f64>)), 4);
    ln_u(&Q, &A, &sd(), &mut out, &mut cov).unwrap();
    agree(&cov, &monte_carlo(&a, one(exp_log::ln::<f64>)), 4);
    let value = norm_u(&Q, &A, &sd(), &mut cov).unwrap();
    assert_eq!(value.to_bits(), cd::norm(&Q, &A).unwrap().to_bits());
    let mc = monte_carlo(&a, |p| vec![cd::norm(&Q, &p[0]).unwrap()]);
    agree(&cov[..1], &mc, 1);
}

#[test]
fn value_part_has_the_bits_of_the_plain_function() {
    let (mut out, mut cov, mut plain) = ([0.0; 4], [0.0; 16], [0.0; 4]);
    mul_u(&Q, &A, &sd(), &B, &sd(), &mut out, &mut cov).unwrap();
    cd::mul(&Q, &A, &B, &mut plain).unwrap();
    assert!(
        out.iter()
            .zip(&plain)
            .all(|(x, y)| x.to_bits() == y.to_bits())
    );
    exp_u(&Q, &A, &sd(), &mut out, &mut cov).unwrap();
    exp_log::exp(&Q, &A, &mut plain).unwrap();
    assert!(
        out.iter()
            .zip(&plain)
            .all(|(x, y)| x.to_bits() == y.to_bits())
    );
}

#[test]
fn x_times_conj_x_has_no_imaginary_uncertainty() {
    let steps = [Step::Input(0), Step::Input(0), Step::Conj, Step::Mul];
    let mut stack = [0.0_f64; 8];
    let mut work = vec![0.0_f64; evaluate_u_work_len(&Q, &steps, 1).unwrap()];
    let (mut out, mut cov) = ([0.0; 4], [0.0; 16]);
    let u = [sd()];
    evaluate_u(
        &Q,
        &steps,
        &[&A],
        &u,
        &mut stack,
        &mut work,
        &mut out,
        &mut cov,
    )
    .unwrap();
    let mut sig = [0.0; 4];
    std_devs(&cov, 4, &mut sig).unwrap();
    for s in &sig[1..] {
        assert!(*s < 1e-15, "imaginary uncertainty {s:e}");
    }
    // The real part is the norm: the variance of norm_u.
    let mut nc = [0.0; 1];
    norm_u(&Q, &A, &sd(), &mut nc).unwrap();
    assert!((cov[0] - nc[0]).abs() <= 1e-12 * nc[0]);
}

#[test]
fn expression_matches_monte_carlo() {
    // (x0 x1) inverse(x0) - x1: x0 occurs twice and is one variable.
    let steps = [
        Step::Input(0),
        Step::Input(1),
        Step::Mul,
        Step::Input(0),
        Step::Inv,
        Step::Mul,
        Step::Input(1),
        Step::Sub,
    ];
    let mut stack = [0.0_f64; 16];
    let mut work = vec![0.0_f64; evaluate_u_work_len(&Q, &steps, 2).unwrap()];
    let (mut out, mut cov) = ([0.0; 4], [0.0; 16]);
    let u = [sd(), sd()];
    evaluate_u(
        &Q,
        &steps,
        &[&A, &B],
        &u,
        &mut stack,
        &mut work,
        &mut out,
        &mut cov,
    )
    .unwrap();
    let mc = monte_carlo(&[A.to_vec(), B.to_vec()], |p| {
        let (mut t, mut i, mut o) = ([0.0; 4], [0.0; 4], [0.0; 4]);
        cd::mul(&Q, &p[0], &p[1], &mut t).unwrap();
        division::inverse(&Q, &p[0], &mut i).unwrap();
        cd::mul(&Q, &t, &i, &mut o).unwrap();
        o.iter().zip(&p[1]).map(|(x, y)| x - y).collect()
    });
    agree(&cov, &mc, 4);
}

#[test]
fn zero_std_dev_gives_zero_uncertainty() {
    let zeros = [0.0; 4];
    let z = Uncertainty::StdDev(&zeros);
    let (mut out, mut cov) = ([0.0; 4], [1.0; 16]);
    mul_u(&Q, &A, &z, &B, &z, &mut out, &mut cov).unwrap();
    assert!(cov.iter().all(|v| v.to_bits() == 0));
    for f in [inverse_u, exp_u, ln_u] {
        cov = [1.0; 16];
        f(&Q, &A, &z, &mut out, &mut cov).unwrap();
        assert!(cov.iter().all(|v| v.to_bits() == 0));
    }
    for f in [div_right_u, div_left_u] {
        cov = [1.0; 16];
        f(&Q, &A, &z, &B, &z, &mut out, &mut cov).unwrap();
        assert!(cov.iter().all(|v| v.to_bits() == 0));
    }
    cov = [1.0; 16];
    norm_u(&Q, &A, &z, &mut cov).unwrap();
    assert_eq!(cov[0].to_bits(), 0);
}

#[test]
fn covariance_form_equals_std_dev_form() {
    let mut full = [0.0; 16];
    for i in 0..4 {
        full[i * 5] = SIGMA * SIGMA;
    }
    let (mut o1, mut c1, mut o2, mut c2) = ([0.0; 4], [0.0; 16], [0.0; 4], [0.0; 16]);
    mul_u(&Q, &A, &sd(), &B, &sd(), &mut o1, &mut c1).unwrap();
    let u = Uncertainty::Covariance(&full);
    mul_u(&Q, &A, &u, &B, &u, &mut o2, &mut c2).unwrap();
    for (x, y) in c1.iter().zip(&c2) {
        assert!((x - y).abs() <= 1e-12 * x.abs().max(1e-12));
    }
}

#[test]
fn bad_std_dev_names_std_dev() {
    let (mut out, mut cov) = ([0.0; 4], [0.0; 16]);
    for bad in [
        [-1.0, 0.0, 0.0, 0.0],
        [f64::NAN, 0.0, 0.0, 0.0],
        [f64::INFINITY, 0.0, 0.0, 0.0],
    ] {
        let u = Uncertainty::StdDev(&bad);
        let e = inverse_u(&Q, &A, &u, &mut out, &mut cov).unwrap_err();
        assert!(
            matches!(
                e,
                Error::InvalidInput {
                    name: "std_dev",
                    ..
                }
            ),
            "{e}"
        );
    }
    let asym = [
        1.0, 0.5, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    let u = Uncertainty::Covariance(&asym);
    let e = mul_u(&Q, &A, &u, &B, &sd(), &mut out, &mut cov);
    assert!(matches!(
        e,
        Err(Error::InvalidInput {
            name: "std_dev",
            ..
        })
    ));
}

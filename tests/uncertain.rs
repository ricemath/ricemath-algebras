//! Tests of the forms with a standard deviation in `uncertain`: analytic derivatives, a fixed-seed
//! Monte Carlo run, the value bit for bit, and the errors.

use num_core::measured::Measured;
use ricemath_algebras::uncertain::{
    UError, dual_powf_u, from_axis_angle_u, slerp_u, split_from_polar_u,
};
use ricemath_algebras::{Error, dual, rotation, split_complex};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

fn rel(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * b.abs().max(1e-12)
}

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

#[test]
fn split_from_polar_u_matches_the_analytic_derivative_and_the_value() {
    let (rho, phi, sr, sp) = (2.0_f64, 0.5_f64, 0.01_f64, 0.02_f64);
    let r = split_from_polar_u(m(rho, sr), m(phi, sp)).unwrap();
    let plain = split_complex::split_from_polar(rho, phi).unwrap();
    assert_eq!(r[0].value.to_bits(), plain[0].to_bits());
    assert_eq!(r[1].value.to_bits(), plain[1].to_bits());
    let s0 = ((phi.cosh() * sr).powi(2) + (rho * phi.sinh() * sp).powi(2)).sqrt();
    let s1 = ((phi.sinh() * sr).powi(2) + (rho * phi.cosh() * sp).powi(2)).sqrt();
    assert!(rel(r[0].std_dev, s0), "{} {s0}", r[0].std_dev);
    assert!(rel(r[1].std_dev, s1), "{} {s1}", r[1].std_dev);
}

#[test]
fn split_from_polar_u_zero_sigma_is_zero_and_bad_input_is_the_plain_error() {
    let r = split_from_polar_u(Measured::exact(2.0), Measured::exact(0.5)).unwrap();
    assert!(r.iter().all(|c| c.std_dev.to_bits() == 0));
    let e = split_from_polar_u(m(-1.0, 0.1), m(0.5, 0.1)).unwrap_err();
    assert!(
        matches!(e, UError::Plain(Error::InvalidInput { .. })),
        "{e:?}"
    );
}

#[test]
fn dual_powf_u_matches_the_analytic_derivative() {
    let (a, b, p) = (2.0_f64, 1.5_f64, 3.0_f64);
    let (sa, sb, sp) = (0.01_f64, 0.02_f64, 0.005_f64);
    let r = dual_powf_u(&[m(a, sa), m(b, sb)], m(p, sp)).unwrap();
    let plain = dual::dual_powf(&[a, b], p).unwrap();
    assert_eq!(r[0].value.to_bits(), plain[0].to_bits());
    assert_eq!(r[1].value.to_bits(), plain[1].to_bits());
    let v = a.powf(p);
    let s0 = ((p * a.powf(p - 1.0) * sa).powi(2) + (v * a.ln() * sp).powi(2)).sqrt();
    let d_a = b * p * (p - 1.0) * a.powf(p - 2.0);
    let d_b = p * a.powf(p - 1.0);
    let d_p = b * a.powf(p - 1.0) * (1.0 + p * a.ln());
    let s1 = ((d_a * sa).powi(2) + (d_b * sb).powi(2) + (d_p * sp).powi(2)).sqrt();
    assert!(rel(r[0].std_dev, s0), "{} {s0}", r[0].std_dev);
    assert!(rel(r[1].std_dev, s1), "{} {s1}", r[1].std_dev);
}

#[test]
fn dual_powf_u_nonpositive_base_is_an_error() {
    let e = dual_powf_u(&[m(-1.0, 0.1), Measured::exact(1.0)], m(2.0, 0.1)).unwrap_err();
    assert!(matches!(e, UError::Plain(_)), "{e:?}");
}

#[test]
fn from_axis_angle_u_matches_the_analytic_derivative() {
    let (angle, sa, sx) = (1.0_f64, 0.01_f64, 0.02_f64);
    let axis = [m(0.0, sx), Measured::exact(0.0), Measured::exact(1.0)];
    let r = from_axis_angle_u(&axis, m(angle, sa)).unwrap();
    let plain = rotation::from_axis_angle(&[0.0, 0.0, 1.0], angle).unwrap();
    for (c, p) in r.iter().zip(plain) {
        assert_eq!(c.value.to_bits(), p.to_bits());
    }
    let (s, c) = ((angle / 2.0).sin(), (angle / 2.0).cos());
    assert!(rel(r[0].std_dev, 0.5 * s * sa));
    assert!(rel(r[1].std_dev, (s * sx).hypot(0.0)));
    assert!(rel(r[3].std_dev, 0.5 * c * sa));
}

#[test]
fn from_axis_angle_u_zero_axis_is_the_plain_error() {
    let axis = [Measured::exact(0.0); 3];
    assert!(matches!(
        from_axis_angle_u(&axis, m(1.0, 0.1)),
        Err(UError::Plain(_))
    ));
}

#[test]
fn slerp_u_matches_the_analytic_derivative_in_t() {
    let theta = 1.2_f64;
    let a = [1.0, 0.0, 0.0, 0.0].map(Measured::exact);
    let b = [(theta / 2.0).cos(), 0.0, 0.0, (theta / 2.0).sin()].map(Measured::exact);
    let (t, st) = (0.4_f64, 0.01_f64);
    let r = slerp_u(&a, &b, m(t, st)).unwrap();
    let plain = rotation::slerp(
        &[1.0, 0.0, 0.0, 0.0],
        &[(theta / 2.0).cos(), 0.0, 0.0, (theta / 2.0).sin()],
        t,
    )
    .unwrap();
    for (c, p) in r.iter().zip(plain) {
        assert_eq!(c.value.to_bits(), p.to_bits());
    }
    let h = t * theta / 2.0;
    assert!(
        rel(r[0].std_dev, theta / 2.0 * h.sin() * st),
        "{}",
        r[0].std_dev
    );
    assert!(
        rel(r[3].std_dev, theta / 2.0 * h.cos() * st),
        "{}",
        r[3].std_dev
    );
}

#[test]
fn slerp_u_agrees_with_monte_carlo_for_uncertain_ends() {
    let (a0, b0, t0, s) = (
        [1.0_f64, 0.0, 0.0, 0.0],
        [0.8_f64, 0.0, 0.6, 0.0],
        0.3_f64,
        0.01_f64,
    );
    let r = slerp_u(&a0.map(|v| m(v, s)), &b0.map(|v| m(v, s)), m(t0, s)).unwrap();
    let mut rng = Rng(12345);
    let n = 20_000_u32;
    let (mut sum, mut sq) = ([0.0_f64; 4], [0.0_f64; 4]);
    for _ in 0..n {
        let a = a0.map(|v| v + s * rng.normal());
        let b = b0.map(|v| v + s * rng.normal());
        let q = rotation::slerp(&a, &b, t0 + s * rng.normal()).unwrap();
        for k in 0..4 {
            sum[k] += q[k];
            sq[k] += q[k] * q[k];
        }
    }
    let nf = f64::from(n);
    for k in 0..4 {
        let mean = sum[k] / nf;
        let sd = (sq[k] / nf - mean * mean).sqrt();
        assert!(
            (sd - r[k].std_dev).abs() <= 0.05 * sd,
            "{k}: {sd} {}",
            r[k].std_dev
        );
    }
}

#[test]
fn near_the_limit_of_t_gives_a_warning() {
    let a = [1.0, 0.0, 0.0, 0.0].map(Measured::exact);
    let b = [0.8, 0.0, 0.6, 0.0].map(Measured::exact);
    let r = slerp_u(&a, &b, m(0.99, 0.01)).unwrap();
    assert_eq!(r[0].warning.map(|w| w.input), Some("t"));
}

//! Fixture replays and independent identities for exponential, logarithm and power.
#[cfg(test)]
mod common;

use ricemath_algebras::exp_log::{exp, ln, powf};
use ricemath_algebras::{Error, Float, Signature, cd};

fn replay<T: Float>() {
    let r = common::replay_float::<T, _>("exp", |s, a| common::unary(s, &a[0], s.dim(), exp::<T>));
    assert_eq!(
        (r.rows, r.error_rows),
        (if T::MANTISSA_DIGITS == 53 { 83 } else { 80 }, 20)
    );
    let r = common::replay_float::<T, _>("ln", |s, a| common::unary(s, &a[0], s.dim(), ln::<T>));
    assert_eq!((r.rows, r.error_rows), (93, 33));
    let r = common::replay_float::<T, _>("powf", |s, a| {
        let mut out = vec![T::ZERO; s.dim()];
        powf(s, &a[0], a[1][0], &mut out).map(|()| out)
    });
    assert_eq!((r.rows, r.error_rows), (80, 20));
}

#[test]
fn fixtures_f64() {
    replay::<f64>();
}
#[test]
fn fixtures_f32() {
    replay::<f32>();
}

fn close<T: Float>(a: &[T], b: &[T], budget: f64) {
    // Budget is an absolute first-order error divided by eps, derived per path below.
    // A 1% reserve bounds quadratic terms here: eps*budget/||a|| is below 0.01.
    assert!(common::eps::<T>() * budget <= 0.01 * (1.0 + length(a)));
    for (&x, &y) in a.iter().zip(b) {
        assert!(
            common::within(
                (x.to_f64() - y.to_f64()).abs(),
                1.01 * common::eps::<T>() * budget
            ),
            "{x} versus {y}"
        );
    }
}
fn length<T: Float>(a: &[T]) -> f64 {
    a.iter()
        .map(|x| x.to_f64() * x.to_f64())
        .sum::<f64>()
        .sqrt()
}
fn exp_error<T: Float>(a: &[T]) -> f64 {
    let v = length(&a[1..]);
    // PLAN exp scales: E H (2+t), 2 E H |v_i|. H<=cosh(||v||).
    16.0 * a[0].to_f64().exp() * v.cosh() * ((2.0 + v).powi(2) + 4.0 * v * v).sqrt()
}
fn ln_error<T: Float>(l: &[T]) -> f64 {
    16.0 * (l[0].to_f64().abs().max(1.0).powi(2) + length(&l[1..]).powi(2)).sqrt()
}
fn exp_condition<T: Float>(a: &[T]) -> f64 {
    // From the absolutely convergent power series, ||D exp(a)||_1 <= exp(||a||_1).
    a.iter().map(|x| x.to_f64().abs()).sum::<f64>().exp()
}
fn log_condition<T: Float>(s: &Signature, a: &[T]) -> f64 {
    // Standard algebras: the radial/vector Jacobian of principal ln has norm <=1/r
    // for r>0. Split/dual: the resolvent integral gives 1/(r-||v||_1).
    let distance = a[0].to_f64()
        - if *s == Signature::SPLIT_COMPLEX || *s == Signature::DUAL {
            a[1..].iter().map(|x| x.to_f64().abs()).sum::<f64>()
        } else {
            0.0
        };
    assert!(distance > 0.0);
    1.0 / distance
}
fn power_error<T: Float>(a: &[T], p: f64, out: &[T], log: &[T]) -> f64 {
    // Direct powf scale of PLAN; ||out||_infinity <= ||out||_2.
    let maximum = log.iter().map(|x| x.to_f64().abs()).fold(0.0, f64::max);
    16.0 * f64::from(u32::try_from(a.len()).unwrap()).sqrt()
        * length(out)
        * (1.0 + p.abs() * (1.0 + maximum))
}

fn identities<T: Float>() -> Result<(), Error> {
    for s in [
        Signature::COMPLEX,
        Signature::QUATERNION,
        Signature::SPLIT_COMPLEX,
        Signature::DUAL,
        Signature::OCTONION,
    ] {
        for k in [1.0, 2.0, 3.0] {
            let mut a = vec![T::from_f64(0.1 * k); s.dim()];
            a[0] = T::from_f64(1.0 + k);
            let mut l = vec![T::ZERO; s.dim()];
            let mut back = l.clone();
            ln(&s, &a, &mut l)?;
            exp(&s, &l, &mut back)?;
            close(&back, &a, exp_condition(&l) * ln_error(&l) + exp_error(&l));
            // These angles lie within the principal logarithm's branch.
            exp(&s, &a, &mut back)?;
            ln(&s, &back, &mut l)?;
            close(
                &l,
                &a,
                log_condition(&s, &back) * exp_error(&a) + ln_error(&l),
            );
            if s == Signature::OCTONION {
                powf(&s, &a, T::TWO, &mut back)?;
                cd::mul(&s, &a, &a, &mut l)?;
                let mut log = vec![T::ZERO; s.dim()];
                ln(&s, &a, &mut log)?;
                let product_error = 2.0
                    * f64::from(u32::try_from(s.dim()).unwrap())
                    * a.iter().map(|x| x.to_f64().abs()).sum::<f64>().powi(2);
                close(&back, &l, power_error(&a, 2.0, &back, &log) + product_error);
                powf(&s, &a, -T::ONE, &mut back)?;
                cd::mul(&s, &a, &back, &mut l)?;
                let mut one = vec![T::ZERO; s.dim()];
                one[0] = T::ONE;
                close(
                    &l,
                    &one,
                    length(&a) * power_error(&a, -1.0, &back, &log) + product_error,
                );
            }
        }
    }
    for s in [Signature::QUATERNION, Signature::SPLIT_QUATERNION] {
        let a = [
            T::from_f64(0.3),
            T::from_f64(0.2),
            T::from_f64(-0.4),
            T::from_f64(0.1),
        ];
        let neg = a.map(|x| -x);
        let mut x = [T::ZERO; 4];
        let mut y = x;
        let mut product = x;
        exp(&s, &a, &mut x)?;
        exp(&s, &neg, &mut y)?;
        cd::mul(&s, &x, &y, &mut product)?;
        // Product perturbations: ||x||_1 d_y + ||y||_1 d_x, plus gamma_(2n).
        let nx = x.iter().map(|v| v.to_f64().abs()).sum::<f64>();
        let ny = y.iter().map(|v| v.to_f64().abs()).sum::<f64>();
        close(
            &product,
            &[T::ONE, T::ZERO, T::ZERO, T::ZERO],
            nx * exp_error(&neg) + ny * exp_error(&a) + 8.0 * nx * ny,
        );
    }
    for r in [-2.0, 0.0, 1.5] {
        let r = T::from_f64(r);
        let mut real = [T::ZERO];
        exp(&Signature::REAL, &[r], &mut real)?;
        close(&real, &[r.exp()], exp_error(&[r]) + r.exp().to_f64().abs());
        let mut dual = [T::ZERO; 2];
        exp(&Signature::DUAL, &[r, T::TWO], &mut dual)?;
        close(
            &dual,
            &[r.exp(), r.exp() * T::TWO],
            exp_error(&[r, T::TWO]) + 3.0 * r.exp().to_f64().abs(),
        );
    }
    Ok(())
}

#[test]
fn identities_f64() -> Result<(), Error> {
    identities::<f64>()
}
#[test]
fn identities_f32() -> Result<(), Error> {
    identities::<f32>()
}

#[test]
fn argument_order_and_output_tail() -> Result<(), Error> {
    let s = Signature::COMPLEX;
    let mut short = [];
    assert!(matches!(
        powf(&s, &[1.0], f64::NAN, &mut short),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert!(matches!(
        powf(&s, &[0.0, 0.0], f64::NAN, &mut short),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        powf(&s, &[0.0, 0.0], 1.0, &mut short),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    for f in [exp::<f64>, ln::<f64>] {
        assert!(matches!(
            f(&s, &[f64::NAN, 0.0], &mut short),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            f(&s, &[0.0, 0.0], &mut short),
            Err(Error::InvalidInput { name: "out", .. })
        ));
    }
    let mut out = [0.0_f64, 0.0, 7.0];
    exp(&s, &[0.0, 0.0], &mut out)?;
    assert_eq!(out[2].to_bits(), 7.0_f64.to_bits());
    ln(&s, &[1.0, 0.0], &mut out)?;
    assert_eq!(out[2].to_bits(), 7.0_f64.to_bits());
    powf(&s, &[1.0, 0.0], 2.0, &mut out)?;
    assert_eq!(out[2].to_bits(), 7.0_f64.to_bits());
    Ok(())
}

#[test]
fn hyperbolic_null_boundary() {
    for a in [1.0e-30_f32, 1.0, 1.0e30] {
        assert!(matches!(
            ln(&Signature::SPLIT_OCTONION, &[a; 8], &mut [0.0; 8]),
            Err(Error::NoValue { .. })
        ));
    }
    for a in [1.0e-200_f64, 1.0, 1.0e200] {
        assert!(matches!(
            ln(&Signature::SPLIT_OCTONION, &[a; 8], &mut [0.0; 8]),
            Err(Error::NoValue { .. })
        ));
    }
}

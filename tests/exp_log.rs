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

fn close<T: Float>(a: &[T], b: &[T]) {
    // On these compact domains (|v|_1 <= 2.1, |r| <= 4), two analytic stages
    // each have k=16. The exponential Jacobian has row sum <= exp(||a||_1),
    // and log contributes its reciprocal distance to the cone/branch boundary.
    // The tests stay at distance >= 1/2; product stages add gamma_(2n).
    // This conservative normwise bound uses the actual element magnitudes.
    let magnitude = a
        .iter()
        .chain(b)
        .map(|v| v.to_f64().abs())
        .fold(1.0, f64::max);
    let k = 16.0 * (2.0 + 2.0 * magnitude + f64::from(u32::try_from(a.len()).unwrap()));
    for (&x, &y) in a.iter().zip(b) {
        assert!(common::close(x, y, k), "{x} versus {y}");
    }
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
            close(&back, &a);
            // These angles lie within the principal logarithm's branch.
            exp(&s, &a, &mut back)?;
            ln(&s, &back, &mut l)?;
            close(&l, &a);
            if s == Signature::OCTONION {
                powf(&s, &a, T::TWO, &mut back)?;
                cd::mul(&s, &a, &a, &mut l)?;
                close(&back, &l);
                powf(&s, &a, -T::ONE, &mut back)?;
                cd::mul(&s, &a, &back, &mut l)?;
                let mut one = vec![T::ZERO; s.dim()];
                one[0] = T::ONE;
                close(&l, &one);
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
        close(&product, &[T::ONE, T::ZERO, T::ZERO, T::ZERO]);
    }
    for r in [-2.0, 0.0, 1.5] {
        let r = T::from_f64(r);
        let mut real = [T::ZERO];
        exp(&Signature::REAL, &[r], &mut real)?;
        close(&real, &[r.exp()]);
        let mut dual = [T::ZERO; 2];
        exp(&Signature::DUAL, &[r, T::TWO], &mut dual)?;
        close(&dual, &[r.exp(), r.exp() * T::TWO]);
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

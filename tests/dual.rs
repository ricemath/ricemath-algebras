//! Tests of the dual-number functions: replay of every fixture row (route O) and the route P
//! properties of `spec/dual.yaml`.

#[cfg(test)]
mod common;

use ricemath_algebras::cd;
use ricemath_algebras::dual::{
    dual_atan, dual_cos, dual_cosh, dual_powf, dual_sin, dual_sinh, dual_sqrt, dual_tan, dual_tanh,
};
use ricemath_algebras::{Error, Float, Signature};

fn count<T: Float, F: Fn(&Signature, &[Vec<T>]) -> Result<Vec<T>, Error>>(
    name: &str,
    f: F,
) -> (usize, usize) {
    let r = common::replay_float::<T, _>(name, f);
    (r.rows, r.error_rows)
}

fn replay<T: Float>() -> [(usize, usize); 9] {
    [
        count::<T, _>("dual_sin", |_, a| {
            dual_sin(&common::arr(&a[0])).map(|v| v.to_vec())
        }),
        count::<T, _>("dual_cos", |_, a| {
            dual_cos(&common::arr(&a[0])).map(|v| v.to_vec())
        }),
        count::<T, _>("dual_tan", |_, a| {
            dual_tan(&common::arr(&a[0])).map(|v| v.to_vec())
        }),
        count::<T, _>("dual_sinh", |_, a| {
            dual_sinh(&common::arr(&a[0])).map(|v| v.to_vec())
        }),
        count::<T, _>("dual_cosh", |_, a| {
            dual_cosh(&common::arr(&a[0])).map(|v| v.to_vec())
        }),
        count::<T, _>("dual_tanh", |_, a| {
            dual_tanh(&common::arr(&a[0])).map(|v| v.to_vec())
        }),
        count::<T, _>("dual_atan", |_, a| {
            dual_atan(&common::arr(&a[0])).map(|v| v.to_vec())
        }),
        count::<T, _>("dual_sqrt", |_, a| {
            dual_sqrt(&common::arr(&a[0])).map(|v| v.to_vec())
        }),
        count::<T, _>("dual_powf", |_, a| {
            dual_powf(&common::arr(&a[0]), a[1][0]).map(|v| v.to_vec())
        }),
    ]
}

#[test]
fn f64_rows_replay() {
    assert_eq!(
        replay::<f64>(),
        [
            (8, 1),
            (8, 1),
            (8, 1),
            (9, 2),
            (8, 1),
            (8, 1),
            (8, 1),
            (10, 3),
            (10, 4)
        ]
    );
}

#[test]
fn f32_rows_replay() {
    assert_eq!(
        replay::<f32>(),
        [
            (8, 1),
            (8, 1),
            (8, 1),
            (9, 2),
            (8, 1),
            (8, 1),
            (8, 1),
            (10, 3),
            (10, 4)
        ]
    );
}

/// Five finite dual numbers with a positive real part.
fn samples<T: Float>() -> [[T; 2]; 5] {
    [
        [T::from_f64(0.5), T::from_f64(0.25)],
        [T::from_f64(1.0), T::from_f64(-0.5)],
        [T::from_f64(2.0), T::from_f64(1.5)],
        [T::from_f64(0.25), T::from_f64(3.0)],
        [T::from_f64(4.0), T::from_f64(-1.0)],
    ]
}

fn product<T: Float>(a: &[T; 2], b: &[T; 2]) -> [T; 2] {
    let mut out = [T::ZERO; 2];
    cd::mul(&Signature::DUAL, a, b, &mut out).unwrap();
    out
}

fn near<T: Float>(got: T, want: T) {
    assert!(
        common::close(got, want, 64.0),
        "{got:?} is not within k = 64 of {want:?}"
    );
}

#[test]
fn sin_squared_plus_cos_squared_is_one() {
    fn check<T: Float>() {
        for x in samples::<T>() {
            let s = dual_sin(&x).unwrap();
            let c = dual_cos(&x).unwrap();
            let s2 = product(&s, &s);
            let c2 = product(&c, &c);
            near(s2[0] + c2[0], T::ONE);
            near(s2[1] + c2[1], T::ZERO);
        }
    }
    check::<f64>();
    check::<f32>();
}

#[test]
fn tanh_equals_sinh_over_cosh() {
    fn check<T: Float>() {
        for x in samples::<T>() {
            let s = dual_sinh(&x).unwrap();
            let c = dual_cosh(&x).unwrap();
            let inv_c = T::ONE / c[0];
            let inv = [inv_c, -(c[1] / (c[0] * c[0]))];
            let q = product(&s, &inv);
            let h = dual_tanh(&x).unwrap();
            near(h[0], q[0]);
            near(h[1], q[1]);
        }
    }
    check::<f64>();
    check::<f32>();
}

#[test]
fn sqrt_squared_is_the_input() {
    fn check<T: Float>() {
        for x in samples::<T>() {
            let s = dual_sqrt(&x).unwrap();
            let sq = product(&s, &s);
            near(sq[0], x[0]);
            near(sq[1], x[1]);
        }
    }
    check::<f64>();
    check::<f32>();
}

#[test]
fn powf_two_equals_the_product() {
    fn check<T: Float>() {
        for x in samples::<T>() {
            let p = dual_powf(&x, T::from_f64(2.0)).unwrap();
            let sq = product(&x, &x);
            near(p[0], sq[0]);
            near(p[1], sq[1]);
        }
    }
    check::<f64>();
    check::<f32>();
}

#[test]
fn sqrt_of_zero_is_no_value() {
    assert!(matches!(
        dual_sqrt(&[0.0_f64, 1.0]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        dual_sqrt(&[0.0_f32, 1.0]),
        Err(Error::NoValue { .. })
    ));
}

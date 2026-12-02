//! Oracle replay and forward-derivative identities for the dual inverse functions.
#[cfg(test)]
mod common;
use ricemath_algebras::dual::{
    dual_acos, dual_acosh, dual_asin, dual_asinh, dual_atanh, dual_exp_m1, dual_ln_1p, dual_sin,
};
use ricemath_algebras::{Error, Float};

type Function<T> = fn(&[T; 2]) -> Result<[T; 2], Error>;
fn functions<T: Float>() -> [Function<T>; 7] {
    [
        dual_asin,
        dual_acos,
        dual_asinh,
        dual_acosh,
        dual_atanh,
        dual_exp_m1,
        dual_ln_1p,
    ]
}
fn replay<T: Float>(text: &str) {
    let names = [
        "dual_asin",
        "dual_acos",
        "dual_asinh",
        "dual_acosh",
        "dual_atanh",
        "dual_exp_m1",
        "dual_ln_1p",
    ];
    let mut counts = [0; 7];
    let mut errors = [0; 7];
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        let [name, case, _, args, error, oracle, scales, k, second] = common::arr(&fields);
        let index = names.iter().position(|n| *n == name).unwrap();
        counts[index] += 1;
        let parse = |s: &str| -> Vec<T> {
            s.split(';')
                .map(|v| T::from_f64(v.parse().unwrap()))
                .collect()
        };
        let result = functions::<T>()[index](&common::arr(&parse(args)));
        match error {
            "-" => {
                let got = result.unwrap();
                let bound: f64 = k.parse().unwrap();
                for ((g, o), s) in got.into_iter().zip(parse(oracle)).zip(parse(scales)) {
                    assert!(
                        common::within(
                            (g.to_f64() - o.to_f64()).abs(),
                            bound * T::EPSILON.to_f64() * s.to_f64()
                        ),
                        "{name} {case}: {g:?} {o:?}"
                    );
                }
                for (o, x) in parse(oracle).into_iter().zip(parse(second)) {
                    assert!(common::close(o, x, 16.0));
                }
            }
            "NoValue" => {
                errors[index] += 1;
                assert!(matches!(result, Err(Error::NoValue { .. })));
            }
            "InvalidInput:x" => {
                errors[index] += 1;
                assert!(matches!(result, Err(Error::InvalidInput { name: "x", .. })));
            }
            _ => panic!("unknown error"),
        }
    }
    assert_eq!(counts, [31, 31, 31, 28, 31, 28, 28]);
    assert_eq!(errors, [10, 10, 4, 10, 10, 4, 7]);
}
#[test]
fn f64_rows_replay() {
    replay::<f64>(include_str!("data/dual_inverse.tsv"));
}
#[test]
fn f32_rows_replay() {
    replay::<f32>(include_str!("data/dual_inverse_f32.tsv"));
}
fn properties<T: Float>() {
    for a in [-0.75, -1e-8, 0.0, 1e-8, 0.5, 0.75] {
        for b in [0.0, 1.0, -2.5] {
            let x = [T::from_f64(a), T::from_f64(b)];
            for y in [
                dual_sin(&dual_asin(&x).unwrap()).unwrap(),
                dual_exp_m1(&dual_ln_1p(&x).unwrap()).unwrap(),
            ] {
                for (got, want) in y.into_iter().zip(x) {
                    assert!(common::close(got, want, 16.0));
                }
            }
        }
    }
    for a in [1e-8, 0.5, 0.75] {
        for f in [dual_asin::<T>, dual_asinh::<T>] {
            let [p, dp] = f(&[T::from_f64(a), T::ONE]).unwrap();
            let [n, dn] = f(&[T::from_f64(-a), T::ONE]).unwrap();
            assert_eq!(p.to_f64().to_bits(), (-n).to_f64().to_bits());
            assert_eq!(dp.to_f64().to_bits(), dn.to_f64().to_bits());
        }
    }
    for f in functions::<T>() {
        let [_, d] = f(&[T::from_f64(0.5), T::ZERO])
            .or_else(|_| f(&[T::TWO, T::ZERO]))
            .unwrap();
        assert!(d.abs() <= T::ZERO);
    }
}
#[test]
fn forward_properties_both_types() {
    properties::<f64>();
    properties::<f32>();
}

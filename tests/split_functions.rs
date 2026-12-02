//! Independent fixture replays and route P identities for split-complex functions.
#[cfg(test)]
mod common;
use ricemath_algebras::split_complex::{split_cos, split_sin, split_sqrt, to_null_basis};
use ricemath_algebras::{Error, Float, Signature, cd};

fn replay<T: Float>(file: &str) {
    let t = common::Table::read_file(file);
    assert!(t.rows.len() >= 20);
    for r in &t.rows {
        let z = common::arr(&common::float_args::<T>(&r[t.col("args")])[0]);
        let got = match r[t.col("function")].as_str() {
            "split_sqrt" => split_sqrt(&z),
            "split_sin" => split_sin(&z),
            "split_cos" => split_cos(&z),
            name => panic!("unknown function {name}"),
        };
        let at = format!("{file}: {} {}", r[0], r[1]);
        match r[t.col("error")].as_str() {
            "InvalidInput:z" => assert!(
                matches!(got, Err(Error::InvalidInput { name: "z", .. })),
                "{at}: {got:?}"
            ),
            "NoValue" => assert!(matches!(got, Err(Error::NoValue { .. })), "{at}: {got:?}"),
            "-" => {
                let y = got.unwrap_or_else(|e| panic!("{at}: {e}"));
                let o = common::nums(&r[t.col("o")]);
                let x = common::nums(&r[t.col("x")]);
                let scales = common::nums(&r[t.col("scale")]);
                assert_eq!((o.len(), x.len(), scales.len()), (2, 2, 2));
                for i in 0..2 {
                    let bound = common::num(&r[t.col("k")]) * common::eps::<T>() * scales[i];
                    assert!(
                        common::within((y[i].to_f64() - o[i]).abs(), bound),
                        "{at}: O component {i}"
                    );
                    assert!(
                        common::within((y[i].to_f64() - x[i]).abs(), bound + (x[i] - o[i]).abs()),
                        "{at}: X component {i}"
                    );
                }
            }
            name => panic!("unknown error {name}"),
        }
    }
}

#[test]
fn f64_rows_replay() {
    replay::<f64>("../data/split_functions.tsv");
}
#[test]
fn f32_rows_replay() {
    replay::<f32>("../data/split_functions_f32.tsv");
}

fn properties<T: Float>() {
    for (a, b) in [
        (0.0, 0.0),
        (2.0, 1.0),
        (2.0, -1.0),
        (1.0, 1.0),
        (1.0, -1.0),
        (1.0, -1.0 + 2.0_f64.powi(-20)),
        (100.0, 20.0),
    ] {
        let z = [T::from_f64(a), T::from_f64(b)];
        let root = split_sqrt(&z).unwrap();
        let mut square = [T::ZERO; 2];
        cd::mul(&Signature::SPLIT_COMPLEX, &root, &root, &mut square).unwrap();
        for (got, want) in square.iter().zip(z) {
            assert!(common::within(
                (got.to_f64() - want.to_f64()).abs(),
                64.0 * common::eps::<T>() * (a.abs() + b.abs())
            ));
        }
    }
    for (a, b) in [
        (0.0, 0.0),
        (0.1, -0.2),
        (-3.0, 1.0),
        (4.0, -4.0),
        (100.0, 20.0),
        (1e6, -1e6),
    ] {
        let z = [T::from_f64(a), T::from_f64(b)];
        let sine = split_sin(&z).unwrap();
        let cosine = split_cos(&z).unwrap();
        let mut s2 = [T::ZERO; 2];
        let mut c2 = [T::ZERO; 2];
        cd::mul(&Signature::SPLIT_COMPLEX, &sine, &sine, &mut s2).unwrap();
        cd::mul(&Signature::SPLIT_COMPLEX, &cosine, &cosine, &mut c2).unwrap();
        for ((s, c), want) in s2.iter().zip(c2).zip([1.0, 0.0]) {
            assert!(common::within(
                (s.to_f64() + c.to_f64() - want).abs(),
                64.0 * common::eps::<T>()
            ));
        }
        if a.abs().max(b.abs()) <= 4.0 {
            let null = to_null_basis(&sine).unwrap();
            for (got, angle) in null.iter().zip([z[0] + z[1], z[0] - z[1]]) {
                assert!(common::within(
                    (got.to_f64() - angle.sin().to_f64()).abs(),
                    64.0 * common::eps::<T>()
                ));
            }
        }
    }
}
#[test]
fn route_p_both_types() {
    properties::<f64>();
    properties::<f32>();
}

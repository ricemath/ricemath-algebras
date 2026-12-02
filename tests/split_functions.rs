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
                identity(&r[0], z, y);
                let o = common::nums(&r[t.col("o")]);
                let x = common::nums(&r[t.col("x")]);
                let scales = common::nums(&r[t.col("scale")]);
                assert_eq!((o.len(), x.len(), scales.len()), (2, 2, 2));
                for i in 0..2 {
                    let bound = common::num(&r[t.col("k")]) * common::eps::<T>() * scales[i];
                    close(y[i].to_f64(), o[i], bound, &at);
                    close(y[i].to_f64(), x[i], bound + (x[i] - o[i]).abs(), &at);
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

fn identity<T: Float>(name: &str, z: [T; 2], y: [T; 2]) {
    let mut square = [T::ZERO; 2];
    cd::mul(&Signature::SPLIT_COMPLEX, &y, &y, &mut square).unwrap();
    let mut want = z;
    let mut scale = z[0].abs().to_f64() + z[1].abs().to_f64();
    if name != "split_sqrt" {
        let other = if name == "split_sin" {
            split_cos(&z)
        } else {
            split_sin(&z)
        }
        .unwrap();
        let mut other_square = [T::ZERO; 2];
        cd::mul(&Signature::SPLIT_COMPLEX, &other, &other, &mut other_square).unwrap();
        for (v, other) in square.iter_mut().zip(other_square) {
            *v = *v + other;
        }
        want = [T::ONE, T::ZERO];
        scale = 1.0;
        if name == "split_sin" && z.iter().all(|v| v.abs().to_f64() <= 4.0) {
            let null = to_null_basis(&y).unwrap();
            for (got, angle) in null.iter().zip([z[0] + z[1], z[0] - z[1]]) {
                close(
                    got.to_f64(),
                    angle.sin().to_f64(),
                    64.0 * common::eps::<T>(),
                    name,
                );
            }
        }
    }
    for (got, want) in square.iter().zip(want) {
        close(
            got.to_f64(),
            want.to_f64(),
            64.0 * common::eps::<T>() * scale,
            name,
        );
    }
}
fn close(y: f64, o: f64, bound: f64, at: &str) {
    assert!(
        common::within((y - o).abs(), bound),
        "{at}: {y} != {o}, bound {bound}"
    );
}

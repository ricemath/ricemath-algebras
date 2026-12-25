//! Times `cd::mul`, `fast::split_octonion_mul` (48 multiplications) and
//! `fast::split_octonion_mul_28` (28 multiplications) for `f64`, `i64` and `Ratio`
//! (run: `cargo run --release --example bench_split28`).

use core::hint::black_box;
use ricemath_algebras::fast::{Halve, split_octonion_mul, split_octonion_mul_28};
use ricemath_algebras::{Error, Scalar, Signature, cd};
use std::io::{self, Write};
use std::process::ExitCode;
use std::time::Instant;

type Product<S> = fn(&[S], &[S], &mut [S]) -> Result<(), Error>;

fn best<S: Scalar>(
    a: &[S],
    b: &[S],
    n: u32,
    f: impl Fn(&[S], &[S], &mut [S]) -> Result<(), Error>,
) -> Option<f64> {
    let mut out = [S::ZERO; 8];
    let mut best = f64::MAX;
    for _ in 0..12 {
        let t = Instant::now();
        for _ in 0..n {
            f(black_box(a), black_box(b), &mut out).ok()?;
            black_box(&out);
        }
        best = best.min(t.elapsed().as_secs_f64() / f64::from(n) * 1e9);
    }
    Some(best)
}

fn run<S: Halve>(name: &str, a: &[S; 8], b: &[S; 8], n: u32) -> Option<()> {
    let sig = Signature::SPLIT_OCTONION;
    let t0 = best(a, b, n, |x, y, o| cd::mul(&sig, x, y, o))?;
    let f48: Product<S> = split_octonion_mul::<S>;
    let f28: Product<S> = split_octonion_mul_28::<S>;
    let t1 = best(a, b, n, f48)?;
    let t2 = best(a, b, n, f28)?;
    writeln!(
        io::stdout(),
        "{name}\tcd::mul {t0:.0} ns\t48 products {t1:.0} ns\t28 products {t2:.0} ns"
    )
    .ok()
}

fn main() -> ExitCode {
    let f: [f64; 8] = [1.0, 1.37, 1.74, 2.11, 2.48, 2.85, 3.22, 3.59];
    let g: [f64; 8] = [2.0, 1.79, 1.58, 1.37, 1.16, 0.95, 0.74, 0.53];
    let i: [i64; 8] = [1000, 1037, 1074, 1111, 1148, 1185, 1222, 1259];
    let j: [i64; 8] = [2000, 1979, 1958, 1937, 1916, 1895, 1874, 1853];
    let ratio = |n: i128, d: i128, s: i128| -> Option<[ricemath_algebras::Ratio; 8]> {
        let mut r = [ricemath_algebras::Ratio::default(); 8];
        for (k, slot) in (0_i128..).zip(r.iter_mut()) {
            *slot = ricemath_algebras::Ratio::new(n + k * s, d + k).ok()?;
        }
        Some(r)
    };
    let ok = (|| {
        run("f64", &f, &g, 200_000)?;
        run("i64", &i, &j, 200_000)?;
        run("Ratio 3/7", &ratio(3, 7, 11)?, &ratio(6, 7, 5)?, 5_000)?;
        run(
            "Ratio 101/103",
            &ratio(101, 103, 11)?,
            &ratio(202, 103, 5)?,
            5_000,
        )
    })();
    if ok.is_some() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

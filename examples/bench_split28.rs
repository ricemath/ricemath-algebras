//! Times `cd::mul`, `fast::split_octonion_mul` (48 multiplications) and
//! `fast::split_octonion_mul_28` (28 multiplications) for `f64`, `i64` and `Fraction`
//! (run: `cargo run --release --example bench_split28`).

use core::hint::black_box;
use ricemath_algebras::fast::{Halve, split_octonion_mul, split_octonion_mul_28};
use ricemath_algebras::{Error, Scalar, Signature, cd};
use std::io::{self, Write};
use std::process::ExitCode;
use std::time::Instant;

type Product<S> = fn(&[S], &[S], &mut [S]) -> Result<(), Error>;
type Method<'a, S> = &'a dyn Fn(&[S], &[S], &mut [S]) -> Result<(), Error>;

/// Time of one block of `n` calls, in nanoseconds per call.
fn block<S: Scalar>(a: &[S], b: &[S], n: u32, f: Method<'_, S>) -> Option<f64> {
    let mut out = [S::ZERO; 8];
    let t = Instant::now();
    for _ in 0..n {
        f(black_box(a), black_box(b), &mut out).ok()?;
        black_box(&out);
    }
    Some(t.elapsed().as_secs_f64() / f64::from(n) * 1e9)
}

fn run<S: Halve>(name: &str, a: &[S; 8], b: &[S; 8], n: u32) -> Option<()> {
    let sig = Signature::SPLIT_OCTONION;
    let f0 = |x: &[S], y: &[S], o: &mut [S]| cd::mul(&sig, x, y, o);
    let f48: Product<S> = split_octonion_mul::<S>;
    let f28: Product<S> = split_octonion_mul_28::<S>;
    // The three methods run in turn in each round, so a slow moment of the machine hits all three.
    let mut t = [f64::MAX; 3];
    for _ in 0..40 {
        t[0] = t[0].min(block(a, b, n, &f0)?);
        t[1] = t[1].min(block(a, b, n, &f48)?);
        t[2] = t[2].min(block(a, b, n, &f28)?);
    }
    writeln!(
        io::stdout(),
        "{name}\tcd::mul {:.0} ns\t48 products {:.0} ns\t28 products {:.0} ns\t28 vs 48: {:+.1} percent faster",
        t[0], t[1], t[2], (t[1] / t[2] - 1.0) * 100.0
    )
    .ok()
}

fn main() -> ExitCode {
    let f: [f64; 8] = [1.0, 1.37, 1.74, 2.11, 2.48, 2.85, 3.22, 3.59];
    let g: [f64; 8] = [2.0, 1.79, 1.58, 1.37, 1.16, 0.95, 0.74, 0.53];
    let i: [i64; 8] = [1000, 1037, 1074, 1111, 1148, 1185, 1222, 1259];
    let j: [i64; 8] = [2000, 1979, 1958, 1937, 1916, 1895, 1874, 1853];
    let ratio = |n: i128, d: i128, s: i128| -> Option<[ricemath_algebras::Fraction; 8]> {
        let mut r = [ricemath_algebras::Fraction::default(); 8];
        for (k, slot) in (0_i128..).zip(r.iter_mut()) {
            *slot = ricemath_algebras::Fraction::new(n + k * s, d + k).ok()?;
        }
        Some(r)
    };
    let ok = (|| {
        run("f64", &f, &g, 50_000)?;
        run("i64", &i, &j, 50_000)?;
        run("Fraction 3/7", &ratio(3, 7, 11)?, &ratio(6, 7, 5)?, 1_000)?;
        run(
            "Fraction 101/103",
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

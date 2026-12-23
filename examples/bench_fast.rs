//! Benchmark of the fast products against `mul` (run: `cargo run --release --example bench_fast`).

use core::hint::black_box;
use ricemath_algebras::cd::mul;
use ricemath_algebras::fast::{octonion_mul, quaternion_mul, split_octonion_mul};
use ricemath_algebras::{Error, Scalar, Signature};
use std::io::{self, Write};
use std::process::ExitCode;
use std::time::Instant;

type Fast<S> = fn(&[S], &[S], &mut [S]) -> Result<(), Error>;

fn time<S: Scalar>(name: &str, ty: &str, sig: &Signature, v: &[S], f: Fast<S>) -> Option<()> {
    let n = 200_000_u32;
    let (a, b) = (v, v);
    let mut out = [S::ZERO; 8];
    let mut best = [f64::MAX; 2];
    for _ in 0..5 {
        let t = Instant::now();
        for _ in 0..n {
            mul(sig, black_box(a), black_box(b), &mut out).ok()?;
            black_box(&out);
        }
        best[0] = best[0].min(t.elapsed().as_secs_f64());
        let t = Instant::now();
        for _ in 0..n {
            f(black_box(a), black_box(b), &mut out).ok()?;
            black_box(&out);
        }
        best[1] = best[1].min(t.elapsed().as_secs_f64());
    }
    writeln!(
        io::stdout(),
        "{name} {ty}: mul {:.1} ns, fast {:.1} ns, fast is {:.1} percent faster",
        best[0] / f64::from(n) * 1e9,
        best[1] / f64::from(n) * 1e9,
        (best[0] / best[1] - 1.0) * 100.0
    )
    .ok()
}

fn run<S: Scalar>(ty: &str, v: [S; 8]) -> Option<()> {
    let (q, o, s) = (
        Signature::QUATERNION,
        Signature::OCTONION,
        Signature::SPLIT_OCTONION,
    );
    time("quaternion", ty, &q, v.get(..4)?, quaternion_mul::<S>)?;
    time("octonion", ty, &o, &v, octonion_mul::<S>)?;
    time("split_octonion", ty, &s, &v, split_octonion_mul::<S>)
}

fn main() -> ExitCode {
    let f = [1.5, -2.25, 3.0, 0.5, -1.0, 2.0, 0.75, 1.25];
    let ok = run::<f32>("f32", f).is_some()
        && run::<f64>("f64", f.map(f64::from)).is_some()
        && run::<i64>("i64", [1, -2, 3, 5, -1, 2, 7, 11]).is_some();
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

//! Benchmark of the fast products against `mul` (run: `cargo run --release --example bench_fast`).

use ricemath_algebras::cd::mul;
use ricemath_algebras::fast::{octonion_mul, quaternion_mul, split_octonion_mul};
use ricemath_algebras::{Error, Scalar, Signature};
use std::hint::black_box;
use std::time::Instant;

type Fast<S> = fn(&[S], &[S], &mut [S]) -> Result<(), Error>;

fn time<S: Scalar>(name: &str, ty: &str, sig: &Signature, v: &[S], f: Fast<S>) {
    let n = 200_000_u32;
    let (a, b) = (v, v);
    let mut out = [S::ZERO; 8];
    let mut best = [f64::MAX; 2];
    for _ in 0..5 {
        let t = Instant::now();
        for _ in 0..n {
            mul(sig, black_box(a), black_box(b), &mut out).unwrap();
            black_box(&out);
        }
        best[0] = best[0].min(t.elapsed().as_secs_f64());
        let t = Instant::now();
        for _ in 0..n {
            f(black_box(a), black_box(b), &mut out).unwrap();
            black_box(&out);
        }
        best[1] = best[1].min(t.elapsed().as_secs_f64());
    }
    println!(
        "{name} {ty}: mul {:.1} ns, fast {:.1} ns, fast is {:.1} percent faster",
        best[0] / f64::from(n) * 1e9,
        best[1] / f64::from(n) * 1e9,
        (best[0] / best[1] - 1.0) * 100.0
    );
}

fn run<S: Scalar>(ty: &str, v: [S; 8]) {
    let (q, o, s) = (
        Signature::QUATERNION,
        Signature::OCTONION,
        Signature::SPLIT_OCTONION,
    );
    time("quaternion", ty, &q, &v[..4], quaternion_mul::<S>);
    time("octonion", ty, &o, &v, octonion_mul::<S>);
    time("split_octonion", ty, &s, &v, split_octonion_mul::<S>);
}

fn main() {
    run::<f32>("f32", [1.5, -2.25, 3.0, 0.5, -1.0, 2.0, 0.75, 1.25]);
    run::<f64>("f64", [1.5, -2.25, 3.0, 0.5, -1.0, 2.0, 0.75, 1.25]);
    run::<i64>("i64", [1, -2, 3, 5, -1, 2, 7, 11]);
}

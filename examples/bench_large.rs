//! Times `mul_large_direct` and `mul_large_fast` for N = 2 to 4096 and prints the counts of
//! multiplications (run: `cargo run --release --example bench_large`). The change point of
//! `mul_large` was taken from this table.

use core::hint::black_box;
use ricemath_algebras::Error;
use ricemath_algebras::large::{
    large_fast_multiplication_count, large_work_len, mul_large_direct, mul_large_fast,
};
use std::io::{self, Write};
use std::process::ExitCode;
use std::time::Instant;

fn run() -> Result<(), Error> {
    let mut out_text = io::stdout().lock();
    let _ = writeln!(out_text, "N direct_ns fast_ns direct_mults fast_mults");
    for lv in 1..=12_usize {
        let n = 1_usize << lv;
        let g = vec![-1_i8; lv];
        let a: Vec<f64> = (0..n)
            .map(|i| f64::from(u8::try_from(i % 7).unwrap_or(0)))
            .collect();
        let b: Vec<f64> = (0..n)
            .map(|i| f64::from(u8::try_from(i % 5).unwrap_or(0)))
            .collect();
        let mut out = vec![0.0_f64; n];
        let mut work = vec![0.0_f64; large_work_len(n)];
        let reps = (1_u32 << 22) / u32::try_from((n * n).min(1 << 22)).unwrap_or(1) + 1;
        let t = Instant::now();
        for _ in 0..reps {
            mul_large_direct(&g, black_box(&a), black_box(&b), &mut out)?;
        }
        let d = t.elapsed().as_nanos() / u128::from(reps);
        let t = Instant::now();
        for _ in 0..reps {
            mul_large_fast(&g, black_box(&a), black_box(&b), &mut out, &mut work)?;
        }
        let f = t.elapsed().as_nanos() / u128::from(reps);
        let fm = large_fast_multiplication_count(&g)?;
        let _ = writeln!(out_text, "{n} {d} {f} {} {fm}", n * n);
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

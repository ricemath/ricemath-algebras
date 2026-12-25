//! Times `mul_large_direct` and `mul_large_fast` for N = 2 to 4096 and prints the counts of
//! multiplications. Run: `cargo run --release --example bench_large`.

use ricemath_algebras::large::{
    large_fast_multiplication_count, large_work_len, mul_large_direct, mul_large_fast,
};
use std::time::Instant;

fn main() {
    println!("N direct_ns fast_ns direct_mults fast_mults");
    for lv in 1..=12_usize {
        let n = 1_usize << lv;
        let g = vec![-1_i8; lv];
        let a: Vec<f64> = (0..n).map(|i| (i % 7) as f64 - 3.0).collect();
        let b: Vec<f64> = (0..n).map(|i| (i % 5) as f64 - 2.0).collect();
        let mut out = vec![0.0_f64; n];
        let mut work = vec![0.0_f64; large_work_len(n)];
        let reps = (1_usize << 22) / (n * n).min(1 << 22) + 1;
        let t = Instant::now();
        for _ in 0..reps {
            mul_large_direct(&g, &a, &b, &mut out).unwrap();
        }
        let d = t.elapsed().as_nanos() / reps as u128;
        let t = Instant::now();
        for _ in 0..reps {
            mul_large_fast(&g, &a, &b, &mut out, &mut work).unwrap();
        }
        let f = t.elapsed().as_nanos() / reps as u128;
        let fm = large_fast_multiplication_count(&g).unwrap();
        println!("{n} {d} {f} {} {fm}", n * n);
    }
}

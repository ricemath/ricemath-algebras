//! Times `cd::mul`, `fast::split_octonion_mul` (48 multiplications) and
//! `fast::split_octonion_mul_28` (28 multiplications) for `f64`, `i64` and `Ratio`.
//! Run: `cargo run --release --example bench_split28`.
use core::hint::black_box;
use ricemath_algebras::{Ratio, Signature, cd, fast};
use std::time::Instant;

fn time<F: FnMut()>(mut f: F, n: u32) -> f64 {
    let mut best = f64::MAX;
    for _ in 0..12 {
        let t = Instant::now();
        for _ in 0..n {
            f();
        }
        best = best.min(t.elapsed().as_secs_f64() / f64::from(n) * 1e9);
    }
    best
}

fn main() {
    let sig = Signature::SPLIT_OCTONION;
    let fa: [f64; 8] = core::array::from_fn(|i| 1.0 + i as f64 * 0.37);
    let fb: [f64; 8] = core::array::from_fn(|i| 2.0 - i as f64 * 0.21);
    let mut o = [0.0_f64; 8];
    let n = 200_000;
    println!("type\tcd::mul ns\t48-mult ns\t28-mult ns");
    let t0 = time(
        || cd::mul(&sig, black_box(&fa), black_box(&fb), &mut o).unwrap(),
        n,
    );
    let t1 = time(
        || fast::split_octonion_mul(black_box(&fa), black_box(&fb), &mut o).unwrap(),
        n,
    );
    let t2 = time(
        || fast::split_octonion_mul_28(black_box(&fa), black_box(&fb), &mut o).unwrap(),
        n,
    );
    println!("f64\t{t0:.0}\t{t1:.0}\t{t2:.0}");
    let ia: [i64; 8] = core::array::from_fn(|i| 1000 + i as i64 * 37);
    let ib: [i64; 8] = core::array::from_fn(|i| 2000 - i as i64 * 21);
    let mut io = [0_i64; 8];
    let t0 = time(
        || cd::mul(&sig, black_box(&ia), black_box(&ib), &mut io).unwrap(),
        n,
    );
    let t1 = time(
        || fast::split_octonion_mul(black_box(&ia), black_box(&ib), &mut io).unwrap(),
        n,
    );
    let t2 = time(
        || fast::split_octonion_mul_28(black_box(&ia), black_box(&ib), &mut io).unwrap(),
        n,
    );
    println!("i64\t{t0:.0}\t{t1:.0}\t{t2:.0}");
    // Ratio with denominators that make each product and sum reduce (gcd of i128).
    for (name, nn, dd) in [
        ("Ratio small", 3_i128, 7_i128),
        ("Ratio large", 101_i128, 103_i128),
    ] {
        let ra: [Ratio; 8] =
            core::array::from_fn(|i| Ratio::new(nn + i as i128 * 11, dd + i as i128).unwrap());
        let rb: [Ratio; 8] = core::array::from_fn(|i| {
            Ratio::new(nn * 2 - i as i128 * 5, dd + 2 * i as i128).unwrap()
        });
        let mut ro = [Ratio::default(); 8];
        let m = 5_000;
        let t0 = time(
            || cd::mul(&sig, black_box(&ra), black_box(&rb), &mut ro).unwrap(),
            m,
        );
        let t1 = time(
            || fast::split_octonion_mul(black_box(&ra), black_box(&rb), &mut ro).unwrap(),
            m,
        );
        let t2 = time(
            || fast::split_octonion_mul_28(black_box(&ra), black_box(&rb), &mut ro).unwrap(),
            m,
        );
        println!("{name}\t{t0:.0}\t{t1:.0}\t{t2:.0}");
    }
}

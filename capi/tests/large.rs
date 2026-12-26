//! Tests of the large-dimension C API functions: replay of `tests/fixtures/large.tsv` for both
//! `f64` and `f32`, plus null pointer and invalid input checks.

use core::ptr::{null, null_mut};
use ricemath_algebras_capi::*;

macro_rules! call {
    ($f:ident $(, $a:expr)* $(,)?) => {{
        // SAFETY: pointers are valid for their counts or null on purpose.
        unsafe { $f($($a,)* null_mut()) }
    }};
}

fn parse_f64(s: &str) -> Vec<f64> {
    s.split(' ')
        .map(|v| f64::from(v.parse::<i32>().unwrap()))
        .collect()
}

fn parse_f32(s: &str) -> Vec<f32> {
    s.split(' ')
        .map(|v| f32::from(v.parse::<i16>().unwrap()))
        .collect()
}

#[test]
fn replay_large_fixture_f64_and_f32() {
    let text = std::fs::read_to_string("../tests/fixtures/large.tsv").unwrap();
    let mut rows = 0_usize;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let tag = format!("{} {} {}", f[0], f[1], f[2]);
        if f[0] == "large_work_len" {
            let n = 1_usize << f[1].parse::<usize>().unwrap();
            let want = f[6].parse::<usize>().unwrap();
            let mut got = 0_usize;
            assert_eq!(call!(rm_algebras_large_work_len, n, &raw mut got), 0, "{tag}");
            assert_eq!(got, want, "{tag}");
            rows += 1;
            continue;
        }
        let g: Vec<i8> = f[3].split(' ').map(|v| v.parse().unwrap()).collect();
        match f[0] {
            "large_fast_multiplication_count" => {
                let want = f[6].parse::<u64>().unwrap();
                let mut got = 0_u64;
                assert_eq!(
                    call!(
                        rm_algebras_large_fast_multiplication_count,
                        g.as_ptr(),
                        g.len(),
                        &raw mut got
                    ),
                    0,
                    "{tag}"
                );
                assert_eq!(got, want, "{tag}");
            }
            "large_multiplication_count" => {
                let want = f[6].parse::<u64>().unwrap();
                let mut got = 0_u64;
                assert_eq!(
                    call!(
                        rm_algebras_large_multiplication_count,
                        g.as_ptr(),
                        g.len(),
                        &raw mut got
                    ),
                    0,
                    "{tag}"
                );
                assert_eq!(got, want, "{tag}");
            }
            "norm_large" => {
                let a = parse_f64(f[4]);
                let want = parse_f64(f[6])[0];
                let mut got = 0.0_f64;
                assert_eq!(
                    call!(rm_algebras_norm_large, g.as_ptr(), g.len(), a.as_ptr(), a.len(), &raw mut got),
                    0,
                    "{tag}"
                );
                assert!((got - want).abs() <= 1e-9, "{tag}: got {got} want {want}");
                let a32 = parse_f32(f[4]);
                let mut got32 = 0.0_f32;
                assert_eq!(
                    call!(
                        rm_algebras_norm_large_f32,
                        g.as_ptr(),
                        g.len(),
                        a32.as_ptr(),
                        a32.len(),
                        &raw mut got32
                    ),
                    0,
                    "{tag} f32"
                );
                assert!((f64::from(got32) - want).abs() <= 1e-3, "{tag} f32: got {got32} want {want}");
            }
            "conj_large" => {
                let a = parse_f64(f[4]);
                let want = parse_f64(f[6]);
                let mut out = vec![0.0_f64; a.len()];
                assert_eq!(
                    call!(
                        rm_algebras_conj_large,
                        g.as_ptr(),
                        g.len(),
                        a.as_ptr(),
                        a.len(),
                        out.as_mut_ptr(),
                        out.len()
                    ),
                    0,
                    "{tag}"
                );
                for (o, w) in out.iter().zip(&want) {
                    assert!((o - w).abs() <= 1e-9, "{tag}");
                }
                let a32 = parse_f32(f[4]);
                let mut out32 = vec![0.0_f32; a32.len()];
                assert_eq!(
                    call!(
                        rm_algebras_conj_large_f32,
                        g.as_ptr(),
                        g.len(),
                        a32.as_ptr(),
                        a32.len(),
                        out32.as_mut_ptr(),
                        out32.len()
                    ),
                    0,
                    "{tag} f32"
                );
                for (o, w) in out32.iter().zip(&want) {
                    assert!((f64::from(*o) - w).abs() <= 1e-3, "{tag} f32");
                }
            }
            "mul_large" | "mul_large_fast" | "mul_large_direct" => {
                let (a, b, want) = (parse_f64(f[4]), parse_f64(f[5]), parse_f64(f[6]));
                let mut wlen = 0_usize;
                assert_eq!(call!(rm_algebras_large_work_len, a.len(), &raw mut wlen), 0);
                let mut out = vec![0.0_f64; a.len()];
                let mut work = vec![0.0_f64; wlen];
                let code = match f[0] {
                    "mul_large" => call!(
                        rm_algebras_mul_large,
                        g.as_ptr(),
                        g.len(),
                        a.as_ptr(),
                        a.len(),
                        b.as_ptr(),
                        b.len(),
                        out.as_mut_ptr(),
                        out.len(),
                        work.as_mut_ptr(),
                        work.len()
                    ),
                    "mul_large_fast" => call!(
                        rm_algebras_mul_large_fast,
                        g.as_ptr(),
                        g.len(),
                        a.as_ptr(),
                        a.len(),
                        b.as_ptr(),
                        b.len(),
                        out.as_mut_ptr(),
                        out.len(),
                        work.as_mut_ptr(),
                        work.len()
                    ),
                    _ => call!(
                        rm_algebras_mul_large_direct,
                        g.as_ptr(),
                        g.len(),
                        a.as_ptr(),
                        a.len(),
                        b.as_ptr(),
                        b.len(),
                        out.as_mut_ptr(),
                        out.len()
                    ),
                };
                assert_eq!(code, 0, "{tag}");
                for (o, w) in out.iter().zip(&want) {
                    assert!((o - w).abs() <= 1e-9, "{tag}");
                }

                let (a32, b32) = (parse_f32(f[4]), parse_f32(f[5]));
                let mut out32 = vec![0.0_f32; a32.len()];
                let mut work32 = vec![0.0_f32; wlen];
                let code32 = match f[0] {
                    "mul_large" => call!(
                        rm_algebras_mul_large_f32,
                        g.as_ptr(),
                        g.len(),
                        a32.as_ptr(),
                        a32.len(),
                        b32.as_ptr(),
                        b32.len(),
                        out32.as_mut_ptr(),
                        out32.len(),
                        work32.as_mut_ptr(),
                        work32.len()
                    ),
                    "mul_large_fast" => call!(
                        rm_algebras_mul_large_fast_f32,
                        g.as_ptr(),
                        g.len(),
                        a32.as_ptr(),
                        a32.len(),
                        b32.as_ptr(),
                        b32.len(),
                        out32.as_mut_ptr(),
                        out32.len(),
                        work32.as_mut_ptr(),
                        work32.len()
                    ),
                    _ => call!(
                        rm_algebras_mul_large_direct_f32,
                        g.as_ptr(),
                        g.len(),
                        a32.as_ptr(),
                        a32.len(),
                        b32.as_ptr(),
                        b32.len(),
                        out32.as_mut_ptr(),
                        out32.len()
                    ),
                };
                assert_eq!(code32, 0, "{tag} f32");
                for (o, w) in out32.iter().zip(&want) {
                    assert!((f64::from(*o) - w).abs() <= 1e-3, "{tag} f32");
                }
            }
            other => panic!("unknown function {other}"),
        }
        rows += 1;
    }
    assert_eq!(rows, 162);
}

#[test]
fn invalid_inputs_and_null_pointers() {
    let mut detail = RmAlgebrasErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
    let bad_g = [0_i8];
    let a = [1.0_f64, 2.0];
    let b = [3.0_f64, 4.0];
    let mut out = [0.0_f64; 2];
    let mut work = [0.0_f64; 4];
    // SAFETY: valid pointers; bad gamma triggers INVALID_INPUT.
    let code = unsafe {
        rm_algebras_mul_large(
            bad_g.as_ptr(),
            bad_g.len(),
            a.as_ptr(),
            a.len(),
            b.as_ptr(),
            b.len(),
            out.as_mut_ptr(),
            out.len(),
            work.as_mut_ptr(),
            work.len(),
            &raw mut detail,
        )
    };
    assert_eq!(code & 255, RM_ALGEBRAS_INVALID_INPUT);
    assert_eq!(detail.code, code);
    assert_eq!(
        call!(
            rm_algebras_mul_large,
            null(),
            1,
            a.as_ptr(),
            2,
            b.as_ptr(),
            2,
            out.as_mut_ptr(),
            2,
            work.as_mut_ptr(),
            4
        ) & 255,
        RM_ALGEBRAS_NULL_POINTER
    );
    assert_eq!(
        call!(rm_algebras_large_work_len, 8, null_mut()) & 255,
        RM_ALGEBRAS_NULL_POINTER
    );
    let mut count = 0_u64;
    assert_eq!(
        call!(
            rm_algebras_large_multiplication_count,
            bad_g.as_ptr(),
            1,
            &raw mut count
        ) & 255,
        RM_ALGEBRAS_INVALID_INPUT
    );
}

//! Tests of the large-dimension C API functions: replay of `tests/fixtures/large.tsv` for both
//! `f64` and `f32`, plus null pointer and invalid input checks.

use core::ptr::{null, null_mut};
use ricemath_algebras_capi::*;

type Res<T = ()> = Result<T, Box<dyn core::error::Error>>;

macro_rules! call {
    ($f:ident $(, $a:expr)* $(,)?) => {{
        // SAFETY: pointers are valid for their counts or null on purpose.
        unsafe { $f($($a,)* null_mut()) }
    }};
}

fn parse_f64(s: &str) -> Res<Vec<f64>> {
    s.split(' ')
        .map(|v| Ok(f64::from(v.parse::<i32>()?)))
        .collect()
}

fn parse_f32(s: &str) -> Res<Vec<f32>> {
    s.split(' ')
        .map(|v| Ok(f32::from(v.parse::<i16>()?)))
        .collect()
}

fn check_close_f64(got: &[f64], want: &[f64], tag: &str) {
    assert_eq!(got.len(), want.len(), "{tag}");
    for (o, w) in got.iter().zip(want) {
        assert!((o - w).abs() <= 1e-9, "{tag}: got {o} want {w}");
    }
}

fn check_close_f32(got: &[f32], want: &[f64], tag: &str) {
    assert_eq!(got.len(), want.len(), "{tag} f32");
    for (o, w) in got.iter().zip(want) {
        assert!(
            (f64::from(*o) - w).abs() <= 1e-3,
            "{tag} f32: got {o} want {w}"
        );
    }
}

fn col<'a>(f: &[&'a str], i: usize) -> Res<&'a str> {
    f.get(i).copied().ok_or_else(|| "missing column".into())
}

fn check_mul_f64(kind: &str, g: &[i8], a: &[f64], b: &[f64], want: &[f64], tag: &str) {
    let mut wlen = 0_usize;
    assert_eq!(call!(rm_algebras_large_work_len, a.len(), &raw mut wlen), 0);
    let mut out = vec![0.0_f64; a.len()];
    let mut work = vec![0.0_f64; wlen];
    let code = match kind {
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
    check_close_f64(&out, want, tag);
}

fn check_mul_f32(kind: &str, g: &[i8], a: &[f32], b: &[f32], want: &[f64], tag: &str) {
    let mut wlen = 0_usize;
    assert_eq!(call!(rm_algebras_large_work_len, a.len(), &raw mut wlen), 0);
    let mut out = vec![0.0_f32; a.len()];
    let mut work = vec![0.0_f32; wlen];
    let code = match kind {
        "mul_large" => call!(
            rm_algebras_mul_large_f32,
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
            rm_algebras_mul_large_fast_f32,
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
            rm_algebras_mul_large_direct_f32,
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
    assert_eq!(code, 0, "{tag} f32");
    check_close_f32(&out, want, tag);
}

fn check_unary_row(kind: &str, g: &[i8], f: &[&str], tag: &str) -> Res {
    let (a, want) = (parse_f64(col(f, 4)?)?, parse_f64(col(f, 6)?)?);
    let a32 = parse_f32(col(f, 4)?)?;
    if kind == "norm_large" {
        let (mut got, mut got32) = (0.0_f64, 0.0_f32);
        assert_eq!(
            call!(
                rm_algebras_norm_large,
                g.as_ptr(),
                g.len(),
                a.as_ptr(),
                a.len(),
                &raw mut got
            ),
            0,
            "{tag}"
        );
        check_close_f64(&[got], &want, tag);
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
            "{tag}"
        );
        check_close_f32(&[got32], &want, tag);
        return Ok(());
    }
    let (mut out, mut out32) = (vec![0.0_f64; a.len()], vec![0.0_f32; a32.len()]);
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
    check_close_f64(&out, &want, tag);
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
        "{tag}"
    );
    check_close_f32(&out32, &want, tag);
    Ok(())
}

fn check_count_row(kind: &str, g: &[i8], want: u64, tag: &str) {
    let mut got = 0_u64;
    let code = if kind == "large_fast_multiplication_count" {
        call!(
            rm_algebras_large_fast_multiplication_count,
            g.as_ptr(),
            g.len(),
            &raw mut got
        )
    } else {
        call!(
            rm_algebras_large_multiplication_count,
            g.as_ptr(),
            g.len(),
            &raw mut got
        )
    };
    assert_eq!(code, 0, "{tag}");
    assert_eq!(got, want, "{tag}");
}

#[test]
fn replay_large_fixture_f64_and_f32() -> Res {
    let text = std::fs::read_to_string("../tests/fixtures/large.tsv")?;
    let mut rows = 0_usize;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let kind = col(&f, 0)?;
        let tag = format!("{kind} {} {}", col(&f, 1)?, col(&f, 2)?);
        if kind == "large_work_len" {
            let n = 1_usize << col(&f, 1)?.parse::<usize>()?;
            let mut got = 0_usize;
            assert_eq!(
                call!(rm_algebras_large_work_len, n, &raw mut got),
                0,
                "{tag}"
            );
            assert_eq!(got, col(&f, 6)?.parse::<usize>()?, "{tag}");
        } else {
            let g: Vec<i8> = col(&f, 3)?
                .split(' ')
                .map(|v| Ok(v.parse::<i8>()?))
                .collect::<Res<_>>()?;
            match kind {
                "large_fast_multiplication_count" | "large_multiplication_count" => {
                    check_count_row(kind, &g, col(&f, 6)?.parse()?, &tag);
                }
                "norm_large" | "conj_large" => check_unary_row(kind, &g, &f, &tag)?,
                "mul_large" | "mul_large_fast" | "mul_large_direct" => {
                    let want = parse_f64(col(&f, 6)?)?;
                    check_mul_f64(
                        kind,
                        &g,
                        &parse_f64(col(&f, 4)?)?,
                        &parse_f64(col(&f, 5)?)?,
                        &want,
                        &tag,
                    );
                    check_mul_f32(
                        kind,
                        &g,
                        &parse_f32(col(&f, 4)?)?,
                        &parse_f32(col(&f, 5)?)?,
                        &want,
                        &tag,
                    );
                }
                other => return Err(format!("unknown function {other}").into()),
            }
        }
        rows += 1;
    }
    assert_eq!(rows, 162);
    Ok(())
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
    let (a, b) = ([1.0_f64, 2.0], [3.0_f64, 4.0]);
    let (mut out, mut work) = ([0.0_f64; 2], [0.0_f64; 4]);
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

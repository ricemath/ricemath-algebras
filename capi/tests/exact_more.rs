//! Exact division, determinant and uncertain quotient of the C library: reference rows and bad input.
#![cfg(test)]
use core::ptr::null_mut;
use ricemath_algebras_capi::*;

fn ratio(text: &str) -> RmAlgebrasRatio {
    let (n, d) = text.split_once('/').unwrap();
    RmAlgebrasRatio {
        num: n.parse().unwrap(),
        den: d.parse().unwrap(),
    }
}

type Rs = [RmAlgebrasRatio];

fn inverse(sig: &[i8], a: &Rs, out: &mut Rs) -> i32 {
    // SAFETY: valid pointers and lengths.
    unsafe {
        rm_algebras_inverse_exact(
            sig.as_ptr(),
            sig.len(),
            a.as_ptr(),
            a.len(),
            out.as_mut_ptr(),
            out.len(),
            null_mut(),
        )
    }
}

fn quotient(right: bool, sig: &[i8], a: &Rs, b: &Rs, out: &mut Rs) -> i32 {
    let f = if right {
        rm_algebras_div_right_exact
    } else {
        rm_algebras_div_left_exact
    };
    // SAFETY: valid pointers and lengths.
    unsafe {
        f(
            sig.as_ptr(),
            sig.len(),
            a.as_ptr(),
            a.len(),
            b.as_ptr(),
            b.len(),
            out.as_mut_ptr(),
            out.len(),
            null_mut(),
        )
    }
}

fn sedenion(determinant: bool, v: &Rs, out: &mut RmAlgebrasRatio) -> i32 {
    let f = if determinant {
        rm_algebras_left_determinant
    } else {
        rm_algebras_zero_divisor_quartic
    };
    // SAFETY: valid pointers and lengths.
    unsafe { f(v.as_ptr(), v.len(), out, null_mut()) }
}

/// Decodes `n/d,0/1;...` (radicand 0 rows: the second part is always 0/1).
fn decode(text: &str) -> Vec<RmAlgebrasRatio> {
    text.split(';')
        .map(|v| ratio(v.split_once(',').unwrap().0))
        .collect()
}

// Given the exact reference rows over fractions, when the C functions run, then each result is equal.
#[test]
fn coefficient_rows_replay() {
    let mut count = 0;
    for line in include_str!("../../tests/fixtures/coefficients.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
        .skip(1)
    {
        let row: Vec<_> = line.split('\t').collect();
        if row[1] != "0" || row[0] == "mul" {
            continue;
        }
        let sig: Vec<i8> = if row[2] == "-" {
            vec![]
        } else {
            row[2].split(',').map(|x| x.parse().unwrap()).collect()
        };
        let (a, b) = (decode(row[3]), decode(row[4]));
        let mut out = vec![RmAlgebrasRatio { num: 7, den: 7 }; a.len()];
        let rc = match row[0] {
            "inverse_exact" => inverse(&sig, &b, &mut out),
            "div_right_exact" => quotient(true, &sig, &a, &b, &mut out),
            "div_left_exact" => quotient(false, &sig, &a, &b, &mut out),
            other => panic!("unknown function {other}"),
        };
        if row[5] == "NoValue" {
            assert_eq!(rc & 255, 2, "{row:?}");
        } else {
            assert_eq!(rc, 0, "{row:?}");
            let want = decode(row[5]);
            assert!(
                out.iter()
                    .zip(&want)
                    .all(|(x, y)| (x.num, x.den) == (y.num, y.den)),
                "{row:?}"
            );
        }
        count += 1;
    }
    assert!(count > 20);
}

// Given the sedenion reference rows, when the quartic and the determinant run, then each is equal.
#[test]
fn sedenion_rows_replay() {
    let mut count = 0;
    for line in include_str!("../../tests/fixtures/sedenion.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
        .skip(1)
    {
        let row: Vec<_> = line.split('\t').collect();
        if row[0] != "zero_divisor_quartic" && row[0] != "left_determinant" {
            continue;
        }
        let v: Vec<RmAlgebrasRatio> = row[3]
            .split(';')
            .map(|x| RmAlgebrasRatio {
                num: x.parse().unwrap(),
                den: 1,
            })
            .collect();
        let mut out = RmAlgebrasRatio { num: 9, den: 9 };
        let rc = sedenion(row[0] == "left_determinant", &v, &mut out);
        assert_eq!(rc, 0, "{row:?}");
        assert_eq!((out.num, out.den), (row[5].parse().unwrap(), 1), "{row:?}");
        count += 1;
    }
    assert!(count > 10);
}

// Given a short sedenion or a zero divisor, when called, then the code is an error and out stays.
#[test]
fn invalid_inputs_are_errors() {
    let v = [RmAlgebrasRatio { num: 1, den: 1 }; 3];
    let mut out = RmAlgebrasRatio { num: 5, den: 1 };
    // SAFETY: valid pointers and lengths.
    let rc = unsafe { rm_algebras_left_determinant(v.as_ptr(), 3, &raw mut out, null_mut()) };
    assert_ne!(rc, 0);
    assert_eq!(out.num, 5);
    let sig = [1_i8];
    let zero = [RmAlgebrasRatio { num: 0, den: 1 }; 2];
    let mut o = [RmAlgebrasRatio { num: 5, den: 1 }; 2];
    // SAFETY: valid pointers and lengths.
    let rc = unsafe {
        rm_algebras_inverse_exact(
            sig.as_ptr(),
            1,
            zero.as_ptr(),
            2,
            o.as_mut_ptr(),
            2,
            null_mut(),
        )
    };
    assert_ne!(rc, 0);
    // SAFETY: a null pointer is allowed to be reported.
    let rc = unsafe {
        rm_algebras_associator_exact(
            sig.as_ptr(),
            1,
            core::ptr::null(),
            0,
            zero.as_ptr(),
            2,
            zero.as_ptr(),
            2,
            o.as_mut_ptr(),
            2,
            null_mut(),
        )
    };
    assert_ne!(rc, 0);
}

// Given the quotient and an expression with zero covariance, when called, then the value is the plain value and the covariance is 0.
#[test]
fn uncertain_functions_zero_covariance() {
    let sig = [-1_i8, -1];
    let (a, b) = ([1.0, 2.0, 3.0, 4.0], [0.5, -1.0, 2.0, 0.25]);
    let z = [0.0_f64; 16];
    for left in [false, true] {
        let (mut out, mut cov) = ([0.0; 4], [1.0; 16]);
        // SAFETY: valid pointers.
        let rc = unsafe {
            let f = if left {
                rm_algebras_div_left_u
            } else {
                rm_algebras_div_right_u
            };
            f(
                sig.as_ptr(),
                2,
                a.as_ptr(),
                z.as_ptr(),
                b.as_ptr(),
                z.as_ptr(),
                out.as_mut_ptr(),
                cov.as_mut_ptr(),
                null_mut(),
            )
        };
        assert_eq!(rc, 0);
        assert!(cov.iter().all(|c| c.to_bits() == 0));
        let mut inv = [0.0_f64; 4];
        // SAFETY: valid pointers.
        let rc = unsafe {
            rm_algebras_div_right_u(
                sig.as_ptr(),
                2,
                a.as_ptr(),
                z.as_ptr(),
                b.as_ptr(),
                z.as_ptr(),
                inv.as_mut_ptr(),
                cov.as_mut_ptr(),
                null_mut(),
            )
        };
        assert_eq!(rc, 0);
        if !left {
            assert_eq!(out.map(f64::to_bits), inv.map(f64::to_bits));
        }
    }
}

// Given an expression x*x with a variance, when evaluated, then the covariance is (2x)^2 variance.
#[test]
fn evaluate_u_propagates_and_rejects_bad_steps() {
    // x * x with unit variance on a real input: steps Input(0) Input(0) Mul.
    let rsig: [i8; 0] = [];
    let steps = [0_i32, 0, -1];
    let (x, cx) = ([2.0_f64], [0.25_f64]);
    let (mut out, mut cov) = ([0.0_f64], [0.0_f64]);
    // SAFETY: valid pointers; the empty signature has length 0 but a non-null pointer.
    let rc = unsafe {
        rm_algebras_evaluate_u(
            rsig.as_ptr(),
            0,
            steps.as_ptr(),
            3,
            x.as_ptr(),
            cx.as_ptr(),
            1,
            out.as_mut_ptr(),
            cov.as_mut_ptr(),
            null_mut(),
        )
    };
    assert_eq!(rc, 0);
    assert!((out[0] - 4.0).abs() < 1e-12);
    assert!(
        (cov[0] - 4.0).abs() < 1e-9,
        "var of x^2 is (2x)^2 * 0.25 = 4, got {}",
        cov[0]
    );
    // A bad step list is an error.
    let bad = [-1_i32];
    // SAFETY: valid pointers.
    let rc = unsafe {
        rm_algebras_evaluate_u(
            rsig.as_ptr(),
            0,
            bad.as_ptr(),
            1,
            x.as_ptr(),
            cx.as_ptr(),
            1,
            out.as_mut_ptr(),
            cov.as_mut_ptr(),
            null_mut(),
        )
    };
    assert_ne!(rc, 0);
}

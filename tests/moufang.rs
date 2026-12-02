//! Fixture replay and algebraic properties of the Moufang identity defects.
#[cfg(test)]
mod common;

use ricemath_algebras::division::{moufang_left, moufang_middle, moufang_right};
use ricemath_algebras::properties::is_alternative;
use ricemath_algebras::{Error, Float, Scalar, Signature};

type Fun<S> = fn(&Signature, &[S], &[S], &[S], &mut [S]) -> Result<(), Error>;

/// A small pseudo-random integer in -50..=50 (a linear congruential generator).
fn next(state: &mut u64) -> i32 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    i32::try_from((*state >> 33) % 101).unwrap() - 50
}

fn triple<S: Scalar>(state: &mut u64, n: usize, conv: fn(i32) -> S) -> (Vec<S>, Vec<S>, Vec<S>) {
    let mut v = |state: &mut u64| (0..n).map(|_| conv(next(state))).collect::<Vec<S>>();
    let x = v(state);
    let y = v(state);
    let z = v(state);
    (x, y, z)
}

fn run<S: Scalar>(f: Fun<S>, sig: &Signature, t: &(Vec<S>, Vec<S>, Vec<S>)) -> Vec<S> {
    common::ternary(sig, &t.0, &t.1, &t.2, f).unwrap()
}

fn replay(function: &str, f: Fun<i64>) {
    let t = common::Table::read_file("../data/moufang.tsv");
    let (cf, cc, cs, ca) = (
        t.col("function"),
        t.col("case"),
        t.col("sig"),
        t.col("args"),
    );
    let (ce, co, cx) = (t.col("error"), t.col("o"), t.col("x"));
    let (mut rows, mut errors) = (0, 0);
    for r in t.rows.iter().filter(|r| r[cf] == function) {
        rows += 1;
        let a = common::int_args(&r[ca]);
        let got = common::ternary(&common::sig(&r[cs]), &a[0], &a[1], &a[2], f);
        let at = format!("{function} {}", r[cc]);
        if r[ce] == "-" {
            let y = common::wide(&got.unwrap_or_else(|e| panic!("{at}: {e:?}")));
            assert_eq!(y, common::exact(&r[co]), "{at}: o");
            assert_eq!(y, common::exact(&r[cx]), "{at}: x");
        } else {
            errors += 1;
            match r[ce].strip_prefix("InvalidInput:") {
                Some(name) => assert!(
                    matches!(&got, Err(Error::InvalidInput { name: n, .. }) if *n == name),
                    "{at}: {got:?}"
                ),
                None => assert!(matches!(got, Err(Error::NoValue { .. })), "{at}: {got:?}"),
            }
        }
    }
    assert_eq!((rows, errors), (12, 2));
}

#[test]
fn exact_rows_replay() {
    replay("moufang_left", moufang_left::<i64>);
    replay("moufang_right", moufang_right::<i64>);
    replay("moufang_middle", moufang_middle::<i64>);
}

/// Every signature of at most 4 levels, gammas in {-1, 0, 1}.
fn all_sigs() -> Vec<Signature> {
    let mut out = vec![Signature::REAL];
    let mut gs: Vec<Vec<i8>> = vec![Vec::new()];
    for _ in 0..4 {
        gs = gs
            .iter()
            .flat_map(|g| {
                [-1_i8, 0, 1].map(|c| {
                    let mut h = g.clone();
                    h.push(c);
                    h
                })
            })
            .collect();
        out.extend(gs.iter().map(|g| Signature::new(g).unwrap()));
    }
    out
}

const FUNS: [Fun<i64>; 3] = [
    moufang_left::<i64>,
    moufang_right::<i64>,
    moufang_middle::<i64>,
];

#[test]
fn alternative_signatures_give_zero() {
    let mut state = 7_u64;
    let mut checked = 0;
    for sig in all_sigs().iter().filter(|s| is_alternative(s)) {
        for _ in 0..20 {
            let t = triple(&mut state, sig.dim(), i64::from);
            for f in FUNS {
                assert!(run(f, sig, &t).iter().all(|&v| v == 0), "{sig:?}");
            }
        }
        checked += 1;
    }
    assert!(checked >= 4);
}

#[test]
fn f64_of_integers_equals_i64() {
    let mut state = 11_u64;
    for sig in all_sigs().iter().filter(|s| !is_alternative(s)).take(12) {
        let ti = triple(&mut state, sig.dim(), i64::from);
        let conv = |v: &[i64]| -> Vec<f64> {
            v.iter()
                .map(|&c| f64::from(i32::try_from(c).unwrap()))
                .collect()
        };
        let tf: (Vec<f64>, Vec<f64>, Vec<f64>) = (conv(&ti.0), conv(&ti.1), conv(&ti.2));
        let funs_f: [Fun<f64>; 3] = [
            moufang_left::<f64>,
            moufang_right::<f64>,
            moufang_middle::<f64>,
        ];
        for (fi, ff) in FUNS.into_iter().zip(funs_f) {
            let a = run(fi, sig, &ti);
            let b = run(ff, sig, &tf);
            assert!(
                conv(&a)
                    .iter()
                    .zip(&b)
                    .all(|(p, q)| p.to_bits() == q.to_bits())
            );
        }
    }
}

#[test]
fn f32_octonion_within_bound() {
    let sig = Signature::new(&[-1, -1, -1]).unwrap();
    let mut state = 3_u64;
    let to32 = |c: i32| <f32 as Float>::from_f64(f64::from(c) / 50.0);
    for _ in 0..20 {
        let t = triple(&mut state, sig.dim(), to32);
        let sum = |v: &[f32]| v.iter().map(|c| c.to_f64().abs()).sum::<f64>();
        let bound = 1024.0 * common::eps::<f32>() * sum(&t.0) * sum(&t.1) * sum(&t.2) * sum(&t.2);
        let funs_f: [Fun<f32>; 3] = [
            moufang_left::<f32>,
            moufang_right::<f32>,
            moufang_middle::<f32>,
        ];
        for f in funs_f {
            assert!(
                run(f, &sig, &t)
                    .iter()
                    .all(|c| common::within(c.to_f64().abs(), bound))
            );
        }
    }
}

#[test]
fn bad_arguments() {
    let q = Signature::QUATERNION;
    let (a, short) = ([1_i64; 4], [1_i64; 3]);
    for f in FUNS {
        let mut out = [0_i64; 3];
        assert!(matches!(
            f(&q, &a, &a, &a, &mut out),
            Err(Error::InvalidInput { .. })
        ));
        let mut out = [0_i64; 4];
        assert!(matches!(
            f(&q, &short, &a, &a, &mut out),
            Err(Error::InvalidInput { .. })
        ));
    }
}

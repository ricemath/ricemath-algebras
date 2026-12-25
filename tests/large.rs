//! Tests of the module `large` (spec/large.yaml): equality with the direct product and with
//! `cd::mul`, the fixture replay of tests/fixtures/large.tsv, the float error bounds, the count
//! of multiplications and the input checks.

use ricemath_algebras::large::{
    conj_large, large_fast_multiplication_count, large_multiplication_count, large_work_len,
    mul_large, mul_large_direct, mul_large_fast, norm_large,
};
use ricemath_algebras::{Error, Signature, cd};

fn next(s: &mut u64) -> u64 {
    *s = s
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *s >> 33
}

fn ints(n: usize, s: &mut u64, range: u64) -> Vec<i64> {
    let r = i64::try_from(range).unwrap();
    (0..n)
        .map(|_| i64::try_from(next(s) % (2 * range + 1)).unwrap() - r)
        .collect()
}

fn mixed(levels: usize, s: &mut u64) -> Vec<i8> {
    (0..levels)
        .map(|_| if next(s) & 1 == 0 { -1 } else { 1 })
        .collect()
}

/// Exact conversion of an `i64` (the two halves are exactly representable).
fn to_f64(v: i64) -> f64 {
    f64::from(i32::try_from(v >> 32).unwrap()) * 4_294_967_296.0
        + f64::from(u32::try_from(v & 0xffff_ffff).unwrap())
}

fn fast(g: &[i8], a: &[i64], b: &[i64]) -> Vec<i64> {
    let n = a.len();
    let mut out = vec![0; n];
    let mut work = vec![0; large_work_len(n)];
    mul_large_fast(g, a, b, &mut out, &mut work).unwrap();
    out
}

fn direct(g: &[i8], a: &[i64], b: &[i64]) -> Vec<i64> {
    let mut out = vec![0; a.len()];
    mul_large_direct(g, a, b, &mut out).unwrap();
    out
}

#[test]
fn given_random_integers_when_mul_large_and_direct_run_then_equal_for_n_2_to_512() {
    let mut s = 99;
    for lv in 1..=9_usize {
        let n = 1 << lv;
        let mut lists = vec![vec![-1_i8; lv], vec![1_i8; lv]];
        lists.extend((0..20).map(|_| mixed(lv, &mut s)));
        for g in lists {
            let (a, b) = (ints(n, &mut s, 50), ints(n, &mut s, 50));
            let want = direct(&g, &a, &b);
            assert_eq!(fast(&g, &a, &b), want, "fast N={n} {g:?}");
            let mut out = vec![0; n];
            let mut work = vec![0; large_work_len(n)];
            mul_large(&g, &a, &b, &mut out, &mut work).unwrap();
            assert_eq!(out, want, "mul_large N={n} {g:?}");
        }
    }
}

#[test]
fn given_n_1024_when_mul_large_runs_then_it_equals_the_direct_product() {
    let mut s = 5;
    for g in [vec![-1_i8; 10], mixed(10, &mut s)] {
        let (a, b) = (ints(1024, &mut s, 9), ints(1024, &mut s, 9));
        assert_eq!(fast(&g, &a, &b), direct(&g, &a, &b));
    }
}

#[test]
fn given_n_up_to_64_when_mul_large_runs_then_it_equals_cd_mul() {
    let mut s = 3;
    for lv in 1..=6_usize {
        let n = 1 << lv;
        for _ in 0..5 {
            let g = mixed(lv, &mut s);
            let sig = Signature::new(&g).unwrap();
            let (a, b) = (ints(n, &mut s, 40), ints(n, &mut s, 40));
            let mut want = vec![0; n];
            cd::mul(&sig, &a, &b, &mut want).unwrap();
            assert_eq!(fast(&g, &a, &b), want);
            let mut c = vec![0; n];
            conj_large(&g, &a, &mut c).unwrap();
            let mut cw = vec![0; n];
            cd::conj(&sig, &a, &mut cw).unwrap();
            assert_eq!(c, cw);
            assert_eq!(norm_large(&g, &a).unwrap(), cd::norm(&sig, &a).unwrap());
        }
    }
}

#[test]
fn given_the_oracle_fixture_when_replayed_then_every_row_is_equal() {
    let text = std::fs::read_to_string("tests/fixtures/large.tsv").unwrap();
    let parse = |f: &str| -> Vec<i64> { f.split(' ').map(|v| v.parse().unwrap()).collect() };
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let tag = format!("{} {} {}", f[0], f[1], f[2]);
        let want = parse(f[6]);
        if f[0] == "large_work_len" {
            assert_eq!(
                large_work_len(1 << f[1].parse::<usize>().unwrap()),
                usize::try_from(want[0]).unwrap()
            );
            rows += 1;
            continue;
        }
        let g: Vec<i8> = f[3].split(' ').map(|v| v.parse().unwrap()).collect();
        match f[0] {
            "large_fast_multiplication_count" => {
                assert_eq!(
                    large_fast_multiplication_count(&g).unwrap(),
                    u64::try_from(want[0]).unwrap(),
                    "{tag}"
                );
            }
            "large_multiplication_count" => {
                assert_eq!(
                    large_multiplication_count(&g).unwrap(),
                    u64::try_from(want[0]).unwrap(),
                    "{tag}"
                );
            }
            "norm_large" => assert_eq!(norm_large(&g, &parse(f[4])).unwrap(), want[0], "{tag}"),
            "conj_large" => {
                let a = parse(f[4]);
                let mut out = vec![0; a.len()];
                conj_large(&g, &a, &mut out).unwrap();
                assert_eq!(out, want, "{tag}");
            }
            "mul_large" | "mul_large_fast" | "mul_large_direct" => {
                let (a, b) = (parse(f[4]), parse(f[5]));
                let mut out = vec![0; a.len()];
                let mut work = vec![0; large_work_len(a.len())];
                match f[0] {
                    "mul_large" => mul_large(&g, &a, &b, &mut out, &mut work).unwrap(),
                    "mul_large_fast" => mul_large_fast(&g, &a, &b, &mut out, &mut work).unwrap(),
                    _ => mul_large_direct(&g, &a, &b, &mut out).unwrap(),
                }
                assert_eq!(out, want, "{tag}");
            }
            other => panic!("unknown function {other}"),
        }
        rows += 1;
    }
    assert_eq!(rows, 162);
}

/// Largest `|err| / (eps scale)` over the components, `scale_i = sum |a_j b_k|` of output `i`.
fn worst<F: Fn(&[f64], &[f64]) -> Vec<f64>>(lv: usize, seed: u64, eps: f64, run: F) -> f64 {
    let n = 1 << lv;
    let mut s = seed;
    let g = vec![-1_i8; lv];
    let (ai, bi) = (ints(n, &mut s, 30_000_000), ints(n, &mut s, 30_000_000));
    let exact = direct(&g, &ai, &bi);
    let a: Vec<f64> = ai.iter().map(|&v| to_f64(v) / 33_554_432.0).collect();
    let b: Vec<f64> = bi.iter().map(|&v| to_f64(v) / 33_554_432.0).collect();
    let mut scale = vec![0.0_f64; n];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            scale[i ^ j] += (x * y).abs();
        }
    }
    let got = run(&a, &b);
    (0..n)
        .map(|i| {
            (got[i] - to_f64(exact[i]) / (33_554_432.0 * 33_554_432.0)).abs() / (eps * scale[i])
        })
        .fold(0.0, f64::max)
}

fn run_f64(fast_method: bool, g: &[i8]) -> impl Fn(&[f64], &[f64]) -> Vec<f64> + '_ {
    move |a, b| {
        let n = a.len();
        let mut out = vec![0.0; n];
        let mut work = vec![0.0; large_work_len(n)];
        if fast_method {
            mul_large_fast(g, a, b, &mut out, &mut work).unwrap();
        } else {
            mul_large_direct(g, a, b, &mut out).unwrap();
        }
        out
    }
}

#[test]
fn given_f64_data_when_multiplied_then_the_error_stays_below_the_stated_bound() {
    // The bound is in units of eps * (sum of |a_j b_k| of the output component).
    let (mut wd, mut wf) = (0.0_f64, 0.0_f64);
    for lv in 3..=10_usize {
        let g = vec![-1_i8; lv];
        for seed in 1..=3 {
            wd = wd.max(worst(lv, seed, f64::EPSILON, run_f64(false, &g)));
            wf = wf.max(worst(lv, seed, f64::EPSILON, run_f64(true, &g)));
        }
    }
    println!("MEASURED direct {wd} fast {wf}");
    assert!(wd <= 4.0, "direct {wd}");
    assert!(wf <= 16.0, "fast {wf}");
}

#[test]
fn given_f32_data_when_multiplied_then_the_result_is_close_to_the_f64_result() {
    let mut s = 8;
    let g = vec![-1_i8; 7];
    let (ai, bi) = (ints(128, &mut s, 100), ints(128, &mut s, 100));
    let want = direct(&g, &ai, &bi);
    let a: Vec<f32> = ai
        .iter()
        .map(|&v| f32::from(i16::try_from(v).unwrap()))
        .collect();
    let b: Vec<f32> = bi
        .iter()
        .map(|&v| f32::from(i16::try_from(v).unwrap()))
        .collect();
    let mut out = vec![0.0_f32; 128];
    let mut work = vec![0.0_f32; large_work_len(128)];
    mul_large(&g, &a, &b, &mut out, &mut work).unwrap();
    for (o, w) in out.iter().zip(&want) {
        assert!((f64::from(*o) - to_f64(*w)).abs() <= 1e-3 * (1.0 + to_f64(*w).abs()) + 128.0);
    }
}

#[test]
fn given_n_512_with_each_gamma_minus_one_when_counted_then_below_20000() {
    let g = [-1_i8; 9];
    let c = large_multiplication_count(&g).unwrap();
    assert!(c < 20000, "{c}");
    assert_eq!(c, large_fast_multiplication_count(&g).unwrap());
    assert_eq!(large_multiplication_count(&[-1; 2]).unwrap(), 16);
    assert_eq!(large_multiplication_count(&[-1; 4]).unwrap(), 178);
    assert!(large_multiplication_count(&[1; 5]).unwrap() < 1024);
}

#[test]
fn given_bad_inputs_when_called_then_each_limited_argument_gives_an_error() {
    let bad = |e: Error, name: &str| match e {
        Error::InvalidInput { name: n, .. } => assert_eq!(n, name),
        other => panic!("{other:?}"),
    };
    let mut work = vec![0_i64; 64];
    let mut out = vec![0_i64; 8];
    let a = vec![1_i64; 8];
    // N = 1 (no gamma), N = 8192 (13 gammas), a gamma of 0, a gamma of 2.
    bad(
        mul_large(&[], &[1], &[1], &mut out, &mut work).unwrap_err(),
        "gammas",
    );
    bad(
        mul_large_direct(&[-1; 13], &a, &a, &mut out).unwrap_err(),
        "gammas",
    );
    bad(
        mul_large(&[-1, 0, -1], &a, &a, &mut out, &mut work).unwrap_err(),
        "gammas",
    );
    bad(
        mul_large(&[-1, 2, -1], &a, &a, &mut out, &mut work).unwrap_err(),
        "gammas",
    );
    bad(norm_large(&[-1; 13], &a).unwrap_err(), "gammas");
    // lengths, short out, short work, NaN.
    bad(
        mul_large(&[-1; 3], &a[..4], &a, &mut out, &mut work).unwrap_err(),
        "a",
    );
    bad(
        mul_large(&[-1; 3], &a, &a[..6], &mut out, &mut work).unwrap_err(),
        "b",
    );
    bad(
        mul_large(&[-1; 3], &a, &a, &mut out[..7], &mut work).unwrap_err(),
        "out",
    );
    let a64 = vec![1_i64; 64];
    let mut o64 = vec![0_i64; 64];
    let mut short = vec![0_i64; large_work_len(64) - 1];
    bad(
        mul_large(&[-1; 6], &a64, &a64, &mut o64, &mut short).unwrap_err(),
        "work",
    );
    let mut nan = vec![1.0_f64; 8];
    nan[3] = f64::NAN;
    let mut fo = vec![0.0_f64; 8];
    bad(
        mul_large_direct(&[-1; 3], &nan, &nan, &mut fo).unwrap_err(),
        "a",
    );
    bad(conj_large(&[-1; 3], &a[..2], &mut out).unwrap_err(), "a");
    bad(conj_large(&[-1; 3], &a, &mut out[..2]).unwrap_err(), "out");
    // overflow is an error, never a wrapped value.
    let big = vec![i64::MAX; 8];
    assert!(matches!(
        mul_large(&[-1; 3], &big, &big, &mut out, &mut work),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(large_work_len(3), 0);
    assert_eq!(large_work_len(8192), 0);
    assert!(large_multiplication_count(&[0]).is_err());
}

#[test]
fn given_n_4096_when_multiplied_then_the_unit_is_a_unit() {
    let g = vec![-1_i8; 12];
    let mut one = vec![0_i64; 4096];
    one[0] = 1;
    let mut s = 4;
    let a = ints(4096, &mut s, 100);
    let mut work = vec![0_i64; large_work_len(4096)];
    let mut out = vec![0_i64; 4096];
    mul_large(&g, &a, &one, &mut out, &mut work).unwrap();
    assert_eq!(out, a);
    mul_large(&g, &one, &a, &mut out, &mut work).unwrap();
    assert_eq!(out, a);
}

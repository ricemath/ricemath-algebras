//! Fractions of any size (feature `exact`) and the `ExactScalar` functions.
#![cfg(feature = "exact")]

use ricemath_algebras::exact_scalar::{
    ExactScalar, associator_exact, conj_exact, inverse_exact, mul_exact, norm_exact,
};
use ricemath_algebras::{BigRatio, Error, Fraction, Signature, Surd};

const FIXTURE: &str = include_str!("fixtures/big.tsv");

fn rows(kinds: &[&str]) -> Vec<(String, Vec<String>)> {
    FIXTURE
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("kind"))
        .filter_map(|l| {
            let f: Vec<String> = l.split('\t').map(String::from).collect();
            kinds
                .contains(&f[0].as_str())
                .then(|| (f[0].clone(), f[1..].to_vec()))
        })
        .collect()
}

fn frac(text: &str) -> BigRatio {
    let (n, d) = text.split_once('/').unwrap();
    BigRatio::from_decimal(n, d).unwrap()
}

#[test]
fn given_big_integers_when_added_multiplied_then_they_match_python() {
    // Integers as fractions with denominator 1; the private integer has its own unit tests.
    let list = rows(&["add", "sub", "mul"]);
    assert!(list.len() > 50);
    for (kind, f) in list {
        let a = BigRatio::from_decimal(&f[0], "1").unwrap();
        let b = BigRatio::from_decimal(&f[1], "1").unwrap();
        let got = match kind.as_str() {
            "add" => &a + &b,
            "sub" => &a - &b,
            _ => &a * &b,
        };
        assert_eq!(got.numerator_decimal(), f[2]);
        assert_eq!(got.denominator_decimal(), "1");
    }
}

#[test]
fn given_big_fractions_when_operated_then_reduced_and_equal_to_python() {
    let list = rows(&["fadd", "fsub", "fmul", "fdiv"]);
    assert!(list.len() >= 40);
    for (kind, f) in list {
        let (a, b) = (frac(&f[0]), frac(&f[1]));
        let got = match kind.as_str() {
            "fadd" => &a + &b,
            "fsub" => &a - &b,
            "fmul" => &a * &b,
            _ => a.quotient(&b).unwrap(),
        };
        assert_eq!(got, frac(&f[2]), "{kind}");
        let text = format!("{}/{}", got.numerator_decimal(), got.denominator_decimal());
        assert_eq!(text, f[2]);
    }
    let zero = BigRatio::from_i64(0);
    assert!(matches!(
        BigRatio::from_i64(1).quotient(&zero),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn given_each_finite_f64_of_the_test_set_when_round_tripped_then_bits_equal() {
    let list = rows(&["f64_exact"]);
    assert!(list.len() > 60);
    for (_, f) in list {
        let bits = u64::from_str_radix(&f[0], 16).unwrap();
        let x = f64::from_bits(bits);
        let r = BigRatio::from_f64(x).unwrap();
        assert_eq!(r, frac(&f[2]), "exact value of {bits:016x}");
        // -0.0 has no fraction of its own: it returns as +0.0.
        let want = if x == 0.0 { 0 } else { bits };
        assert_eq!(r.to_f64().to_bits(), want, "round trip of {bits:016x}");
    }
    assert!(BigRatio::from_f64(f64::NAN).is_err());
    assert!(BigRatio::from_f64(f64::INFINITY).is_err());
}

#[test]
fn given_fractions_when_converted_to_f64_then_nearest_ties_to_even() {
    for (_, f) in rows(&["f64_round"]) {
        let got = frac(&f[0]).to_f64().to_bits();
        assert_eq!(format!("{got:016x}"), f[2], "{}", f[0]);
    }
    let huge = BigRatio::from_decimal(&"9".repeat(400), "1").unwrap();
    assert!(huge.to_f64().is_infinite());
}

#[test]
fn given_ratio_when_converted_then_it_comes_back_and_big_values_do_not_fit() {
    let r = Fraction::new(-12, 18).unwrap();
    assert_eq!(BigRatio::from_ratio(r).to_ratio(), Ok(r));
    let big = BigRatio::from_decimal(&"9".repeat(60), "7").unwrap();
    assert!(big.to_ratio().is_err());
    assert!(BigRatio::from_decimal("1", "0").is_err());
    assert!(BigRatio::from_decimal("x", "1").is_err());
    assert!(BigRatio::from_decimal("1", "-2").is_err());
    assert!(BigRatio::from_i64(1) < BigRatio::from_decimal("3", "2").unwrap());
}

fn quaternion(v: &[i64]) -> Vec<BigRatio> {
    v.iter().map(|&x| BigRatio::from_i64(x)).collect()
}

#[test]
fn given_big_quaternions_when_inverted_then_exact_even_where_i128_overflows() {
    let sig = Signature::QUATERNION;
    let mut a = quaternion(&[3, -4, 5, 7]);
    let b = quaternion(&[1, 2, -3, 4]);
    for _ in 0..80 {
        let mut out = vec![BigRatio::exact_zero(); 4];
        mul_exact(&sig, &a, &b, &mut out).unwrap();
        a = out;
    }
    assert!(a.iter().any(|x| x.to_ratio().is_err()));
    let mut inv = vec![BigRatio::exact_zero(); 4];
    inverse_exact(&sig, &a, &mut inv).unwrap();
    let mut prod = vec![BigRatio::exact_zero(); 4];
    mul_exact(&sig, &a, &inv, &mut prod).unwrap();
    assert_eq!(prod, quaternion(&[1, 0, 0, 0]));
    let mut z = vec![BigRatio::exact_zero(); 4];
    let zero = quaternion(&[0; 4]);
    assert!(matches!(
        inverse_exact(&sig, &zero, &mut z),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn given_the_scalar_types_when_used_then_results_agree_with_ratio() {
    let sig = Signature::OCTONION;
    let ai = [1_i64, -2, 3, 0, 5, -1, 2, 4];
    let bi = [2_i64, 1, -1, 3, 0, 2, -2, 1];
    let ci = [-1_i64, 4, 2, 1, 1, 0, 3, -3];
    let mut oi = [0_i64; 8];
    associator_exact(&sig, &ai, &bi, &ci, &mut oi).unwrap();
    let to_r = |v: &[i64]| -> Vec<Fraction> {
        v.iter()
            .map(|&x| Fraction::new(i128::from(x), 1).unwrap())
            .collect()
    };
    let to_b = |v: &[i64]| -> Vec<BigRatio> { v.iter().map(|&x| BigRatio::from_i64(x)).collect() };
    let mut or = vec![Fraction::exact_zero(); 8];
    associator_exact(&sig, &to_r(&ai), &to_r(&bi), &to_r(&ci), &mut or).unwrap();
    let mut ob = vec![BigRatio::exact_zero(); 8];
    associator_exact(&sig, &to_b(&ai), &to_b(&bi), &to_b(&ci), &mut ob).unwrap();
    assert!(oi.iter().any(|&x| x != 0), "octonions are not associative");
    for k in 0..8 {
        assert_eq!(or[k], Fraction::new(i128::from(oi[k]), 1).unwrap());
        assert_eq!(ob[k], BigRatio::from_i64(oi[k]));
    }
    let mut cj = [0_i64; 8];
    conj_exact(&sig, &ai, &mut cj).unwrap();
    assert_eq!(cj, [1, 2, -3, 0, -5, 1, -2, -4]);
    assert_eq!(norm_exact(&sig, &ai).unwrap(), 60);
    let one = Fraction::new(1, 1).unwrap();
    let s = Surd::<2>::new(one, one).unwrap();
    let zero = Surd::<2>::exact_zero();
    let mut out = [zero, zero];
    inverse_exact(&Signature::COMPLEX, &[s, zero], &mut out).unwrap();
    assert_eq!(out[0].exact_mul(&s), Some(Surd::<2>::exact_one()));
    // i64: an inexact quotient has no value.
    let mut i = [0_i64; 2];
    assert!(inverse_exact(&Signature::COMPLEX, &[1_i64, 1], &mut i).is_err());
}

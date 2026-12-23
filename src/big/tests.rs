//! Unit tests of the private big integer against `tests/fixtures/big.tsv` (Python integers).

use super::int::Int;
use super::uint::Nat;
use alloc::string::String;
use alloc::vec::Vec;

const FIXTURE: &str = include_str!("../../tests/fixtures/big.tsv");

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

#[test]
fn given_fixture_integers_when_operations_run_then_they_match_python() {
    let list = rows(&["add", "sub", "mul", "quot", "rem", "gcd"]);
    assert!(list.len() > 150);
    for (kind, f) in list {
        let a = Int::parse(&f[0]).unwrap();
        let b = Int::parse(&f[1]).unwrap();
        assert_eq!(a.to_decimal(), f[0]);
        let got = match kind.as_str() {
            "add" => a.add(&b).to_decimal(),
            "sub" => a.sub(&b).to_decimal(),
            "mul" => a.mul(&b).to_decimal(),
            "quot" => a.divrem(&b).map(|x| x.0.to_decimal()).unwrap_or_default(),
            "rem" => a.divrem(&b).map(|x| x.1.to_decimal()).unwrap_or_default(),
            _ => Int::new(false, a.gcd(&b)).to_decimal(),
        };
        assert_eq!(got, f[2], "{kind} {} {}", f[0], f[1]);
    }
}

#[test]
fn given_big_factors_when_multiplied_then_karatsuba_equals_schoolbook() {
    for (_, f) in rows(&["mul"]) {
        let a = Int::parse(&f[0]).unwrap();
        let b = Int::parse(&f[1]).unwrap();
        assert_eq!(
            a.magnitude().mul(b.magnitude()),
            a.magnitude().mul_school(b.magnitude())
        );
    }
    // Operands far above the Karatsuba threshold and unbalanced ones.
    let x = Nat::parse(&"9".repeat(3000)).unwrap();
    let y = Nat::parse(&"7".repeat(1800)).unwrap();
    let small = Nat::parse(&"3".repeat(400)).unwrap();
    assert_eq!(x.mul(&y), x.mul_school(&y));
    assert_eq!(x.mul(&small), x.mul_school(&small));
    assert_eq!(x.mul(&x), x.mul_school(&x));
}

#[test]
fn given_edge_values_when_divided_then_checked() {
    let z = Int::zero();
    assert!(Int::from_i128(5).divrem(&z).is_none());
    assert_eq!(Int::from_i128(i128::MIN).to_i128(), Some(i128::MIN));
    let q = Int::from_i128(-7).divrem(&Int::from_i128(2)).unwrap().0;
    assert_eq!(q.to_i128(), Some(-3));
    assert_eq!(Int::parse("-0").unwrap().to_decimal(), "0");
    assert!(Int::parse("").is_none() && Int::parse("1x").is_none() && Int::parse("--1").is_none());
    assert_eq!(Nat::from_u128(u128::MAX).to_u128(), Some(u128::MAX));
}

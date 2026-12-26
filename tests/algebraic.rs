//! Exact coefficients from a number field (feature `exact`): `NumberField` and `Algebraic`.
#![cfg(feature = "exact")]

use core::cmp::Ordering;
use ricemath_algebras::exact_scalar::{ExactScalar, associator_exact, mul_exact, norm_exact};
use ricemath_algebras::expression::{Step, evaluate};
use ricemath_algebras::zero_divisors::{Side, is_zero_divisor_in};
use ricemath_algebras::{Algebraic, BigRatio, Error, NumberField, Signature};
use std::sync::Arc;

const FIXTURE: &str = include_str!("fixtures/algebraic.tsv");

fn frac(text: &str) -> BigRatio {
    let (n, d) = text.split_once('/').unwrap();
    BigRatio::from_decimal(n, d).unwrap()
}

fn list(text: &str) -> Vec<BigRatio> {
    text.split(';').map(frac).collect()
}

fn r(v: i64) -> BigRatio {
    BigRatio::from_i64(v)
}

fn field(poly: &[i64], lo: i64, hi: i64) -> Arc<NumberField> {
    let p: Vec<BigRatio> = poly.iter().map(|&c| r(c)).collect();
    Arc::new(NumberField::new(&p, r(lo), r(hi)).unwrap())
}

fn value(f: &Arc<NumberField>, text: &str) -> Algebraic {
    Algebraic::new(f, &list(text)).unwrap()
}

fn same(a: &Algebraic, expected: &[BigRatio]) -> bool {
    a.coefficients() == expected
}

#[test]
fn given_fixture_rows_when_field_operations_run_then_they_match_python_fractions() {
    let mut seen = 0;
    for l in FIXTURE
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("kind"))
    {
        let f: Vec<&str> = l.split('\t').collect();
        let (lo, hi) = (frac(f[2]), frac(f[3]));
        let fld = Arc::new(NumberField::new(&list(f[1]), lo, hi).unwrap());
        let a = value(&fld, f[4]);
        match f[0] {
            "add" => assert!(
                same(&a.try_add(&value(&fld, f[5])).unwrap(), &list(f[6])),
                "{l}"
            ),
            "mul" => assert!(
                same(&a.try_mul(&value(&fld, f[5])).unwrap(), &list(f[6])),
                "{l}"
            ),
            "inv" => assert!(same(&a.inverse().unwrap(), &list(f[6])), "{l}"),
            "f64" => {
                let want = u64::from_str_radix(f[6], 16).unwrap();
                let got = a.to_f64().to_bits();
                // 1 unit in the last place; the values here have the same sign
                assert!(got.abs_diff(want) <= 1, "{l}: {got:x} {want:x}");
            }
            _ => assert_eq!(i64::from(a.sign()), f[6].parse::<i64>().unwrap(), "{l}"),
        }
        seen += 1;
    }
    assert!(seen > 100);
}

#[test]
fn given_a_value_zero_in_the_field_but_not_as_a_list_when_sign_runs_then_it_is_zero() {
    // (x^2 - 2)(x - 5) has the root sqrt 2 in (1, 2); t^2 - 2 is a nonzero remainder list.
    let f = field(&[10, -2, -5, 1], 1, 2);
    let v = value(&f, "-2/1;0/1;1/1");
    assert_ne!(v.coefficients(), Algebraic::exact_zero().coefficients());
    assert_eq!(v.sign(), 0);
    assert_eq!(v, Algebraic::from_i64(0));
    assert_eq!(v.compare(&Algebraic::from_i64(0)).unwrap(), Ordering::Equal);
    assert_eq!(v.to_f64().to_bits(), 0.0_f64.to_bits());
    // The quotient by a zero divisor is an error that says so.
    let e = Algebraic::from_i64(1).try_div(&v).unwrap_err();
    assert!(e.to_string().contains("zero divisor"), "{e}");
    // A non-zero value of the same field still has an inverse (x - 5 is not zero at sqrt 2).
    let u = value(&f, "-5/1;1/1");
    assert_eq!(
        u.try_mul(&u.inverse().unwrap()).unwrap(),
        Algebraic::from_i64(1)
    );
}

#[test]
fn given_the_square_root_field_when_the_roots_are_squared_then_they_are_a_and_b() {
    for (a, b) in [(2_i32, 3_i32), (5, 7), (3, 2), (2, 11)] {
        let (a, b) = (i64::from(a), i64::from(b));
        let (fa, fb) = (
            f64::from(i32::try_from(a).unwrap()),
            f64::from(i32::try_from(b).unwrap()),
        );
        let (_, sa, sb) = NumberField::square_roots(a, b).unwrap();
        assert_eq!(sa.try_mul(&sa).unwrap(), Algebraic::from_i64(a));
        assert_eq!(sb.try_mul(&sb).unwrap(), Algebraic::from_i64(b));
        assert_eq!(sa.sign(), 1);
        assert!((sa.to_f64() - fa.sqrt()).abs() < 1e-14);
        assert!((sb.to_f64() - fb.sqrt()).abs() < 1e-14);
    }
    assert!(NumberField::square_roots(4, 3).is_err());
    assert!(NumberField::square_roots(2, 8).is_err());
    assert!(NumberField::square_roots(0, 3).is_err());
    assert!(NumberField::square_roots(2, -3).is_err());
    assert!(NumberField::square_roots(3, 3).is_err());
}

fn small(i: usize) -> i64 {
    i64::try_from(i).unwrap()
}

fn octonions(f: &Arc<NumberField>, gens: &[Algebraic]) -> (Vec<Algebraic>, Vec<Algebraic>) {
    // a_i = i + 1 + g_(i mod n) ; b_i = (3 - i) g_((i+1) mod n) - 1
    let n = gens.len();
    let a = (0..8_usize)
        .map(|i| {
            Algebraic::from_i64(small(i) + 1)
                .try_add(&gens[i % n])
                .unwrap()
        })
        .collect();
    let b = (0..8_usize)
        .map(|i| {
            let k = Algebraic::from_i64(3 - small(i));
            k.try_mul(&gens[(i + 1) % n])
                .unwrap()
                .try_sub(&Algebraic::from_i64(1))
                .unwrap()
        })
        .collect();
    let _ = f;
    (a, b)
}

fn check_norm_product(f: &Arc<NumberField>, gens: &[Algebraic]) {
    let sig = Signature::OCTONION;
    let (a, b) = octonions(f, gens);
    let mut ab = vec![Algebraic::exact_zero(); 8];
    mul_exact(&sig, &a, &b, &mut ab).unwrap();
    let lhs = norm_exact(&sig, &ab).unwrap();
    let rhs = norm_exact(&sig, &a)
        .unwrap()
        .try_mul(&norm_exact(&sig, &b).unwrap())
        .unwrap();
    assert_eq!(lhs, rhs);
    assert_eq!(lhs.sign(), 1);
    // the associator through `evaluate` equals the direct one
    let c: Vec<Algebraic> = (0..8_usize)
        .map(|i| {
            Algebraic::from_i64(small(i * i % 5) + 1)
                .try_add(&gens[i % gens.len()])
                .unwrap()
        })
        .collect();
    let mut direct = vec![Algebraic::exact_zero(); 8];
    associator_exact(&sig, &a, &b, &c, &mut direct).unwrap();
    let steps = [
        Step::Input(0),
        Step::Input(1),
        Step::Mul,
        Step::Input(2),
        Step::Mul,
        Step::Input(0),
        Step::Input(1),
        Step::Input(2),
        Step::Mul,
        Step::Mul,
        Step::Sub,
    ];
    let mut stack = vec![Algebraic::exact_zero(); 8 * 4];
    let mut out = vec![Algebraic::exact_zero(); 8];
    evaluate(&sig, &steps, &[&a, &b, &c], &mut stack, &mut out).unwrap();
    assert_eq!(out, direct);
    assert!(
        direct.iter().any(|x| x.sign() != 0),
        "octonions do not associate"
    );
}

#[test]
fn given_octonions_over_number_fields_when_multiplied_then_the_norm_of_the_product_is_exact() {
    let cbrt = field(&[-2, 0, 0, 1], 1, 2);
    check_norm_product(&cbrt, &[NumberField::generator(&cbrt).unwrap()]);
    let (q, sa, sb) = NumberField::square_roots(2, 3).unwrap();
    let t = NumberField::generator(&q).unwrap();
    check_norm_product(&q, &[sa, sb, t]);
}

#[test]
fn given_the_cosine_field_when_octonions_multiply_then_the_norm_is_exact() {
    let p = [r(-1), r(-2), r(1), r(1)];
    let f = Arc::new(NumberField::new(&p, r(1), frac("3/2")).unwrap());
    let t = NumberField::generator(&f).unwrap();
    let t2 = t.try_mul(&t).unwrap();
    check_norm_product(&f, &[t, t2]);
    // t = 2 cos(2 pi / 7)
    let want = 2.0 * (2.0 * core::f64::consts::PI / 7.0).cos();
    assert!((NumberField::generator(&f).unwrap().to_f64() - want).abs() < 1e-14);
}

#[test]
fn given_values_of_one_field_when_they_differ_by_less_than_1e_40_then_sign_is_exact() {
    let f = field(&[-2, 0, 1], 1, 2);
    let t = NumberField::generator(&f).unwrap();
    // 1414213562373095048801688724209698078569 / 10^39 is below sqrt 2 by about 1e-40 or less
    let c = BigRatio::from_decimal(
        "1414213562373095048801688724209698078569",
        &format!("1{}", "0".repeat(39)),
    )
    .unwrap();
    let below = Algebraic::from_ratio(&c);
    let d = t.try_sub(&below).unwrap();
    assert_eq!(d.sign(), 1);
    assert_eq!(below.compare(&t).unwrap(), Ordering::Less);
    assert_eq!(t.compare(&below).unwrap(), Ordering::Greater);
    assert_eq!(t.compare(&t).unwrap(), Ordering::Equal);
    assert!(d.to_f64() > 0.0 && d.to_f64() < 1e-39);
}

#[test]
fn given_invalid_fields_when_built_then_an_error_is_returned() {
    let p = |v: &[i64]| v.iter().map(|&c| r(c)).collect::<Vec<_>>();
    // degree 9
    let mut deg9 = vec![r(-2)];
    deg9.extend(core::iter::repeat_n(r(0), 8));
    deg9.push(r(1));
    assert!(matches!(
        NumberField::new(&deg9, r(1), r(2)),
        Err(Error::InvalidInput { name: "poly", .. })
    ));
    // degree 8 is allowed: x^8 - 2
    let mut deg8 = vec![r(-2)];
    deg8.extend(core::iter::repeat_n(r(0), 7));
    deg8.push(r(1));
    assert!(NumberField::new(&deg8, r(1), r(2)).is_ok());
    // a degree 0 polynomial and a polynomial that is not monic
    assert!(NumberField::new(&p(&[1]), r(0), r(1)).is_err());
    assert!(NumberField::new(&p(&[-2, 0, 2]), r(1), r(2)).is_err());
    // two roots in the interval: x^2 - 2 on (-2, 2)
    assert!(matches!(
        NumberField::new(&p(&[-2, 0, 1]), r(-2), r(2)),
        Err(Error::InvalidInput { name: "low", .. })
    ));
    // no root in the interval
    assert!(NumberField::new(&p(&[-2, 0, 1]), r(2), r(3)).is_err());
    // repeated root: (x - 1)^2 (x + 3)
    assert!(matches!(
        NumberField::new(&p(&[3, -5, 1, 1]), r(0), r(2)),
        Err(Error::InvalidInput { name: "poly", .. })
    ));
    // empty interval and a root at an end
    assert!(NumberField::new(&p(&[-2, 0, 1]), r(2), r(1)).is_err());
    assert!(NumberField::new(&p(&[-1, 0, 1]), r(1), r(2)).is_err());
    assert!(NumberField::new(&p(&[-1, 0, 1]), r(0), r(1)).is_err());
}

#[test]
fn given_values_of_two_fields_when_combined_then_an_error_and_never_a_panic() {
    let a = NumberField::generator(&field(&[-2, 0, 1], 1, 2)).unwrap();
    let b = NumberField::generator(&field(&[-3, 0, 1], 1, 2)).unwrap();
    assert!(matches!(
        a.try_add(&b),
        Err(Error::InvalidInput { name: "field", .. })
    ));
    assert!(a.try_mul(&b).is_err());
    assert!(a.try_div(&b).is_err());
    assert!(a.compare(&b).is_err());
    assert!(a.exact_mul(&b).is_none());
    assert!(a.exact_div(&b).is_none());
    assert_ne!(a, b);
    // a plain fraction goes with each field
    assert!(a.try_add(&Algebraic::from_i64(1)).is_ok());
    assert!(b.try_add(&Algebraic::from_i64(1)).is_ok());
    // more coefficients than the degree
    let f = field(&[-2, 0, 1], 1, 2);
    assert!(Algebraic::new(&f, &[r(1), r(2), r(3)]).is_err());
    assert!(Algebraic::from_i64(0).inverse().is_err());
}

#[test]
fn given_an_algebraic_value_when_displayed_then_it_is_text_in_t() {
    let f = field(&[-2, 0, 0, 1], 1, 2);
    assert_eq!(value(&f, "1/1;0/1;3/2").to_string(), "1 + 3/2*t^2");
    assert_eq!(value(&f, "0/1;1/1;0/1").to_string(), "t");
    assert_eq!(Algebraic::from_i64(0).to_string(), "0");
}

#[test]
fn given_algebraic_coefficients_when_zero_divisors_are_searched_then_they_match_big_ratio() {
    let f = field(&[-2, 0, 1], 1, 2);
    let t = NumberField::generator(&f).unwrap();
    let mut v = vec![Algebraic::exact_zero(); 16];
    let mut w = vec![BigRatio::default(); 16];
    v[1] = Algebraic::from_i64(1);
    v[10] = Algebraic::from_i64(1);
    w[1] = r(1);
    w[10] = r(1);
    let mut wa = vec![Algebraic::exact_zero(); 1024];
    let mut wb = vec![BigRatio::default(); 1024];
    let sig = Signature::SEDENION;
    let a = is_zero_divisor_in(&sig, Side::Left, &v, &mut wa).unwrap();
    let b = is_zero_divisor_in(&sig, Side::Left, &w, &mut wb).unwrap();
    assert_eq!(a, b);
    // a value with a t part: e0 + t e1 in the octonions is not a zero divisor
    let mut o = vec![Algebraic::exact_zero(); 8];
    o[0] = Algebraic::from_i64(1);
    o[1] = t;
    let mut work = vec![Algebraic::exact_zero(); 64];
    assert!(!is_zero_divisor_in(&Signature::OCTONION, Side::Left, &o, &mut work).unwrap());
}

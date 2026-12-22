//! Exact coefficient normalization, range checks and algebra identities.
#[cfg(test)]
mod common;

use ricemath_algebras::{Error, Ratio, Scalar, Signature, Surd, inverse_exact, mul};

#[test]
fn given_fractions_when_normalized_then_canonical_and_checked() {
    let half = Ratio::new(-2, -4).unwrap();
    assert_eq!(half.numerator(), 1);
    assert_eq!(half.denominator(), 2);
    assert_eq!(Ratio::default(), Ratio::ZERO);
    assert_eq!(Ratio::new(i128::MIN, i128::MIN).unwrap(), Ratio::ONE);
    let large = Ratio::new(i128::MAX, 2).unwrap();
    assert_eq!(
        large.checked_mul(Ratio::new(2, i128::MAX).unwrap()),
        Some(Ratio::ONE)
    );
    assert!(matches!(Ratio::new(1, 0), Err(Error::InvalidInput { .. })));
    assert_eq!(Ratio::new(i128::MIN, 1).unwrap().checked_neg(), None);
}

#[test]
fn given_random_fractions_when_inverted_then_exact_identity_dimensions_1_to_16() {
    let mut state = 73_u32;
    for level in 0..=4 {
        let sig = Signature::standard(level).unwrap();
        for _ in 0..12 {
            let a: Vec<_> = (0..sig.dim())
                .map(|_| {
                    state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    Ratio::new(i128::from(state % 13) - 6, 8).unwrap()
                })
                .collect();
            let mut inv = vec![Ratio::ZERO; sig.dim()];
            if ricemath_algebras::norm(&sig, &a).unwrap() == Ratio::ZERO {
                assert!(matches!(
                    inverse_exact(&sig, &a, &mut inv),
                    Err(Error::NoValue { .. })
                ));
                continue;
            }
            inverse_exact(&sig, &a, &mut inv).unwrap();
            for (x, y) in [(&a, &inv), (&inv, &a)] {
                let mut out = vec![Ratio::ZERO; sig.dim()];
                mul(&sig, x, y, &mut out).unwrap();
                assert_eq!(out[0], Ratio::ONE);
                assert!(out[1..].iter().all(|v| *v == Ratio::ZERO));
            }
        }
    }
}

#[test]
fn given_surd_when_inverted_then_product_is_one_and_sign_exact() {
    type Q = Surd<2>;
    let x = Q::new(Ratio::ONE, Ratio::ONE).unwrap();
    assert_eq!(x.checked_mul(x.inverse().unwrap()), Some(Q::ONE));
    assert_eq!(x.sign().unwrap(), 1);
    let negative = Q::new(Ratio::ONE, Ratio::from_sign(-1)).unwrap();
    assert_eq!(negative.sign().unwrap(), -1);
    assert!(Surd::<4>::new(Ratio::ZERO, Ratio::ZERO).is_err());
    let imaginary = Surd::<-1>::new(Ratio::ZERO, Ratio::ONE).unwrap();
    assert_eq!(
        imaginary.checked_mul(imaginary),
        Some(Surd::<-1>::from_sign(-1))
    );
    assert!(imaginary.sign().is_err());
}

fn ratio(text: &str) -> Ratio {
    let (n, d) = text.split_once('/').unwrap();
    Ratio::new(n.parse().unwrap(), d.parse().unwrap()).unwrap()
}

fn decode<S>(text: &str, make: impl Fn(Ratio, Ratio) -> S) -> Vec<S> {
    text.split(';')
        .map(|v| {
            let (a, b) = v.split_once(',').unwrap();
            make(ratio(a), ratio(b))
        })
        .collect()
}

fn replay<S: ricemath_algebras::Exact>(row: &[&str], make: impl Fn(Ratio, Ratio) -> S) {
    use ricemath_algebras::{div_left_exact, div_right_exact};
    let g: Vec<i8> = if row[2] == "-" {
        vec![]
    } else {
        row[2].split(',').map(|x| x.parse().unwrap()).collect()
    };
    let sig = Signature::new(&g).unwrap();
    let a = decode(row[3], &make);
    let b = decode(row[4], &make);
    let mut out = vec![S::ZERO; sig.dim()];
    let result = match row[0] {
        "mul" => mul(&sig, &a, &b, &mut out),
        "inverse_exact" => inverse_exact(&sig, &b, &mut out),
        "div_right_exact" => div_right_exact(&sig, &a, &b, &mut out),
        "div_left_exact" => div_left_exact(&sig, &a, &b, &mut out),
        _ => panic!("unknown oracle function"),
    };
    if row[5] == "NoValue" {
        assert!(matches!(result, Err(Error::NoValue { .. })), "{row:?}");
    } else {
        result.unwrap();
        assert_eq!(out, decode(row[5], &make), "{row:?}");
    }
}

#[test]
fn given_route_o_fraction_products_when_compared_then_equal() {
    let mut count = 0;
    for line in include_str!("fixtures/coefficients.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
        .skip(1)
    {
        let row: Vec<_> = line.split('\t').collect();
        match row[1] {
            "0" => replay(&row, |a, b| {
                assert_eq!(b, Ratio::ZERO);
                a
            }),
            "2" => replay(&row, |a, b| Surd::<2>::new(a, b).unwrap()),
            "-1" => replay(&row, |a, b| Surd::<-1>::new(a, b).unwrap()),
            "5" => replay(&row, |a, b| Surd::<5>::new(a, b).unwrap()),
            _ => panic!("unknown oracle radicand"),
        }
        count += 1;
    }
    assert_eq!(count, 320);
}

#[test]
fn given_unrepresentable_results_when_computed_then_no_value() {
    use ricemath_algebras::Exact;
    let max = Ratio::new(i128::MAX, 1).unwrap();
    let min = Ratio::new(i128::MIN, 1).unwrap();
    assert_eq!(max.checked_add(Ratio::ONE), None);
    assert_eq!(min.checked_sub(Ratio::ONE), None);
    assert_eq!(max.checked_mul(max), None);
    assert_eq!(min.checked_div(min), Some(Ratio::ONE));
    assert_eq!(min.checked_sub(min), Some(Ratio::ZERO));
    assert_eq!(Ratio::ONE.checked_div(Ratio::ZERO), None);
    assert!(matches!(
        Ratio::new(1, i128::MIN),
        Err(Error::NoValue { .. })
    ));
    let mut out = [Ratio::ZERO];
    assert!(matches!(
        mul(&Signature::REAL, &[max], &[max], &mut out),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        inverse_exact(&Signature::REAL, &[Ratio::ZERO], &mut out),
        Err(Error::NoValue { .. })
    ));
    let x = Surd::<2>::new(max, max).unwrap();
    assert_eq!(x.checked_mul(x), None);
    assert!(matches!(x.inverse(), Err(Error::NoValue { .. })));
}

#[test]
fn given_extreme_real_surd_when_sign_requested_then_exact_without_overflow() {
    let max = Ratio::new(i128::MAX, 1).unwrap();
    let tiny = Ratio::new(1, i128::MAX).unwrap();
    let neg_max = max.checked_neg().unwrap();
    let neg_tiny = tiny.checked_neg().unwrap();
    assert_eq!(Surd::<2>::new(max, neg_max).unwrap().sign().unwrap(), -1);
    assert_eq!(Surd::<2>::new(max, neg_tiny).unwrap().sign().unwrap(), 1);
    assert_eq!(Surd::<2>::new(tiny, neg_max).unwrap().sign().unwrap(), -1);
    assert_eq!(Surd::<2>::ZERO.sign().unwrap(), 0);
    assert_eq!(
        Surd::<2>::new(Ratio::ZERO, tiny).unwrap().sign().unwrap(),
        1
    );
    assert_eq!(
        Surd::<2>::new(neg_tiny, Ratio::ZERO)
            .unwrap()
            .sign()
            .unwrap(),
        -1
    );
    assert!(Surd::<0>::new(Ratio::ZERO, Ratio::ZERO).is_err());
    assert!(Surd::<1>::new(Ratio::ZERO, Ratio::ZERO).is_err());
    assert!(Surd::<-4>::new(Ratio::ZERO, Ratio::ZERO).is_err());
    assert!(!Surd::<4>::ONE.is_valid());
}

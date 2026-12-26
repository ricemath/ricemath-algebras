//! Exact coefficient normalization, range checks and algebra identities.
#[cfg(test)]
mod common;

use ricemath_algebras::division::inverse_exact;
use ricemath_algebras::{Error, Fraction, Scalar, Signature, Surd, mul};

#[test]
fn given_fractions_when_normalized_then_canonical_and_checked() {
    let half = Fraction::new(-2, -4).unwrap();
    assert_eq!(half.numer(), 1);
    assert_eq!(half.denom(), 2);
    assert_eq!(Fraction::default(), Fraction::ZERO);
    assert_eq!(Fraction::new(i128::MIN, i128::MIN).unwrap(), Fraction::ONE);
    let large = Fraction::new(i128::MAX, 2).unwrap();
    assert_eq!(
        large.checked_mul(Fraction::new(2, i128::MAX).unwrap()),
        Some(Fraction::ONE)
    );
    assert!(matches!(
        ricemath_algebras::exact::fraction(1, 0),
        Err(Error::InvalidInput { .. })
    ));
    assert_eq!(Fraction::new(i128::MIN, 1).unwrap().checked_neg(), None);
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
                    Fraction::new(i128::from(state % 13) - 6, 8).unwrap()
                })
                .collect();
            let mut inv = vec![Fraction::ZERO; sig.dim()];
            if ricemath_algebras::norm(&sig, &a).unwrap() == Fraction::ZERO {
                assert!(matches!(
                    inverse_exact(&sig, &a, &mut inv),
                    Err(Error::NoValue { .. })
                ));
                continue;
            }
            inverse_exact(&sig, &a, &mut inv).unwrap();
            for (x, y) in [(&a, &inv), (&inv, &a)] {
                let mut out = vec![Fraction::ZERO; sig.dim()];
                mul(&sig, x, y, &mut out).unwrap();
                assert_eq!(out[0], Fraction::ONE);
                assert!(out[1..].iter().all(|v| *v == Fraction::ZERO));
            }
        }
    }
}

#[test]
fn given_surd_when_inverted_then_product_is_one_and_sign_exact() {
    type Q = Surd<2>;
    let x = Q::new(Fraction::ONE, Fraction::ONE).unwrap();
    assert_eq!(x.checked_mul(x.inverse().unwrap()), Some(Q::ONE));
    assert_eq!(x.sign().unwrap(), 1);
    let negative = Q::new(Fraction::ONE, Fraction::from_sign(-1)).unwrap();
    assert_eq!(negative.sign().unwrap(), -1);
    assert!(Surd::<4>::new(Fraction::ZERO, Fraction::ZERO).is_err());
    let imaginary = Surd::<-1>::new(Fraction::ZERO, Fraction::ONE).unwrap();
    assert_eq!(
        imaginary.checked_mul(imaginary),
        Some(Surd::<-1>::from_sign(-1))
    );
    assert!(imaginary.sign().is_err());
}

fn ratio(text: &str) -> Fraction {
    let (n, d) = text.split_once('/').unwrap();
    Fraction::new(n.parse().unwrap(), d.parse().unwrap()).unwrap()
}

fn decode<S>(text: &str, make: impl Fn(Fraction, Fraction) -> S) -> Vec<S> {
    text.split(';')
        .map(|v| {
            let (a, b) = v.split_once(',').unwrap();
            make(ratio(a), ratio(b))
        })
        .collect()
}

fn replay<S: ricemath_algebras::Exact>(row: &[&str], make: impl Fn(Fraction, Fraction) -> S) {
    use ricemath_algebras::division::{div_left_exact, div_right_exact};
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
                assert_eq!(b, Fraction::ZERO);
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
    let max = Fraction::new(i128::MAX, 1).unwrap();
    let min = Fraction::new(i128::MIN, 1).unwrap();
    assert_eq!(max.checked_add(Fraction::ONE), None);
    assert_eq!(min.checked_sub(Fraction::ONE), None);
    assert_eq!(max.checked_mul(max), None);
    assert_eq!(min.checked_div(min), Some(Fraction::ONE));
    assert_eq!(min.checked_sub(min), Some(Fraction::ZERO));
    assert_eq!(Fraction::ONE.checked_div(Fraction::ZERO), None);
    assert!(matches!(
        ricemath_algebras::exact::fraction(1, i128::MIN),
        Err(Error::NoValue { .. })
    ));
    let mut out = [Fraction::ZERO];
    assert!(matches!(
        mul(&Signature::REAL, &[max], &[max], &mut out),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        inverse_exact(&Signature::REAL, &[Fraction::ZERO], &mut out),
        Err(Error::NoValue { .. })
    ));
    let x = Surd::<2>::new(max, max).unwrap();
    assert_eq!(x.checked_mul(x), None);
    assert!(matches!(x.inverse(), Err(Error::NoValue { .. })));
}

#[test]
fn given_extreme_real_surd_when_sign_requested_then_exact_without_overflow() {
    let max = Fraction::new(i128::MAX, 1).unwrap();
    let tiny = Fraction::new(1, i128::MAX).unwrap();
    let neg_max = max.checked_neg().unwrap();
    let neg_tiny = tiny.checked_neg().unwrap();
    assert_eq!(Surd::<2>::new(max, neg_max).unwrap().sign().unwrap(), -1);
    assert_eq!(Surd::<2>::new(max, neg_tiny).unwrap().sign().unwrap(), 1);
    assert_eq!(Surd::<2>::new(tiny, neg_max).unwrap().sign().unwrap(), -1);
    assert_eq!(Surd::<2>::ZERO.sign().unwrap(), 0);
    assert_eq!(
        Surd::<2>::new(Fraction::ZERO, tiny)
            .unwrap()
            .sign()
            .unwrap(),
        1
    );
    assert_eq!(
        Surd::<2>::new(neg_tiny, Fraction::ZERO)
            .unwrap()
            .sign()
            .unwrap(),
        -1
    );
    assert!(Surd::<0>::new(Fraction::ZERO, Fraction::ZERO).is_err());
    assert!(Surd::<1>::new(Fraction::ZERO, Fraction::ZERO).is_err());
    assert!(Surd::<-4>::new(Fraction::ZERO, Fraction::ZERO).is_err());
    assert!(!Surd::<4>::ONE.is_valid());
}

fn embedding<S: ricemath_algebras::Exact>(make: impl Fn(i64) -> S) {
    use ricemath_algebras::division::{
        associator, commutator, moufang_left, moufang_middle, moufang_right,
    };
    use ricemath_algebras::{conj, left_mul_matrix, norm, right_mul_matrix};
    type Unary<T> = fn(&Signature, &[T], &mut [T]) -> Result<(), Error>;
    type Binary<T> = fn(&Signature, &[T], &[T], &mut [T]) -> Result<(), Error>;
    type Ternary<T> = fn(&Signature, &[T], &[T], &[T], &mut [T]) -> Result<(), Error>;
    let binaries: [(Binary<i64>, Binary<S>); 2] = [(mul, mul), (commutator, commutator)];
    let ternaries: [(Ternary<i64>, Ternary<S>); 4] = [
        (associator, associator),
        (moufang_left, moufang_left),
        (moufang_middle, moufang_middle),
        (moufang_right, moufang_right),
    ];
    let matrices: [(Unary<i64>, Unary<S>); 2] = [
        (left_mul_matrix, left_mul_matrix),
        (right_mul_matrix, right_mul_matrix),
    ];
    for level in 0..=4 {
        let sig = Signature::standard(level).unwrap();
        let a: Vec<_> = (0..sig.dim())
            .map(|i| i64::try_from(i % 5).unwrap() - 2)
            .collect();
        let b: Vec<_> = a.iter().rev().copied().collect();
        let x: Vec<_> = a.iter().map(|&v| make(v)).collect();
        let y: Vec<_> = b.iter().map(|&v| make(v)).collect();
        assert_eq!(norm(&sig, &x).unwrap(), make(norm(&sig, &a).unwrap()));
        let mut integer = vec![0_i64; sig.dim()];
        let mut exact = vec![S::ZERO; sig.dim()];
        conj(&sig, &a, &mut integer).unwrap();
        conj(&sig, &x, &mut exact).unwrap();
        assert_eq!(exact, integer.iter().map(|&v| make(v)).collect::<Vec<_>>());
        for (f, g) in binaries {
            f(&sig, &a, &b, &mut integer).unwrap();
            g(&sig, &x, &y, &mut exact).unwrap();
            assert_eq!(exact, integer.iter().map(|&v| make(v)).collect::<Vec<_>>());
        }
        for (f, g) in ternaries {
            f(&sig, &a, &b, &a, &mut integer).unwrap();
            g(&sig, &x, &y, &x, &mut exact).unwrap();
            assert_eq!(exact, integer.iter().map(|&v| make(v)).collect::<Vec<_>>());
        }
        for (f, g) in matrices {
            let mut integer = vec![0_i64; sig.dim() * sig.dim()];
            let mut exact = vec![S::ZERO; sig.dim() * sig.dim()];
            f(&sig, &a, &mut integer).unwrap();
            g(&sig, &x, &mut exact).unwrap();
            assert_eq!(exact, integer.iter().map(|&v| make(v)).collect::<Vec<_>>());
        }
    }
}

#[test]
fn given_exact_coefficients_when_existing_generic_algebra_runs_then_integer_embedding_agrees() {
    embedding(|v| Fraction::new(i128::from(v), 1).unwrap());
    embedding(|v| {
        Surd::<2>::new(Fraction::new(i128::from(v), 1).unwrap(), Fraction::ZERO).unwrap()
    });
    embedding(|v| {
        Surd::<-1>::new(Fraction::new(i128::from(v), 1).unwrap(), Fraction::ZERO).unwrap()
    });
}

#[test]
fn given_invalid_exact_division_inputs_when_called_then_argument_order_and_zero_norm_checked() {
    use ricemath_algebras::division::{div_left_exact, div_right_exact};
    let sig = Signature::SPLIT_COMPLEX;
    let null = [Fraction::ONE; 2];
    let mut out = [Fraction::ZERO; 2];
    for f in [div_left_exact::<Fraction>, div_right_exact::<Fraction>] {
        assert!(matches!(
            f(&sig, &[], &[], &mut []),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            f(&sig, &null, &[], &mut []),
            Err(Error::InvalidInput { name: "b", .. })
        ));
        assert!(matches!(
            f(&sig, &null, &null, &mut []),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        assert!(matches!(
            f(&sig, &null, &null, &mut out),
            Err(Error::NoValue { .. })
        ));
    }
    assert!(matches!(
        inverse_exact::<Fraction>(&sig, &[], &mut []),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert!(matches!(
        inverse_exact(&sig, &null, &mut []),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    let mut tail = [Fraction::ONE; 3];
    inverse_exact(
        &Signature::COMPLEX,
        &[Fraction::ONE, Fraction::ZERO],
        &mut tail,
    )
    .unwrap();
    assert_eq!(tail, [Fraction::ONE, Fraction::ZERO, Fraction::ONE]);
    let mut bad = [Surd::<4>::ZERO];
    assert!(matches!(
        inverse_exact(&Signature::REAL, &[Surd::<4>::ONE], &mut bad),
        Err(Error::InvalidInput { name: "a", .. })
    ));
}

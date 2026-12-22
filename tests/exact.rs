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

//! The fraction type of this library is the shared type `num_core::Fraction`.
//! Citation: definitions; read: none; locator: missing. See `tests/exact.rs` for the arithmetic.

use ricemath_algebras::exact::{fraction, fraction_inverse};
use ricemath_algebras::{Error, Exact, Scalar, Surd};

/// A function of another exact library: it takes the shared type.
fn takes_shared(x: num_core::Fraction) -> (i128, i128) {
    (x.numer(), x.denom())
}

#[test]
fn given_a_returned_fraction_when_passed_as_num_core_fraction_then_it_builds() -> Result<(), Error>
{
    // Given a fraction from a public function, when it goes to a `num_core::Fraction`
    // parameter, then no conversion is needed.
    assert_eq!(takes_shared(fraction(6, -4)?), (-3, 2));
    let x = Surd::<2>::new(fraction(1, 3)?, fraction(-5, 10)?)?;
    let (a, b) = x.coefficients();
    assert_eq!((takes_shared(a), takes_shared(b)), ((1, 3), (-1, 2)));
    assert_eq!(num_core::Fraction::new(1, 2), Some(fraction(2, 4)?));
    Ok(())
}

#[test]
fn given_the_limit_cases_when_built_then_the_errors_and_values_are_as_before() -> Result<(), Error>
{
    // Given i128::MIN as numerator, then it is valid; as denominator it gives NoValue.
    assert_eq!(fraction(i128::MIN, 1)?.numer(), i128::MIN);
    assert_eq!(fraction(i128::MIN, 2)?.numer(), i128::MIN / 2);
    assert!(matches!(fraction(1, i128::MIN), Err(Error::NoValue { .. })));
    assert!(matches!(
        fraction(i128::MIN, -1),
        Err(Error::NoValue { .. })
    ));
    // Given a zero denominator, then InvalidInput with the same name.
    assert!(matches!(
        fraction(1, 0),
        Err(Error::InvalidInput {
            name: "denominator",
            ..
        })
    ));
    // Given zero or an overflowing reciprocal, then NoValue.
    assert!(matches!(
        fraction_inverse(num_core::Fraction::ZERO),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(fraction_inverse(fraction(-2, 3)?)?, fraction(-3, 2)?);
    Ok(())
}

#[test]
fn given_the_trait_and_the_core_methods_when_called_then_the_results_are_equal() -> Result<(), Error>
{
    // Given pairs near the limits, when the core method and the trait method run, then the
    // results are equal.
    let values = [
        fraction(0, 1)?,
        fraction(1, 3)?,
        fraction(-7, 2)?,
        fraction(i128::MAX, 1)?,
        fraction(i128::MIN, 1)?,
        fraction(1, i128::MAX)?,
    ];
    for &a in &values {
        for &b in &values {
            assert_eq!(
                a.checked_add(b),
                <num_core::Fraction as Scalar>::checked_add(a, b)
            );
            assert_eq!(
                a.checked_sub(b),
                <num_core::Fraction as Scalar>::checked_sub(a, b)
            );
            assert_eq!(
                a.checked_mul(b),
                <num_core::Fraction as Scalar>::checked_mul(a, b)
            );
            assert_eq!(
                a.checked_neg(),
                <num_core::Fraction as Scalar>::checked_neg(a)
            );
            assert_eq!(
                a.checked_div(b),
                <num_core::Fraction as Exact>::checked_div(a, b)
            );
        }
    }
    assert!(
        <num_core::Fraction as Scalar>::checked_add(fraction(i128::MAX, 1)?, fraction(1, 1)?)
            .is_none()
    );
    assert!(<num_core::Fraction as Scalar>::checked_neg(fraction(i128::MIN, 1)?).is_none());
    Ok(())
}

#[test]
#[expect(deprecated, reason = "the test names the old alias on purpose")]
fn given_user_code_naming_ratio_when_built_then_it_builds_with_a_warning() -> Result<(), Error> {
    // Given the old type name, when used as a type and as a path, then it is the same type.
    let old: ricemath_algebras::Ratio = fraction(1, 2)?;
    let new: ricemath_algebras::Fraction = old;
    let alias: ricemath_algebras::exact::Ratio = new;
    assert_eq!(alias, fraction(1, 2)?);
    Ok(())
}

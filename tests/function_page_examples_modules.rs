//! Runs the examples of the sections for zero divisors, lattices, symmetries, tables, rotations and more in `docs/pages/functions.md`,
//! and checks that the page shows each example.

use ricemath_algebras::Error;

const PAGE: &str = include_str!("../docs/pages/functions.md");

#[test]
fn page_zero_divisor_work_len() {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(
        r####"assert_eq!(ricemath_algebras::zero_divisors::zero_divisor_work_len(5), 1024);"####
    ));
    assert_eq!(
        ricemath_algebras::zero_divisors::zero_divisor_work_len(5),
        1024
    );
}

#[test]
fn page_is_zero_divisor_in() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::Signature;"####));
    assert!(
        PAGE.contains(r####"assert!(is_zero_divisor_in(&sig, Side::Left, &v, &mut work)?);"####)
    );
    use ricemath_algebras::Signature;
    use ricemath_algebras::zero_divisors::{Side, is_zero_divisor_in};
    let sig = Signature::standard(5)?;
    let mut v = [0_i64; 32];
    v[1] = 1;
    v[10] = 1;
    let mut work = [0_i64; 1024];
    assert!(is_zero_divisor_in(&sig, Side::Left, &v, &mut work)?);
    Ok(())
}

#[test]
fn page_annihilator_in() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::Signature;"####));
    assert!(PAGE.contains(
        r####"assert!(annihilator_in(&sig, Side::Left, &v, &mut work, &mut out)? > 0);"####
    ));
    use ricemath_algebras::Signature;
    use ricemath_algebras::zero_divisors::{Side, annihilator_in};
    let sig = Signature::standard(5)?;
    let mut v = [0_i64; 32];
    v[1] = 1;
    v[10] = 1;
    let (mut work, mut out) = ([0_i64; 1024], [0_i64; 1024]);
    assert!(annihilator_in(&sig, Side::Left, &v, &mut work, &mut out)? > 0);
    Ok(())
}

#[test]
fn page_is_zero_divisor_float_in() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::Signature;"####));
    assert!(PAGE.contains(r####"assert_eq!(is_zero_divisor_float_in(&sig, Side::Left, &v, &mut work)?, ZeroDivisorTest::Yes);"####));
    use ricemath_algebras::Signature;
    use ricemath_algebras::zero_divisors::{Side, ZeroDivisorTest, is_zero_divisor_float_in};
    let sig = Signature::standard(5)?;
    let mut v = [0.0_f64; 32];
    v[1] = 1.0;
    v[10] = 1.0;
    let mut work = [0.0_f64; 1024];
    assert_eq!(
        is_zero_divisor_float_in(&sig, Side::Left, &v, &mut work)?,
        ZeroDivisorTest::Yes
    );
    Ok(())
}

#[test]
fn page_annihilator_float_in() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::Signature;"####));
    assert!(PAGE.contains(
        r####"assert!(annihilator_float_in(&sig, Side::Left, &v, &mut work, &mut out)? > 0);"####
    ));
    use ricemath_algebras::Signature;
    use ricemath_algebras::zero_divisors::{Side, annihilator_float_in};
    let sig = Signature::standard(5)?;
    let mut v = [0.0_f64; 32];
    v[1] = 1.0;
    v[10] = 1.0;
    let (mut work, mut out) = ([0.0_f64; 1024], [0.0_f64; 1024]);
    assert!(annihilator_float_in(&sig, Side::Left, &v, &mut work, &mut out)? > 0);
    Ok(())
}

#[test]
fn page_two_term_zero_divisor_count() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(
        PAGE.contains(
            r####"use ricemath_algebras::zero_divisors::two_term_zero_divisor_count;"####
        )
    );
    assert!(PAGE.contains(r####"assert_eq!(two_term_zero_divisor_count(4)?, (84, 42));"####));
    use ricemath_algebras::zero_divisors::two_term_zero_divisor_count;
    assert_eq!(two_term_zero_divisor_count(4)?, (84, 42));
    Ok(())
}

#[test]
fn page_two_term_zero_divisor_planes() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(
        PAGE.contains(
            r####"use ricemath_algebras::zero_divisors::two_term_zero_divisor_planes;"####
        )
    );
    assert!(PAGE.contains(r####"assert_eq!(two_term_zero_divisor_planes(4, &mut out)?, 42);"####));
    use ricemath_algebras::zero_divisors::two_term_zero_divisor_planes;
    let mut out = [[0_u8; 2]; 42];
    assert_eq!(two_term_zero_divisor_planes(4, &mut out)?, 42);
    Ok(())
}

#[test]
fn page_annihilator_angles() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::zero_divisors::annihilator_angles;"####));
    assert!(PAGE.contains(r####"assert!(out.iter().all(|a| *a < 1e-12));"####));
    use ricemath_algebras::zero_divisors::annihilator_angles;
    let mut v = [0.0_f64; 16];
    v[1] = 1.0;
    v[10] = 1.0;
    let mut out = [1.0_f64; 4];
    annihilator_angles(&v, &v, &mut out)?;
    assert!(out.iter().all(|a| *a < 1e-12));
    Ok(())
}

#[test]
fn page_zero_divisor_from_octonions() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(
        PAGE.contains(
            r####"use ricemath_algebras::zero_divisors::zero_divisor_from_octonions;"####
        )
    );
    assert!(PAGE.contains(r####"assert!(v[1] == 1.0 && v[10] == 1.0);"####));
    use ricemath_algebras::zero_divisors::zero_divisor_from_octonions;
    let (mut a, mut b) = ([0.0_f64; 7], [0.0_f64; 7]);
    a[0] = 1.0;
    b[1] = 1.0;
    let mut v = [0.0_f64; 16];
    zero_divisor_from_octonions(&a, &b, &mut v)?;
    assert!(v[1] == 1.0 && v[10] == 1.0);
    Ok(())
}

#[test]
fn page_two_term_zero_divisors() {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(
        PAGE.contains(
            r####"use ricemath_algebras::{Signature, matrix::two_term_zero_divisors};"####
        )
    );
    assert!(PAGE.contains(
        r####"assert!(two_term_zero_divisors(&Signature::SPLIT_COMPLEX, &mut pairs) > 0);"####
    ));
    use ricemath_algebras::{Signature, matrix::two_term_zero_divisors};
    let mut pairs = [[0; 6]; 4];
    assert!(two_term_zero_divisors(&Signature::SPLIT_COMPLEX, &mut pairs) > 0);
}

#[test]
fn page_is_zero_divisor_pair() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(
        PAGE.contains(r####"use ricemath_algebras::{Signature, matrix::is_zero_divisor_pair};"####)
    );
    assert!(PAGE.contains(
        r####"assert!(is_zero_divisor_pair(&Signature::SPLIT_COMPLEX, &[1_i64, 1], &[1, -1])?);"####
    ));
    use ricemath_algebras::{Signature, matrix::is_zero_divisor_pair};
    assert!(is_zero_divisor_pair(
        &Signature::SPLIT_COMPLEX,
        &[1_i64, 1],
        &[1, -1]
    )?);
    Ok(())
}

#[test]
fn page_zero_divisor_quartic() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::zero_divisors::zero_divisor_quartic;"####));
    assert!(PAGE.contains(r####"assert_eq!(zero_divisor_quartic(&v)?, 0);"####));
    use ricemath_algebras::zero_divisors::zero_divisor_quartic;
    let mut v = [0_i64; 16];
    v[1] = 1;
    v[10] = 1;
    assert_eq!(zero_divisor_quartic(&v)?, 0);
    Ok(())
}

#[test]
fn page_left_determinant() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::zero_divisors::left_determinant;"####));
    assert!(PAGE.contains(r####"assert_eq!(left_determinant(&v)?, 1);"####));
    use ricemath_algebras::zero_divisors::left_determinant;
    let mut v = [0_i64; 16];
    v[0] = 1;
    assert_eq!(left_determinant(&v)?, 1);
    Ok(())
}

#[test]
fn page_is_zero_divisor() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::zero_divisors::is_zero_divisor;"####));
    assert!(PAGE.contains(r####"assert!(is_zero_divisor(&v)?);"####));
    use ricemath_algebras::zero_divisors::is_zero_divisor;
    let mut v = [0_i64; 16];
    v[1] = 1;
    v[10] = 1;
    assert!(is_zero_divisor(&v)?);
    Ok(())
}

#[test]
fn page_is_zero_divisor_float() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(
        r####"use ricemath_algebras::zero_divisors::{ZeroDivisorTest, is_zero_divisor_float};"####
    ));
    assert!(
        PAGE.contains(r####"assert_eq!(is_zero_divisor_float(&v)?, ZeroDivisorTest::Yes);"####)
    );
    use ricemath_algebras::zero_divisors::{ZeroDivisorTest, is_zero_divisor_float};
    let mut v = [0.0_f64; 16];
    v[1] = 1.0;
    v[10] = 1.0;
    assert_eq!(is_zero_divisor_float(&v)?, ZeroDivisorTest::Yes);
    Ok(())
}

#[test]
fn page_annihilator() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::zero_divisors::annihilator;"####));
    assert!(PAGE.contains(r####"assert_eq!(annihilator(&v, &mut out)?, 4);"####));
    use ricemath_algebras::zero_divisors::annihilator;
    let mut v = [0_i64; 16];
    v[1] = 1;
    v[10] = 1;
    let mut out = [[0_i64; 16]; 4];
    assert_eq!(annihilator(&v, &mut out)?, 4);
    Ok(())
}

#[test]
fn page_annihilator_float() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::zero_divisors::annihilator_float;"####));
    assert!(PAGE.contains(r####"assert_eq!(annihilator_float(&v, &mut out)?, 4);"####));
    use ricemath_algebras::zero_divisors::annihilator_float;
    let mut v = [0.0_f64; 16];
    v[1] = 1.0;
    v[10] = 1.0;
    let mut out = [[0.0_f64; 16]; 4];
    assert_eq!(annihilator_float(&v, &mut out)?, 4);
    Ok(())
}

#[test]
fn page_zero_divisor_planes() {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::zero_divisors::zero_divisor_planes;"####));
    assert!(PAGE.contains(r####"assert_eq!(zero_divisor_planes().len(), 42);"####));
    use ricemath_algebras::zero_divisors::zero_divisor_planes;
    assert_eq!(zero_divisor_planes().len(), 42);
}

#[test]
fn page_is_hurwitz() {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::integral::is_hurwitz;"####));
    assert!(PAGE.contains(r####"assert!(!is_hurwitz(&[1, 0, 0, 0]));"####));
    use ricemath_algebras::integral::is_hurwitz;
    assert!(is_hurwitz(&[1, 1, 1, 1]));
    assert!(!is_hurwitz(&[1, 0, 0, 0]));
}

#[test]
fn page_is_integral_octonion() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::integral::is_integral_octonion;"####));
    assert!(
        PAGE.contains(r####"assert!(is_integral_octonion(1, &[2, 0, 0, 0, 0, 0, 0, 0])?);"####)
    );
    use ricemath_algebras::integral::is_integral_octonion;
    assert!(is_integral_octonion(1, &[2, 0, 0, 0, 0, 0, 0, 0])?);
    Ok(())
}

#[test]
fn page_hurwitz_mul() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::integral::hurwitz_mul;"####));
    assert!(PAGE.contains(
        r####"assert_eq!(hurwitz_mul(&[0, 2, 0, 0], &[0, 0, 2, 0])?, [0, 0, 0, 2]);"####
    ));
    use ricemath_algebras::integral::hurwitz_mul;
    assert_eq!(hurwitz_mul(&[0, 2, 0, 0], &[0, 0, 2, 0])?, [0, 0, 0, 2]);
    Ok(())
}

#[test]
fn page_hurwitz_norm() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::integral::hurwitz_norm;"####));
    assert!(PAGE.contains(r####"assert_eq!(hurwitz_norm(&[1, 1, 1, 1])?, 1);"####));
    use ricemath_algebras::integral::hurwitz_norm;
    assert_eq!(hurwitz_norm(&[1, 1, 1, 1])?, 1);
    Ok(())
}

#[test]
fn page_integral_octonion_mul() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::integral::integral_octonion_mul;"####));
    assert!(PAGE.contains(r####"assert_eq!(integral_octonion_mul(1, &one, &one)?, one);"####));
    use ricemath_algebras::integral::integral_octonion_mul;
    let one = [2, 0, 0, 0, 0, 0, 0, 0];
    assert_eq!(integral_octonion_mul(1, &one, &one)?, one);
    Ok(())
}

#[test]
fn page_octonion_norm() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::integral::octonion_norm;"####));
    assert!(PAGE.contains(r####"assert_eq!(octonion_norm(1, &[2, 0, 0, 0, 0, 0, 0, 0])?, 1);"####));
    use ricemath_algebras::integral::octonion_norm;
    assert_eq!(octonion_norm(1, &[2, 0, 0, 0, 0, 0, 0, 0])?, 1);
    Ok(())
}

#[test]
fn page_hurwitz_count() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::integral::hurwitz_count;"####));
    assert!(PAGE.contains(r####"assert_eq!(hurwitz_count(3)?, 96);"####));
    use ricemath_algebras::integral::hurwitz_count;
    assert_eq!(hurwitz_count(3)?, 96);
    Ok(())
}

#[test]
fn page_octonion_count() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::integral::octonion_count;"####));
    assert!(PAGE.contains(r####"assert_eq!(octonion_count(1)?, 240);"####));
    use ricemath_algebras::integral::octonion_count;
    assert_eq!(octonion_count(1)?, 240);
    Ok(())
}

#[test]
fn page_hurwitz_for_each() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::integral::hurwitz_for_each;"####));
    assert!(PAGE.contains(r####"assert_eq!(n, 24);"####));
    use ricemath_algebras::integral::hurwitz_for_each;
    let mut n = 0;
    hurwitz_for_each(1, &mut |_| n += 1)?;
    assert_eq!(n, 24);
    Ok(())
}

#[test]
fn page_octonion_for_each() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::integral::octonion_for_each;"####));
    assert!(PAGE.contains(r####"assert_eq!(n, 240);"####));
    use ricemath_algebras::integral::octonion_for_each;
    let mut n = 0;
    octonion_for_each(1, 1, &mut |_| n += 1)?;
    assert_eq!(n, 240);
    Ok(())
}

#[test]
fn page_hurwitz_unit() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(
        PAGE.contains(r####"use ricemath_algebras::integral::{hurwitz_norm, hurwitz_unit};"####)
    );
    assert!(PAGE.contains(r####"assert_eq!(hurwitz_norm(&hurwitz_unit(5)?)?, 1);"####));
    use ricemath_algebras::integral::{hurwitz_norm, hurwitz_unit};
    assert_eq!(hurwitz_norm(&hurwitz_unit(5)?)?, 1);
    Ok(())
}

#[test]
fn page_octonion_unit() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(
        PAGE.contains(r####"use ricemath_algebras::integral::{octonion_norm, octonion_unit};"####)
    );
    assert!(PAGE.contains(r####"assert_eq!(octonion_norm(2, &octonion_unit(2, 100)?)?, 1);"####));
    use ricemath_algebras::integral::{octonion_norm, octonion_unit};
    assert_eq!(octonion_norm(2, &octonion_unit(2, 100)?)?, 1);
    Ok(())
}

#[test]
fn page_hurwitz_nearest() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::integral::hurwitz_nearest;"####));
    assert!(
        PAGE.contains(
            r####"assert_eq!(hurwitz_nearest(&[0.5, 0.5, 0.5, 0.5])?, [1, 1, 1, 1]);"####
        )
    );
    use ricemath_algebras::integral::hurwitz_nearest;
    assert_eq!(hurwitz_nearest(&[0.5, 0.5, 0.5, 0.5])?, [1, 1, 1, 1]);
    Ok(())
}

#[test]
fn page_hurwitz_nearest_exact() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(
        PAGE.contains(r####"use ricemath_algebras::{Ratio, integral::hurwitz_nearest_exact};"####)
    );
    assert!(
        PAGE.contains(r####"assert_eq!(hurwitz_nearest_exact(&[half; 4])?, [1, 1, 1, 1]);"####)
    );
    use ricemath_algebras::{Ratio, integral::hurwitz_nearest_exact};
    let half = Ratio::new(1, 2)?;
    assert_eq!(hurwitz_nearest_exact(&[half; 4])?, [1, 1, 1, 1]);
    Ok(())
}

#[test]
fn page_octonion_nearest() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::integral::octonion_nearest;"####));
    assert!(PAGE.contains(r####"assert_eq!(octonion_nearest(1, &[0.0; 8])?, [0; 8]);"####));
    use ricemath_algebras::integral::octonion_nearest;
    assert_eq!(octonion_nearest(1, &[0.0; 8])?, [0; 8]);
    Ok(())
}

#[test]
fn page_octonion_nearest_exact() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(
        r####"use ricemath_algebras::{Ratio, Scalar, integral::octonion_nearest_exact};"####
    ));
    assert!(
        PAGE.contains(
            r####"assert_eq!(octonion_nearest_exact(1, &[Ratio::ZERO; 8])?, [0; 8]);"####
        )
    );
    use ricemath_algebras::{Ratio, Scalar, integral::octonion_nearest_exact};
    assert_eq!(octonion_nearest_exact(1, &[Ratio::ZERO; 8])?, [0; 8]);
    Ok(())
}

#[test]
fn page_hurwitz_div_rem_right() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::integral::hurwitz_div_rem_right;"####));
    assert!(PAGE.contains(r####"assert_eq!((q, r), ([2, 0, 0, 0], [0; 4]));"####));
    use ricemath_algebras::integral::hurwitz_div_rem_right;
    let (q, r) = hurwitz_div_rem_right(&[2, 0, 0, 0], &[2, 0, 0, 0])?;
    assert_eq!((q, r), ([2, 0, 0, 0], [0; 4]));
    Ok(())
}

#[test]
fn page_hurwitz_div_rem_left() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::integral::hurwitz_div_rem_left;"####));
    assert!(PAGE.contains(r####"assert_eq!((q, r), ([2, 0, 0, 0], [0; 4]));"####));
    use ricemath_algebras::integral::hurwitz_div_rem_left;
    let (q, r) = hurwitz_div_rem_left(&[2, 0, 0, 0], &[2, 0, 0, 0])?;
    assert_eq!((q, r), ([2, 0, 0, 0], [0; 4]));
    Ok(())
}

#[test]
fn page_octonion_div_rem_right() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::integral::octonion_div_rem_right;"####));
    assert!(PAGE.contains(r####"assert_eq!((q, r), (one, [0; 8]));"####));
    use ricemath_algebras::integral::octonion_div_rem_right;
    let one = [2, 0, 0, 0, 0, 0, 0, 0];
    let (q, r) = octonion_div_rem_right(1, &one, &one)?;
    assert_eq!((q, r), (one, [0; 8]));
    Ok(())
}

#[test]
fn page_octonion_div_rem_left() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::integral::octonion_div_rem_left;"####));
    assert!(PAGE.contains(r####"assert_eq!((q, r), (one, [0; 8]));"####));
    use ricemath_algebras::integral::octonion_div_rem_left;
    let one = [2, 0, 0, 0, 0, 0, 0, 0];
    let (q, r) = octonion_div_rem_left(1, &one, &one)?;
    assert_eq!((q, r), (one, [0; 8]));
    Ok(())
}

#[test]
fn page_derivation_matrix() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::octonion_symmetry::derivation_matrix;"####));
    assert!(PAGE.contains(r####"assert_eq!(d[0], [0; 8]);"####));
    use ricemath_algebras::octonion_symmetry::derivation_matrix;
    let a = [0_i64, 1, 0, 0, 0, 0, 0, 0];
    let b = [0_i64, 0, 1, 0, 0, 0, 0, 0];
    let d = derivation_matrix(&a, &b)?;
    assert_eq!(d[0], [0; 8]);
    Ok(())
}

#[test]
fn page_is_derivation() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::octonion_symmetry::is_derivation;"####));
    assert!(PAGE.contains(r####"assert!(is_derivation(&[[0_i64; 8]; 8])?);"####));
    use ricemath_algebras::octonion_symmetry::is_derivation;
    let mut identity = [[0_i64; 8]; 8];
    for (i, row) in identity.iter_mut().enumerate() {
        row[i] = 1;
    }
    assert!(!is_derivation(&identity)?);
    assert!(is_derivation(&[[0_i64; 8]; 8])?);
    Ok(())
}

#[test]
fn page_derivation_defect() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::octonion_symmetry::derivation_defect;"####));
    assert!(PAGE.contains(r####"assert_eq!(derivation_defect(&[[0.0_f64; 8]; 8])?, 0.0);"####));
    use ricemath_algebras::octonion_symmetry::derivation_defect;
    assert_eq!(derivation_defect(&[[0.0_f64; 8]; 8])?, 0.0);
    Ok(())
}

#[test]
fn page_is_automorphism() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::octonion_symmetry::is_automorphism;"####));
    assert!(PAGE.contains(r####"assert!(is_automorphism(&identity)?);"####));
    use ricemath_algebras::octonion_symmetry::is_automorphism;
    let mut identity = [[0_i64; 8]; 8];
    for (i, row) in identity.iter_mut().enumerate() {
        row[i] = 1;
    }
    assert!(is_automorphism(&identity)?);
    Ok(())
}

#[test]
fn page_automorphism_defect() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(
        PAGE.contains(r####"use ricemath_algebras::octonion_symmetry::automorphism_defect;"####)
    );
    assert!(PAGE.contains(r####"assert_eq!(automorphism_defect(&identity)?, 0.0);"####));
    use ricemath_algebras::octonion_symmetry::automorphism_defect;
    let mut identity = [[0.0_f64; 8]; 8];
    for (i, row) in identity.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    assert_eq!(automorphism_defect(&identity)?, 0.0);
    Ok(())
}

#[test]
fn page_derivation_basis() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(
        r####"use ricemath_algebras::octonion_symmetry::{derivation_basis, is_derivation};"####
    ));
    assert!(PAGE.contains(r####"assert!(is_derivation(&basis[0])?);"####));
    use ricemath_algebras::octonion_symmetry::{derivation_basis, is_derivation};
    let basis = derivation_basis::<i64>()?;
    assert_eq!(basis.len(), 14);
    assert!(is_derivation(&basis[0])?);
    Ok(())
}

#[test]
fn page_automorphism_from_triple() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::octonion_symmetry::{automorphism_from_triple, is_automorphism};"####));
    assert!(PAGE.contains(r####"assert!(is_automorphism(&m)?);"####));
    use ricemath_algebras::octonion_symmetry::{automorphism_from_triple, is_automorphism};
    let e = |k: usize| core::array::from_fn(|i| i64::from(i == k));
    let m = automorphism_from_triple(&[e(2), e(4), e(1)])?;
    assert!(is_automorphism(&m)?);
    Ok(())
}

#[test]
fn page_automorphism_from_triple_float() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::octonion_symmetry::{automorphism_defect, automorphism_from_triple_float};"####));
    assert!(PAGE.contains(r####"assert!(automorphism_defect(&m)? < 1e-12);"####));
    use ricemath_algebras::octonion_symmetry::{
        automorphism_defect, automorphism_from_triple_float,
    };
    let e = |k: usize| core::array::from_fn(|i| f64::from(u8::from(i == k)));
    let m = automorphism_from_triple_float(&[e(1), e(2), e(4)], 1e-12)?;
    assert!(automorphism_defect(&m)? < 1e-12);
    Ok(())
}

#[test]
fn page_exp_derivation() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(
        r####"use ricemath_algebras::octonion_symmetry::{derivation_matrix, exp_derivation};"####
    ));
    assert!(PAGE.contains(r####"assert!((m[0][0] - 1.0).abs() < 1e-12);"####));
    use ricemath_algebras::octonion_symmetry::{derivation_matrix, exp_derivation};
    let e = |k: usize| core::array::from_fn(|i| f64::from(u8::from(i == k)));
    let d = derivation_matrix(&e(1), &e(2))?;
    let (m, defect) = exp_derivation(&d)?;
    assert!(defect < 1e-12);
    assert!((m[0][0] - 1.0).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_triality_matrices() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::octonion_symmetry::triality_matrices;"####));
    assert!(PAGE.contains(r####"assert_eq!(b[1][1], -1);"####));
    use ricemath_algebras::octonion_symmetry::triality_matrices;
    let u = [0_i64, 1, 0, 0, 0, 0, 0, 0];
    let [l, r, b] = triality_matrices(&u)?;
    assert_eq!(l[2][3], -r[2][3]);
    assert_eq!(b[1][1], -1);
    Ok(())
}

#[test]
fn page_triality_identity_holds() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(
        PAGE.contains(
            r####"use ricemath_algebras::octonion_symmetry::triality_identity_holds;"####
        )
    );
    assert!(PAGE.contains(r####"assert!(triality_identity_holds(&u, &x, &y)?);"####));
    use ricemath_algebras::octonion_symmetry::triality_identity_holds;
    let u = [1_i64, 1, 0, 0, 0, 0, 0, 0];
    let x = [0_i64, 0, 1, 0, 0, 0, 0, 0];
    let y = [0_i64, 0, 0, 0, 1, 0, 0, 0];
    assert!(triality_identity_holds(&u, &x, &y)?);
    Ok(())
}

#[test]
fn page_octoniontable() {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::octonion_table::OctonionTable;"####));
    assert!(PAGE.contains(r####"assert_eq!(back, x);"####));
    use ricemath_algebras::octonion_table::OctonionTable;
    let table = OctonionTable::new(*OctonionTable::CYCLING.triples());
    assert!(table.validate().is_ok());
    assert_eq!(OctonionTable::CYCLING.product(1, 2), Ok((1, 4)));
    assert_eq!(OctonionTable::CYCLING.product(2, 1), Ok((-1, 4)));
    assert!(OctonionTable::new([[1, 2, 3]; 7]).validate().is_err());
    let x = [1_i64, 2, 3, 4, 5, 6, 7, 8];
    let (mut converted, mut back) = ([0_i64; 8], [0_i64; 8]);
    table.to_crate(&x, &mut converted).unwrap();
    table.from_crate(&converted, &mut back).unwrap();
    assert_eq!(back, x);
}

#[test]
fn page_quaternion_mul() {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::{Signature, cd, fast};"####));
    assert!(PAGE.contains(r####"assert_eq!(out, reference);"####));
    use ricemath_algebras::{Signature, cd, fast};
    let a = [1_i64; 4];
    let b = [2_i64; 4];
    let (mut out, mut reference) = ([0_i64; 4], [0_i64; 4]);
    fast::quaternion_mul(&a, &b, &mut out).unwrap();
    cd::mul(&Signature::QUATERNION, &a, &b, &mut reference).unwrap();
    assert_eq!(out, reference);
}

#[test]
fn page_octonion_mul() {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::{Signature, cd, fast};"####));
    assert!(PAGE.contains(r####"assert_eq!(out, reference);"####));
    use ricemath_algebras::{Signature, cd, fast};
    let a = [1_i64; 8];
    let b = [2_i64; 8];
    let (mut out, mut reference) = ([0_i64; 8], [0_i64; 8]);
    fast::octonion_mul(&a, &b, &mut out).unwrap();
    cd::mul(&Signature::OCTONION, &a, &b, &mut reference).unwrap();
    assert_eq!(out, reference);
}

#[test]
fn page_split_octonion_mul() {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::{Signature, cd, fast};"####));
    assert!(PAGE.contains(r####"assert_eq!(out, reference);"####));
    use ricemath_algebras::{Signature, cd, fast};
    let a = [1_i64; 8];
    let b = [2_i64; 8];
    let (mut out, mut reference) = ([0_i64; 8], [0_i64; 8]);
    fast::split_octonion_mul(&a, &b, &mut out).unwrap();
    cd::mul(&Signature::SPLIT_OCTONION, &a, &b, &mut reference).unwrap();
    assert_eq!(out, reference);
}

#[test]
fn page_rotate() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::rotation::rotate;"####));
    assert!(PAGE.contains(
        r####"assert!(v[0].abs() < 1e-12 && (v[1] - 1.0).abs() < 1e-12 && v[2].abs() < 1e-12);"####
    ));
    use ricemath_algebras::rotation::rotate;
    let v = rotate(&[1.0_f64, 0.0, 0.0, 1.0], &[1.0, 0.0, 0.0])?;
    assert!(v[0].abs() < 1e-12 && (v[1] - 1.0).abs() < 1e-12 && v[2].abs() < 1e-12);
    Ok(())
}

#[test]
fn page_rotation_to_matrix() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::rotation::rotation_to_matrix;"####));
    assert!(
        PAGE.contains(r####"assert!(m.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-12));"####)
    );
    use ricemath_algebras::rotation::rotation_to_matrix;
    let m = rotation_to_matrix(&[1.0_f64, 0.0, 0.0, 1.0])?;
    let want = [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
    assert!(m.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-12));
    Ok(())
}

#[test]
fn page_rotation_from_matrix() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::rotation::rotation_from_matrix;"####));
    assert!(
        PAGE.contains(r####"assert!((q[0] - c).abs() < 1e-12 && (q[3] - c).abs() < 1e-12);"####)
    );
    use ricemath_algebras::rotation::rotation_from_matrix;
    let q = rotation_from_matrix(&[0.0_f64, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0])?;
    let c = 0.5_f64.sqrt();
    assert!((q[0] - c).abs() < 1e-12 && (q[3] - c).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_from_axis_angle() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::rotation::from_axis_angle;"####));
    assert!(
        PAGE.contains(r####"assert!((q[0] - c).abs() < 1e-12 && (q[3] - c).abs() < 1e-12);"####)
    );
    use ricemath_algebras::rotation::from_axis_angle;
    let q = from_axis_angle(&[0.0_f64, 0.0, 1.0], core::f64::consts::FRAC_PI_2)?;
    let c = 0.5_f64.sqrt();
    assert!((q[0] - c).abs() < 1e-12 && (q[3] - c).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_to_axis_angle() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::rotation::to_axis_angle;"####));
    assert!(
        PAGE.contains(r####"assert!((angle - core::f64::consts::FRAC_PI_2).abs() < 1e-12);"####)
    );
    use ricemath_algebras::rotation::to_axis_angle;
    let (axis, angle) = to_axis_angle(&[1.0_f64, 0.0, 0.0, 1.0])?;
    assert!((axis[2] - 1.0).abs() < 1e-12);
    assert!((angle - core::f64::consts::FRAC_PI_2).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_from_rotation_vector() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::rotation::from_rotation_vector;"####));
    assert!(
        PAGE.contains(r####"assert!((q[0] - c).abs() < 1e-12 && (q[3] - c).abs() < 1e-12);"####)
    );
    use ricemath_algebras::rotation::from_rotation_vector;
    let q = from_rotation_vector(&[0.0_f64, 0.0, core::f64::consts::FRAC_PI_2])?;
    let c = 0.5_f64.sqrt();
    assert!((q[0] - c).abs() < 1e-12 && (q[3] - c).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_to_rotation_vector() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::rotation::to_rotation_vector;"####));
    assert!(
        PAGE.contains(r####"assert!((v[2] - core::f64::consts::FRAC_PI_2).abs() < 1e-12);"####)
    );
    use ricemath_algebras::rotation::to_rotation_vector;
    let v = to_rotation_vector(&[1.0_f64, 0.0, 0.0, 1.0])?;
    assert!((v[2] - core::f64::consts::FRAC_PI_2).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_from_euler() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::rotation::{EulerOrder, from_euler};"####));
    assert!(
        PAGE.contains(r####"assert!((q[0] - c).abs() < 1e-12 && (q[3] - c).abs() < 1e-12);"####)
    );
    use ricemath_algebras::rotation::{EulerOrder, from_euler};
    let q = from_euler(
        &[0.0_f64, 0.0, core::f64::consts::FRAC_PI_2],
        EulerOrder::Xyz,
    )?;
    let c = 0.5_f64.sqrt();
    assert!((q[0] - c).abs() < 1e-12 && (q[3] - c).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_to_euler() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::rotation::{EulerOrder, to_euler};"####));
    assert!(
        PAGE.contains(
            r####"assert!((angles[2] - core::f64::consts::FRAC_PI_2).abs() < 1e-12);"####
        )
    );
    use ricemath_algebras::rotation::{EulerOrder, to_euler};
    let (angles, lock) = to_euler(&[1.0_f64, 0.0, 0.0, 1.0], EulerOrder::Xyz)?;
    assert!(!lock);
    assert!(angles[0].abs() < 1e-12 && angles[1].abs() < 1e-12);
    assert!((angles[2] - core::f64::consts::FRAC_PI_2).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_angle_between() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::rotation::angle_between;"####));
    assert!(
        PAGE.contains(r####"assert!((angle - core::f64::consts::FRAC_PI_2).abs() < 1e-12);"####)
    );
    use ricemath_algebras::rotation::angle_between;
    let angle = angle_between(&[1.0_f64, 0.0, 0.0, 0.0], &[1.0, 0.0, 0.0, 1.0])?;
    assert!((angle - core::f64::consts::FRAC_PI_2).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_slerp() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::rotation::slerp;"####));
    assert!(PAGE.contains(
        r####"assert!((q[0] - half.cos()).abs() < 1e-12 && (q[3] - half.sin()).abs() < 1e-12);"####
    ));
    use ricemath_algebras::rotation::slerp;
    let q = slerp(&[1.0_f64, 0.0, 0.0, 0.0], &[1.0, 0.0, 0.0, 1.0], 0.5)?;
    let half = core::f64::consts::FRAC_PI_8;
    assert!((q[0] - half.cos()).abs() < 1e-12 && (q[3] - half.sin()).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_mean_rotation() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::rotation::mean_rotation;"####));
    assert!(PAGE.contains(r####"assert!((q[0].abs() - 1.0).abs() < 1e-12);"####));
    use ricemath_algebras::rotation::mean_rotation;
    let q = mean_rotation(&[[1.0_f64, 0.0, 0.0, 0.0]], &[1.0])?;
    assert!((q[0].abs() - 1.0).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_rotate_u() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::rotation::rotate_u;"####));
    assert!(PAGE.contains(r####"assert!((c[0] - 0.01).abs() < 1e-12);"####));
    use ricemath_algebras::rotation::rotate_u;
    let cv = [0.01_f64, 0.0, 0.0, 0.0, 0.01, 0.0, 0.0, 0.0, 0.01];
    let (y, c) = rotate_u(&[1.0, 0.0, 0.0, 0.0], &[0.0; 9], &[1.0, 0.0, 0.0], &cv)?;
    assert!((y[0] - 1.0).abs() < 1e-12);
    assert!((c[0] - 0.01).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_compose_u() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::rotation::compose_u;"####));
    assert!(PAGE.contains(r####"assert!((c[4] - 0.01).abs() < 1e-12);"####));
    use ricemath_algebras::rotation::compose_u;
    let cb = [0.01_f64, 0.0, 0.0, 0.0, 0.01, 0.0, 0.0, 0.0, 0.01];
    let (q, c) = compose_u(&[1.0, 0.0, 0.0, 0.0], &[0.0; 9], &[1.0, 0.0, 0.0, 0.0], &cb)?;
    assert!((q[0] - 1.0).abs() < 1e-12);
    assert!((c[4] - 0.01).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_inverse_rotation_u() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::rotation::inverse_rotation_u;"####));
    assert!(PAGE.contains(r####"assert!((c[0] - 0.04).abs() < 1e-12);"####));
    use ricemath_algebras::rotation::inverse_rotation_u;
    let c4 = [0.04_f64, 0.0, 0.0, 0.0, 0.04, 0.0, 0.0, 0.0, 0.04];
    let (q, c) = inverse_rotation_u(&[1.0, 0.0, 0.0, 1.0], &c4)?;
    assert!(q[3] < 0.0);
    assert!((c[0] - 0.04).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_basis_sign() {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::cd::basis_sign;"####));
    assert!(PAGE.contains(r####"assert_eq!(basis_sign(&[-1, -1], 2, 1), -1);"####));
    use ricemath_algebras::cd::basis_sign;
    const S: i8 = basis_sign(&[-1, -1], 1, 2);
    assert_eq!(S, 1); // i j = k
    assert_eq!(basis_sign(&[-1, -1], 2, 1), -1);
}

#[test]
fn page_moufang_left() {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::{Signature, division::moufang_left};"####));
    assert!(PAGE.contains(r####"assert_eq!(out, [0; 4]);"####));
    use ricemath_algebras::{Signature, division::moufang_left};
    let mut out = [1_i64; 4];
    let a = [1, 2, 3, 4];
    moufang_left(&Signature::QUATERNION, &a, &a, &a, &mut out).unwrap();
    assert_eq!(out, [0; 4]);
}

#[test]
fn page_moufang_right() {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::{Signature, division::moufang_right};"####));
    assert!(PAGE.contains(r####"assert_eq!(out, [0; 4]);"####));
    use ricemath_algebras::{Signature, division::moufang_right};
    let mut out = [1_i64; 4];
    let a = [1, 2, 3, 4];
    moufang_right(&Signature::QUATERNION, &a, &a, &a, &mut out).unwrap();
    assert_eq!(out, [0; 4]);
}

#[test]
fn page_moufang_middle() {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(
        PAGE.contains(r####"use ricemath_algebras::{Signature, division::moufang_middle};"####)
    );
    assert!(PAGE.contains(r####"assert_eq!(out, [0; 4]);"####));
    use ricemath_algebras::{Signature, division::moufang_middle};
    let mut out = [1_i64; 4];
    let a = [1, 2, 3, 4];
    moufang_middle(&Signature::QUATERNION, &a, &a, &a, &mut out).unwrap();
    assert_eq!(out, [0; 4]);
}

#[test]
fn page_sin() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::{Signature, exp_log::sin};"####));
    assert!(
        PAGE.contains(
            r####"assert_eq!(out.map(f64::to_bits), [0.0_f64, 1.0].map(f64::to_bits));"####
        )
    );
    use ricemath_algebras::{Signature, exp_log::sin};
    let mut out = [0.0_f64; 2];
    sin(&Signature::DUAL, &[0.0, 1.0], &mut out)?;
    assert_eq!(out.map(f64::to_bits), [0.0_f64, 1.0].map(f64::to_bits));
    Ok(())
}

#[test]
fn page_cos() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::{Signature, exp_log::cos};"####));
    assert!(PAGE.contains(
        r####"assert_eq!(out.map(f64::to_bits), [1.0_f64, -0.0].map(f64::to_bits));"####
    ));
    use ricemath_algebras::{Signature, exp_log::cos};
    let mut out = [0.0_f64; 2];
    cos(&Signature::DUAL, &[0.0, 1.0], &mut out)?;
    assert_eq!(out.map(f64::to_bits), [1.0_f64, -0.0].map(f64::to_bits));
    Ok(())
}

#[test]
fn page_sinh() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::{Signature, exp_log::sinh};"####));
    assert!(
        PAGE.contains(
            r####"assert_eq!(out.map(f64::to_bits), [0.0_f64, 1.0].map(f64::to_bits));"####
        )
    );
    use ricemath_algebras::{Signature, exp_log::sinh};
    let mut out = [0.0_f64; 2];
    sinh(&Signature::DUAL, &[0.0, 1.0], &mut out)?;
    assert_eq!(out.map(f64::to_bits), [0.0_f64, 1.0].map(f64::to_bits));
    Ok(())
}

#[test]
fn page_cosh() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::{Signature, exp_log::cosh};"####));
    assert!(
        PAGE.contains(
            r####"assert_eq!(out.map(f64::to_bits), [1.0_f64, 0.0].map(f64::to_bits));"####
        )
    );
    use ricemath_algebras::{Signature, exp_log::cosh};
    let mut out = [0.0_f64; 2];
    cosh(&Signature::DUAL, &[0.0, 1.0], &mut out)?;
    assert_eq!(out.map(f64::to_bits), [1.0_f64, 0.0].map(f64::to_bits));
    Ok(())
}

#[test]
fn page_dual_asin() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::dual::dual_asin;"####));
    assert!(PAGE.contains(r####"assert!(y[0].abs() < 1e-12 && (y[1] - 1.0).abs() < 1e-12);"####));
    use ricemath_algebras::dual::dual_asin;
    let y = dual_asin(&[0.0_f64, 1.0])?;
    assert!(y[0].abs() < 1e-12 && (y[1] - 1.0).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_dual_acos() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::dual::dual_acos;"####));
    assert!(PAGE.contains(r####"assert!((y[1] + 1.0).abs() < 1e-12);"####));
    use ricemath_algebras::dual::dual_acos;
    let y = dual_acos(&[0.0_f64, 1.0])?;
    assert!((y[0] - core::f64::consts::FRAC_PI_2).abs() < 1e-12);
    assert!((y[1] + 1.0).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_dual_asinh() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::dual::dual_asinh;"####));
    assert!(PAGE.contains(r####"assert!(y[0].abs() < 1e-12 && (y[1] - 1.0).abs() < 1e-12);"####));
    use ricemath_algebras::dual::dual_asinh;
    let y = dual_asinh(&[0.0_f64, 1.0])?;
    assert!(y[0].abs() < 1e-12 && (y[1] - 1.0).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_dual_acosh() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::dual::dual_acosh;"####));
    assert!(PAGE.contains(r####"assert!((y[1] - 1.0 / 3.0_f64.sqrt()).abs() < 1e-12);"####));
    use ricemath_algebras::dual::dual_acosh;
    let y = dual_acosh(&[2.0_f64, 1.0])?;
    assert!((y[0] - (2.0_f64 + 3.0_f64.sqrt()).ln()).abs() < 1e-12);
    assert!((y[1] - 1.0 / 3.0_f64.sqrt()).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_dual_atanh() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::dual::dual_atanh;"####));
    assert!(PAGE.contains(r####"assert!(y[0].abs() < 1e-12 && (y[1] - 1.0).abs() < 1e-12);"####));
    use ricemath_algebras::dual::dual_atanh;
    let y = dual_atanh(&[0.0_f64, 1.0])?;
    assert!(y[0].abs() < 1e-12 && (y[1] - 1.0).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_dual_exp_m1() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::dual::dual_exp_m1;"####));
    assert!(PAGE.contains(r####"assert!(y[0].abs() < 1e-12 && (y[1] - 1.0).abs() < 1e-12);"####));
    use ricemath_algebras::dual::dual_exp_m1;
    let y = dual_exp_m1(&[0.0_f64, 1.0])?;
    assert!(y[0].abs() < 1e-12 && (y[1] - 1.0).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_dual_ln_1p() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::dual::dual_ln_1p;"####));
    assert!(PAGE.contains(r####"assert!(y[0].abs() < 1e-12 && (y[1] - 1.0).abs() < 1e-12);"####));
    use ricemath_algebras::dual::dual_ln_1p;
    let y = dual_ln_1p(&[0.0_f64, 1.0])?;
    assert!(y[0].abs() < 1e-12 && (y[1] - 1.0).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_split_sqrt() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::split_complex::split_sqrt;"####));
    assert!(PAGE.contains(
        r####"assert_eq!(split_sqrt(&[4.0_f64, 0.0])?[0].to_bits(), 2.0_f64.to_bits());"####
    ));
    use ricemath_algebras::split_complex::split_sqrt;
    assert_eq!(split_sqrt(&[4.0_f64, 0.0])?[0].to_bits(), 2.0_f64.to_bits());
    Ok(())
}

#[test]
fn page_split_sin() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::split_complex::split_sin;"####));
    assert!(PAGE.contains(
        r####"assert_eq!(split_sin(&[0.0_f64, 0.0])?[0].to_bits(), 0.0_f64.to_bits());"####
    ));
    use ricemath_algebras::split_complex::split_sin;
    assert_eq!(split_sin(&[0.0_f64, 0.0])?[0].to_bits(), 0.0_f64.to_bits());
    Ok(())
}

#[test]
fn page_split_cos() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    assert!(PAGE.contains(r####"use ricemath_algebras::split_complex::split_cos;"####));
    assert!(PAGE.contains(
        r####"assert_eq!(split_cos(&[0.0_f64, 0.0])?[0].to_bits(), 1.0_f64.to_bits());"####
    ));
    use ricemath_algebras::split_complex::split_cos;
    assert_eq!(split_cos(&[0.0_f64, 0.0])?[0].to_bits(), 1.0_f64.to_bits());
    Ok(())
}

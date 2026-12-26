//! Runs the examples of the new sections of `docs/pages/functions.md` and checks that the page shows them.

use ricemath_algebras::Error;

#[test]
fn page_example_ratio() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    let half = ricemath_algebras::exact::fraction(2, 4)?;
    assert_eq!(half.numer(), 1);
    assert_eq!(half.denom(), 2);
    assert_eq!(
        ricemath_algebras::exact::fraction_inverse(half)?,
        ricemath_algebras::exact::fraction(2, 1)?
    );
    Ok(())
}

#[test]
fn page_example_surd() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{Fraction, Scalar, Surd};
    let x = Surd::<2>::new(Fraction::ONE, Fraction::ONE)?;
    assert_eq!(x.sign()?, 1);
    assert_eq!(x.checked_mul(x.inverse()?), Some(Surd::<2>::ONE));
    assert_eq!(
        Surd::<2>::default().coefficients(),
        (Fraction::ZERO, Fraction::ZERO)
    );
    Ok(())
}

#[test]
fn page_example_exact() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    let six = ricemath_algebras::exact::fraction(6, 1)?;
    assert_eq!(
        six.checked_div(ricemath_algebras::exact::fraction(4, 1)?),
        Some(ricemath_algebras::exact::fraction(3, 2)?)
    );
    assert_eq!(
        six.checked_div(ricemath_algebras::exact::fraction(0, 1)?),
        None
    );
    Ok(())
}

#[cfg(feature = "exact")]
#[test]
fn page_example_bigratio() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::BigRatio;
    let r = BigRatio::from_decimal("-10", "4")?;
    assert_eq!(r.to_string(), "-5/2");
    assert_eq!(BigRatio::from_f64(0.75)?.to_string(), "3/4");
    let third = BigRatio::from_i64(1).quotient(&BigRatio::from_i64(3))?;
    assert_eq!(third.to_string(), "1/3");
    let five_sevenths = ricemath_algebras::exact::fraction(5, 7)?;
    assert_eq!(
        BigRatio::from_ratio(five_sevenths).to_ratio(),
        Ok(five_sevenths)
    );
    Ok(())
}

#[test]
fn page_example_mulexact() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{
        Fraction, Signature,
        exact_scalar::{ExactScalar, mul_exact},
    };
    let h = ricemath_algebras::exact::fraction(1, 2)?;
    let mut out = [Fraction::exact_zero(), Fraction::exact_zero()];
    mul_exact(&Signature::COMPLEX, &[h, h], &[h, h], &mut out)?;
    assert_eq!(
        out,
        [
            ricemath_algebras::exact::fraction(0, 1)?,
            ricemath_algebras::exact::fraction(1, 2)?
        ]
    );
    Ok(())
}

#[test]
fn page_example_conjexact() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{Signature, exact_scalar::conj_exact};
    let mut out = [0_i64; 2];
    conj_exact(&Signature::COMPLEX, &[3_i64, 4], &mut out)?;
    assert_eq!(out, [3, -4]);
    Ok(())
}

#[test]
fn page_example_normexact() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{Signature, exact_scalar::norm_exact};
    assert_eq!(norm_exact(&Signature::QUATERNION, &[1_i64, 2, 3, 4])?, 30);
    Ok(())
}

#[test]
fn page_example_associatorexact() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{Signature, exact_scalar::associator_exact};
    let mut out = [0_i64; 2];
    associator_exact(&Signature::COMPLEX, &[1_i64, 2], &[3, 4], &[5, 6], &mut out)?;
    assert_eq!(out, [0, 0]);
    Ok(())
}

#[test]
fn page_example_inverseexact() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{Fraction, Signature, division::inverse_exact};
    let mut out = [Fraction::ZERO];
    inverse_exact(
        &Signature::REAL,
        &[ricemath_algebras::exact::fraction(2, 3)?],
        &mut out,
    )?;
    assert_eq!(out[0], ricemath_algebras::exact::fraction(3, 2)?);
    Ok(())
}

#[test]
fn page_example_divrightexact() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{Fraction, Signature, division::div_right_exact};
    let mut out = [Fraction::ZERO];
    div_right_exact(
        &Signature::REAL,
        &[ricemath_algebras::exact::fraction(3, 1)?],
        &[ricemath_algebras::exact::fraction(2, 1)?],
        &mut out,
    )?;
    assert_eq!(out[0], ricemath_algebras::exact::fraction(3, 2)?);
    Ok(())
}

#[test]
fn page_example_divleftexact() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{Fraction, Signature, division::div_left_exact};
    let mut out = [Fraction::ZERO];
    div_left_exact(
        &Signature::REAL,
        &[ricemath_algebras::exact::fraction(3, 1)?],
        &[ricemath_algebras::exact::fraction(2, 1)?],
        &mut out,
    )?;
    assert_eq!(out[0], ricemath_algebras::exact::fraction(3, 2)?);
    Ok(())
}

#[test]
fn page_example_interval() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::interval::Interval;
    let x = Interval::new(1.0f64, 2.0)?;
    assert!(x.contains(1.5));
    assert!(!x.contains(2.5));
    assert_eq!(x.width().to_bits(), 1.0f64.to_bits());
    assert_eq!(Interval::point(3.0f64).lo().to_bits(), 3.0f64.to_bits());
    assert!(Interval::new(2.0f64, 1.0).is_err());
    Ok(())
}

#[test]
fn page_example_mulinterval() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{
        Signature,
        interval::{Interval, mul_interval},
    };
    let a = [Interval::point(2.0f64)];
    let b = [Interval::point(3.0f64)];
    let mut out = [Interval::point(0.0f64)];
    mul_interval(&Signature::REAL, &a, &b, &mut out)?;
    assert!(out[0].contains(6.0));
    Ok(())
}

#[test]
fn page_example_conjinterval() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{
        Signature,
        interval::{Interval, conj_interval},
    };
    let a = [Interval::point(2.0f64)];
    let mut out = [Interval::point(0.0f64)];
    conj_interval(&Signature::REAL, &a, &mut out)?;
    assert!(out[0].contains(2.0));
    Ok(())
}

#[test]
fn page_example_norminterval() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{
        Signature,
        interval::{Interval, norm_interval},
    };
    let a = [Interval::point(3.0f64)];
    let n = norm_interval(&Signature::REAL, &a)?;
    assert!(n.contains(9.0));
    Ok(())
}

#[test]
fn page_example_inverseinterval() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{
        Signature,
        interval::{Interval, inverse_interval},
    };
    let a = [Interval::point(4.0f64)];
    let mut out = [Interval::point(0.0f64)];
    inverse_interval(&Signature::REAL, &a, &mut out)?;
    assert!(out[0].contains(0.25));
    let z = [Interval::new(-1.0f64, 1.0)?];
    assert!(inverse_interval(&Signature::REAL, &z, &mut out).is_err());
    Ok(())
}

#[test]
fn page_example_associatorinterval() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{
        Signature,
        interval::{Interval, associator_interval},
    };
    let x = [Interval::point(2.0f64)];
    let mut out = [Interval::point(1.0f64)];
    associator_interval(&Signature::REAL, &x, &x, &x, &mut out)?;
    assert!(out[0].contains(0.0));
    Ok(())
}

#[test]
fn page_example_evaluateinterval() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::interval::{Interval, evaluate_interval};
    use ricemath_algebras::{
        Signature,
        expression::{Step, check_expression},
    };
    let steps = [Step::Input(0), Step::Input(1), Step::Mul];
    let depth = check_expression(&steps, 2).unwrap();
    let a = [Interval::point(2.0f64)];
    let b = [Interval::point(3.0f64)];
    let mut stack = vec![Interval::point(0.0f64); depth];
    let mut out = [Interval::point(0.0f64)];
    evaluate_interval(&Signature::REAL, &steps, &[&a, &b], &mut stack, &mut out)?;
    assert!(out[0].contains(6.0));
    Ok(())
}

#[test]
fn page_example_productallordersinterval() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{
        Signature,
        interval::{Interval, product_all_orders_interval},
    };
    let f = [Interval::point(2.0f64)];
    let mut work = vec![Interval::point(0.0f64); 9];
    let mut out = [Interval::point(0.0f64)];
    product_all_orders_interval(&Signature::REAL, &[&f, &f, &f], &mut work, &mut out)?;
    assert!(out[0].contains(8.0));
    Ok(())
}

#[test]
fn page_example_iszero() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{
        Signature,
        interval::{Interval, Zeroness, is_zero},
    };
    let z = [Interval::point(0.0f64)];
    assert_eq!(is_zero(&Signature::REAL, &z)?, Zeroness::Zero);
    let p = [Interval::new(1.0f64, 2.0)?];
    assert_eq!(is_zero(&Signature::REAL, &p)?, Zeroness::NonZero);
    let w = [Interval::new(-1.0f64, 1.0)?];
    assert_eq!(is_zero(&Signature::REAL, &w)?, Zeroness::Unknown);
    Ok(())
}

#[test]
fn page_example_step() {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::expression::{Step, check_expression};
    let steps = [Step::Input(0), Step::Conj, Step::Input(1), Step::Mul];
    assert_eq!(check_expression(&steps, 2), Ok(2));
}

#[test]
fn page_example_checkexpression() {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::expression::{Step, check_expression};
    let steps = [Step::Input(0), Step::Input(1), Step::Mul];
    assert_eq!(check_expression(&steps, 2), Ok(2));
    assert!(check_expression(&steps, 1).is_err());
}

#[test]
fn page_example_evaluate() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{
        Signature,
        expression::{Step, evaluate},
    };
    let steps = [Step::Input(0), Step::Input(1), Step::Mul];
    let mut stack = [0i64; 2];
    let mut out = [0i64; 1];
    evaluate(
        &Signature::REAL,
        &steps,
        &[&[2i64], &[3i64]],
        &mut stack,
        &mut out,
    )?;
    assert_eq!(out, [6]);
    Ok(())
}

#[test]
fn page_example_leftbracketing() {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::expression::{Step, left_bracketing};
    let mut steps = [Step::Mul; 5];
    assert_eq!(left_bracketing(3, &mut steps), Ok(5));
    assert_eq!(
        steps,
        [
            Step::Input(0),
            Step::Input(1),
            Step::Mul,
            Step::Input(2),
            Step::Mul
        ]
    );
}

#[test]
fn page_example_rightbracketing() {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::expression::{Step, right_bracketing};
    let mut steps = [Step::Mul; 5];
    assert_eq!(right_bracketing(3, &mut steps), Ok(5));
    assert_eq!(
        steps,
        [
            Step::Input(0),
            Step::Input(1),
            Step::Input(2),
            Step::Mul,
            Step::Mul
        ]
    );
}

#[test]
fn page_example_balancedbracketing() {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::expression::{Step, balanced_bracketing, check_expression};
    let mut steps = [Step::Mul; 7];
    assert_eq!(balanced_bracketing(4, &mut steps), Ok(7));
    assert_eq!(check_expression(&steps, 4), Ok(3));
}

#[test]
fn page_example_bracketingcount() {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::expression::bracketing_count;
    assert_eq!(bracketing_count(4), Some(5));
    assert_eq!(bracketing_count(0), None);
}

#[test]
fn page_example_nextbracketing() {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::expression::{Step, next_bracketing, right_bracketing};
    let mut steps = [Step::Mul; 5];
    right_bracketing(3, &mut steps).unwrap();
    assert_eq!(next_bracketing(&mut steps), Ok(true));
    assert_eq!(next_bracketing(&mut steps), Ok(false));
}

#[test]
fn page_example_writeexpression() {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::expression::{Step, write_expression};
    let steps = [Step::Input(0), Step::Input(1), Step::Mul];
    let mut text = String::new();
    write_expression(&steps, &mut text).unwrap();
    assert_eq!(text, "x0*x1");
}

#[test]
fn page_example_parseexpression() {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::expression::{Step, parse_expression};
    let mut steps = [Step::Mul; 5];
    assert_eq!(parse_expression("(x0*x1)*x2", &mut steps), Ok(5));
    assert_eq!(
        steps,
        [
            Step::Input(0),
            Step::Input(1),
            Step::Mul,
            Step::Input(2),
            Step::Mul
        ]
    );
}

#[test]
fn page_example_uncertainty() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{Signature, uncertainty::*};
    let sig = Signature::REAL;
    let by_dev = Uncertainty::StdDev(&[0.5_f64]);
    let by_cov = Uncertainty::Covariance(&[0.25_f64]);
    let (mut out, mut cov1, mut cov2) = ([0.0_f64], [0.0_f64], [0.0_f64]);
    norm_u(&sig, &[3.0], &by_dev, &mut cov1)?;
    norm_u(&sig, &[3.0], &by_cov, &mut cov2)?;
    assert!((cov1[0] - cov2[0]).abs() < 1e-12);
    exp_u(&sig, &[0.0], &by_dev, &mut out, &mut cov1)?;
    assert!((out[0] - 1.0).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_example_stddevs() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::uncertainty::std_devs;
    let mut out = [0.0_f64];
    std_devs(&[4.0_f64], 1, &mut out)?;
    assert!((out[0] - 2.0).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_example_mulu() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{Signature, uncertainty::*};
    let sig = Signature::REAL;
    let ua = Uncertainty::StdDev(&[0.5_f64]);
    let ub = Uncertainty::StdDev(&[0.25_f64]);
    let mut out = [0.0_f64];
    let mut cov = [0.0_f64];
    mul_u(&sig, &[2.0], &ua, &[3.0], &ub, &mut out, &mut cov)?;
    assert!((out[0] - 6.0).abs() < 1e-12);
    assert!((cov[0] - 2.5).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_example_normu() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{Signature, uncertainty::*};
    let sig = Signature::REAL;
    let ua = Uncertainty::StdDev(&[0.5_f64]);
    let mut cov = [0.0_f64];
    let n = norm_u(&sig, &[3.0], &ua, &mut cov)?;
    assert!((n - 9.0).abs() < 1e-12);
    assert!((cov[0] - 9.0).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_example_inverseu() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{Signature, uncertainty::*};
    let sig = Signature::REAL;
    let ua = Uncertainty::StdDev(&[0.5_f64]);
    let mut out = [0.0_f64];
    let mut cov = [0.0_f64];
    inverse_u(&sig, &[2.0], &ua, &mut out, &mut cov)?;
    assert!((out[0] - 0.5).abs() < 1e-12);
    assert!((cov[0] - 1.0 / 64.0).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_example_divrightu() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{Signature, uncertainty::*};
    let sig = Signature::REAL;
    let ua = Uncertainty::StdDev(&[0.5_f64]);
    let ub = Uncertainty::StdDev(&[0.25_f64]);
    let mut out = [0.0_f64];
    let mut cov = [0.0_f64];
    div_right_u(&sig, &[6.0], &ua, &[2.0], &ub, &mut out, &mut cov)?;
    assert!((out[0] - 3.0).abs() < 1e-12);
    assert!((cov[0] - 13.0 / 64.0).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_example_divleftu() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{Signature, uncertainty::*};
    let sig = Signature::REAL;
    let ua = Uncertainty::StdDev(&[0.5_f64]);
    let ub = Uncertainty::StdDev(&[0.25_f64]);
    let mut out = [0.0_f64];
    let mut cov = [0.0_f64];
    div_left_u(&sig, &[6.0], &ua, &[2.0], &ub, &mut out, &mut cov)?;
    assert!((out[0] - 3.0).abs() < 1e-12);
    assert!((cov[0] - 13.0 / 64.0).abs() < 1e-12);
    Ok(())
}

#[test]
fn page_example_expu() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{Signature, uncertainty::*};
    let sig = Signature::REAL;
    let ua = Uncertainty::StdDev(&[0.5_f64]);
    let mut out = [0.0_f64];
    let mut cov = [0.0_f64];
    exp_u(&sig, &[0.0], &ua, &mut out, &mut cov)?;
    assert!((out[0] - 1.0).abs() < 1e-12);
    assert!((cov[0] - 0.25).abs() < 1e-6);
    Ok(())
}

#[test]
fn page_example_lnu() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{Signature, uncertainty::*};
    let sig = Signature::REAL;
    let ua = Uncertainty::StdDev(&[0.5_f64]);
    let mut out = [0.0_f64];
    let mut cov = [0.0_f64];
    ln_u(&sig, &[1.0], &ua, &mut out, &mut cov)?;
    assert!(out[0].abs() < 1e-12);
    assert!((cov[0] - 0.25).abs() < 1e-6);
    Ok(())
}

#[test]
fn page_example_evaluateuworklen() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{Signature, expression::Step, uncertainty::evaluate_u_work_len};
    let steps = [Step::Input(0), Step::Input(0), Step::Mul];
    assert!(evaluate_u_work_len(&Signature::REAL, &steps, 1)? > 0);
    Ok(())
}

#[test]
fn page_example_evaluateu() -> Result<(), Error> {
    // Given the example of the page, when it runs, then its asserts hold.
    use ricemath_algebras::{Signature, expression::Step, uncertainty::*};
    let sig = Signature::REAL;
    let steps = [Step::Input(0), Step::Input(0), Step::Mul];
    let mut work = vec![0.0_f64; evaluate_u_work_len(&sig, &steps, 1)?];
    let (mut stack, mut out, mut cov) = ([0.0_f64; 8], [0.0_f64], [0.0_f64]);
    let x = [2.0_f64];
    let u = [Uncertainty::StdDev(&[0.5])];
    evaluate_u(
        &sig,
        &steps,
        &[&x],
        &u,
        &mut stack,
        &mut work,
        &mut out,
        &mut cov,
    )?;
    assert!((out[0] - 4.0).abs() < 1e-12);
    assert!((cov[0] - 4.0).abs() < 1e-12);
    Ok(())
}

const NAMES: [&str; 41] = [
    "Fraction",
    "Surd",
    "Exact",
    "BigRatio",
    "mul_exact",
    "conj_exact",
    "norm_exact",
    "associator_exact",
    "inverse_exact",
    "div_right_exact",
    "div_left_exact",
    "Interval",
    "mul_interval",
    "conj_interval",
    "norm_interval",
    "inverse_interval",
    "associator_interval",
    "evaluate_interval",
    "product_all_orders_interval",
    "is_zero",
    "Step",
    "check_expression",
    "evaluate",
    "left_bracketing",
    "right_bracketing",
    "balanced_bracketing",
    "bracketing_count",
    "next_bracketing",
    "write_expression",
    "parse_expression",
    "Uncertainty",
    "std_devs",
    "mul_u",
    "norm_u",
    "inverse_u",
    "div_right_u",
    "div_left_u",
    "exp_u",
    "ln_u",
    "evaluate_u_work_len",
    "evaluate_u",
];

fn section<'a>(page: &'a str, name: &str) -> &'a str {
    let head = format!("\n### {name}\n");
    let start = page.find(&head).expect("a section of the page");
    let rest = &page[start + head.len()..];
    rest.split("\n### ")
        .next()
        .unwrap_or(rest)
        .split("\n## ")
        .next()
        .unwrap_or(rest)
}

#[test]
fn page_has_one_section_with_an_example_for_each_name() {
    // Given each new name, when the page is read, then it has one section with one example.
    let page = include_str!("../docs/pages/functions.md");
    for name in NAMES {
        assert_eq!(
            page.matches(&format!("\n### {name}\n")).count(),
            1,
            "{name}"
        );
        assert_eq!(
            section(page, name).matches("**Example:**").count(),
            1,
            "{name}"
        );
    }
}

#[test]
fn page_examples_are_the_tested_examples() {
    // Given each example of the new sections, when its lines are searched here, then they are found.
    let page = include_str!("../docs/pages/functions.md");
    let source: Vec<_> = include_str!("function_page_examples.rs")
        .lines()
        .map(str::trim)
        .collect();
    for name in NAMES {
        let block = section(page, name)
            .split("```rust\n")
            .nth(1)
            .expect("an example");
        let body = block.split("\n```").next().expect("the end of the example");
        let lines: Vec<_> = body.lines().map(str::trim).collect();
        assert!(
            source.windows(lines.len()).any(|w| w == lines),
            "no tested copy of the example of {name}"
        );
    }
}

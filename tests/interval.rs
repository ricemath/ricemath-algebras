//! Guaranteed interval bounds: containment against exact fractions, all bracketings, exact width 0.
#![cfg(feature = "exact")]

use ricemath_algebras::expression::{
    Step, evaluate, left_bracketing, next_bracketing, parse_expression, right_bracketing,
};
use ricemath_algebras::interval::{
    Interval, Zeroness, associator_interval, conj_interval, evaluate_interval, inverse_interval,
    is_zero, mul_interval, norm_interval, product_all_orders_interval,
};
use ricemath_algebras::{BigRatio, Error, Signature};

type Iv = Interval<f64>;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        i64::try_from(self.0 >> 40).unwrap() % 41 - 20
    }
}

/// An element with exact value `k/10` per component and the interval `[(k-1)/10, (k+1)/10]`.
fn element(rng: &mut Rng, dim: usize) -> (Vec<Iv>, Vec<BigRatio>) {
    let mut iv = Vec::new();
    let mut ex = Vec::new();
    for _ in 0..dim {
        let k = rng.next();
        let lo = f64::from(i32::try_from(k - 1).unwrap()) / 10.0;
        let hi = f64::from(i32::try_from(k + 1).unwrap()) / 10.0;
        iv.push(Iv::new(lo, hi).unwrap());
        ex.push(BigRatio::from_decimal(&k.to_string(), "10").unwrap());
    }
    (iv, ex)
}

fn inside(b: &Iv, x: &BigRatio) -> bool {
    BigRatio::from_f64(b.lo()).unwrap() <= *x && *x <= BigRatio::from_f64(b.hi()).unwrap()
}

fn exact_eval(sig: &Signature, steps: &[Step], inputs: &[Vec<BigRatio>]) -> Vec<BigRatio> {
    let refs: Vec<&[BigRatio]> = inputs.iter().map(Vec::as_slice).collect();
    let mut stack = vec![BigRatio::default(); 16 * sig.dim()];
    let mut out = vec![BigRatio::default(); sig.dim()];
    evaluate(sig, steps, &refs, &mut stack, &mut out).unwrap();
    out
}

fn steps_of(text: &str) -> Vec<Step> {
    let mut buf = [Step::Mul; 64];
    let n = parse_expression(text, &mut buf).unwrap();
    buf[..n].to_vec()
}

const SIGS: [Signature; 4] = [
    Signature::COMPLEX,
    Signature::QUATERNION,
    Signature::OCTONION,
    Signature::SPLIT_OCTONION,
];

#[test]
fn each_function_holds_the_exact_value() {
    let mut rng = Rng(7);
    for sig in SIGS {
        let d = sig.dim();
        for _ in 0..40 {
            let (a, ea) = element(&mut rng, d);
            let (b, eb) = element(&mut rng, d);
            let (c, ec) = element(&mut rng, d);
            let mut out = vec![Iv::point(0.0); d];
            let check = |out: &[Iv], text: &str, ins: &[Vec<BigRatio>]| {
                let want = exact_eval(&sig, &steps_of(text), ins);
                for (o, w) in out.iter().zip(&want) {
                    assert!(inside(o, w), "{text}");
                }
            };
            mul_interval(&sig, &a, &b, &mut out).unwrap();
            check(&out, "(x0*x1)", &[ea.clone(), eb.clone()]);
            conj_interval(&sig, &a, &mut out).unwrap();
            check(&out, "conj(x0)", core::slice::from_ref(&ea));
            associator_interval(&sig, &a, &b, &c, &mut out).unwrap();
            check(
                &out,
                "((x0*x1)*x2)-(x0*(x1*x2))",
                &[ea.clone(), eb.clone(), ec.clone()],
            );
            let n = norm_interval(&sig, &a).unwrap();
            let nn = exact_eval(&sig, &steps_of("(x0*conj(x0))"), core::slice::from_ref(&ea));
            assert!(inside(&n, nn.first().unwrap()));
            match inverse_interval(&sig, &a, &mut out) {
                Ok(()) => check(&out, "inv(x0)", core::slice::from_ref(&ea)),
                Err(e) => assert!(matches!(e, Error::NoValue { .. })),
            }
            let steps = steps_of("(inv(x0)*(x1*x2))-conj(x0)");
            let mut stack = vec![Iv::point(0.0); 16 * d];
            let ins: [&[Iv]; 3] = [&a, &b, &c];
            if evaluate_interval(&sig, &steps, &ins, &mut stack, &mut out).is_ok() {
                check(
                    &out,
                    "(inv(x0)*(x1*x2))-conj(x0)",
                    &[ea.clone(), eb.clone(), ec.clone()],
                );
            }
        }
    }
}

#[test]
fn all_bracketings_of_seven_octonions_are_inside() {
    let sig = Signature::OCTONION;
    let d = sig.dim();
    let n = 7;
    let mut rng = Rng(99);
    let (mut ivs, mut exs) = (Vec::new(), Vec::new());
    for _ in 0..n {
        let (iv, ex) = element(&mut rng, d);
        ivs.push(iv);
        exs.push(ex);
    }
    let refs: Vec<&[Iv]> = ivs.iter().map(Vec::as_slice).collect();
    let mut work = vec![Iv::point(0.0); n * n * d];
    let mut bound = vec![Iv::point(0.0); d];
    product_all_orders_interval(&sig, &refs, &mut work, &mut bound).unwrap();
    let mut rbr = [Step::Mul; 13];
    right_bracketing(n, &mut rbr).unwrap();
    let mut count = 0;
    loop {
        for (b, w) in bound.iter().zip(&exact_eval(&sig, &rbr, &exs)) {
            assert!(inside(b, w));
        }
        count += 1;
        if !next_bracketing(&mut rbr).unwrap() {
            break;
        }
    }
    assert_eq!(count, 132);
    // the bound of one bracketing is inside the bound of all of them
    let mut left = [Step::Mul; 13];
    left_bracketing(n, &mut left).unwrap();
    let mut stack = vec![Iv::point(0.0); 16 * d];
    let mut one = vec![Iv::point(0.0); d];
    evaluate_interval(&sig, &left, &refs, &mut stack, &mut one).unwrap();
    for (o, b) in one.iter().zip(&bound) {
        assert!(b.lo() <= o.lo() && o.hi() <= b.hi());
    }
}

#[test]
fn small_integer_quaternions_have_width_zero() {
    let sig = Signature::QUATERNION;
    let mut rng = Rng(3);
    let n = 5;
    let mut ivs = Vec::new();
    for _ in 0..n {
        let v: Vec<Iv> = (0..4)
            .map(|_| Iv::point(f64::from(i32::try_from(rng.next()).unwrap())))
            .collect();
        ivs.push(v);
    }
    let refs: Vec<&[Iv]> = ivs.iter().map(Vec::as_slice).collect();
    let mut work = vec![Iv::point(0.0); n * n * 4];
    let mut bound = vec![Iv::point(0.0); 4];
    product_all_orders_interval(&sig, &refs, &mut work, &mut bound).unwrap();
    for b in &bound {
        assert!(b.width() <= 0.0);
    }
    let mut out = vec![Iv::point(0.0); 4];
    mul_interval(&sig, &ivs[0], &ivs[1], &mut out).unwrap();
    assert!(out.iter().all(|b| b.width() <= 0.0));
}

#[test]
fn rounding_widens_by_a_step_and_a_zero_norm_has_no_inverse() {
    let sig = Signature::COMPLEX;
    let third = Iv::point(1.0 / 3.0);
    let mut out = vec![Iv::point(0.0); 2];
    mul_interval(&sig, &[third, third], &[third, third], &mut out).unwrap();
    assert!(out.iter().any(|b| b.width() > 0.0));
    assert!(out.iter().all(|b| b.width() < 1e-15));
    let wide = [Iv::new(-1.0, 1.0).unwrap(), Iv::point(0.0)];
    assert!(matches!(
        inverse_interval(&sig, &wide, &mut out),
        Err(Error::NoValue { .. })
    ));
    let n = norm_interval(&sig, &wide).unwrap();
    assert!(n.contains(0.0) && n.lo() >= 0.0);
}

#[test]
fn is_zero_has_three_answers() {
    let sig = Signature::COMPLEX;
    let z = Iv::point(0.0);
    let w = Iv::new(-0.5, 0.5).unwrap();
    let p = Iv::new(0.5, 1.0).unwrap();
    assert_eq!(is_zero(&sig, &[z, z]), Ok(Zeroness::Zero));
    assert_eq!(is_zero(&sig, &[z, p]), Ok(Zeroness::NonZero));
    assert_eq!(is_zero(&sig, &[z, w]), Ok(Zeroness::Unknown));
    assert!(is_zero(&sig, &[z]).is_err());
}

#[test]
fn f32_and_input_errors() {
    let sig = Signature::QUATERNION;
    let a: Vec<Interval<f32>> = (0..4_u8)
        .map(|k| Interval::point(f32::from(k) * 0.1))
        .collect();
    let mut out = vec![Interval::point(0.0_f32); 4];
    mul_interval(&sig, &a, &a, &mut out).unwrap();
    assert!(out.iter().all(|b| b.lo() <= b.hi()));
    assert!(mul_interval(&sig, &a[..3], &a, &mut out).is_err());
    assert!(Iv::new(1.0, 0.0).is_err());
    assert!(Iv::new(f64::NAN, 0.0).is_err());
    let big = Iv::point(f64::MAX);
    let mut o2 = vec![Iv::point(0.0); 2];
    assert!(matches!(
        mul_interval(&Signature::COMPLEX, &[big, big], &[big, big], &mut o2),
        Err(Error::NoValue { .. })
    ));
}

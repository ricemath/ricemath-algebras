//! Generated element function replays and independent algebra identities.
#[cfg(test)]
mod common;
use ricemath_algebras::{Error, Float, Signature, exp_log, mul};

fn call<T: Float>(f: &str, sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error> {
    match f {
        "sin" => exp_log::sin(sig, a, out),
        "cos" => exp_log::cos(sig, a, out),
        "sinh" => exp_log::sinh(sig, a, out),
        "cosh" => exp_log::cosh(sig, a, out),
        _ => panic!("unknown function {f}"),
    }
}

#[test]
fn real_restriction() {
    for (f, want) in [("sin", libm::sin(0.3)), ("cos", libm::cos(0.3)),
        ("sinh", libm::sinh(0.3)), ("cosh", libm::cosh(0.3))] {
        let mut out = [0.0; 2];
        call(f, &Signature::COMPLEX, &[0.3, 0.0], &mut out).unwrap();
        assert_eq!(out[0].to_bits(), want.to_bits());
    }
}

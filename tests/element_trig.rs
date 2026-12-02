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
    for (f, want) in [
        ("sin", libm::sin(0.3)),
        ("cos", libm::cos(0.3)),
        ("sinh", libm::sinh(0.3)),
        ("cosh", libm::cosh(0.3)),
    ] {
        let mut out = [0.0_f64; 2];
        call(f, &Signature::COMPLEX, &[0.3, 0.0], &mut out).unwrap();
        assert_eq!(out[0].to_bits(), want.to_bits());
    }
}

fn replay<T: Float>(text: &str) {
    let rows: Vec<_> = text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .collect();
    assert_eq!(rows.len(), 52);
    for line in rows {
        let r: Vec<_> = line.split('\t').collect();
        assert_eq!(r.len(), 9);
        let sig = common::sig(r[2]);
        let a: Vec<T> = common::nums(r[3]).into_iter().map(T::from_f64).collect();
        let mut out = vec![T::from_f64(9.0); if r[1] == "out" { 1 } else { sig.dim() + 1 }];
        let result = call(r[0], &sig, &a, &mut out);
        match r[4] {
            "InvalidInput:a" => {
                assert!(matches!(result, Err(Error::InvalidInput { name: "a", .. })))
            }
            "InvalidInput:out" => assert!(matches!(
                result,
                Err(Error::InvalidInput { name: "out", .. })
            )),
            "NoValue" => assert!(matches!(result, Err(Error::NoValue { .. }))),
            "-" => {
                result.unwrap();
                assert_eq!(out[sig.dim()].to_f64().to_bits(), 9.0_f64.to_bits());
                let (o, scales, x) = (common::nums(r[5]), common::nums(r[6]), common::nums(r[8]));
                assert_eq!(
                    (o.len(), scales.len(), x.len()),
                    (sig.dim(), sig.dim(), sig.dim())
                );
                for i in 0..sig.dim() {
                    let bound = common::num(r[7]) * common::eps::<T>() * scales[i];
                    for want in [o[i], x[i]] {
                        assert!(
                            common::within((out[i].to_f64() - want).abs(), bound),
                            "{line}: {i}"
                        );
                    }
                }
                identities(&sig, &a);
            }
            error => panic!("unknown error {error}"),
        }
    }
}

fn identities<T: Float>(sig: &Signature, a: &[T]) {
    let n = sig.dim();
    for (sine, cosine, sign) in [("sin", "cos", 1.0), ("sinh", "cosh", -1.0)] {
        let (mut s, mut c, mut ss, mut cc) = (
            vec![T::ZERO; n],
            vec![T::ZERO; n],
            vec![T::ZERO; n],
            vec![T::ZERO; n],
        );
        call(sine, sig, a, &mut s).unwrap();
        call(cosine, sig, a, &mut c).unwrap();
        mul(sig, &s, &s, &mut ss).unwrap();
        mul(sig, &c, &c, &mut cc).unwrap();
        let scale = 1.0
            + s.iter()
                .chain(&c)
                .map(|v| v.to_f64().abs())
                .sum::<f64>()
                .powi(2);
        for i in 0..n {
            let want = if i == 0 { 1.0 } else { 0.0 };
            assert!(common::within(
                (cc[i].to_f64() + sign * ss[i].to_f64() - want).abs(),
                64.0 * common::eps::<T>() * scale
            ));
        }
    }
    let negative: Vec<T> = a.iter().map(|v| -*v).collect();
    let (mut positive, mut negated) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    call("sin", sig, a, &mut positive).unwrap();
    call("sin", sig, &negative, &mut negated).unwrap();
    for (p, m) in positive.iter().zip(negated) {
        assert_eq!((-*p).to_f64().to_bits(), m.to_f64().to_bits());
    }
}

#[test]
fn fixture_rows_and_route_p() {
    replay::<f64>(include_str!("data/element_trig.tsv"));
    replay::<f32>(include_str!("data/element_trig_f32.tsv"));
}

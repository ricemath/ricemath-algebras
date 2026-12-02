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
fn real<T: Float>() {
    let r = T::from_f64(0.3);
    for (f, want) in
        ["sin", "cos", "sinh", "cosh"]
            .into_iter()
            .zip([r.sin(), r.cos(), r.sinh(), r.cosh()])
    {
        let mut out = [T::ZERO; 2];
        call(f, &Signature::COMPLEX, &[r, T::ZERO], &mut out).unwrap();
        assert_eq!(out[0].to_f64().to_bits(), want.to_f64().to_bits());
    }
}
fn replay<T: Float>(text: &str) {
    let mut count = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        count += 1;
        let r: Vec<_> = line.split('\t').collect();
        assert_eq!(r.len(), 9);
        let sig = common::sig(r[2]);
        let a: Vec<T> = common::nums(r[3]).into_iter().map(T::from_f64).collect();
        let mut out = vec![T::from_f64(9.0); if r[1] == "out" { 1 } else { sig.dim() + 1 }];
        match call(r[0], &sig, &a, &mut out) {
            Err(Error::InvalidInput { name, .. }) => {
                assert_eq!(r[4], format!("InvalidInput:{name}"));
            }
            Err(Error::NoValue { .. }) => assert_eq!(r[4], "NoValue"),
            Err(e) => panic!("{e}"),
            Ok(()) => {
                assert_eq!(r[4], "-");
                assert_eq!(out[sig.dim()].to_f64().to_bits(), 9.0_f64.to_bits());
                let o = common::nums(r[5]);
                let x = common::nums(r[8]);
                let scales = common::nums(r[6]);
                for values in [&o, &x, &scales] {
                    assert_eq!(values.len(), sig.dim());
                }
                for i in 0..sig.dim() {
                    let bound = common::num(r[7]) * common::eps::<T>() * scales[i];
                    for want in [o[i], x[i]] {
                        assert!(
                            common::within((out[i].to_f64() - want).abs(), bound),
                            "{line}"
                        );
                    }
                }
                identities(&sig, &a);
            }
        }
    }
    assert_eq!(count, 40);
}
fn identities<T: Float>(sig: &Signature, a: &[T]) {
    let n = sig.dim();
    for (sine, cosine, sign) in [("sin", "cos", 1.0), ("sinh", "cosh", -1.0)] {
        let [mut s, mut c, mut ss, mut cc] = [(); 4].map(|()| vec![T::ZERO; n]);
        call(sine, sig, a, &mut s).unwrap();
        call(cosine, sig, a, &mut c).unwrap();
        mul(sig, &s, &s, &mut ss).unwrap();
        mul(sig, &c, &c, &mut cc).unwrap();
        let magnitude = s
            .iter()
            .chain(&c)
            .fold(1.0, |sum, v| sum + v.to_f64().abs());
        let scale = magnitude * magnitude;
        for i in 0..n {
            let want = if i == 0 { 1.0 } else { 0.0 };
            let error = (cc[i].to_f64() + sign * ss[i].to_f64() - want).abs();
            assert!(common::within(error, 64.0 * common::eps::<T>() * scale));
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
    real::<f64>();
    real::<f32>();
    replay::<f64>(include_str!("data/element_trig.tsv"));
    replay::<f32>(include_str!("data/element_trig_f32.tsv"));
}

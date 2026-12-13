//! Boundary and degenerate-signature regressions for the fifteen listed mutations.
#[cfg(test)]
mod common;

use ricemath_algebras::dual::dual_asinh;
use ricemath_algebras::matrix::two_term_zero_divisors;
use ricemath_algebras::{Float, Signature, exp, inverse, ln, mul};

#[test]
fn degenerate_two_term_search_matches_exact_products() {
    // Given zero gammas, when the search runs, then its count and ordered tuples equal
    // exhaustive products of the candidate elements, including zero basis products.
    for sig in [Signature::DUAL, Signature::new(&[0, 0]).unwrap()] {
        let n = sig.dim();
        let mut expected = Vec::new();
        for i in 0..n {
            for j in i + 1..n {
                for s in [1_i8, -1] {
                    for k in 0..n {
                        for l in k + 1..n {
                            for t in [1_i8, -1] {
                                let mut a = vec![0_i64; n];
                                let mut b = vec![0_i64; n];
                                a[i] = 1;
                                a[j] = i64::from(s);
                                b[k] = 1;
                                b[l] = i64::from(t);
                                let mut product = vec![0_i64; n];
                                mul(&sig, &a, &b, &mut product).unwrap();
                                if product.iter().all(|&x| x == 0) {
                                    expected.push([
                                        i8::try_from(i).unwrap(),
                                        i8::try_from(j).unwrap(),
                                        s,
                                        i8::try_from(k).unwrap(),
                                        i8::try_from(l).unwrap(),
                                        t,
                                    ]);
                                }
                            }
                        }
                    }
                }
            }
        }
        let mut actual = vec![[99_i8; 6]; expected.len() + 1];
        assert_eq!(two_term_zero_divisors(&sig, &mut actual), expected.len());
        assert_eq!(&actual[..expected.len()], expected);
        assert_eq!(actual[expected.len()], [99; 6]);
    }
}

fn zero_and_tie_boundaries<T: Float>() {
    // Given tied maxima and signed zeros, when the functions run, then exact
    // inverse, nilpotent exponential/logarithm and asinh identities hold.
    let sig = Signature::DUAL;
    let one = T::ONE;
    let zero = T::ZERO;
    let mut out = [zero; 2];
    inverse(&sig, &[one, -one], &mut out).unwrap();
    for x in out {
        assert_eq!(x.to_f64().to_bits(), 1.0_f64.to_bits());
    }
    exp(&sig, &[zero, one], &mut out).unwrap();
    for x in out {
        assert_eq!(x.to_f64().to_bits(), 1.0_f64.to_bits());
    }
    ln(&sig, &[one, one], &mut out).unwrap();
    assert_eq!(out[0].to_f64().to_bits(), 0.0_f64.to_bits());
    assert_eq!(out[1].to_f64().to_bits(), 1.0_f64.to_bits());
    for z in [zero, -zero] {
        let result = dual_asinh(&[z, one]).unwrap();
        assert_eq!(result[0].to_f64().to_bits(), z.to_f64().to_bits());
        assert_eq!(result[1].to_f64().to_bits(), 1.0_f64.to_bits());
    }
}

#[test]
fn f64_zero_and_tie_boundaries() {
    zero_and_tie_boundaries::<f64>();
}

#[test]
fn f32_zero_and_tie_boundaries() {
    zero_and_tie_boundaries::<f32>();
}

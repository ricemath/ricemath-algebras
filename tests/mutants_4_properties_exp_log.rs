//! Mutant regressions for `is_alternative`: compare it with alternativity checked through `cd::mul`.
#[cfg(test)]
mod common;

use ricemath_algebras::{Signature, cd, is_alternative};

/// The basis element `e_i` of dimension `n`, as exact small integers in f64.
fn basis(n: usize, i: usize) -> Vec<f64> {
    let mut v = vec![0.0_f64; n];
    v[i] = 1.0;
    v
}

fn product(sig: &Signature, a: &[f64], b: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0_f64; sig.dim()];
    cd::mul(sig, a, b, &mut out).unwrap();
    out
}

/// The associator `(a b) c - a (b c)` of three basis elements, from the public product.
/// Every value is a small integer, so the f64 arithmetic is exact.
fn associator(sig: &Signature, i: usize, j: usize, k: usize) -> Vec<f64> {
    let n = sig.dim();
    let (a, b, c) = (basis(n, i), basis(n, j), basis(n, k));
    let left = product(sig, &product(sig, &a, &b), &c);
    let right = product(sig, &a, &product(sig, &b, &c));
    left.iter().zip(&right).map(|(l, r)| l - r).collect()
}

/// Alternativity by the linearised identities `A(x,y,z) + A(y,x,z) = 0` and
/// `A(z,x,y) + A(z,y,x) = 0` on all basis triples (both identities are bilinear in the repeated factor).
fn alternative_by_products(sig: &Signature) -> bool {
    let n = sig.dim();
    for i in 0..n {
        for j in 0..n {
            for k in 0..n {
                let left = associator(sig, i, j, k)
                    .iter()
                    .zip(&associator(sig, j, i, k))
                    .all(|(x, y)| (x + y).abs() < 0.5);
                let right = associator(sig, k, i, j)
                    .iter()
                    .zip(&associator(sig, k, j, i))
                    .all(|(x, y)| (x + y).abs() < 0.5);
                if !(left && right) {
                    return false;
                }
            }
        }
    }
    true
}

#[test]
fn is_alternative_matches_the_product_definition_on_every_gamma_list_to_three_levels() {
    // Given every gamma list in {-1, 0, 1} with 0 to 3 doublings, when is_alternative runs, then it
    // equals alternativity checked on the products of basis elements (both identities must hold).
    let mut lists: Vec<Vec<i8>> = vec![vec![]];
    for levels in 1..=3 {
        let mut next = Vec::new();
        for list in lists.iter().filter(|l| l.len() == levels - 1) {
            for g in [-1_i8, 0, 1] {
                let mut l = list.clone();
                l.push(g);
                next.push(l);
            }
        }
        lists.extend(next);
    }
    for gammas in &lists {
        let sig = Signature::new(gammas).unwrap();
        assert_eq!(
            is_alternative(&sig),
            alternative_by_products(&sig),
            "gammas {gammas:?}"
        );
    }
}

#[test]
fn sedenions_are_not_alternative_and_octonions_are() {
    // Given the named signatures, when is_alternative runs, then the composition algebras (to the
    // octonions and split octonions) are alternative and the sedenions are not.
    assert!(is_alternative(&Signature::OCTONION));
    assert!(is_alternative(&Signature::SPLIT_OCTONION));
    assert!(is_alternative(&Signature::QUATERNION));
    assert!(!is_alternative(&Signature::SEDENION));
    assert!(!alternative_by_products(&Signature::SEDENION));
}

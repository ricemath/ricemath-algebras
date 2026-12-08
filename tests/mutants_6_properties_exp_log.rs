//! Evidence for the equivalent mutants of `is_alternative` (see
//! `docs/mutants/6-properties-exp-log.md`), checked over valid signatures through the public API.
use ricemath_algebras::{Signature, basis_product, is_alternative, is_flexible};

/// Every signature with `levels` doublings: all gamma lists over {-1, 0, 1}.
fn signatures(levels: u32) -> impl Iterator<Item = Signature> {
    (0..3_u32.pow(levels)).map(move |code| {
        let gammas: Vec<i8> = (0..levels)
            .map(|p| i8::try_from(code / 3_u32.pow(p) % 3).unwrap() - 1)
            .collect();
        Signature::new(&gammas).unwrap()
    })
}

/// The coefficient of the associator `(e_i e_j) e_k - e_i (e_j e_k)`.
fn assoc(sig: &Signature, i: usize, j: usize, k: usize) -> i8 {
    let (s, ij) = basis_product(sig, i, j).unwrap();
    let (t, _) = basis_product(sig, ij, k).unwrap();
    let (u, jk) = basis_product(sig, j, k).unwrap();
    let (v, _) = basis_product(sig, i, jk).unwrap();
    s * t - u * v
}

/// Whether some basis triple satisfies `test`.
fn any_triple(n: usize, test: impl Fn(usize, usize, usize) -> bool) -> bool {
    (0..n).any(|i| (0..n).any(|j| (0..n).any(|k| test(i, j, k))))
}

#[test]
fn each_non_alternative_signature_also_fails_the_difference_forms() {
    // Given each signature of 0 to 5 levels that is not alternative, when a sum in `is_alternative` is
    // replaced by a difference, then some basis triple still makes both sides nonzero.
    let levels = 5; // six levels take too long for a debug run
    for sig in (0..=levels).flat_map(signatures) {
        if is_alternative(&sig) {
            continue;
        }
        let a = |i, j, k| assoc(&sig, i, j, k);
        assert!(any_triple(sig.dim(), |i, j, k| {
            a(i, j, k) != a(j, i, k) && a(k, i, j) + a(k, j, i) != 0
        }));
        assert!(any_triple(sig.dim(), |i, j, k| {
            a(i, j, k) + a(j, i, k) != 0 && a(k, i, j) != a(k, j, i)
        }));
    }
}

#[test]
fn signatures_up_to_four_levels_are_flexible() {
    // Given each signature of 0 to 4 levels, when `is_flexible` runs, then it is true and the
    // right alternative sum is minus the left one on every basis triple.
    for sig in (0..=4).flat_map(signatures) {
        assert!(is_flexible(&sig));
        let a = |i, j, k| assoc(&sig, i, j, k);
        assert!(!any_triple(sig.dim(), |i, j, k| {
            a(k, i, j) + a(k, j, i) != -(a(i, j, k) + a(j, i, k))
        }));
    }
}

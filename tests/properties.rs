//! Exact fixture replay and structural tests of the five algebra properties.
#[cfg(test)]
mod common;

use ricemath_algebras::Signature;
use ricemath_algebras::properties::{
    is_alternative, is_associative, is_commutative, is_composition, is_flexible,
};

#[test]
fn is_commutative_rows_replay() {
    let r = common::replay_exact("is_commutative", |s, _| Ok(common::flag(is_commutative(s))));
    assert_eq!((r.rows, r.error_rows), (126, 0));
}

#[test]
fn is_associative_rows_replay() {
    let r = common::replay_exact("is_associative", |s, _| Ok(common::flag(is_associative(s))));
    assert_eq!((r.rows, r.error_rows), (126, 0));
}

#[test]
fn is_alternative_rows_replay() {
    let r = common::replay_exact("is_alternative", |s, _| Ok(common::flag(is_alternative(s))));
    assert_eq!((r.rows, r.error_rows), (126, 0));
}

#[test]
fn is_flexible_rows_replay() {
    let r = common::replay_exact("is_flexible", |s, _| Ok(common::flag(is_flexible(s))));
    assert_eq!((r.rows, r.error_rows), (126, 0));
}

#[test]
fn is_composition_rows_replay() {
    let r = common::replay_exact("is_composition", |s, _| Ok(common::flag(is_composition(s))));
    assert_eq!((r.rows, r.error_rows), (126, 0));
}

/// Visit every signature through four levels, including all degenerate cases.
fn small_signatures(mut check: impl FnMut(&Signature)) {
    for levels in 0..=4 {
        for mut code in 0..3_usize.pow(levels) {
            let gammas: Vec<i8> = (0..levels)
                .map(|_| {
                    let gamma = i8::try_from(code % 3).unwrap() - 1;
                    code /= 3;
                    gamma
                })
                .collect();
            check(&Signature::new(&gammas).unwrap());
        }
    }
}

#[test]
fn associative_implies_alternative_implies_flexible() {
    small_signatures(|s| {
        let associative = is_associative(s);
        let alternative = is_alternative(s);
        let flexible = is_flexible(s);
        assert!(!associative || alternative, "{s:?}");
        assert!(!alternative || flexible, "{s:?}");
    });
}

#[test]
fn every_small_signature_is_flexible() {
    small_signatures(|s| assert!(is_flexible(s), "{s:?}"));
}

#[test]
fn composition_for_named_algebras() {
    for s in [
        Signature::REAL,
        Signature::COMPLEX,
        Signature::DUAL,
        Signature::QUATERNION,
        Signature::OCTONION,
        Signature::SPLIT_COMPLEX,
        Signature::SPLIT_QUATERNION,
        Signature::SPLIT_OCTONION,
    ] {
        assert!(is_composition(&s), "{s:?}");
    }
    assert!(!is_composition(&Signature::SEDENION));
}

#[test]
fn two_or_more_levels_are_not_commutative() {
    small_signatures(|s| {
        if s.levels() >= 2 {
            assert!(!is_commutative(s), "{s:?}");
        }
    });
}

#[test]
fn maximum_standard_algebra_is_flexible_but_not_alternative() {
    let s = Signature::standard(6).unwrap();
    assert!(is_flexible(&s));
    assert!(!is_alternative(&s));
}

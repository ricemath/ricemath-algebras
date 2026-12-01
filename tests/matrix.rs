//! Fixture replay and algebraic properties of multiplication matrices and cross7.
#[cfg(test)]
mod common;

use ricemath_algebras::matrix::{cross7, left_mul_matrix, right_mul_matrix};
use ricemath_algebras::{Error, Float, Signature, cd};

/// `exact.tsv` rows `dual_min` and `split_complex_min` are marked `NoValue`.
/// `e_1^2` is 0 or +1 there, so no entry negates `i64::MIN` and the matrix fits.
fn representable_min_row(s: &Signature, a: &[i64]) -> bool {
    (*s == Signature::DUAL || *s == Signature::SPLIT_COMPLEX)
        && a.len() == s.dim()
        && a.get(1) == Some(&i64::MIN)
        && a.iter().enumerate().all(|(i, v)| i == 1 || *v == 0)
}

/// Every column of `m` is `a e_j` from `cd::mul`.
fn acts_as_left(s: &Signature, a: &[i64], m: &[i64]) -> bool {
    let n = s.dim();
    (0..n).all(|j| {
        let mut basis = vec![0_i64; n];
        basis[j] = 1;
        common::binary(s, a, &basis, cd::mul::<i64>)
            .ok()
            .is_some_and(|via| apply(m, &basis) == via)
    })
}

#[test]
fn left_exact_rows_replay() {
    // The generator marks every `*_min` row `NoValue`. For the dual and split-complex
    // rows the stated formula fits; the closure checks that matrix, then reports the
    // fixture error so the other 21 rows still go through `replay_exact`.
    let translated = std::cell::Cell::new(0_usize);
    let r = common::replay_exact("left_mul_matrix", |s, a| {
        let got = common::unary(s, &a[0], s.dim() * s.dim(), left_mul_matrix::<i64>)?;
        if representable_min_row(s, &a[0]) {
            assert!(
                acts_as_left(s, &a[0], &got),
                "dual_min and split_complex_min must act as left multiplication"
            );
            translated.set(translated.get() + 1);
            return Err(Error::NoValue {
                reason: "fixture marks a representable minimum as NoValue",
            });
        }
        Ok(common::wide(&got))
    });
    assert_eq!(translated.get(), 2);
    assert_eq!((r.rows, r.error_rows), (23, 11));
}

#[test]
fn right_exact_rows_replay() {
    let r = common::replay_exact("right_mul_matrix", |s, a| {
        common::unary(s, &a[0], s.dim() * s.dim(), right_mul_matrix::<i64>)
            .map(|v| common::wide(&v))
    });
    assert_eq!((r.rows, r.error_rows), (24, 12));
}

#[test]
fn cross_exact_rows_replay() {
    let r = common::replay_exact("cross7", |_, a| {
        cross7(&common::arr(&a[0]), &common::arr(&a[1])).map(|v| common::wide(&v))
    });
    assert_eq!((r.rows, r.error_rows), (11, 1));
}

fn ints(seed: u64, n: usize) -> Vec<i64> {
    let mut x = seed;
    (0..n)
        .map(|_| {
            x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            i64::try_from(x >> 60).unwrap() - 8
        })
        .collect()
}

fn matrix(s: &Signature, a: &[i64], left: bool) -> Vec<i64> {
    let f = if left {
        left_mul_matrix::<i64>
    } else {
        right_mul_matrix::<i64>
    };
    common::unary(s, a, s.dim() * s.dim(), f).unwrap()
}

fn apply(m: &[i64], x: &[i64]) -> Vec<i64> {
    m.chunks_exact(x.len()).map(|row| dot(row, x)).collect()
}

fn dot(a: &[i64], b: &[i64]) -> i64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

#[test]
fn matrices_act_as_left_and_right_products() {
    for s in [
        Signature::QUATERNION,
        Signature::SPLIT_OCTONION,
        Signature::SEDENION,
        Signature::standard(6).unwrap(),
    ] {
        for seed in 0..8 {
            let a = ints(seed, s.dim());
            let x = ints(seed + 100, s.dim());
            assert_eq!(
                apply(&matrix(&s, &a, true), &x),
                common::binary(&s, &a, &x, cd::mul::<i64>).unwrap()
            );
            assert_eq!(
                apply(&matrix(&s, &a, false), &x),
                common::binary(&s, &x, &a, cd::mul::<i64>).unwrap()
            );
        }
    }
}

#[test]
fn commutative_matrices_agree() {
    for s in [Signature::COMPLEX, Signature::DUAL] {
        for seed in 0..16 {
            let a = ints(seed, s.dim());
            assert_eq!(matrix(&s, &a, true), matrix(&s, &a, false));
        }
    }
}

#[test]
fn quaternion_left_matrices_preserve_products() {
    let s = Signature::QUATERNION;
    for seed in 0..16 {
        let a = ints(seed, 4);
        let b = ints(seed + 200, 4);
        let ab = common::binary(&s, &a, &b, cd::mul::<i64>).unwrap();
        let (la, lb, lab) = (
            matrix(&s, &a, true),
            matrix(&s, &b, true),
            matrix(&s, &ab, true),
        );
        for k in 0..4 {
            for j in 0..4 {
                let entry: i64 = (0..4).map(|i| la[k * 4 + i] * lb[i * 4 + j]).sum();
                assert_eq!(lab[k * 4 + j], entry);
            }
        }
    }
}

#[test]
fn cross_is_alternating_orthogonal_and_has_lagrange_norm() {
    for seed in 0..32 {
        let u: [i64; 7] = common::arr(&ints(seed, 7));
        let v: [i64; 7] = common::arr(&ints(seed + 300, 7));
        let uv = cross7(&u, &v).unwrap();
        assert_eq!(cross7(&u, &u), Ok([0; 7]));
        assert_eq!(uv, cross7(&v, &u).unwrap().map(|x| -x));
        assert_eq!(dot(&uv, &u), 0);
        assert_eq!(dot(&uv, &v), 0);
        assert_eq!(
            dot(&uv, &uv),
            dot(&u, &u) * dot(&v, &v) - dot(&u, &v).pow(2)
        );
    }
}

#[test]
fn matrix_output_size_and_validation_order() {
    for f in [left_mul_matrix::<f64>, right_mul_matrix::<f64>] {
        let s = Signature::COMPLEX;
        for a in [&[1.0][..], &[f64::NAN, 0.0], &[0.0, f64::INFINITY]] {
            assert!(matches!(
                f(&s, a, &mut []),
                Err(Error::InvalidInput { name: "a", .. })
            ));
        }
        assert!(matches!(
            f(&s, &[1.0, 2.0], &mut [0.0; 3]),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        let mut out = [99.0; 6];
        f(&s, &[1.0, 2.0], &mut out).unwrap();
        assert_eq!(
            out.map(f64::to_bits),
            [1.0_f64, -2.0, 2.0, 1.0, 99.0, 99.0].map(f64::to_bits)
        );
    }
}

fn float_properties<T: Float>() {
    for f in [left_mul_matrix::<T>, right_mul_matrix::<T>] {
        let mut out = [T::ZERO; 4];
        f(&Signature::COMPLEX, &[T::MAX, T::MAX], &mut out).unwrap();
        assert!(out.iter().all(|x| x.is_valid()));
    }
    let mut u = [T::ZERO; 7];
    let mut v = [T::ZERO; 7];
    u[0] = T::MAX;
    v[1] = T::MAX;
    assert!(matches!(cross7(&u, &v), Err(Error::NoValue { .. })));
    u[0] = T::from_f64(f64::NAN);
    v[1] = T::from_f64(f64::INFINITY);
    assert!(matches!(
        cross7(&u, &v),
        Err(Error::InvalidInput { name: "u", .. })
    ));
    u[0] = T::ZERO;
    assert!(matches!(
        cross7(&u, &v),
        Err(Error::InvalidInput { name: "v", .. })
    ));
    v[1] = T::ONE;
    u[0] = T::ONE;
    let uv = cross7(&u, &v).unwrap();
    assert!(common::close(uv[2], T::ONE, 0.0));
}

#[test]
fn float_inputs_and_overflow() {
    float_properties::<f32>();
    float_properties::<f64>();
}

#[test]
fn minimum_integer_requires_overflow_only_when_negated() {
    for f in [left_mul_matrix::<i64>, right_mul_matrix::<i64>] {
        for s in [Signature::DUAL, Signature::SPLIT_COMPLEX] {
            let mut out = [0; 4];
            f(&s, &[0, i64::MIN], &mut out).unwrap();
            assert_eq!(apply(&out, &[1, 0]), [0, i64::MIN]);
        }
        assert!(matches!(
            f(&Signature::COMPLEX, &[0, i64::MIN], &mut [0; 4]),
            Err(Error::NoValue { .. })
        ));
    }
}

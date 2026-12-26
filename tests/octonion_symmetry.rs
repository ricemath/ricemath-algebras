//! Symmetries of the octonions: derivations, automorphisms, the basis of G2, triality maps.

use ricemath_algebras::octonion_symmetry::{
    Matrix8, automorphism_defect, automorphism_from_triple, automorphism_from_triple_float,
    derivation_basis, derivation_defect, derivation_matrix, exp_derivation, is_automorphism,
    is_derivation, triality_identity_holds, triality_matrices,
};
use ricemath_algebras::{Error, ExactScalar, Fraction, Scalar, Signature, mul};

fn e<S: Scalar>(k: usize) -> [S; 8] {
    core::array::from_fn(|i| if i == k { S::ONE } else { S::ZERO })
}

fn prod(a: &[i64; 8], b: &[i64; 8]) -> [i64; 8] {
    let mut o = [0_i64; 8];
    mul(&Signature::OCTONION, a, b, &mut o).unwrap();
    o
}

fn r(n: i128) -> Fraction {
    Fraction::new(n, 1).unwrap()
}

/// Exact rank of the rows (Gauss elimination over `Fraction`).
fn rank(mut rows: Vec<Vec<Fraction>>) -> usize {
    let cols = rows.first().map_or(0, Vec::len);
    let mut rk = 0;
    for c in 0..cols {
        let Some(p) = (rk..rows.len()).find(|&i| rows[i][c] != Fraction::ZERO) else {
            continue;
        };
        rows.swap(rk, p);
        let piv = rows[rk].clone();
        for (i, row) in rows.iter_mut().enumerate() {
            if i != rk && row[c] != Fraction::ZERO {
                let f = row[c].exact_div(&piv[c]).unwrap();
                for (cell, pv) in row.iter_mut().zip(&piv) {
                    let t = f.exact_mul(pv).unwrap();
                    *cell = cell.exact_sub(&t).unwrap();
                }
            }
        }
        rk += 1;
    }
    rk
}

fn flat(m: &Matrix8<i64>) -> Vec<Fraction> {
    m.iter().flatten().map(|&v| r(i128::from(v))).collect()
}

#[test]
fn derivation_rule_holds_exactly_for_pairs() {
    let mut seed = 12_345_i64;
    let mut next = || {
        seed = (seed * 1_103_515_245 + 12_345) % 2_147_483_648;
        seed % 7 - 3
    };
    for _ in 0..6 {
        let a: [i64; 8] = core::array::from_fn(|_| next());
        let b: [i64; 8] = core::array::from_fn(|_| next());
        let d = derivation_matrix(&a, &b).unwrap();
        assert!(is_derivation(&d).unwrap());
        // D(x y) = D(x) y + x D(y) on random x, y as well
        let x: [i64; 8] = core::array::from_fn(|_| next());
        let y: [i64; 8] = core::array::from_fn(|_| next());
        let ap = |v: &[i64; 8]| -> [i64; 8] {
            core::array::from_fn(|i| (0..8).map(|j| d[i][j] * v[j]).sum())
        };
        let lhs = ap(&prod(&x, &y));
        let (p, q) = (prod(&ap(&x), &y), prod(&x, &ap(&y)));
        let rhs: [i64; 8] = core::array::from_fn(|i| p[i] + q[i]);
        assert_eq!(lhs, rhs);
    }
    // a non derivation, and a real pair gives zero
    let mut id = [[0_i64; 8]; 8];
    for (i, row) in id.iter_mut().enumerate() {
        row[i] = 1;
    }
    assert!(!is_derivation(&id).unwrap());
    assert_eq!(
        derivation_matrix(&e::<i64>(0), &e::<i64>(3)).unwrap(),
        [[0; 8]; 8]
    );
}

#[test]
fn derivations_have_rank_14() {
    // the 14 basis matrices are derivations and independent
    let basis = derivation_basis::<i64>().unwrap();
    for m in &basis {
        assert!(is_derivation(m).unwrap());
    }
    assert_eq!(rank(basis.iter().map(flat).collect()), 14);
    // all derivations: the linear conditions on the 64 entries leave 14 free numbers
    let mut rows: Vec<Vec<Fraction>> = Vec::new();
    for i in 0..8 {
        for j in 0..8 {
            for k in 0..8 {
                // component k of M(e_i e_j) - M(e_i) e_j - e_i M(e_j), as a row in M[a][b]
                let mut row = vec![Fraction::ZERO; 64];
                let p = prod(&e(i), &e(j));
                for (idx, &s) in p.iter().enumerate().filter(|(_, s)| **s != 0) {
                    row[k * 8 + idx] = row[k * 8 + idx].exact_add(&r(i128::from(s))).unwrap();
                }
                for b in 0..8 {
                    // M(e_i) has component b equal to M[b][i]; times e_j
                    let q = prod(&e(b), &e(j));
                    let s = q[k];
                    if s != 0 {
                        let c = b * 8 + i;
                        row[c] = row[c].exact_sub(&r(i128::from(s))).unwrap();
                    }
                    let q2 = prod(&e(i), &e(b));
                    let s2 = q2[k];
                    if s2 != 0 {
                        let c = b * 8 + j;
                        row[c] = row[c].exact_sub(&r(i128::from(s2))).unwrap();
                    }
                }
                rows.push(row);
            }
        }
    }
    assert_eq!(64 - rank(rows), 14);
}

#[test]
fn automorphism_from_triples() {
    let ident = automorphism_from_triple(&[e::<i64>(1), e(2), e(4)]).unwrap();
    for (i, row) in ident.iter().enumerate() {
        for (j, &v) in row.iter().enumerate() {
            assert_eq!(v, i64::from(i == j));
        }
    }
    let m = automorphism_from_triple(&[e::<i64>(5), e(2), e(4)]).unwrap();
    assert!(is_automorphism(&m).unwrap());
    assert_eq!(m[0][0], 1);
    // orthogonal: M^T M = I
    for a in 0..8 {
        for b in 0..8 {
            let s: i64 = (0..8).map(|k| m[k][a] * m[k][b]).sum();
            assert_eq!(s, i64::from(a == b));
        }
    }
    // exact, with rational non-unit-vector entries
    let u1: [Fraction; 8] = core::array::from_fn(|i| match i {
        1 => Fraction::new(3, 5).unwrap(),
        2 => Fraction::new(4, 5).unwrap(),
        _ => Fraction::ZERO,
    });
    let mr = automorphism_from_triple(&[u1, e::<Fraction>(4), e::<Fraction>(7)]).unwrap();
    assert!(is_automorphism(&mr).unwrap());
    // u3 = u1 u2 is not a basic triple; neither a real part, nor a bad norm
    let (u1, u2) = (e::<i64>(1), e::<i64>(2));
    let u12 = prod(&u1, &u2);
    for bad in [
        [u1, u2, u12],
        [e(0), u2, e(4)],
        [[0, 2, 0, 0, 0, 0, 0, 0], u2, e(4)],
    ] {
        assert!(matches!(
            automorphism_from_triple(&bad),
            Err(Error::InvalidInput { name: "u", .. })
        ));
    }
}

#[test]
fn exp_and_float_triples() {
    let basis = derivation_basis::<f64>().unwrap();
    let mut d = [[0.0_f64; 8]; 8];
    for (k, b) in basis.iter().enumerate() {
        for (x, y) in d.iter_mut().flatten().zip(b.iter().flatten()) {
            *x += *y * (0.07 * f64::from(u8::try_from(k + 1).unwrap())).sin();
        }
    }
    assert!(derivation_defect(&d).unwrap() < 1e-12);
    let (m, defect) = exp_derivation(&d).unwrap();
    assert!(
        defect < 1e-12 && (defect - automorphism_defect(&m).unwrap()).abs() < f64::MIN_POSITIVE
    );
    assert!((m[0][0] - 1.0).abs() < 1e-12);
    // orthogonal
    for a in 0..8 {
        for b in 0..8 {
            let s: f64 = (0..8).map(|k| m[k][a] * m[k][b]).sum();
            assert!((s - f64::from(u8::from(a == b))).abs() < 1e-12);
        }
    }
    // images of the standard triple form a basic triple; the rebuilt map is m
    let col = |j: usize| -> [f64; 8] { core::array::from_fn(|i| m[i][j]) };
    let m2 = automorphism_from_triple_float(&[col(1), col(2), col(4)], 1e-12).unwrap();
    for (x, y) in m.iter().flatten().zip(m2.iter().flatten()) {
        assert!((x - y).abs() < 1e-11);
    }
    assert!(automorphism_defect(&m2).unwrap() < 1e-11);
    assert!(matches!(
        automorphism_from_triple_float(&[col(1), col(2), col(4)], -1.0),
        Err(Error::InvalidInput { name: "tol", .. })
    ));
    let mut nan = d;
    nan[0][0] = f64::NAN;
    assert!(exp_derivation(&nan).is_err());
    // a matrix that is no derivation gives a visible defect
    let mut id = [[0.0_f64; 8]; 8];
    for (i, row) in id.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    assert!(exp_derivation(&id).unwrap().1 > 0.1);
    // f32 works too
    let d32 = derivation_matrix(&e::<f32>(1), &e::<f32>(2)).unwrap();
    assert!(exp_derivation(&d32).unwrap().1 < 1e-4);
}

#[test]
fn triality_maps_and_identity() {
    // u of norm 1 with whole entries: units, and a rational unit (1/2)(1,1,1,1,0,0,0,0)
    let half = Fraction::new(1, 2).unwrap();
    let uq: [Fraction; 8] = core::array::from_fn(|i| if i < 4 { half } else { Fraction::ZERO });
    let ue = e::<i64>(5);
    for k in 0..8 {
        for l in 0..8 {
            assert!(triality_identity_holds(&ue, &e(k), &e(l)).unwrap());
            assert!(triality_identity_holds(&uq, &e(k), &e(l)).unwrap());
        }
    }
    // B(x y) = L(x) R(y) on the basis, for the matrices
    let [l, rm, b] = triality_matrices(&uq).unwrap();
    let ap = |m: &Matrix8<Fraction>, v: &[Fraction; 8]| -> [Fraction; 8] {
        core::array::from_fn(|i| {
            (0..8).fold(Fraction::ZERO, |s, j| {
                s.exact_add(&m[i][j].exact_mul(&v[j]).unwrap()).unwrap()
            })
        })
    };
    let rmul = |a: &[Fraction; 8], b: &[Fraction; 8]| -> [Fraction; 8] {
        let mut o = [Fraction::ZERO; 8];
        mul(&Signature::OCTONION, a, b, &mut o).unwrap();
        o
    };
    for k in 0..8 {
        for j in 0..8 {
            let (x, y) = (e::<Fraction>(k), e::<Fraction>(j));
            assert_eq!(ap(&b, &rmul(&x, &y)), rmul(&ap(&l, &x), &ap(&rm, &y)));
        }
    }
    // the maps are orthogonal for a unit u
    for a in 0..8 {
        for c in 0..8 {
            for m in [&l, &rm, &b] {
                let s = (0..8).fold(Fraction::ZERO, |s, k| {
                    s.exact_add(&m[k][a].exact_mul(&m[k][c]).unwrap()).unwrap()
                });
                assert_eq!(
                    s,
                    if a == c {
                        Fraction::ONE
                    } else {
                        Fraction::ZERO
                    }
                );
            }
        }
    }
}

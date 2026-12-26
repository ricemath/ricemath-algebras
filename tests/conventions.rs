//! Tests of `cd::basis_sign`, `octonion_table::OctonionTable` and the fast products of `fast`.

use ricemath_algebras::cd::{basis_product, basis_sign, mul};
use ricemath_algebras::fast::{octonion_mul, quaternion_mul, split_octonion_mul};
use ricemath_algebras::octonion_table::OctonionTable;
use ricemath_algebras::{Error, Fraction, Signature};

/// All gamma vectors of `levels` entries.
fn all_gammas(levels: usize) -> Vec<Vec<i8>> {
    let mut v = vec![vec![]];
    for _ in 0..levels {
        v = v
            .into_iter()
            .flat_map(|g| {
                [-1_i8, 0, 1].map(|x| {
                    let mut h = g.clone();
                    h.push(x);
                    h
                })
            })
            .collect();
    }
    v
}

fn check_sig(g: &[i8]) {
    let sig = Signature::new(g).unwrap();
    for i in 0..sig.dim() {
        for j in 0..sig.dim() {
            let (s, _) = basis_product(&sig, i, j).unwrap();
            assert_eq!(basis_sign(g, i, j), s, "{g:?} {i} {j}");
        }
    }
}

#[test]
fn basis_sign_agrees_with_basis_product() {
    for levels in 0..=4 {
        for g in all_gammas(levels) {
            check_sig(&g);
        }
    }
    check_sig(&[-1; 6]);
}

type Used = [[bool; 8]; 8];
type Fast = fn(&[Fraction], &[Fraction], &mut [Fraction]) -> Result<(), Error>;

fn mark(used: &mut Used, pairs: [(u8, u8); 3], value: bool) {
    for (p, q) in pairs {
        if let Some(c) = used
            .get_mut(usize::from(p.min(q)))
            .and_then(|r| r.get_mut(usize::from(p.max(q))))
        {
            *c = value;
        }
    }
}

fn is_used(used: &Used, p: u8, q: u8) -> bool {
    used[usize::from(p.min(q))][usize::from(p.max(q))]
}

/// The 30 Fano planes on the units 1 to 7, as lists of 7 unordered triples.
fn planes(lines: &mut Vec<[u8; 3]>, used: &mut Used, out: &mut Vec<Vec<[u8; 3]>>) {
    let mut first = None;
    'f: for i in 1..8_u8 {
        for j in (i + 1)..8 {
            if !is_used(used, i, j) {
                first = Some((i, j));
                break 'f;
            }
        }
    }
    let Some((i, j)) = first else {
        out.push(lines.clone());
        return;
    };
    for k in 1..8_u8 {
        if k == i || k == j || is_used(used, i, k) || is_used(used, j, k) {
            continue;
        }
        let pairs = [(i, j), (i, k), (j, k)];
        mark(used, pairs, true);
        lines.push([i, j, k]);
        planes(lines, used, out);
        lines.pop();
        mark(used, pairs, false);
    }
}

#[test]
fn exactly_480_signed_tables_are_valid() {
    let mut out = Vec::new();
    planes(&mut Vec::new(), &mut [[false; 8]; 8], &mut out);
    assert_eq!(out.len(), 30);
    let mut valid = 0;
    for plane in &out {
        for flips in 0..128_u32 {
            let mut t = [[0_u8; 3]; 7];
            for (n, (slot, line)) in t.iter_mut().zip(plane).enumerate() {
                *slot = if (flips >> n) & 1 == 1 {
                    [line[1], line[0], line[2]]
                } else {
                    *line
                };
            }
            if OctonionTable::new(t).validate().is_ok() {
                valid += 1;
            }
        }
    }
    assert_eq!(valid, 480);
}

#[test]
fn named_tables_and_conversion() {
    for t in [OctonionTable::DOUBLING, OctonionTable::CYCLING] {
        assert!(t.validate().is_ok());
    }
    let o = Signature::OCTONION;
    for i in 0..8 {
        for j in 0..8 {
            let (s, k) = basis_product(&o, i, j).unwrap();
            assert_eq!(OctonionTable::DOUBLING.product(i, j), Ok((s, k)));
        }
    }
    let x = [1_i64, 2, 3, 4, 5, 6, 7, 8];
    let mut same = [0_i64; 8];
    OctonionTable::DOUBLING.to_crate(&x, &mut same).unwrap();
    assert_eq!(same, x);
    // The conversion is a homomorphism: product in the table = product in the crate.
    let t = OctonionTable::CYCLING;
    let y = [2_i64, -1, 0, 3, 1, -2, 5, 4];
    let (mut cx, mut cy, mut cxy) = ([0_i64; 8], [0_i64; 8], [0_i64; 8]);
    t.to_crate(&x, &mut cx).unwrap();
    t.to_crate(&y, &mut cy).unwrap();
    mul(&o, &cx, &cy, &mut cxy).unwrap();
    let mut p = [0_i64; 8];
    for (i, xi) in x.iter().enumerate() {
        for (j, yj) in y.iter().enumerate() {
            let (s, k) = t.product(i, j).unwrap();
            p[k] += i64::from(s) * xi * yj;
        }
    }
    let mut back = [0_i64; 8];
    t.from_crate(&cxy, &mut back).unwrap();
    assert_eq!(back, p);
    assert!(OctonionTable::new([[1, 2, 3]; 7]).validate().is_err());
}

/// A deterministic stream of small fractions.
fn fractions(n: usize, seed: &mut u64) -> Vec<Fraction> {
    (0..n)
        .map(|_| {
            *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            let num = i128::from((*seed >> 33) % 201) - 100;
            let den = i128::from((*seed >> 20) % 17) + 1;
            Fraction::new(num, den).unwrap()
        })
        .collect()
}

#[test]
fn fast_products_equal_mul_over_ratio() {
    let mut seed = 7_u64;
    let cases: [(Signature, Fast); 3] = [
        (Signature::QUATERNION, quaternion_mul),
        (Signature::OCTONION, octonion_mul),
        (Signature::SPLIT_OCTONION, split_octonion_mul),
    ];
    for (sig, f) in cases {
        for _ in 0..200 {
            let a = fractions(sig.dim(), &mut seed);
            let b = fractions(sig.dim(), &mut seed);
            let mut x = vec![Fraction::default(); sig.dim()];
            let mut y = vec![Fraction::default(); sig.dim()];
            f(&a, &b, &mut x).unwrap();
            mul(&sig, &a, &b, &mut y).unwrap();
            assert_eq!(x, y);
        }
    }
}

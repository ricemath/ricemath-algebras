//! Sedenion zero divisors: the quartic, the exact determinant, the annihilator and the 42 planes.

use ricemath_algebras::matrix::two_term_zero_divisors;
use ricemath_algebras::zero_divisors::{
    ZeroDivisorTest, annihilator, annihilator_float, is_zero_divisor, is_zero_divisor_float,
    left_determinant, zero_divisor_planes, zero_divisor_quartic,
};
use ricemath_algebras::{Fraction, Signature, cd, left_mul_matrix};

#[cfg(test)]
mod common;

const S16: Signature = Signature::SEDENION;

/// A small linear congruential generator; the values only need to vary.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self, span: i64) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        i64::try_from((self.0 >> 33) % u64::try_from(2 * span + 1).unwrap()).unwrap() - span
    }
}

/// Determinant by the Bareiss method (route P, independent of the code under test).
fn bareiss(mut m: Vec<Vec<i128>>) -> i128 {
    let n = m.len();
    let (mut sign, mut prev) = (1_i128, 1_i128);
    for k in 0..n - 1 {
        if m[k][k] == 0 {
            let Some(r) = (k + 1..n).find(|&r| m[r][k] != 0) else {
                return 0;
            };
            m.swap(k, r);
            sign = -sign;
        }
        for i in k + 1..n {
            for j in k + 1..n {
                m[i][j] = (m[i][j] * m[k][k] - m[i][k] * m[k][j]) / prev;
            }
        }
        prev = m[k][k];
    }
    sign * m[n - 1][n - 1]
}

fn exact_det(v: &[i64; 16]) -> i128 {
    let mut flat = [0_i64; 256];
    left_mul_matrix(&S16, v, &mut flat).unwrap();
    bareiss(
        flat.chunks(16)
            .map(|r| r.iter().map(|&x| i128::from(x)).collect())
            .collect(),
    )
}

fn two_term(i: usize, j: usize, s: i64) -> [i64; 16] {
    let mut v = [0_i64; 16];
    v[i] = 1;
    v[j] = s;
    v
}

#[test]
fn determinant_is_n4_d2_squared() {
    let mut g = Lcg(7);
    for round in 0..60 {
        let mut v = [0_i64; 16];
        for x in &mut v {
            *x = g.next(2);
        }
        // Every third vector has a zero real part and a sparse shape, to reach more edge cases.
        if round % 3 == 0 {
            v[0] = 0;
            v[8] = 0;
        }
        let n: i64 = v.iter().map(|x| x * x).sum();
        let d2 = zero_divisor_quartic(&v).unwrap();
        assert_eq!(
            i128::from(left_determinant(&v).unwrap()),
            exact_det(&v),
            "{v:?}"
        );
        assert_eq!(i128::from(n).pow(4) * i128::from(d2).pow(2), exact_det(&v));
    }
}

#[test]
fn zero_divisor_iff_d2_zero_and_det_zero() {
    let mut g = Lcg(11);
    for _ in 0..40 {
        let mut v = [0_i64; 16];
        for x in &mut v {
            *x = g.next(1);
        }
        let zd = is_zero_divisor(&v).unwrap();
        let nonzero = v.iter().any(|&x| x != 0);
        assert_eq!(zd, nonzero && exact_det(&v) == 0, "{v:?}");
    }
    assert!(!is_zero_divisor(&[0_i64; 16]).unwrap());
    assert!(is_zero_divisor(&[1_i64; 16][..15]).is_err());
}

/// The rank of integer vectors by fraction-free elimination.
fn rank(rows: &[[i64; 16]]) -> usize {
    let mut m: Vec<Vec<i128>> = rows
        .iter()
        .map(|r| r.iter().map(|&x| i128::from(x)).collect())
        .collect();
    let mut rank = 0;
    for c in 0..16 {
        let Some(r) = (rank..m.len()).find(|&r| m[r][c] != 0) else {
            continue;
        };
        m.swap(r, rank);
        for i in rank + 1..m.len() {
            let (p, f) = (m[rank][c], m[i][c]);
            for j in 0..16 {
                m[i][j] = p * m[i][j] - f * m[rank][j];
            }
        }
        rank += 1;
    }
    rank
}

#[test]
fn annihilator_of_the_84_two_term_cases() {
    let planes = zero_divisor_planes();
    let mut cases = 0;
    for plane in planes {
        for s in [1, -1] {
            let v = two_term(usize::from(plane[0]), usize::from(plane[1]), s);
            let mut out = [[0_i64; 16]; 4];
            assert_eq!(annihilator(&v, &mut out).unwrap(), 4, "{v:?}");
            assert_eq!(rank(&out), 4, "{v:?}");
            for w in &out {
                let mut p = [1_i64; 16];
                cd::mul(&S16, &v, w, &mut p).unwrap();
                assert_eq!(p, [0; 16], "{v:?} {w:?}");
            }
            cases += 1;
        }
    }
    assert_eq!(cases, 84);
}

#[test]
fn annihilator_is_empty_without_zero_divisor() {
    let mut g = Lcg(5);
    let mut seen = 0;
    while seen < 20 {
        let mut v = [0_i64; 16];
        for x in &mut v {
            *x = g.next(2);
        }
        if zero_divisor_quartic(&v).unwrap() == 0 {
            continue;
        }
        let mut out = [[0_i64; 16]; 4];
        assert_eq!(annihilator(&v, &mut out).unwrap(), 0, "{v:?}");
        let mut f = [0.0_f64; 16];
        for (a, &b) in f.iter_mut().zip(&v) {
            *a = f64::from(i32::try_from(b).unwrap());
        }
        let mut fout = [[0.0_f64; 16]; 4];
        assert_eq!(annihilator_float(&f, &mut fout).unwrap(), 0, "{v:?}");
        seen += 1;
    }
}

#[test]
fn other_exact_zero_divisors_have_four_dimensional_annihilators() {
    // (e_3 + e_10) and a sum over a different kind of zero divisor found by search.
    let mut g = Lcg(23);
    let mut found = 0;
    while found < 5 {
        let mut v = [0_i64; 16];
        for x in &mut v {
            *x = g.next(1);
        }
        if !is_zero_divisor(&v).unwrap() {
            continue;
        }
        let mut out = [[0_i64; 16]; 4];
        assert_eq!(annihilator(&v, &mut out).unwrap(), 4, "{v:?}");
        assert_eq!(rank(&out), 4);
        for w in &out {
            let mut p = [1_i64; 16];
            cd::mul(&S16, &v, w, &mut p).unwrap();
            assert_eq!(p, [0; 16]);
        }
        found += 1;
    }
}

#[test]
fn float_annihilator_is_orthonormal_and_kills_v() {
    let v = {
        let mut v = [0.0_f64; 16];
        v[3] = 1.0;
        v[12] = -1.0;
        v
    };
    assert_eq!(is_zero_divisor_float(&v).unwrap(), ZeroDivisorTest::Yes);
    let mut out = [[0.0_f64; 16]; 4];
    assert_eq!(annihilator_float(&v, &mut out).unwrap(), 4);
    for (i, a) in out.iter().enumerate() {
        for (j, b) in out.iter().enumerate() {
            let d: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
            assert!((d - f64::from(u8::from(i == j))).abs() < 1e-12);
        }
        let mut p = [1.0_f64; 16];
        cd::mul(&S16, &v, a, &mut p).unwrap();
        assert!(p.iter().all(|x| x.abs() < 1e-12), "{p:?}");
    }
}

#[test]
fn float_three_way_answers() {
    let mut v = [0.0_f64; 16];
    assert_eq!(is_zero_divisor_float(&v).unwrap(), ZeroDivisorTest::No);
    v[1] = 1.0;
    assert_eq!(is_zero_divisor_float(&v).unwrap(), ZeroDivisorTest::No);
    // A rounded value of 1/3 gives an interval that holds 0 and is not a point.
    let t = 1.0_f64 / 3.0;
    let mut w = [0.0_f64; 16];
    w[1] = t;
    w[10] = t;
    assert_eq!(is_zero_divisor_float(&w).unwrap(), ZeroDivisorTest::Unknown);
    assert!(is_zero_divisor_float(&[f64::NAN; 16]).is_err());
}

#[test]
fn ratio_exact_test() {
    let h = Fraction::new(1, 2).unwrap();
    let z = Fraction::new(0, 1).unwrap();
    let mut v = [z; 16];
    v[1] = h;
    v[10] = h;
    assert!(is_zero_divisor(&v).unwrap());
    let mut out = [[z; 16]; 4];
    assert_eq!(annihilator(&v, &mut out).unwrap(), 4);
    v[0] = h;
    assert!(!is_zero_divisor(&v).unwrap());
    assert_eq!(
        zero_divisor_quartic(&v).unwrap(),
        Fraction::new(5, 16).unwrap()
    );
}

#[test]
fn planes_match_two_term_search() {
    let planes = zero_divisor_planes();
    let count = two_term_zero_divisors(&S16, &mut []);
    let mut all = vec![[0_i8; 6]; count];
    two_term_zero_divisors(&S16, &mut all);
    let mut expected: Vec<[u8; 2]> = Vec::new();
    for t in &all {
        let plane = [u8::try_from(t[0]).unwrap(), u8::try_from(t[1]).unwrap()];
        if expected.last() != Some(&plane) {
            expected.push(plane);
        }
    }
    assert_eq!(expected.len(), 42);
    assert_eq!(planes.to_vec(), expected);
    // Both signs of every plane are zero divisors and appear as first factors.
    for plane in planes {
        for s in [1_i8, -1] {
            assert!(all.iter().any(|t| t[0] == i8::try_from(plane[0]).unwrap()
                && t[1] == i8::try_from(plane[1]).unwrap()
                && t[2] == s));
        }
    }
}

#[test]
fn oracle_rows() {
    let table = common::Table::read_file("sedenion.tsv");
    for row in &table.rows {
        let args = common::int_args(&row[table.col("args")]);
        let v = args.first().map_or(&[][..], Vec::as_slice);
        let floats: Vec<f64> = v
            .iter()
            .map(|&x| f64::from(i32::try_from(x).unwrap()))
            .collect();
        let result = match row[table.col("function")].as_str() {
            "zero_divisor_quartic" => vec![i128::from(zero_divisor_quartic(v).unwrap())],
            "left_determinant" => vec![i128::from(left_determinant(v).unwrap())],
            "is_zero_divisor" => common::flag(is_zero_divisor(v).unwrap()),
            "annihilator" => {
                let mut out = [[0_i64; 16]; 16];
                vec![i128::try_from(annihilator(v, &mut out).unwrap()).unwrap()]
            }
            "is_zero_divisor_float" => vec![match is_zero_divisor_float(&floats).unwrap() {
                ZeroDivisorTest::Yes => 1,
                ZeroDivisorTest::No => 0,
                ZeroDivisorTest::Unknown => -1,
            }],
            "annihilator_float" => {
                let mut out = [[0.0_f64; 16]; 16];
                vec![i128::try_from(annihilator_float(&floats, &mut out).unwrap()).unwrap()]
            }
            "zero_divisor_planes" => zero_divisor_planes()
                .into_iter()
                .flatten()
                .map(i128::from)
                .collect(),
            name => panic!("unknown fixture function {name}"),
        };
        for column in ["o", "x"] {
            assert_eq!(result, common::exact(&row[table.col(column)]), "{row:?}");
        }
    }
    assert_eq!(table.rows.len(), 637);
}

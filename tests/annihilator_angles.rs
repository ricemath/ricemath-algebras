//! Principal angles between the annihilators of two sedenion zero divisors, and the zero divisor
//! made of two orthonormal imaginary octonions.

use ricemath_algebras::zero_divisors::{
    annihilator_angles, annihilator_float, is_zero_divisor, zero_divisor_from_octonions,
};
use ricemath_algebras::{Error, Float};

fn rows() -> Vec<(Vec<f64>, Vec<f64>, Vec<f64>)> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/annihilator_angles.tsv"
    ))
    .unwrap();
    let list = |s: &str| {
        s.split(';')
            .map(|x| x.parse::<f64>().unwrap())
            .collect::<Vec<_>>()
    };
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("case"))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            (list(f[1]), list(f[2]), list(f[3]))
        })
        .collect()
}

/// Given 1000 seeded pairs, when the angles are compared with the mpmath oracle, then they agree
/// within 64 eps (f64) and 64 eps (f32, inputs exact small integers).
#[test]
fn thousand_pairs_match_the_oracle() {
    let data = rows();
    assert_eq!(data.len(), 1000);
    let (mut worst64, mut worst32) = (0.0_f64, 0.0_f64);
    for (v, u, want) in &data {
        let mut out = [0.0_f64; 4];
        annihilator_angles(v, u, &mut out).unwrap();
        for (g, w) in out.iter().zip(want) {
            worst64 = worst64.max((g - w).abs());
        }
        let (v32, u32_): (Vec<f32>, Vec<f32>) = (
            v.iter().map(|&x| <f32 as Float>::from_f64(x)).collect(),
            u.iter().map(|&x| <f32 as Float>::from_f64(x)).collect(),
        );
        let mut o32 = [0.0_f32; 4];
        annihilator_angles(&v32, &u32_, &mut o32).unwrap();
        for (g, w) in o32.iter().zip(want) {
            worst32 = worst32.max((f64::from(*g) - w).abs());
        }
        assert!(out.windows(2).all(|p| p[0] <= p[1]));
    }
    assert!(worst64 < 64.0 * f64::EPSILON, "f64 worst {worst64:e}");
    assert!(
        worst32 < 64.0 * f64::from(f32::EPSILON),
        "f32 worst {worst32:e}"
    );
}

/// Given v and u = v or u = 3 v, when the angles are computed, then all four are 0.
#[test]
fn same_annihilator_gives_zero_angles() {
    for (v, _, _) in rows().iter().take(50) {
        let u: Vec<f64> = v.iter().map(|x| 3.0 * x).collect();
        for w in [v, &u] {
            let mut out = [1.0_f64; 4];
            annihilator_angles(v, w, &mut out).unwrap();
            assert!(out.iter().all(|a| *a < 16.0 * f64::EPSILON), "{out:?}");
        }
    }
}

/// Given a sedenion that is not a zero divisor, when `annihilator_angles` is called, then the
/// result is `InvalidInput`.
#[test]
fn non_zero_divisor_is_invalid() {
    let (v, _, _) = &rows()[0];
    let mut bad = [0.0_f64; 16];
    bad[0] = 1.0;
    bad[3] = 2.0;
    let mut out = [0.0_f64; 4];
    assert!(matches!(
        annihilator_angles(&bad, v, &mut out),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        annihilator_angles(v, &bad, &mut out),
        Err(Error::InvalidInput { .. })
    ));
    assert!(annihilator_angles(v, v, &mut out[..3]).is_err());
    assert!(annihilator_angles(&v[..15], v, &mut out).is_err());
}

/// Observed (not used by the method): the four cosines come in two equal pairs. The largest
/// difference between the first two and between the last two angles over the 1000 pairs is
/// below 1e-14 in f64.
#[test]
fn angles_come_in_two_equal_pairs() {
    let mut worst = 0.0_f64;
    for (v, u, _) in &rows() {
        let mut a = [0.0_f64; 4];
        annihilator_angles(v, u, &mut a).unwrap();
        worst = worst.max((a[0] - a[1]).abs()).max((a[2] - a[3]).abs());
    }
    assert!(worst < 1e-14, "pairs differ by {worst:e}");
    println!("pair difference f64: {worst:e}");
}

/// Given two orthonormal imaginary octonions, when the zero divisor is made, then it is one.
#[test]
fn octonion_pairs_make_zero_divisors() {
    for (i, j) in [(0, 1), (2, 5), (6, 3)] {
        let (mut a, mut b) = ([0.0_f64; 7], [0.0_f64; 7]);
        a[i] = 1.0;
        b[j] = 1.0;
        let mut v = [0.0_f64; 16];
        zero_divisor_from_octonions(&a, &b, &mut v).unwrap();
        let mut exact = [0_i64; 16];
        exact[1 + i] = 1;
        exact[9 + j] = 1;
        assert!(
            v.iter()
                .zip(exact)
                .all(|(x, e)| (x - f64::from(i32::try_from(e).unwrap())).abs() < 1e-300)
        );
        assert!(is_zero_divisor(&exact).unwrap());
    }
    // a rotated pair: (0.6, 0.8) and (-0.8, 0.6) in the plane e1, e2, with e5 for b
    let mut a = [0.0_f64; 7];
    let mut b = [0.0_f64; 7];
    a[0] = 0.6;
    a[1] = 0.8;
    b[0] = -0.8;
    b[1] = 0.6;
    let mut v = [0.0_f64; 16];
    zero_divisor_from_octonions(&a, &b, &mut v).unwrap();
    let mut basis = [[0.0_f64; 16]; 4];
    assert_eq!(annihilator_float(&v, &mut basis).unwrap(), 4);
    let mut out = [1.0_f64; 4];
    annihilator_angles(&v, &v, &mut out).unwrap();
    assert!(out.iter().all(|x| *x < 16.0 * f64::EPSILON));
}

/// Given vectors that are not orthonormal, then the result is `InvalidInput`.
#[test]
fn non_orthonormal_octonions_are_invalid() {
    let mut a = [0.0_f64; 7];
    a[0] = 1.0;
    let mut b = a;
    let mut v = [0.0_f64; 16];
    assert!(zero_divisor_from_octonions(&a, &b, &mut v).is_err());
    b = [0.0; 7];
    b[1] = 2.0;
    assert!(zero_divisor_from_octonions(&a, &b, &mut v).is_err());
    assert!(zero_divisor_from_octonions(&a, &b[..6], &mut v).is_err());
}

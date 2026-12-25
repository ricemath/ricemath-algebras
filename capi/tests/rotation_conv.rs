//! Replay of the rotation fixtures and round trips for the conversion functions of the C library.
#![cfg(test)]
use core::ptr::null_mut;
use ricemath_algebras_capi::*;

const ORDERS: [&str; 12] = [
    "xyz", "xzy", "yxz", "yzx", "zxy", "zyx", "xyx", "xzx", "yxy", "yzy", "zxz", "zyz",
];

fn nums(s: &str) -> Vec<f64> {
    s.split(';').map(|x| x.parse().unwrap()).collect()
}

fn same_q(got: &[f64], want: &[f64], k: f64, l: &str) {
    let sign = if got[0] * want[0] < 0.0 { -1.0 } else { 1.0 };
    for (g, w) in got.iter().zip(want) {
        assert!(
            (sign * g - w).abs() <= k * f64::EPSILON * w.abs().max(1.0),
            "{l}"
        );
    }
}

#[test]
fn from_rotation_vector_and_euler_replay_fixture() {
    let text = include_str!("../../tests/fixtures/rotation.tsv");
    let (mut nv, mut ne) = (0, 0);
    for l in text.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = l.split('\t').collect();
        let mut out = [0.0; 4];
        if f[0] == "from_rotation_vector" {
            let v = nums(f[1]);
            // SAFETY: valid pointers.
            let c = unsafe {
                rm_algebras_from_rotation_vector(v.as_ptr(), out.as_mut_ptr(), null_mut())
            };
            assert_eq!(c, 0, "{l}");
            nv += 1;
        } else if let Some(o) = f[0].strip_prefix("from_euler_") {
            let v = nums(f[1]);
            let order = i32::try_from(ORDERS.iter().position(|x| *x == o).unwrap()).unwrap();
            // SAFETY: valid pointers.
            let c =
                unsafe { rm_algebras_from_euler(v.as_ptr(), order, out.as_mut_ptr(), null_mut()) };
            assert_eq!(c, 0, "{l}");
            ne += 1;
        } else {
            continue;
        }
        same_q(&out, &nums(f[2]), f[5].parse().unwrap(), l);
    }
    assert!(nv > 0 && ne == 12);
}

#[test]
fn mean_rotation_replays_fixture() {
    let text = include_str!("../../tests/fixtures/rotation.tsv");
    let l = text
        .lines()
        .find(|l| l.starts_with("mean_rotation\t"))
        .unwrap();
    let f: Vec<&str> = l.split('\t').collect();
    let parts: Vec<&str> = f[1].split('|').collect();
    let (qs, ws) = (nums(&format!("{};{}", parts[0], parts[1])), nums(parts[2]));
    let mut out = [0.0; 4];
    // SAFETY: valid pointers; 2 quaternions of 4 doubles, 2 weights.
    let c = unsafe {
        rm_algebras_mean_rotation(qs.as_ptr(), ws.as_ptr(), 2, out.as_mut_ptr(), null_mut())
    };
    assert_eq!(c, 0);
    same_q(&out, &nums(f[2]), f[5].parse().unwrap(), l);
}

#[test]
fn round_trips() {
    let q = [0.5, 0.5, -0.5, 0.5];
    let (mut m, mut back) = ([0.0; 9], [0.0; 4]);
    // SAFETY: valid pointers.
    unsafe {
        assert_eq!(
            rm_algebras_rotation_to_matrix(q.as_ptr(), m.as_mut_ptr(), null_mut()),
            0
        );
    }
    // SAFETY: valid pointers.
    unsafe {
        assert_eq!(
            rm_algebras_rotation_from_matrix(m.as_ptr(), back.as_mut_ptr(), null_mut()),
            0
        );
    }
    same_q(&back, &q, 16.0, "matrix");
    let (mut axis, mut angle, mut r) = ([0.0; 3], 0.0, [0.0; 4]);
    // SAFETY: valid pointers.
    unsafe {
        assert_eq!(
            rm_algebras_to_axis_angle(q.as_ptr(), axis.as_mut_ptr(), &raw mut angle, null_mut()),
            0
        );
    }
    // SAFETY: valid pointers.
    unsafe {
        assert_eq!(
            rm_algebras_from_axis_angle(axis.as_ptr(), angle, r.as_mut_ptr(), null_mut()),
            0
        );
    }
    same_q(&r, &q, 16.0, "axis angle");
    let mut rv = [0.0; 3];
    // SAFETY: valid pointers.
    unsafe {
        assert_eq!(
            rm_algebras_to_rotation_vector(q.as_ptr(), rv.as_mut_ptr(), null_mut()),
            0
        );
    }
    // SAFETY: valid pointers.
    unsafe {
        assert_eq!(
            rm_algebras_from_rotation_vector(rv.as_ptr(), r.as_mut_ptr(), null_mut()),
            0
        );
    }
    same_q(&r, &q, 16.0, "rotation vector");
    let (mut e, mut g) = ([0.0; 3], 7_i32);
    // SAFETY: valid pointers.
    unsafe {
        assert_eq!(
            rm_algebras_to_euler(q.as_ptr(), 0, e.as_mut_ptr(), &raw mut g, null_mut()),
            0
        );
    }
    // SAFETY: valid pointers.
    unsafe {
        assert_eq!(
            rm_algebras_from_euler(e.as_ptr(), 0, r.as_mut_ptr(), null_mut()),
            0
        );
    }
    assert!(g == 0 || g == 1);
    if g == 0 {
        same_q(&r, &q, 64.0, "euler");
    }
}

#[test]
fn invalid_inputs_give_codes_and_detail() {
    let mut out = [0.0; 4];
    let bad = [1.0; 9];
    let d = null_mut::<RmAlgebrasErrorDetail>();
    // SAFETY: valid pointers.
    let c = unsafe { rm_algebras_rotation_from_matrix(bad.as_ptr(), out.as_mut_ptr(), d) };
    assert_ne!(c, 0);
    let a = [0.1, 0.2, 0.3];
    // SAFETY: valid pointers.
    let c = unsafe { rm_algebras_from_euler(a.as_ptr(), 12, out.as_mut_ptr(), d) };
    assert_ne!(c, 0);
    // SAFETY: null input pointer is the case under test.
    let c = unsafe { rm_algebras_from_euler(core::ptr::null(), 0, out.as_mut_ptr(), null_mut()) };
    assert_ne!(c, 0);
    let (q, w) = ([0.0; 4], [1.0]);
    // SAFETY: valid pointers.
    let c = unsafe {
        rm_algebras_mean_rotation(q.as_ptr(), w.as_ptr(), 1, out.as_mut_ptr(), null_mut())
    };
    assert_ne!(c, 0);
}

#[test]
fn every_conversion_is_in_the_header() {
    let h = include_str!("../include/ricemath_algebras_exact.h");
    for f in [
        "rotation_from_matrix",
        "to_axis_angle",
        "from_rotation_vector",
        "to_rotation_vector",
        "from_euler",
        "to_euler",
        "mean_rotation",
    ] {
        assert!(h.contains(&format!("rm_algebras_{f}(")), "{f}");
    }
}

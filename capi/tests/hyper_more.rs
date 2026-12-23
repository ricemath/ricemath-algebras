//! Replay of the rotation fixtures and coverage of the new C functions.
use ricemath_algebras_capi::*;

#[test]
fn from_axis_angle_replays_fixture() {
    let text = include_str!("../../tests/fixtures/rotation.tsv");
    let mut n = 0;
    for l in text.lines().filter(|l| l.starts_with("from_axis_angle\t")) {
        let f: Vec<&str> = l.split('\t').collect();
        let (a, ang) = f[1].split_once('|').unwrap();
        let axis: Vec<f64> = a.split(';').map(|x| x.parse().unwrap()).collect();
        let angle: f64 = ang.parse().unwrap();
        let want: Vec<f64> = f[2].split(';').map(|x| x.parse().unwrap()).collect();
        let k: f64 = f[5].parse().unwrap();
        let mut out = [0.0; 4];
        // SAFETY: valid pointers.
        let c = unsafe {
            rm_algebras_from_axis_angle(
                axis.as_ptr(),
                angle,
                out.as_mut_ptr(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(c, 0, "{l}");
        let sign = if out[0] * want[0] < 0.0 { -1.0 } else { 1.0 };
        for (g, w) in out.iter().zip(&want) {
            assert!(
                (sign * g - w).abs() <= k * f64::EPSILON * w.abs().max(1.0),
                "{l}"
            );
        }
        n += 1;
    }
    assert!(n > 0);
}

#[test]
fn every_new_function_is_in_the_header() {
    let h = include_str!("../include/ricemath_algebras_exact.h");
    for f in [
        "rotate",
        "rotation_to_matrix",
        "from_axis_angle",
        "angle_between",
        "slerp",
        "rotate_u",
        "compose_u",
        "inverse_rotation_u",
        "mul_u",
        "octonion_table_product",
    ] {
        assert!(h.contains(&format!("rm_algebras_{f}(")), "{f}");
    }
}

#[test]
fn rotate_u_identity_has_zero_covariance() {
    let (q, z, v) = ([1.0, 0.0, 0.0, 0.0], [0.0; 9], [1.0, 0.0, 0.0]);
    let (mut y, mut c) = ([0.0; 3], [1.0; 9]);
    // SAFETY: valid pointers.
    let code = unsafe {
        rm_algebras_rotate_u(
            q.as_ptr(),
            z.as_ptr(),
            v.as_ptr(),
            z.as_ptr(),
            y.as_mut_ptr(),
            c.as_mut_ptr(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!((code, y, c), (0, v, [0.0; 9]));
}

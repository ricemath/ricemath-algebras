//! Fixture replays and route P properties for split-complex coordinates.
#[cfg(test)]
mod common;

use ricemath_algebras::split_complex::{
    from_null_basis, split_from_polar, split_polar, to_null_basis,
};
use ricemath_algebras::{Error, Float, Signature, cd};

#[test]
fn exact_rows_replay() {
    let r = common::replay_exact("to_null_basis", |_, a| {
        to_null_basis(&common::arr(&a[0])).map(|v| common::wide(&v))
    });
    assert_eq!((r.rows, r.error_rows), (10, 2));
}

fn replay_floats<T: Float>() {
    let r = common::replay_float::<T, _>("split_polar", |_, a| {
        split_polar(&common::arr(&a[0])).map(|v| v.to_vec())
    });
    assert_eq!((r.rows, r.error_rows), (15, 5));
    let r = common::replay_float::<T, _>("split_from_polar", |_, a| {
        split_from_polar(a[0][0], a[1][0]).map(|v| v.to_vec())
    });
    assert_eq!((r.rows, r.error_rows), (12, 3));
    let r = common::replay_float::<T, _>("to_null_basis", |_, a| {
        to_null_basis(&common::arr(&a[0])).map(|v| v.to_vec())
    });
    assert_eq!((r.rows, r.error_rows), (6, 2));
    let r = common::replay_float::<T, _>("from_null_basis", |_, a| {
        from_null_basis(&common::arr(&a[0])).map(|v| v.to_vec())
    });
    assert_eq!((r.rows, r.error_rows), (7, 1));
}

#[test]
fn f64_rows_replay() {
    replay_floats::<f64>();
}

#[test]
fn f32_rows_replay() {
    replay_floats::<f32>();
}

#[test]
fn polar_round_trip_in_the_right_sector() {
    for z in [
        [1.0_f64, 0.0],
        [2.0, 1.0],
        [2.0, -1.0],
        [0.5, 0.125],
        [10.0, -9.0],
        [1.0, 1.0 - 1e-8],
    ] {
        let [rho, phi] = split_polar(&z).unwrap();
        let back = split_from_polar(rho, phi).unwrap();
        // |d(rho cosh(phi))| <= |cosh(phi)| d_rho + |rho sinh(phi)| d_phi;
        // the second coordinate swaps sinh/cosh. Each stage has k=16.
        let dr = 16.0 * f64::EPSILON * rho.abs();
        let dp = 16.0 * f64::EPSILON * phi.abs();
        for (i, (got, want)) in back.into_iter().zip(z).enumerate() {
            let (f, df) = if i == 0 {
                (phi.cosh(), phi.sinh())
            } else {
                (phi.sinh(), phi.cosh())
            };
            let bound = (f.abs() * dr + (rho * df).abs() * dp + 16.0 * f64::EPSILON * want.abs())
                * (1.0 + 16.0 * f64::EPSILON * (1.0 + phi.abs()));
            assert!(common::within((got - want).abs(), bound));
        }
    }
}

#[test]
fn null_basis_product_is_component_wise() {
    for (a, b) in [
        ([1_i64, 0], [0, 1]),
        ([2, 2], [3, -3]),
        ([-7, 4], [5, -2]),
        ([0, 0], [8, 9]),
        ([13, -6], [-11, -3]),
    ] {
        let mut product = [0; 2];
        cd::mul(&Signature::SPLIT_COMPLEX, &a, &b, &mut product).unwrap();
        let na = to_null_basis(&a).unwrap();
        let nb = to_null_basis(&b).unwrap();
        assert_eq!(
            to_null_basis(&product).unwrap(),
            [na[0] * nb[0], na[1] * nb[1]]
        );
    }
}

#[test]
fn null_basis_round_trip() {
    for z in [
        [0.0_f64, 0.0],
        [3.25, -7.5],
        [-1.0, 1.0],
        [2.0, 2.0],
        [1e100, -2e100],
        [1e-100, 2e-100],
    ] {
        let back = from_null_basis(&to_null_basis(&z).unwrap()).unwrap();
        // Two sums and one exact binary halving: gamma_2 <= 3 eps.
        // Cancellation is measured against |z0|+|z1|, not the result alone.
        let bound = 3.0 * f64::EPSILON * (z[0].abs() + z[1].abs());
        for (got, want) in back.into_iter().zip(z) {
            assert!(common::within((got - want).abs(), bound));
        }
    }
}

#[test]
fn null_polar_has_no_value() {
    assert!(matches!(
        split_polar(&[2.0, 2.0]),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn inputs_are_checked_in_argument_order() {
    for rho in [f64::NAN, f64::INFINITY, -1.0] {
        assert!(matches!(
            split_from_polar(rho, f64::NAN),
            Err(Error::InvalidInput { name: "rho", .. })
        ));
    }
    assert!(matches!(
        split_from_polar(1.0, f64::NAN),
        Err(Error::InvalidInput { name: "phi", .. })
    ));
    assert!(matches!(
        split_polar(&[0.0, f64::NAN]),
        Err(Error::InvalidInput { name: "z", .. })
    ));
    assert!(matches!(
        from_null_basis(&[f64::INFINITY, 0.0]),
        Err(Error::InvalidInput { name: "p", .. })
    ));
}

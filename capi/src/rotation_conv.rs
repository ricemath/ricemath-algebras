//! Conversions between quaternions, matrices, axis and angle, rotation vectors and Euler angles.
//!
//! Same form as `hyper_more.rs`: inputs first, outputs, then `detail`. All sizes are fixed
//! (quaternion 4, vector 3, matrix 9), so no length function is needed; `mean_rotation` takes the
//! count `n` of quaternions. Only `double` exists in the C library (no `float` export of any
//! rotation function). The Euler `order` is the index of `EulerOrder` in declaration order:
//! 0 xyz, 1 xzy, 2 yxz, 3 yzx, 4 zxy, 5 zyx, 6 xyx, 7 xzx, 8 yxy, 9 yzy, 10 zxz, 11 zyz.

use super::{Error, RmAlgebrasErrorDetail, finish, put, run};
use ricemath_algebras::rotation::{self, EulerOrder};

macro_rules! entry {
    ($detail:ident, [$(($n:ident, $null:expr)),*], $body:block) => {{
        let checks = [$(($null, stringify!($n))),*];
        let params: &[&[&str]] = &[$(&[stringify!($n)]),*];
        let result = run(&checks, params, || -> Result<(), Error> { $body });
        // SAFETY: `detail` is null or valid for a write, as the caller guarantees.
        unsafe { finish(result, $detail) }
    }};
}

fn arr<const N: usize>(p: *const f64) -> [f64; N] {
    let mut a = [0.0; N];
    // SAFETY: `p` is not null and valid for `N` reads (the caller's promise).
    a.copy_from_slice(unsafe { core::slice::from_raw_parts(p, N) });
    a
}

fn wr<const N: usize>(p: *mut f64, v: &[f64; N]) {
    // SAFETY: `p` is not null and valid for `N` writes (the caller's promise).
    unsafe { core::slice::from_raw_parts_mut(p, N) }.copy_from_slice(v);
}

fn order_of(order: i32) -> Result<EulerOrder, Error> {
    Ok(match order {
        0 => EulerOrder::Xyz,
        1 => EulerOrder::Xzy,
        2 => EulerOrder::Yxz,
        3 => EulerOrder::Yzx,
        4 => EulerOrder::Zxy,
        5 => EulerOrder::Zyx,
        6 => EulerOrder::Xyx,
        7 => EulerOrder::Xzx,
        8 => EulerOrder::Yxy,
        9 => EulerOrder::Yzy,
        10 => EulerOrder::Zxz,
        11 => EulerOrder::Zyz,
        _ => {
            return Err(Error::InvalidInput {
                name: "order",
                reason: "must be 0 to 11",
            });
        }
    })
}

/// The unit quaternion (w, x, y, z; 4 doubles) of a 3 by 3 rotation matrix (9 doubles, row by row).
///
/// # Safety
/// `matrix` is valid for 9 reads, `out` for 4 writes; `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_rotation_from_matrix(
    matrix: *const f64,
    out: *mut f64,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [(matrix, matrix.is_null()), (out, out.is_null())],
        {
            wr(out, &rotation::rotation_from_matrix(&arr::<9>(matrix))?);
            Ok(())
        }
    )
}

/// The unit axis (3 doubles) and the angle in radians (one double) of the unit quaternion `q`.
///
/// # Safety
/// `q` is valid for 4 reads, `axis` for 3 writes, `angle` for one write; `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_to_axis_angle(
    q: *const f64,
    axis: *mut f64,
    angle: *mut f64,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [
            (q, q.is_null()),
            (axis, axis.is_null()),
            (angle, angle.is_null())
        ],
        {
            let (a, t) = rotation::to_axis_angle(&arr::<4>(q))?;
            wr(axis, &a);
            // SAFETY: `angle` is not null and valid for one write.
            unsafe { put(angle, t) };
            Ok(())
        }
    )
}

/// The unit quaternion (4 doubles) of the rotation vector `vector` (3 doubles; length = angle).
///
/// # Safety
/// `vector` is valid for 3 reads, `out` for 4 writes; `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_from_rotation_vector(
    vector: *const f64,
    out: *mut f64,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [(vector, vector.is_null()), (out, out.is_null())],
        {
            wr(out, &rotation::from_rotation_vector(&arr::<3>(vector))?);
            Ok(())
        }
    )
}

/// The rotation vector (3 doubles) of the unit quaternion `q` (4 doubles).
///
/// # Safety
/// `q` is valid for 4 reads, `out` for 3 writes; `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_to_rotation_vector(
    q: *const f64,
    out: *mut f64,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(detail, [(q, q.is_null()), (out, out.is_null())], {
        wr(out, &rotation::to_rotation_vector(&arr::<4>(q))?);
        Ok(())
    })
}

/// The unit quaternion (4 doubles) of 3 Euler angles (radians) in sequence `order` (0 to 11).
///
/// # Safety
/// `angles` is valid for 3 reads, `out` for 4 writes; `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_from_euler(
    angles: *const f64,
    order: i32,
    out: *mut f64,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [(angles, angles.is_null()), (out, out.is_null())],
        {
            let o = order_of(order)?;
            wr(out, &rotation::from_euler(&arr::<3>(angles), o)?);
            Ok(())
        }
    )
}

/// The 3 Euler angles (radians) of `q` in sequence `order`; `gimbal` gets 1 at gimbal lock, else 0.
///
/// # Safety
/// `q` is valid for 4 reads, `angles` for 3 writes, `gimbal` for one write; `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_to_euler(
    q: *const f64,
    order: i32,
    angles: *mut f64,
    gimbal: *mut i32,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [
            (q, q.is_null()),
            (angles, angles.is_null()),
            (gimbal, gimbal.is_null())
        ],
        {
            let o = order_of(order)?;
            let (a, g) = rotation::to_euler(&arr::<4>(q), o)?;
            wr(angles, &a);
            // SAFETY: `gimbal` is not null and valid for one write.
            unsafe { put(gimbal, i32::from(g)) };
            Ok(())
        }
    )
}

/// The weighted mean rotation of `n` quaternions (`quaternions`: 4n doubles) with `n` weights.
/// `n` is at most 64; a larger `n` is an invalid input (the C library allocates nothing).
///
/// # Safety
/// `quaternions` is valid for 4n reads, `weights` for n reads, `out` for 4 writes; `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_mean_rotation(
    quaternions: *const f64,
    weights: *const f64,
    n: usize,
    out: *mut f64,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [
            (quaternions, quaternions.is_null()),
            (weights, weights.is_null()),
            (out, out.is_null())
        ],
        {
            const MAX: usize = 64;
            if n > MAX {
                return Err(Error::InvalidInput {
                    name: "n",
                    reason: "at most 64 quaternions",
                });
            }
            let mut qs = [[0.0_f64; 4]; MAX];
            let mut ws = [0.0_f64; MAX];
            // SAFETY: the pointers are not null and valid for 4n and n reads (the caller's promise).
            // SAFETY: the caller guarantees `quaternions` has 4 * n readable values.
            let qf = unsafe { core::slice::from_raw_parts(quaternions, 4 * n) };
            // SAFETY: the caller guarantees `weights` has n readable values.
            let wf = unsafe { core::slice::from_raw_parts(weights, n) };
            for (i, (slot, w)) in qs.iter_mut().zip(ws.iter_mut()).enumerate().take(n) {
                slot.copy_from_slice(qf.get(4 * i..4 * i + 4).ok_or(Error::InvalidInput {
                    name: "quaternions",
                    reason: "4n doubles",
                })?);
                *w = wf.get(i).copied().unwrap_or(0.0);
            }
            let q = qs.get(..n).unwrap_or(&[]);
            let w = ws.get(..n).unwrap_or(&[]);
            wr(out, &rotation::mean_rotation(q, w)?);
            Ok(())
        }
    )
}

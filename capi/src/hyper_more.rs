//! Rotations (with covariance), `_u` functions and octonion tables of the C library.
//!
//! Same form as `hyper.rs`: inputs first, outputs, then `detail`. A rotation covariance is nine
//! doubles (3 by 3, row by row). Not in C, with the reason: `Surd` and the expression evaluator
//! need a tree or a step list type that has no stable C layout yet.

use super::{Error, RmAlgebrasErrorDetail, Signature, finish, put, run};
use ricemath_algebras::octonion_table::OctonionTable;
use ricemath_algebras::rotation;
use ricemath_algebras::uncertainty::{self, Uncertainty};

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

/// Rotates the vector `v` (3 doubles) by the unit quaternion `q` (w, x, y, z); `out` holds 3 doubles.
///
/// # Safety
/// Every pointer is null or valid for its count (`q` 4, `v` 3, `out` 3); `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_rotate(
    q: *const f64,
    v: *const f64,
    out: *mut f64,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [(q, q.is_null()), (v, v.is_null()), (out, out.is_null())],
        {
            wr(out, &rotation::rotate(&arr::<4>(q), &arr::<3>(v))?);
            Ok(())
        }
    )
}

/// The 3 by 3 rotation matrix (9 doubles, row by row) of the unit quaternion `q`.
///
/// # Safety
/// As [`rm_algebras_rotate`] (`q` 4 reads, `out` 9 writes).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_rotation_to_matrix(
    q: *const f64,
    out: *mut f64,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(detail, [(q, q.is_null()), (out, out.is_null())], {
        wr(out, &rotation::rotation_to_matrix(&arr::<4>(q))?);
        Ok(())
    })
}

/// The unit quaternion of a rotation by `angle` (radians) about `axis` (3 doubles).
///
/// # Safety
/// As [`rm_algebras_rotate`] (`axis` 3 reads, `out` 4 writes).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_from_axis_angle(
    axis: *const f64,
    angle: f64,
    out: *mut f64,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(detail, [(axis, axis.is_null()), (out, out.is_null())], {
        wr(out, &rotation::from_axis_angle(&arr::<3>(axis), angle)?);
        Ok(())
    })
}

/// The angle in radians between the rotations `a` and `b` (4 doubles each).
///
/// # Safety
/// As [`rm_algebras_rotate`] (`a`, `b` 4 reads, `out` one write).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_angle_between(
    a: *const f64,
    b: *const f64,
    out: *mut f64,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [(a, a.is_null()), (b, b.is_null()), (out, out.is_null())],
        {
            let r = rotation::angle_between(&arr::<4>(a), &arr::<4>(b))?;
            // SAFETY: `out` is not null and valid for one write.
            unsafe { put(out, r) };
            Ok(())
        }
    )
}

/// The spherical interpolation from `a` to `b` at `t` (4 doubles each; `out` 4 doubles).
///
/// # Safety
/// As [`rm_algebras_rotate`] (`a`, `b` 4 reads, `out` 4 writes).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_slerp(
    a: *const f64,
    b: *const f64,
    t: f64,
    out: *mut f64,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [(a, a.is_null()), (b, b.is_null()), (out, out.is_null())],
        {
            wr(out, &rotation::slerp(&arr::<4>(a), &arr::<4>(b), t)?);
            Ok(())
        }
    )
}

/// Rotates `v` by `q` with covariances `cq`, `cv` (9 doubles each); gives `out` (3) and `cov_out` (9).
///
/// # Safety
/// Every pointer is null or valid for its count; `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_rotate_u(
    q: *const f64,
    cq: *const f64,
    v: *const f64,
    cv: *const f64,
    out: *mut f64,
    cov_out: *mut f64,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [
            (q, q.is_null()),
            (cq, cq.is_null()),
            (v, v.is_null()),
            (cv, cv.is_null()),
            (out, out.is_null()),
            (cov_out, cov_out.is_null())
        ],
        {
            let (y, c) =
                rotation::rotate_u(&arr::<4>(q), &arr::<9>(cq), &arr::<3>(v), &arr::<9>(cv))?;
            wr(out, &y);
            wr(cov_out, &c);
            Ok(())
        }
    )
}

/// Composes `a b` (b acts first) with covariances `ca`, `cb`; gives `out` (4) and `cov_out` (9).
///
/// # Safety
/// Every pointer is null or valid for its count; `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_compose_u(
    a: *const f64,
    ca: *const f64,
    b: *const f64,
    cb: *const f64,
    out: *mut f64,
    cov_out: *mut f64,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [
            (a, a.is_null()),
            (ca, ca.is_null()),
            (b, b.is_null()),
            (cb, cb.is_null()),
            (out, out.is_null()),
            (cov_out, cov_out.is_null())
        ],
        {
            let (y, c) =
                rotation::compose_u(&arr::<4>(a), &arr::<9>(ca), &arr::<4>(b), &arr::<9>(cb))?;
            wr(out, &y);
            wr(cov_out, &c);
            Ok(())
        }
    )
}

/// The inverse rotation with covariance `R^T C R`; gives `out` (4) and `cov_out` (9).
///
/// # Safety
/// Every pointer is null or valid for its count; `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_inverse_rotation_u(
    q: *const f64,
    cq: *const f64,
    out: *mut f64,
    cov_out: *mut f64,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [
            (q, q.is_null()),
            (cq, cq.is_null()),
            (out, out.is_null()),
            (cov_out, cov_out.is_null())
        ],
        {
            let (y, c) = rotation::inverse_rotation_u(&arr::<4>(q), &arr::<9>(cq))?;
            wr(out, &y);
            wr(cov_out, &c);
            Ok(())
        }
    )
}

/// Product with uncertainty. `cov_a`, `cov_b` are `dim * dim` covariances (row by row); `cov_out`
/// receives `dim * dim` values.
///
/// # Safety
/// Every pointer is null or valid for its length; `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_mul_u(
    sig: *const i8,
    sig_len: usize,
    a: *const f64,
    cov_a: *const f64,
    b: *const f64,
    cov_b: *const f64,
    out: *mut f64,
    cov_out: *mut f64,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [
            (sig, sig.is_null()),
            (a, a.is_null()),
            (cov_a, cov_a.is_null()),
            (b, b.is_null()),
            (cov_b, cov_b.is_null()),
            (out, out.is_null()),
            (cov_out, cov_out.is_null())
        ],
        {
            // SAFETY: `sig` is not null and valid for `sig_len` reads.
            let s = Signature::new(unsafe { core::slice::from_raw_parts(sig, sig_len) })?;
            let n = s.dim();
            // SAFETY: each pointer is not null and valid for the counts of the contract.
            let av = unsafe { core::slice::from_raw_parts(a, n) };
            // SAFETY: as above.
            let ca = unsafe { core::slice::from_raw_parts(cov_a, n * n) };
            // SAFETY: as above.
            let bv = unsafe { core::slice::from_raw_parts(b, n) };
            // SAFETY: as above.
            let cb = unsafe { core::slice::from_raw_parts(cov_b, n * n) };
            // SAFETY: `out` is valid for `n` writes.
            let o = unsafe { core::slice::from_raw_parts_mut(out, n) };
            // SAFETY: `cov_out` is valid for `n * n` writes.
            let co = unsafe { core::slice::from_raw_parts_mut(cov_out, n * n) };
            uncertainty::mul_u(
                &s,
                av,
                &Uncertainty::Covariance(ca),
                bv,
                &Uncertainty::Covariance(cb),
                o,
                co,
            )
        }
    )
}

/// The table product of the basis elements `i`, `j` (0 to 7) of the octonion table `table`
/// (0 doubling, 1 cycling): the sign (-1, 0 or 1) goes to `sign`, the index to `index`.
///
/// # Safety
/// `sign` and `index` are null or valid for one write; `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_octonion_table_product(
    table: i32,
    i: usize,
    j: usize,
    sign: *mut i8,
    index: *mut usize,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [(sign, sign.is_null()), (index, index.is_null())],
        {
            let t = match table {
                0 => OctonionTable::DOUBLING,
                1 => OctonionTable::CYCLING,
                _ => {
                    return Err(Error::InvalidInput {
                        name: "table",
                        reason: "must be 0 or 1",
                    });
                }
            };
            let (s, k) = t.product(i, j)?;
            // SAFETY: `sign` is not null and valid for one write.
            unsafe { put(sign, s) };
            // SAFETY: `index` is not null and valid for one write.
            unsafe { put(index, k) };
            Ok(())
        }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotate_and_table() {
        let q = [(0.5_f64).sqrt(), 0.0, 0.0, (0.5_f64).sqrt()];
        let mut o = [0.0; 3];
        // SAFETY: all pointers are valid.
        let c = unsafe {
            rm_algebras_rotate(
                q.as_ptr(),
                [1.0, 0.0, 0.0].as_ptr(),
                o.as_mut_ptr(),
                core::ptr::null_mut(),
            )
        };
        assert!(c == 0 && (o[1] - 1.0).abs() < 1e-12);
        let (mut s, mut k) = (0_i8, 0_usize);
        // SAFETY: all pointers are valid.
        let c = unsafe {
            rm_algebras_octonion_table_product(
                1,
                1,
                2,
                &raw mut s,
                &raw mut k,
                core::ptr::null_mut(),
            )
        };
        assert_eq!((c, s, k), (0, 1, 4));
    }
}

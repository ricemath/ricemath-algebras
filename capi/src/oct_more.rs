//! Integral quaternions and octonions, zero divisors to dimension 64 and octonion symmetries.
//!
//! Same form as `hyper_more.rs`: inputs first, outputs, then `detail`. An element goes in and out
//! through caller arrays (`int64_t` for integral elements, `double` for float ones). A matrix of
//! 8 by 8 is 64 values, row by row (`M[i][j]` at `i * 8 + j`). A function with a work slice has a
//! function that gives its length. Every flag is an `int32_t` 0 or 1.

use super::{Error, RmAlgebrasErrorDetail, Signature, finish, put, run};
use core::ffi::c_void;
use ricemath_algebras::exact::Ratio;
use ricemath_algebras::integral as ig;
use ricemath_algebras::octonion_symmetry as sym;
use ricemath_algebras::zero_divisors as zd;
use ricemath_algebras::zero_divisors::Side;

/// A callback that gets one element (4 or 8 `int64_t`) and the caller's `ctx`.
pub type RmAlgebrasElementCallback = Option<unsafe extern "C" fn(*const i64, *mut c_void)>;

/// Null test of an argument: a pointer is null, a callback is `None`, a number is never null.
trait Nul {
    fn nul(&self) -> bool;
}
impl<T> Nul for *const T {
    fn nul(&self) -> bool {
        self.is_null()
    }
}
impl<T> Nul for *mut T {
    fn nul(&self) -> bool {
        self.is_null()
    }
}
impl<T> Nul for Option<T> {
    fn nul(&self) -> bool {
        self.is_none()
    }
}
macro_rules! never_null {
    ($($t:ty),*) => {$(impl Nul for $t { fn nul(&self) -> bool { false } })*};
}
never_null!(usize, u64, i64, i32, f64);

macro_rules! cfn {
    ($(#[$m:meta])* $name:ident($($p:ident: $t:ty),*) $body:block) => {
        $(#[$m])*
        ///
        /// Returns 0 or the code of the error; `detail` may be null.
        ///
        /// # Safety
        /// Every pointer is null or valid for its count (inputs: reads, outputs: writes);
        /// `detail` is null or valid for one write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($p: $t,)* detail: *mut RmAlgebrasErrorDetail) -> i32 {
            let checks = [$(($p.nul(), stringify!($p))),*];
            let params: &[&[&str]] = &[$(&[stringify!($p)]),*];
            let result = run(&checks, params, || -> Result<(), Error> { $body });
            // SAFETY: `detail` is null or valid for a write, as the caller guarantees.
            unsafe { finish(result, detail) }
        }
    };
}

fn rd<T: Copy + Default, const N: usize>(p: *const T) -> [T; N] {
    let mut a = [T::default(); N];
    // SAFETY: `p` is not null and valid for `N` reads (the caller's promise).
    a.copy_from_slice(unsafe { core::slice::from_raw_parts(p, N) });
    a
}

fn wr<T: Copy, const N: usize>(p: *mut T, v: &[T; N]) {
    // SAFETY: `p` is not null and valid for `N` writes (the caller's promise).
    unsafe { core::slice::from_raw_parts_mut(p, N) }.copy_from_slice(v);
}

fn flat<T: Copy, const N: usize>(m: &[[T; N]]) -> Vec<T> {
    m.iter().flatten().copied().collect()
}

/// The caller's input slice.
fn sl<'a, T>(p: *const T, n: usize) -> &'a [T] {
    // SAFETY: `p` is not null and valid for `n` reads (the caller's promise).
    unsafe { core::slice::from_raw_parts(p, n) }
}

/// The caller's output slice.
fn slm<'a, T>(p: *mut T, n: usize) -> &'a mut [T] {
    // SAFETY: `p` is not null and valid for `n` writes (the caller's promise).
    unsafe { core::slice::from_raw_parts_mut(p, n) }
}

fn mat<T: Copy + Default>(p: *const T) -> [[T; 8]; 8] {
    let mut m = [[T::default(); 8]; 8];
    for (row, src) in m.iter_mut().zip(sl(p, 64).chunks_exact(8)) {
        row.copy_from_slice(src);
    }
    m
}

fn triple<T: Copy + Default>(p: *const T) -> [[T; 8]; 3] {
    let mut t = [[T::default(); 8]; 3];
    for (row, src) in t.iter_mut().zip(sl(p, 24).chunks_exact(8)) {
        row.copy_from_slice(src);
    }
    t
}

fn wmat<T: Copy>(p: *mut T, m: &[[T; 8]; 8]) {
    // SAFETY: `p` is not null and valid for 64 writes (the caller's promise).
    unsafe { core::slice::from_raw_parts_mut(p, 64) }.copy_from_slice(&flat(m));
}

fn side(code: i32) -> Result<Side, Error> {
    match code {
        0 => Ok(Side::Left),
        1 => Ok(Side::Right),
        _ => Err(Error::InvalidInput {
            name: "side",
            reason: "0 is left, 1 is right",
        }),
    }
}

fn sig_of<'a>(gammas: *const i8, len: usize) -> Result<Signature, Error> {
    // SAFETY: `gammas` is not null and valid for `len` reads (the caller's promise).
    let g: &'a [i8] = unsafe { core::slice::from_raw_parts(gammas, len) };
    Signature::new(g)
}

fn ratios(num: *const i64, den: *const i64, n: usize) -> Result<Vec<Ratio>, Error> {
    // SAFETY: both pointers are not null and valid for `n` reads (the caller's promise).
    let (a, b) = unsafe {
        (
            core::slice::from_raw_parts(num, n),
            core::slice::from_raw_parts(den, n),
        )
    };
    a.iter()
        .zip(b)
        .map(|(x, y)| Ratio::new(i128::from(*x), i128::from(*y)))
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Integral quaternions (Hurwitz, 4 `int64_t`, doubled coordinates) and octonions (8).

cfn!(
    /// Whether `x` (4 `int64_t`) is a Hurwitz quaternion; `out` gets 0 or 1.
    rm_algebras_is_hurwitz(x: *const i64, out: *mut i32) {
        // SAFETY: `out` is not null and valid for one write.
        unsafe { put(out, i32::from(ig::is_hurwitz(&rd::<i64, 4>(x)))) };
        Ok(())
    }
);
cfn!(
    /// Whether `x` (8 `int64_t`) is an integral octonion of `order`; `out` gets 0 or 1.
    rm_algebras_is_integral_octonion(order: usize, x: *const i64, out: *mut i32) {
        let r = ig::is_integral_octonion(order, &rd::<i64, 8>(x))?;
        // SAFETY: `out` is not null and valid for one write.
        unsafe { put(out, i32::from(r)) };
        Ok(())
    }
);
cfn!(
    /// The Hurwitz product `a b` (4 `int64_t` each; `out` 4).
    rm_algebras_hurwitz_mul(a: *const i64, b: *const i64, out: *mut i64) {
        wr(out, &ig::hurwitz_mul(&rd::<i64, 4>(a), &rd::<i64, 4>(b))?);
        Ok(())
    }
);
cfn!(
    /// The norm of the Hurwitz quaternion `a` (4 `int64_t`); `out` is one `int64_t`.
    rm_algebras_hurwitz_norm(a: *const i64, out: *mut i64) {
        // SAFETY: `out` is not null and valid for one write.
        unsafe { put(out, ig::hurwitz_norm(&rd::<i64, 4>(a))?) };
        Ok(())
    }
);
cfn!(
    /// The product `a b` of integral octonions of `order` (8 `int64_t` each; `out` 8).
    rm_algebras_integral_octonion_mul(order: usize, a: *const i64, b: *const i64, out: *mut i64) {
        wr(out, &ig::integral_octonion_mul(order, &rd::<i64, 8>(a), &rd::<i64, 8>(b))?);
        Ok(())
    }
);
cfn!(
    /// The norm of the integral octonion `a` of `order`; `out` is one `int64_t`.
    rm_algebras_octonion_norm(order: usize, a: *const i64, out: *mut i64) {
        // SAFETY: `out` is not null and valid for one write.
        unsafe { put(out, ig::octonion_norm(order, &rd::<i64, 8>(a))?) };
        Ok(())
    }
);
cfn!(
    /// The number of Hurwitz quaternions of norm `n`.
    rm_algebras_hurwitz_count(n: u64, out: *mut u64) {
        // SAFETY: `out` is not null and valid for one write.
        unsafe { put(out, ig::hurwitz_count(n)?) };
        Ok(())
    }
);
cfn!(
    /// The number of integral octonions of norm `n` (the maximal order).
    rm_algebras_octonion_count(n: u64, out: *mut u64) {
        // SAFETY: `out` is not null and valid for one write.
        unsafe { put(out, ig::octonion_count(n)?) };
        Ok(())
    }
);
cfn!(
    /// Calls `callback(element, ctx)` for each Hurwitz quaternion of norm `n` (4 `int64_t`).
    rm_algebras_hurwitz_for_each(n: u64, callback: RmAlgebrasElementCallback, ctx: *mut c_void) {
        let Some(cb) = callback else { return Ok(()) };
        // SAFETY: the caller's callback accepts an element pointer and its own `ctx`.
        ig::hurwitz_for_each(n, &mut |x| unsafe { cb(x.as_ptr(), ctx) })
    }
);
cfn!(
    /// Calls `callback(element, ctx)` for each integral octonion of `order` and norm `n` (8 `int64_t`).
    rm_algebras_octonion_for_each(order: usize, n: u64, callback: RmAlgebrasElementCallback, ctx: *mut c_void) {
        let Some(cb) = callback else { return Ok(()) };
        // SAFETY: the caller's callback accepts an element pointer and its own `ctx`.
        ig::octonion_for_each(order, n, &mut |x| unsafe { cb(x.as_ptr(), ctx) })
    }
);
cfn!(
    /// The unit number `index` of the Hurwitz quaternions (4 `int64_t`).
    rm_algebras_hurwitz_unit(index: usize, out: *mut i64) {
        wr(out, &ig::hurwitz_unit(index)?);
        Ok(())
    }
);
cfn!(
    /// The unit number `index` of the integral octonions of `order` (8 `int64_t`).
    rm_algebras_octonion_unit(order: usize, index: usize, out: *mut i64) {
        wr(out, &ig::octonion_unit(order, index)?);
        Ok(())
    }
);
cfn!(
    /// The nearest Hurwitz quaternion to `p` (4 doubles, as coordinates).
    rm_algebras_hurwitz_nearest(p: *const f64, out: *mut i64) {
        wr(out, &ig::hurwitz_nearest(&rd::<f64, 4>(p))?);
        Ok(())
    }
);
cfn!(
    /// The nearest Hurwitz quaternion to the point `num / den` (4 `int64_t` each; exact).
    rm_algebras_hurwitz_nearest_exact(num: *const i64, den: *const i64, out: *mut i64) {
        let r: [Ratio; 4] = ratios(num, den, 4)?.try_into().map_err(|_| Error::NoValue { reason: "length" })?;
        wr(out, &ig::hurwitz_nearest_exact(&r)?);
        Ok(())
    }
);
cfn!(
    /// The nearest integral octonion of `order` to `p` (8 doubles).
    rm_algebras_octonion_nearest(order: usize, p: *const f64, out: *mut i64) {
        wr(out, &ig::octonion_nearest(order, &rd::<f64, 8>(p))?);
        Ok(())
    }
);
cfn!(
    /// The nearest integral octonion of `order` to the point `num / den` (8 `int64_t` each; exact).
    rm_algebras_octonion_nearest_exact(order: usize, num: *const i64, den: *const i64, out: *mut i64) {
        let r: [Ratio; 8] = ratios(num, den, 8)?.try_into().map_err(|_| Error::NoValue { reason: "length" })?;
        wr(out, &ig::octonion_nearest_exact(order, &r)?);
        Ok(())
    }
);

macro_rules! div_rem4 {
    ($name:ident, $f:path, $doc:literal) => {
        cfn!(
            #[doc = $doc]
            $name(a: *const i64, b: *const i64, quotient: *mut i64, remainder: *mut i64) {
                let (q, r) = $f(&rd::<i64, 4>(a), &rd::<i64, 4>(b))?;
                wr(quotient, &q);
                wr(remainder, &r);
                Ok(())
            }
        );
    };
}
macro_rules! div_rem8 {
    ($name:ident, $f:path, $doc:literal) => {
        cfn!(
            #[doc = $doc]
            $name(order: usize, a: *const i64, b: *const i64, quotient: *mut i64, remainder: *mut i64) {
                let (q, r) = $f(order, &rd::<i64, 8>(a), &rd::<i64, 8>(b))?;
                wr(quotient, &q);
                wr(remainder, &r);
                Ok(())
            }
        );
    };
}
div_rem4!(
    rm_algebras_hurwitz_div_rem_right,
    ig::hurwitz_div_rem_right,
    "Division with remainder `a = q b + r` of Hurwitz quaternions (4 `int64_t` each)."
);
div_rem4!(
    rm_algebras_hurwitz_div_rem_left,
    ig::hurwitz_div_rem_left,
    "Division with remainder `a = b q + r` of Hurwitz quaternions (4 `int64_t` each)."
);
div_rem8!(
    rm_algebras_octonion_div_rem_right,
    ig::octonion_div_rem_right,
    "Division with remainder `a = q b + r` of integral octonions of `order` (8 `int64_t` each)."
);
div_rem8!(
    rm_algebras_octonion_div_rem_left,
    ig::octonion_div_rem_left,
    "Division with remainder `a = b q + r` of integral octonions of `order` (8 `int64_t` each)."
);

// ---------------------------------------------------------------------------------------------
// Zero divisors of any dimension to 64. `side` is 0 (left) or 1 (right).

cfn!(
    /// The work length (in elements) for `levels` doublings: `4^levels`.
    rm_algebras_zero_divisor_work_len(levels: usize, out: *mut usize) {
        // SAFETY: `out` is not null and valid for one write.
        unsafe { put(out, zd::zero_divisor_work_len(levels)) };
        Ok(())
    }
);
cfn!(
    /// Exact test: is `v` (`int64_t`) a zero divisor of `side`? `out` gets 0 or 1.
    rm_algebras_is_zero_divisor_in(sig: *const i8, sig_len: usize, side_code: i32, v: *const i64, v_len: usize, work: *mut i64, work_len: usize, out: *mut i32) {
        let sig = sig_of(sig, sig_len)?;
        // SAFETY: `v` and `work` are not null and valid for their lengths.
        let (v, w) = unsafe { (core::slice::from_raw_parts(v, v_len), core::slice::from_raw_parts_mut(work, work_len)) };
        let r = zd::is_zero_divisor_in(&sig, side(side_code)?, v, w)?;
        // SAFETY: `out` is not null and valid for one write.
        unsafe { put(out, i32::from(r)) };
        Ok(())
    }
);
cfn!(
    /// Float test: `out` gets 1 (yes), 0 (no) or 2 (unknown).
    rm_algebras_is_zero_divisor_float_in(sig: *const i8, sig_len: usize, side_code: i32, v: *const f64, v_len: usize, work: *mut f64, work_len: usize, out: *mut i32) {
        let sig = sig_of(sig, sig_len)?;
        // SAFETY: `v` and `work` are not null and valid for their lengths.
        let (v, w) = unsafe { (core::slice::from_raw_parts(v, v_len), core::slice::from_raw_parts_mut(work, work_len)) };
        let r = zd::is_zero_divisor_float_in(&sig, side(side_code)?, v, w)?;
        let code = match r {
            zd::ZeroDivisorTest::Yes => 1,
            zd::ZeroDivisorTest::No => 0,
            zd::ZeroDivisorTest::Unknown => 2,
        };
        // SAFETY: `out` is not null and valid for one write.
        unsafe { put(out, code) };
        Ok(())
    }
);
cfn!(
    /// Exact annihilator basis of `v` (`int64_t`); `out_count` gets the number written (flat, `dim` each).
    rm_algebras_annihilator_in(sig: *const i8, sig_len: usize, side_code: i32, v: *const i64, v_len: usize, work: *mut i64, work_len: usize, out: *mut i64, out_len: usize, out_count: *mut usize) {
        let sig = sig_of(sig, sig_len)?;
        // SAFETY: the slices are not null and valid for their lengths.
        let (v, w, o) = unsafe { (core::slice::from_raw_parts(v, v_len), core::slice::from_raw_parts_mut(work, work_len), core::slice::from_raw_parts_mut(out, out_len)) };
        let n = zd::annihilator_in(&sig, side(side_code)?, v, w, o)?;
        // SAFETY: `out_count` is not null and valid for one write.
        unsafe { put(out_count, n) };
        Ok(())
    }
);
cfn!(
    /// Float annihilator basis of `v` (doubles); `out_count` gets the number written (flat, `dim` each).
    rm_algebras_annihilator_float_in(sig: *const i8, sig_len: usize, side_code: i32, v: *const f64, v_len: usize, work: *mut f64, work_len: usize, out: *mut f64, out_len: usize, out_count: *mut usize) {
        let sig = sig_of(sig, sig_len)?;
        // SAFETY: the slices are not null and valid for their lengths.
        let (v, w, o) = unsafe { (core::slice::from_raw_parts(v, v_len), core::slice::from_raw_parts_mut(work, work_len), core::slice::from_raw_parts_mut(out, out_len)) };
        let n = zd::annihilator_float_in(&sig, side(side_code)?, v, w, o)?;
        // SAFETY: `out_count` is not null and valid for one write.
        unsafe { put(out_count, n) };
        Ok(())
    }
);
cfn!(
    /// The number of two-term zero-divisor elements and planes for `levels` (1 to 6).
    rm_algebras_two_term_zero_divisor_count(levels: usize, out_elements: *mut usize, out_planes: *mut usize) {
        let (e, p) = zd::two_term_zero_divisor_count(levels)?;
        // SAFETY: both outputs are not null and valid for one write.
        unsafe {
            put(out_elements, e);
            put(out_planes, p);
        }
        Ok(())
    }
);
cfn!(
    /// The planes `[i, j]` of the two-term zero divisors (`2 * out_len` `uint8_t`); `out_count` gets the total.
    rm_algebras_two_term_zero_divisor_planes(levels: usize, out: *mut u8, out_len: usize, out_count: *mut usize) {
        // SAFETY: `out` is not null and valid for `2 * out_len` writes.
        let o = unsafe { core::slice::from_raw_parts_mut(out.cast::<[u8; 2]>(), out_len) };
        let n = zd::two_term_zero_divisor_planes(levels, o)?;
        // SAFETY: `out_count` is not null and valid for one write.
        unsafe { put(out_count, n) };
        Ok(())
    }
);
cfn!(
    /// The 4 annihilator angles (radians) of the zero divisors `v` and `u` of dimension 16.
    rm_algebras_annihilator_angles(v: *const f64, v_len: usize, u: *const f64, u_len: usize, out: *mut f64, out_len: usize) {
        // SAFETY: the slices are not null and valid for their lengths.
        let (v, u, o) = unsafe { (core::slice::from_raw_parts(v, v_len), core::slice::from_raw_parts(u, u_len), core::slice::from_raw_parts_mut(out, out_len)) };
        zd::annihilator_angles(v, u, o)
    }
);
cfn!(
    /// The zero divisor of dimension 16 (`out`) of the orthonormal imaginary octonions `a`, `b` (7 doubles each).
    rm_algebras_zero_divisor_from_octonions(a: *const f64, a_len: usize, b: *const f64, b_len: usize, out: *mut f64, out_len: usize) {
        // SAFETY: the slices are not null and valid for their lengths.
        let (a, b, o) = unsafe { (core::slice::from_raw_parts(a, a_len), core::slice::from_raw_parts(b, b_len), core::slice::from_raw_parts_mut(out, out_len)) };
        zd::zero_divisor_from_octonions(a, b, o)
    }
);

// ---------------------------------------------------------------------------------------------
// Octonion symmetries: 8 by 8 matrices (64 values, row by row). `_i64` is exact, else `double`.

macro_rules! sym_fns {
    ($t:ty, $sfx:literal,
     $dm:ident, $isd:ident, $isa:ident, $db:ident, $aft:ident, $tm:ident, $tih:ident) => {
        cfn!(
            #[doc = concat!("The derivation matrix `D(a, b)` (", $sfx, "; `a`, `b` 8 values; `out` 64).")]
            $dm(a: *const $t, b: *const $t, out: *mut $t) {
                wmat(out, &sym::derivation_matrix(&rd::<$t, 8>(a), &rd::<$t, 8>(b))?);
                Ok(())
            }
        );
        cfn!(
            #[doc = concat!("Whether the matrix `m` (64 values, ", $sfx, ") is a derivation; `out` gets 0 or 1.")]
            $isd(m: *const $t, out: *mut i32) {
                let r = sym::is_derivation(&mat(m))?;
                // SAFETY: `out` is not null and valid for one write.
                unsafe { put(out, i32::from(r)) };
                Ok(())
            }
        );
        cfn!(
            #[doc = concat!("Whether the matrix `m` (64 values, ", $sfx, ") is an automorphism; `out` gets 0 or 1.")]
            $isa(m: *const $t, out: *mut i32) {
                let r = sym::is_automorphism(&mat(m))?;
                // SAFETY: `out` is not null and valid for one write.
                unsafe { put(out, i32::from(r)) };
                Ok(())
            }
        );
        cfn!(
            #[doc = concat!("The 14 basis derivations (", $sfx, "; `out` 896 values, matrix after matrix).")]
            $db(out: *mut $t) {
                let b = sym::derivation_basis::<$t>()?;
                let v: Vec<$t> = b.iter().flat_map(|m| flat(m)).collect();
                // SAFETY: `out` is not null and valid for 896 writes.
                unsafe { core::slice::from_raw_parts_mut(out, 896) }.copy_from_slice(&v);
                Ok(())
            }
        );
        cfn!(
            #[doc = concat!("The automorphism of a basic triple `u` (3 octonions, 24 values, ", $sfx, "); `out` 64.")]
            $aft(u: *const $t, out: *mut $t) {
                let v: [$t; 24] = rd(u);
                let mut t = [[<$t>::default(); 8]; 3];
                for (k, row) in t.iter_mut().enumerate() {
                    row.copy_from_slice(&v[k * 8..k * 8 + 8]);
                }
                wmat(out, &sym::automorphism_from_triple(&t)?);
                Ok(())
            }
        );
        cfn!(
            #[doc = concat!("The triality matrices of the unit `u` (8 values, ", $sfx, "); `out` 192 (three matrices).")]
            $tm(u: *const $t, out: *mut $t) {
                let m = sym::triality_matrices(&rd::<$t, 8>(u))?;
                let v: Vec<$t> = m.iter().flat_map(|x| flat(x)).collect();
                // SAFETY: `out` is not null and valid for 192 writes.
                unsafe { core::slice::from_raw_parts_mut(out, 192) }.copy_from_slice(&v);
                Ok(())
            }
        );
        cfn!(
            #[doc = concat!("Whether `u (x y) u = (u x)(y u)` (", $sfx, ", 8 values each); `out` gets 0 or 1.")]
            $tih(u: *const $t, x: *const $t, y: *const $t, out: *mut i32) {
                let r = sym::triality_identity_holds(&rd::<$t, 8>(u), &rd::<$t, 8>(x), &rd::<$t, 8>(y))?;
                // SAFETY: `out` is not null and valid for one write.
                unsafe { put(out, i32::from(r)) };
                Ok(())
            }
        );
    };
}
sym_fns!(
    f64,
    "double",
    rm_algebras_derivation_matrix,
    rm_algebras_is_derivation,
    rm_algebras_is_automorphism,
    rm_algebras_derivation_basis,
    rm_algebras_automorphism_from_triple,
    rm_algebras_triality_matrices,
    rm_algebras_triality_identity_holds
);
sym_fns!(
    i64,
    "int64_t",
    rm_algebras_derivation_matrix_i64,
    rm_algebras_is_derivation_i64,
    rm_algebras_is_automorphism_i64,
    rm_algebras_derivation_basis_i64,
    rm_algebras_automorphism_from_triple_i64,
    rm_algebras_triality_matrices_i64,
    rm_algebras_triality_identity_holds_i64
);

cfn!(
    /// The size of the defect of the derivation `m` (64 doubles); `out` is one double.
    rm_algebras_derivation_defect(m: *const f64, out: *mut f64) {
        // SAFETY: `out` is not null and valid for one write.
        unsafe { put(out, sym::derivation_defect(&mat(m))?) };
        Ok(())
    }
);
cfn!(
    /// The size of the defect of the automorphism `m` (64 doubles); `out` is one double.
    rm_algebras_automorphism_defect(m: *const f64, out: *mut f64) {
        // SAFETY: `out` is not null and valid for one write.
        unsafe { put(out, sym::automorphism_defect(&mat(m))?) };
        Ok(())
    }
);
cfn!(
    /// The automorphism of a triple `u` (24 doubles) that is basic within `tol`; `out` 64.
    rm_algebras_automorphism_from_triple_float(u: *const f64, tol: f64, out: *mut f64) {
        let v: [f64; 24] = rd(u);
        let mut t = [[0.0_f64; 8]; 3];
        for (k, row) in t.iter_mut().enumerate() {
            row.copy_from_slice(&v[k * 8..k * 8 + 8]);
        }
        wmat(out, &sym::automorphism_from_triple_float(&t, tol)?);
        Ok(())
    }
);
cfn!(
    /// The exponential of the derivation `d` (64 doubles): the automorphism `out_m` (64) and its defect `out_defect`.
    rm_algebras_exp_derivation(d: *const f64, out_m: *mut f64, out_defect: *mut f64) {
        let (m, e) = sym::exp_derivation(&mat(d))?;
        wmat(out_m, &m);
        // SAFETY: `out_defect` is not null and valid for one write.
        unsafe { put(out_defect, e) };
        Ok(())
    }
);

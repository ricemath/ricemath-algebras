//! Large-dimension Cayley-Dickson products, conjugate, norm and multiplication counts
//! (`ricemath_algebras::large`, dimension 2 to 4096).
//!
//! Same form as `oct_more.rs`: inputs first, outputs, caller work buffer where needed, then
//! `detail`. Both `double` (`f64`) and `float` (`f32`) forms are exported.

use super::{Error, RmAlgebrasErrorDetail, finish, put, run};
use ricemath_algebras::large;

/// Null test of an argument: a pointer is null, a scalar length is never null.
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
impl Nul for usize {
    fn nul(&self) -> bool {
        false
    }
}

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

/// The caller's input slice.
fn sl<'a, T>(p: *const T, n: usize) -> &'a [T] {
    // SAFETY: `p` is not null and valid for `n` reads (the caller's promise).
    unsafe { core::slice::from_raw_parts(p, n) }
}

/// The caller's mutable slice.
fn slm<'a, T>(p: *mut T, n: usize) -> &'a mut [T] {
    // SAFETY: `p` is not null and valid for `n` writes (the caller's promise).
    unsafe { core::slice::from_raw_parts_mut(p, n) }
}

cfn! {
    /// Required work-buffer length (in elements) for `mul_large` / `mul_large_fast` at dimension `n`
    /// (0 when `n` is not a power of 2 in 2..=4096).
    rm_algebras_large_work_len(n: usize, out: *mut usize) {
        // SAFETY: `out` is not null and valid for one write.
        unsafe { put(out, large::large_work_len(n)) };
        Ok(())
    }
}

cfn! {
    /// Large-dimension product `a * b` (`double`), choosing direct for N <= 4 and fast for N >= 8.
    rm_algebras_mul_large(
        gammas: *const i8,
        gammas_len: usize,
        a: *const f64,
        a_len: usize,
        b: *const f64,
        b_len: usize,
        out: *mut f64,
        out_len: usize,
        work: *mut f64,
        work_len: usize
    ) {
        large::mul_large(
            sl(gammas, gammas_len),
            sl(a, a_len),
            sl(b, b_len),
            slm(out, out_len),
            slm(work, work_len),
        )
    }
}

cfn! {
    /// Large-dimension product `a * b` (`float`), choosing direct for N <= 4 and fast for N >= 8.
    rm_algebras_mul_large_f32(
        gammas: *const i8,
        gammas_len: usize,
        a: *const f32,
        a_len: usize,
        b: *const f32,
        b_len: usize,
        out: *mut f32,
        out_len: usize,
        work: *mut f32,
        work_len: usize
    ) {
        large::mul_large(
            sl(gammas, gammas_len),
            sl(a, a_len),
            sl(b, b_len),
            slm(out, out_len),
            slm(work, work_len),
        )
    }
}

cfn! {
    /// Large-dimension fast O(N log N) product `a * b` (`double`).
    rm_algebras_mul_large_fast(
        gammas: *const i8,
        gammas_len: usize,
        a: *const f64,
        a_len: usize,
        b: *const f64,
        b_len: usize,
        out: *mut f64,
        out_len: usize,
        work: *mut f64,
        work_len: usize
    ) {
        large::mul_large_fast(
            sl(gammas, gammas_len),
            sl(a, a_len),
            sl(b, b_len),
            slm(out, out_len),
            slm(work, work_len),
        )
    }
}

cfn! {
    /// Large-dimension fast O(N log N) product `a * b` (`float`).
    rm_algebras_mul_large_fast_f32(
        gammas: *const i8,
        gammas_len: usize,
        a: *const f32,
        a_len: usize,
        b: *const f32,
        b_len: usize,
        out: *mut f32,
        out_len: usize,
        work: *mut f32,
        work_len: usize
    ) {
        large::mul_large_fast(
            sl(gammas, gammas_len),
            sl(a, a_len),
            sl(b, b_len),
            slm(out, out_len),
            slm(work, work_len),
        )
    }
}

cfn! {
    /// Large-dimension direct O(N^2) product `a * b` (`double`).
    rm_algebras_mul_large_direct(
        gammas: *const i8,
        gammas_len: usize,
        a: *const f64,
        a_len: usize,
        b: *const f64,
        b_len: usize,
        out: *mut f64,
        out_len: usize
    ) {
        large::mul_large_direct(
            sl(gammas, gammas_len),
            sl(a, a_len),
            sl(b, b_len),
            slm(out, out_len),
        )
    }
}

cfn! {
    /// Large-dimension direct O(N^2) product `a * b` (`float`).
    rm_algebras_mul_large_direct_f32(
        gammas: *const i8,
        gammas_len: usize,
        a: *const f32,
        a_len: usize,
        b: *const f32,
        b_len: usize,
        out: *mut f32,
        out_len: usize
    ) {
        large::mul_large_direct(
            sl(gammas, gammas_len),
            sl(a, a_len),
            sl(b, b_len),
            slm(out, out_len),
        )
    }
}

cfn! {
    /// Large-dimension conjugate `a*` (`double`).
    rm_algebras_conj_large(
        gammas: *const i8,
        gammas_len: usize,
        a: *const f64,
        a_len: usize,
        out: *mut f64,
        out_len: usize
    ) {
        large::conj_large(sl(gammas, gammas_len), sl(a, a_len), slm(out, out_len))
    }
}

cfn! {
    /// Large-dimension conjugate `a*` (`float`).
    rm_algebras_conj_large_f32(
        gammas: *const i8,
        gammas_len: usize,
        a: *const f32,
        a_len: usize,
        out: *mut f32,
        out_len: usize
    ) {
        large::conj_large(sl(gammas, gammas_len), sl(a, a_len), slm(out, out_len))
    }
}

cfn! {
    /// Large-dimension norm `N(a)` (`double`).
    rm_algebras_norm_large(
        gammas: *const i8,
        gammas_len: usize,
        a: *const f64,
        a_len: usize,
        out: *mut f64
    ) {
        let v = large::norm_large(sl(gammas, gammas_len), sl(a, a_len))?;
        // SAFETY: `out` is not null and valid for one write.
        unsafe { put(out, v) };
        Ok(())
    }
}

cfn! {
    /// Large-dimension norm `N(a)` (`float`).
    rm_algebras_norm_large_f32(
        gammas: *const i8,
        gammas_len: usize,
        a: *const f32,
        a_len: usize,
        out: *mut f32
    ) {
        let v = large::norm_large(sl(gammas, gammas_len), sl(a, a_len))?;
        // SAFETY: `out` is not null and valid for one write.
        unsafe { put(out, v) };
        Ok(())
    }
}

cfn! {
    /// Scalar multiplication count of `mul_large_fast` for `gammas`.
    rm_algebras_large_fast_multiplication_count(
        gammas: *const i8,
        gammas_len: usize,
        out: *mut u64
    ) {
        let v = large::large_fast_multiplication_count(sl(gammas, gammas_len))?;
        // SAFETY: `out` is not null and valid for one write.
        unsafe { put(out, v) };
        Ok(())
    }
}

cfn! {
    /// Scalar multiplication count of `mul_large` for `gammas`.
    rm_algebras_large_multiplication_count(
        gammas: *const i8,
        gammas_len: usize,
        out: *mut u64
    ) {
        let v = large::large_multiplication_count(sl(gammas, gammas_len))?;
        // SAFETY: `out` is not null and valid for one write.
        unsafe { put(out, v) };
        Ok(())
    }
}

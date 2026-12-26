//! Exact fractions, big fractions, interval bounds and fast products of the C library.
//!
//! The functions follow the form of the rest of the library: inputs first, outputs, then `detail`.
//! A fraction is `RmAlgebrasRatio` (two 128-bit parts); an interval is `RmAlgebrasInterval` (two
//! doubles); a big fraction is decimal text `p/q` in a caller buffer, with the needed size returned.

use super::{Error, RmAlgebrasErrorDetail, Signature, finish, put, run};
use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::{CStr, c_char};
use ricemath_algebras::interval::{self, Interval};
use ricemath_algebras::{BigRatio, Fraction, exact_scalar, fast};

/// An exact fraction `num / den`; `den` is positive and the parts have no common factor on output.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmAlgebrasRatio {
    /// The numerator.
    pub num: i128,
    /// The denominator (not 0).
    pub den: i128,
}

/// A closed interval `[lo, hi]` of finite doubles.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmAlgebrasInterval {
    /// The lower end.
    pub lo: f64,
    /// The upper end (not below `lo`).
    pub hi: f64,
}

fn ratio_in(r: &RmAlgebrasRatio) -> Result<Fraction, Error> {
    ricemath_algebras::exact::fraction(r.num, r.den)
}

pub(super) fn ratio_out(r: Fraction) -> RmAlgebrasRatio {
    RmAlgebrasRatio {
        num: r.numer(),
        den: r.denom(),
    }
}

pub(super) fn ratios_in(p: *const RmAlgebrasRatio, n: usize) -> Result<Vec<Fraction>, Error> {
    // SAFETY: `p` is not null and valid for `n` reads (the caller's promise).
    let s = unsafe { core::slice::from_raw_parts(p, n) };
    s.iter().map(ratio_in).collect()
}

fn ivs_in(p: *const RmAlgebrasInterval, n: usize) -> Result<Vec<Interval<f64>>, Error> {
    // SAFETY: `p` is not null and valid for `n` reads (the caller's promise).
    let s = unsafe { core::slice::from_raw_parts(p, n) };
    s.iter().map(|v| Interval::new(v.lo, v.hi)).collect()
}

pub(super) fn sig_in(sig: *const i8, n: usize) -> Result<Signature, Error> {
    // SAFETY: `sig` is not null and valid for `n` reads (the caller's promise).
    Signature::new(unsafe { core::slice::from_raw_parts(sig, n) })
}

pub(super) fn out_ratios(out: *mut RmAlgebrasRatio, n: usize, v: &[Fraction]) {
    // SAFETY: `out` is not null and valid for `n` writes (the caller's promise).
    let o = unsafe { core::slice::from_raw_parts_mut(out, n) };
    for (slot, x) in o.iter_mut().zip(v) {
        *slot = ratio_out(*x);
    }
}

fn out_ivs(out: *mut RmAlgebrasInterval, n: usize, v: &[Interval<f64>]) {
    // SAFETY: `out` is not null and valid for `n` writes (the caller's promise).
    let o = unsafe { core::slice::from_raw_parts_mut(out, n) };
    for (slot, x) in o.iter_mut().zip(v) {
        *slot = RmAlgebrasInterval {
            lo: x.lo(),
            hi: x.hi(),
        };
    }
}

/// Run a body with the null checks; `detail` is written once.
macro_rules! entry {
    ($detail:ident, [$(($n:ident, $null:expr)),*], $body:block) => {{
        let checks = [$(($null, stringify!($n))),*];
        let params: &[&[&str]] = &[$(&[stringify!($n)]),*];
        let result = run(&checks, params, || -> Result<(), Error> { $body });
        // SAFETY: `detail` is null or valid for a write, as the caller guarantees.
        unsafe { finish(result, $detail) }
    }};
}

/// Normalizes `x` to lowest terms with a positive denominator; `x.den` must not be 0 and the parts
/// must fit.
///
/// # Safety
/// Every pointer is null or valid for one read (`x`) or one write (`out`); `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_ratio_new(
    x: *const RmAlgebrasRatio,
    out: *mut RmAlgebrasRatio,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(detail, [(x, x.is_null()), (out, out.is_null())], {
        // SAFETY: `x` is not null and valid for one read.
        let r = ratio_in(unsafe { &*x })?;
        // SAFETY: `out` is not null and valid for one write.
        unsafe { put(out, ratio_out(r)) };
        Ok(())
    })
}

/// The exact inverse `1 / x`; `NoValue` for zero.
///
/// # Safety
/// As [`rm_algebras_ratio_new`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_ratio_inverse(
    x: *const RmAlgebrasRatio,
    out: *mut RmAlgebrasRatio,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(detail, [(x, x.is_null()), (out, out.is_null())], {
        // SAFETY: `x` is not null and valid for one read.
        let r = ricemath_algebras::exact::fraction_inverse(ratio_in(unsafe { &*x })?)?;
        // SAFETY: `out` is not null and valid for one write.
        unsafe { put(out, ratio_out(r)) };
        Ok(())
    })
}

/// The exact product of `a` and `b` in the algebra of `sig`; `out` holds `2^levels` fractions.
///
/// # Safety
/// Every pointer is null or valid for its length (inputs) or its length of writes (`out`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_exact_mul(
    sig: *const i8,
    sig_len: usize,
    a: *const RmAlgebrasRatio,
    a_len: usize,
    b: *const RmAlgebrasRatio,
    b_len: usize,
    out: *mut RmAlgebrasRatio,
    out_len: usize,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [
            (sig, sig.is_null()),
            (a, a.is_null()),
            (b, b.is_null()),
            (out, out.is_null())
        ],
        {
            let s = sig_in(sig, sig_len)?;
            let (av, bv) = (ratios_in(a, a_len)?, ratios_in(b, b_len)?);
            let mut o = alloc::vec![Fraction::default(); out_len];
            exact_scalar::mul_exact(&s, &av, &bv, &mut o)?;
            out_ratios(out, out_len, &o);
            Ok(())
        }
    )
}

/// The exact conjugate of `a`; `out` holds `2^levels` fractions.
///
/// # Safety
/// As [`rm_algebras_exact_mul`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_exact_conj(
    sig: *const i8,
    sig_len: usize,
    a: *const RmAlgebrasRatio,
    a_len: usize,
    out: *mut RmAlgebrasRatio,
    out_len: usize,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [(sig, sig.is_null()), (a, a.is_null()), (out, out.is_null())],
        {
            let s = sig_in(sig, sig_len)?;
            let av = ratios_in(a, a_len)?;
            let mut o = alloc::vec![Fraction::default(); out_len];
            exact_scalar::conj_exact(&s, &av, &mut o)?;
            out_ratios(out, out_len, &o);
            Ok(())
        }
    )
}

/// The exact norm `a conj(a)` (first component) of `a`.
///
/// # Safety
/// As [`rm_algebras_exact_mul`]; `out` is valid for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_exact_norm(
    sig: *const i8,
    sig_len: usize,
    a: *const RmAlgebrasRatio,
    a_len: usize,
    out: *mut RmAlgebrasRatio,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [(sig, sig.is_null()), (a, a.is_null()), (out, out.is_null())],
        {
            let s = sig_in(sig, sig_len)?;
            let n = exact_scalar::norm_exact(&s, &ratios_in(a, a_len)?)?;
            // SAFETY: `out` is not null and valid for one write.
            unsafe { put(out, ratio_out(n)) };
            Ok(())
        }
    )
}

fn parse_big(text: *const c_char, name: &'static str) -> Result<BigRatio, Error> {
    // SAFETY: `text` is not null and ends with a 0 byte (the caller's promise).
    let s = unsafe { CStr::from_ptr(text) }
        .to_str()
        .map_err(|_| Error::InvalidInput {
            name,
            reason: "must be UTF-8 decimal text p/q",
        })?;
    let (p, q) = s.split_once('/').unwrap_or((s, "1"));
    BigRatio::from_decimal(p, q).map_err(|e| match e {
        Error::InvalidInput { reason, .. } => Error::InvalidInput { name, reason },
        other => other,
    })
}

/// Writes `p/q` and a 0 byte into the caller buffer when it fits; `needed` (with the 0 byte) is
/// always written. When `cap < needed` the buffer keeps its bytes, except that `out[0]` is set
/// to 0 when `cap > 0`.
fn put_text(r: &BigRatio, out: *mut c_char, cap: usize, needed: *mut usize) {
    let mut t = String::new();
    t.push_str(&r.numerator_decimal());
    t.push('/');
    t.push_str(&r.denominator_decimal());
    let n = t.len() + 1;
    if cap > 0 {
        // SAFETY: `out` is not null and valid for `cap` writes (the caller's promise).
        let o = unsafe { core::slice::from_raw_parts_mut(out, cap) };
        if cap >= n {
            for (slot, b) in o.iter_mut().zip(t.bytes().chain(core::iter::once(0))) {
                *slot = c_char::from_ne_bytes([b]);
            }
        } else if let Some(first) = o.first_mut() {
            *first = 0;
        }
    }
    // SAFETY: `needed` is not null and valid for one write.
    unsafe { put(needed, n) };
}

/// The big fraction of the decimal text `x` (`p/q` or `p`) in lowest terms, as text `p/q`.
///
/// # Safety
/// `x` ends with a 0 byte; `out` is valid for `out_cap` writes; `needed` for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_big_ratio_normalize(
    x: *const c_char,
    out: *mut c_char,
    out_cap: usize,
    needed: *mut usize,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [
            (x, x.is_null()),
            (out, out.is_null() && out_cap > 0),
            (needed, needed.is_null())
        ],
        {
            let r = parse_big(x, "x")?;
            put_text(&r, out, out_cap, needed);
            Ok(())
        }
    )
}

/// The exact quotient `x / y` of two big fractions in decimal text, as text `p/q`.
///
/// # Safety
/// As [`rm_algebras_big_ratio_normalize`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_big_ratio_quotient(
    x: *const c_char,
    y: *const c_char,
    out: *mut c_char,
    out_cap: usize,
    needed: *mut usize,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [
            (x, x.is_null()),
            (y, y.is_null()),
            (out, out.is_null() && out_cap > 0),
            (needed, needed.is_null())
        ],
        {
            let q = parse_big(x, "x")?.quotient(&parse_big(y, "y")?)?;
            put_text(&q, out, out_cap, needed);
            Ok(())
        }
    )
}

/// The interval product (bound over every element of the inputs) of `a` and `b`.
///
/// # Safety
/// Every pointer is null or valid for its length (inputs) or its length of writes (`out`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_interval_mul(
    sig: *const i8,
    sig_len: usize,
    a: *const RmAlgebrasInterval,
    a_len: usize,
    b: *const RmAlgebrasInterval,
    b_len: usize,
    out: *mut RmAlgebrasInterval,
    out_len: usize,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [
            (sig, sig.is_null()),
            (a, a.is_null()),
            (b, b.is_null()),
            (out, out.is_null())
        ],
        {
            let s = sig_in(sig, sig_len)?;
            let (av, bv) = (ivs_in(a, a_len)?, ivs_in(b, b_len)?);
            let mut o = alloc::vec![Interval::point(0.0); out_len];
            interval::mul_interval(&s, &av, &bv, &mut o)?;
            out_ivs(out, out_len, &o);
            Ok(())
        }
    )
}

/// The interval inverse of `a`; `NoValue` when the norm interval holds 0.
///
/// # Safety
/// As [`rm_algebras_exact_conj`] with intervals.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_interval_inverse(
    sig: *const i8,
    sig_len: usize,
    a: *const RmAlgebrasInterval,
    a_len: usize,
    out: *mut RmAlgebrasInterval,
    out_len: usize,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [(sig, sig.is_null()), (a, a.is_null()), (out, out.is_null())],
        {
            let s = sig_in(sig, sig_len)?;
            let av = ivs_in(a, a_len)?;
            let mut o = alloc::vec![Interval::point(0.0); out_len];
            interval::inverse_interval(&s, &av, &mut o)?;
            out_ivs(out, out_len, &o);
            Ok(())
        }
    )
}

/// The interval norm of `a`.
///
/// # Safety
/// As [`rm_algebras_exact_norm`] with intervals.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_interval_norm(
    sig: *const i8,
    sig_len: usize,
    a: *const RmAlgebrasInterval,
    a_len: usize,
    out: *mut RmAlgebrasInterval,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [(sig, sig.is_null()), (a, a.is_null()), (out, out.is_null())],
        {
            let s = sig_in(sig, sig_len)?;
            let n = interval::norm_interval(&s, &ivs_in(a, a_len)?)?;
            // SAFETY: `out` is not null and valid for one write.
            let value = RmAlgebrasInterval {
                lo: n.lo(),
                hi: n.hi(),
            };
            // SAFETY: as above.
            unsafe { put(out, value) };
            Ok(())
        }
    )
}

macro_rules! fast_fn {
    ($name:ident, $core:path, $doc:literal) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Every pointer is null or valid for its length; `detail` is null or valid.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            a: *const f64,
            a_len: usize,
            b: *const f64,
            b_len: usize,
            out: *mut f64,
            out_len: usize,
            detail: *mut RmAlgebrasErrorDetail,
        ) -> i32 {
            entry!(detail, [(a, a.is_null()), (b, b.is_null()), (out, out.is_null())], {
                // SAFETY: `a` is not null and valid for `a_len` reads.
                let av = unsafe { core::slice::from_raw_parts(a, a_len) };
                // SAFETY: `b` is not null and valid for `b_len` reads.
                let bv = unsafe { core::slice::from_raw_parts(b, b_len) };
                let mut o = alloc::vec![0.0_f64; out_len];
                $core(av, bv, &mut o)?;
                // SAFETY: `out` is not null and valid for `out_len` writes.
                unsafe { core::slice::from_raw_parts_mut(out, out_len) }.copy_from_slice(&o);
                Ok(())
            })
        }
    };
}

fast_fn!(
    rm_algebras_quaternion_mul,
    fast::quaternion_mul::<f64>,
    "The fast quaternion product of `a` and `b` (four doubles each); same bits as the generic product."
);
fast_fn!(
    rm_algebras_octonion_mul,
    fast::octonion_mul::<f64>,
    "The fast octonion product of `a` and `b` (eight doubles each)."
);
fast_fn!(
    rm_algebras_split_octonion_mul,
    fast::split_octonion_mul::<f64>,
    "The fast split-octonion product of `a` and `b` (eight doubles each)."
);

#[cfg(test)]
mod tests {
    use super::*;

    fn r(num: i128, den: i128) -> RmAlgebrasRatio {
        RmAlgebrasRatio { num, den }
    }

    #[test]
    fn exact_inverse_and_errors() {
        let mut o = r(0, 1);
        let mut d = core::mem::MaybeUninit::<RmAlgebrasErrorDetail>::uninit();
        // SAFETY: all pointers are valid for the call.
        let code = unsafe { rm_algebras_ratio_inverse(&r(-6, 4), &raw mut o, d.as_mut_ptr()) };
        assert_eq!((code, o), (0, r(-2, 3)));
        // SAFETY: as above.
        let code = unsafe { rm_algebras_ratio_inverse(&r(0, 1), &raw mut o, d.as_mut_ptr()) };
        assert_eq!(code & 255, 2);
        // SAFETY: a null input is reported, not read.
        let code = unsafe {
            rm_algebras_ratio_inverse(core::ptr::null(), &raw mut o, core::ptr::null_mut())
        };
        assert_eq!(code & 255, 3);
    }

    #[test]
    fn big_text_size_and_quotient() {
        let mut needed = 0_usize;
        let mut buf: [c_char; 16] = [0; 16];
        // SAFETY: the texts end with 0 and the buffers are valid.
        let code = unsafe {
            rm_algebras_big_ratio_quotient(
                c"1".as_ptr(),
                c"3/9".as_ptr(),
                buf.as_mut_ptr(),
                buf.len(),
                &raw mut needed,
                core::ptr::null_mut(),
            )
        };
        // SAFETY: the call wrote a 0 byte inside `buf`.
        let text = unsafe { CStr::from_ptr(buf.as_ptr()) }.to_str().unwrap();
        assert_eq!((code, needed, text), (0, 4, "3/1"));
        // SAFETY: as above; a zero capacity is allowed with a null buffer.
        let code = unsafe {
            rm_algebras_big_ratio_normalize(
                c"100000000000000000000/300000000000000000000".as_ptr(),
                core::ptr::null_mut(),
                0,
                &raw mut needed,
                core::ptr::null_mut(),
            )
        };
        assert_eq!((code, needed), (0, 4));
    }

    #[test]
    fn interval_norm_and_fast_product() {
        let q = [-1_i8, -1];
        let a = [RmAlgebrasInterval { lo: 1.0, hi: 2.0 }; 4];
        let mut n = RmAlgebrasInterval { lo: 0.0, hi: 0.0 };
        // SAFETY: all pointers are valid for the call.
        let code = unsafe {
            rm_algebras_interval_norm(
                q.as_ptr(),
                2,
                a.as_ptr(),
                4,
                &raw mut n,
                core::ptr::null_mut(),
            )
        };
        assert!(code == 0 && n.lo <= 4.0 && n.hi >= 16.0);
        let (x, y) = ([1.0, 2.0, 3.0, 4.0], [0.5, -1.0, 2.0, 0.25]);
        let (mut f, mut g) = ([0.0; 4], [0.0; 4]);
        // SAFETY: all pointers are valid for the call.
        let c1 = unsafe {
            rm_algebras_quaternion_mul(
                x.as_ptr(),
                4,
                y.as_ptr(),
                4,
                f.as_mut_ptr(),
                4,
                core::ptr::null_mut(),
            )
        };
        let s = Signature::new(&q).unwrap();
        ricemath_algebras::cd::mul::<f64>(&s, &x, &y, &mut g).unwrap();
        assert_eq!(c1, 0);
        for (u, v) in f.iter().zip(&g) {
            assert!((u - v).abs() < 1e-12);
        }
    }
}

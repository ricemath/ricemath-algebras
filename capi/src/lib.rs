//! The C library of `ricemath-algebras`: stateless error codes, the caller-owned error detail
//! struct and the exported `rm_algebras_*` functions.
//!
//! A return code is 0 or `kind + 256 * (position + 1)`; the optional last argument `detail`
//! (null allowed) receives the details. The library keeps no state.
#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "exact")]
extern crate alloc;

use core::ffi::{CStr, c_char};
use ricemath_algebras::{
    Error, Signature, cd, division, dual, exp_log, matrix, properties, split_complex,
    split_quaternion,
};

#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

#[cfg(feature = "exact")]
mod hyper;
#[cfg(feature = "exact")]
pub use hyper::*;
#[cfg(feature = "exact")]
mod brackets;
#[cfg(feature = "exact")]
pub use brackets::*;
#[cfg(feature = "exact")]
mod exact_more;
#[cfg(feature = "exact")]
pub use exact_more::*;
mod hyper_more;
pub use hyper_more::*;
mod rotation_conv;
pub use rotation_conv::*;
mod oct_more;
pub use oct_more::*;
mod number_forms;
pub use number_forms::*;
mod large;
pub use large::*;

/// Success.
pub const RM_ALGEBRAS_OK: i32 = 0;
/// An input is not valid (`Error::InvalidInput`).
pub const RM_ALGEBRAS_INVALID_INPUT: i32 = 1;
/// The inputs are valid but the result does not exist (`Error::NoValue`).
pub const RM_ALGEBRAS_NO_VALUE: i32 = 2;
/// A pointer argument is null.
pub const RM_ALGEBRAS_NULL_POINTER: i32 = 3;
/// The library had an internal error (a panic).
pub const RM_ALGEBRAS_PANIC: i32 = 4;
/// An error kind that this library version does not know.
pub const RM_ALGEBRAS_UNKNOWN_ERROR: i32 = 5;

/// Bit of `set`: `expected` is filled.
pub const RM_ALGEBRAS_DETAIL_EXPECTED: u32 = 1;
/// Bit of `set`: `found` is filled.
pub const RM_ALGEBRAS_DETAIL_FOUND: u32 = 2;
/// Bit of `set`: `index` is filled.
pub const RM_ALGEBRAS_DETAIL_INDEX: u32 = 4;
/// Bit of `set`: `expected_value` is filled.
pub const RM_ALGEBRAS_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Bit of `set`: `found_value` is filled.
pub const RM_ALGEBRAS_DETAIL_FOUND_VALUE: u32 = 16;

/// The error details; the caller owns the memory. Text fields end with a 0 byte.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmAlgebrasErrorDetail {
    /// The return code.
    pub code: i32,
    /// The bits of the number fields that are filled.
    pub set: u32,
    /// The expected count (bit `RM_ALGEBRAS_DETAIL_EXPECTED`).
    pub expected: u64,
    /// The found count (bit `RM_ALGEBRAS_DETAIL_FOUND`).
    pub found: u64,
    /// The index (bit `RM_ALGEBRAS_DETAIL_INDEX`).
    pub index: u64,
    /// The expected value (bit `RM_ALGEBRAS_DETAIL_EXPECTED_VALUE`).
    pub expected_value: f64,
    /// The found value (bit `RM_ALGEBRAS_DETAIL_FOUND_VALUE`).
    pub found_value: f64,
    /// The name of the faulty argument.
    pub field: [c_char; 32],
    /// What is wrong.
    pub reason: [c_char; 128],
}

impl RmAlgebrasErrorDetail {
    #[rustfmt::skip]
    const fn zero() -> Self {
        Self { code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] }
    }
}

/// A fault: the code with the texts of the detail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

/// Copies `text` (cut at a character boundary below `dst.len()`) into `dst`; the rest stays 0.
fn copy_text(dst: &mut [c_char], text: &str) {
    let mut n = dst.len().saturating_sub(1).min(text.len());
    while !text.is_char_boundary(n) {
        n = n.saturating_sub(1);
    }
    let bytes = text.get(..n).unwrap_or("").bytes();
    for (slot, b) in dst.iter_mut().zip(bytes) {
        *slot = c_char::from_ne_bytes([b]);
    }
}

impl Fault {
    #[rustfmt::skip]
    fn null(position: usize, name: &'static str) -> Self {
        Self { code: make_code(RM_ALGEBRAS_NULL_POINTER, Some(position)), field: name, reason: "the pointer is null" }
    }

    #[rustfmt::skip]
    fn panic() -> Self {
        Self { code: RM_ALGEBRAS_PANIC, field: "", reason: "the library had an internal error" }
    }

    /// The caller-owned detail struct of this fault.
    #[must_use]
    pub fn detail(&self) -> RmAlgebrasErrorDetail {
        let mut d = RmAlgebrasErrorDetail::zero();
        d.code = self.code;
        copy_text(&mut d.field, self.field);
        copy_text(&mut d.reason, self.reason);
        d
    }
}

fn make_code(kind: i32, position: Option<usize>) -> i32 {
    let p = position.map_or(0, |p| i32::try_from(p).unwrap_or(0).saturating_add(1));
    kind.saturating_add(256_i32.saturating_mul(p))
}

/// The return code of a core error; `params[k]` holds the core error names of C parameter `k`.
#[must_use]
pub fn error_code(e: &Error, params: &[&[&str]]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            let position = params.iter().position(|names| names.contains(name));
            make_code(RM_ALGEBRAS_INVALID_INPUT, position)
        }
        Error::NoValue { .. } => RM_ALGEBRAS_NO_VALUE,
        _ => RM_ALGEBRAS_UNKNOWN_ERROR,
    }
}

/// The fault of a core error (see [`error_code`]).
#[must_use]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", "unknown error"),
    };
    Fault {
        code: error_code(e, params),
        field,
        reason,
    }
}

/// Null checks (the first null pointer wins), then the core call; a panic becomes a fault.
fn run<T>(
    checks: &[(bool, &'static str)],
    params: &[&[&str]],
    f: impl FnOnce() -> Result<T, Error>,
) -> Result<T, Fault> {
    for (position, (is_null, name)) in checks.iter().enumerate() {
        if *is_null {
            return Err(Fault::null(position, name));
        }
    }
    #[cfg(feature = "std")]
    {
        match std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) {
            Ok(r) => r.map_err(|e| fault_of(&e, params)),
            Err(_) => Err(Fault::panic()),
        }
    }
    #[cfg(not(feature = "std"))]
    {
        f().map_err(|e| fault_of(&e, params))
    }
}

/// Writes one output, once.
///
/// # Safety
/// `out` must be valid for a write of `T`.
unsafe fn put<T>(out: *mut T, value: T) {
    // SAFETY: the caller guarantees that `out` is valid for a write.
    unsafe { out.write(value) }
}

/// Writes the whole detail struct once (all zero on success, else the fault) and returns the code.
///
/// # Safety
/// `detail` is null or valid for a write.
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmAlgebrasErrorDetail) -> i32 {
    let (code, d) = match result {
        Ok(()) => (RM_ALGEBRAS_OK, RmAlgebrasErrorDetail::zero()),
        Err(fault) => (fault.code, fault.detail()),
    };
    if !detail.is_null() {
        // SAFETY: `detail` is not null and the caller guarantees it is valid for a write.
        unsafe { detail.write(d) };
    }
    code
}

/// The argument rules of every exported function: `f64` is `double`; integers keep their width
/// (`u64` is `uint64_t`, `i64` is `int64_t`, `usize` is `size_t`, `u32` is `uint32_t`); `bool` is
/// `int32_t` 0 or 1; a slice is a pointer and a `size_t` length (an empty slice is a pointer that
/// is not null with length 0); a result struct is a `#[repr(C)]` mirror with a `From` of the core
/// struct; an `Option` result is the value and an `int32_t` flag; a `Vec` result is a caller
/// buffer, its capacity and a written count; a callback is a C function pointer with a `void *ctx`;
/// an enum without data is an `int32_t` code. Outputs come last, then `detail`.
macro_rules! abi {
    (in_f64s) => { *const f64 };
    (out_f64s) => { *mut f64 };
    (out_f64) => { *mut f64 };
    (f64) => { f64 };
    (in_i8s) => { *const i8 };
    (len) => { usize };
    (index) => { usize };
    (out_i8) => { *mut i8 };
    (out_usize) => { *mut usize };
    (out_i32) => { *mut i32 };
    (out_pairs) => { *mut [i8; 6] };
}

#[rustfmt::skip]
macro_rules! null {
    (in_f64s, $v:expr) => { $v.is_null() };
    (out_f64s, $v:expr) => { $v.is_null() };
    (out_f64, $v:expr) => { $v.is_null() };
    (f64, $v:expr) => { false };
    (in_i8s, $v:expr) => { $v.is_null() };
    (len, $v:expr) => { false };
    (index, $v:expr) => { false };
    (out_i8, $v:expr) => { $v.is_null() };
    (out_usize, $v:expr) => { $v.is_null() };
    (out_i32, $v:expr) => { $v.is_null() };
    (out_pairs, $v:expr) => { $v.is_null() };
}

#[rustfmt::skip]
macro_rules! names {
    (gammas_len) => { &["gammas"] };
    (sig) => { &["sig", "gammas"] };
    (sig_len) => { &["sig", "gammas"] };
    (a_len) => { &["a"] };
    (b_len) => { &["b"] };
    (c_len) => { &["c"] };
    (x_len) => { &["x"] };
    (y_len) => { &["y"] };
    (z_len) => { &["z"] };
    (out_len) => { &["out"] };
    ($p:ident) => { &[stringify!($p)] };
}

macro_rules! export {
    ($doc:literal, $name:ident, ($($p:ident: $k:ident),*), $body:block) => {
        #[doc = $doc]
        ///
        /// Returns 0 or the code of the error; `detail` may be null.
        ///
        /// # Safety
        /// Every pointer is null or valid for its length (inputs) or for one write (outputs);
        /// `detail` is null or valid for one write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($p: abi!($k),)* detail: *mut RmAlgebrasErrorDetail) -> i32 {
            let checks = [$((null!($k, $p), stringify!($p))),*];
            let params: &[&[&str]] = &[$(names!($p)),*];
            let result = run(&checks, params, || -> Result<(), Error> { $body });
            // SAFETY: `detail` is null or valid for a write, as the caller guarantees.
            unsafe { finish(result, detail) }
        }
    };
}

/// The kind of a return code (`code & 255`).
#[unsafe(no_mangle)]
pub extern "C" fn rm_algebras_error_kind(code: i32) -> i32 {
    code & 255
}

/// The static name of the kind of a return code; `unknown` for an unknown kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_algebras_error_kind_name(code: i32) -> *const c_char {
    let text: &'static CStr = match code & 255 {
        RM_ALGEBRAS_OK => c"ok",
        RM_ALGEBRAS_INVALID_INPUT => c"invalid_input",
        RM_ALGEBRAS_NO_VALUE => c"no_value",
        RM_ALGEBRAS_NULL_POINTER => c"null_pointer",
        RM_ALGEBRAS_PANIC => c"panic",
        RM_ALGEBRAS_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    };
    text.as_ptr()
}

static VERSION_Z: &str = concat!(env!("CARGO_PKG_VERSION"), "\0");

/// The version of the library as a text that ends with a 0 byte.
#[unsafe(no_mangle)]
pub extern "C" fn rm_algebras_version() -> *const c_char {
    VERSION_Z.as_ptr().cast::<c_char>()
}

export!(
    "The sign (-1 or 1, unitless) and the index (unitless) of the basis product `e_i e_j` of the \
     signature of `gammas_len` gamma values.",
    rm_algebras_basis_product,
    (gammas: in_i8s, gammas_len: len, i: index, j: index, out_sign: out_i8, out_index: out_usize),
    {
        // SAFETY: `gammas` is not null and valid for `gammas_len` reads (the caller's promise).
        let g = unsafe { core::slice::from_raw_parts(gammas, gammas_len) };
        let sig = Signature::new(g)?;
        let (s, k) = cd::basis_product(&sig, i, j)?;
        // SAFETY: `out_sign` is not null and valid for one write (the caller's promise).
        unsafe { put(out_sign, s) };
        // SAFETY: `out_index` is not null and valid for one write (the caller's promise).
        unsafe { put(out_index, k) };
        Ok(())
    }
);

macro_rules! vec_fn {
    ($doc:literal, $name:ident, $f:path, ($($v:ident: $l:ident),*)) => {
        export!(
            $doc,
            $name,
            (sig: in_i8s, sig_len: len, $($v: in_f64s, $l: len,)* out: out_f64s, out_len: len),
            {
                // SAFETY: `sig` is not null and valid for `sig_len` reads (the caller's promise).
                let g = unsafe { core::slice::from_raw_parts(sig, sig_len) };
                let s = Signature::new(g)?;
                // SAFETY: `out` is not null and valid for `out_len` writes (the caller's promise).
                let o = unsafe { core::slice::from_raw_parts_mut(out, out_len) };
                // SAFETY: each input is not null and valid for its length (the caller's promise).
                $f(&s, $(unsafe { core::slice::from_raw_parts($v, $l) },)* o)
            }
        );
    };
}

vec_fn!("The product `a b` (unitless) of two elements.", rm_algebras_cd_mul, cd::mul::<f64>, (a: a_len, b: b_len));
vec_fn!("The conjugate (unitless) of `a`.", rm_algebras_cd_conj, cd::conj::<f64>, (a: a_len));
vec_fn!("The inverse (unitless) of `a`.", rm_algebras_division_inverse, division::inverse::<f64>, (a: a_len));
vec_fn!("The right quotient `a b^-1` (unitless).", rm_algebras_division_div_right, division::div_right::<f64>, (a: a_len, b: b_len));
vec_fn!("The left quotient `b^-1 a` (unitless).", rm_algebras_division_div_left, division::div_left::<f64>, (a: a_len, b: b_len));
vec_fn!("The commutator `a b - b a` (unitless).", rm_algebras_division_commutator, division::commutator::<f64>, (a: a_len, b: b_len));
vec_fn!("The associator `(a b) c - a (b c)` (unitless).", rm_algebras_division_associator, division::associator::<f64>, (a: a_len, b: b_len, c: c_len));
vec_fn!("The left Moufang defect (unitless).", rm_algebras_division_moufang_left, division::moufang_left::<f64>, (x: x_len, y: y_len, z: z_len));
vec_fn!("The right Moufang defect (unitless).", rm_algebras_division_moufang_right, division::moufang_right::<f64>, (x: x_len, y: y_len, z: z_len));
vec_fn!("The middle Moufang defect (unitless).", rm_algebras_division_moufang_middle, division::moufang_middle::<f64>, (x: x_len, y: y_len, z: z_len));

export!(
    "The norm (unitless) of `a`.",
    rm_algebras_cd_norm,
    (sig: in_i8s, sig_len: len, a: in_f64s, a_len: len, out: out_f64),
    {
        // SAFETY: `sig` is not null and valid for `sig_len` reads (the caller's promise).
        let g = unsafe { core::slice::from_raw_parts(sig, sig_len) };
        let s = Signature::new(g)?;
        // SAFETY: `a` is not null and valid for `a_len` reads (the caller's promise).
        let av = unsafe { core::slice::from_raw_parts(a, a_len) };
        let n = cd::norm::<f64>(&s, av)?;
        // SAFETY: `out` is not null and valid for one write (the caller's promise).
        unsafe { put(out, n) };
        Ok(())
    }
);

/// Evaluates a dual function with two coefficients in each caller-owned buffer.
/// Input coefficients are copied before the output is written, so buffers may overlap.
macro_rules! dual_call {
    ($f:path, $x:ident, $n:ident, $out:ident, $m:ident $(, $p:ident)?) => {{
        if $n != 2 {
            return Err(Error::InvalidInput { name: "x", reason: "must contain exactly two coefficients" });
        }
        // SAFETY: `x` is not null and valid for two reads (the caller's promise).
        let x = unsafe { $x.cast::<[f64; 2]>().read() };
        if $m != 2 {
            return Err(Error::InvalidInput { name: "out", reason: "must contain exactly two coefficients" });
        }
        let value = $f(&x $(, $p)?)?;
        // SAFETY: `out` is not null and valid for two writes (the caller's promise).
        unsafe { put($out.cast::<[f64; 2]>(), value) };
        Ok(())
    }};
}

export!("Dual `sin`: two coefficients of the value and its seeded derivative; lengths must be 2.", rm_algebras_dual_sin, (x: in_f64s, x_len: len, out: out_f64s, out_len: len), { dual_call!(dual::dual_sin::<f64>, x, x_len, out, out_len) });
export!("Dual `cos`: two coefficients of the value and its seeded derivative; lengths must be 2.", rm_algebras_dual_cos, (x: in_f64s, x_len: len, out: out_f64s, out_len: len), { dual_call!(dual::dual_cos::<f64>, x, x_len, out, out_len) });
export!("Dual `tan`: two coefficients of the value and its seeded derivative; lengths must be 2.", rm_algebras_dual_tan, (x: in_f64s, x_len: len, out: out_f64s, out_len: len), { dual_call!(dual::dual_tan::<f64>, x, x_len, out, out_len) });
export!("Dual `sinh`: two coefficients of the value and its seeded derivative; lengths must be 2.", rm_algebras_dual_sinh, (x: in_f64s, x_len: len, out: out_f64s, out_len: len), { dual_call!(dual::dual_sinh::<f64>, x, x_len, out, out_len) });
export!("Dual `cosh`: two coefficients of the value and its seeded derivative; lengths must be 2.", rm_algebras_dual_cosh, (x: in_f64s, x_len: len, out: out_f64s, out_len: len), { dual_call!(dual::dual_cosh::<f64>, x, x_len, out, out_len) });
export!("Dual `tanh`: two coefficients of the value and its seeded derivative; lengths must be 2.", rm_algebras_dual_tanh, (x: in_f64s, x_len: len, out: out_f64s, out_len: len), { dual_call!(dual::dual_tanh::<f64>, x, x_len, out, out_len) });
export!("Dual `atan`: two coefficients of the value and its seeded derivative; lengths must be 2.", rm_algebras_dual_atan, (x: in_f64s, x_len: len, out: out_f64s, out_len: len), { dual_call!(dual::dual_atan::<f64>, x, x_len, out, out_len) });
export!("Dual `sqrt`: two coefficients of the value and its seeded derivative; lengths must be 2.", rm_algebras_dual_sqrt, (x: in_f64s, x_len: len, out: out_f64s, out_len: len), { dual_call!(dual::dual_sqrt::<f64>, x, x_len, out, out_len) });
export!("Dual `powf`: two coefficients of the value and its seeded derivative; lengths must be 2.", rm_algebras_dual_powf, (x: in_f64s, x_len: len, p: f64, out: out_f64s, out_len: len), { dual_call!(dual::dual_powf::<f64>, x, x_len, out, out_len, p) });
export!("Dual `asin`: two coefficients of the value and its seeded derivative; lengths must be 2.", rm_algebras_dual_asin, (x: in_f64s, x_len: len, out: out_f64s, out_len: len), { dual_call!(dual::dual_asin::<f64>, x, x_len, out, out_len) });
export!("Dual `acos`: two coefficients of the value and its seeded derivative; lengths must be 2.", rm_algebras_dual_acos, (x: in_f64s, x_len: len, out: out_f64s, out_len: len), { dual_call!(dual::dual_acos::<f64>, x, x_len, out, out_len) });
export!("Dual `asinh`: two coefficients of the value and its seeded derivative; lengths must be 2.", rm_algebras_dual_asinh, (x: in_f64s, x_len: len, out: out_f64s, out_len: len), { dual_call!(dual::dual_asinh::<f64>, x, x_len, out, out_len) });
export!("Dual `acosh`: two coefficients of the value and its seeded derivative; lengths must be 2.", rm_algebras_dual_acosh, (x: in_f64s, x_len: len, out: out_f64s, out_len: len), { dual_call!(dual::dual_acosh::<f64>, x, x_len, out, out_len) });
export!("Dual `atanh`: two coefficients of the value and its seeded derivative; lengths must be 2.", rm_algebras_dual_atanh, (x: in_f64s, x_len: len, out: out_f64s, out_len: len), { dual_call!(dual::dual_atanh::<f64>, x, x_len, out, out_len) });
export!("Dual `exp_m1`: two coefficients of the value and its seeded derivative; lengths must be 2.", rm_algebras_dual_exp_m1, (x: in_f64s, x_len: len, out: out_f64s, out_len: len), { dual_call!(dual::dual_exp_m1::<f64>, x, x_len, out, out_len) });
export!("Dual `ln_1p`: two coefficients of the value and its seeded derivative; lengths must be 2.", rm_algebras_dual_ln_1p, (x: in_f64s, x_len: len, out: out_f64s, out_len: len), { dual_call!(dual::dual_ln_1p::<f64>, x, x_len, out, out_len) });

// Stage core outputs: caller buffers are written only after the whole operation succeeds.
macro_rules! element_call {
    ($f:path, $sig:ident, $sl:ident, $a:ident, $al:ident, $out:ident, $ol:ident $(, $p:ident)?) => {{
        // SAFETY: `sig` is not null and valid for its declared length.
        let g = unsafe { core::slice::from_raw_parts($sig, $sl) };
        let sig = Signature::new(g)?;
        // SAFETY: `a` is not null and valid for its declared length.
        let a = unsafe { core::slice::from_raw_parts($a, $al) };
        let mut work = [0.0; ricemath_algebras::MAX_DIM];
        let work = work.get_mut(..$ol.min(ricemath_algebras::MAX_DIM)).ok_or(Error::NoValue { reason: "output capacity" })?;
        $f(&sig, a, $($p,)? work)?;
        let n = sig.dim();
        // SAFETY: the core checked output capacity; the caller guarantees valid storage.
        unsafe { core::ptr::copy_nonoverlapping(work.as_ptr(), $out, n) };
        Ok(())
    }};
}

export!("Element exponential (dimensionless); trailing output slots stay intact.", rm_algebras_exp, (sig: in_i8s, sig_len: len, a: in_f64s, a_len: len, out: out_f64s, out_len: len), { element_call!(exp_log::exp::<f64>, sig, sig_len, a, a_len, out, out_len) });
export!("Principal element logarithm (dimensionless); trailing output slots stay intact.", rm_algebras_ln, (sig: in_i8s, sig_len: len, a: in_f64s, a_len: len, out: out_f64s, out_len: len), { element_call!(exp_log::ln::<f64>, sig, sig_len, a, a_len, out, out_len) });
export!("Real element power (dimensionless); trailing output slots stay intact.", rm_algebras_powf, (sig: in_i8s, sig_len: len, a: in_f64s, a_len: len, p: f64, out: out_f64s, out_len: len), { element_call!(exp_log::powf::<f64>, sig, sig_len, a, a_len, out, out_len, p) });
export!("Element sine (radians); trailing output slots stay intact.", rm_algebras_sin, (sig: in_i8s, sig_len: len, a: in_f64s, a_len: len, out: out_f64s, out_len: len), { element_call!(exp_log::sin::<f64>, sig, sig_len, a, a_len, out, out_len) });
export!("Element cosine (radians); trailing output slots stay intact.", rm_algebras_cos, (sig: in_i8s, sig_len: len, a: in_f64s, a_len: len, out: out_f64s, out_len: len), { element_call!(exp_log::cos::<f64>, sig, sig_len, a, a_len, out, out_len) });
export!("Element hyperbolic sine (dimensionless); trailing output slots stay intact.", rm_algebras_sinh, (sig: in_i8s, sig_len: len, a: in_f64s, a_len: len, out: out_f64s, out_len: len), { element_call!(exp_log::sinh::<f64>, sig, sig_len, a, a_len, out, out_len) });
export!("Element hyperbolic cosine (dimensionless); trailing output slots stay intact.", rm_algebras_cosh, (sig: in_i8s, sig_len: len, a: in_f64s, a_len: len, out: out_f64s, out_len: len), { element_call!(exp_log::cosh::<f64>, sig, sig_len, a, a_len, out, out_len) });
// For f64 matrices, finite inputs times a basis sign cannot overflow; validation precedes writes.
vec_fn!("Row-major left multiplication matrix, retaining the units of a.", rm_algebras_left_mul_matrix, matrix::left_mul_matrix::<f64>, (a: a_len));
vec_fn!("Row-major right multiplication matrix, retaining the units of a.", rm_algebras_right_mul_matrix, matrix::right_mul_matrix::<f64>, (a: a_len));
export!("Seven-dimensional cross product: u, v and out each hold exactly seven doubles; output units are input-product units.", rm_algebras_cross7, (u: in_f64s, v: in_f64s, out: out_f64s), {
    // SAFETY: `u` is not null and valid for seven doubles, as documented.
    let u = unsafe { u.cast::<[f64; 7]>().read() };
    // SAFETY: `v` is not null and valid for seven doubles, as documented.
    let v = unsafe { v.cast::<[f64; 7]>().read() };
    let value = matrix::cross7(&u, &v)?;
    // SAFETY: `out` is not null and valid for seven doubles, as documented.
    unsafe { put(out.cast::<[f64; 7]>(), value) };
    Ok(())
});
export!("Two-term zero-divisor pairs `[i,j,s,k,l,t]` (dimensionless); writes the available prefix, preserves unused slots, and returns the total in `out_count`.", rm_algebras_two_term_zero_divisors, (sig: in_i8s, sig_len: len, out: out_pairs, out_len: len, out_count: out_usize), {
    // SAFETY: `sig` is not null and valid for its declared length.
    let g = unsafe { core::slice::from_raw_parts(sig, sig_len) };
    let sig = Signature::new(g)?;
    // SAFETY: `out` is not null and valid for `out_len` arrays of six i8 values.
    let out = unsafe { core::slice::from_raw_parts_mut(out, out_len) };
    let count = matrix::two_term_zero_divisors(&sig, out);
    // SAFETY: `out_count` is not null and valid for one write.
    unsafe { put(out_count, count) };
    Ok(())
});
export!("Tests a nonzero ordered zero-divisor pair exactly; out receives `int32_t` 0 or 1 (dimensionless).", rm_algebras_is_zero_divisor_pair, (sig: in_i8s, sig_len: len, a: in_f64s, a_len: len, b: in_f64s, b_len: len, out: out_i32), {
    // SAFETY: `sig` is not null and valid for its declared length.
    let g = unsafe { core::slice::from_raw_parts(sig, sig_len) };
    let sig = Signature::new(g)?;
    // SAFETY: `a` is not null and valid for its declared length.
    let a = unsafe { core::slice::from_raw_parts(a, a_len) };
    // SAFETY: `b` is not null and valid for its declared length.
    let b = unsafe { core::slice::from_raw_parts(b, b_len) };
    let value = matrix::is_zero_divisor_pair(&sig, a, b)?;
    // SAFETY: `out` is not null and valid for one write.
    unsafe { put(out, i32::from(value)) };
    Ok(())
});

macro_rules! property_fn {
    ($doc:literal, $name:ident, $f:path) => {
        export!($doc, $name, (sig: in_i8s, sig_len: len, out: out_i32), {
            // SAFETY: `sig` is not null and valid for `sig_len` reads (the caller's promise).
            let g = unsafe { core::slice::from_raw_parts(sig, sig_len) };
            let s = Signature::new(g)?;
            // SAFETY: `out` is not null and valid for one write (the caller's promise).
            unsafe { put(out, i32::from($f(&s))) };
            Ok(())
        });
    };
}

property_fn!(
    "Tests commutativity of the signature; out receives `int32_t` 0 or 1 (dimensionless).",
    rm_algebras_is_commutative,
    properties::is_commutative
);
property_fn!(
    "Tests associativity of the signature; out receives `int32_t` 0 or 1 (dimensionless).",
    rm_algebras_is_associative,
    properties::is_associative
);
property_fn!(
    "Tests alternativity of the signature; out receives `int32_t` 0 or 1 (dimensionless).",
    rm_algebras_is_alternative,
    properties::is_alternative
);
property_fn!(
    "Tests flexibility of the signature; out receives `int32_t` 0 or 1 (dimensionless).",
    rm_algebras_is_flexible,
    properties::is_flexible
);
property_fn!(
    "Tests the composition property of the signature; out receives `int32_t` 0 or 1 (dimensionless).",
    rm_algebras_is_composition,
    properties::is_composition
);

/// A function of a fixed array of `$n` doubles to a fixed array of `$n` doubles.
macro_rules! array_fn {
    ($doc:literal, $name:ident, $f:path, $n:literal, $arg:ident) => {
        export!($doc, $name, ($arg: in_f64s, out: out_f64s), {
            // SAFETY: the input is not null and valid for the documented count of doubles.
            let x = unsafe { $arg.cast::<[f64; $n]>().read() };
            let value = $f(&x)?;
            // SAFETY: `out` is not null and valid for the documented count of doubles.
            unsafe { put(out.cast::<[f64; $n]>(), value) };
            Ok(())
        });
    };
}

array_fn!(
    "Hyperbolic polar form `[rho, phi]` (unitless) of `z`; `z` and out hold exactly two doubles.",
    rm_algebras_split_polar,
    split_complex::split_polar::<f64>,
    2,
    z
);
array_fn!(
    "Null-basis coordinates (unitless) of `z`; `z` and out hold exactly two doubles.",
    rm_algebras_to_null_basis,
    split_complex::to_null_basis::<f64>,
    2,
    z
);
array_fn!(
    "Split-complex number (unitless) of null-basis coordinates `p`; `p` and out hold exactly two doubles.",
    rm_algebras_from_null_basis,
    split_complex::from_null_basis::<f64>,
    2,
    p
);
array_fn!(
    "Split-complex square root (unitless) of `z`; `z` and out hold exactly two doubles.",
    rm_algebras_split_sqrt,
    split_complex::split_sqrt::<f64>,
    2,
    z
);
array_fn!(
    "Split-complex sine (radians) of `z`; `z` and out hold exactly two doubles.",
    rm_algebras_split_sin,
    split_complex::split_sin::<f64>,
    2,
    z
);
array_fn!(
    "Split-complex cosine (radians) of `z`; `z` and out hold exactly two doubles.",
    rm_algebras_split_cos,
    split_complex::split_cos::<f64>,
    2,
    z
);
array_fn!(
    "Matrix entries (row-major, unitless) of split quaternion `q`; `q` and out hold exactly four doubles.",
    rm_algebras_split_quaternion_to_matrix,
    split_quaternion::split_quaternion_to_matrix::<f64>,
    4,
    q
);
array_fn!(
    "Split quaternion (unitless) of matrix entries `m` (row-major); `m` and out hold exactly four doubles.",
    rm_algebras_split_quaternion_from_matrix,
    split_quaternion::split_quaternion_from_matrix::<f64>,
    4,
    m
);

export!("Split-complex number (unitless) from polar `rho` and `phi`; out holds exactly two doubles.", rm_algebras_split_from_polar, (rho: f64, phi: f64, out: out_f64s), {
    let value = split_complex::split_from_polar(rho, phi)?;
    // SAFETY: `out` is not null and valid for two doubles, as documented.
    unsafe { put(out.cast::<[f64; 2]>(), value) };
    Ok(())
});
export!("The kind (`int8_t`, unitless) of split quaternion `q`; `q` holds exactly four doubles.", rm_algebras_split_quaternion_kind, (q: in_f64s, out: out_i8), {
    // SAFETY: `q` is not null and valid for four doubles, as documented.
    let q = unsafe { q.cast::<[f64; 4]>().read() };
    let kind = split_quaternion::split_quaternion_kind(&q)?;
    // SAFETY: `out` is not null and valid for one write.
    unsafe { put(out, kind) };
    Ok(())
});

#[cfg(all(test, feature = "std"))]
#[rustfmt::skip]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use core::ptr::{null, null_mut};

    fn text(a: &[c_char]) -> String {
        let b: Vec<u8> = a.iter().take_while(|c| **c != 0).map(|c| c.to_ne_bytes()[0]).collect();
        String::from_utf8_lossy(&b).into_owned()
    }

    fn call(g: &[i8], i: usize, j: usize, d: *mut RmAlgebrasErrorDetail) -> (i32, i8, usize) {
        let (mut s, mut k) = (99_i8, 99_usize);
        // SAFETY: all pointers are valid for the lengths given.
        let c = unsafe { rm_algebras_basis_product(g.as_ptr(), g.len(), i, j, &raw mut s, &raw mut k, d) };
        (c, s, k)
    }

    #[test]
    fn layout() {
        type D = RmAlgebrasErrorDetail;
        assert_eq!(size_of::<D>(), 208);
        let o = [offset_of!(D, code), offset_of!(D, set), offset_of!(D, expected), offset_of!(D, found)];
        assert_eq!(o, [0, 4, 8, 16]);
        let o = [offset_of!(D, index), offset_of!(D, expected_value), offset_of!(D, found_value)];
        assert_eq!(o, [24, 32, 40]);
        assert_eq!([offset_of!(D, field), offset_of!(D, reason)], [48, 80]);
    }

    #[test]
    fn basis_product_matches_core() {
        for (i, j) in [(2, 1), (1, 2), (3, 3), (0, 2)] {
            let (s, k) = cd::basis_product(&Signature::QUATERNION, i, j).unwrap();
            let mut d = RmAlgebrasErrorDetail { code: 7, ..RmAlgebrasErrorDetail::zero() };
            assert_eq!(call(&[-1, -1], i, j, &raw mut d), (0, s, k));
            assert_eq!(d, RmAlgebrasErrorDetail::zero());
        }
    }

    #[test]
    fn errors_and_nulls() {
        let mut d = RmAlgebrasErrorDetail::zero();
        assert_eq!(call(&[-1, -1], 4, 0, &raw mut d), (1 + 256 * 3, 99, 99));
        assert_eq!((d.code, text(&d.field)), (1 + 256 * 3, "i".into()));
        assert_eq!(text(&d.reason), "must be below the dimension of the signature");
        assert_eq!(call(&[-1, -1], 0, 4, &raw mut d).0, 1 + 256 * 4);
        assert_eq!(call(&[5], 0, 0, &raw mut d).0, 1 + 256);
        assert_eq!(call(&[5], 0, 0, null_mut()).0, 1 + 256);
        let (mut s, mut k) = (99_i8, 99_usize);
        // SAFETY: a null output is allowed and answered with a code; the others are valid.
        let c = unsafe { rm_algebras_basis_product([0_i8].as_ptr(), 1, 0, 0, &raw mut s, null_mut(), &raw mut d) };
        assert_eq!((c, text(&d.field), text(&d.reason)), (3 + 256 * 6, "out_index".into(), "the pointer is null".into()));
        // SAFETY: a null detail is allowed; the null input is answered with a code.
        let c = unsafe { rm_algebras_basis_product(null(), 0, 0, 0, &raw mut s, &raw mut k, null_mut()) };
        assert_eq!((c, s, k), (3 + 256, 99, 99));
    }

    #[test]
    fn fixed_functions_and_texts() {
        assert_eq!(rm_algebras_error_kind(3 + 256 * 5), 3);
        // SAFETY: the functions return static texts that end with 0.
        let n = |c| unsafe { CStr::from_ptr(rm_algebras_error_kind_name(c)) }.to_str().unwrap();
        let (a, b) = (n(2), n(200));
        // SAFETY: as above.
        let v = unsafe { CStr::from_ptr(rm_algebras_version()) }.to_str().unwrap();
        assert_eq!((a, b, v), ("no_value", "unknown", ricemath_algebras::VERSION));
        let long = Fault { code: 1, field: "é", reason: Box::leak("é".repeat(70).into_boxed_str()) };
        assert!(text(&long.detail().reason).len() <= 127);
        assert_eq!(text(&Fault::panic().detail().reason), "the library had an internal error");
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &[]), 2);
    }

    type Detail = RmAlgebrasErrorDetail;
    type Ternary = unsafe extern "C" fn(*const i8, usize, *const f64, usize, *const f64, usize, *const f64, usize, *mut f64, usize, *mut Detail) -> i32;
    type Binary = unsafe extern "C" fn(*const i8, usize, *const f64, usize, *const f64, usize, *mut f64, usize, *mut Detail) -> i32;
    type Unary = unsafe extern "C" fn(*const i8, usize, *const f64, usize, *mut f64, usize, *mut Detail) -> i32;
    type Core3 = fn(&Signature, &[f64], &[f64], &[f64], &mut [f64]) -> Result<(), Error>;
    type Core2 = fn(&Signature, &[f64], &[f64], &mut [f64]) -> Result<(), Error>;
    type Core1 = fn(&Signature, &[f64], &mut [f64]) -> Result<(), Error>;
    const Q: [i8; 2] = [-1, -1];
    const A: [f64; 4] = [1.0, 2.0, 3.0, 4.0];
    const B: [f64; 4] = [0.5, -1.0, 2.0, 0.25];
    const C: [f64; 4] = [2.0, 0.0, -1.0, 1.5];

    fn bits(v: &[f64]) -> Vec<u64> { v.iter().map(|x| x.to_bits()).collect() }

    fn core3(f: Core3) -> Vec<u64> {
        let mut o = [0.0; 4];
        assert!(f(&Signature::QUATERNION, &A, &B, &C, &mut o).is_ok());
        bits(&o)
    }
    fn core2(f: Core2) -> Vec<u64> {
        let mut o = [0.0; 4];
        assert!(f(&Signature::QUATERNION, &A, &B, &mut o).is_ok());
        bits(&o)
    }
    fn core1(f: Core1) -> Vec<u64> {
        let mut o = [0.0; 4];
        assert!(f(&Signature::QUATERNION, &A, &mut o).is_ok());
        bits(&o)
    }

    #[test]
    fn all_functions_match_core() {
        let t: [(Ternary, Vec<u64>); 4] = [
            (rm_algebras_division_associator, core3(division::associator::<f64>)),
            (rm_algebras_division_moufang_left, core3(division::moufang_left::<f64>)),
            (rm_algebras_division_moufang_right, core3(division::moufang_right::<f64>)),
            (rm_algebras_division_moufang_middle, core3(division::moufang_middle::<f64>)),
        ];
        for (f, want) in t {
            let mut o = [9.0; 4];
            let mut d = Detail { code: 7, ..Detail::zero() };
            // SAFETY: all pointers are valid for the lengths given.
            let c = unsafe { f(Q.as_ptr(), 2, A.as_ptr(), 4, B.as_ptr(), 4, C.as_ptr(), 4, o.as_mut_ptr(), 4, &raw mut d) };
            assert_eq!((c, bits(&o)), (0, want));
            assert_eq!(d, Detail::zero());
        }
        let b: [(Binary, Vec<u64>); 4] = [
            (rm_algebras_cd_mul, core2(cd::mul::<f64>)),
            (rm_algebras_division_div_right, core2(division::div_right::<f64>)),
            (rm_algebras_division_div_left, core2(division::div_left::<f64>)),
            (rm_algebras_division_commutator, core2(division::commutator::<f64>)),
        ];
        for (f, want) in b {
            let mut o = [9.0; 4];
            // SAFETY: all pointers are valid for the lengths given.
            let c = unsafe { f(Q.as_ptr(), 2, A.as_ptr(), 4, B.as_ptr(), 4, o.as_mut_ptr(), 4, null_mut()) };
            assert_eq!((c, bits(&o)), (0, want));
        }
        let u: [(Unary, Core1); 2] = [(rm_algebras_cd_conj, cd::conj::<f64>), (rm_algebras_division_inverse, division::inverse::<f64>)];
        for (f, g) in u {
            let mut o = [9.0; 4];
            // SAFETY: all pointers are valid for the lengths given.
            let c = unsafe { f(Q.as_ptr(), 2, A.as_ptr(), 4, o.as_mut_ptr(), 4, null_mut()) };
            assert_eq!((c, bits(&o)), (0, core1(g)));
        }
        let mut n = 9.0;
        // SAFETY: all pointers are valid for the lengths given.
        let c = unsafe { rm_algebras_cd_norm(Q.as_ptr(), 2, A.as_ptr(), 4, &raw mut n, null_mut()) };
        assert_eq!((c, n.to_bits()), (0, cd::norm(&Signature::QUATERNION, &A).unwrap().to_bits()));
    }

    #[test]
    fn errors_leave_out_unchanged() {
        let mut d = Detail::zero();
        let mut o = [9.0; 4];
        // SAFETY: all pointers are valid for the lengths given; `a` has a wrong length.
        let c = unsafe { rm_algebras_cd_conj(Q.as_ptr(), 2, A.as_ptr(), 3, o.as_mut_ptr(), 4, &raw mut d) };
        let want = cd::conj(&Signature::QUATERNION, &A[..3], &mut [0.0; 4]).unwrap_err();
        let Error::InvalidInput { name, reason } = want else { panic!("kind") };
        assert_eq!((c, o), (1 + 256 * 3, [9.0; 4]));
        assert_eq!((d.code, text(&d.field), text(&d.reason)), (c, name.into(), reason.into()));
        let zero = [0.0; 4];
        // SAFETY: all pointers are valid for the lengths given; `a` is zero.
        let c = unsafe { rm_algebras_division_inverse(Q.as_ptr(), 2, zero.as_ptr(), 4, o.as_mut_ptr(), 4, &raw mut d) };
        let want = division::inverse(&Signature::QUATERNION, &zero, &mut [0.0; 4]).unwrap_err();
        let Error::NoValue { reason } = want else { panic!("kind") };
        assert_eq!((c, o), (2, [9.0; 4]));
        assert_eq!((d.code, text(&d.field), text(&d.reason)), (2, String::new(), reason.into()));
        // SAFETY: a bad signature is answered with a code.
        let c = unsafe { rm_algebras_cd_conj([5_i8].as_ptr(), 1, A.as_ptr(), 4, o.as_mut_ptr(), 4, &raw mut d) };
        assert_eq!((c, text(&d.field)), (1 + 256, "gammas".into()));
    }

    #[test]
    fn nulls() {
        let (mut o, mut d, mut n) = ([9.0; 4], Detail::zero(), 9.0);
        // SAFETY: a null output is answered with a code.
        let c = unsafe { rm_algebras_division_associator(Q.as_ptr(), 2, A.as_ptr(), 4, B.as_ptr(), 4, C.as_ptr(), 4, null_mut(), 4, &raw mut d) };
        assert_eq!((c, text(&d.field)), (3 + 256 * 9, "out".into()));
        // SAFETY: a null detail is allowed; the null input is answered with a code.
        let c = unsafe { rm_algebras_division_commutator(Q.as_ptr(), 2, A.as_ptr(), 4, null(), 4, o.as_mut_ptr(), 4, null_mut()) };
        assert_eq!((c, o), (3 + 256 * 5, [9.0; 4]));
        // SAFETY: a null output is answered with a code.
        let c = unsafe { rm_algebras_cd_norm(Q.as_ptr(), 2, A.as_ptr(), 4, null_mut(), &raw mut d) };
        assert_eq!((c, text(&d.field)), (3 + 256 * 5, "out".into()));
        // SAFETY: a null detail is allowed.
        let c = unsafe { rm_algebras_cd_norm(Q.as_ptr(), 2, A.as_ptr(), 4, &raw mut n, null_mut()) };
        assert_eq!(c, 0);
    }

    type Dual = unsafe extern "C" fn(*const f64, usize, *mut f64, usize, *mut Detail) -> i32;
    type DualCore = fn(&[f64; 2]) -> Result<[f64; 2], Error>;

    fn dual_functions() -> [(&'static str, Dual, DualCore); 15] {
        [
            ("dual_sin", rm_algebras_dual_sin, dual::dual_sin::<f64>),
            ("dual_cos", rm_algebras_dual_cos, dual::dual_cos::<f64>),
            ("dual_tan", rm_algebras_dual_tan, dual::dual_tan::<f64>),
            ("dual_sinh", rm_algebras_dual_sinh, dual::dual_sinh::<f64>),
            ("dual_cosh", rm_algebras_dual_cosh, dual::dual_cosh::<f64>),
            ("dual_tanh", rm_algebras_dual_tanh, dual::dual_tanh::<f64>),
            ("dual_atan", rm_algebras_dual_atan, dual::dual_atan::<f64>),
            ("dual_sqrt", rm_algebras_dual_sqrt, dual::dual_sqrt::<f64>),
            ("dual_asin", rm_algebras_dual_asin, dual::dual_asin::<f64>),
            ("dual_acos", rm_algebras_dual_acos, dual::dual_acos::<f64>),
            ("dual_asinh", rm_algebras_dual_asinh, dual::dual_asinh::<f64>),
            ("dual_acosh", rm_algebras_dual_acosh, dual::dual_acosh::<f64>),
            ("dual_atanh", rm_algebras_dual_atanh, dual::dual_atanh::<f64>),
            ("dual_exp_m1", rm_algebras_dual_exp_m1, dual::dual_exp_m1::<f64>),
            ("dual_ln_1p", rm_algebras_dual_ln_1p, dual::dual_ln_1p::<f64>),
        ]
    }

    fn dual_rows(name: &str) -> impl Iterator<Item = ([f64; 2], f64)> + '_ {
        include_str!("../../tests/fixtures/values.tsv").lines().filter_map(move |line| {
            let mut cols = line.split('\t');
            if cols.next()? != name { return None; }
            let _case = cols.next()?;
            let _sig = cols.next()?;
            let mut args = cols.next()?.split('|');
            let mut x = args.next()?.split(';').map(|v| v.parse::<f64>().ok());
            let p = match args.next() { Some(v) => v.parse().ok()?, None => 1.0 };
            Some(([x.next()??, x.next()??], p))
        })
    }

    fn dual_result(code: i32, out: [f64; 2], detail: Detail, want: Result<[f64; 2], Error>, params: &[&[&str]]) {
        match want {
            Ok(value) => {
                assert_eq!((code, bits(&out)), (0, bits(&value)));
                assert_eq!(detail, Detail::zero());
            }
            Err(e) => {
                let fault = fault_of(&e, params);
                assert_eq!(code, fault.code);
                assert_eq!(detail, fault.detail());
                assert_eq!(bits(&out), bits(&[9.0; 2]));
            }
        }
    }

    #[test]
    fn dual_functions_match_fixture_inputs_and_errors() {
        for (name, f, g) in dual_functions() {
            let mut successes = 0;
            let mut errors = 0;
            // Later dual functions share inputs from existing generated rows.
            for (x, _) in dual_rows(name).chain(dual_rows("dual_sin")).chain(dual_rows("dual_powf")) {
                let (mut out, mut d) = ([9.0; 2], Detail { code: 7, ..Detail::zero() });
                let want = g(&x);
                if want.is_ok() { successes += 1; } else { errors += 1; }
                // SAFETY: all pointers are valid for the supplied lengths.
                let code = unsafe { f(x.as_ptr(), 2, out.as_mut_ptr(), 2, &raw mut d) };
                dual_result(code, out, d, want, &[&["x"], &["x"], &["out"], &["out"]]);
                // SAFETY: the buffers are valid and a null detail is permitted.
                let no_detail = unsafe { f(x.as_ptr(), 2, out.as_mut_ptr(), 2, null_mut()) };
                assert_eq!(no_detail, code);
                if code != 0 { assert_eq!(bits(&out), bits(&[9.0; 2])); }
            }
            assert!(successes > 0 && errors > 0, "{name}");
        }
    }

    #[test]
    fn dual_powf_matches_fixture_inputs_and_errors() {
        let mut successes = 0;
        let mut errors = 0;
        for (x, p) in dual_rows("dual_powf") {
            let (mut out, mut d) = ([9.0; 2], Detail { code: 7, ..Detail::zero() });
            let want = dual::dual_powf(&x, p);
            if want.is_ok() { successes += 1; } else { errors += 1; }
            // SAFETY: all pointers are valid for the supplied lengths.
            let code = unsafe { rm_algebras_dual_powf(x.as_ptr(), 2, p, out.as_mut_ptr(), 2, &raw mut d) };
            dual_result(code, out, d, want, &[&["x"], &["x"], &["p"], &["out"], &["out"]]);
            // SAFETY: the buffers are valid and a null detail is permitted.
            let no_detail = unsafe { rm_algebras_dual_powf(x.as_ptr(), 2, p, out.as_mut_ptr(), 2, null_mut()) };
            assert_eq!(no_detail, code);
            if code != 0 { assert_eq!(bits(&out), bits(&[9.0; 2])); }
        }
        assert!(successes > 0 && errors > 0);
    }

    #[test]
    fn dual_nulls_and_lengths() {
        for (_, f, _) in dual_functions() {
            let (mut out, mut d) = ([9.0; 2], Detail::zero());
            let x = [0.5, 1.0];
            // SAFETY: a null output is rejected; the input and detail are valid.
            let c = unsafe { f(x.as_ptr(), 2, null_mut(), 2, &raw mut d) };
            assert_eq!((c, d), (3 + 256 * 3, Fault::null(2, "out").detail()));
            // SAFETY: a null output is rejected and a null detail is permitted.
            assert_eq!(unsafe { f(x.as_ptr(), 2, null_mut(), 2, null_mut()) }, c);
            // SAFETY: a null input is rejected before any read or write.
            let c = unsafe { f(null(), 2, out.as_mut_ptr(), 2, &raw mut d) };
            assert_eq!((c, d), (3 + 256, Fault::null(0, "x").detail()));
            for len in [0, 1, 3] {
                // SAFETY: invalid lengths are rejected before accessing the arrays.
                let c = unsafe { f(x.as_ptr(), len, out.as_mut_ptr(), 2, &raw mut d) };
                assert_eq!((c, text(&d.field)), (1 + 256, "x".into()));
                // SAFETY: invalid output lengths are rejected before writing the array.
                let c = unsafe { f(x.as_ptr(), 2, out.as_mut_ptr(), len, &raw mut d) };
                assert_eq!((c, text(&d.field)), (1 + 256 * 3, "out".into()));
            }
            assert_eq!(bits(&out), bits(&[9.0; 2]));
        }
        let (mut out, mut d) = ([9.0; 2], Detail::zero());
        let x = [0.5, 1.0];
        // SAFETY: the null output is rejected before dereferencing it.
        let c = unsafe { rm_algebras_dual_powf(x.as_ptr(), 2, 2.0, null_mut(), 2, &raw mut d) };
        assert_eq!((c, d), (3 + 256 * 4, Fault::null(3, "out").detail()));
        // SAFETY: the null output is rejected and a null detail is permitted.
        assert_eq!(unsafe { rm_algebras_dual_powf(x.as_ptr(), 2, 2.0, null_mut(), 2, null_mut()) }, c);
        // SAFETY: the null input is rejected before accessing the output.
        let c = unsafe { rm_algebras_dual_powf(null(), 2, 2.0, out.as_mut_ptr(), 2, &raw mut d) };
        assert_eq!((c, d), (3 + 256, Fault::null(0, "x").detail()));
        assert_eq!(bits(&out), bits(&[9.0; 2]));
    }
    // Given generated inputs, when each new export runs, then it matches the core bit for bit.
    // A row is skipped when it expects an error or has the real signature `0:`.
    fn skip_row(error: &str, sig: &str) -> bool { error != "-" || sig == "0:" }

    // Given each pair of error column and signature, when a row is judged, then it is skipped unless both are usable.
    #[test]
    fn skip_row_truth_table() {
        assert!(!skip_row("-", "1:1"));
        assert!(skip_row("NoValue", "1:1"));
        assert!(skip_row("-", "0:"));
        assert!(skip_row("InvalidInput:a", "0:"));
    }

    fn fixture(name: &str) -> Option<(Vec<i8>, Vec<Vec<f64>>)> {
        let sources = [include_str!("../../tests/fixtures/values.tsv"), include_str!("../../tests/fixtures/exact.tsv"), include_str!("../../tests/data/element_trig.tsv"), include_str!("../../tests/data/zero_divisors.tsv"), include_str!("../../tests/data/split_functions.tsv")];
        sources.iter().flat_map(|s| s.lines()).find_map(|line| {
            let mut cols = line.split('\t');
            if cols.next()? != name { return None; }
            let _case = cols.next()?;
            let sig = cols.next()?;
            let args = cols.next()?;
            if skip_row(cols.next()?, sig) { return None; }
            if name == "two_term_zero_divisors" && sig != "1:1" { return None; }
            let g = match sig.split_once(':') {
                Some((_, v)) => v.split(',').map(|v| v.parse().ok()).collect::<Option<Vec<i8>>>()?,
                None => Vec::new(),
            };
            let a = if args == "-" { Vec::new() } else { args.split('|').map(|v| v.split(';').map(|x| x.parse().ok()).collect()).collect::<Option<Vec<Vec<f64>>>>()? };
            Some((g, a))
        })
    }

    fn new_unary_functions() -> [(&'static str, Unary, Core1); 8] {
        [
            ("exp", rm_algebras_exp, exp_log::exp::<f64>),
            ("ln", rm_algebras_ln, exp_log::ln::<f64>),
            ("sin", rm_algebras_sin, exp_log::sin::<f64>),
            ("cos", rm_algebras_cos, exp_log::cos::<f64>),
            ("sinh", rm_algebras_sinh, exp_log::sinh::<f64>),
            ("cosh", rm_algebras_cosh, exp_log::cosh::<f64>),
            ("left_mul_matrix", rm_algebras_left_mul_matrix, matrix::left_mul_matrix::<f64>),
            ("right_mul_matrix", rm_algebras_right_mul_matrix, matrix::right_mul_matrix::<f64>),
        ]
    }

    fn check_new_error(mut call: impl FnMut(*mut f64, *mut Detail) -> i32, fault: Fault, position: usize) {
        let (mut out, mut d) = ([9.0; 16], Detail::zero());
        assert_eq!(call(out.as_mut_ptr(), &raw mut d), fault.code);
        assert_eq!(d, fault.detail());
        assert_eq!(bits(&out), bits(&[9.0; 16]));
        assert_eq!(call(out.as_mut_ptr(), null_mut()), fault.code);
        assert_eq!(bits(&out), bits(&[9.0; 16]));
        let null_fault = Fault::null(position, "out");
        assert_eq!(call(null_mut(), &raw mut d), null_fault.code);
        assert_eq!(d, null_fault.detail());
        assert_eq!(call(null_mut(), null_mut()), null_fault.code);
    }

    // Given known floats, when `bits` runs, then it returns their exact bit patterns in order.
    #[test]
    fn bits_helper_and_constants() {
        assert_eq!(bits(&[1.0, -0.0, 2.5]), vec![0x3FF0_0000_0000_0000, 0x8000_0000_0000_0000, 0x4004_0000_0000_0000]);
        assert_eq!(bits(&[]), Vec::<u64>::new());
        assert!(B[1] < 0.0 && C[2] < 0.0 && A.iter().all(|v| *v > 0.0));
    }

    // Given a name with no row and a name with rows, when `dual_rows` runs, then only matching rows come back.
    #[test]
    fn dual_rows_selects_by_name() {
        assert_eq!(dual_rows("no_such_function").count(), 0);
        assert!(dual_rows("dual_sin").count() > 0);
    }

    // Given a wrong code or output, when `dual_result` checks it, then it fails.
    #[test]
    #[should_panic(expected = "assertion")]
    fn dual_result_rejects_wrong_success() {
        dual_result(1, [0.0; 2], Detail::zero(), Ok([0.0; 2]), &[]);
    }

    #[test]
    #[should_panic(expected = "assertion")]
    fn dual_result_rejects_wrong_error_code() {
        let e = Error::NoValue { reason: "r" };
        dual_result(0, [9.0; 2], Detail::zero(), Err(e), &[]);
    }

    // Given success with wrong output bits, when dual_result checks it, then it fails.
    #[test]
    #[should_panic(expected = "assertion")]
    fn dual_result_rejects_wrong_success_bits() {
        dual_result(0, [-0.0, 0.0], Detail::zero(), Ok([0.0; 2]), &[]);
    }

    // Given success with stale detail, when dual_result checks it, then it fails.
    #[test]
    #[should_panic(expected = "assertion")]
    fn dual_result_rejects_stale_success_detail() {
        let detail = Detail { set: RM_ALGEBRAS_DETAIL_INDEX, ..Detail::zero() };
        dual_result(0, [0.0; 2], detail, Ok([0.0; 2]), &[]);
    }

    // Given the correct error code but missing text, when dual_result checks it, then it fails.
    #[test]
    #[should_panic(expected = "assertion")]
    fn dual_result_rejects_wrong_error_detail() {
        let e = dual::dual_sqrt(&[-1.0, 1.0]).unwrap_err();
        let fault = fault_of(&e, &[]);
        let detail = Detail { code: fault.code, ..Detail::zero() };
        dual_result(fault.code, [9.0; 2], detail, Err(e), &[]);
    }

    // Given the correct fault but overwritten output, when dual_result checks it, then it fails.
    #[test]
    #[should_panic(expected = "assertion")]
    fn dual_result_rejects_overwritten_error_output() {
        let e = dual::dual_sqrt(&[-1.0, 1.0]).unwrap_err();
        let fault = fault_of(&e, &[]);
        dual_result(fault.code, [0.0; 2], fault.detail(), Err(e), &[]);
    }

    // Given a call that returns the wrong code, when `check_new_error` checks it, then it fails.
    #[test]
    #[should_panic(expected = "assertion")]
    fn check_new_error_rejects_wrong_code() {
        check_new_error(|_, _| 0, Fault::panic(), 0);
    }

    // Given a short buffer, when `copy_text` runs, then the text is cut and a 0 byte ends it.
    #[test]
    fn copy_text_truncation_and_nul() {
        let z = c_char::default();
        let mut d = [z; 4];
        copy_text(&mut d, "abcdef");
        assert_eq!(d, [97, 98, 99, 0]);
        let mut d = [z; 4];
        copy_text(&mut d, "abc");
        assert_eq!(d, [97, 98, 99, 0]);
        let mut d = [z; 4];
        copy_text(&mut d, "ab");
        assert_eq!(d, [97, 98, 0, 0]);
        let mut d = [z; 3];
        copy_text(&mut d, "aé");
        assert_eq!(d, [97, 0, 0]);
        let mut d = [z; 1];
        copy_text(&mut d, "abc");
        assert_eq!(d, [0]);
        copy_text(&mut [], "abc");
    }

    // Given the generated rows, when `fixture` picks a row, then it takes only rows whose 5th column is `-`.
    #[test]
    fn fixture_skips_error_rows() {
        let (_, args) = fixture("sin").unwrap();
        assert!(args.iter().flatten().all(|v| v.abs() < 1.0e300));
    }

    // Given every function name of the generated rows, when `fixture` picks a row, then the row has error `-`.
    #[test]
    fn fixture_never_picks_error_row() {
        let sources = [include_str!("../../tests/fixtures/values.tsv"), include_str!("../../tests/fixtures/exact.tsv"), include_str!("../../tests/data/element_trig.tsv"), include_str!("../../tests/data/zero_divisors.tsv"), include_str!("../../tests/data/split_functions.tsv")];
        let mut seen = 0;
        for line in sources.iter().flat_map(|s| s.lines()).filter(|l| !l.starts_with('#')) {
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() < 5 || cols[4] == "-" || cols[0] == "function" || cols[2] == "0:" {
                continue;
            }
            let Some(args) = (if cols[3] == "-" { Some(Vec::new()) } else { cols[3].split('|').map(|v| v.split(';').map(|x| x.parse().ok()).collect()).collect::<Option<Vec<Vec<f64>>>>() }) else {
                continue;
            };
            seen += 1;
            if let Some((_, got)) = fixture(cols[0]) {
                assert_ne!(bits(&got.concat()), bits(&args.concat()), "{line}");
            }
        }
        assert!(seen > 0);
    }

    // Given real and non-real generated rows, when fixture selects mul, then it skips the real signature.
    #[test]
    fn fixture_skips_real_signature() {
        let (gammas, args) = fixture("mul").unwrap();
        assert_ne!(gammas.len(), 0);
        let sig = Signature::new(&gammas).unwrap();
        assert_eq!(args.first().unwrap().len(), sig.dim());
    }

    // Given the detail's exact text capacities, when a fault is copied, then the final bytes are NUL.
    #[test]
    fn detail_text_uses_full_capacity_and_preserves_utf8() {
        let fault = Fault { code: 1, field: "abcdefghijklmnopqrstuvwxyz0123456789", reason: Box::leak("é".repeat(70).into_boxed_str()) };
        let detail = fault.detail();
        assert_eq!(text(&detail.field), "abcdefghijklmnopqrstuvwxyz01234");
        assert_eq!(detail.field.last(), Some(&0));
        assert_eq!(text(&detail.reason), "é".repeat(63));
        assert_eq!(detail.reason.get(126..), Some([0, 0].as_slice()));
        let exact = Fault { code: 1, field: "abcdefghijklmnopqrstuvwxyz01234", reason: Box::leak("x".repeat(127).into_boxed_str()) }.detail();
        assert_eq!(text(&exact.field).len(), 31);
        assert_eq!(text(&exact.reason), "x".repeat(127));
        assert_eq!(exact.reason.last(), Some(&0));
    }

    #[test]
    fn exp_matrix_fixture_bits_and_errors() {
        for (name, f, core) in new_unary_functions() {
            let (g, args) = fixture(name).unwrap();
            let a = args.first().unwrap();
            let sig = Signature::new(&g).unwrap();
            let n = if name.ends_with("matrix") { sig.dim() * sig.dim() } else { sig.dim() };
            let (mut out, mut want) = (vec![9.0; n + 1], vec![9.0; n + 1]);
            core(&sig, a, &mut want).unwrap();
            let mut d = Detail { code: 7, ..Detail::zero() };
            // SAFETY: all buffers are valid for the specified lengths.
            let code = unsafe { f(g.as_ptr(), g.len(), a.as_ptr(), a.len(), out.as_mut_ptr(), out.len(), &raw mut d) };
            assert_eq!((code, bits(&out), d), (0, bits(&want), Detail::zero()));
            let bad = [f64::NAN];
            let fault = Fault { code: 1 + 256 * 3, field: "a", reason: "a coefficient is NaN or infinite" };
            // SAFETY: buffers are valid; null output and detail pointers are permitted.
            check_new_error(|o, d| unsafe { f(g.as_ptr(), 0, bad.as_ptr(), 1, o, 16, d) }, fault, 4);
        }
    }

    #[test]
    fn element_powf_fixture_bits_and_errors() {
        let (g, args) = fixture("powf").unwrap();
        let a = args.first().unwrap();
        let p = *args.get(1).unwrap().first().unwrap();
        let sig = Signature::new(&g).unwrap();
        let (mut out, mut want) = (vec![9.0; sig.dim() + 1], vec![9.0; sig.dim() + 1]);
        exp_log::powf(&sig, a, p, &mut want).unwrap();
        let mut d = Detail::zero();
        // SAFETY: all pointers are valid for their supplied lengths.
        let c = unsafe { rm_algebras_powf(g.as_ptr(), g.len(), a.as_ptr(), a.len(), p, out.as_mut_ptr(), out.len(), &raw mut d) };
        assert_eq!((c, bits(&out), d), (0, bits(&want), Detail::zero()));
        let fault = Fault { code: 1 + 256 * 5, field: "p", reason: "must be finite" };
        // SAFETY: buffers are valid; null output and detail pointers are permitted.
        check_new_error(|o, d| unsafe { rm_algebras_powf(g.as_ptr(), g.len(), a.as_ptr(), a.len(), f64::NAN, o, 16, d) }, fault, 5);
    }

    #[test]
    fn cross7_fixture_bits_and_errors() {
        let (_, args) = fixture("cross7").unwrap();
        let u: [f64; 7] = args.first().unwrap().as_slice().try_into().unwrap();
        let v: [f64; 7] = args.get(1).unwrap().as_slice().try_into().unwrap();
        let want = matrix::cross7(&u, &v).unwrap();
        let (mut out, mut d) = ([9.0; 7], Detail::zero());
        // SAFETY: each pointer is valid for seven coefficients or one detail.
        let c = unsafe { rm_algebras_cross7(u.as_ptr(), v.as_ptr(), out.as_mut_ptr(), &raw mut d) };
        assert_eq!((c, bits(&out), d), (0, bits(&want), Detail::zero()));
        let bad = [f64::NAN; 7];
        let fault = Fault { code: 1 + 256, field: "u", reason: "a coefficient is NaN or infinite" };
        // SAFETY: arrays are valid for seven coefficients; null pointers are permitted.
        check_new_error(|o, d| unsafe { rm_algebras_cross7(bad.as_ptr(), v.as_ptr(), o, d) }, fault, 2);
    }

    #[test]
    fn zero_divisor_exports_match_core_and_errors() {
        let (g, args) = fixture("is_zero_divisor_pair").unwrap();
        let (a, b) = (args.first().unwrap(), args.get(1).unwrap());
        let sig = Signature::new(&g).unwrap();
        let want = i32::from(matrix::is_zero_divisor_pair(&sig, a, b).unwrap());
        let (mut out, mut d) = (99, Detail::zero());
        // SAFETY: input slices and output pointers are valid for the supplied lengths.
        let c = unsafe { rm_algebras_is_zero_divisor_pair(g.as_ptr(), g.len(), a.as_ptr(), a.len(), b.as_ptr(), b.len(), &raw mut out, &raw mut d) };
        assert_eq!((c, out, d), (0, want, Detail::zero()));
        for detail in [&raw mut d, null_mut()] {
            out = 99;
            // SAFETY: invalid input length is checked; other buffers are valid.
            let c = unsafe { rm_algebras_is_zero_divisor_pair(g.as_ptr(), g.len(), a.as_ptr(), 0, b.as_ptr(), b.len(), &raw mut out, detail) };
            assert_eq!((c, out), (1 + 256 * 3, 99));
            // SAFETY: a null output is rejected before reading any inputs.
            assert_eq!(unsafe { rm_algebras_is_zero_divisor_pair(g.as_ptr(), g.len(), a.as_ptr(), a.len(), b.as_ptr(), b.len(), null_mut(), detail) }, 3 + 256 * 7);
        }
        let fault = Fault { code: 1 + 256 * 3, field: "a", reason: "the length must be the dimension of the signature" };
        // SAFETY: invalid input length is checked; remaining pointers are valid.
        let _ = unsafe { rm_algebras_is_zero_divisor_pair(g.as_ptr(), g.len(), a.as_ptr(), 0, b.as_ptr(), b.len(), &raw mut out, &raw mut d) };
        assert_eq!(d, fault.detail());
        let (mut pairs, mut expected) = ([[99_i8; 6]; 4], [[99_i8; 6]; 4]);
        let (g, _) = fixture("two_term_zero_divisors").unwrap();
        let total = matrix::two_term_zero_divisors(&Signature::SPLIT_COMPLEX, &mut expected);
        let mut count = 99;
        // SAFETY: buffers are valid for the supplied lengths and writes.
        let c = unsafe { rm_algebras_two_term_zero_divisors(g.as_ptr(), 1, pairs.as_mut_ptr(), 4, &raw mut count, &raw mut d) };
        assert_eq!((c, pairs, count, d), (0, expected, total, Detail::zero()));
        for detail in [&raw mut d, null_mut()] {
            // SAFETY: a null output is rejected before any writes.
            assert_eq!(unsafe { rm_algebras_two_term_zero_divisors(g.as_ptr(), 1, null_mut(), 0, &raw mut count, detail) }, 3 + 256 * 3);
            // SAFETY: a null count output is rejected before any writes.
            assert_eq!(unsafe { rm_algebras_two_term_zero_divisors(g.as_ptr(), 1, pairs.as_mut_ptr(), 4, null_mut(), detail) }, 3 + 256 * 5);
        }
    }

    #[test]
    fn element_overflow_preserves_output_and_short_buffers_fail() {
        let g = [0_i8];
        let a = [1.0, f64::MAX];
        let functions: [(Unary, Core1); 2] = [(rm_algebras_exp, exp_log::exp::<f64>), (rm_algebras_sinh, exp_log::sinh::<f64>)];
        for (f, core) in functions {
            let mut scratch = [9.0; 2];
            let e = core(&Signature::DUAL, &a, &mut scratch).unwrap_err();
            let fault = fault_of(&e, &[]);
            assert_eq!(fault.code, RM_ALGEBRAS_NO_VALUE);
            // SAFETY: the inputs and outputs are valid; null pointers are permitted.
            check_new_error(|o, d| unsafe { f(g.as_ptr(), 1, a.as_ptr(), 2, o, 16, d) }, fault, 4);
        }
        for (name, f, _) in new_unary_functions() {
            let (g, args) = fixture(name).unwrap();
            let a = args.first().unwrap();
            let (mut out, mut d) = ([9.0; 16], Detail::zero());
            // SAFETY: an empty output slice is valid and rejected by the core.
            let c = unsafe { f(g.as_ptr(), g.len(), a.as_ptr(), a.len(), out.as_mut_ptr(), 0, &raw mut d) };
            let fault = Fault { code: 1 + 256 * 5, field: "out", reason: "must hold at least the dimension of the signature" };
            assert_eq!((c, d, bits(&out)), (fault.code, fault.detail(), bits(&[9.0; 16])));
            // SAFETY: the null input is rejected before any read or write.
            let c = unsafe { f(g.as_ptr(), g.len(), null(), 0, out.as_mut_ptr(), 16, &raw mut d) };
            assert_eq!((c, d), (3 + 256 * 3, Fault::null(2, "a").detail()));
        }
    }

    #[test]
    fn enumeration_truncation_empty_capacity_and_signature_error() {
        let (g, _) = fixture("two_term_zero_divisors").unwrap();
        let mut pairs = [[99_i8; 6]; 4];
        let sig = Signature::new(&g).unwrap();
        let total = matrix::two_term_zero_divisors(&sig, &mut pairs);
        assert!(total > 1);
        for len in [0, 1, 4] {
            let mut out = [[99_i8; 6]; 4];
            let mut expected = out;
            matrix::two_term_zero_divisors(&sig, expected.get_mut(..len).unwrap());
            let (mut count, mut d) = (99, Detail::zero());
            // SAFETY: the output array has at least len slots; all other pointers are valid.
            let c = unsafe { rm_algebras_two_term_zero_divisors(g.as_ptr(), g.len(), out.as_mut_ptr(), len, &raw mut count, &raw mut d) };
            assert_eq!((c, out, count, d), (0, expected, total, Detail::zero()));
        }
        let bad = [2_i8];
        let e = Signature::new(&bad).unwrap_err();
        let fault = fault_of(&e, &[&["sig", "gammas"]]);
        let (mut out, mut count, mut d) = ([[99_i8; 6]; 4], 99, Detail::zero());
        for detail in [&raw mut d, null_mut()] {
            // SAFETY: all buffers are valid; invalid signatures are rejected before writes.
            let c = unsafe { rm_algebras_two_term_zero_divisors(bad.as_ptr(), 1, out.as_mut_ptr(), 4, &raw mut count, detail) };
            assert_eq!((c, out, count), (fault.code, [[99_i8; 6]; 4], 99));
        }
        assert_eq!(d, fault.detail());
        for (position, field) in [(2, "out"), (4, "out_count")] {
            // SAFETY: null outputs are rejected before any writes; other pointers are valid.
            let c = unsafe { rm_algebras_two_term_zero_divisors(g.as_ptr(), g.len(), if position == 2 { null_mut() } else { out.as_mut_ptr() }, 4, if position == 4 { null_mut() } else { &raw mut count }, &raw mut d) };
            let fault = Fault::null(position, field);
            assert_eq!((c, d, out, count), (fault.code, fault.detail(), [[99_i8; 6]; 4], 99));
        }
    }

    // Given fixture inputs, when each array export runs, then it matches the core bit for bit.
    type Arr = unsafe extern "C" fn(*const f64, *mut f64, *mut Detail) -> i32;

    // A macro, so that the `unwrap` calls sit in the `#[test]` function that clippy allows them in.
    macro_rules! check_arr {
        ($name:literal, $param:literal, $f:path, $core:path, $n:literal) => {{
            let f: Arr = $f;
            let (_, args) = fixture($name).unwrap();
            let a: [f64; $n] = args.first().unwrap().as_slice().try_into().unwrap();
            let want = $core(&a).unwrap();
            let (mut out, mut d) = ([9.0; $n], Detail { code: 7, ..Detail::zero() });
            // SAFETY: the input and output hold the documented doubles; the detail is valid.
            let c = unsafe { f(a.as_ptr(), out.as_mut_ptr(), &raw mut d) };
            assert_eq!((c, bits(&out), d), (0, bits(&want), Detail::zero()), $name);
            let bad = [f64::NAN; $n];
            let fault = fault_of(&$core(&bad).unwrap_err(), &[&[$param], &["out"]]);
            assert_eq!(fault.code, 1 + 256, "{}", $name);
            assert_eq!(text(&fault.detail().field), $param);
            // SAFETY: the buffers are valid; null output and detail pointers are permitted.
            check_new_error(|o, d| unsafe { f(bad.as_ptr(), o, d) }, fault, 1);
            // SAFETY: the null input is rejected before any read or write.
            let c = unsafe { f(null(), out.as_mut_ptr(), &raw mut d) };
            assert_eq!((c, d), (3 + 256, Fault::null(0, $param).detail()));
        }};
    }

    #[test]
    fn split_complex_exports_match_core_and_errors() {
        use split_complex as s;
        check_arr!("split_polar", "z", rm_algebras_split_polar, s::split_polar::<f64>, 2);
        check_arr!("to_null_basis", "z", rm_algebras_to_null_basis, s::to_null_basis::<f64>, 2);
        check_arr!("from_null_basis", "p", rm_algebras_from_null_basis, s::from_null_basis::<f64>, 2);
    }

    #[test]
    fn split_functions_export_match_core_and_errors() {
        use split_complex as s;
        check_arr!("split_sqrt", "z", rm_algebras_split_sqrt, s::split_sqrt::<f64>, 2);
        check_arr!("split_sin", "z", rm_algebras_split_sin, s::split_sin::<f64>, 2);
        check_arr!("split_cos", "z", rm_algebras_split_cos, s::split_cos::<f64>, 2);
    }

    #[test]
    fn split_from_polar_export_matches_core_and_errors() {
        use split_complex as s;
        let (_, args) = fixture("split_from_polar").unwrap();
        let (rho, phi) = (*args.first().unwrap().first().unwrap(), *args.get(1).unwrap().first().unwrap());
        let want = s::split_from_polar(rho, phi).unwrap();
        let (mut out, mut d) = ([9.0; 2], Detail { code: 7, ..Detail::zero() });
        // SAFETY: the output holds two doubles; the detail is valid.
        let c = unsafe { rm_algebras_split_from_polar(rho, phi, out.as_mut_ptr(), &raw mut d) };
        assert_eq!((c, bits(&out), d), (0, bits(&want), Detail::zero()));
        let fault = fault_of(&s::split_from_polar(-1.0, 0.5).unwrap_err(), &[&["rho"], &["phi"], &["out"]]);
        assert_eq!(fault.code, 1 + 256);
        // SAFETY: the buffers are valid; null output and detail pointers are permitted.
        check_new_error(|o, d| unsafe { rm_algebras_split_from_polar(-1.0, 0.5, o, d) }, fault, 2);
    }

    #[test]
    fn split_quaternion_exports_match_core_and_errors() {
        use split_quaternion as s;
        check_arr!("split_quaternion_to_matrix", "q", rm_algebras_split_quaternion_to_matrix, s::split_quaternion_to_matrix::<f64>, 4);
        check_arr!("split_quaternion_from_matrix", "m", rm_algebras_split_quaternion_from_matrix, s::split_quaternion_from_matrix::<f64>, 4);
        let (_, args) = fixture("split_quaternion_kind").unwrap();
        let q: [f64; 4] = args.first().unwrap().as_slice().try_into().unwrap();
        let (mut out, mut d) = (99_i8, Detail { code: 7, ..Detail::zero() });
        // SAFETY: the input holds four doubles; the output and detail are valid.
        let c = unsafe { rm_algebras_split_quaternion_kind(q.as_ptr(), &raw mut out, &raw mut d) };
        assert_eq!((c, out, d), (0, s::split_quaternion_kind(&q).unwrap(), Detail::zero()));
        let bad = [f64::NAN; 4];
        let fault = fault_of(&s::split_quaternion_kind(&bad).unwrap_err(), &[&["q"], &["out"]]);
        out = 99;
        // SAFETY: the input is valid; a null detail is permitted.
        assert_eq!(unsafe { rm_algebras_split_quaternion_kind(bad.as_ptr(), &raw mut out, &raw mut d) }, fault.code);
        assert_eq!((d, out), (fault.detail(), 99));
        // SAFETY: a null detail is permitted.
        assert_eq!(unsafe { rm_algebras_split_quaternion_kind(bad.as_ptr(), &raw mut out, null_mut()) }, fault.code);
        // SAFETY: a null output is rejected before any write.
        let c = unsafe { rm_algebras_split_quaternion_kind(q.as_ptr(), null_mut(), &raw mut d) };
        assert_eq!((c, d), (3 + 256 * 2, Fault::null(1, "out").detail()));
        // SAFETY: a null output and a null detail are both permitted.
        assert_eq!(unsafe { rm_algebras_split_quaternion_kind(q.as_ptr(), null_mut(), null_mut()) }, c);
        // SAFETY: a null input is rejected before any read.
        assert_eq!(unsafe { rm_algebras_split_quaternion_kind(null(), &raw mut out, null_mut()) }, 3 + 256);
        assert_eq!(out, 99);
    }

    type Prop = unsafe extern "C" fn(*const i8, usize, *mut i32, *mut Detail) -> i32;

    #[test]
    fn property_exports_match_core_and_errors() {
        use ricemath_algebras::properties as p;
        type Row = (&'static str, Prop, fn(&Signature) -> bool);
        let all: [Row; 5] = [
            ("is_commutative", rm_algebras_is_commutative, p::is_commutative),
            ("is_associative", rm_algebras_is_associative, p::is_associative),
            ("is_alternative", rm_algebras_is_alternative, p::is_alternative),
            ("is_flexible", rm_algebras_is_flexible, p::is_flexible),
            ("is_composition", rm_algebras_is_composition, p::is_composition),
        ];
        for (name, f, core) in all {
            let (g, _) = fixture(name).unwrap();
            let want = i32::from(core(&Signature::new(&g).unwrap()));
            let (mut out, mut d) = (99, Detail { code: 7, ..Detail::zero() });
            // SAFETY: the signature, output and detail are valid.
            let c = unsafe { f(g.as_ptr(), g.len(), &raw mut out, &raw mut d) };
            assert_eq!((c, out, d), (0, want, Detail::zero()), "{name}");
            let bad = [5_i8];
            let fault = fault_of(&Signature::new(&bad).unwrap_err(), &[&["sig", "gammas"]]);
            for detail in [&raw mut d, null_mut()] {
                out = 99;
                // SAFETY: an invalid signature is rejected before any write.
                assert_eq!(unsafe { f(bad.as_ptr(), 1, &raw mut out, detail) }, fault.code);
                assert_eq!(out, 99);
                // SAFETY: a null output is rejected.
                assert_eq!(unsafe { f(g.as_ptr(), g.len(), null_mut(), detail) }, 3 + 256 * 3);
            }
            // SAFETY: the invalid signature is rejected; the detail is valid.
            let _ = unsafe { f(bad.as_ptr(), 1, &raw mut out, &raw mut d) };
            assert_eq!(d, fault.detail());
            // SAFETY: a null output is rejected; the detail is valid.
            let _ = unsafe { f(g.as_ptr(), g.len(), null_mut(), &raw mut d) };
            assert_eq!(d, Fault::null(2, "out").detail());
            // SAFETY: a null signature is rejected before any read.
            let c = unsafe { f(null(), 0, &raw mut out, &raw mut d) };
            assert_eq!((c, d), (3 + 256, Fault::null(0, "sig").detail()));
        }
    }
}

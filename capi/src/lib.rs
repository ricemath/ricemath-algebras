//! The C library of `ricemath-algebras`: stateless error codes, the caller-owned error detail
//! struct and the exported `rm_algebras_*` functions.
//!
//! A return code is 0 for success, else `kind + 256 * (position + 1)`; the position is the
//! 0-based place of the faulty argument in the C parameter list. The optional last argument
//! `detail` (null allowed) receives the details. The library keeps no state.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::{CStr, c_char};
use ricemath_algebras::{Error, Signature, cd};

#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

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
    const fn zero() -> Self {
        Self {
            code: 0,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        }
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
    fn null(position: usize, name: &'static str) -> Self {
        Self {
            code: make_code(RM_ALGEBRAS_NULL_POINTER, Some(position)),
            field: name,
            reason: "the pointer is null",
        }
    }

    fn panic() -> Self {
        Self {
            code: RM_ALGEBRAS_PANIC,
            field: "",
            reason: "the library had an internal error",
        }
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
    match position {
        Some(p) => kind.saturating_add(
            256_i32.saturating_mul(i32::try_from(p).unwrap_or(0).saturating_add(1)),
        ),
        None => kind,
    }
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

/// Writes one output, once; the caller has checked that `out` is not null.
///
/// # Safety
/// `out` must be valid for a write of `T`.
unsafe fn put<T>(out: *mut T, value: T) {
    // SAFETY: the caller guarantees that `out` is valid for a write.
    unsafe { out.write(value) }
}

/// A slice of a checked pointer; an empty slice for length 0.
///
/// # Safety
/// `p` must be valid for `n` reads of `T`.
unsafe fn slice<'a, T>(p: *const T, n: usize) -> &'a [T] {
    // SAFETY: the caller guarantees that `p` is valid for `n` reads.
    unsafe { core::slice::from_raw_parts(p, n) }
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

macro_rules! abi {
    (in_i8s) => { *const i8 };
    (len) => { usize };
    (index) => { usize };
    (out_i8) => { *mut i8 };
    (out_usize) => { *mut usize };
}

macro_rules! null {
    (in_i8s, $v:expr) => {
        $v.is_null()
    };
    (len, $v:expr) => {
        false
    };
    (index, $v:expr) => {
        false
    };
    (out_i8, $v:expr) => {
        $v.is_null()
    };
    (out_usize, $v:expr) => {
        $v.is_null()
    };
}

macro_rules! names {
    (gammas_len) => {
        &["gammas"]
    };
    ($p:ident) => {
        &[stringify!($p)]
    };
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
        let g = unsafe { slice(gammas, gammas_len) };
        let sig = Signature::new(g)?;
        let (s, k) = cd::basis_product(&sig, i, j)?;
        // SAFETY: `out_sign` is not null and valid for one write (the caller's promise).
        unsafe { put(out_sign, s) };
        // SAFETY: `out_index` is not null and valid for one write (the caller's promise).
        unsafe { put(out_index, k) };
        Ok(())
    }
);

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use core::ptr::null_mut;

    fn text(a: &[c_char]) -> String {
        let bytes: Vec<u8> = a
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| c.to_ne_bytes()[0])
            .collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    fn call(g: &[i8], i: usize, j: usize, d: *mut RmAlgebrasErrorDetail) -> (i32, i8, usize) {
        let (mut s, mut k) = (99_i8, 99_usize);
        // SAFETY: all pointers are valid for the lengths given.
        let code = unsafe {
            rm_algebras_basis_product(g.as_ptr(), g.len(), i, j, &raw mut s, &raw mut k, d)
        };
        (code, s, k)
    }

    #[test]
    fn layout() {
        assert_eq!(size_of::<RmAlgebrasErrorDetail>(), 208);
        assert_eq!(offset_of!(RmAlgebrasErrorDetail, code), 0);
        assert_eq!(offset_of!(RmAlgebrasErrorDetail, set), 4);
        assert_eq!(offset_of!(RmAlgebrasErrorDetail, expected), 8);
        assert_eq!(offset_of!(RmAlgebrasErrorDetail, found), 16);
        assert_eq!(offset_of!(RmAlgebrasErrorDetail, index), 24);
        assert_eq!(offset_of!(RmAlgebrasErrorDetail, expected_value), 32);
        assert_eq!(offset_of!(RmAlgebrasErrorDetail, found_value), 40);
        assert_eq!(offset_of!(RmAlgebrasErrorDetail, field), 48);
        assert_eq!(offset_of!(RmAlgebrasErrorDetail, reason), 80);
    }

    #[test]
    fn basis_product_matches_core() {
        let sig = Signature::QUATERNION;
        for (i, j) in [(2, 1), (1, 2), (3, 3), (0, 2)] {
            let (s, k) = cd::basis_product(&sig, i, j).unwrap();
            let mut d = RmAlgebrasErrorDetail::zero();
            d.code = 7;
            assert_eq!(call(&[-1, -1], i, j, &raw mut d), (0, s, k));
            assert_eq!(d, RmAlgebrasErrorDetail::zero());
        }
    }

    #[test]
    fn invalid_input_codes_and_detail() {
        let mut d = RmAlgebrasErrorDetail::zero();
        assert_eq!(call(&[-1, -1], 4, 0, &raw mut d), (1 + 256 * 3, 99, 99));
        assert_eq!(d.code, 1 + 256 * 3);
        assert_eq!(text(&d.field), "i");
        assert_eq!(
            text(&d.reason),
            "must be below the dimension of the signature"
        );
        assert_eq!(call(&[-1, -1], 0, 4, &raw mut d).0, 1 + 256 * 4);
        assert_eq!(call(&[5], 0, 0, &raw mut d).0, 1 + 256);
        assert_eq!(text(&d.field), "gammas");
        assert_eq!(call(&[5], 0, 0, null_mut()).0, 1 + 256);
    }

    #[test]
    fn null_pointers() {
        let mut d = RmAlgebrasErrorDetail::zero();
        let (mut s, mut k) = (99_i8, 99_usize);
        // SAFETY: a null output is allowed and answered with a code; the others are valid.
        let code = unsafe {
            rm_algebras_basis_product([0_i8].as_ptr(), 1, 0, 0, &raw mut s, null_mut(), &raw mut d)
        };
        assert_eq!(code, 3 + 256 * 6);
        assert_eq!(text(&d.field), "out_index");
        assert_eq!(text(&d.reason), "the pointer is null");
        assert_eq!(s, 99);
        // SAFETY: a null detail is allowed; the null input is answered with a code.
        let code = unsafe {
            rm_algebras_basis_product(
                core::ptr::null(),
                0,
                0,
                0,
                &raw mut s,
                &raw mut k,
                null_mut(),
            )
        };
        assert_eq!(code, 3 + 256);
        assert_eq!((s, k), (99, 99));
    }

    #[test]
    fn fixed_functions_and_texts() {
        assert_eq!(rm_algebras_error_kind(3 + 256 * 5), 3);
        // SAFETY: the function returns a static text that ends with 0.
        let name = unsafe { CStr::from_ptr(rm_algebras_error_kind_name(2)) };
        assert_eq!(name.to_str().unwrap(), "no_value");
        // SAFETY: as above.
        let name = unsafe { CStr::from_ptr(rm_algebras_error_kind_name(200)) };
        assert_eq!(name.to_str().unwrap(), "unknown");
        // SAFETY: as above.
        let v = unsafe { CStr::from_ptr(rm_algebras_version()) };
        assert_eq!(v.to_str().unwrap(), ricemath_algebras::VERSION);
        let long = Fault {
            code: 1,
            field: "é",
            reason: "ééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééé",
        };
        let d = long.detail();
        assert_eq!(d.reason.get(127), Some(&0));
        assert!(text(&d.reason).len() <= 127);
        assert_eq!(
            text(&Fault::panic().detail().reason),
            "the library had an internal error"
        );
        let nv = Error::NoValue { reason: "r" };
        assert_eq!(error_code(&nv, &[]), 2);
    }
}

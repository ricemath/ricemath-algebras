//! Tests of the error-kind helpers as a C caller sees them.

use core::ffi::{CStr, c_char};
use ricemath_algebras_capi::{
    RM_ALGEBRAS_INVALID_INPUT, RM_ALGEBRAS_NO_VALUE, RM_ALGEBRAS_NULL_POINTER, RM_ALGEBRAS_OK,
    RM_ALGEBRAS_PANIC, RM_ALGEBRAS_UNKNOWN_ERROR, rm_algebras_error_kind,
    rm_algebras_error_kind_name,
};

fn name(code: i32) -> String {
    let p: *const c_char = rm_algebras_error_kind_name(code);
    // SAFETY: the function returns a static text that ends with a 0 byte.
    unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
}

const KINDS: [(i32, i32, &str); 6] = [
    (RM_ALGEBRAS_OK, 0, "ok"),
    (RM_ALGEBRAS_INVALID_INPUT, 1, "invalid_input"),
    (RM_ALGEBRAS_NO_VALUE, 2, "no_value"),
    (RM_ALGEBRAS_NULL_POINTER, 3, "null_pointer"),
    (RM_ALGEBRAS_PANIC, 4, "panic"),
    (RM_ALGEBRAS_UNKNOWN_ERROR, 5, "unknown_error"),
];

// Given each kind code, when the kind name is read, then it is the exact string.
#[test]
fn every_kind_has_its_exact_name() {
    for (code, number, text) in KINDS {
        assert_eq!(code, number);
        assert_eq!(name(code), text);
        assert_eq!(rm_algebras_error_kind(code), number);
    }
}

// Given a code with a parameter position, when the kind and name are read, then only `code & 255` counts.
#[test]
fn position_bits_do_not_change_kind_or_name() {
    for (kind, _, text) in KINDS {
        for position in [1, 2, 7, 1000] {
            let code = kind + 256 * position;
            assert_eq!(rm_algebras_error_kind(code), kind);
            assert_eq!(name(code), text);
        }
    }
}

// Given an unknown kind, when the name is read, then it is `unknown`.
#[test]
fn unknown_kinds_are_named_unknown() {
    for code in [6, 7, 100, 255, 6 + 256 * 3, -1] {
        assert_eq!(name(code), "unknown");
    }
    assert_eq!(rm_algebras_error_kind(-1), 255);
    assert_eq!(rm_algebras_error_kind(256), 0);
}

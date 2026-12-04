//! Tests of the error-kind helpers as a C caller sees them.

use core::ffi::{CStr, c_char};
use core::ptr::{null, null_mut};
use ricemath_algebras::{Error, dual};
use ricemath_algebras_capi::{
    RM_ALGEBRAS_INVALID_INPUT, RM_ALGEBRAS_NO_VALUE, RM_ALGEBRAS_NULL_POINTER, RM_ALGEBRAS_OK,
    RM_ALGEBRAS_PANIC, RM_ALGEBRAS_UNKNOWN_ERROR, RmAlgebrasErrorDetail, rm_algebras_dual_sqrt,
    rm_algebras_error_kind, rm_algebras_error_kind_name,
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

// Given every low byte and signed position bits, when decoded, then only the low byte selects the name.
#[test]
fn every_low_byte_ignores_all_high_bits() {
    for kind in 0..=255 {
        let expected = KINDS
            .iter()
            .find_map(|(number, _, text)| (*number == kind).then_some(*text))
            .unwrap_or("unknown");
        for high in [0, 256, 65_536, i32::MIN, i32::MAX & !255] {
            let code = high | kind;
            assert_eq!(rm_algebras_error_kind(code), kind);
            assert_eq!(name(code), expected);
        }
    }
}

fn dirty_detail() -> RmAlgebrasErrorDetail {
    RmAlgebrasErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: 7,
        found: 8,
        index: 9,
        expected_value: -1.0,
        found_value: -2.0,
        field: [1; 32],
        reason: [1; 128],
    }
}

fn assert_text(actual: &[c_char], expected: &str) {
    let bytes: Vec<u8> = actual.iter().map(|c| c.to_ne_bytes()[0]).collect();
    assert_eq!(bytes.get(..expected.len()), Some(expected.as_bytes()));
    assert!(bytes.iter().skip(expected.len()).all(|b| *b == 0));
}

fn assert_detail(detail: &RmAlgebrasErrorDetail, code: i32, field: &str, reason: &str) {
    assert_eq!(detail.code, code);
    assert_eq!(detail.set, 0);
    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
    assert_eq!(detail.expected_value.to_bits(), 0);
    assert_eq!(detail.found_value.to_bits(), 0);
    assert_text(&detail.field, field);
    assert_text(&detail.reason, reason);
}

// Given boundary inputs, when the export fails, then code, detail and output match the core contract.
#[test]
fn dual_boundaries_report_exact_codes_and_core_details() {
    for x in [[0.0, 1.0], [-1.0, 1.0], [f64::NAN, 1.0]] {
        for x_len in 0..=2 {
            for out_len in 0..=2 {
                // The C wrapper checks lengths before calling the core's fixed-array API.
                let error = if x_len != 2 {
                    Error::InvalidInput {
                        name: "x",
                        reason: "must contain exactly two coefficients",
                    }
                } else if out_len != 2 {
                    Error::InvalidInput {
                        name: "out",
                        reason: "must contain exactly two coefficients",
                    }
                } else {
                    dual::dual_sqrt(&x).unwrap_err()
                };
                let (code, field, reason, kind_name) = match error {
                    Error::InvalidInput { name, reason } => {
                        let position = if name == "x" { 0 } else { 2 };
                        (1 + 256 * (position + 1), name, reason, "invalid_input")
                    }
                    Error::NoValue { reason } => (2, "", reason, "no_value"),
                    other => panic!("unexpected core error: {other}"),
                };
                let mut output = [9.0; 2];
                let mut detail = dirty_detail();
                // SAFETY: inputs and outputs are valid for their stated lengths; detail is writable.
                let actual = unsafe {
                    rm_algebras_dual_sqrt(
                        x.as_ptr(),
                        x_len,
                        output.as_mut_ptr(),
                        out_len,
                        &raw mut detail,
                    )
                };
                assert_eq!(actual, code);
                assert_eq!(rm_algebras_error_kind(actual), code & 255);
                assert_eq!(name(actual), kind_name);
                assert_detail(&detail, code, field, reason);
                assert_eq!(output.map(f64::to_bits), [9.0_f64.to_bits(); 2]);
            }
        }
    }
}

// Given exact output capacity, when sqrt succeeds, then core bits are returned and all detail fields clear.
#[test]
fn dual_exact_capacity_matches_core_and_clears_detail() {
    let x = [4.0, 1.0];
    let expected = dual::dual_sqrt(&x).unwrap();
    let mut output = [9.0; 3];
    let mut detail = dirty_detail();
    for detail_ptr in [&raw mut detail, null_mut()] {
        // SAFETY: x has two readable elements, output has capacity two plus a sentinel; detail is valid or null.
        let code =
            unsafe { rm_algebras_dual_sqrt(x.as_ptr(), 2, output.as_mut_ptr(), 2, detail_ptr) };
        assert_eq!(code, 0);
        assert_eq!(name(code), "ok");
        assert_eq!(
            output
                .iter()
                .take(2)
                .map(|v| v.to_bits())
                .collect::<Vec<_>>(),
            expected.map(f64::to_bits)
        );
        assert_eq!(output.last().map(|v| v.to_bits()), Some(9.0_f64.to_bits()));
    }
    assert_detail(&detail, 0, "", "");
}

// Given null pointers, when the export runs, then the first null argument determines code and field.
#[test]
fn dual_nulls_have_exact_argument_positions() {
    let x = [4.0, 1.0];
    let mut output = [9.0; 2];
    for null_input in [true, false] {
        let mut detail = dirty_detail();
        let input = if null_input { null() } else { x.as_ptr() };
        let code = if null_input { 259 } else { 771 };
        // SAFETY: null pointers are rejected; the non-null input points to two readable elements.
        let actual = unsafe { rm_algebras_dual_sqrt(input, 2, null_mut(), 2, &raw mut detail) };
        assert_eq!(actual, code);
        assert_eq!(rm_algebras_error_kind(actual), 3);
        assert_eq!(name(actual), "null_pointer");
        assert_detail(
            &detail,
            code,
            if null_input { "x" } else { "out" },
            "the pointer is null",
        );
    }
    // SAFETY: null input is rejected before output is written, and null detail is allowed.
    let code = unsafe { rm_algebras_dual_sqrt(null(), 0, output.as_mut_ptr(), 0, null_mut()) };
    assert_eq!(code, 259);
    assert_eq!(output.map(f64::to_bits), [9.0_f64.to_bits(); 2]);
}

// Given excess capacity, when a dual length exceeds two, then it is rejected without writing output.
#[test]
fn dual_oversized_lengths_preserve_output_and_report_position() {
    let x = [4.0, 1.0, 0.0];
    for (x_len, out_len, code, field) in [(3, 2, 257, "x"), (2, 3, 769, "out"), (3, 3, 257, "x")] {
        let mut output = [9.0; 3];
        let mut detail = dirty_detail();
        // SAFETY: both arrays hold three elements; detail is writable and lengths fit the arrays.
        let actual = unsafe {
            rm_algebras_dual_sqrt(
                x.as_ptr(),
                x_len,
                output.as_mut_ptr(),
                out_len,
                &raw mut detail,
            )
        };
        assert_eq!(actual, code);
        assert_eq!(rm_algebras_error_kind(actual), 1);
        assert_eq!(name(actual), "invalid_input");
        assert_detail(
            &detail,
            code,
            field,
            "must contain exactly two coefficients",
        );
        assert_eq!(output.map(f64::to_bits), [9.0_f64.to_bits(); 3]);
    }
}

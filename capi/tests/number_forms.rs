//! Generated C number forms preserve plain results and refuse lossy integer inputs.
use core::ptr::{null, null_mut};
use ricemath_algebras_capi::*;

macro_rules! call {
    ($name:ident($($arg:expr),* $(,)?)) => {{
        // SAFETY: tests supply valid buffers, except deliberately null arguments.
        unsafe { $name($($arg,)*) }
    }};
}

#[test]
fn rounded_integer_refuses_two_to_53_plus_one() {
    let sig = [-1_i8];
    let input = [9_007_199_254_740_993_i64, 0];
    let mut out = 17.0_f64;
    let code = call!(rm_algebras_cd_norm_i64(
        sig.as_ptr(),
        1,
        input.as_ptr(),
        2,
        &raw mut out,
        null_mut()
    ));
    assert_ne!(code, 0);
    assert_eq!(out.to_bits(), 17.0_f64.to_bits());
}

#[test]
fn ratio_checks_denominator_and_reduced_integer() {
    let sig = [-1_i8];
    for value in [
        RmRatio { num: 1, den: 0 },
        RmRatio {
            num: 9_007_199_254_740_993,
            den: 1,
        },
        RmRatio {
            num: 9_007_199_254_740_993,
            den: -1,
        },
    ] {
        let input = [value, RmRatio { num: 0, den: 1 }];
        let mut out = 17.0_f64;
        let code = call!(rm_algebras_cd_norm_ratio(
            sig.as_ptr(),
            1,
            input.as_ptr(),
            2,
            &raw mut out,
            null_mut()
        ));
        assert_ne!(code, 0);
        assert_eq!(out.to_bits(), 17.0_f64.to_bits());
    }
}

#[test]
fn norm_forms_match_index_example_and_plain() {
    let sig = [-1_i8];
    let plain = [2.0_f64, 0.5];
    let single = [2.0_f32, 0.5];
    let ratios = [RmRatio { num: 2, den: 1 }, RmRatio { num: 1, den: 2 }];
    let mut expected = 0.0_f64;
    let mut ratio = 0.0_f64;
    let mut float = 0.0_f32;
    assert_eq!(
        call!(rm_algebras_cd_norm(
            sig.as_ptr(),
            1,
            plain.as_ptr(),
            2,
            &raw mut expected,
            null_mut()
        )),
        0
    );
    assert_eq!(
        call!(rm_algebras_cd_norm_f32(
            sig.as_ptr(),
            1,
            single.as_ptr(),
            2,
            &raw mut float,
            null_mut()
        )),
        0
    );
    assert_eq!(
        call!(rm_algebras_cd_norm_ratio(
            sig.as_ptr(),
            1,
            ratios.as_ptr(),
            2,
            &raw mut ratio,
            null_mut()
        )),
        0
    );
    assert_eq!(ratio.to_bits(), expected.to_bits());
    assert_eq!(f64::from(float).to_bits(), expected.to_bits());
}

#[test]
fn f32_overflow_is_transactional_and_null_is_reported() {
    let sig = [-1_i8];
    let single = [f32::MAX, 0.0];
    let mut out = 17.0_f32;
    assert_ne!(
        call!(rm_algebras_cd_norm_f32(
            sig.as_ptr(),
            1,
            single.as_ptr(),
            2,
            &raw mut out,
            null_mut()
        )),
        0
    );
    assert_eq!(
        rm_algebras_error_kind(call!(rm_algebras_cd_norm_f32(
            sig.as_ptr(),
            1,
            null(),
            2,
            &raw mut out,
            null_mut()
        ))),
        RM_ALGEBRAS_NULL_POINTER
    );
    assert_eq!(out.to_bits(), 17.0_f32.to_bits());
}

#[test]
fn indexed_forms_have_declarations_or_documented_layout_reason() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/gen_c_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn padded_output_tail_is_preserved() {
    let sig = [-1_i8];
    let input = [2.0_f32, 0.5];
    let mut out = [17.0_f32; 3];
    assert_eq!(
        call!(rm_algebras_cd_conj_f32(
            sig.as_ptr(),
            1,
            input.as_ptr(),
            2,
            out.as_mut_ptr(),
            3,
            null_mut()
        )),
        0
    );
    assert_eq!(
        out.map(f32::to_bits),
        [2.0_f32.to_bits(), (-0.5_f32).to_bits(), 17.0_f32.to_bits()]
    );
}

#[test]
fn largest_conversion_workspace_accepts_the_native_large_dimension() {
    let sig = [-1_i8; 12];
    let mut input = vec![RmRatio { num: 0, den: 1 }; 4096];
    input[0] = RmRatio { num: 1, den: 1 };
    let mut out = 17.0_f64;
    assert_eq!(
        call!(rm_algebras_norm_large_ratio(
            sig.as_ptr(),
            12,
            input.as_ptr(),
            4096,
            &raw mut out,
            null_mut()
        )),
        0
    );
    assert_eq!(out.to_bits(), 1.0_f64.to_bits());
}

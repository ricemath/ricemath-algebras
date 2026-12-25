//! Bracketed products and interval bounds of the C library: Catalan walk, step codes, bounds.
#![cfg(test)]
use core::ptr::{null, null_mut};
use ricemath_algebras_capi::*;

const CATALAN: [u64; 8] = [1, 1, 2, 5, 14, 42, 132, 429];

fn iv(x: f64) -> RmAlgebrasInterval {
    RmAlgebrasInterval { lo: x, hi: x }
}

#[test]
fn count_and_word_walk_match_catalan() {
    for (i, want) in CATALAN.iter().enumerate() {
        let n = i + 1;
        let mut c = 0_u64;
        // SAFETY: valid pointers.
        let rc = unsafe { rm_algebras_bracketing_count(n, &raw mut c, null_mut()) };
        assert_eq!((rc, c), (0, *want), "count {n}");
    }
    let mut len = 0_usize;
    // SAFETY: valid pointers.
    let rc = unsafe { rm_algebras_bracketing_length(4, &raw mut len, null_mut()) };
    assert_eq!(rc, 0);
    assert_eq!(len, 7);
    let (mut w, mut wn) = ([0_i32; 7], 0_usize);
    // SAFETY: valid pointers and lengths.
    let rc = unsafe { rm_algebras_right_bracketing(4, w.as_mut_ptr(), 7, &raw mut wn, null_mut()) };
    assert_eq!((rc, wn), (0, 7));
    assert_eq!(w, [0, 1, 2, 3, -1, -1, -1]);
    let mut stack = 0_usize;
    // SAFETY: valid pointers.
    let rc = unsafe { rm_algebras_check_expression(w.as_ptr(), 7, 4, &raw mut stack, null_mut()) };
    assert_eq!((rc, stack), (0, 4));
    let mut walked = 1_u64;
    loop {
        let mut more = 0_i32;
        // SAFETY: valid pointers.
        let rc =
            unsafe { rm_algebras_next_bracketing(w.as_mut_ptr(), 7, &raw mut more, null_mut()) };
        assert_eq!(rc, 0);
        if more == 0 {
            break;
        }
        walked += 1;
    }
    assert_eq!(walked, 5);
    // SAFETY: valid pointers and lengths.
    let rc = unsafe { rm_algebras_left_bracketing(3, w.as_mut_ptr(), 7, &raw mut wn, null_mut()) };
    assert_eq!((rc, wn), (0, 5));
    assert_eq!(&w[..5], &[0, 1, -1, 2, -1]);
    // SAFETY: valid pointers and lengths.
    let rc =
        unsafe { rm_algebras_balanced_bracketing(4, w.as_mut_ptr(), 7, &raw mut wn, null_mut()) };
    assert_eq!((rc, wn), (0, 7));
}

#[test]
fn invalid_inputs_give_codes_and_detail() {
    // SAFETY: the detail struct is plain data; all zero is valid.
    let mut d: RmAlgebrasErrorDetail = unsafe { core::mem::zeroed() };
    let mut c = 0_u64;
    // SAFETY: valid pointers.
    let rc = unsafe { rm_algebras_bracketing_count(0, &raw mut c, &raw mut d) };
    assert_eq!(rc, RM_ALGEBRAS_NO_VALUE);
    let (mut w, mut wn) = ([0_i32; 2], 0_usize);
    // SAFETY: valid pointers and lengths.
    let rc = unsafe { rm_algebras_left_bracketing(3, w.as_mut_ptr(), 2, &raw mut wn, &raw mut d) };
    assert_eq!(rc & 255, RM_ALGEBRAS_INVALID_INPUT);
    let bad = [0_i32, 0, -7];
    let mut stack = 0_usize;
    // SAFETY: valid pointers.
    let rc =
        unsafe { rm_algebras_check_expression(bad.as_ptr(), 3, 2, &raw mut stack, &raw mut d) };
    assert_eq!(rc & 255, RM_ALGEBRAS_INVALID_INPUT);
    // SAFETY: a null pointer is the case under test.
    let rc = unsafe { rm_algebras_check_expression(null(), 0, 0, &raw mut stack, null_mut()) };
    assert_eq!(rc & 255, RM_ALGEBRAS_NULL_POINTER);
}

#[test]
fn interval_functions_bound_exact_values() {
    let sig: [i8; 1] = [-1]; // complex numbers
    let a = [iv(1.0), iv(2.0)];
    let b = [iv(3.0), iv(-4.0)];
    let mut out = [iv(0.0); 2];
    // SAFETY: valid pointers and lengths.
    let rc = unsafe {
        rm_algebras_conj_interval(
            sig.as_ptr(),
            1,
            a.as_ptr(),
            2,
            out.as_mut_ptr(),
            2,
            null_mut(),
        )
    };
    assert_eq!(rc, 0);
    assert!(out[0].lo <= 1.0 && out[0].hi >= 1.0 && out[1].lo <= -2.0 && out[1].hi >= -2.0);
    // (1+2i)(3-4i) = 11 + 2i, as steps x0 x1 *
    let steps = [0_i32, 1, -1];
    let inputs = [a[0], a[1], b[0], b[1]];
    // SAFETY: valid pointers and lengths.
    let rc = unsafe {
        rm_algebras_evaluate_interval(
            sig.as_ptr(),
            1,
            steps.as_ptr(),
            3,
            inputs.as_ptr(),
            4,
            2,
            out.as_mut_ptr(),
            2,
            null_mut(),
        )
    };
    assert_eq!(rc, 0);
    assert!(out[0].lo <= 11.0 && out[0].hi >= 11.0 && out[1].lo <= 2.0 && out[1].hi >= 2.0);
    // product of two factors in every order is the same product
    let mut all = [iv(0.0); 2];
    // SAFETY: valid pointers and lengths.
    let rc = unsafe {
        rm_algebras_product_all_orders_interval(
            sig.as_ptr(),
            1,
            inputs.as_ptr(),
            4,
            2,
            all.as_mut_ptr(),
            2,
            null_mut(),
        )
    };
    assert_eq!(rc, 0);
    assert!(all[0].lo <= 11.0 && all[0].hi >= 11.0);
    // complex numbers are associative: the associator holds zero
    let mut as_ = [iv(1.0); 2];
    // SAFETY: valid pointers and lengths.
    let rc = unsafe {
        rm_algebras_associator_interval(
            sig.as_ptr(),
            1,
            a.as_ptr(),
            2,
            b.as_ptr(),
            2,
            a.as_ptr(),
            2,
            as_.as_mut_ptr(),
            2,
            null_mut(),
        )
    };
    assert_eq!(rc, 0);
    assert!(as_.iter().all(|x| x.lo <= 0.0 && x.hi >= 0.0));
}

#[test]
fn interval_errors_give_codes() {
    let sig: [i8; 1] = [-1];
    let steps = [0_i32, 1, -1];
    let inputs = [iv(1.0), iv(2.0), iv(3.0), iv(-4.0)];
    let mut out = [iv(0.0); 2];
    let zero = [iv(0.0), iv(0.0)];
    let inv = [0_i32, -6];
    // SAFETY: valid pointers and lengths.
    let rc = unsafe {
        rm_algebras_evaluate_interval(
            sig.as_ptr(),
            1,
            inv.as_ptr(),
            2,
            zero.as_ptr(),
            2,
            1,
            out.as_mut_ptr(),
            2,
            null_mut(),
        )
    };
    assert_eq!(rc, RM_ALGEBRAS_NO_VALUE);
    // SAFETY: valid pointers and lengths.
    let rc = unsafe {
        rm_algebras_evaluate_interval(
            sig.as_ptr(),
            1,
            steps.as_ptr(),
            3,
            inputs.as_ptr(),
            4,
            3,
            out.as_mut_ptr(),
            2,
            null_mut(),
        )
    };
    assert_eq!(rc & 255, RM_ALGEBRAS_INVALID_INPUT);
}

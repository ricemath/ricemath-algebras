//! Replay of the integral, zero-divisor and octonion-symmetry C functions against the core.
//! The core functions have their own exact tests; each C function here must give the same bits,
//! and the null and error paths must give the documented codes.
use core::ffi::c_void;
use core::ptr::null;
use ricemath_algebras::Signature;
use ricemath_algebras::integral as ig;
use ricemath_algebras::octonion_symmetry as sym;
use ricemath_algebras::zero_divisors as zd;
use ricemath_algebras_capi::*;

/// One call of a C function with a null `detail`; the pointers of the tests are valid for the
/// documented counts, or null on purpose.
macro_rules! call {
    ($f:ident $(, $a:expr)* $(,)?) => {{
        // SAFETY: the pointers are valid for the documented counts, or null on purpose.
        unsafe { $f($($a,)* core::ptr::null_mut()) }
    }};
}

const A: [i64; 8] = [6, 2, 0, 0, 0, 0, 0, 0];
const B: [i64; 8] = [4, 2, 0, 0, 0, 0, 0, 0];
const H: [i64; 4] = [1, 1, 1, 1];

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

fn flat8(m: &[[f64; 8]; 8]) -> Vec<f64> {
    m.iter().flatten().copied().collect()
}

fn flat8i(m: &[[i64; 8]; 8]) -> Vec<i64> {
    m.iter().flatten().copied().collect()
}

#[test]
fn octonion_division_with_remainder_matches_core_and_bound() {
    let (mut q, mut r) = ([0_i64; 8], [0_i64; 8]);
    let code = call!(
        rm_algebras_octonion_div_rem_right,
        1,
        A.as_ptr(),
        B.as_ptr(),
        q.as_mut_ptr(),
        r.as_mut_ptr()
    );
    assert_eq!(code, 0);
    assert_eq!((q, r), ig::octonion_div_rem_right(1, &A, &B).unwrap());
    let (mut na, mut nb) = (0_i64, 0_i64);
    assert_eq!(
        call!(rm_algebras_octonion_norm, 1, r.as_ptr(), &raw mut na),
        0
    );
    assert_eq!(
        call!(rm_algebras_octonion_norm, 1, B.as_ptr(), &raw mut nb),
        0
    );
    assert!(2 * na <= nb);
    let code = call!(
        rm_algebras_octonion_div_rem_left,
        1,
        A.as_ptr(),
        B.as_ptr(),
        q.as_mut_ptr(),
        r.as_mut_ptr()
    );
    assert_eq!(code, 0);
    assert_eq!((q, r), ig::octonion_div_rem_left(1, &A, &B).unwrap());
}

#[test]
fn hurwitz_division_and_product_match_core() {
    let (mut q, mut r, mut p) = ([0_i64; 4], [0_i64; 4], [0_i64; 4]);
    let two = [2_i64, 0, 0, 0];
    let code = call!(
        rm_algebras_hurwitz_div_rem_right,
        H.as_ptr(),
        two.as_ptr(),
        q.as_mut_ptr(),
        r.as_mut_ptr()
    );
    assert_eq!(code, 0);
    assert_eq!((q, r), ig::hurwitz_div_rem_right(&H, &two).unwrap());
    let code = call!(
        rm_algebras_hurwitz_div_rem_left,
        H.as_ptr(),
        two.as_ptr(),
        q.as_mut_ptr(),
        r.as_mut_ptr()
    );
    assert_eq!(code, 0);
    assert_eq!((q, r), ig::hurwitz_div_rem_left(&H, &two).unwrap());
    assert_eq!(
        call!(
            rm_algebras_hurwitz_mul,
            H.as_ptr(),
            H.as_ptr(),
            p.as_mut_ptr()
        ),
        0
    );
    assert_eq!(p, ig::hurwitz_mul(&H, &H).unwrap());
}

#[test]
fn hurwitz_flags_norms_counts_and_units_match_core() {
    let (mut flag, mut n, mut count) = (0_i32, 0_i64, 0_u64);
    assert_eq!(call!(rm_algebras_is_hurwitz, H.as_ptr(), &raw mut flag), 0);
    assert_eq!(flag, 1);
    assert_eq!(call!(rm_algebras_hurwitz_norm, H.as_ptr(), &raw mut n), 0);
    assert_eq!(n, ig::hurwitz_norm(&H).unwrap());
    assert_eq!(
        call!(rm_algebras_hurwitz_count, n.unsigned_abs(), &raw mut count),
        0
    );
    assert_eq!(count, ig::hurwitz_count(n.unsigned_abs()).unwrap());
    let half = [0.5_f64; 4];
    let (num, den) = ([1_i64; 4], [2_i64; 4]);
    let (mut a, mut b, mut u) = ([0_i64; 4], [0_i64; 4], [0_i64; 4]);
    assert_eq!(
        call!(rm_algebras_hurwitz_nearest, half.as_ptr(), a.as_mut_ptr()),
        0
    );
    assert_eq!(
        call!(
            rm_algebras_hurwitz_nearest_exact,
            num.as_ptr(),
            den.as_ptr(),
            b.as_mut_ptr()
        ),
        0
    );
    assert_eq!(call!(rm_algebras_hurwitz_unit, 3, u.as_mut_ptr()), 0);
    assert_eq!((a, b, u), ([1; 4], [1; 4], ig::hurwitz_unit(3).unwrap()));
}

unsafe extern "C" fn tally(_x: *const i64, ctx: *mut c_void) {
    // SAFETY: `ctx` is the `u64` of the test that passes it.
    unsafe { *ctx.cast::<u64>() += 1 };
}

#[test]
fn callbacks_see_each_element_once() {
    let (mut count, mut seen) = (0_u64, 0_u64);
    assert_eq!(call!(rm_algebras_octonion_count, 1, &raw mut count), 0);
    let code = call!(
        rm_algebras_octonion_for_each,
        1,
        1,
        Some(tally),
        (&raw mut seen).cast()
    );
    assert_eq!(code, 0);
    assert_eq!((seen, count), (count, ig::octonion_count(1).unwrap()));
    let mut seen = 0_u64;
    let code = call!(
        rm_algebras_hurwitz_for_each,
        1,
        Some(tally),
        (&raw mut seen).cast()
    );
    assert_eq!(code, 0);
    assert_eq!(seen, ig::hurwitz_count(1).unwrap());
}

#[test]
fn octonion_products_units_and_nearest_match_core() {
    let mut out = [0_i64; 8];
    let code = call!(
        rm_algebras_integral_octonion_mul,
        1,
        A.as_ptr(),
        B.as_ptr(),
        out.as_mut_ptr()
    );
    assert_eq!(code, 0);
    assert_eq!(out, ig::integral_octonion_mul(1, &A, &B).unwrap());
    let (mut u, mut near, mut flag) = ([0_i64; 8], [0_i64; 8], 0_i32);
    let p = [0.4_f64, 0.6, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    assert_eq!(call!(rm_algebras_octonion_unit, 1, 2, u.as_mut_ptr()), 0);
    assert_eq!(
        call!(
            rm_algebras_octonion_nearest,
            1,
            p.as_ptr(),
            near.as_mut_ptr()
        ),
        0
    );
    assert_eq!(
        call!(
            rm_algebras_is_integral_octonion,
            1,
            near.as_ptr(),
            &raw mut flag
        ),
        0
    );
    assert_eq!(u, ig::octonion_unit(1, 2).unwrap());
    assert_eq!((near, flag), (ig::octonion_nearest(1, &p).unwrap(), 1));
    let (num, den) = ([1_i64; 8], [3_i64; 8]);
    let code = call!(
        rm_algebras_octonion_nearest_exact,
        1,
        num.as_ptr(),
        den.as_ptr(),
        near.as_mut_ptr()
    );
    assert_eq!(code, 0);
}

#[test]
fn integral_errors_and_nulls_use_the_code_rule() {
    let mut out = [0_i64; 8];
    let bad = call!(rm_algebras_octonion_unit, 99, 0, out.as_mut_ptr());
    let null_a = call!(
        rm_algebras_hurwitz_mul,
        null(),
        H.as_ptr(),
        out.as_mut_ptr()
    );
    let none_cb = call!(rm_algebras_hurwitz_for_each, 1, None, core::ptr::null_mut());
    assert_eq!(bad & 255, RM_ALGEBRAS_INVALID_INPUT);
    assert_eq!(null_a, RM_ALGEBRAS_NULL_POINTER + 256);
    assert_eq!(none_cb & 255, RM_ALGEBRAS_NULL_POINTER);
}

#[test]
fn zero_divisor_exact_functions_of_dimension_32_match_core() {
    let sig = Signature::standard(5).unwrap();
    let g = sig.gammas().as_ptr();
    let mut len = 0_usize;
    assert_eq!(call!(rm_algebras_zero_divisor_work_len, 5, &raw mut len), 0);
    assert_eq!(len, zd::zero_divisor_work_len(5));
    let mut v = [0_i64; 32];
    v[1] = 1;
    v[10] = 1;
    let mut work = vec![0_i64; len];
    let mut flag = 0_i32;
    let code = call!(
        rm_algebras_is_zero_divisor_in,
        g,
        5,
        0,
        v.as_ptr(),
        32,
        work.as_mut_ptr(),
        len,
        &raw mut flag
    );
    assert_eq!((code, flag), (0, 1));
    let (mut out, mut count) = (vec![0_i64; 1024], 0_usize);
    let code = call!(
        rm_algebras_annihilator_in,
        g,
        5,
        1,
        v.as_ptr(),
        32,
        work.as_mut_ptr(),
        len,
        out.as_mut_ptr(),
        1024,
        &raw mut count
    );
    assert_eq!(code, 0);
    let (mut want, mut w2) = (vec![0_i64; 1024], vec![0_i64; len]);
    let n = zd::annihilator_in(&sig, zd::Side::Right, &v, &mut w2, &mut want).unwrap();
    assert_eq!((count, out), (n, want));
    assert!(count > 0);
    let bad = call!(
        rm_algebras_is_zero_divisor_in,
        g,
        5,
        7,
        v.as_ptr(),
        32,
        work.as_mut_ptr(),
        len,
        &raw mut flag
    );
    assert_eq!(bad & 255, RM_ALGEBRAS_INVALID_INPUT);
}

#[test]
fn zero_divisor_float_functions_of_dimension_32_work() {
    let sig = Signature::standard(5).unwrap();
    let g = sig.gammas().as_ptr();
    let len = zd::zero_divisor_work_len(5);
    let mut v = [0.0_f64; 32];
    v[1] = 1.0;
    v[10] = 1.0;
    let (mut wf, mut of) = (vec![0.0_f64; len], vec![0.0_f64; 1024]);
    let (mut flag, mut count) = (0_i32, 0_usize);
    let code = call!(
        rm_algebras_is_zero_divisor_float_in,
        g,
        5,
        0,
        v.as_ptr(),
        32,
        wf.as_mut_ptr(),
        len,
        &raw mut flag
    );
    assert_eq!((code, flag), (0, 1));
    let code = call!(
        rm_algebras_annihilator_float_in,
        g,
        5,
        0,
        v.as_ptr(),
        32,
        wf.as_mut_ptr(),
        len,
        of.as_mut_ptr(),
        1024,
        &raw mut count
    );
    assert_eq!(code, 0);
    let (mut w2, mut o2) = (vec![0.0_f64; len], vec![0.0_f64; 1024]);
    let n = zd::annihilator_float_in(&sig, zd::Side::Left, &v, &mut w2, &mut o2).unwrap();
    assert_eq!((count, bits(&of)), (n, bits(&o2)));
    assert!(count > 0);
}

#[test]
fn two_term_counts_and_planes_match_core() {
    let (mut e, mut p) = (0_usize, 0_usize);
    assert_eq!(
        call!(
            rm_algebras_two_term_zero_divisor_count,
            4,
            &raw mut e,
            &raw mut p
        ),
        0
    );
    assert_eq!((e, p), (84, 42));
    let (mut planes, mut total) = ([0_u8; 84], 0_usize);
    let code = call!(
        rm_algebras_two_term_zero_divisor_planes,
        4,
        planes.as_mut_ptr(),
        42,
        &raw mut total
    );
    assert_eq!(code, 0);
    let mut want = [[0_u8; 2]; 42];
    zd::two_term_zero_divisor_planes(4, &mut want).unwrap();
    assert_eq!((total, planes.to_vec()), (42, want.concat()));
}

#[test]
fn angles_and_octonion_zero_divisors_match_core() {
    let (mut a, mut b) = ([0.0_f64; 7], [0.0_f64; 7]);
    a[0] = 1.0;
    b[1] = 1.0;
    let mut v = [0.0_f64; 16];
    let code = call!(
        rm_algebras_zero_divisor_from_octonions,
        a.as_ptr(),
        7,
        b.as_ptr(),
        7,
        v.as_mut_ptr(),
        16
    );
    assert_eq!(code, 0);
    assert!(v[1].to_bits() == 1.0_f64.to_bits() && v[10].to_bits() == 1.0_f64.to_bits());
    let mut ang = [1.0_f64; 4];
    let code = call!(
        rm_algebras_annihilator_angles,
        v.as_ptr(),
        16,
        v.as_ptr(),
        16,
        ang.as_mut_ptr(),
        4
    );
    assert_eq!(code, 0);
    assert!(ang.iter().all(|x| *x < 1e-12));
    let short = call!(
        rm_algebras_annihilator_angles,
        v.as_ptr(),
        16,
        v.as_ptr(),
        16,
        ang.as_mut_ptr(),
        3
    );
    assert_eq!(short & 255, RM_ALGEBRAS_INVALID_INPUT);
}

#[test]
fn symmetry_basis_flags_and_defects_match_core() {
    let mut basis = vec![0.0_f64; 896];
    assert_eq!(call!(rm_algebras_derivation_basis, basis.as_mut_ptr()), 0);
    let want = sym::derivation_basis::<f64>().unwrap();
    assert_eq!(
        bits(&basis),
        bits(&want.iter().flat_map(flat8).collect::<Vec<_>>())
    );
    let (mut flag, mut defect) = (0_i32, 1.0_f64);
    assert_eq!(
        call!(rm_algebras_is_derivation, basis.as_ptr(), &raw mut flag),
        0
    );
    assert_eq!(flag, 1);
    assert_eq!(
        call!(
            rm_algebras_derivation_defect,
            basis.as_ptr(),
            &raw mut defect
        ),
        0
    );
    assert_eq!(
        defect.to_bits(),
        sym::derivation_defect(&want[0]).unwrap().to_bits()
    );
    let id: Vec<f64> = (0..64)
        .map(|k| if k % 9 == 0 { 1.0 } else { 0.0 })
        .collect();
    assert_eq!(
        call!(rm_algebras_is_automorphism, id.as_ptr(), &raw mut flag),
        0
    );
    assert_eq!(flag, 1);
    assert_eq!(
        call!(
            rm_algebras_automorphism_defect,
            id.as_ptr(),
            &raw mut defect
        ),
        0
    );
}

#[test]
fn symmetry_matrices_exp_and_triality_match_core() {
    let (mut e1, mut e2) = ([0.0_f64; 8], [0.0_f64; 8]);
    e1[1] = 1.0;
    e2[2] = 1.0;
    let mut m = vec![0.0_f64; 64];
    assert_eq!(
        call!(
            rm_algebras_derivation_matrix,
            e1.as_ptr(),
            e2.as_ptr(),
            m.as_mut_ptr()
        ),
        0
    );
    let d = sym::derivation_matrix(&e1, &e2).unwrap();
    assert_eq!(bits(&m), bits(&flat8(&d)));
    let (mut exp, mut defect) = (vec![0.0_f64; 64], 0.0_f64);
    assert_eq!(
        call!(
            rm_algebras_exp_derivation,
            m.as_ptr(),
            exp.as_mut_ptr(),
            &raw mut defect
        ),
        0
    );
    let (mexp, dexp) = sym::exp_derivation(&d).unwrap();
    assert_eq!(
        (bits(&exp), defect.to_bits()),
        (bits(&flat8(&mexp)), dexp.to_bits())
    );
    let mut u = [0.0_f64; 8];
    u[0] = 1.0;
    let (mut tri, mut hold) = (vec![0.0_f64; 192], 0_i32);
    assert_eq!(
        call!(rm_algebras_triality_matrices, u.as_ptr(), tri.as_mut_ptr()),
        0
    );
    let t = sym::triality_matrices(&u).unwrap();
    assert_eq!(
        bits(&tri),
        bits(&t.iter().flat_map(flat8).collect::<Vec<_>>())
    );
    let code = call!(
        rm_algebras_triality_identity_holds,
        u.as_ptr(),
        e1.as_ptr(),
        e2.as_ptr(),
        &raw mut hold
    );
    assert_eq!((code, hold), (0, 1));
}

#[test]
fn automorphism_from_a_basic_triple_matches_float_and_exact() {
    let mut triple = [0.0_f64; 24];
    triple[1] = 1.0;
    triple[8 + 2] = 1.0;
    triple[16 + 4] = 1.0;
    let (mut ma, mut mb, mut flag) = (vec![0.0_f64; 64], vec![0.0_f64; 64], 0_i32);
    assert_eq!(
        call!(
            rm_algebras_automorphism_from_triple,
            triple.as_ptr(),
            ma.as_mut_ptr()
        ),
        0
    );
    let code = call!(
        rm_algebras_automorphism_from_triple_float,
        triple.as_ptr(),
        1e-12,
        mb.as_mut_ptr()
    );
    assert_eq!(code, 0);
    assert_eq!(
        call!(rm_algebras_is_automorphism, ma.as_ptr(), &raw mut flag),
        0
    );
    assert_eq!((flag, bits(&ma)), (1, bits(&mb)));
}

#[test]
fn symmetry_exact_basis_and_matrix_match_core() {
    let mut basis = vec![0_i64; 896];
    let code = call!(rm_algebras_derivation_basis_i64, basis.as_mut_ptr());
    match sym::derivation_basis::<i64>() {
        Ok(w) => {
            assert_eq!(code, 0);
            assert_eq!(basis, w.iter().flat_map(flat8i).collect::<Vec<_>>());
        }
        Err(_) => assert_ne!(code, 0),
    }
    let (mut e1, mut e2, mut m, mut flag) = ([0_i64; 8], [0_i64; 8], vec![0_i64; 64], 0_i32);
    e1[1] = 1;
    e2[2] = 1;
    let dm = call!(
        rm_algebras_derivation_matrix_i64,
        e1.as_ptr(),
        e2.as_ptr(),
        m.as_mut_ptr()
    );
    let want = sym::derivation_matrix(&e1, &e2);
    assert_eq!(dm == 0, want.is_ok());
    if let Ok(w) = want {
        assert_eq!(m, flat8i(&w));
        assert_eq!(
            call!(rm_algebras_is_derivation_i64, m.as_ptr(), &raw mut flag),
            0
        );
        assert_eq!(flag, i32::from(sym::is_derivation(&w).unwrap()));
    }
}

#[test]
fn symmetry_exact_triality_and_automorphism_work() {
    let (mut e1, mut e2, mut u) = ([0_i64; 8], [0_i64; 8], [0_i64; 8]);
    e1[1] = 1;
    e2[2] = 1;
    u[0] = 1;
    let (mut tri, mut hold, mut flag) = (vec![0_i64; 192], 0_i32, 0_i32);
    assert_eq!(
        call!(
            rm_algebras_triality_matrices_i64,
            u.as_ptr(),
            tri.as_mut_ptr()
        ),
        0
    );
    let code = call!(
        rm_algebras_triality_identity_holds_i64,
        u.as_ptr(),
        e1.as_ptr(),
        e2.as_ptr(),
        &raw mut hold
    );
    assert_eq!((code, hold), (0, 1));
    let none = call!(rm_algebras_is_automorphism_i64, null(), &raw mut flag);
    assert_eq!(none, RM_ALGEBRAS_NULL_POINTER + 256);
    let mut ident = vec![0_i64; 64];
    for k in (0..64).step_by(9) {
        ident[k] = 1;
    }
    assert_eq!(
        call!(
            rm_algebras_is_automorphism_i64,
            ident.as_ptr(),
            &raw mut flag
        ),
        0
    );
    assert_eq!(flag, 1);
    let mut triple = [0_i64; 24];
    triple[1] = 1;
    triple[8 + 2] = 1;
    triple[16 + 4] = 1;
    let mut out = vec![0_i64; 64];
    assert_eq!(
        call!(
            rm_algebras_automorphism_from_triple_i64,
            triple.as_ptr(),
            out.as_mut_ptr()
        ),
        0
    );
}

//! Exact division, the sedenion determinant and the uncertain quotient, for the C library.
//!
//! Every function follows the error rules of `lib.rs`: null checks, the core call, the outputs on
//! success only, then `detail` once.

use super::brackets::steps_in;
use super::hyper::{RmAlgebrasRatio, out_ratios, ratio_out, ratios_in, sig_in};
use super::{Error, RmAlgebrasErrorDetail, finish, put, run};
use alloc::vec::Vec;
use ricemath_algebras::exact::Fraction;
use ricemath_algebras::expression::check_expression;
use ricemath_algebras::uncertainty::Uncertainty;
use ricemath_algebras::{division, exact_scalar, uncertainty, zero_divisors};

macro_rules! entry {
    ($detail:ident, [$(($n:ident, $null:expr)),*], $body:block) => {{
        let checks = [$(($null, stringify!($n))),*];
        let params: &[&[&str]] = &[$(&[stringify!($n)]),*];
        let result = run(&checks, params, || -> Result<(), Error> { $body });
        // SAFETY: `detail` is null or valid for a write, as the caller guarantees.
        unsafe { finish(result, $detail) }
    }};
}

/// Slice of `n` doubles read from `p`; the caller promises `p` is not null and valid for `n` reads.
fn f64s<'a>(p: *const f64, n: usize) -> &'a [f64] {
    // SAFETY: `p` is not null and valid for `n` reads (the caller's promise).
    unsafe { core::slice::from_raw_parts(p, n) }
}

/// The exact associator `(a b) c - a (b c)`; `out` holds `2^sig_len` fractions.
///
/// # Safety
/// Every pointer is null or valid for its length (inputs) or its length of writes (`out`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_associator_exact(
    sig: *const i8,
    sig_len: usize,
    a: *const RmAlgebrasRatio,
    a_len: usize,
    b: *const RmAlgebrasRatio,
    b_len: usize,
    c: *const RmAlgebrasRatio,
    c_len: usize,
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
            (c, c.is_null()),
            (out, out.is_null())
        ],
        {
            let s = sig_in(sig, sig_len)?;
            let (av, bv, cv) = (
                ratios_in(a, a_len)?,
                ratios_in(b, b_len)?,
                ratios_in(c, c_len)?,
            );
            let mut o = alloc::vec![Fraction::default(); out_len];
            exact_scalar::associator_exact(&s, &av, &bv, &cv, &mut o)?;
            out_ratios(out, out_len, &o);
            Ok(())
        }
    )
}

/// The exact inverse of `a`; `out` holds `2^sig_len` fractions; a zero norm is `NO_VALUE`.
///
/// # Safety
/// As [`rm_algebras_associator_exact`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_inverse_exact(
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
            division::inverse_exact(&s, &av, &mut o)?;
            out_ratios(out, out_len, &o);
            Ok(())
        }
    )
}

macro_rules! exact_div {
    ($name:ident, $core:path, $doc:literal) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// As [`rm_algebras_associator_exact`].
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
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
                    $core(&s, &av, &bv, &mut o)?;
                    out_ratios(out, out_len, &o);
                    Ok(())
                }
            )
        }
    };
}

exact_div!(
    rm_algebras_div_right_exact,
    division::div_right_exact,
    "The exact right quotient `a inverse(b)`."
);
exact_div!(
    rm_algebras_div_left_exact,
    division::div_left_exact,
    "The exact left quotient `inverse(b) a`."
);

macro_rules! sedenion_scalar {
    ($name:ident, $core:path, $doc:literal) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `v` is null or valid for `v_len` reads, `out` for one write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            v: *const RmAlgebrasRatio,
            v_len: usize,
            out: *mut RmAlgebrasRatio,
            detail: *mut RmAlgebrasErrorDetail,
        ) -> i32 {
            entry!(detail, [(v, v.is_null()), (out, out.is_null())], {
                let r = $core(&ratios_in(v, v_len)?)?;
                // SAFETY: `out` is not null and valid for one write.
                unsafe { put(out, ratio_out(r)) };
                Ok(())
            })
        }
    };
}

sedenion_scalar!(
    rm_algebras_zero_divisor_quartic,
    zero_divisors::zero_divisor_quartic::<Fraction>,
    "The quartic `D2` of a sedenion (16 fractions)."
);
sedenion_scalar!(
    rm_algebras_left_determinant,
    zero_divisors::left_determinant::<Fraction>,
    "The determinant `N^4 D2^2` of the left multiplication matrix of a sedenion (16 fractions)."
);

macro_rules! quotient_u {
    ($name:ident, $core:path, $doc:literal) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Every pointer is null or valid for its count (`dim` doubles, `dim * dim` for a covariance).
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            sig: *const i8,
            sig_len: usize,
            a: *const f64,
            cov_a: *const f64,
            b: *const f64,
            cov_b: *const f64,
            out: *mut f64,
            cov_out: *mut f64,
            detail: *mut RmAlgebrasErrorDetail,
        ) -> i32 {
            entry!(
                detail,
                [
                    (sig, sig.is_null()),
                    (a, a.is_null()),
                    (cov_a, cov_a.is_null()),
                    (b, b.is_null()),
                    (cov_b, cov_b.is_null()),
                    (out, out.is_null()),
                    (cov_out, cov_out.is_null())
                ],
                {
                    let s = sig_in(sig, sig_len)?;
                    let n = s.dim();
                    // SAFETY: `out` is valid for `n` writes.
                    let o = unsafe { core::slice::from_raw_parts_mut(out, n) };
                    // SAFETY: `cov_out` is valid for `n * n` writes.
                    let co = unsafe { core::slice::from_raw_parts_mut(cov_out, n * n) };
                    $core(
                        &s,
                        f64s(a, n),
                        &Uncertainty::Covariance(f64s(cov_a, n * n)),
                        f64s(b, n),
                        &Uncertainty::Covariance(f64s(cov_b, n * n)),
                        o,
                        co,
                    )
                }
            )
        }
    };
}

quotient_u!(
    rm_algebras_div_right_u,
    uncertainty::div_right_u,
    "Right quotient `a inverse(b)` with covariance; `cov_*` hold `dim * dim` doubles."
);
quotient_u!(
    rm_algebras_div_left_u,
    uncertainty::div_left_u,
    "Left quotient `inverse(b) a` with covariance; `cov_*` hold `dim * dim` doubles."
);

/// Evaluates a postfix expression with covariance. `inputs` is `input_count` elements of `dim`
/// doubles and `covs` is `input_count` covariances of `dim * dim` doubles, one after the other.
/// `out` holds `dim` doubles and `cov_out` `dim * dim`. The stack and the work are inside the call.
///
/// # Safety
/// Every pointer is null or valid for its length; `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_evaluate_u(
    sig: *const i8,
    sig_len: usize,
    steps: *const i32,
    steps_len: usize,
    inputs: *const f64,
    covs: *const f64,
    input_count: usize,
    out: *mut f64,
    cov_out: *mut f64,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [
            (sig, sig.is_null()),
            (steps, steps.is_null()),
            (inputs, inputs.is_null()),
            (covs, covs.is_null()),
            (out, out.is_null()),
            (cov_out, cov_out.is_null())
        ],
        {
            let s = sig_in(sig, sig_len)?;
            let sv = steps_in(steps, steps_len)?;
            let n = s.dim();
            let (nn, total) = (
                n * n,
                input_count.checked_mul(n * n).ok_or(Error::NoValue {
                    reason: "too many inputs",
                })?,
            );
            let depth = check_expression(&sv, input_count).map_err(|e| Error::InvalidInput {
                name: "steps",
                reason: e.reason,
            })?;
            let all = f64s(inputs, input_count * n);
            let cv = f64s(covs, total);
            let xs: Vec<&[f64]> = all.chunks(n).collect();
            let us: Vec<Uncertainty<'_, f64>> =
                cv.chunks(nn).map(Uncertainty::Covariance).collect();
            let mut stack = alloc::vec![0.0_f64; depth * n];
            let mut work =
                alloc::vec![0.0_f64; uncertainty::evaluate_u_work_len(&s, &sv, input_count)?];
            // SAFETY: `out` is valid for `n` writes.
            let o = unsafe { core::slice::from_raw_parts_mut(out, n) };
            // SAFETY: `cov_out` is valid for `n * n` writes.
            let co = unsafe { core::slice::from_raw_parts_mut(cov_out, nn) };
            uncertainty::evaluate_u(&s, &sv, &xs, &us, &mut stack, &mut work, o, co)
        }
    )
}

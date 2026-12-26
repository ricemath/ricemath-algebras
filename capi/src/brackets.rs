//! Bracketed products and guaranteed (interval) bounds of the C library.
//!
//! Same form as `hyper.rs`: inputs first, outputs, then `detail`. A step of an expression is one
//! `int32_t` code: `k >= 0` is `Input(k)`, and -1 `Mul`, -2 `Add`, -3 `Sub`, -4 `Neg`, -5 `Conj`,
//! -6 `Inv`. A word of `n` factors has `2 * n - 1` steps (`rm_algebras_bracketing_length`). Many
//! inputs are one flat array of `count * 2^sig_len` intervals. Only `double` exists (the interval
//! type of the C library is double). The stack and work buffers are inside the call.

use super::hyper::RmAlgebrasInterval;
use super::{Error, RmAlgebrasErrorDetail, Signature, finish, put, run};
use alloc::vec::Vec;
use ricemath_algebras::expression::{self, ExpressionError, Step};
use ricemath_algebras::interval::{self, Interval};

macro_rules! entry {
    ($detail:ident, [$(($n:ident, $null:expr)),*], $body:block) => {{
        let checks = [$(($null, stringify!($n))),*];
        let params: &[&[&str]] = &[$(&[stringify!($n)]),*];
        let result = run(&checks, params, || -> Result<(), Error> { $body });
        // SAFETY: `detail` is null or valid for a write, as the caller guarantees.
        unsafe { finish(result, $detail) }
    }};
}

fn expr_err(e: ExpressionError) -> Error {
    Error::InvalidInput {
        name: "steps",
        reason: e.reason,
    }
}

fn step_of(code: i32) -> Result<Step, Error> {
    Ok(match code {
        -1 => Step::Mul,
        -2 => Step::Add,
        -3 => Step::Sub,
        -4 => Step::Neg,
        -5 => Step::Conj,
        -6 => Step::Inv,
        k if k >= 0 => Step::Input(usize::try_from(k).unwrap_or(0)),
        _ => {
            return Err(Error::InvalidInput {
                name: "steps",
                reason: "unknown step code",
            });
        }
    })
}

fn code_of(s: &Step) -> i32 {
    match s {
        Step::Input(k) => i32::try_from(*k).unwrap_or(i32::MAX),
        Step::Mul => -1,
        Step::Add => -2,
        Step::Sub => -3,
        Step::Neg => -4,
        Step::Conj => -5,
        Step::Inv => -6,
    }
}

pub(super) fn steps_in(p: *const i32, n: usize) -> Result<Vec<Step>, Error> {
    // SAFETY: `p` is not null and valid for `n` reads (the caller's promise).
    let s = unsafe { core::slice::from_raw_parts(p, n) };
    s.iter().map(|c| step_of(*c)).collect()
}

fn sig_in(sig: *const i8, n: usize) -> Result<Signature, Error> {
    // SAFETY: `sig` is not null and valid for `n` reads (the caller's promise).
    Signature::new(unsafe { core::slice::from_raw_parts(sig, n) })
}

fn ivs_in(p: *const RmAlgebrasInterval, n: usize) -> Result<Vec<Interval<f64>>, Error> {
    // SAFETY: `p` is not null and valid for `n` reads (the caller's promise).
    let s = unsafe { core::slice::from_raw_parts(p, n) };
    s.iter().map(|v| Interval::new(v.lo, v.hi)).collect()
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

/// Splits a flat array of `count` elements of `dim` intervals into slices.
fn chunks(v: &[Interval<f64>], dim: usize) -> Vec<&[Interval<f64>]> {
    v.chunks(dim.max(1)).collect()
}

/// The number of steps (`2 * n - 1`) of a bracketing of `n` factors; `n` = 0 is an error.
///
/// # Safety
/// `out` is null or valid for one write; `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_bracketing_length(
    n: usize,
    out: *mut usize,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(detail, [(out, out.is_null())], {
        if n == 0 {
            return Err(Error::InvalidInput {
                name: "n",
                reason: "at least one factor is needed",
            });
        }
        let len = n
            .checked_mul(2)
            .and_then(|v| v.checked_sub(1))
            .ok_or(Error::NoValue {
                reason: "length overflow",
            })?;
        // SAFETY: `out` is not null and valid for a write (the caller's promise).
        unsafe { put(out, len) };
        Ok(())
    })
}

/// Checks the steps; `stack` receives the stack size in elements.
///
/// # Safety
/// `steps` valid for `steps_len` reads, `stack` for one write; `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_check_expression(
    steps: *const i32,
    steps_len: usize,
    input_count: usize,
    stack: *mut usize,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [(steps, steps.is_null()), (stack, stack.is_null())],
        {
            let sv = steps_in(steps, steps_len)?;
            let d = expression::check_expression(&sv, input_count).map_err(expr_err)?;
            // SAFETY: `stack` is not null and valid for a write (the caller's promise).
            unsafe { put(stack, d) };
            Ok(())
        }
    )
}

macro_rules! bracketing {
    ($(#[$m:meta])* $name:ident, $core:path) => {
        $(#[$m])*
        ///
        /// # Safety
        /// `out` valid for `out_len` writes, `written` for one write; `detail` is null or valid.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            n: usize,
            out: *mut i32,
            out_len: usize,
            written: *mut usize,
            detail: *mut RmAlgebrasErrorDetail,
        ) -> i32 {
            entry!(detail, [(out, out.is_null()), (written, written.is_null())], {
                let mut w = alloc::vec![Step::Mul; out_len];
                let len = $core(n, &mut w).map_err(expr_err)?;
                // SAFETY: `out` is valid for `out_len` writes and `written` for one write.
                let o = unsafe { core::slice::from_raw_parts_mut(out, out_len) };
                for (slot, s) in o.iter_mut().zip(w.iter()).take(len) {
                    *slot = code_of(s);
                }
                // SAFETY: `written` is not null and valid for a write (the caller's promise).
                unsafe { put(written, len) };
                Ok(())
            })
        }
    };
}

bracketing!(
    /// Writes `((x0 x1) x2) ...` of `n` factors as step codes; `written` is the step count.
    rm_algebras_left_bracketing,
    expression::left_bracketing
);
bracketing!(
    /// Writes `x0 (x1 (x2 ...))` of `n` factors as step codes; `written` is the step count.
    rm_algebras_right_bracketing,
    expression::right_bracketing
);
bracketing!(
    /// Writes the balanced bracketing of `n` factors as step codes; `written` is the step count.
    rm_algebras_balanced_bracketing,
    expression::balanced_bracketing
);

/// The number of bracketings of `n` factors (Catalan number); `NO_VALUE` for 0 or on overflow.
///
/// # Safety
/// `out` valid for one write; `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_bracketing_count(
    n: usize,
    out: *mut u64,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(detail, [(out, out.is_null())], {
        let c = expression::bracketing_count(n).ok_or(Error::NoValue {
            reason: "no count for this n",
        })?;
        // SAFETY: `out` is not null and valid for a write (the caller's promise).
        unsafe { put(out, c) };
        Ok(())
    })
}

/// Replaces `word` by the next bracketing; `more` is 1, or 0 when `word` was the last one.
///
/// # Safety
/// `word` valid for `word_len` reads and writes, `more` for one write; `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_next_bracketing(
    word: *mut i32,
    word_len: usize,
    more: *mut i32,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(detail, [(word, word.is_null()), (more, more.is_null())], {
        let mut w = steps_in(word, word_len)?;
        let m = expression::next_bracketing(&mut w).map_err(expr_err)?;
        // SAFETY: `word` is valid for `word_len` writes (the caller's promise).
        let o = unsafe { core::slice::from_raw_parts_mut(word, word_len) };
        for (slot, s) in o.iter_mut().zip(w.iter()) {
            *slot = code_of(s);
        }
        // SAFETY: `more` is not null and valid for a write (the caller's promise).
        unsafe { put(more, i32::from(m)) };
        Ok(())
    })
}

/// The interval conjugate of `a`; `out` holds `2^sig_len` intervals.
///
/// # Safety
/// Every pointer is null or valid for its length; `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_conj_interval(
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
            interval::conj_interval(&s, &av, &mut o)?;
            out_ivs(out, out_len, &o);
            Ok(())
        }
    )
}

/// The interval associator `(a b) c - a (b c)`; `out` holds `2^sig_len` intervals.
///
/// # Safety
/// Every pointer is null or valid for its length; `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_associator_interval(
    sig: *const i8,
    sig_len: usize,
    a: *const RmAlgebrasInterval,
    a_len: usize,
    b: *const RmAlgebrasInterval,
    b_len: usize,
    c: *const RmAlgebrasInterval,
    c_len: usize,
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
            (c, c.is_null()),
            (out, out.is_null())
        ],
        {
            let s = sig_in(sig, sig_len)?;
            let (av, bv, cv) = (ivs_in(a, a_len)?, ivs_in(b, b_len)?, ivs_in(c, c_len)?);
            let mut o = alloc::vec![Interval::point(0.0); out_len];
            interval::associator_interval(&s, &av, &bv, &cv, &mut o)?;
            out_ivs(out, out_len, &o);
            Ok(())
        }
    )
}

/// Evaluates a postfix expression with interval inputs. `inputs` is `input_count` elements of
/// `2^sig_len` intervals, one after the other. The stack is inside the call.
///
/// # Safety
/// Every pointer is null or valid for its length; `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_evaluate_interval(
    sig: *const i8,
    sig_len: usize,
    steps: *const i32,
    steps_len: usize,
    inputs: *const RmAlgebrasInterval,
    inputs_len: usize,
    input_count: usize,
    out: *mut RmAlgebrasInterval,
    out_len: usize,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [
            (sig, sig.is_null()),
            (steps, steps.is_null()),
            (inputs, inputs.is_null()),
            (out, out.is_null())
        ],
        {
            let s = sig_in(sig, sig_len)?;
            let sv = steps_in(steps, steps_len)?;
            let iv = ivs_in(inputs, inputs_len)?;
            let dim = s.dim();
            if input_count.checked_mul(dim) != Some(inputs_len) {
                return Err(Error::InvalidInput {
                    name: "inputs",
                    reason: "must hold input_count * 2^sig_len intervals",
                });
            }
            let depth = expression::check_expression(&sv, input_count).map_err(expr_err)?;
            let mut stack = alloc::vec![Interval::point(0.0); depth.saturating_mul(dim)];
            let mut o = alloc::vec![Interval::point(0.0); out_len];
            interval::evaluate_interval(&s, &sv, &chunks(&iv, dim), &mut stack, &mut o)?;
            out_ivs(out, out_len, &o);
            Ok(())
        }
    )
}

/// The interval bound over every bracketing of the product of `factor_count` factors. `factors`
/// is `factor_count` elements of `2^sig_len` intervals, one after the other.
///
/// # Safety
/// Every pointer is null or valid for its length; `detail` is null or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_algebras_product_all_orders_interval(
    sig: *const i8,
    sig_len: usize,
    factors: *const RmAlgebrasInterval,
    factors_len: usize,
    factor_count: usize,
    out: *mut RmAlgebrasInterval,
    out_len: usize,
    detail: *mut RmAlgebrasErrorDetail,
) -> i32 {
    entry!(
        detail,
        [
            (sig, sig.is_null()),
            (factors, factors.is_null()),
            (out, out.is_null())
        ],
        {
            let s = sig_in(sig, sig_len)?;
            let fv = ivs_in(factors, factors_len)?;
            let dim = s.dim();
            if factor_count.checked_mul(dim) != Some(factors_len) {
                return Err(Error::InvalidInput {
                    name: "factors",
                    reason: "must hold factor_count * 2^sig_len intervals",
                });
            }
            let need = factor_count
                .checked_mul(factor_count)
                .and_then(|v| v.checked_mul(dim))
                .ok_or(Error::NoValue {
                    reason: "work size overflow",
                })?;
            let mut work = alloc::vec![Interval::point(0.0); need];
            let mut o = alloc::vec![Interval::point(0.0); out_len];
            interval::product_all_orders_interval(&s, &chunks(&fv, dim), &mut work, &mut o)?;
            out_ivs(out, out_len, &o);
            Ok(())
        }
    )
}

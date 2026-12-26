//! Numbered calls for the exact division, the determinant and the uncertain quotient (nine calls).
//! Same wire as `docs/wasm.md`: every slot is an `f64`. A fraction list is a numerator list followed
//! by a denominator list; an integer slot holds an integer of at most 2^53 in size. The numbers
//! are separate from the calls of the two other groups.
use super::{Cursor, Fault, MAX_VALUES};
use core::ffi::CStr;
use ricemath_algebras::exact::Fraction;
use ricemath_algebras::expression::{Step, check_expression};
use ricemath_algebras::uncertainty::{self, Uncertainty};
use ricemath_algebras::{Error, Signature, division, exact_scalar, matrix};
use ricemath_algebras_capi as capi;

/// C export names in call order; the call number is the index.
#[rustfmt::skip]
pub const NAMES: [&CStr; 9] = [
    c"rm_algebras_associator_exact", c"rm_algebras_inverse_exact", c"rm_algebras_div_right_exact",
    c"rm_algebras_div_left_exact", c"rm_algebras_zero_divisor_quartic", c"rm_algebras_left_determinant",
    c"rm_algebras_div_right_u", c"rm_algebras_div_left_u", c"rm_algebras_evaluate_u",
];

/// The largest integer that an `f64` holds exactly.
const EXACT: f64 = 9_007_199_254_740_992.0;

fn fault(e: &Error, names: &[&str]) -> Fault {
    let params: Vec<&[&str]> = names.iter().map(core::slice::from_ref).collect();
    Fault::Core(capi::fault_of(e, &params))
}

fn int(v: f64) -> Result<i64, Fault> {
    if !v.is_finite() || v.fract() != 0.0 || v.abs() > EXACT {
        return Err(Fault::BadCall("integer slot"));
    }
    exact_i64(v).ok_or(Fault::BadCall("integer slot"))
}

/// Exact value of an integral, finite `f64` of at most 2^53 in size, read from its bits.
fn exact_i64(v: f64) -> Option<i64> {
    let bits = v.to_bits();
    let exp = u32::try_from((bits >> 52) & 0x7ff).ok()?;
    if exp == 0 {
        return Some(0);
    }
    let mant = (bits & ((1_u64 << 52) - 1)) | (1_u64 << 52);
    let mag = if exp >= 1075 {
        mant.checked_shl(exp - 1075)?
    } else {
        mant.checked_shr(1075 - exp)?
    };
    let mag = i64::try_from(mag).ok()?;
    Some(if bits >> 63 == 1 { -mag } else { mag })
}

fn int_out(n: i128) -> Result<f64, Fault> {
    if n.unsigned_abs() > 1_u128 << 53 {
        return Err(Fault::BadCall("integer result larger than 2^53"));
    }
    let m = n.unsigned_abs();
    let big = || Fault::BadCall("integer result larger than 2^53");
    let hi = u32::try_from(m >> 32).map_err(|_| big())?;
    let lo = u32::try_from(m & 0xffff_ffff).map_err(|_| big())?;
    let f = f64::from(hi) * 4_294_967_296.0 + f64::from(lo);
    Ok(if n < 0 { -f } else { f })
}

/// `dim` numerators, then `dim` denominators.
fn ratios(c: &mut Cursor<'_>, dim: usize, name: &'static str) -> Result<Vec<Fraction>, Fault> {
    let num: Vec<i64> = c
        .take(dim)?
        .iter()
        .map(|&v| int(v))
        .collect::<Result<_, _>>()?;
    let den: Vec<i64> = c
        .take(dim)?
        .iter()
        .map(|&v| int(v))
        .collect::<Result<_, _>>()?;
    num.iter()
        .zip(&den)
        .map(|(n, d)| {
            ricemath_algebras::exact::fraction(i128::from(*n), i128::from(*d))
                .map_err(|e| fault(&e, &[name]))
        })
        .collect()
}

fn wire(v: &[Fraction]) -> Result<Vec<f64>, Fault> {
    let mut out = Vec::with_capacity(v.len() * 2);
    for r in v {
        out.push(int_out(r.numer())?);
    }
    for r in v {
        out.push(int_out(r.denom())?);
    }
    Ok(out)
}

fn step_of(code: f64) -> Result<Step, Error> {
    let bad = Error::InvalidInput {
        name: "steps",
        reason: "unknown step code",
    };
    if !code.is_finite() || code.fract() != 0.0 || code.abs() > 1e9 {
        return Err(bad);
    }
    Ok(match exact_i64(code).ok_or(bad)? {
        -1 => Step::Mul,
        -2 => Step::Add,
        -3 => Step::Sub,
        -4 => Step::Neg,
        -5 => Step::Conj,
        -6 => Step::Inv,
        k if k >= 0 => Step::Input(usize::try_from(k).map_err(|_| bad)?),
        _ => return Err(bad),
    })
}

/// Runs call `function` (an index of `NAMES`).
///
/// # Errors
/// `BadCall` for malformed slots and `Core` for a core error.
pub(crate) fn dispatch(function: u32, c: &mut Cursor<'_>) -> Result<Vec<f64>, Fault> {
    let result = match function {
        0..=3 => exact(function, c)?,
        4 | 5 => {
            let v = c
                .take(16)?
                .iter()
                .map(|&x| int(x))
                .collect::<Result<Vec<_>, _>>()?;
            let r = if function == 4 {
                matrix::zero_divisor_quartic(&v)
            } else {
                matrix::left_determinant(&v)
            }
            .map_err(|e| fault(&e, &["v"]))?;
            vec![int_out(i128::from(r))?]
        }
        _ => uncertain(function, c)?,
    };
    c.end()?;
    Ok(result)
}

fn exact(function: u32, c: &mut Cursor<'_>) -> Result<Vec<f64>, Fault> {
    let sig = c.signature()?;
    let n = sig.dim();
    let mut out = vec![Fraction::default(); n];
    let e = |e: Error| fault(&e, &["sig", "a", "b", "c"]);
    match function {
        0 => {
            let (a, b, k) = (ratios(c, n, "a")?, ratios(c, n, "b")?, ratios(c, n, "c")?);
            exact_scalar::associator_exact(&sig, &a, &b, &k, &mut out).map_err(e)?;
        }
        1 => {
            let a = ratios(c, n, "a")?;
            division::inverse_exact(&sig, &a, &mut out).map_err(e)?;
        }
        _ => {
            let (a, b) = (ratios(c, n, "a")?, ratios(c, n, "b")?);
            if function == 2 {
                division::div_right_exact(&sig, &a, &b, &mut out).map_err(e)?;
            } else {
                division::div_left_exact(&sig, &a, &b, &mut out).map_err(e)?;
            }
        }
    }
    wire(&out)
}

fn uncertain(function: u32, c: &mut Cursor<'_>) -> Result<Vec<f64>, Fault> {
    let sig: Signature = c.signature()?;
    let n = sig.dim();
    let e = |e: Error| fault(&e, &["sig", "a", "cov_a", "b", "cov_b"]);
    let mut out = vec![0.0_f64; n];
    let mut cov = vec![0.0_f64; n * n];
    if function == 8 {
        let steps = c
            .slice()?
            .iter()
            .map(|&v| step_of(v))
            .collect::<Result<Vec<_>, _>>()
            .map_err(e)?;
        let k = c.number()?;
        if k.checked_mul(n * n).is_none_or(|t| t > MAX_VALUES) {
            return Err(Fault::BadCall("too many inputs"));
        }
        let all = c.take(k * n)?;
        let covs = c.take(k * n * n)?;
        let depth = check_expression(&steps, k)
            .map_err(|x| Error::InvalidInput {
                name: "steps",
                reason: x.reason,
            })
            .map_err(e)?;
        let xs: Vec<&[f64]> = all.chunks(n).collect();
        let us: Vec<Uncertainty<'_, f64>> =
            covs.chunks(n * n).map(Uncertainty::Covariance).collect();
        let mut stack = vec![0.0_f64; depth * n];
        let mut work = vec![0.0_f64; uncertainty::evaluate_u_work_len(&sig, &steps, k).map_err(e)?];
        uncertainty::evaluate_u(
            &sig, &steps, &xs, &us, &mut stack, &mut work, &mut out, &mut cov,
        )
        .map_err(e)?;
    } else {
        let a = c.take(n)?;
        let b = c.take(n)?;
        let ca = c.take(n * n)?;
        let cb = c.take(n * n)?;
        let (ua, ub) = (Uncertainty::Covariance(ca), Uncertainty::Covariance(cb));
        if function == 6 {
            uncertainty::div_right_u(&sig, a, &ua, b, &ub, &mut out, &mut cov).map_err(e)?;
        } else {
            uncertainty::div_left_u(&sig, a, &ua, b, &ub, &mut out, &mut cov).map_err(e)?;
        }
    }
    out.extend(cov);
    Ok(out)
}

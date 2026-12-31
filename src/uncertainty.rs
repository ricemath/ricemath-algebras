//! Standard uncertainties (one sigma, not guaranteed bounds) of the results of the algebra
//! functions: products, inverses, quotients, norms, `exp`, `ln` and whole expressions.
//!
//! ```text
//! pub fn mul_u<T: Float>(sig, a, ua, b, ub, out, cov) -> Result<(), Error>
//! pub fn norm_u<T: Float>(sig, a, ua, cov) -> Result<T, Error>
//! pub fn inverse_u<T: Float>(sig, a, ua, out, cov) -> Result<(), Error>
//! pub fn div_right_u<T: Float>(sig, a, ua, b, ub, out, cov) -> Result<(), Error>
//! pub fn div_left_u<T: Float>(sig, a, ua, b, ub, out, cov) -> Result<(), Error>
//! pub fn exp_u<T: Float>(sig, a, ua, out, cov) -> Result<(), Error>
//! pub fn ln_u<T: Float>(sig, a, ua, out, cov) -> Result<(), Error>
//! pub fn evaluate_u<T: Float + Evaluate>(sig, steps, inputs, uncertainties, stack, work, out, cov)
//! pub fn std_devs<T: Float>(cov, n, out) -> Result<(), Error>
//! ```
//!
//! Each input element has an [`Uncertainty`]: one `std_dev` for each component (independent
//! errors) or a full covariance matrix, row by row. Different input elements are independent. The
//! output `cov` is the covariance matrix of the result components, row-major (`n * n` values;
//! one value for [`norm_u`]); [`std_devs`] turns it into standard uncertainties.
//!
//! Method: the first derivative, `C_out = J C J^T`, where `J` is the Jacobian of the function.
//! The Jacobian of a product `a b` is `R_b` for `a` and `L_a` for `b` (the right and left
//! multiplication matrices of [`crate::matrix`]); of the inverse it is `-R_{a^-1} L_{a^-1}`; of
//! the norm `N(a) = sum_i w_i a_i^2` the row `2 w_i a_i`. For `exp` and `ln` the Jacobian is a
//! central difference of the function itself, in `f64`.
//!
//! The first derivative leaves out, for a product of independent `a` and `b`, the second-order
//! term of the variance: the sum over all pairs `i, j` of `var(a_i) var(b_j)` (each term has the
//! factor `s_ij^2` of the product coefficient, 0 or 1). It is small when the relative
//! uncertainties are small.
//!
//! In [`evaluate_u`] an input that occurs twice is one variable: each stack entry carries its
//! derivatives with respect to all components of all inputs, so `x * conj(x)` has the right
//! uncertainty. The value part is the result of the function without uncertainty, bit for bit.
//!
//! Citation: first-order propagation of uncertainty; read: none; locator: missing.

use crate::error::{check_element, check_out, invalid};
use crate::expression::{Evaluate, Step, check_expression, evaluate};
use crate::{Error, Float, MAX_DIM, Signature, cd, division, exp_log, matrix};

/// Matrices are `n * n` with `n <= 32` (larger signatures give an error naming `sig`).
const MAT: usize = 32 * 32;

/// The uncertainty of one input element.
#[derive(Clone, Copy, Debug)]
pub enum Uncertainty<'a, T> {
    /// One standard uncertainty for each component (independent errors).
    StdDev(&'a [T]),
    /// The covariance matrix of the components, row by row (`dim * dim` values).
    Covariance(&'a [T]),
}

fn bad_std() -> Error {
    invalid("std_dev", "must be finite and not negative")
}

fn short() -> Error {
    invalid("work", "too small for the expression")
}

fn too_large() -> Error {
    invalid("sig", "too large")
}

/// Writes the covariance of `u` (`n * n`, row-major, in `f64`) into `out` after checking it.
fn to_cov<T: Float>(n: usize, u: &Uncertainty<'_, T>, out: &mut [f64]) -> Result<(), Error> {
    let dest = out.get_mut(..n * n).ok_or_else(too_large)?;
    dest.fill(0.0);
    match *u {
        Uncertainty::StdDev(s) => {
            if s.len() != n {
                return Err(invalid("std_dev", "one value for each component"));
            }
            for (i, v) in s.iter().enumerate() {
                let v = v.to_f64();
                if !v.is_finite() || v < 0.0 {
                    return Err(bad_std());
                }
                *dest.get_mut(i * n + i).ok_or_else(bad_std)? = v * v;
            }
        }
        Uncertainty::Covariance(c) => {
            if c.len() != n * n {
                return Err(invalid(
                    "std_dev",
                    "a covariance matrix has dim * dim values",
                ));
            }
            for (d, v) in dest.iter_mut().zip(c) {
                *d = v.to_f64();
                if !d.is_finite() {
                    return Err(bad_std());
                }
            }
            for i in 0..n {
                let dii = *dest.get(i * n + i).ok_or_else(bad_std)?;
                if dii < 0.0 {
                    return Err(bad_std());
                }
                for j in 0..i {
                    let dij = *dest.get(i * n + j).ok_or_else(bad_std)?;
                    let dji = *dest.get(j * n + i).ok_or_else(bad_std)?;
                    let djj = *dest.get(j * n + j).ok_or_else(bad_std)?;
                    if (dij - dji).abs() > 1e-9 * (dij.abs() + dji.abs())
                        || dij * dij > dii * djj * (1.0 + 1e-9)
                    {
                        return Err(invalid(
                            "std_dev",
                            "the covariance must be symmetric and positive",
                        ));
                    }
                }
            }
        }
    }
    Ok(())
}

/// `out (r x m) = (add ? out : 0) + scale * a (r x n) * b (n x m)`.
fn gemm(a: &[f64], n: usize, b: &[f64], m: usize, out: &mut [f64], add: bool, scale: f64) {
    for (orow, arow) in out.chunks_mut(m).zip(a.chunks(n)) {
        if !add {
            orow.fill(0.0);
        }
        for (&x, brow) in arow.iter().zip(b.chunks(m)) {
            for (o, &y) in orow.iter_mut().zip(brow) {
                *o += scale * x * y;
            }
        }
    }
}

/// `out (r x r) (+)= j (r x c) cin (c x c) j^T`.
fn sandwich(j: &[f64], r: usize, c: usize, cin: &[f64], out: &mut [f64], add: bool) {
    let mut t = [0.0_f64; MAT];
    let mut jt = [0.0_f64; MAT];
    let j = j.get(..r * c).unwrap_or(&[]);
    let cin = cin.get(..c * c).unwrap_or(&[]);
    let t = t.get_mut(..r * c).unwrap_or_default();
    let jt = jt.get_mut(..r * c).unwrap_or_default();
    let out = out.get_mut(..r * r).unwrap_or_default();
    for (jcol, col) in jt.chunks_mut(r).enumerate() {
        for (v, row) in col.iter_mut().zip(j.chunks(c)) {
            *v = row.get(jcol).copied().unwrap_or(0.0);
        }
    }
    gemm(j, c, cin, c, t, false, 1.0);
    gemm(t, c, jt, r, out, add, 1.0);
}

fn to_f64s<T: Float>(a: &[T], out: &mut [f64]) {
    for (o, v) in out.iter_mut().zip(a) {
        *o = v.to_f64();
    }
}

fn store_cov<T: Float>(c: &[f64], r: usize, cov: &mut [T]) -> Result<(), Error> {
    check_out(cov, r * r).map_err(|_| invalid("cov", "must hold at least n * n values"))?;
    for (d, &v) in cov.iter_mut().zip(c.iter().take(r * r)) {
        *d = T::from_f64(v);
    }
    Ok(())
}

/// The standard uncertainties (square roots of the diagonal) of an `n * n` covariance matrix.
///
/// # Errors
/// [`Error::InvalidInput`] naming `cov` or `out` for a wrong length.
///
/// # Usage
///
/// Pass the signature, the inputs and their [`Uncertainty`] values; the covariance is written to `cov`.
///
/// # Examples
/// ```
/// use ricemath_algebras::uncertainty::std_devs;
/// let mut out = [0.0_f64];
/// std_devs(&[4.0_f64], 1, &mut out).unwrap();
/// assert_eq!(out[0], 2.0);
/// ```
///
/// # References
///
/// - method: `docs/methods/uncertainty.md#std_devs`
///
/// # See also
///
/// [`std_devs`] gives the standard uncertainties of a covariance matrix.
pub fn std_devs<T: Float>(cov: &[T], n: usize, out: &mut [T]) -> Result<(), Error> {
    if n.checked_mul(n).is_none_or(|m| cov.len() < m) {
        return Err(invalid("cov", "must hold n * n values"));
    }
    if out.len() < n {
        return Err(invalid("out", "must hold n values"));
    }
    if (0..n).any(|i| {
        cov.get(i * n + i)
            .is_some_and(|v| v.partial_cmp(&T::ZERO).is_none())
    }) {
        return Err(invalid("cov", "the variances must not be NaN"));
    }
    for (i, o) in out.iter_mut().take(n).enumerate() {
        let v = cov.get(i * n + i).copied().unwrap_or(T::ZERO);
        *o = if v > T::ZERO { v.sqrt() } else { T::ZERO };
    }
    Ok(())
}

/// Checks `a`, loads it as `f64` and loads its covariance.
fn load<T: Float>(
    sig: &Signature,
    name: &'static str,
    a: &[T],
    u: &Uncertainty<'_, T>,
    av: &mut [f64],
    cv: &mut [f64],
) -> Result<(), Error> {
    check_element(sig, name, a)?;
    to_f64s(a, av);
    to_cov(sig.dim(), u, cv)
}

/// The Jacobian of the inverse at `a` (`n * n`) in `j`.
fn inverse_jacobian(sig: &Signature, a: &[f64], j: &mut [f64]) -> Result<(), Error> {
    let n = sig.dim();
    let mut inv = [0.0_f64; MAX_DIM];
    let inv = inv.get_mut(..n).ok_or_else(too_large)?;
    division::inverse(sig, a, inv)?;
    let mut l = [0.0_f64; MAT];
    let mut r = [0.0_f64; MAT];
    matrix::left_mul_matrix(sig, inv, &mut l)?;
    matrix::right_mul_matrix(sig, inv, &mut r)?;
    gemm(&r, n, &l, n, j, false, -1.0);
    Ok(())
}

/// The product `a b` and its covariance `R_b C_a R_b^T + L_a C_b L_a^T`.
///
/// # Errors
/// [`Error::InvalidInput`] naming `a`, `b`, `out`, `std_dev` or `cov`; [`Error::NoValue`] as
/// [`cd::mul`].
///
/// # Usage
///
/// Pass the signature, the inputs and their [`Uncertainty`] values; the covariance is written to `cov`.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, uncertainty::*};
/// let sig = Signature::REAL;
/// let z = Uncertainty::StdDev(&[0.0_f64]);
/// let mut out = [0.0_f64];
/// let mut cov = [1.0_f64];
/// mul_u(&sig, &[2.0], &z, &[3.0], &z, &mut out, &mut cov).unwrap();
/// assert_eq!(cov[0], 0.0);
/// ```
///
/// # References
///
/// - method: `docs/methods/uncertainty.md#mul_u`
///
/// # See also
///
/// [`std_devs`] gives the standard uncertainties of a covariance matrix.
pub fn mul_u<T: Float>(
    sig: &Signature,
    a: &[T],
    ua: &Uncertainty<'_, T>,
    b: &[T],
    ub: &Uncertainty<'_, T>,
    out: &mut [T],
    cov: &mut [T],
) -> Result<(), Error> {
    let n = sig.dim();
    let (mut av, mut bv) = ([0.0_f64; MAX_DIM], [0.0_f64; MAX_DIM]);
    let (mut ca, mut cb) = ([0.0_f64; MAT], [0.0_f64; MAT]);
    load(sig, "a", a, ua, &mut av, &mut ca)?;
    load(sig, "b", b, ub, &mut bv, &mut cb)?;
    cd::mul(sig, a, b, out)?;
    let mut m = [0.0_f64; MAT];
    let mut c = [0.0_f64; MAT];
    matrix::right_mul_matrix(sig, bv.get(..n).unwrap_or_default(), &mut m)?;
    sandwich(&m, n, n, &ca, &mut c, false);
    matrix::left_mul_matrix(sig, av.get(..n).unwrap_or_default(), &mut m)?;
    sandwich(&m, n, n, &cb, &mut c, true);
    store_cov(&c, n, cov)
}

/// The norm `N(a)`; `cov[0]` receives its variance.
///
/// # Errors
/// As [`cd::norm`], and `std_dev` or `cov` for a bad uncertainty or a short `cov`.
///
/// # Usage
///
/// Pass the signature, the inputs and their [`Uncertainty`] values; the covariance is written to `cov`.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, uncertainty::*};
/// let sig = Signature::REAL;
/// let z = Uncertainty::StdDev(&[0.0_f64]);
/// let mut out = [0.0_f64];
/// let mut cov = [1.0_f64];
/// let n = norm_u(&sig, &[3.0], &z, &mut cov).unwrap();
/// assert_eq!(n, 9.0);
/// assert_eq!(cov[0], 0.0);
/// ```
///
/// # References
///
/// - method: `docs/methods/uncertainty.md#norm_u`
///
/// # See also
///
/// [`std_devs`] gives the standard uncertainties of a covariance matrix.
pub fn norm_u<T: Float>(
    sig: &Signature,
    a: &[T],
    ua: &Uncertainty<'_, T>,
    cov: &mut [T],
) -> Result<T, Error> {
    let n = sig.dim();
    let (mut av, mut ca) = ([0.0_f64; MAX_DIM], [0.0_f64; MAT]);
    load(sig, "a", a, ua, &mut av, &mut ca)?;
    let value = cd::norm(sig, a)?;
    let mut g = [0.0_f64; MAX_DIM];
    for (i, (gi, ai)) in g.iter_mut().zip(av.iter()).enumerate().take(n) {
        *gi = 2.0 * f64::from(sig.weight(i)) * ai;
    }
    let mut c = [0.0_f64; 1];
    sandwich(&g, 1, n, &ca, &mut c, false);
    store_cov(&c, 1, cov)?;
    Ok(value)
}

/// The inverse of `a` and its covariance.
///
/// # Errors
/// As [`division::inverse`], and `std_dev` or `cov`.
///
/// # Usage
///
/// Pass the signature, the inputs and their [`Uncertainty`] values; the covariance is written to `cov`.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, uncertainty::*};
/// let sig = Signature::REAL;
/// let z = Uncertainty::StdDev(&[0.0_f64]);
/// let mut out = [0.0_f64];
/// let mut cov = [1.0_f64];
/// inverse_u(&sig, &[2.0], &z, &mut out, &mut cov).unwrap();
/// assert_eq!(cov[0], 0.0);
/// ```
///
/// # References
///
/// - method: `docs/methods/uncertainty.md#inverse_u`
///
/// # See also
///
/// [`std_devs`] gives the standard uncertainties of a covariance matrix.
pub fn inverse_u<T: Float>(
    sig: &Signature,
    a: &[T],
    ua: &Uncertainty<'_, T>,
    out: &mut [T],
    cov: &mut [T],
) -> Result<(), Error> {
    let n = sig.dim();
    let (mut av, mut ca) = ([0.0_f64; MAX_DIM], [0.0_f64; MAT]);
    load(sig, "a", a, ua, &mut av, &mut ca)?;
    division::inverse(sig, a, out)?;
    let mut j = [0.0_f64; MAT];
    inverse_jacobian(sig, av.get(..n).unwrap_or_default(), &mut j)?;
    let mut c = [0.0_f64; MAT];
    sandwich(&j, n, n, &ca, &mut c, false);
    store_cov(&c, n, cov)
}

fn quotient_u<T: Float>(
    sig: &Signature,
    a: &[T],
    ua: &Uncertainty<'_, T>,
    b: &[T],
    ub: &Uncertainty<'_, T>,
    out: &mut [T],
    cov: &mut [T],
    right: bool,
) -> Result<(), Error> {
    let n = sig.dim();
    let (mut av, mut bv) = ([0.0_f64; MAX_DIM], [0.0_f64; MAX_DIM]);
    let (mut ca, mut cb) = ([0.0_f64; MAT], [0.0_f64; MAT]);
    load(sig, "a", a, ua, &mut av, &mut ca)?;
    load(sig, "b", b, ub, &mut bv, &mut cb)?;
    if right {
        division::div_right(sig, a, b, out)?;
    } else {
        division::div_left(sig, a, b, out)?;
    }
    let mut inv = [0.0_f64; MAX_DIM];
    let inv = inv.get_mut(..n).ok_or_else(too_large)?;
    division::inverse(sig, bv.get(..n).unwrap_or_default(), inv)?;
    // right: a inv(b): d/da = R_inv, d/db = L_a J_inv.
    // left: inv(b) a: d/da = L_inv, d/db = R_a J_inv.
    let mut m = [0.0_f64; MAT];
    let mut c = [0.0_f64; MAT];
    if right {
        matrix::right_mul_matrix(sig, inv, &mut m)?;
    } else {
        matrix::left_mul_matrix(sig, inv, &mut m)?;
    }
    sandwich(&m, n, n, &ca, &mut c, false);
    let mut ji = [0.0_f64; MAT];
    inverse_jacobian(sig, bv.get(..n).unwrap_or_default(), &mut ji)?;
    if right {
        matrix::left_mul_matrix(sig, av.get(..n).unwrap_or_default(), &mut m)?;
    } else {
        matrix::right_mul_matrix(sig, av.get(..n).unwrap_or_default(), &mut m)?;
    }
    let mut jb = [0.0_f64; MAT];
    gemm(&m, n, &ji, n, &mut jb, false, 1.0);
    sandwich(&jb, n, n, &cb, &mut c, true);
    store_cov(&c, n, cov)
}

/// The right quotient `a inverse(b)` and its covariance.
///
/// # Errors
/// As [`division::div_right`], and `std_dev` or `cov`.
///
/// # Usage
///
/// Pass the signature, the inputs and their [`Uncertainty`] values; the covariance is written to `cov`.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, uncertainty::*};
/// let sig = Signature::REAL;
/// let z = Uncertainty::StdDev(&[0.0_f64]);
/// let mut out = [0.0_f64];
/// let mut cov = [1.0_f64];
/// div_right_u(&sig, &[6.0], &z, &[2.0], &z, &mut out, &mut cov).unwrap();
/// assert_eq!(cov[0], 0.0);
/// ```
///
/// # References
///
/// - method: `docs/methods/uncertainty.md#div_right_u`
///
/// # See also
///
/// [`std_devs`] gives the standard uncertainties of a covariance matrix.
pub fn div_right_u<T: Float>(
    sig: &Signature,
    a: &[T],
    ua: &Uncertainty<'_, T>,
    b: &[T],
    ub: &Uncertainty<'_, T>,
    out: &mut [T],
    cov: &mut [T],
) -> Result<(), Error> {
    quotient_u(sig, a, ua, b, ub, out, cov, true)
}

/// The left quotient `inverse(b) a` and its covariance.
///
/// # Errors
/// As [`division::div_left`], and `std_dev` or `cov`.
///
/// # Usage
///
/// Pass the signature, the inputs and their [`Uncertainty`] values; the covariance is written to `cov`.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, uncertainty::*};
/// let sig = Signature::REAL;
/// let z = Uncertainty::StdDev(&[0.0_f64]);
/// let mut out = [0.0_f64];
/// let mut cov = [1.0_f64];
/// div_left_u(&sig, &[6.0], &z, &[2.0], &z, &mut out, &mut cov).unwrap();
/// assert_eq!(cov[0], 0.0);
/// ```
///
/// # References
///
/// - method: `docs/methods/uncertainty.md#div_left_u`
///
/// # See also
///
/// [`std_devs`] gives the standard uncertainties of a covariance matrix.
pub fn div_left_u<T: Float>(
    sig: &Signature,
    a: &[T],
    ua: &Uncertainty<'_, T>,
    b: &[T],
    ub: &Uncertainty<'_, T>,
    out: &mut [T],
    cov: &mut [T],
) -> Result<(), Error> {
    quotient_u(sig, a, ua, b, ub, out, cov, false)
}

type Elementary = fn(&Signature, &[f64], &mut [f64]) -> Result<(), Error>;
type Plain<T> = fn(&Signature, &[T], &mut [T]) -> Result<(), Error>;

/// The Jacobian (`n * n`) of `f` at `a` by central differences in `f64`.
fn numeric_jacobian(sig: &Signature, f: Elementary, a: &[f64], j: &mut [f64]) -> Result<(), Error> {
    let n = sig.dim();
    let scale = a.iter().fold(1.0_f64, |m, v| m.max(v.abs()));
    let h = 6.0e-6 * scale;
    let mut ap = [0.0_f64; MAX_DIM];
    let mut am = [0.0_f64; MAX_DIM];
    let mut fp = [0.0_f64; MAX_DIM];
    let mut fm = [0.0_f64; MAX_DIM];
    for k in 0..n {
        ap.copy_from_slice(&[0.0; MAX_DIM]);
        am.copy_from_slice(&[0.0; MAX_DIM]);
        for (d, s) in ap.iter_mut().zip(a) {
            *d = *s;
        }
        for (d, s) in am.iter_mut().zip(a) {
            *d = *s;
        }
        *ap.get_mut(k).ok_or_else(too_large)? += h;
        *am.get_mut(k).ok_or_else(too_large)? -= h;
        f(
            sig,
            ap.get(..n).ok_or_else(too_large)?,
            fp.get_mut(..n).ok_or_else(too_large)?,
        )?;
        f(
            sig,
            am.get(..n).ok_or_else(too_large)?,
            fm.get_mut(..n).ok_or_else(too_large)?,
        )?;
        for (i, (p, m)) in fp.iter().zip(fm.iter()).enumerate().take(n) {
            *j.get_mut(i * n + k).ok_or_else(too_large)? = (p - m) / (2.0 * h);
        }
    }
    Ok(())
}

fn elementary_u<T: Float>(
    sig: &Signature,
    a: &[T],
    ua: &Uncertainty<'_, T>,
    out: &mut [T],
    cov: &mut [T],
    value: Plain<T>,
    shadow: Elementary,
) -> Result<(), Error> {
    let n = sig.dim();
    let (mut av, mut ca) = ([0.0_f64; MAX_DIM], [0.0_f64; MAT]);
    load(sig, "a", a, ua, &mut av, &mut ca)?;
    value(sig, a, out)?;
    let mut j = [0.0_f64; MAT];
    numeric_jacobian(sig, shadow, av.get(..n).unwrap_or_default(), &mut j)?;
    let mut c = [0.0_f64; MAT];
    sandwich(&j, n, n, &ca, &mut c, false);
    store_cov(&c, n, cov)
}

/// `exp(a)` and its covariance.
///
/// # Errors
/// As [`exp_log::exp`], and `std_dev` or `cov`.
///
/// # Usage
///
/// Pass the signature, the inputs and their [`Uncertainty`] values; the covariance is written to `cov`.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, uncertainty::*};
/// let sig = Signature::REAL;
/// let z = Uncertainty::StdDev(&[0.0_f64]);
/// let mut out = [0.0_f64];
/// let mut cov = [1.0_f64];
/// exp_u(&sig, &[1.0], &z, &mut out, &mut cov).unwrap();
/// assert_eq!(cov[0], 0.0);
/// ```
///
/// # References
///
/// - method: `docs/methods/uncertainty.md#exp_u`
///
/// # See also
///
/// [`std_devs`] gives the standard uncertainties of a covariance matrix.
pub fn exp_u<T: Float>(
    sig: &Signature,
    a: &[T],
    ua: &Uncertainty<'_, T>,
    out: &mut [T],
    cov: &mut [T],
) -> Result<(), Error> {
    elementary_u(sig, a, ua, out, cov, exp_log::exp::<T>, exp_log::exp::<f64>)
}

/// `ln(a)` and its covariance.
///
/// # Errors
/// As [`exp_log::ln`], and `std_dev` or `cov`.
///
/// # Usage
///
/// Pass the signature, the inputs and their [`Uncertainty`] values; the covariance is written to `cov`.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, uncertainty::*};
/// let sig = Signature::REAL;
/// let z = Uncertainty::StdDev(&[0.0_f64]);
/// let mut out = [0.0_f64];
/// let mut cov = [1.0_f64];
/// ln_u(&sig, &[2.0], &z, &mut out, &mut cov).unwrap();
/// assert_eq!(cov[0], 0.0);
/// ```
///
/// # References
///
/// - method: `docs/methods/uncertainty.md#ln_u`
///
/// # See also
///
/// [`std_devs`] gives the standard uncertainties of a covariance matrix.
pub fn ln_u<T: Float>(
    sig: &Signature,
    a: &[T],
    ua: &Uncertainty<'_, T>,
    out: &mut [T],
    cov: &mut [T],
) -> Result<(), Error> {
    elementary_u(sig, a, ua, out, cov, exp_log::ln::<T>, exp_log::ln::<f64>)
}

/// The number of `f64` values that `work` of [`evaluate_u`] needs: `depth * dim` values and
/// `(depth + 1) * dim * (inputs * dim)` derivatives.
///
/// # Errors
/// [`Error::InvalidInput`] naming `steps` for a bad expression.
///
/// # Usage
///
/// Pass the signature, the inputs and their [`Uncertainty`] values; the covariance is written to `cov`.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, expression::Step, uncertainty::evaluate_u_work_len};
/// let steps = [Step::Input(0), Step::Input(0), Step::Mul];
/// assert!(evaluate_u_work_len(&Signature::REAL, &steps, 1).unwrap() > 0);
/// ```
///
/// # References
///
/// - method: `docs/methods/uncertainty.md#evaluate_u_work_len`
///
/// # See also
///
/// [`std_devs`] gives the standard uncertainties of a covariance matrix.
pub fn evaluate_u_work_len(
    sig: &Signature,
    steps: &[Step],
    input_count: usize,
) -> Result<usize, Error> {
    let depth = check_expression(steps, input_count).map_err(|e| invalid("steps", e.reason))?;
    let n = sig.dim();
    Ok(depth * n + (depth + 1) * n * input_count * n)
}

/// `j (n x width) = m (n x n) * j`, in place.
fn apply_in_place(m: &[f64], n: usize, j: &mut [f64], width: usize) -> Result<(), Error> {
    let mut col = [0.0_f64; MAX_DIM];
    for c in 0..width {
        for (r, slot) in col.iter_mut().enumerate().take(n) {
            *slot = *j.get(r * width + c).ok_or_else(short)?;
        }
        for (r, mrow) in m.chunks(n).enumerate().take(n) {
            let v: f64 = mrow.iter().zip(col.iter()).map(|(x, y)| x * y).sum();
            *j.get_mut(r * width + c).ok_or_else(short)? = v;
        }
    }
    Ok(())
}

/// Evaluates `steps` on `inputs` (as [`evaluate`]) and gives the covariance of the result. An
/// input that occurs twice is one variable. `stack` is the stack of [`evaluate`]; `work` holds
/// [`evaluate_u_work_len`] values; `uncertainties` has one entry for each input.
///
/// # Errors
/// As [`evaluate`], and `std_dev`, `cov` or `work` for bad or short arguments.
///
/// # Usage
///
/// Pass the signature, the inputs and their [`Uncertainty`] values; the covariance is written to `cov`.
///
/// # Examples
/// ```
/// use ricemath_algebras::{Signature, expression::Step, uncertainty::*};
/// let sig = Signature::REAL;
/// let steps = [Step::Input(0), Step::Input(0), Step::Mul];
/// let mut work = vec![0.0_f64; evaluate_u_work_len(&sig, &steps, 1).unwrap()];
/// let (mut stack, mut out, mut cov) = ([0.0_f64; 8], [0.0_f64], [1.0_f64]);
/// let x = [2.0_f64];
/// evaluate_u(&sig, &steps, &[&x], &[Uncertainty::StdDev(&[0.0])], &mut stack, &mut work, &mut out, &mut cov).unwrap();
/// assert_eq!(out[0], 4.0);
/// assert_eq!(cov[0], 0.0);
/// ```
///
/// # References
///
/// - method: `docs/methods/uncertainty.md#evaluate_u`
///
/// # See also
///
/// [`std_devs`] gives the standard uncertainties of a covariance matrix.
pub fn evaluate_u<T: Float + Evaluate>(
    sig: &Signature,
    steps: &[Step],
    inputs: &[&[T]],
    uncertainties: &[Uncertainty<'_, T>],
    stack: &mut [T],
    work: &mut [f64],
    out: &mut [T],
    cov: &mut [T],
) -> Result<(), Error> {
    let n = sig.dim();
    let k = inputs.len();
    let width = k * n;
    let depth = check_expression(steps, k).map_err(|e| invalid("steps", e.reason))?;
    if uncertainties.len() != k {
        return Err(invalid("std_dev", "one uncertainty for each input"));
    }
    if work.len() < evaluate_u_work_len(sig, steps, k)? {
        return Err(short());
    }
    check_out(cov, n * n).map_err(|_| invalid("cov", "must hold at least n * n values"))?;
    let mut cin = [0.0_f64; MAT];
    for x in inputs {
        check_element(sig, "inputs", x)?;
    }
    for u in uncertainties {
        to_cov(n, u, &mut cin)?;
    }
    evaluate(sig, steps, inputs, stack, out)?;
    let (vals, jacs) = work.split_at_mut(depth * n);
    let dims = Dims { n, width };
    let mut sp = 0usize;
    for s in steps {
        match *s {
            Step::Input(i) => {
                let x = inputs.get(i).ok_or_else(|| invalid("inputs", "missing"))?;
                push_input(&dims, sp, i, x, vals, jacs)?;
                sp += 1;
            }
            Step::Add | Step::Sub | Step::Mul => {
                binary_step(sig, &dims, *s, sp, vals, jacs)?;
                sp -= 1;
            }
            Step::Neg | Step::Conj | Step::Inv => unary_step(sig, &dims, *s, sp, vals, jacs)?,
        }
    }
    // C = sum over the inputs of J_i C_i J_i^T.
    let jr = jacs.get(..dims.slot()).ok_or_else(short)?;
    let mut c = [0.0_f64; MAT];
    for (i, u) in uncertainties.iter().enumerate() {
        to_cov(n, u, &mut cin)?;
        let mut jm = [0.0_f64; MAT];
        for (dst, src) in jm.chunks_mut(n).zip(jr.chunks(width)) {
            dst.copy_from_slice(src.get(i * n..(i + 1) * n).ok_or_else(short)?);
        }
        sandwich(&jm, n, n, &cin, &mut c, i > 0);
    }
    store_cov(&c, n, cov)
}

/// The sizes of the stack entries of [`evaluate_u`].
struct Dims {
    n: usize,
    width: usize,
}

impl Dims {
    fn slot(&self) -> usize {
        self.n * self.width
    }
}

fn push_input<T: Float>(
    d: &Dims,
    sp: usize,
    input: usize,
    x: &[T],
    vals: &mut [f64],
    jacs: &mut [f64],
) -> Result<(), Error> {
    let n = d.n;
    to_f64s(x, vals.get_mut(sp * n..(sp + 1) * n).ok_or_else(short)?);
    let jr = jacs
        .get_mut(sp * d.slot()..(sp + 1) * d.slot())
        .ok_or_else(short)?;
    jr.fill(0.0);
    for k in 0..n {
        *jr.get_mut(k * d.width + input * n + k).ok_or_else(short)? = 1.0;
    }
    Ok(())
}

/// Pops two entries (`sp` is the stack size before) and pushes the result in the lower one.
fn binary_step(
    sig: &Signature,
    d: &Dims,
    step: Step,
    sp: usize,
    vals: &mut [f64],
    jacs: &mut [f64],
) -> Result<(), Error> {
    let (n, width, slot_len) = (d.n, d.width, d.slot());
    let (head, tail) = jacs.split_at_mut((sp - 1) * slot_len);
    let ja = head.get_mut((sp - 2) * slot_len..).ok_or_else(short)?;
    let (jb, tmp) = tail.split_at_mut(slot_len);
    let tmp = tmp.get_mut(..slot_len).ok_or_else(short)?;
    let (va, vb) = vals
        .get((sp - 2) * n..sp * n)
        .ok_or_else(short)?
        .split_at(n);
    let mut r = [0.0_f64; MAX_DIM];
    let rv = r.get_mut(..n).ok_or_else(too_large)?;
    match step {
        Step::Add | Step::Sub => {
            let sign = if step == Step::Add { 1.0 } else { -1.0 };
            for (x, y) in ja.iter_mut().zip(jb.iter()) {
                *x += sign * y;
            }
            for ((o, x), y) in rv.iter_mut().zip(va).zip(vb) {
                *o = x + sign * y;
            }
        }
        _ => {
            let mut m = [0.0_f64; MAT];
            matrix::right_mul_matrix(sig, vb, &mut m)?;
            gemm(&m, n, ja, width, tmp, false, 1.0);
            matrix::left_mul_matrix(sig, va, &mut m)?;
            gemm(&m, n, jb, width, tmp, true, 1.0);
            ja.get_mut(..slot_len)
                .ok_or_else(short)?
                .copy_from_slice(tmp);
            cd::mul(sig, va, vb, rv)?;
        }
    }
    vals.get_mut((sp - 2) * n..(sp - 1) * n)
        .ok_or_else(short)?
        .copy_from_slice(rv);
    Ok(())
}

/// Replaces the top entry (`sp` is the stack size) by its negative, conjugate or inverse.
fn unary_step(
    sig: &Signature,
    d: &Dims,
    step: Step,
    sp: usize,
    vals: &mut [f64],
    jacs: &mut [f64],
) -> Result<(), Error> {
    let (n, width, slot_len) = (d.n, d.width, d.slot());
    let jr = jacs
        .get_mut((sp - 1) * slot_len..sp * slot_len)
        .ok_or_else(short)?;
    let va = vals.get_mut((sp - 1) * n..sp * n).ok_or_else(short)?;
    match step {
        Step::Neg => {
            for x in jr.iter_mut().chain(va.iter_mut()) {
                *x = -*x;
            }
        }
        Step::Conj => {
            for jrow in jr.chunks_mut(width).skip(1) {
                for x in jrow.iter_mut() {
                    *x = -*x;
                }
            }
            for x in va.iter_mut().skip(1) {
                *x = -*x;
            }
        }
        _ => {
            let mut jm = [0.0_f64; MAT];
            inverse_jacobian(sig, va, &mut jm)?;
            apply_in_place(&jm, n, jr, width)?;
            let mut inv = [0.0_f64; MAX_DIM];
            let inv = inv.get_mut(..n).ok_or_else(too_large)?;
            division::inverse(sig, va, inv)?;
            va.copy_from_slice(inv);
        }
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/uncertainty.rs"]
mod forms;
pub use forms::*;

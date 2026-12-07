//! The core operations of every Cayley-Dickson algebra: the product of two basis elements,
//! the product, the conjugate and the norm (seed, complete).
//!
//! An element of the algebra of a [`Signature`] `sig` is a slice of `sig.dim()` coefficients
//! (index `i` is the coefficient of the basis element `e_i`). The functions take `i64` (exact,
//! checked), `f32` and `f64`. Results go into a caller slice: there is no allocation.
//!
//! Method (design point C5 of `PLAN.md`): the product of two basis elements is
//! `e_i e_j = s(i, j) e_(i xor j)` with a sign `s` in {-1, 0, 1} that [`basis_product`] finds
//! from the top level down (the rule is in its doc). The product of two elements is the double
//! sum `(a b)_(i xor j) += s(i, j) a_i b_j`, `i` outer and `j` inner, ascending, with every
//! operation checked.
//!
//! ```
//! use ricemath_algebras::{Signature, cd};
//! let q = Signature::QUATERNION;
//! // i j = k
//! assert_eq!(cd::basis_product(&q, 1, 2), Ok((1, 3)));
//! let (a, b) = ([1_i64, 2, 3, 4], [5_i64, 6, 7, 8]);
//! let mut ab = [0_i64; 4];
//! cd::mul(&q, &a, &b, &mut ab).unwrap();
//! assert_eq!(ab, [-60, 12, 30, 24]);
//! assert_eq!(cd::norm(&q, &a), Ok(30));
//! ```

use crate::error::{Error, check_element, check_out, fit, invalid};
use crate::scalar::Scalar;
use crate::signature::Signature;

/// The product of the basis elements `e_i e_j = s e_k` as `(s, k)`: `k = i xor j`, and the sign
/// `s` is -1, 0 or 1 (0 only when a gamma of the signature is 0).
///
/// Rule, from level `m = sig.levels()` down to level 1, with `h = 2^(k-1)` at level `k`, `s = 1`
/// at the start, and `i, j` replaced by their low parts `i mod h, j mod h` at each level:
///
/// ```text
/// i < h, j < h:  (e_i, 0)(e_j, 0) = (e_i e_j, 0)          go on with (i, j)
/// i < h, j >= h: (e_i, 0)(0, e_j) = (0, e_j e_i)          go on with (j, i)
/// i >= h, j < h: (0, e_i)(e_j, 0) = (0, e_i e_j*)         s = -s when j != 0; go on with (i, j)
/// i >= h, j >= h: (0, e_i)(0, e_j) = (g_k e_j* e_i, 0)    s = s g_k, and -s when j != 0;
///                                                         go on with (j, i)
/// ```
///
/// At level 0, `e_0 e_0 = 1`.
///
/// # Usage
///
/// Use for a multiplication table or a single pair of basis elements; use [`mul`] for
/// whole elements. The dimensionless basis indices `i` and `j` must be in `0..sig.dim()`.
/// A zero sign denotes a zero product; the returned index alone does not imply a nonzero term.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `i` or `j` outside `0..sig.dim()`, checked in that order.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::{Signature, basis_product};
/// // Quaternion basis units: j i = -k.
/// assert_eq!(basis_product(&Signature::QUATERNION, 2, 1), Ok((-1, 3)));
/// ```
///
/// # See also
///
/// [`mul`] multiplies whole elements; [`conj`] conjugates an element.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use for a multiplication table or a single pair of basis elements; use [`mul`] for whole elements. The dimensionless basis indices `i` and `j` must be in `0..sig.dim()`. A zero sign denotes a zero product; the returned index alone does  <<cut 25 chars by kit>>
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use for a multiplication table or a single pair of basis elements; use [`mul`] for whole elements. The dimensionless basis indices `i` and `j` must be in `0..sig.dim()`. A zero sign denotes a zero product; the returned index alone does not imply a nonzero term.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use for a multiplication table or a single pair of basis elements; use [`mul`] for whole elements. The dimensionless basis indices `i` and `j` must be in `0..sig.dim()`. A zero sign denotes a zero product; the returned index alone does not imply a nonzero term.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
pub fn basis_product(sig: &Signature, i: usize, j: usize) -> Result<(i8, usize), Error> {
    let n = sig.dim();
    if i >= n {
        return Err(invalid("i", "must be below the dimension of the signature"));
    }
    if j >= n {
        return Err(invalid("j", "must be below the dimension of the signature"));
    }
    Ok((sign(sig, i, j), i ^ j))
}

/// The sign of `e_i e_j` (the rule of [`basis_product`]); `i, j < sig.dim()`.
pub(crate) fn sign(sig: &Signature, i: usize, j: usize) -> i8 {
    let (mut x, mut y, mut s) = (i, j, 1_i8);
    for k in (1..=sig.levels()).rev() {
        let h = 1_usize << (k - 1);
        let (xh, yh) = (x & h != 0, y & h != 0);
        x &= h - 1;
        y &= h - 1;
        match (xh, yh) {
            (false, false) => {}
            (false, true) => core::mem::swap(&mut x, &mut y),
            (true, false) => {
                if y != 0 {
                    s = -s;
                }
            }
            (true, true) => {
                s *= sig.gamma(k);
                if y != 0 {
                    s = -s;
                }
                core::mem::swap(&mut x, &mut y);
            }
        }
        if s == 0 {
            return 0;
        }
    }
    s
}

/// Adds `s v` to `acc` with checked operations (`s` in {-1, 0, 1}).
fn add_signed<S: Scalar>(acc: S, s: i8, v: S) -> Result<S, Error> {
    match s {
        1 => fit(acc.checked_add(v)),
        -1 => fit(acc.checked_sub(v)),
        _ => Ok(acc),
    }
}

/// The product `out = a b` in the algebra of `sig`.
///
/// `a` and `b` have `sig.dim()` coefficients; the product goes into the first `sig.dim()`
/// values of `out`. Method: the double sum of the module doc, `i` outer and `j` inner, each
/// product `a_i b_j` and each sum checked.
///
/// # Usage
///
/// Use for the ordered product of two elements; use [`basis_product`] for basis units.
/// Coefficients are algebra coordinates, with no imposed physical units; `a` and `b` must
/// have exactly `sig.dim()` entries, finite for `f32` and `f64`. `out` needs at least that many.
/// Do not swap operands or regroup products without checking the algebra's properties.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a wrong-length `a` or `b`, a NaN or infinite coefficient,
/// or an `out` shorter than `sig.dim()`, checked in argument order.
/// [`Error::NoValue`] if a product or partial sum overflows `i64` or becomes nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::{Signature, mul};
/// // Multiply two dual numbers, where e^2 = 0.
/// let mut out = [0_i64; 2];
/// mul(&Signature::DUAL, &[1, 2], &[3, 4], &mut out).unwrap();
/// assert_eq!(out, [3, 10]);
/// ```
///
/// # See also
///
/// [`basis_product`] multiplies basis units; [`conj`] changes vector signs;
/// [`crate::div_right`] multiplies by the inverse of the right operand.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use for the ordered product of two elements; use [`basis_product`] for basis units. Coefficients are algebra coordinates, with no imposed physical units; `a` and `b` must have exactly `sig.dim()` entries, finite for `f32` and `f64`. `ou <<cut 112 chars by kit>>
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use for the ordered product of two elements; use [`basis_product`] for basis units. Coefficients are algebra coordinates, with no imposed physical units; `a` and `b` must have exactly `sig.dim()` entries, finite for `f32` and `f64`. `out` needs at least that many. Do not swap operands or regroup products without checking the algebra's properties.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use for the ordered product of two elements; use [`basis_product`] for basis units. Coefficients are algebra coordinates, with no imposed physical units; `a` and `b` must have exactly `sig.dim()` entries, finite for `f32` and `f64`. `out` needs at least that many. Do not swap operands or regroup products without checking the algebra's properties.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
pub fn mul<S: Scalar>(sig: &Signature, a: &[S], b: &[S], out: &mut [S]) -> Result<(), Error> {
    check_element(sig, "a", a)?;
    check_element(sig, "b", b)?;
    let n = sig.dim();
    check_out(out, n)?;
    let mut acc = [S::ZERO; crate::MAX_DIM];
    for (i, &ai) in a.iter().enumerate() {
        for (j, &bj) in b.iter().enumerate() {
            let s = sign(sig, i, j);
            if s == 0 {
                continue;
            }
            let p = fit(ai.checked_mul(bj))?;
            if let Some(slot) = acc.get_mut(i ^ j) {
                *slot = add_signed(*slot, s, p)?;
            }
        }
    }
    for (o, &v) in out.iter_mut().zip(acc.iter().take(n)) {
        *o = v;
    }
    Ok(())
}

/// The conjugate `out = a*`: the coefficient of `e_0` is kept, every other coefficient changes
/// its sign.
///
/// # Usage
///
/// Use to reverse the vector part of an element; use [`crate::inverse`] for an inverse.
/// Coefficients are algebra coordinates, with no imposed physical units. `a` must contain
/// exactly `sig.dim()` entries, finite for `f32` and `f64`; `out` needs at least that many.
/// Conjugation alone is not inversion: the norm also matters.
///
/// # Errors
///
/// [`Error::InvalidInput`] for wrong-length `a`, a NaN or infinite coefficient, or a short
/// `out`, checked in that order. [`Error::NoValue`] if a vector coefficient is `i64::MIN`,
/// whose negative cannot be represented; the real coefficient is never negated.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::{Signature, conj};
/// let mut out = [0_i64; 4];
/// conj(&Signature::QUATERNION, &[1, 2, 3, 4], &mut out).unwrap();
/// assert_eq!(out, [1, -2, -3, -4]);
/// ```
///
/// # See also
///
/// [`norm`] gives the scalar product with the conjugate;
/// [`crate::inverse`] also divides by the norm; [`mul`] multiplies elements.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use to reverse the vector part of an element; use [`crate::inverse`] for an inverse. Coefficients are algebra coordinates, with no imposed physical units. `a` must contain exactly `sig.dim()` entries, finite for `f32` and `f64`; `out` n <<cut 83 chars by kit>>
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use to reverse the vector part of an element; use [`crate::inverse`] for an inverse. Coefficients are algebra coordinates, with no imposed physical units. `a` must contain exactly `sig.dim()` entries, finite for `f32` and `f64`; `out` needs at least that many. Conjugation alone is not inversion: the norm also matters.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use to reverse the vector part of an element; use [`crate::inverse`] for an inverse. Coefficients are algebra coordinates, with no imposed physical units. `a` must contain exactly `sig.dim()` entries, finite for `f32` and `f64`; `out` needs at least that many. Conjugation alone is not inversion: the norm also matters.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
pub fn conj<S: Scalar>(sig: &Signature, a: &[S], out: &mut [S]) -> Result<(), Error> {
    check_element(sig, "a", a)?;
    check_out(out, sig.dim())?;
    for (i, (o, &v)) in out.iter_mut().zip(a).enumerate() {
        *o = if i == 0 { v } else { fit(v.checked_neg())? };
    }
    Ok(())
}

/// The norm `N(a) = a a*` (a real number): `N(a) = sum_i w_i a_i^2`, where the weight `w_i` is
/// the product of `-g_k` over the set bits `k - 1` of `i` (so `N((x, y)) = N(x) - g_k N(y)`).
/// The norm of the standard algebras is the sum of the squares; it is indefinite in the split
/// algebras and degenerate when a gamma is 0. This is the squared modulus, not its root.
///
/// Method: the terms `w_i a_i^2` with `w_i != 0`, summed for `i` ascending, every operation
/// checked.
///
/// # Usage
///
/// Use for the scalar quadratic norm; use [`mul`] for an element-valued product.
/// `a` must have exactly `sig.dim()` coefficients, finite for `f32` and `f64`.
/// The result has squared coefficient units if coefficients carry units.
/// Do not take it as a Euclidean length: it is squared, and split or degenerate
/// signatures allow negative or zero norms for nonzero elements.
///
/// # Errors
///
/// [`Error::InvalidInput`] for wrong-length `a` or a NaN or infinite coefficient.
/// [`Error::NoValue`] if a weighted square or partial sum overflows `i64` or becomes nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::{Signature, norm};
/// assert_eq!(norm(&Signature::QUATERNION, &[1_i64, 2, 3, 4]), Ok(30));
/// // A nonzero split-complex element can have zero norm.
/// assert_eq!(norm(&Signature::SPLIT_COMPLEX, &[1_i64, 1]), Ok(0));
/// ```
///
/// # See also
///
/// [`conj`] constructs the conjugate; [`crate::inverse`] requires a nonzero norm;
/// [`mul`] computes the full product.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use for the scalar quadratic norm; use [`mul`] for an element-valued product. `a` must have exactly `sig.dim()` coefficients, finite for `f32` and `f64`. The result has squared coefficient units if coefficients carry units. Do not take  <<cut 126 chars by kit>>
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use for the scalar quadratic norm; use [`mul`] for an element-valued product. `a` must have exactly `sig.dim()` coefficients, finite for `f32` and `f64`. The result has squared coefficient units if coefficients carry units. Do not take it as a Euclidean length: it is squared, and split or degenerate signatures allow negative or zero norms for nonzero elements.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
///
/// # Precision
/// Checked arithmetic in the caller type (`i64`, `f32` or `f64`); no float promotion.
/// # Range
/// Use for the scalar quadratic norm; use [`mul`] for an element-valued product. `a` must have exactly `sig.dim()` coefficients, finite for `f32` and `f64`. The result has squared coefficient units if coefficients carry units. Do not take it as a Euclidean length: it is squared, and split or degenerate signatures allow negative or zero norms for nonzero elements.
/// # Citation
/// Mathematical definition, as stated above and in the module method; no source text read, locator missing.
pub fn norm<S: Scalar>(sig: &Signature, a: &[S]) -> Result<S, Error> {
    check_element(sig, "a", a)?;
    let mut acc = S::ZERO;
    for (i, &v) in a.iter().enumerate() {
        let w = sig.weight(i);
        if w != 0 {
            acc = add_signed(acc, w, fit(v.checked_mul(v))?)?;
        }
    }
    Ok(acc)
}

#[cfg(test)]
mod tests {
    use super::{basis_product, conj, mul, norm, sign};
    use crate::error::Error;
    use crate::signature::Signature;

    #[test]
    fn quaternion_units() {
        let q = Signature::QUATERNION;
        // i^2 = j^2 = k^2 = ijk = -1; ij = k, jk = i, ki = j.
        for u in 1..4 {
            assert_eq!(basis_product(&q, u, u), Ok((-1, 0)));
    
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 3307 bytes)

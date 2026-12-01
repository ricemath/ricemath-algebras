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
/// # Errors
///
/// [`Error::InvalidInput`] `i` or `j` when it is not below `sig.dim()`.
///
/// # Example
///
/// ```
/// use ricemath_algebras::{Signature, cd::basis_product};
/// // j i = -k in the quaternions; e_1 e_1 = 1 in the split-complex numbers.
/// assert_eq!(basis_product(&Signature::QUATERNION, 2, 1), Ok((-1, 3)));
/// assert_eq!(basis_product(&Signature::SPLIT_COMPLEX, 1, 1), Ok((1, 0)));
/// ```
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
/// # Errors
///
/// [`Error::InvalidInput`] `a` or `b` when the length is not `sig.dim()` or a float coefficient
/// is NaN or infinite; `out` when it holds fewer than `sig.dim()` values.
/// [`Error::NoValue`] when a product or a partial sum does not fit (`i64`) or is not finite
/// (floats).
///
/// # Example
///
/// ```
/// use ricemath_algebras::{Signature, cd::mul};
/// // (1 + 2 e) (3 + 4 e) = 3 + 10 e in the dual numbers.
/// let mut out = [0.0_f64; 2];
/// mul(&Signature::DUAL, &[1.0, 2.0], &[3.0, 4.0], &mut out).unwrap();
/// assert_eq!(out.map(f64::to_bits), [3.0_f64, 10.0].map(f64::to_bits));
/// ```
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
/// # Errors
///
/// [`Error::InvalidInput`] `a` when the length is not `sig.dim()` or a float coefficient is NaN
/// or infinite; `out` when it holds fewer than `sig.dim()` values. [`Error::NoValue`] when a
/// coefficient is `i64::MIN` (its negative does not fit).
///
/// # Example
///
/// ```
/// use ricemath_algebras::{Signature, cd::conj};
/// let mut out = [0_i64; 4];
/// conj(&Signature::QUATERNION, &[1, 2, 3, 4], &mut out).unwrap();
/// assert_eq!(out, [1, -2, -3, -4]);
/// ```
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
/// # Errors
///
/// [`Error::InvalidInput`] `a` as for [`conj`]. [`Error::NoValue`] when a square or a partial
/// sum does not fit (`i64`) or is not finite (floats).
///
/// # Example
///
/// ```
/// use ricemath_algebras::{Signature, cd::norm};
/// assert_eq!(norm(&Signature::OCTONION, &[1_i64, 1, 1, 1, 1, 1, 1, 1]), Ok(8));
/// assert_eq!(norm(&Signature::SPLIT_COMPLEX, &[1_i64, 1]), Ok(0));
/// ```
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
        }
        assert_eq!(basis_product(&q, 1, 2), Ok((1, 3)));
        assert_eq!(basis_product(&q, 2, 3), Ok((1, 1)));
        assert_eq!(basis_product(&q, 3, 1), Ok((1, 2)));
        assert_eq!(basis_product(&q, 3, 2), Ok((-1, 1)));
        assert_eq!(sign(&Signature::DUAL, 1, 1), 0);
        assert!(matches!(
            basis_product(&q, 4, 0),
            Err(Error::InvalidInput { name: "i", .. })
        ));
        assert!(matches!(
            basis_product(&q, 0, 4),
            Err(Error::InvalidInput { name: "j", .. })
        ));
    }

    #[test]
    fn octonion_units_square_to_minus_one_and_anticommute() {
        let o = Signature::OCTONION;
        for u in 1..8 {
            assert_eq!(sign(&o, u, u), -1);
            assert_eq!(sign(&o, 0, u), 1);
            assert_eq!(sign(&o, u, 0), 1);
            for v in 1..8 {
                if u != v {
                    assert_eq!(sign(&o, u, v), -sign(&o, v, u));
                }
            }
        }
    }

    #[test]
    fn products_conjugates_norms() {
        let q = Signature::QUATERNION;
        let mut out = [0_i64; 4];
        mul(&q, &[1, 2, 3, 4], &[5, 6, 7, 8], &mut out).unwrap();
        assert_eq!(out, [-60, 12, 30, 24]);
        let mut c = [0_i64; 4];
        conj(&q, &[1, 2, 3, 4], &mut c).unwrap();
        let mut aa = [0_i64; 4];
        mul(&q, &[1, 2, 3, 4], &c, &mut aa).unwrap();
        assert_eq!(aa, [30, 0, 0, 0]);
        assert_eq!(norm(&q, &[1_i64, 2, 3, 4]), Ok(30));
        assert_eq!(
            norm(&Signature::SPLIT_QUATERNION, &[1_i64, 2, 3, 4]),
            Ok(-20)
        );
        assert_eq!(norm(&Signature::DUAL, &[3_i64, 99]), Ok(9));
        let mut f = [0.0_f32; 2];
        mul(&Signature::COMPLEX, &[0.0, 1.0], &[0.0, 1.0], &mut f).unwrap();
        assert!(f[0].to_bits() == (-1.0_f32).to_bits() && f[1].to_bits() == 0);
    }

    #[test]
    fn errors() {
        let q = Signature::QUATERNION;
        let mut out = [0_i64; 4];
        assert!(matches!(
            mul(&q, &[1, 2, 3], &[1, 2, 3, 4], &mut out),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            mul(&q, &[1, 2, 3, 4], &[1, 2, 3, 4], &mut out[..3]),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        assert!(matches!(
            mul(&q, &[i64::MAX, 0, 0, 0], &[2, 0, 0, 0], &mut out),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            conj(&q, &[0, i64::MIN, 0, 0], &mut out),
            Err(Error::NoValue { .. })
        ));
        let mut c = [0.0_f64; 2];
        assert!(matches!(
            conj(&Signature::COMPLEX, &[1.0, f64::INFINITY], &mut c),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            conj(&Signature::COMPLEX, &[1.0, 2.0], &mut c[..1]),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        assert!(matches!(
            norm(&Signature::COMPLEX, &[1e200_f64, 0.0]),
            Err(Error::NoValue { .. })
        ));
    }
}

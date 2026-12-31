//! Products with fewer multiplications for the quaternions, the octonions and the split
//! octonions. The results equal [`crate::cd::mul`] in exact arithmetic; in `f32` and `f64` the
//! rounding error is larger (see below).
//!
//! Method (derived here; citation: none, read: none, locator: missing). The product of the
//! doubling is `(a, b)(c, d) = (a c + g d* b, d a + b c*)`, with `g` the gamma of the top
//! level (rule of [`crate::cd::basis_product`]). A complex product uses 3 multiplications
//! (`k1 = c (a + b)`, `k2 = a (d - c)`, `k3 = b (c + d)`, `re = k1 - k3`, `im = k1 + k2`), so a
//! quaternion product uses 12 instead of 16, and an octonion or a split octonion product uses
//! 4 quaternion products, 48 instead of 64.
//!
//! **Rounding:** the sums before the multiplications make the rounding error larger than that of
//! [`crate::cd::mul`] (the error of one component grows with the largest coefficient product,
//! not with the component itself). Every operation is checked: a partial sum can overflow
//! although the result of `mul` does not.
//!
//! ```
//! use ricemath_algebras::{Signature, cd, fast};
//! let (a, b) = ([1_i64, 2, 3, 4], [5_i64, 6, 7, 8]);
//! let (mut x, mut y) = ([0_i64; 4], [0_i64; 4]);
//! fast::quaternion_mul(&a, &b, &mut x).unwrap();
//! cd::mul(&Signature::QUATERNION, &a, &b, &mut y).unwrap();
//! assert_eq!(x, y);
//! ```

use crate::error::{Error, check_element, check_out, fit};
use crate::scalar::Scalar;
use crate::signature::Signature;

fn add<S: Scalar>(a: S, b: S) -> Result<S, Error> {
    fit(a.checked_add(b))
}
fn sub<S: Scalar>(a: S, b: S) -> Result<S, Error> {
    fit(a.checked_sub(b))
}
fn mulc<S: Scalar>(a: S, b: S) -> Result<S, Error> {
    fit(a.checked_mul(b))
}
fn neg<S: Scalar>(a: S) -> Result<S, Error> {
    fit(a.checked_neg())
}

type Q<S> = [S; 4];

/// Complex product with 3 multiplications.
fn cm<S: Scalar>(x: [S; 2], y: [S; 2]) -> Result<[S; 2], Error> {
    let [a, b] = x;
    let [c, d] = y;
    let k1 = mulc(c, add(a, b)?)?;
    let k2 = mulc(a, sub(d, c)?)?;
    let k3 = mulc(b, add(c, d)?)?;
    Ok([sub(k1, k3)?, add(k1, k2)?])
}

fn cconj<S: Scalar>(x: [S; 2]) -> Result<[S; 2], Error> {
    let [a, b] = x;
    Ok([a, neg(b)?])
}

fn cadd<S: Scalar>(x: [S; 2], y: [S; 2], minus: bool) -> Result<[S; 2], Error> {
    let [a, b] = x;
    let [c, d] = y;
    if minus {
        Ok([sub(a, c)?, sub(b, d)?])
    } else {
        Ok([add(a, c)?, add(b, d)?])
    }
}

/// Quaternion product with 12 multiplications (the double of the complex numbers, g = -1).
fn qm<S: Scalar>(a: Q<S>, b: Q<S>) -> Result<Q<S>, Error> {
    let [a0, a1, a2, a3] = a;
    let [c0, c1, c2, c3] = b;
    let (x, y, z, w) = ([a0, a1], [a2, a3], [c0, c1], [c2, c3]);
    let lo = cadd(cm(x, z)?, cm(cconj(w)?, y)?, true)?;
    let hi = cadd(cm(w, x)?, cm(y, cconj(z)?)?, false)?;
    let [l0, l1] = lo;
    let [h0, h1] = hi;
    Ok([l0, l1, h0, h1])
}

fn qconj<S: Scalar>(a: Q<S>) -> Result<Q<S>, Error> {
    let [a0, a1, a2, a3] = a;
    Ok([a0, neg(a1)?, neg(a2)?, neg(a3)?])
}

fn qadd<S: Scalar>(x: Q<S>, y: Q<S>, minus: bool) -> Result<Q<S>, Error> {
    let [x0, x1, x2, x3] = x;
    let [y0, y1, y2, y3] = y;
    let f: fn(S, S) -> Result<S, Error> = if minus { sub } else { add };
    Ok([f(x0, y0)?, f(x1, y1)?, f(x2, y2)?, f(x3, y3)?])
}

/// The two quaternion halves of an element of 8 coefficients (or the first of 4).
fn halves<S: Scalar>(v: &[S]) -> (Q<S>, Q<S>) {
    let mut lo = [S::ZERO; 4];
    let mut hi = [S::ZERO; 4];
    for (o, &x) in lo.iter_mut().zip(v) {
        *o = x;
    }
    for (o, &x) in hi.iter_mut().zip(v.iter().skip(4)) {
        *o = x;
    }
    (lo, hi)
}

/// The product `out = a b` of two quaternions (4 coefficients each) with 12 multiplications.
///
/// **Precision:** checked arithmetic in the caller type; larger rounding error than
/// [`crate::cd::mul`]. **Range:** a partial sum may overflow where `mul` does not.
///
/// # Usage
///
/// Pass two 4-coefficient elements in the [`Signature::QUATERNION`] convention and
/// an output slice with at least 4 entries. Choose this method when its rounding and
/// intermediate overflow behavior suit the calculation.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::{Signature, cd, fast};
/// let a = [1_i64; 4];
/// let b = [2_i64; 4];
/// let (mut out, mut reference) = ([0_i64; 4], [0_i64; 4]);
/// fast::quaternion_mul(&a, &b, &mut out).unwrap();
/// cd::mul(&Signature::QUATERNION, &a, &b, &mut reference).unwrap();
/// assert_eq!(out, reference);
/// ```
///
/// # References
///
/// - method: `docs/methods/fast.md#quaternion_mul`
///
/// # See also
///
/// [`crate::cd::mul`], [`Signature::QUATERNION`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for a wrong length, a NaN or infinite coefficient or a short `out`;
/// [`Error::NoValue`] for an overflow or a non-finite value.
pub fn quaternion_mul<S: Scalar>(a: &[S], b: &[S], out: &mut [S]) -> Result<(), Error> {
    let sig = Signature::QUATERNION;
    check_element(&sig, "a", a)?;
    check_element(&sig, "b", b)?;
    check_out(out, 4)?;
    let (x, _) = halves(a);
    let (y, _) = halves(b);
    for (o, v) in out.iter_mut().zip(qm(x, y)?) {
        *o = v;
    }
    Ok(())
}

fn double_mul<S: Scalar>(
    sig: &Signature,
    g: i8,
    a: &[S],
    b: &[S],
    out: &mut [S],
) -> Result<(), Error> {
    check_element(sig, "a", a)?;
    check_element(sig, "b", b)?;
    check_out(out, 8)?;
    let ((a_lo, a_hi), (c_lo, c_hi)) = (halves(a), halves(b));
    let lo = qadd(qm(a_lo, c_lo)?, qm(qconj(c_hi)?, a_hi)?, g < 0)?;
    let hi = qadd(qm(c_hi, a_lo)?, qm(a_hi, qconj(c_lo)?)?, false)?;
    for (o, v) in out.iter_mut().zip(lo.into_iter().chain(hi)) {
        *o = v;
    }
    Ok(())
}

/// The product `out = a b` of two octonions (8 coefficients each) with 48 multiplications.
///
/// **Precision:** checked arithmetic in the caller type; larger rounding error than
/// [`crate::cd::mul`]. **Range:** a partial sum may overflow where `mul` does not.
///
/// # Usage
///
/// Pass two 8-coefficient elements in the [`Signature::OCTONION`] convention and
/// an output slice with at least 8 entries. Choose this method when its rounding and
/// intermediate overflow behavior suit the calculation.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::{Signature, cd, fast};
/// let a = [1_i64; 8];
/// let b = [2_i64; 8];
/// let (mut out, mut reference) = ([0_i64; 8], [0_i64; 8]);
/// fast::octonion_mul(&a, &b, &mut out).unwrap();
/// cd::mul(&Signature::OCTONION, &a, &b, &mut reference).unwrap();
/// assert_eq!(out, reference);
/// ```
///
/// # References
///
/// - method: `docs/methods/fast.md#octonion_mul`
///
/// # See also
///
/// [`crate::cd::mul`], [`Signature::OCTONION`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for a wrong length, a NaN or infinite coefficient or a short `out`;
/// [`Error::NoValue`] for an overflow or a non-finite value.
pub fn octonion_mul<S: Scalar>(a: &[S], b: &[S], out: &mut [S]) -> Result<(), Error> {
    double_mul(&Signature::OCTONION, -1, a, b, out)
}

/// The product `out = a b` of two split octonions (8 coefficients each) with 48
/// multiplications.
///
/// **Precision:** checked arithmetic in the caller type; larger rounding error than
/// [`crate::cd::mul`]. **Range:** a partial sum may overflow where `mul` does not.
///
/// # Usage
///
/// Pass two 8-coefficient elements in the [`Signature::SPLIT_OCTONION`] convention and
/// an output slice with at least 8 entries. Choose this method when its rounding and
/// intermediate overflow behavior suit the calculation.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::{Signature, cd, fast};
/// let a = [1_i64; 8];
/// let b = [2_i64; 8];
/// let (mut out, mut reference) = ([0_i64; 8], [0_i64; 8]);
/// fast::split_octonion_mul(&a, &b, &mut out).unwrap();
/// cd::mul(&Signature::SPLIT_OCTONION, &a, &b, &mut reference).unwrap();
/// assert_eq!(out, reference);
/// ```
///
/// # References
///
/// - method: `docs/methods/fast.md#split_octonion_mul`
///
/// # See also
///
/// [`crate::cd::mul`], [`Signature::SPLIT_OCTONION`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for a wrong length, a NaN or infinite coefficient or a short `out`;
/// [`Error::NoValue`] for an overflow or a non-finite value.
pub fn split_octonion_mul<S: Scalar>(a: &[S], b: &[S], out: &mut [S]) -> Result<(), Error> {
    double_mul(&Signature::SPLIT_OCTONION, 1, a, b, out)
}

// ------------------------------------------------------------ split octonions, 28 multiplications

/// A coefficient type with an exact halving: `i64`, [`crate::Fraction`], `f32` and `f64`. Sealed
/// through [`Scalar`].
pub trait Halve: Scalar {
    /// Half of `self`; `None` when an integer is odd or a fraction does not fit.
    fn half(self) -> Option<Self>;
}

impl Halve for i64 {
    fn half(self) -> Option<Self> {
        if self & 1 == 0 { Some(self / 2) } else { None }
    }
}
impl Halve for f32 {
    fn half(self) -> Option<Self> {
        Some(self * 0.5)
    }
}
impl Halve for f64 {
    fn half(self) -> Option<Self> {
        Some(self * 0.5)
    }
}
impl Halve for crate::exact::Fraction {
    fn half(self) -> Option<Self> {
        Self::new(self.numer(), self.denom().checked_mul(2)?)
    }
}

fn halve<S: Halve>(a: S) -> Result<S, Error> {
    a.half()
        .ok_or_else(|| crate::error::no_value("a division by 2 is not exact for this value"))
}

fn mulk<S: Scalar>(cx: &mut u64, a: S, b: S) -> Result<S, Error> {
    *cx += 1;
    fit(a.checked_mul(b))
}

/// The positions `(row, column, index of b)` of the 12 products of the sparse part (each enters
/// the row with the factor -2).
const SPARSE: [(usize, usize, usize); 12] = [
    (1, 3, 2),
    (1, 7, 6),
    (2, 1, 3),
    (2, 5, 7),
    (3, 2, 1),
    (3, 6, 5),
    (5, 2, 7),
    (5, 6, 3),
    (6, 3, 5),
    (6, 7, 1),
    (7, 1, 6),
    (7, 5, 2),
];

fn at8<S: Scalar>(v: &[S; 8], i: usize) -> Result<S, Error> {
    v.get(i)
        .copied()
        .ok_or_else(|| crate::error::invalid("index", "internal index outside an array"))
}

/// Signs between the crate units and the units of the paper table (units 5 to 7 are negated).
fn to_paper<S: Scalar>(v: &[S]) -> Result<[S; 8], Error> {
    let mut r = [S::ZERO; 8];
    for (i, (slot, c)) in r.iter_mut().zip(v.iter()).enumerate() {
        *slot = if i >= 5 { neg(*c)? } else { *c };
    }
    Ok(r)
}

/// The 8 sums `c_0 .. c_7` of the second operand (24 additions).
fn sums_of_b<S: Scalar>(b: &[S; 8]) -> Result<[S; 8], Error> {
    let g = |i: usize| at8(b, i);
    let z0 = sub(g(0)?, g(4)?)?;
    let z1 = add(g(0)?, g(4)?)?;
    let z2 = add(g(2)?, g(6)?)?;
    let z3 = add(g(1)?, g(5)?)?;
    let z4 = add(g(3)?, g(7)?)?;
    let z5 = sub(g(2)?, g(6)?)?;
    let z6 = sub(g(1)?, g(5)?)?;
    let z7 = sub(g(3)?, g(7)?)?;
    let (v0, v1, v2, v3) = (add(z0, z2)?, sub(z0, z2)?, add(z1, z5)?, sub(z1, z5)?);
    let (v4, v5, v6, v7) = (add(z3, z4)?, sub(z3, z4)?, add(z6, z7)?, sub(z6, z7)?);
    Ok([
        add(v0, v4)?,
        sub(v0, v4)?,
        add(v1, v5)?,
        sub(v1, v5)?,
        add(v2, v6)?,
        sub(v2, v6)?,
        add(v3, v7)?,
        sub(v3, v7)?,
    ])
}

/// Adds the 8 products of the first-row parts and the 12 products of the sparse part to `y`
/// (`p` and `q` are the sums and differences of the halves of `x`).
fn corrections<S: Scalar>(
    cx: &mut u64,
    b: &[S; 8],
    x: &[S; 8],
    p: &[S; 4],
    q: &[S; 4],
    y: &mut [S; 8],
) -> Result<(), Error> {
    let g = |i: usize| at8(b, i);
    let pi = |i: usize| p.get(i).copied().unwrap_or(S::ZERO);
    let qi = |i: usize| q.get(i).copied().unwrap_or(S::ZERO);
    // The 8 products of the first row corrections: te = b4 p0 - b1 p1 - b2 p2 - b3 p3,
    // tf = -(b4 q0 + b1 q1 + b2 q2 + b3 q3).
    let mut te = mulk(cx, g(4)?, pi(0))?;
    let mut tf = neg(mulk(cx, g(4)?, qi(0))?)?;
    for (j, bi) in [(1_usize, 1_usize), (2, 2), (3, 3)] {
        te = sub(te, mulk(cx, g(bi)?, pi(j))?)?;
        tf = sub(tf, mulk(cx, g(bi)?, qi(j))?)?;
    }
    *y.get_mut(0)
        .ok_or_else(|| crate::error::invalid("y", "index"))? = add(at8(y, 0)?, add(te, tf)?)?;
    *y.get_mut(4)
        .ok_or_else(|| crate::error::invalid("y", "index"))? = add(at8(y, 4)?, sub(te, tf)?)?;
    // The 12 products of the sparse part.
    for (r, col, j) in SPARSE {
        let t = mulk(cx, g(j)?, at8(x, col)?)?;
        let cell = y
            .get_mut(r)
            .ok_or_else(|| crate::error::invalid("y", "index"))?;
        *cell = sub(sub(*cell, t)?, t)?;
    }
    Ok(())
}

/// The part `B1 x` of the product: 8 products with `c_0 .. c_7`, 24 halvings.
fn block_part<S: Halve>(cx: &mut u64, c: &[S; 8], p: &[S; 4], q: &[S; 4]) -> Result<[S; 8], Error> {
    let pi = |i: usize| p.get(i).copied().unwrap_or(S::ZERO);
    let qi = |i: usize| q.get(i).copied().unwrap_or(S::ZERO);
    // Four parts of the form [[a, b], [b, a]] applied to a pair: 8 products (c0 .. c7).
    let pair = |cx: &mut u64, ca: S, cb: S, u0: S, u1: S| -> Result<[S; 2], Error> {
        let t0 = mulk(cx, ca, add(u0, u1)?)?;
        let t1 = mulk(cx, cb, sub(u0, u1)?)?;
        Ok([add(t0, t1)?, sub(t0, t1)?])
    };
    let em = pair(
        cx,
        at8(c, 0)?,
        at8(c, 1)?,
        add(pi(0), pi(2))?,
        add(pi(1), pi(3))?,
    )?;
    let fn_ = pair(
        cx,
        at8(c, 2)?,
        at8(c, 3)?,
        sub(pi(0), pi(2))?,
        sub(pi(1), pi(3))?,
    )?;
    let km = pair(
        cx,
        at8(c, 4)?,
        at8(c, 5)?,
        add(qi(0), qi(2))?,
        add(qi(1), qi(3))?,
    )?;
    let ln = pair(
        cx,
        at8(c, 6)?,
        at8(c, 7)?,
        sub(qi(0), qi(2))?,
        sub(qi(1), qi(3))?,
    )?;
    // 4 times E41 p and 4 times F41 q.
    let mut u = [S::ZERO; 4];
    let mut w = [S::ZERO; 4];
    for k in 0..2 {
        let (e, f, kk, l) = (
            em.get(k).copied().unwrap_or(S::ZERO),
            fn_.get(k).copied().unwrap_or(S::ZERO),
            km.get(k).copied().unwrap_or(S::ZERO),
            ln.get(k).copied().unwrap_or(S::ZERO),
        );
        let slots = [
            (k, add(e, f)?, add(kk, l)?),
            (k + 2, sub(e, f)?, sub(kk, l)?),
        ];
        for (i, uu, ww) in slots {
            *u.get_mut(i)
                .ok_or_else(|| crate::error::invalid("u", "index"))? = uu;
            *w.get_mut(i)
                .ok_or_else(|| crate::error::invalid("w", "index"))? = ww;
        }
    }
    let mut y = [S::ZERO; 8];
    for i in 0..4 {
        let (ui, wi) = (
            u.get(i).copied().unwrap_or(S::ZERO),
            w.get(i).copied().unwrap_or(S::ZERO),
        );
        let (lo, hi) = (add(ui, wi)?, sub(ui, wi)?);
        let (lo, hi) = (halve(halve(halve(lo)?)?)?, halve(halve(halve(hi)?)?)?);
        *y.get_mut(i)
            .ok_or_else(|| crate::error::invalid("y", "index"))? = lo;
        *y.get_mut(i + 4)
            .ok_or_else(|| crate::error::invalid("y", "index"))? = hi;
    }
    Ok(y)
}

fn split_octonion_fast_core<S: Halve>(
    a: &[S],
    b: &[S],
    out: &mut [S],
    cx: &mut u64,
) -> Result<(), Error> {
    check_element(&Signature::SPLIT_OCTONION, "a", a)?;
    check_element(&Signature::SPLIT_OCTONION, "b", b)?;
    check_out(out, 8)?;
    let x = to_paper(a)?;
    let b = to_paper(b)?;
    let c = sums_of_b(&b)?;
    // Sums and differences of the halves of the first operand.
    let mut p = [S::ZERO; 4];
    let mut q = [S::ZERO; 4];
    for i in 0..4 {
        let (lo, hi) = (at8(&x, i)?, at8(&x, i + 4)?);
        *p.get_mut(i)
            .ok_or_else(|| crate::error::invalid("p", "index"))? = add(lo, hi)?;
        *q.get_mut(i)
            .ok_or_else(|| crate::error::invalid("q", "index"))? = sub(lo, hi)?;
    }
    let mut y = block_part(cx, &c, &p, &q)?;
    corrections(cx, &b, &x, &p, &q, &mut y)?;
    let y = to_paper(&y)?;
    for (slot, v) in out.iter_mut().zip(y) {
        *slot = v;
    }
    Ok(())
}

/// The product `out = a b` of two split octonions (8 coefficients each) with 28
/// multiplications and 92 additions or subtractions of the method below, 24 halvings.
///
/// Method (source: A. Cariow, G. Cariowa, B. Kubsik, An algorithm for multiplication of
/// split-octonions, arXiv:1503.01058, sections 2 and 3; read: <https://arxiv.org/abs/1503.01058>; the matrix factorization of that text,
/// worked out here for the table of this crate; locator: section 3, equations (3) to (7)).
/// The note `docs/expansion/published-fast-octonion-products-rs.md` gives the table mapping and the
/// counts.
///
/// **Precision:** checked arithmetic in the caller type; larger rounding error than
/// [`crate::cd::mul`], and than [`split_octonion_mul`], in `f32` and `f64`. **Range:** a partial
/// sum may overflow where `mul` does not; an integer partial sum that is odd where the method
/// halves it is an error. **Speed:** faster than [`split_octonion_mul`] for `f64` (measured, about 17 to 25 percent), slower
/// for `i64` and `Fraction`; see the note.
///
/// # Usage
///
/// Use it for the split-octonion product when a multiplication costs much more than an addition.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::{Signature, cd, fast};
/// let a = [1_i64, -2, 3, 4, 5, -6, 7, 8];
/// let b = [2_i64, 3, -4, 5, 6, 7, -8, 9];
/// let (mut out, mut reference) = ([0_i64; 8], [0_i64; 8]);
/// fast::split_octonion_mul_28(&a, &b, &mut out).unwrap();
/// cd::mul(&Signature::SPLIT_OCTONION, &a, &b, &mut reference).unwrap();
/// assert_eq!(out, reference);
/// ```
///
/// # References
///
/// - Cariow 2015, An algorithm for multiplication of split-octonions; locator section 3, equations (3) to (7); read directly; for the algorithm
/// - method: `docs/methods/fast.md#split_octonion_mul_28`
///
/// # See also
///
/// [`split_octonion_mul`], [`split_octonion_mul_28_counted`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for a wrong length, a NaN or infinite coefficient or a short `out`;
/// [`Error::NoValue`] for an overflow, a non-finite value or an odd integer that cannot be halved.
pub fn split_octonion_mul_28<S: Halve>(a: &[S], b: &[S], out: &mut [S]) -> Result<(), Error> {
    let mut cx = 0_u64;
    split_octonion_fast_core(a, b, out, &mut cx)
}

/// Like [`split_octonion_mul_28`]; returns the number of multiplications that it did.
///
/// # Usage
///
/// Use it to check the count of the method (28).
///
/// # Examples
///
/// ```
/// use ricemath_algebras::fast;
/// let mut out = [0_i64; 8];
/// let n = fast::split_octonion_mul_28_counted(&[1; 8], &[2; 8], &mut out).unwrap();
/// assert_eq!(n, 28);
/// ```
///
/// # References
///
/// - same as `split_octonion_mul_28`; see the sources of that function
///
/// # See also
///
/// [`split_octonion_mul_28`].
///
/// # Errors
///
/// As [`split_octonion_mul_28`].
pub fn split_octonion_mul_28_counted<S: Halve>(
    a: &[S],
    b: &[S],
    out: &mut [S],
) -> Result<u64, Error> {
    let mut cx = 0_u64;
    split_octonion_fast_core(a, b, out, &mut cx)?;
    Ok(cx)
}

#[rustfmt::skip]
#[path = "generated/fast.rs"]
mod forms;
pub use forms::*;

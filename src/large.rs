//! Products of elements with 2 to 4096 coefficients with about `N log N` multiplications.
//!
//! An element has `N = 2^n` coefficients (`n` from 1 to 12). The doubling is `(a, b)(c, d) =
//! (a c + m d* b, d a + b c*)` with `m` the gamma of the top level (rule of
//! [`crate::cd::mul`]); `gammas` holds the `n` gammas, level 1 first, each -1 or +1 (a gamma of 0
//! is an error). The coefficient types are `i64`, `f32` and `f64` ([`LargeScalar`]).
//!
//! Method (source: H. Lemley, Quasilinear multiplication in the Cayley-Dickson tower, arXiv
//! 2609.11588v5, Proposition 2.4, Theorem 3.3 and Corollary 3.4; read: via the task text of this
//! row; the formulas are written from the equations of that text). Weights `w_0 = (1)`,
//! `w_k = (w_(k-1), -m_k w_(k-1))`; pairing `<x, y> = sum w_j x_j y_j`. With `x = p + X`,
//! `y = q + Y` (`p`, `q` the real parts) the product is `x y = (p q - <X, Y>) + p Y + q X +
//! C(X, Y)` with the commutator part `C = (X Y - Y X) / 2`. The part `C` of level `n` needs
//! two calls of level `n - 1` (a call at the first level with `m = -1` from real data: one
//! call with complex values). The values below that level are complex numbers with 3 real
//! multiplications each (derived: the layout and the order of the sums). Each division by 2 is
//! exact for integers (an odd value is an error).
//!
//! **Rounding and range:** every operation is checked. A partial sum of the fast method can
//! overflow `i64` although the result fits; this is an error ([`Error::NoValue`]), as for
//! [`crate::fast`]. In `f32` and `f64` the sums before the products make the error larger than
//! that of [`mul_large_direct`] (measured bounds: `docs/expansion/large-dimension-fast-product.md`).
//!
//! The recursion keeps its state in the caller slice `work` (at most 12 levels); nothing is
//! allocated.
//!
//! ```
//! use ricemath_algebras::large::{large_work_len, mul_large, mul_large_direct};
//! let gammas = [-1_i8; 5]; // N = 32
//! let a: Vec<i64> = (0..32).collect();
//! let b: Vec<i64> = (0..32).map(|i| 3 - i).collect();
//! let (mut x, mut y) = (vec![0_i64; 32], vec![0_i64; 32]);
//! let mut work = vec![0_i64; large_work_len(32)];
//! mul_large(&gammas, &a, &b, &mut x, &mut work).unwrap();
//! mul_large_direct(&gammas, &a, &b, &mut y).unwrap();
//! assert_eq!(x, y);
//! ```

use crate::error::{Error, check_out, fit, invalid, no_value};
use crate::scalar::Scalar;

/// Largest number of levels (`N = 4096`).
const MAX_LARGE_LEVELS: usize = 12;
/// Up to this `N` (inclusive) [`mul_large`] calls the direct product (see the note of the row).
const DIRECT_MAX: usize = 4;

/// The coefficient types of this module: `i64`, `f32` and `f64`. Sealed.
pub trait LargeScalar: Scalar {
    /// Half of `self`; `None` when an integer is odd.
    fn half(self) -> Option<Self>;
}

impl LargeScalar for i64 {
    fn half(self) -> Option<Self> {
        if self & 1 == 0 { Some(self / 2) } else { None }
    }
}
impl LargeScalar for f32 {
    fn half(self) -> Option<Self> {
        Some(self * 0.5)
    }
}
impl LargeScalar for f64 {
    fn half(self) -> Option<Self> {
        Some(self * 0.5)
    }
}

// ---------------------------------------------------------------- checked helpers

fn add<S: Scalar>(a: S, b: S) -> Result<S, Error> {
    fit(a.checked_add(b))
}
fn sub<S: Scalar>(a: S, b: S) -> Result<S, Error> {
    fit(a.checked_sub(b))
}
fn neg<S: Scalar>(a: S) -> Result<S, Error> {
    fit(a.checked_neg())
}
fn mulc<S: Scalar>(cx: &mut u64, a: S, b: S) -> Result<S, Error> {
    *cx += 1;
    fit(a.checked_mul(b))
}
fn half<S: LargeScalar>(a: S) -> Result<S, Error> {
    a.half()
        .ok_or_else(|| no_value("a division by 2 is not exact for this integer"))
}
fn at<S: Scalar>(v: &[S], i: usize) -> Result<S, Error> {
    v.get(i)
        .copied()
        .ok_or_else(|| invalid("work", "internal index outside a slice"))
}
fn put<S: Scalar>(v: &mut [S], i: usize, x: S) -> Result<(), Error> {
    *v.get_mut(i)
        .ok_or_else(|| invalid("work", "internal index outside a slice"))? = x;
    Ok(())
}
fn split<S>(v: &mut [S], n: usize) -> Result<(&mut [S], &mut [S]), Error> {
    v.split_at_mut_checked(n)
        .ok_or_else(|| invalid("work", "must hold at least large_work_len(N) values"))
}

/// A value of the real or the complex numbers: `[re, im]`; `im` is 0 for real data.
type E<S> = [S; 2];

fn ld<S: Scalar>(v: &[S], j: usize, k: usize) -> Result<E<S>, Error> {
    if k == 2 {
        Ok([at(v, 2 * j)?, at(v, 2 * j + 1)?])
    } else {
        Ok([at(v, j)?, S::ZERO])
    }
}
fn st<S: Scalar>(v: &mut [S], j: usize, k: usize, e: E<S>) -> Result<(), Error> {
    if k == 2 {
        put(v, 2 * j, e[0])?;
        put(v, 2 * j + 1, e[1])
    } else {
        put(v, j, e[0])
    }
}
fn eadd<S: Scalar>(a: E<S>, b: E<S>) -> Result<E<S>, Error> {
    Ok([add(a[0], b[0])?, add(a[1], b[1])?])
}
fn esub<S: Scalar>(a: E<S>, b: E<S>) -> Result<E<S>, Error> {
    Ok([sub(a[0], b[0])?, sub(a[1], b[1])?])
}
fn ehalf<S: LargeScalar>(a: E<S>, comp: bool) -> Result<E<S>, Error> {
    Ok([half(a[0])?, if comp { half(a[1])? } else { S::ZERO }])
}
/// Product of two values: 3 real multiplications when complex, else 1.
fn emul<S: Scalar>(cx: &mut u64, comp: bool, x: E<S>, y: E<S>) -> Result<E<S>, Error> {
    if !comp {
        return Ok([mulc(cx, x[0], y[0])?, S::ZERO]);
    }
    let [a, b] = x;
    let [c, d] = y;
    let k1 = mulc(cx, c, add(a, b)?)?;
    let k2 = mulc(cx, a, sub(d, c)?)?;
    let k3 = mulc(cx, b, add(c, d)?)?;
    Ok([sub(k1, k3)?, add(k1, k2)?])
}

/// The sign of the weight `w_j` of the pairing for the gammas `gam`.
fn wsign(gam: &[i8], j: usize) -> i8 {
    let mut s = 1_i8;
    for (k, &g) in gam.iter().enumerate() {
        if (j >> k) & 1 == 1 {
            s *= -g;
        }
    }
    s
}

/// The sign of `e_i e_j` (the doubling rule), for any number of levels.
fn bsign(gam: &[i8], i: usize, j: usize) -> i8 {
    let (mut x, mut y, mut s) = (i, j, 1_i8);
    for k in (1..=gam.len()).rev() {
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
                s *= gam.get(k - 1).copied().unwrap_or(1);
                if y != 0 {
                    s = -s;
                }
                core::mem::swap(&mut x, &mut y);
            }
        }
    }
    s
}

// ---------------------------------------------------------------- checks

fn check_gammas(gammas: &[i8]) -> Result<usize, Error> {
    let n = gammas.len();
    if n == 0 || n > MAX_LARGE_LEVELS {
        return Err(invalid(
            "gammas",
            "must hold 1 to 12 values (N from 2 to 4096)",
        ));
    }
    if gammas.iter().any(|&g| g != 1 && g != -1) {
        return Err(invalid("gammas", "each gamma must be -1 or +1"));
    }
    Ok(1 << n)
}

fn check_elem<S: Scalar>(name: &'static str, x: &[S], len: usize) -> Result<(), Error> {
    if x.len() != len {
        return Err(invalid(name, "the length must be 2^(number of gammas)"));
    }
    if x.iter().all(|v| v.is_valid()) {
        Ok(())
    } else {
        Err(invalid(name, "a coefficient is NaN or infinite"))
    }
}

// ---------------------------------------------------------------- the recursion

/// `dst_j = x_j + r s_j` (or `-`), `s_0` taken as 0, `r` = 1 or `i`; `x` holds `2h` values.
fn lift<S: Scalar>(
    src: &[S],
    k: usize,
    h: usize,
    r_i: bool,
    minus: bool,
    dst: &mut [S],
    kc: usize,
) -> Result<(), Error> {
    for j in 0..h {
        let u = ld(src, j, k)?;
        let s = if j == 0 {
            [S::ZERO; 2]
        } else {
            ld(src, h + j, k)?
        };
        let rs = if r_i { [neg(s[1])?, s[0]] } else { s };
        let e = if minus { esub(u, rs)? } else { eadd(u, rs)? };
        st(dst, j, kc, e)?;
    }
    Ok(())
}

/// `C(X, Y)` of level `n = gam.len()` for `X`, `Y` with part 0 equal to 0. Complex values
/// (`comp`) are stored as pairs `re, im`.
fn crec<S: LargeScalar>(
    cx: &mut u64,
    gam: &[i8],
    comp: bool,
    x: &[S],
    y: &[S],
    out: &mut [S],
    work: &mut [S],
) -> Result<(), Error> {
    let n = gam.len();
    let k = if comp { 2 } else { 1 };
    let l = 1_usize << n;
    let h = l / 2;
    let hk = h * k;
    let m = gam.last().copied().unwrap_or(1);
    let lower = gam.get(..n.saturating_sub(1)).unwrap_or(&[]);
    for o in out.iter_mut().take(l * k) {
        *o = S::ZERO;
    }
    if n < 2 {
        return Ok(());
    }
    if n >= 3 {
        let kc = if comp || m == -1 { 2 } else { 1 };
        let (p, rest) = split(work, h * kc)?;
        let (q, rest) = split(rest, h * kc)?;
        let r_i = m == -1;
        if kc == k {
            let (fa, fb) = split(out, hk)?;
            lift(x, k, h, r_i, false, p, kc)?;
            lift(y, k, h, r_i, false, q, kc)?;
            crec(cx, lower, comp, p, q, fa, rest)?;
            lift(x, k, h, r_i, true, p, kc)?;
            lift(y, k, h, r_i, true, q, kc)?;
            crec(cx, lower, comp, p, q, fb, rest)?;
            for j in 0..h {
                let a = ld(fa, j, k)?;
                let b = ld(fb, j, k)?;
                let dsum = ehalf(eadd(a, b)?, comp)?;
                let diff = ehalf(esub(a, b)?, comp)?;
                // H = diff / (2 r) form: for r = i, multiply by -i: [re, im] -> [im, -re].
                let hh = if r_i { [diff[1], neg(diff[0])?] } else { diff };
                st(fa, j, k, dsum)?;
                st(fb, j, k, hh)?;
            }
        } else {
            let (t, rest) = split(rest, 2 * h)?;
            lift(x, k, h, r_i, false, p, kc)?;
            lift(y, k, h, r_i, false, q, kc)?;
            crec(cx, lower, true, p, q, t, rest)?;
            let (fa, fb) = split(out, hk)?;
            for j in 0..h {
                let z = ld(t, j, 2)?;
                put(fa, j, z[0])?;
                put(fb, j, z[1])?;
            }
        }
    }
    // Second half and first half from the part 0 values.
    let g = ld(x, h, k)?;
    let d = ld(y, h, k)?;
    let mut lam = [S::ZERO; 2];
    let (fa, fb) = split(out, hk)?;
    for j in 1..h {
        let (u, v) = (ld(x, j, k)?, ld(y, j, k)?);
        let (s, t) = (ld(x, h + j, k)?, ld(y, h + j, k)?);
        let term = esub(emul(cx, comp, s, v)?, emul(cx, comp, t, u)?)?;
        lam = if wsign(lower, j) > 0 {
            eadd(lam, term)?
        } else {
            esub(lam, term)?
        };
        let ds = esub(emul(cx, comp, d, s)?, emul(cx, comp, g, t)?)?;
        let du = esub(emul(cx, comp, d, u)?, emul(cx, comp, g, v)?)?;
        let a = ld(fa, j, k)?;
        let b = ld(fb, j, k)?;
        st(fa, j, k, if m > 0 { eadd(a, ds)? } else { esub(a, ds)? })?;
        st(fb, j, k, esub(du, b)?)?;
    }
    let b0 = ld(fb, 0, k)?;
    st(fb, 0, k, esub(lam, b0)?)
}

/// The fast product (no threshold). `a`, `b`, `out` have `N` values; `work` has at least
/// [`large_work_len`] values.
fn fast_core<S: LargeScalar>(
    cx: &mut u64,
    gam: &[i8],
    a: &[S],
    b: &[S],
    out: &mut [S],
    work: &mut [S],
) -> Result<(), Error> {
    let l = a.len();
    let (xw, rest) = split(work, l)?;
    let (yw, rest) = split(rest, l)?;
    for (w, &v) in xw.iter_mut().zip(a) {
        *w = v;
    }
    for (w, &v) in yw.iter_mut().zip(b) {
        *w = v;
    }
    let (p, q) = (at(a, 0)?, at(b, 0)?);
    put(xw, 0, S::ZERO)?;
    put(yw, 0, S::ZERO)?;
    let o = out
        .get_mut(..l)
        .ok_or_else(|| invalid("out", "must hold at least N values"))?;
    crec(cx, gam, false, xw, yw, o, rest)?;
    let mut inner = S::ZERO;
    for (j, ((oj, &xj), &yj)) in o.iter_mut().zip(xw.iter()).zip(yw.iter()).enumerate() {
        if j == 0 {
            continue;
        }
        let t = mulc(cx, xj, yj)?;
        inner = if wsign(gam, j) > 0 {
            add(inner, t)?
        } else {
            sub(inner, t)?
        };
        let py = mulc(cx, p, yj)?;
        let qx = mulc(cx, q, xj)?;
        *oj = add(*oj, add(py, qx)?)?;
    }
    let pq = mulc(cx, p, q)?;
    put(o, 0, sub(pq, inner)?)
}

/// The direct sum with `basis_sign`: `N * N` multiplications.
fn direct_core<S: Scalar>(
    cx: &mut u64,
    gam: &[i8],
    a: &[S],
    b: &[S],
    out: &mut [S],
) -> Result<(), Error> {
    for o in out.iter_mut().take(a.len()) {
        *o = S::ZERO;
    }
    for (i, &ai) in a.iter().enumerate() {
        for (j, &bj) in b.iter().enumerate() {
            let t = mulc(cx, ai, bj)?;
            let o = out
                .get_mut(i ^ j)
                .ok_or_else(|| invalid("out", "must hold at least N values"))?;
            *o = if bsign(gam, i, j) > 0 {
                add(*o, t)?
            } else {
                sub(*o, t)?
            };
        }
    }
    Ok(())
}

/// Which method; the count of multiplications is returned.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Method {
    /// Direct below or at the change point, else fast.
    Auto,
    /// Always the fast method.
    Fast,
}

pub(crate) fn run<S: LargeScalar>(
    method: Method,
    gammas: &[i8],
    a: &[S],
    b: &[S],
    out: &mut [S],
    work: &mut [S],
) -> Result<u64, Error> {
    let n = check_gammas(gammas)?;
    check_elem("a", a, n)?;
    check_elem("b", b, n)?;
    check_out(out, n)?;
    if work.len() < large_work_len(n) {
        return Err(invalid(
            "work",
            "must hold at least large_work_len(N) values",
        ));
    }
    let mut cx = 0_u64;
    if method == Method::Auto && n <= DIRECT_MAX {
        direct_core(&mut cx, gammas, a, b, out)?;
    } else {
        fast_core(&mut cx, gammas, a, b, out, work)?;
    }
    Ok(cx)
}

// ---------------------------------------------------------------- public functions

/// The length of the `work` slice that [`mul_large`] needs for `n` coefficients (a power of 2
/// from 2 to 4096; 0 for another `n`). Unit: number of coefficients of the caller type.
///
/// # Usage
///
/// Call it before [`mul_large`] to size the `work` slice; pass the length of `a`.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::large::large_work_len;
/// assert_eq!(large_work_len(2), 4);
/// assert_eq!(large_work_len(3), 0);
/// ```
///
/// # References
///
/// - method: `docs/methods/large.md#large_work_len`
#[must_use]
///
/// # See also
///
/// [`mul_large`], [`mul_large_fast`].
pub fn large_work_len(n: usize) -> usize {
    if !(2..=4096).contains(&n) || !n.is_power_of_two() {
        return 0;
    }
    let lv = n.trailing_zeros() as usize;
    if lv < 3 {
        return 2 * n;
    }
    let mut total = 2 * n + 6 * (n / 2);
    for k in 3..lv {
        total += 4 * (1_usize << (k - 1));
    }
    total
}

/// The product `out = a b` with about `N log N` multiplications; `N = a.len()`, a power of 2
/// from 2 to 4096, `gammas.len() = log2 N`. Up to `N = 4` the direct product is used (the
/// change point is explained in `docs/expansion/large-dimension-fast-product.md`).
///
/// **Precision:** checked arithmetic in the caller type; the rounding error of `f32` and `f64`
/// is larger than that of [`mul_large_direct`]. **Range:** `i64` operations are checked and an
/// overflow in a partial sum is an error although the result may fit. `work` holds at least
/// [`large_work_len`]`(N)` values; its content is not defined after the call.
///
/// # Usage
///
/// Pass `gammas` (level 1 first), two elements of `2^gammas.len()` coefficients, an `out` slice and a `work` slice of [`large_work_len`] values. Use it for `N` above 16 where the direct product is slow.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::large::{large_work_len, mul_large};
/// let g = [-1_i8; 5];
/// let mut a = [0_i64; 32];
/// let mut b = [0_i64; 32];
/// a[1] = 1; // e1
/// b[2] = 1; // e2
/// let mut out = [0_i64; 32];
/// let mut work = [0_i64; 4096];
/// mul_large(&g, &a, &b, &mut out, &mut work[..large_work_len(32)]).unwrap();
/// assert_eq!(out[3], 1); // e1 e2 = e3
/// ```
///
/// # References
///
/// - Lemley 2026, Quasilinear multiplication in the Cayley-Dickson tower; locator missing; not read by us; for the algorithm
/// - method: `docs/methods/large.md#mul_large`
///
/// # See also
///
/// [`mul_large_fast`], [`mul_large_direct`], [`crate::cd::mul`], [`large_multiplication_count`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad `gammas` (empty, more than 12, or a value not -1 or +1), a
/// length of `a` or `b` different from `2^gammas.len()`, a NaN or infinite coefficient, a short
/// `out` or a short `work`; [`Error::NoValue`] for an overflow, a non-finite value or an odd
/// integer to halve.
pub fn mul_large<S: LargeScalar>(
    gammas: &[i8],
    a: &[S],
    b: &[S],
    out: &mut [S],
    work: &mut [S],
) -> Result<(), Error> {
    run(Method::Auto, gammas, a, b, out, work).map(|_| ())
}

/// Like [`mul_large`] but always with the fast method, for every `N` from 2 to 4096.
///
/// # Usage
///
/// Use it to test the fast method on small `N`; for normal work call [`mul_large`].
///
/// # Examples
///
/// ```
/// use ricemath_algebras::large::{large_work_len, mul_large_fast};
/// let (a, b) = ([1_i64, 2], [3_i64, 4]);
/// let mut out = [0_i64; 2];
/// let mut work = [0_i64; 4];
/// mul_large_fast(&[-1], &a, &b, &mut out, &mut work[..large_work_len(2)]).unwrap();
/// assert_eq!(out, [-5, 10]);
/// ```
///
/// # References
///
/// - Lemley 2026, Quasilinear multiplication in the Cayley-Dickson tower; locator missing; not read by us; for the algorithm
/// - method: `docs/methods/large.md#mul_large_fast`
///
/// # See also
///
/// [`mul_large`], [`mul_large_direct`], [`large_fast_multiplication_count`].
///
/// # Errors
///
/// As [`mul_large`].
pub fn mul_large_fast<S: LargeScalar>(
    gammas: &[i8],
    a: &[S],
    b: &[S],
    out: &mut [S],
    work: &mut [S],
) -> Result<(), Error> {
    run(Method::Fast, gammas, a, b, out, work).map(|_| ())
}

/// The direct sum `out = sum a_i b_j s(i, j) e_(i xor j)`: `N * N` multiplications, no work
/// memory. For tests and small `N`.
///
/// # Usage
///
/// Use it as the reference for the fast method or when `N` is small and no work memory is wanted.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::large::mul_large_direct;
/// let mut out = [0_i64; 2];
/// mul_large_direct(&[-1], &[1_i64, 2], &[3, 4], &mut out).unwrap();
/// assert_eq!(out, [-5, 10]);
/// ```
///
/// # References
///
/// - method: `docs/methods/large.md#mul_large_direct`
///
/// # See also
///
/// [`mul_large`], [`crate::cd::mul`] (at most 64 parts).
///
/// # Errors
///
/// [`Error::InvalidInput`] as for [`mul_large`] (without `work`); [`Error::NoValue`] for an
/// overflow or a non-finite value.
pub fn mul_large_direct<S: Scalar>(
    gammas: &[i8],
    a: &[S],
    b: &[S],
    out: &mut [S],
) -> Result<(), Error> {
    let n = check_gammas(gammas)?;
    check_elem("a", a, n)?;
    check_elem("b", b, n)?;
    check_out(out, n)?;
    direct_core(&mut 0, gammas, a, b, out)
}

/// The conjugate `out = a*`: part 0 stays, every other part changes its sign. `N = a.len()`
/// as for [`mul_large`].
///
/// # Usage
///
/// Pass the gammas of the algebra and an element of `2^gammas.len()` coefficients.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::large::conj_large;
/// let mut out = [0_i64; 2];
/// conj_large(&[-1], &[1_i64, 2], &mut out).unwrap();
/// assert_eq!(out, [1, -2]);
/// ```
///
/// # References
///
/// - method: `docs/methods/large.md#conj_large`
///
/// # See also
///
/// [`crate::cd::conj`], [`norm_large`].
///
/// # Errors
///
/// [`Error::InvalidInput`] as for [`mul_large`]; [`Error::NoValue`] for `i64::MIN`.
pub fn conj_large<S: Scalar>(gammas: &[i8], a: &[S], out: &mut [S]) -> Result<(), Error> {
    let n = check_gammas(gammas)?;
    check_elem("a", a, n)?;
    check_out(out, n)?;
    for (j, (o, &v)) in out.iter_mut().zip(a).enumerate() {
        *o = if j == 0 { v } else { neg(v)? };
    }
    Ok(())
}

/// The norm `a a* = sum w_j a_j^2` (the weights of the doubling; all 1 when every gamma is -1).
///
/// # Usage
///
/// Pass the gammas of the algebra and an element of `2^gammas.len()` coefficients; the result is a real number of the caller type.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::large::norm_large;
/// assert_eq!(norm_large(&[-1], &[3_i64, 4]).unwrap(), 25);
/// assert_eq!(norm_large(&[1], &[3_i64, 4]).unwrap(), -7);
/// ```
///
/// # References
///
/// - method: `docs/methods/large.md#norm_large`
///
/// # See also
///
/// [`crate::cd::norm`], [`conj_large`].
///
/// # Errors
///
/// [`Error::InvalidInput`] as for [`mul_large`]; [`Error::NoValue`] for an overflow.
pub fn norm_large<S: Scalar>(gammas: &[i8], a: &[S]) -> Result<S, Error> {
    let n = check_gammas(gammas)?;
    check_elem("a", a, n)?;
    let mut total = S::ZERO;
    let mut cx = 0_u64;
    for (j, &v) in a.iter().enumerate() {
        let t = mulc(&mut cx, v, v)?;
        total = if wsign(gammas, j) > 0 {
            add(total, t)?
        } else {
            sub(total, t)?
        };
    }
    Ok(total)
}

fn count_c(gam: &[i8], comp: bool) -> u64 {
    let n = gam.len();
    if n < 2 {
        return 0;
    }
    let h = 1_u64 << (n - 1);
    let per = if comp { 3 } else { 1 };
    let mut c = 6 * (h - 1) * per;
    let m = gam.last().copied().unwrap_or(1);
    if n >= 3 {
        let lower = gam.get(..n - 1).unwrap_or(&[]);
        c += if comp || m > 0 {
            2 * count_c(lower, comp)
        } else {
            count_c(lower, true)
        };
    }
    c
}

/// The number of multiplications of the fast method for `gammas` (the measured count of
/// [`mul_large_fast`]).
///
/// # Usage
///
/// Use it to compare the cost of the methods before a call.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::large::large_fast_multiplication_count;
/// assert!(large_fast_multiplication_count(&[-1; 9]).unwrap() < 20000);
/// ```
///
/// # References
///
/// - Lemley 2026, Quasilinear multiplication in the Cayley-Dickson tower; locator missing; not read by us; for the algorithm
/// - method: `docs/methods/large.md#large_fast_multiplication_count`
///
/// # See also
///
/// [`large_multiplication_count`], [`mul_large_fast`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad `gammas`.
pub fn large_fast_multiplication_count(gammas: &[i8]) -> Result<u64, Error> {
    let n = check_gammas(gammas)?;
    let n = u64::try_from(n).unwrap_or(0);
    Ok(1 + 3 * (n - 1) + count_c(gammas, false))
}

/// The number of multiplications that [`mul_large`] uses for `gammas`: `N * N` up to `N = 4`,
/// else [`large_fast_multiplication_count`].
///
/// # Usage
///
/// Use it to learn the cost of [`mul_large`] before a call.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::large::large_multiplication_count;
/// assert_eq!(large_multiplication_count(&[-1; 2]).unwrap(), 16);
/// assert!(large_multiplication_count(&[-1; 9]).unwrap() < 20000);
/// ```
///
/// # References
///
/// - method: `docs/methods/large.md#large_multiplication_count`
///
/// # See also
///
/// [`large_fast_multiplication_count`], [`mul_large`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for a bad `gammas`.
pub fn large_multiplication_count(gammas: &[i8]) -> Result<u64, Error> {
    let n = check_gammas(gammas)?;
    if n <= DIRECT_MAX {
        let n = u64::try_from(n).unwrap_or(0);
        Ok(n * n)
    } else {
        large_fast_multiplication_count(gammas)
    }
}

#[rustfmt::skip]
#[path = "generated/large.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::*;

    fn lcg(s: &mut u64) -> i64 {
        *s = s
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        i64::try_from((*s >> 33) % 21).unwrap_or(0) - 10
    }

    #[test]
    fn measured_count_equals_formula_and_fast_equals_direct() {
        let mut seed = 7_u64;
        for lv in 1..=8_usize {
            for variant in 0..4 {
                let mut gam = [-1_i8; 8];
                for (k, g) in gam.iter_mut().enumerate().take(lv) {
                    *g = match variant {
                        0 => -1,
                        1 => 1,
                        2 => {
                            if k % 2 == 0 {
                                1
                            } else {
                                -1
                            }
                        }
                        _ => {
                            if lcg(&mut seed) > 0 {
                                1
                            } else {
                                -1
                            }
                        }
                    };
                }
                let gam = &gam[..lv];
                let n = 1_usize << lv;
                let mut a = [0_i64; 256];
                let mut b = [0_i64; 256];
                for v in a.iter_mut().chain(b.iter_mut()) {
                    *v = lcg(&mut seed);
                }
                let (a, b) = (&a[..n], &b[..n]);
                let (mut o1, mut o2) = ([0_i64; 256], [0_i64; 256]);
                let mut work = [0_i64; 2048];
                let c = run(Method::Fast, gam, a, b, &mut o1[..n], &mut work).unwrap();
                assert_eq!(c, large_fast_multiplication_count(gam).unwrap());
                mul_large_direct(gam, a, b, &mut o2[..n]).unwrap();
                assert_eq!(o1[..n], o2[..n], "lv {lv} variant {variant}");
            }
        }
    }
}

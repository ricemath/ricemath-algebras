//! Symmetries of the standard octonions (`Signature::OCTONION`): derivations, automorphisms
//! (the group G2) and the three maps of triality.
//!
//! The tests are in `tests/octonion_symmetry.rs`, and the specification is in
//! `spec/octonion_symmetry.md`.
//!
//! A map of the 8-space is an 8 by 8 matrix `M` (type [`Matrix8`]): the column `j` holds the
//! coefficients of `M(e_j)`, so `M[i][j]` is the coefficient `i` of `M(e_j)`.
//!
//! Method (derived here; citation: none, read: none, locator: missing).
//! * Derivation of two octonions `a`, `b`: `D(x) = [[a, b], x] - 3 [a, b, x]` with the commutator
//!   `[p, q] = p q - q p` and the associator `[a, b, x] = (a b) x - a (b x)`. It is linear in `x`
//!   and satisfies `D(x y) = D(x) y + x D(y)`. A test proves this exactly on all basis pairs.
//! * A map `M` is a derivation when `M(x y) = M(x) y + x M(y)` and an automorphism when
//!   `M(x y) = M(x) M(y)`. Both rules are bilinear, so the 64 basis pairs are enough.
//! * The derivations of the octonions form a space of dimension 14 (the Lie algebra of G2). The
//!   basis [`derivation_basis`] is `D(e_i, e_j)` for 14 pairs of imaginary units; a test finds
//!   the rank 14 by exact elimination, and shows that the linear conditions of a derivation on
//!   the 64 entries leave exactly 14 free numbers.
//! * An automorphism is fixed by the images `u1`, `u2`, `u3` of the generators `e_1`, `e_2`, `e_4`.
//!   The other units are the words `e_1 e_2`, `e_1 e_4`, `e_2 e_4` and `(e_1 e_2) e_4` up to a
//!   sign; they go to the same words in `u1`, `u2`, `u3`. The triple must be a basic triple: unit
//!   imaginary vectors at right angles, with `u3` also at a right angle to `u1 u2`.
//! * The exponential of a derivation is computed by scaling (a power of 2 so that the norm is at
//!   most 1/2), 24 Taylor terms (remainder below 1e-30 of the size) and repeated squaring. The
//!   result is an automorphism up to rounding; the function also returns the measured defect.
//! * Triality. For a unit octonion `u`, let `L = (x -> u x)`, `R = (x -> x u)` and
//!   `B = (x -> u x u)`. The Moufang rule `u (x y) u = (u x)(y u)` says `B(x y) = L(x) R(y)`. So
//!   the three rotations `B`, `L`, `R` of the 8-space are tied together by the product: each one
//!   is made from the other two. This is one form of the principle of triality: the product of
//!   octonions treats its two inputs and its output in the same way, up to such triples of maps.
//!
//! ```
//! use ricemath_algebras::octonion_symmetry::{derivation_matrix, is_derivation};
//! let a = [0_i64, 1, 0, 0, 0, 0, 0, 0];
//! let b = [0_i64, 0, 1, 0, 0, 0, 0, 0];
//! let d = derivation_matrix(&a, &b)?;
//! assert!(is_derivation(&d)?);
//! # Ok::<(), ricemath_algebras::Error>(())
//! ```

use crate::cd::mul;
use crate::error::{Error, fit, invalid, no_value};
use crate::scalar::{Float, Scalar};
use crate::signature::Signature;

/// An 8 by 8 matrix, `M[i][j]` is the coefficient `i` of `M(e_j)`.
pub type Matrix8<S> = [[S; 8]; 8];

/// The pairs of imaginary units whose derivations `D(e_i, e_j)` are the basis of the derivations.
const BASIS_PAIRS: [(usize, usize); 14] = [
    (1, 2),
    (1, 3),
    (1, 4),
    (1, 5),
    (1, 6),
    (1, 7),
    (2, 3),
    (2, 4),
    (2, 5),
    (2, 6),
    (2, 7),
    (4, 5),
    (4, 6),
    (4, 7),
];

fn at<S: Scalar>(m: &Matrix8<S>, i: usize, j: usize) -> S {
    m.get(i).and_then(|r| r.get(j)).copied().unwrap_or(S::ZERO)
}

fn unit<S: Scalar>(k: usize) -> [S; 8] {
    core::array::from_fn(|i| if i == k { S::ONE } else { S::ZERO })
}

fn omul<S: Scalar>(a: &[S; 8], b: &[S; 8]) -> Result<[S; 8], Error> {
    let mut out = [S::ZERO; 8];
    mul(&Signature::OCTONION, a, b, &mut out)?;
    Ok(out)
}

fn vsub<S: Scalar>(a: &[S; 8], b: &[S; 8]) -> Result<[S; 8], Error> {
    let mut out = [S::ZERO; 8];
    for ((o, &x), &y) in out.iter_mut().zip(a).zip(b) {
        *o = fit(x.checked_sub(y))?;
    }
    Ok(out)
}

fn dot<S: Scalar>(a: &[S; 8], b: &[S; 8]) -> Result<S, Error> {
    let mut s = S::ZERO;
    for (&x, &y) in a.iter().zip(b) {
        s = fit(s.checked_add(fit(x.checked_mul(y))?))?;
    }
    Ok(s)
}

/// `M x`.
fn apply<S: Scalar>(m: &Matrix8<S>, x: &[S; 8]) -> Result<[S; 8], Error> {
    let mut out = [S::ZERO; 8];
    for (o, row) in out.iter_mut().zip(m) {
        *o = dot(row, x)?;
    }
    Ok(out)
}

fn matmul<S: Scalar>(a: &Matrix8<S>, b: &Matrix8<S>) -> Result<Matrix8<S>, Error> {
    let mut out = [[S::ZERO; 8]; 8];
    for (orow, arow) in out.iter_mut().zip(a) {
        for (j, o) in orow.iter_mut().enumerate() {
            let mut s = S::ZERO;
            for (k, &x) in arow.iter().enumerate() {
                s = fit(s.checked_add(fit(x.checked_mul(at(b, k, j)))?))?;
            }
            *o = s;
        }
    }
    Ok(out)
}

/// Gives the matrix of the derivation `D(x) = [[a, b], x] - 3 [a, b, x]` of two octonions.
///
/// With `[p, q] = p q - q p` and `[a, b, x] = (a b) x - a (b x)`; the map `x -> D(x)` is linear
/// and obeys `D(x y) = D(x) y + x D(y)`. The column `j` of the result is `D(e_j)`.
///
/// **Precision:** Checked arithmetic in the caller type (`i64`, `f32`, `f64` or `Fraction`); no float promotion. **Range:** an overflow is `NoValue`. Citation: definition above; read: none; locator: missing.
///
/// # Usage
///
/// Use this to make an element of the Lie algebra of G2 from two octonions. `a` and `b` are
/// coordinate arrays in the basis order of `Signature::OCTONION`. The result is zero when `a` and
/// `b` are real, or equal up to a real factor. Do not read it as a rotation: use
/// [`exp_derivation`] for the automorphism.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite coefficient. [`Error::NoValue`] for an overflow.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::octonion_symmetry::derivation_matrix;
/// let a = [0_i64, 1, 0, 0, 0, 0, 0, 0];
/// let b = [0_i64, 0, 1, 0, 0, 0, 0, 0];
/// let d = derivation_matrix(&a, &b)?;
/// assert_eq!(d[0], [0; 8]);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
///
/// # References
///
/// - method: `docs/methods/octonion_symmetry.md#derivation_matrix`
///
/// # See also
///
/// - [`is_derivation`]: test a matrix for the derivation rule.
/// - [`derivation_basis`]: 14 derivations that span all of them.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [G2](https://en.wikipedia.org/wiki/G2_%28mathematics%29).
pub fn derivation_matrix<S: Scalar>(a: &[S; 8], b: &[S; 8]) -> Result<Matrix8<S>, Error> {
    let three = fit(S::ONE
        .checked_add(S::ONE)
        .and_then(|t| t.checked_add(S::ONE)))?;
    let ab = omul(a, b)?;
    let ba = omul(b, a)?;
    let c = vsub(&ab, &ba)?;
    let mut out = [[S::ZERO; 8]; 8];
    for j in 0..8 {
        let x = unit::<S>(j);
        let t1 = vsub(&omul(&c, &x)?, &omul(&x, &c)?)?;
        let t2 = vsub(&omul(&ab, &x)?, &omul(a, &omul(b, &x)?)?)?;
        for (i, row) in out.iter_mut().enumerate() {
            let v1 = t1.get(i).copied().unwrap_or(S::ZERO);
            let v2 = t2.get(i).copied().unwrap_or(S::ZERO);
            if let Some(cell) = row.get_mut(j) {
                *cell = fit(v1.checked_sub(fit(three.checked_mul(v2))?))?;
            }
        }
    }
    Ok(out)
}

/// The difference of the two sides of the rule for the pair `(i, j)` of units.
fn rule_gap<S: Scalar>(m: &Matrix8<S>, i: usize, j: usize, auto: bool) -> Result<[S; 8], Error> {
    let (ei, ej) = (unit::<S>(i), unit::<S>(j));
    let (mi, mj) = (apply(m, &ei)?, apply(m, &ej)?);
    let lhs = apply(m, &omul(&ei, &ej)?)?;
    let rhs = if auto {
        omul(&mi, &mj)?
    } else {
        let p = omul(&mi, &ej)?;
        let q = omul(&ei, &mj)?;
        let mut s = [S::ZERO; 8];
        for ((o, &x), &y) in s.iter_mut().zip(&p).zip(&q) {
            *o = fit(x.checked_add(y))?;
        }
        s
    };
    vsub(&lhs, &rhs)
}

fn check_matrix<S: Scalar>(m: &Matrix8<S>) -> Result<(), Error> {
    if m.iter().flatten().all(|v| v.is_valid()) {
        Ok(())
    } else {
        Err(invalid("m", "a coefficient is not finite"))
    }
}

fn all_gaps<S: Scalar>(m: &Matrix8<S>, auto: bool) -> Result<bool, Error> {
    check_matrix(m)?;
    for i in 0..8 {
        for j in 0..8 {
            if rule_gap(m, i, j, auto)?.iter().any(|&v| v != S::ZERO) {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn largest_gap<T: Float>(m: &Matrix8<T>, auto: bool) -> Result<T, Error> {
    check_matrix(m)?;
    let mut worst = T::ZERO;
    for i in 0..8 {
        for j in 0..8 {
            for v in rule_gap(m, i, j, auto)? {
                if v.abs() > worst {
                    worst = v.abs();
                }
            }
        }
    }
    Ok(worst)
}

/// Tests whether a matrix is a derivation: `M(x y) = M(x) y + x M(y)` for all basis pairs.
///
/// The test is exact: every component of the gap must equal zero. For floats use
/// [`derivation_defect`].
///
/// **Precision:** Checked arithmetic in the caller type; exact equality. **Range:** an overflow is `NoValue`. Citation: definition above; read: none; locator: missing.
///
/// # Usage
///
/// Use it with `i64` or `Fraction` for a yes or no. A float matrix almost always answers no because
/// of rounding. The rule is bilinear, so the 64 basis pairs prove it for all inputs.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite entry. [`Error::NoValue`] for an overflow.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::octonion_symmetry::is_derivation;
/// let mut identity = [[0_i64; 8]; 8];
/// for (i, row) in identity.iter_mut().enumerate() {
///     row[i] = 1;
/// }
/// assert!(!is_derivation(&identity)?);
/// assert!(is_derivation(&[[0_i64; 8]; 8])?);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
///
/// # References
///
/// - method: `docs/methods/octonion_symmetry.md#is_derivation`
///
/// # See also
///
/// - [`derivation_defect`]: the largest gap for floats.
/// - [`is_automorphism`]: the rule for products.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [derivation](https://en.wikipedia.org/wiki/Derivation_%28differential_algebra%29).
pub fn is_derivation<S: Scalar>(m: &Matrix8<S>) -> Result<bool, Error> {
    all_gaps(m, false)
}

/// Gives the largest absolute gap of the derivation rule over the basis pairs.
///
/// `max |M(e_i e_j) - M(e_i) e_j - e_i M(e_j)|` over all components and pairs.
///
/// **Precision:** Float arithmetic of the caller type; the gap of a derivation made by [`derivation_matrix`] is a few units of rounding. **Range:** a nonfinite result is `NoValue`. Citation: definition above; read: none; locator: missing.
///
/// # Usage
///
/// Use it to test a float matrix: compare the result with a bound that you choose, such as
/// `64 * T::EPSILON` times the size of the entries.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite entry. [`Error::NoValue`] for an overflow.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::octonion_symmetry::derivation_defect;
/// assert_eq!(derivation_defect(&[[0.0_f64; 8]; 8])?, 0.0);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
///
/// # References
///
/// - method: `docs/methods/octonion_symmetry.md#derivation_defect`
///
/// # See also
///
/// - [`is_derivation`]: the exact yes or no.
/// - [`automorphism_defect`]: the same for the rule of products.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [derivation](https://en.wikipedia.org/wiki/Derivation_%28differential_algebra%29).
pub fn derivation_defect<T: Float>(m: &Matrix8<T>) -> Result<T, Error> {
    largest_gap(m, false)
}

/// Tests whether a matrix is an automorphism: `M(x y) = M(x) M(y)` for all basis pairs.
///
/// The test is exact. It does not test that `M` is invertible, but a map with this rule that is
/// not zero is an automorphism: `M(1)` is then an idempotent that acts as the unit.
///
/// **Precision:** Checked arithmetic in the caller type; exact equality. **Range:** an overflow is `NoValue`. Citation: definition above; read: none; locator: missing.
///
/// # Usage
///
/// Use it with `i64` or `Fraction` for a yes or no. The zero matrix passes the rule, so also test
/// that `M(e_0)` is `e_0` when you need a real automorphism. For floats use
/// [`automorphism_defect`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite entry. [`Error::NoValue`] for an overflow.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::octonion_symmetry::is_automorphism;
/// let mut identity = [[0_i64; 8]; 8];
/// for (i, row) in identity.iter_mut().enumerate() {
///     row[i] = 1;
/// }
/// assert!(is_automorphism(&identity)?);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
///
/// # References
///
/// - method: `docs/methods/octonion_symmetry.md#is_automorphism`
///
/// # See also
///
/// - [`automorphism_defect`]: the largest gap for floats.
/// - [`automorphism_from_triple`]: make an automorphism.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [G2](https://en.wikipedia.org/wiki/G2_%28mathematics%29).
pub fn is_automorphism<S: Scalar>(m: &Matrix8<S>) -> Result<bool, Error> {
    all_gaps(m, true)
}

/// Gives the largest absolute gap of the automorphism rule over the basis pairs.
///
/// `max |M(e_i e_j) - M(e_i) M(e_j)|` over all components and pairs.
///
/// **Precision:** Float arithmetic of the caller type; the gap of a matrix from [`exp_derivation`] is a few units of rounding. **Range:** a nonfinite result is `NoValue`. Citation: definition above; read: none; locator: missing.
///
/// # Usage
///
/// Use it to test a float matrix against a bound that you choose.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite entry. [`Error::NoValue`] for an overflow.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::octonion_symmetry::automorphism_defect;
/// let mut identity = [[0.0_f64; 8]; 8];
/// for (i, row) in identity.iter_mut().enumerate() {
///     row[i] = 1.0;
/// }
/// assert_eq!(automorphism_defect(&identity)?, 0.0);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
///
/// # References
///
/// - method: `docs/methods/octonion_symmetry.md#automorphism_defect`
///
/// # See also
///
/// - [`is_automorphism`]: the exact yes or no.
/// - [`derivation_defect`]: the same for the derivation rule.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [G2](https://en.wikipedia.org/wiki/G2_%28mathematics%29).
pub fn automorphism_defect<T: Float>(m: &Matrix8<T>) -> Result<T, Error> {
    largest_gap(m, true)
}

/// Gives 14 derivations that span all derivations of the octonions.
///
/// The matrices are `D(e_i, e_j)` (see [`derivation_matrix`]) for 14 pairs of imaginary units.
/// The entries are whole numbers. The 14 matrices are linearly independent
/// over the rationals and the space of all derivations has dimension 14 (a test proves both by
/// exact elimination).
///
/// **Precision:** Whole entries, exact in every type. **Range:** none. Citation: definition above; read: none; locator: missing.
///
/// # Usage
///
/// Use them as a basis of the Lie algebra of G2: a general derivation is `sum c_k B_k`. Any
/// scalar type works, `i64` and `Fraction` give exact matrices.
///
/// # Errors
///
/// [`Error::NoValue`] only when the type cannot hold a small whole number.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::octonion_symmetry::{derivation_basis, is_derivation};
/// let basis = derivation_basis::<i64>()?;
/// assert_eq!(basis.len(), 14);
/// assert!(is_derivation(&basis[0])?);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
///
/// # References
///
/// - method: `docs/methods/octonion_symmetry.md#derivation_basis`
///
/// # See also
///
/// - [`derivation_matrix`]: one derivation of two octonions.
/// - [`exp_derivation`]: the automorphism of a derivation.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [G2](https://en.wikipedia.org/wiki/G2_%28mathematics%29).
pub fn derivation_basis<S: Scalar>() -> Result<[Matrix8<S>; 14], Error> {
    let mut out = [[[S::ZERO; 8]; 8]; 14];
    for (slot, &(i, j)) in out.iter_mut().zip(BASIS_PAIRS.iter()) {
        *slot = derivation_matrix(&unit::<S>(i), &unit::<S>(j))?;
    }
    Ok(out)
}

/// The words of the generators `g1 = e_1`, `g2 = e_2`, `g3 = e_4` that give the seven units.
fn word<S: Scalar>(k: usize, g: &[[S; 8]; 3]) -> Result<[S; 8], Error> {
    let [g1, g2, g3] = g;
    match k {
        0 => Ok(*g1),
        1 => Ok(*g2),
        2 => omul(g1, g2),
        3 => Ok(*g3),
        4 => omul(g1, g3),
        5 => omul(g2, g3),
        _ => omul(&omul(g1, g2)?, g3),
    }
}

/// The matrix of the map that sends `e_1`, `e_2`, `e_4` to `u`, built from the words.
fn triple_matrix<S: Scalar>(u: &[[S; 8]; 3]) -> Result<Matrix8<S>, Error> {
    let base: [[S; 8]; 3] = [unit(1), unit(2), unit(4)];
    let mut out = [[S::ZERO; 8]; 8];
    if let Some(cell) = out.first_mut().and_then(|r| r.first_mut()) {
        *cell = S::ONE;
    }
    for k in 0..7 {
        let src = word(k, &base)?;
        let image = word(k, u)?;
        let (idx, sign) = src
            .iter()
            .enumerate()
            .find(|&(_, &v)| v != S::ZERO)
            .ok_or_else(|| no_value("a word of the generators is zero"))?;
        let negative = *sign != S::ONE;
        for (row, &v) in out.iter_mut().zip(&image) {
            if let Some(cell) = row.get_mut(idx) {
                *cell = if negative { fit(v.checked_neg())? } else { v };
            }
        }
    }
    Ok(out)
}

/// The ten quantities that are zero for a basic triple: real parts, dot products, norms minus 1,
/// and the dot product of `u3` with `u1 u2`.
fn triple_gaps<S: Scalar>(u: &[[S; 8]; 3]) -> Result<[S; 10], Error> {
    let [u1, u2, u3] = u;
    let mut out = [S::ZERO; 10];
    let list = [
        u1.first().copied().unwrap_or(S::ZERO),
        u2.first().copied().unwrap_or(S::ZERO),
        u3.first().copied().unwrap_or(S::ZERO),
        dot(u1, u2)?,
        dot(u1, u3)?,
        dot(u2, u3)?,
        fit(dot(u1, u1)?.checked_sub(S::ONE))?,
        fit(dot(u2, u2)?.checked_sub(S::ONE))?,
        fit(dot(u3, u3)?.checked_sub(S::ONE))?,
        dot(u3, &omul(u1, u2)?)?,
    ];
    for (o, v) in out.iter_mut().zip(list) {
        *o = v;
    }
    Ok(out)
}

fn check_triple_values<S: Scalar>(u: &[[S; 8]; 3]) -> Result<(), Error> {
    for v in u.iter().flatten() {
        if !v.is_valid() {
            return Err(invalid("u", "a coefficient is not finite"));
        }
    }
    Ok(())
}

/// Makes the automorphism that sends `e_1`, `e_2`, `e_4` to a basic triple `u1`, `u2`, `u3`.
///
/// A basic triple has imaginary parts only (real part 0), norms 1, `u1`, `u2`, `u3` at right
/// angles to each other, and `u3` also at a right angle to `u1 u2`. The exact conditions are
/// tested with equality. The images of the other units are fixed through products: `e_3 -> +-u1 u2`,
/// `e_5 -> +-u1 u3`, `e_6 -> +-u2 u3`, `e_7 -> +-(u1 u2) u3` (the sign is that of the unit product).
///
/// **Precision:** Checked arithmetic in the caller type; the conditions are exact, so use `i64` or `Fraction` for them (see [`automorphism_from_triple_float`] for floats). **Range:** an overflow is `NoValue`. Citation: derived above; read: none; locator: missing.
///
/// # Usage
///
/// Give three imaginary octonions in basis order. The result `M` has `M(e_0) = e_0`, is
/// orthogonal and passes [`is_automorphism`]. With `u = (e_1, e_2, e_4)` it is the identity.
///
/// # Errors
///
/// [`Error::InvalidInput`] naming `u` for a nonfinite coefficient or when the triple is not
/// basic (for example `u3 = u1 u2`). [`Error::NoValue`] for an overflow.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::octonion_symmetry::{automorphism_from_triple, is_automorphism};
/// let e = |k: usize| core::array::from_fn(|i| i64::from(i == k));
/// let m = automorphism_from_triple(&[e(2), e(4), e(1)])?;
/// assert!(is_automorphism(&m)?);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
///
/// # References
///
/// - method: `docs/methods/octonion_symmetry.md#automorphism_from_triple`
///
/// # See also
///
/// - [`automorphism_from_triple_float`]: the same with a tolerance.
/// - [`is_automorphism`]: test the result.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [octonion](https://en.wikipedia.org/wiki/Octonion).
pub fn automorphism_from_triple<S: Scalar>(u: &[[S; 8]; 3]) -> Result<Matrix8<S>, Error> {
    check_triple_values(u)?;
    if triple_gaps(u)?.iter().any(|&g| g != S::ZERO) {
        return Err(invalid(
            "u",
            "not a basic triple of unit imaginary octonions",
        ));
    }
    triple_matrix(u)
}

/// Makes the automorphism of a basic triple with a tolerance, for float types.
///
/// Like [`automorphism_from_triple`], but each of the ten conditions may be off by `tol` (an
/// absolute bound, at least 0). The result is an automorphism with defect of order `tol`.
///
/// **Precision:** Float arithmetic; the defect of the result is about `tol` times a small whole number plus rounding. **Range:** a nonfinite result is `NoValue`. Citation: derived above; read: none; locator: missing.
///
/// # Usage
///
/// Use `tol` near `64 * T::EPSILON` for a triple that comes from rounded computation. Test the
/// result with [`automorphism_defect`].
///
/// # Errors
///
/// [`Error::InvalidInput`] naming `u` for a nonfinite coefficient or a triple that is not basic
/// within `tol`; naming `tol` for a negative or nonfinite tolerance. [`Error::NoValue`] for an
/// overflow.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::octonion_symmetry::{automorphism_defect, automorphism_from_triple_float};
/// let e = |k: usize| core::array::from_fn(|i| f64::from(u8::from(i == k)));
/// let m = automorphism_from_triple_float(&[e(1), e(2), e(4)], 1e-12)?;
/// assert!(automorphism_defect(&m)? < 1e-12);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
///
/// # References
///
/// - method: `docs/methods/octonion_symmetry.md#automorphism_from_triple_float`
///
/// # See also
///
/// - [`automorphism_from_triple`]: the exact version.
/// - [`exp_derivation`]: another way to make an automorphism.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [octonion](https://en.wikipedia.org/wiki/Octonion).
pub fn automorphism_from_triple_float<T: Float>(
    u: &[[T; 8]; 3],
    tol: T,
) -> Result<Matrix8<T>, Error> {
    if !(tol.is_finite() && tol >= T::ZERO) {
        return Err(invalid("tol", "must be finite and not negative"));
    }
    check_triple_values(u)?;
    if triple_gaps(u)?.iter().any(|&g| g.abs() > tol) {
        return Err(invalid(
            "u",
            "not a basic triple of unit imaginary octonions",
        ));
    }
    triple_matrix(u)
}

fn inf_norm<T: Float>(m: &Matrix8<T>) -> Result<T, Error> {
    let mut worst = T::ZERO;
    for row in m {
        let mut s = T::ZERO;
        for v in row {
            s = fit(s.checked_add(v.abs()))?;
        }
        if s > worst {
            worst = s;
        }
    }
    Ok(worst)
}

/// Gives the exponential `exp(D)` of a derivation matrix, and the defect of the result.
///
/// Scaling and squaring: `A = D / 2^s` with norm at most 1/2, 24 Taylor terms (the truncation
/// error is below `1e-30` times the size of `exp(A)` and is far below rounding for `f32` and
/// `f64`), then `s` squarings. The second value is [`automorphism_defect`] of the result: the
/// error of the result as an automorphism, measured on the basis pairs. It is about
/// `2^s * ||D|| * T::EPSILON` times a small whole number. When `D` is not a derivation the
/// result is not an automorphism and the defect shows it.
///
/// **Precision:** Float arithmetic of the caller type. **Range:** a nonfinite result is `NoValue`. Citation: scaling and squaring is derived here; read: none; locator: missing.
///
/// # Usage
///
/// Use it with a derivation from [`derivation_matrix`] or a sum of [`derivation_basis`] matrices.
/// The result is orthogonal (the derivations are antisymmetric) and keeps `e_0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite entry. [`Error::NoValue`] when the result is not
/// finite.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::octonion_symmetry::{derivation_matrix, exp_derivation};
/// let e = |k: usize| core::array::from_fn(|i| f64::from(u8::from(i == k)));
/// let d = derivation_matrix(&e(1), &e(2))?;
/// let (m, defect) = exp_derivation(&d)?;
/// assert!(defect < 1e-12);
/// assert!((m[0][0] - 1.0).abs() < 1e-12);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
///
/// # References
///
/// - method: `docs/methods/octonion_symmetry.md#exp_derivation`
///
/// # See also
///
/// - [`derivation_matrix`]: make a derivation.
/// - [`automorphism_defect`]: the error value that is returned.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [matrix exponential](https://en.wikipedia.org/wiki/Matrix_exponential).
pub fn exp_derivation<T: Float>(d: &Matrix8<T>) -> Result<(Matrix8<T>, T), Error> {
    check_matrix(d)?;
    let mut norm = inf_norm(d)?;
    let mut s = 0_u32;
    while norm > T::HALF && s < 2000 {
        norm = norm * T::HALF;
        s += 1;
    }
    let scale = i32::try_from(s).map_err(|_| no_value("the scaling does not fit"))?;
    let mut a = *d;
    for v in a.iter_mut().flatten() {
        *v = v.scale2(-scale);
    }
    let mut identity = [[T::ZERO; 8]; 8];
    for (i, row) in identity.iter_mut().enumerate() {
        if let Some(c) = row.get_mut(i) {
            *c = T::ONE;
        }
    }
    let mut sum = identity;
    let mut term = identity;
    for k in 1..=24_u32 {
        term = matmul(&term, &a)?;
        let inv = T::ONE / T::from_f64(f64::from(k));
        for (sv, tv) in sum.iter_mut().flatten().zip(term.iter_mut().flatten()) {
            *tv = *tv * inv;
            *sv = fit(sv.checked_add(*tv))?;
        }
    }
    for _ in 0..s {
        sum = matmul(&sum, &sum)?;
    }
    let defect = automorphism_defect(&sum)?;
    Ok((sum, defect))
}

/// Gives the three maps of a unit octonion `u` as matrices: `L: x -> u x`, `R: x -> x u` and
/// `B: x -> u x u`.
///
/// The result is `[L, R, B]`. The matrix `B` is `L R` (the order does not matter, because the
/// octonions are flexible). With the norm of `u` equal to 1 the three are orthogonal: rotations
/// of the 8-space. The rule `u (x y) u = (u x)(y u)` reads `B(x y) = L(x) R(y)`: the three maps
/// are tied by the product. This is one form of the principle of triality: the roles of the two
/// factors and of the product can be exchanged, each time with a triple of maps like this one.
///
/// **Precision:** Checked arithmetic in the caller type. **Range:** an overflow is `NoValue`. Citation: Moufang identity, derived and tested here; read: none; locator: missing.
///
/// # Usage
///
/// Use it to apply the maps as matrices. `u` need not have norm 1 for the identity, but only a
/// unit `u` gives rotations. Check the identity with [`triality_identity_holds`].
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite coefficient. [`Error::NoValue`] for an overflow.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::octonion_symmetry::triality_matrices;
/// let u = [0_i64, 1, 0, 0, 0, 0, 0, 0];
/// let [l, r, b] = triality_matrices(&u)?;
/// assert_eq!(l[2][3], -r[2][3]);
/// assert_eq!(b[1][1], -1);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
///
/// # References
///
/// - method: `docs/methods/octonion_symmetry.md#triality_matrices`
///
/// # See also
///
/// - [`triality_identity_holds`]: the identity as a test function.
/// - [`derivation_matrix`]: infinitesimal symmetries.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [triality](https://en.wikipedia.org/wiki/Triality).
pub fn triality_matrices<S: Scalar>(u: &[S; 8]) -> Result<[Matrix8<S>; 3], Error> {
    let mut l = [[S::ZERO; 8]; 8];
    let mut r = [[S::ZERO; 8]; 8];
    for j in 0..8 {
        let e = unit::<S>(j);
        let (lc, rc) = (omul(u, &e)?, omul(&e, u)?);
        for (i, (lrow, rrow)) in l.iter_mut().zip(r.iter_mut()).enumerate() {
            if let (Some(a), Some(b)) = (lrow.get_mut(j), rrow.get_mut(j)) {
                *a = lc.get(i).copied().unwrap_or(S::ZERO);
                *b = rc.get(i).copied().unwrap_or(S::ZERO);
            }
        }
    }
    let b = matmul(&l, &r)?;
    Ok([l, r, b])
}

/// Tests the identity `u (x y) u = (u x)(y u)` for given octonions.
///
/// The test is exact equality of the two sides. The identity is a Moufang identity: it holds for
/// every `u`, `x` and `y` of the octonions. In terms of the maps of [`triality_matrices`] it is
/// `B(x y) = L(x) R(y)`.
///
/// **Precision:** Checked arithmetic in the caller type; use `i64` or `Fraction` for a sure answer. **Range:** an overflow is `NoValue`. Citation: Moufang identity, tested here; read: none; locator: missing.
///
/// # Usage
///
/// Use it as a check for exact inputs. With floats the sides differ by rounding and the answer
/// may be no.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a nonfinite coefficient. [`Error::NoValue`] for an overflow.
///
/// # Examples
///
/// ```
/// use ricemath_algebras::octonion_symmetry::triality_identity_holds;
/// let u = [1_i64, 1, 0, 0, 0, 0, 0, 0];
/// let x = [0_i64, 0, 1, 0, 0, 0, 0, 0];
/// let y = [0_i64, 0, 0, 0, 1, 0, 0, 0];
/// assert!(triality_identity_holds(&u, &x, &y)?);
/// # Ok::<(), ricemath_algebras::Error>(())
/// ```
///
/// # References
///
/// - method: `docs/methods/octonion_symmetry.md#triality_identity_holds`
///
/// # See also
///
/// - [`triality_matrices`]: the three maps as matrices.
/// - [`is_automorphism`]: another symmetry test.
///
/// # How it fits
///
/// The related functions are listed under See also. Method background: [Moufang loop](https://en.wikipedia.org/wiki/Moufang_loop).
pub fn triality_identity_holds<S: Scalar>(
    u: &[S; 8],
    x: &[S; 8],
    y: &[S; 8],
) -> Result<bool, Error> {
    let lhs = omul(&omul(u, &omul(x, y)?)?, u)?;
    let rhs = omul(&omul(u, x)?, &omul(y, u)?)?;
    Ok(lhs == rhs)
}

#[rustfmt::skip]
#[path = "generated/octonion_symmetry.rs"]
mod forms;
pub use forms::*;

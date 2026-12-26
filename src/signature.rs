//! The signature of a Cayley-Dickson algebra: one parameter gamma in {-1, 0, 1} per doubling.
//!
//! Design point C3 (`PLAN.md`). The algebra of a signature `(g_1, ..., g_m)` has dimension
//! `2^m`. Level `k` doubles the algebra `A` of level `k - 1` to pairs `(a, b)` of `A` with
//!
//! ```text
//! (a, b) (c, d) = (a c + g_k d* b,  d a + b c*)       (a, b)* = (a*, -b)
//! ```
//!
//! Level 0 is the real numbers (`x* = x`). The basis element `e_i` has the coefficient 1 at
//! index `i` and 0 elsewhere; bit `k - 1` of `i` says that `e_i` is in the second half at level
//! `k`. So `e_1^2 = g_1`, and `g_k = -1` at each level gives the complex numbers, the
//! quaternions, the octonions and the sedenions. `g_1 = 1` gives the split-complex numbers,
//! `g_1 = 0` the dual numbers.

use crate::error::{Error, invalid};

/// The largest number of doublings.
pub const MAX_LEVELS: usize = 6;

/// The largest dimension, `2^MAX_LEVELS`.
pub const MAX_DIM: usize = 1 << MAX_LEVELS;

/// The gammas of a Cayley-Dickson algebra, from the first doubling of the reals up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Signature {
    gammas: [i8; MAX_LEVELS],
    levels: usize,
}

const fn sig(gammas: [i8; MAX_LEVELS], levels: usize) -> Signature {
    Signature { gammas, levels }
}

impl Signature {
    /// The real numbers (no doubling, dimension 1).
    pub const REAL: Self = sig([0; MAX_LEVELS], 0);
    /// The complex numbers `(-1)`.
    pub const COMPLEX: Self = sig([-1, 0, 0, 0, 0, 0], 1);
    /// The quaternions `(-1, -1)`: `e_1 = i`, `e_2 = j`, `e_3 = k = i j`.
    pub const QUATERNION: Self = sig([-1, -1, 0, 0, 0, 0], 2);
    /// The octonions `(-1, -1, -1)`.
    pub const OCTONION: Self = sig([-1, -1, -1, 0, 0, 0], 3);
    /// The sedenions `(-1, -1, -1, -1)`.
    pub const SEDENION: Self = sig([-1, -1, -1, -1, 0, 0], 4);
    /// The split-complex (hyperbolic) numbers `(1)`: `e_1^2 = 1`.
    pub const SPLIT_COMPLEX: Self = sig([1, 0, 0, 0, 0, 0], 1);
    /// The dual numbers `(0)`: `e_1^2 = 0`.
    pub const DUAL: Self = sig([0; MAX_LEVELS], 1);
    /// The split-quaternions (coquaternions) `(-1, 1)`: `e_1^2 = -1`, `e_2^2 = e_3^2 = 1`.
    pub const SPLIT_QUATERNION: Self = sig([-1, 1, 0, 0, 0, 0], 2);
    /// The split-octonions `(-1, -1, 1)`.
    pub const SPLIT_OCTONION: Self = sig([-1, -1, 1, 0, 0, 0], 3);

    /// The signature of the gammas `g_1, ..., g_m` (`m <= MAX_LEVELS`).
    ///
    /// # Usage
    ///
    /// Construct a split, degenerate or mixed algebra from dimensionless gammas in
    /// first-doubling order. Supply zero to [`MAX_LEVELS`] (six) values, each -1, 0
    /// or 1; an empty slice selects the reals. Use [`Self::standard`] when all gammas
    /// are -1. The slice contains one value per doubling, not per basis element.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] names `gammas` when there are more than
    /// [`MAX_LEVELS`] values or a value is not -1, 0 or 1.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_algebras::Signature;
    /// let sig = Signature::new(&[-1, 1])?;
    /// assert_eq!(sig, Signature::SPLIT_QUATERNION);
    /// # Ok::<(), ricemath_algebras::Error>(())
    /// ```
    ///
    /// # References
    ///
    /// - method: `docs/methods/signature.md#signaturenew`
    ///
    /// # See also
    ///
    /// - [`Self::standard`]: construct a signature with every gamma -1.
    /// - [`Self::gammas`]: inspect the active gammas.
    /// - [`Self::dim`]: get the required number of element coefficients.
    pub fn new(gammas: &[i8]) -> Result<Self, Error> {
        if gammas.len() > MAX_LEVELS {
            return Err(invalid("gammas", "at most MAX_LEVELS (6) values"));
        }
        let mut g = [0; MAX_LEVELS];
        for (slot, &v) in g.iter_mut().zip(gammas) {
            if !(-1..=1).contains(&v) {
                return Err(invalid("gammas", "each value must be -1, 0 or 1"));
            }
            *slot = v;
        }
        Ok(sig(g, gammas.len()))
    }

    /// The standard algebra of `levels` doublings with every gamma -1 (reals, complex
    /// numbers, quaternions, octonions, sedenions, ...).
    ///
    /// # Usage
    ///
    /// Construct an algebra with every gamma -1 from a dimensionless doubling count
    /// in `0..=MAX_LEVELS` (zero to six). Zero selects the reals. Use [`Self::new`]
    /// for split or degenerate gammas. Do not pass the desired dimension here:
    /// the dimension is `2^levels`, not `levels`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] names `levels` when it exceeds [`MAX_LEVELS`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_algebras::Signature;
    /// let sig = Signature::standard(3)?;
    /// assert_eq!(sig, Signature::OCTONION);
    /// # Ok::<(), ricemath_algebras::Error>(())
    /// ```
    ///
    /// # References
    ///
    /// - method: `docs/methods/signature.md#signaturestandard`
    ///
    /// # See also
    ///
    /// - [`Self::new`]: choose each gamma explicitly.
    /// - [`Self::levels`]: inspect the doubling count.
    /// - [`Self::dim`]: obtain the corresponding dimension.
    pub fn standard(levels: usize) -> Result<Self, Error> {
        if levels > MAX_LEVELS {
            return Err(invalid("levels", "at most MAX_LEVELS (6)"));
        }
        let mut g = [0; MAX_LEVELS];
        for slot in g.iter_mut().take(levels) {
            *slot = -1;
        }
        Ok(sig(g, levels))
    }

    /// The gammas, from the first doubling up.
    ///
    /// # Usage
    ///
    /// Inspect the dimensionless gammas of any validated signature, in doubling
    /// order. The returned slice has [`Self::levels`] entries, each -1, 0 or 1;
    /// it is empty for the reals. Use [`Self::dim`] for element slice lengths.
    /// Do not treat the gammas as the coefficients of an algebra element.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_algebras::Signature;
    /// assert_eq!(Signature::SPLIT_QUATERNION.gammas(), &[-1, 1]);
    /// ```
    ///
    /// # References
    ///
    /// - method: `docs/methods/signature.md#signaturegammas`
    ///
    /// # See also
    ///
    /// - [`Self::new`]: construct a signature from these parameters.
    /// - [`Self::levels`]: count the active gammas.
    /// - [`Self::dim`]: count the basis elements instead.
    #[must_use]
    pub fn gammas(&self) -> &[i8] {
        self.gammas.get(..self.levels).unwrap_or(&[])
    }

    /// The number of doublings.
    ///
    /// # Usage
    ///
    /// Read the dimensionless doubling count of any validated signature, in
    /// `0..=MAX_LEVELS` (zero to six). Use [`Self::dim`] for element slice lengths;
    /// levels count doublings, not coefficients. The reals have zero levels.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_algebras::Signature;
    /// assert_eq!(Signature::OCTONION.levels(), 3);
    /// assert_eq!(Signature::REAL.levels(), 0);
    /// ```
    ///
    /// # References
    ///
    /// - method: `docs/methods/signature.md#signaturelevels`
    ///
    /// # See also
    ///
    /// - [`Self::dim`]: dimension after these doublings.
    /// - [`Self::gammas`]: parameters for the individual doublings.
    /// - [`Self::standard`]: construct an algebra from a doubling count.
    #[must_use]
    pub fn levels(&self) -> usize {
        self.levels
    }

    /// The dimension `2^levels`.
    ///
    /// # Usage
    ///
    /// Get the number of basis coefficients needed for an element slice. For any
    /// validated signature this dimensionless count is `2^levels`, from 1 through
    /// [`MAX_DIM`] (64). Use [`Self::levels`] for the doubling count instead.
    /// Do not allocate a zero-length element for the reals: their dimension is 1.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_algebras::Signature;
    /// assert_eq!(Signature::OCTONION.dim(), 8);
    /// assert_eq!(Signature::REAL.dim(), 1);
    /// ```
    ///
    /// # References
    ///
    /// - method: `docs/methods/signature.md#signaturedim`
    ///
    /// # See also
    ///
    /// - [`Self::levels`]: doubling count rather than basis size.
    /// - [`Self::gammas`]: signature parameters.
    /// - [`mul`](crate::mul): multiplies element slices of this length.
    #[must_use]
    pub fn dim(&self) -> usize {
        1 << self.levels
    }

    /// The gamma of level `k` (`1 <= k <= levels`); 0 outside.
    pub(crate) fn gamma(&self, k: usize) -> i8 {
        k.checked_sub(1)
            .and_then(|i| self.gammas().get(i))
            .copied()
            .unwrap_or(0)
    }

    /// The weight `w_i` of the norm `N(x) = sum_i w_i x_i^2`: the product of `-g_k` over the
    /// set bits `k - 1` of `i`.
    pub(crate) fn weight(&self, i: usize) -> i8 {
        let mut w = 1;
        for k in 1..=self.levels {
            if i & (1 << (k - 1)) != 0 {
                w *= -self.gamma(k);
            }
        }
        w
    }
}

#[cfg(test)]
mod tests {
    use super::{MAX_DIM, MAX_LEVELS, Signature};
    use crate::error::Error;

    #[test]
    fn named_signatures() {
        assert_eq!(Signature::REAL.dim(), 1);
        assert_eq!(Signature::COMPLEX.gammas(), &[-1]);
        assert_eq!(Signature::QUATERNION.gammas(), &[-1, -1]);
        assert_eq!(Signature::OCTONION.dim(), 8);
        assert_eq!(Signature::SEDENION.levels(), 4);
        assert_eq!(Signature::SPLIT_COMPLEX.gammas(), &[1]);
        assert_eq!(Signature::DUAL.gammas(), &[0]);
        assert_eq!(Signature::SPLIT_QUATERNION.gammas(), &[-1, 1]);
        assert_eq!(Signature::SPLIT_OCTONION.gammas(), &[-1, -1, 1]);
        assert_eq!(Signature::standard(3), Ok(Signature::OCTONION));
        assert_eq!(Signature::new(&[-1, -1]), Ok(Signature::QUATERNION));
        assert_eq!(Signature::new(&[]), Ok(Signature::REAL));
        assert_eq!(
            Signature::standard(MAX_LEVELS).map(|s| s.dim()),
            Ok(MAX_DIM)
        );
    }

    #[test]
    fn bad_signatures() {
        assert!(matches!(
            Signature::new(&[2]),
            Err(Error::InvalidInput { name: "gammas", .. })
        ));
        assert!(matches!(
            Signature::new(&[0; 7]),
            Err(Error::InvalidInput { name: "gammas", .. })
        ));
        assert!(matches!(
            Signature::standard(7),
            Err(Error::InvalidInput { name: "levels", .. })
        ));
    }

    #[test]
    fn weights_and_gammas() {
        let s = Signature::SPLIT_QUATERNION;
        assert_eq!(
            [s.weight(0), s.weight(1), s.weight(2), s.weight(3)],
            [1, 1, -1, -1]
        );
        assert_eq!(
            (s.gamma(0), s.gamma(1), s.gamma(2), s.gamma(3)),
            (0, -1, 1, 0)
        );
        assert_eq!(Signature::DUAL.weight(1), 0);
        assert!((0..8).all(|i| Signature::OCTONION.weight(i) == 1));
    }
}

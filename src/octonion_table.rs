//! Octonion multiplication tables given by seven oriented triples, and conversion to and from the
//! convention of this crate (the standard signature `OCTONION`).
//!
//! Papers use different tables. A table is seven triples `[a, b, c]` of the units `e_1 .. e_7`
//! with `e_a e_b = e_c`, `e_b e_c = e_a` and `e_c e_a = e_b` (the reversed products have the
//! opposite sign), `e_0 = 1` and `e_i e_i = -1`. [`OctonionTable::validate`] proves that the table
//! is an octonion algebra; exactly 480 of the 3840 oriented tables on the seven lines of a
//! Fano plane are valid (a test counts them).
//!
//! Method (derived here; citation: none, read: none, locator: missing). A table is valid when
//! every pair of units lies in exactly one triple and the associator of the units is alternating
//! (an alternative algebra, with `e_i^2 = -1` and anticommuting units). Two valid tables are
//! isomorphic; the map to the crate convention sends each unit to a signed unit of the crate and
//! is found by a search over the images of three generating units.
//!
//! Named tables: [`OctonionTable::DOUBLING`] (the table of `cd`: index doubling, `e_i e_j` has
//! index `i xor j`) and [`OctonionTable::CYCLING`] (the triples `(i, i+1, i+3)` modulo 7 on the
//! units 1 to 7). No paper is named, because no paper table is in the sources of the repository.
//!
//! ```
//! use ricemath_algebras::octonion_table::OctonionTable;
//! let t = OctonionTable::CYCLING;
//! assert!(t.validate().is_ok());
//! let mut out = [0_i64; 8];
//! t.to_crate(&[0, 1, 0, 0, 0, 0, 0, 0], &mut out).unwrap();
//! let mut back = [0_i64; 8];
//! t.from_crate(&out, &mut back).unwrap();
//! assert_eq!(back, [0, 1, 0, 0, 0, 0, 0, 0]);
//! ```

use crate::cd::basis_sign;
use crate::error::{Error, check_element, check_out, fit, invalid};
use crate::scalar::Scalar;
use crate::signature::Signature;

/// An 8 by 8 table of `(sign, index)`: `e_i e_j = sign e_index`.
type Grid = [[(i8, u8); 8]; 8];

/// A signed unit of the crate: `sign e_index`.
type Image = (i8, u8);

/// A multiplication table of the octonions: seven oriented triples (see the module doc).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OctonionTable {
    triples: [[u8; 3]; 7],
}

/// The doubling triple of the lines `a < b < c`, `a xor b = c`, oriented by `basis_sign`.
const fn doubling_triple(a: u8, b: u8) -> [u8; 3] {
    let c = a ^ b;
    if basis_sign(&[-1, -1, -1], a as usize, b as usize) > 0 {
        [a, b, c]
    } else {
        [b, a, c]
    }
}

fn cell(g: &mut Grid, i: usize, j: usize) -> Option<&mut (i8, u8)> {
    g.get_mut(i)?.get_mut(j)
}

fn at(g: &Grid, i: usize, j: usize) -> (i8, usize) {
    g.get(i)
        .and_then(|r| r.get(j))
        .map_or((0, 0), |&(s, k)| (s, usize::from(k)))
}

fn unit(i: usize) -> Option<u8> {
    u8::try_from(i).ok()
}

impl OctonionTable {
    /// The table of this crate (`Signature::OCTONION`): index doubling, `e_i e_j = s e_(i xor j)`.
    pub const DOUBLING: Self = Self {
        triples: [
            doubling_triple(1, 2),
            doubling_triple(1, 4),
            doubling_triple(1, 6),
            doubling_triple(2, 4),
            doubling_triple(2, 5),
            doubling_triple(3, 4),
            doubling_triple(3, 5),
        ],
    };

    /// The table with the triples `(i, i+1, i+3)` modulo 7 on the units 1 to 7: `e_1 e_2 = e_4`,
    /// `e_2 e_3 = e_5`, and so on.
    pub const CYCLING: Self = Self {
        triples: [
            [1, 2, 4],
            [2, 3, 5],
            [3, 4, 6],
            [4, 5, 7],
            [5, 6, 1],
            [6, 7, 2],
            [7, 1, 3],
        ],
    };

    /// A table from seven oriented triples. It is not checked; use [`Self::validate`].
    ///
    /// # Usage
    ///
    /// Supply seven oriented triples of unit indices 1 through 7, then call
    /// [`Self::validate`] before relying on the algebra identities.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_algebras::octonion_table::OctonionTable;
    /// let table = OctonionTable::new(*OctonionTable::CYCLING.triples());
    /// assert!(table.validate().is_ok());
    /// ```
    ///
    /// # References
    ///
    /// - method: `docs/methods/octonion_table.md#octoniontablenew`
    ///
    /// # See also
    ///
    /// [`Self::triples`], [`Self::validate`].
    #[must_use]
    pub const fn new(triples: [[u8; 3]; 7]) -> Self {
        Self { triples }
    }

    /// The seven oriented triples.
    ///
    /// # Usage
    ///
    /// Inspect or copy the triples in their stored order. This accessor does not validate them.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_algebras::octonion_table::OctonionTable;
    /// let triples = OctonionTable::CYCLING.triples();
    /// assert_eq!(triples.first(), Some(&[1, 2, 4]));
    /// ```
    ///
    /// # References
    ///
    /// - method: `docs/methods/octonion_table.md#octoniontabletriples`
    ///
    /// # See also
    ///
    /// [`Self::new`], [`Self::validate`].
    #[must_use]
    pub const fn triples(&self) -> &[[u8; 3]; 7] {
        &self.triples
    }

    /// The full table, or an error when a triple is out of range or two triples share a pair.
    fn grid(&self) -> Result<Grid, Error> {
        let mut g: Grid = [[(0, 0); 8]; 8];
        for i in 0..8 {
            if let Some(c) = cell(&mut g, 0, i) {
                *c = (1, unit(i).unwrap_or(0));
            }
            if let Some(c) = cell(&mut g, i, 0) {
                *c = (1, unit(i).unwrap_or(0));
            }
        }
        for i in 1..8 {
            if let Some(c) = cell(&mut g, i, i) {
                *c = (-1, 0);
            }
        }
        for t in &self.triples {
            let [a, b, c] = *t;
            for (p, q, r) in [(a, b, c), (b, c, a), (c, a, b)] {
                let ok = (1..8).contains(&p) && (1..8).contains(&q) && (1..8).contains(&r);
                if !ok || p == q || q == r || p == r {
                    return Err(invalid(
                        "triples",
                        "each triple needs 3 distinct units 1 to 7",
                    ));
                }
                for (u, v, s) in [(p, q, 1_i8), (q, p, -1_i8)] {
                    match cell(&mut g, usize::from(u), usize::from(v)) {
                        Some(c) if c.0 == 0 => *c = (s, r),
                        _ => return Err(invalid("triples", "a pair of units is in two triples")),
                    }
                }
            }
        }
        for i in 1..8 {
            for j in 1..8 {
                if at(&g, i, j).0 == 0 {
                    return Err(invalid("triples", "a pair of units is in no triple"));
                }
            }
        }
        Ok(g)
    }

    /// The product `e_i e_j` as `(sign, index)`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for `i` or `j` above 7, or a table that is not a full table.
    ///
    /// # Usage
    ///
    /// Pass indices from 0 through 7, with 0 denoting the identity. The returned sign
    /// and index describe one basis product; call [`Self::validate`] separately to check
    /// that the full table satisfies the octonion identities.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_algebras::octonion_table::OctonionTable;
    /// assert_eq!(OctonionTable::CYCLING.product(1, 2), Ok((1, 4)));
    /// assert_eq!(OctonionTable::CYCLING.product(2, 1), Ok((-1, 4)));
    /// ```
    ///
    /// # References
    ///
    /// - method: `docs/methods/octonion_table.md#octoniontableproduct`
    ///
    /// # See also
    ///
    /// [`Self::validate`], [`crate::cd::basis_product`].
    pub fn product(&self, i: usize, j: usize) -> Result<(i8, usize), Error> {
        if i >= 8 {
            return Err(invalid("i", "must be below 8"));
        }
        if j >= 8 {
            return Err(invalid("j", "must be below 8"));
        }
        Ok(at(&self.grid()?, i, j))
    }

    /// Proves that the table is an octonion algebra: every pair of units is in exactly one
    /// triple, and the associator of every three units is alternating (changes its sign when two
    /// arguments are swapped).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] naming `triples` when the table is not an octonion algebra.
    ///
    /// # Usage
    ///
    /// Check a table constructed with [`Self::new`] before using its octonion identities.
    /// Conversions also perform this validation.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_algebras::octonion_table::OctonionTable;
    /// assert!(OctonionTable::CYCLING.validate().is_ok());
    /// assert!(OctonionTable::new([[1, 2, 3]; 7]).validate().is_err());
    /// ```
    ///
    /// # References
    ///
    /// - method: `docs/methods/octonion_table.md#octoniontablevalidate`
    ///
    /// # See also
    ///
    /// [`Self::new`], [`Self::product`], [`Self::to_crate`].
    pub fn validate(&self) -> Result<(), Error> {
        let g = self.grid()?;
        let assoc = |a: usize, b: usize, c: usize| -> Option<i8> {
            let (s1, k1) = at(&g, a, b);
            let (s2, k2) = at(&g, k1, c);
            let (t1, l1) = at(&g, b, c);
            let (t2, l2) = at(&g, a, l1);
            (k2 == l2).then_some(s1 * s2 - t1 * t2)
        };
        for a in 0..8 {
            for b in 0..8 {
                for c in 0..8 {
                    let d = assoc(a, b, c);
                    let ok = d.is_some()
                        && d.zip(assoc(b, a, c)).is_some_and(|(x, y)| x == -y)
                        && d.zip(assoc(a, c, b)).is_some_and(|(x, y)| x == -y);
                    if !ok {
                        return Err(invalid("triples", "the table is not an octonion algebra"));
                    }
                }
            }
        }
        Ok(())
    }

    /// The isomorphism from this table to the crate: unit `a` goes to `sign e_index`.
    fn crate_map(&self) -> Result<[Image; 8], Error> {
        self.validate()?;
        let g = self.grid()?;
        let [a, b, _] = self.triples.first().copied().unwrap_or([1, 2, 3]);
        let (a, b) = (usize::from(a), usize::from(b));
        let d = (1..8)
            .find(|&u| u != a && u != b && at(&g, a, b).1 != u)
            .unwrap_or(1);
        let crate_units: [Image; 14] = core::array::from_fn(|n| {
            let idx = u8::try_from(n / 2 + 1).unwrap_or(1);
            (if n % 2 == 0 { 1 } else { -1 }, idx)
        });
        for &ia in &crate_units {
            for &ib in &crate_units {
                for &id in &crate_units {
                    let mut f: [Option<Image>; 8] = [None; 8];
                    for (slot, v) in [(0, (1, 0)), (a, ia), (b, ib), (d, id)] {
                        if let Some(x) = f.get_mut(slot) {
                            *x = Some(v);
                        }
                    }
                    if let Some(m) = close_map(&g, f) {
                        return Ok(m);
                    }
                }
            }
        }
        Err(invalid(
            "triples",
            "no isomorphism to the crate table found",
        ))
    }

    /// Converts the element `x` (8 coefficients on the units of this table) to the convention of
    /// this crate (`Signature::OCTONION`), into `out`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for an invalid table, a wrong-length `x`, a NaN or infinite
    /// coefficient or a short `out`; [`Error::NoValue`] when a negation overflows.
    ///
    /// # Usage
    ///
    /// Pass eight coefficients in this table's convention and an output slice with at
    /// least eight entries. The conversion preserves products and fixes the real unit.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_algebras::octonion_table::OctonionTable;
    /// let table = OctonionTable::CYCLING;
    /// let x = [1_i64, 2, 3, 4, 5, 6, 7, 8];
    /// let (mut converted, mut back) = ([0_i64; 8], [0_i64; 8]);
    /// table.to_crate(&x, &mut converted).unwrap();
    /// table.from_crate(&converted, &mut back).unwrap();
    /// assert_eq!(back, x);
    /// ```
    ///
    /// # References
    ///
    /// - method: `docs/methods/octonion_table.md#octoniontableto_crate`
    ///
    /// # See also
    ///
    /// [`Self::from_crate`], [`Self::validate`], [`crate::cd::mul`].
    pub fn to_crate<S: Scalar>(&self, x: &[S], out: &mut [S]) -> Result<(), Error> {
        self.convert(x, out, false)
    }

    /// The inverse of [`Self::to_crate`]: an element in the convention of this crate to the
    /// units of this table.
    ///
    /// # Errors
    ///
    /// The same as [`Self::to_crate`].
    ///
    /// # Usage
    ///
    /// Pass eight coefficients in the crate convention and an output slice with at
    /// least eight entries to express the element in this table's convention.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_algebras::octonion_table::OctonionTable;
    /// let table = OctonionTable::CYCLING;
    /// let x = [1_i64, 2, 3, 4, 5, 6, 7, 8];
    /// let (mut converted, mut back) = ([0_i64; 8], [0_i64; 8]);
    /// table.from_crate(&x, &mut converted).unwrap();
    /// table.to_crate(&converted, &mut back).unwrap();
    /// assert_eq!(back, x);
    /// ```
    ///
    /// # References
    ///
    /// - method: `docs/methods/octonion_table.md#octoniontablefrom_crate`
    ///
    /// # See also
    ///
    /// [`Self::to_crate`], [`Self::validate`].
    pub fn from_crate<S: Scalar>(&self, x: &[S], out: &mut [S]) -> Result<(), Error> {
        self.convert(x, out, true)
    }

    fn convert<S: Scalar>(&self, x: &[S], out: &mut [S], inverse: bool) -> Result<(), Error> {
        let sig = Signature::OCTONION;
        check_element(&sig, "x", x)?;
        check_out(out, 8)?;
        let map = self.crate_map()?;
        let mut res = [S::ZERO; 8];
        for (a, &(s, k)) in map.iter().enumerate() {
            let (src, dst) = if inverse {
                (usize::from(k), a)
            } else {
                (a, usize::from(k))
            };
            let v = x.get(src).copied().unwrap_or(S::ZERO);
            if let Some(slot) = res.get_mut(dst) {
                *slot = if s < 0 { fit(v.checked_neg())? } else { v };
            }
        }
        for (o, v) in out.iter_mut().zip(res) {
            *o = v;
        }
        Ok(())
    }
}

/// Extends the images of three generating units to all units and checks the product on all
/// pairs; returns the map when it is a bijective homomorphism.
fn close_map(g: &Grid, mut f: [Option<Image>; 8]) -> Option<[Image; 8]> {
    let prod = |p: Image, q: Image| -> Image {
        let s = basis_sign(&[-1, -1, -1], usize::from(p.1), usize::from(q.1));
        (p.0 * q.0 * s, p.1 ^ q.1)
    };
    for _ in 0..3 {
        for i in 0..8 {
            for j in 0..8 {
                let (fi, fj) = (f.get(i).copied().flatten(), f.get(j).copied().flatten());
                if let (Some(p), Some(q)) = (fi, fj) {
                    let (s, k) = at(g, i, j);
                    let r = prod(p, q);
                    if let Some(slot) = f.get_mut(k)
                        && slot.is_none()
                    {
                        *slot = Some((r.0 * s, r.1));
                    }
                }
            }
        }
    }
    let mut m = [(0_i8, 0_u8); 8];
    for (o, v) in m.iter_mut().zip(f) {
        *o = v?;
    }
    let mut seen = 0_u32;
    for &(_, k) in &m {
        seen |= 1 << k;
    }
    if seen != 0xff {
        return None;
    }
    for i in 0..8 {
        for j in 0..8 {
            let (s, k) = at(g, i, j);
            let p = m.get(i).copied()?;
            let q = m.get(j).copied()?;
            let r = prod(p, q);
            let want = m.get(k).copied()?;
            if (r.0, r.1) != (want.0 * s, want.1) {
                return None;
            }
        }
    }
    Some(m)
}

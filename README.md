# ricemath-algebras

Cayley-Dickson algebras in Rust from one rule: the complex numbers, quaternions, octonions and
sedenions, and their split and degenerate forms (split-complex, dual, split-quaternion and
split-octonion numbers), up to dimension 64. Products, conjugates, norms, the algebra properties
(commutative, associative, alternative, flexible, composition), inverses and quotients, exp, ln
and powers, the split-complex polar form, the split-quaternion matrix form, dual-number
derivatives, multiplication matrices and the seven-dimensional cross product. Coefficients are
`i64` (exact; an overflow is an error, never a wrong value), `f32` or `f64`. `no_std`, no
allocation, no unsafe code.

## Status: started, nothing published

The repository is seeded: the signature type, the scalar traits, the basis product, the product,
the conjugate and the norm, the oracle fixtures of every planned function and the gate. The
SkyBuild factory writes the other functions row by row (`PLAN.md`). Nothing is on crates.io; the
crate has `publish = false`.

Every exact value is checked for equality against exact rationals (the doubling rule applied to
whole vectors) and a second independent method (the basis sign table, random identities), and
against sympy where it has the function. Every float value is checked against exact rationals or
mpmath at 60 digits with a bound per component.

An algebra is a signature: one gamma in {-1, 0, 1} per doubling. Elements are slices of
`sig.dim()` coefficients; results go into a caller slice.

```rust
use ricemath_algebras::{Signature, cd};

let q = Signature::QUATERNION;
let mut ij = [0_i64; 4];
cd::mul(&q, &[0, 1, 0, 0], &[0, 0, 1, 0], &mut ij).unwrap(); // i j = k
assert_eq!(ij, [0, 0, 0, 1]);
assert_eq!(cd::norm(&Signature::SPLIT_COMPLEX, &[1_i64, 1]), Ok(0)); // a null element
```

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.

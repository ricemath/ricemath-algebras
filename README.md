# ricemath-algebras

Cayley-Dickson algebras in Rust from one rule: the complex numbers, quaternions, octonions and
sedenions, and their split and degenerate forms (split-complex, dual, split-quaternion and
split-octonion numbers), up to dimension 64. Products, conjugates, norms, the algebra properties
(commutative, associative, alternative, flexible, composition), inverses and quotients, exp, ln
and powers, the split-complex polar form, the split-quaternion matrix form, dual-number
derivatives, multiplication matrices and the seven-dimensional cross product. Coefficients are
`i64` (exact; an overflow is an error, never a wrong value), `f32` or `f64`. `no_std`, no
allocation, no unsafe code.

## Status: 0.1.0 ready for the owner's publish

All 36 functions are implemented and re-exported at the crate root and through their modules.
The release dry run checks the package contents and the offline gate. Nothing is published;
`publish = false` remains set. See the [owner checklist](docs/release-checklist-0.1.md).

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

The measurements below come from [`docs/validation-report.json`](docs/validation-report.json).
Exact is the count `equal_o` of successful integer rows equal to route O (error rows excluded).
Float cells show `worst_o / max_k`: the largest measured component error in units of
`eps * scale_i`, followed by the largest row bound factor. Each row is checked against its
own `k`, not the column maximum; these are fixture measurements, not a bound for all inputs.
An em dash means that the report has no measurements for that type.

Ranges follow [`spec/`](spec/). Here `n = sig.dim()` is at most 64, with at most six gammas
in {-1, 0, 1}. Element slices have n coefficients and element outputs hold at least n.
Float inputs must be finite. Checked integer overflow and nonfinite arithmetic results give
`NoValue`. The logarithm domain excludes zero and negative reals; with `q = N(v)` and
`t = sqrt(abs(q))`, it requires `r > t` for q < 0 and `r > 0` for q = 0.
Dual functions return `[f(a), b f'(a)]`; their real domains also apply (tan excludes poles).

| Function | What it gives | Stated range | Exact equal | f64 error / bound | f32 error / bound |
|---|---|---|---:|---:|---:|
| `associator` | (a b) c - a (b c) | i64, f32, f64; n coefficients | 26 | 0.499 / 512 | 0.560 / 512 |
| `basis_product` | Basis sign and output index | Basis indices < sig.dim() | 285 | — | — |
| `commutator` | a b - b a | i64, f32, f64; n coefficients | 26 | 0.871 / 256 | 0.916 / 256 |
| `conj` | Conjugate a* | i64, f32, f64; n coefficients | 52 | 0.000 / 16 | 0.000 / 16 |
| `cross7` | Octonion cross product | i64, f32, f64; two 7-vectors | 10 | — | — |
| `div_left` | Left quotient inverse(b) a | f32, f64; N(b) nonzero | — | 0.513 / 512 | 0.377 / 512 |
| `div_right` | Right quotient a inverse(b) | f32, f64; N(b) nonzero | — | 0.513 / 512 | 0.383 / 512 |
| `dual_atan` | atan value and forward derivative | f32, f64; [a, b] | — | 0.709 / 16 | 0.741 / 16 |
| `dual_cos` | cos value and forward derivative | f32, f64; [a, b] | — | 0.719 / 16 | 0.529 / 16 |
| `dual_cosh` | cosh value and forward derivative | f32, f64; [a, b] | — | 1.118 / 16 | 0.562 / 16 |
| `dual_powf` | powf value and forward derivative | f32, f64; [a, b]; a > 0; finite p | — | 0.666 / 16 | 1.279 / 16 |
| `dual_sin` | sin value and forward derivative | f32, f64; [a, b] | — | 0.754 / 16 | 0.534 / 16 |
| `dual_sinh` | sinh value and forward derivative | f32, f64; [a, b] | — | 0.659 / 16 | 0.368 / 16 |
| `dual_sqrt` | sqrt value and forward derivative | f32, f64; [a, b]; a > 0 | — | 0.569 / 16 | 0.251 / 16 |
| `dual_tan` | tan value and forward derivative | f32, f64; [a, b] | — | 0.710 / 16 | 0.507 / 16 |
| `dual_tanh` | tanh value and forward derivative | f32, f64; [a, b] | — | 1.898 / 16 | 0.868 / 16 |
| `exp` | Exponential | f32, f64; any signature | — | 1.036 / 16 | 0.587 / 16 |
| `from_null_basis` | Split-complex reconstruction | f32, f64; 2 null coordinates | — | 0.000 / 16 | 0.273 / 16 |
| `inverse` | Scaled inverse a*/N(a) | f32, f64; N(a) nonzero | — | 0.675 / 256 | 0.617 / 256 |
| `is_alternative` | Whether the algebra is alternative | Every signature; exact basis decision | 126 | — | — |
| `is_associative` | Whether the algebra is associative | Every signature; exact basis decision | 126 | — | — |
| `is_commutative` | Whether the algebra is commutative | Every signature; exact basis decision | 126 | — | — |
| `is_composition` | Whether the algebra is composition | Every signature; exact basis decision | 126 | — | — |
| `is_flexible` | Whether the algebra is flexible | Every signature; exact basis decision | 126 | — | — |
| `left_mul_matrix` | Matrix of x -> a x | i64, f32, f64; output >= n * n | 12 | — | — |
| `ln` | Principal logarithm | f32, f64; logarithm domain below | — | 1.318 / 16 | 1.005 / 16 |
| `mul` | Product a b | i64, f32, f64; n coefficients | 52 | 1.255 / 128 | 1.175 / 128 |
| `norm` | Quadratic norm N(a) | i64, f32, f64; n coefficients | 52 | 0.972 / 128 | 1.157 / 128 |
| `powf` | Real power exp(p ln(a)) | f32, f64; finite p; logarithm domain below | — | 0.668 / 16 | 0.593 / 16 |
| `right_mul_matrix` | Matrix of x -> x a | i64, f32, f64; output >= n * n | 12 | — | — |
| `split_from_polar` | Split-complex polar reconstruction | f32, f64; rho >= 0; finite phi | — | 0.977 / 16 | 0.859 / 16 |
| `split_polar` | Hyperbolic radius and angle | f32, f64; z0 > abs(z1) | — | 0.950 / 16 | 0.763 / 16 |
| `split_quaternion_from_matrix` | Split-quaternion reconstruction | f32, f64; 4 row-major entries | — | 0.000 / 16 | 0.268 / 16 |
| `split_quaternion_kind` | Elliptic, parabolic or hyperbolic kind | i64, f32, f64; 4 coefficients | 15 | 0.000 / 16 | 0.000 / 16 |
| `split_quaternion_to_matrix` | Real 2 x 2 matrix | i64, f32, f64; 4 coefficients | 15 | 0.000 / 16 | 0.911 / 16 |
| `to_null_basis` | Null coordinates (z0 + z1, z0 - z1) | i64, f32, f64; 2 coefficients | 8 | 0.000 / 16 | 0.000 / 16 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.

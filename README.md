# ricemath-algebras

Compute quaternion, octonion, sedenion, split-number and dual-number algebra in Rust with the Cayley-Dickson construction, for engineers and scientists working with dimensionless coefficients.

## What you can compute

These guide paths are reserved for companion documentation; the pages are not present yet.

- [Multiply Cayley-Dickson elements and compute norms](docs/guide/cayley-dickson-products-and-norms.md).
- [Check commutativity, associativity and other algebra properties](docs/guide/check-algebra-properties.md).
- [Compute inverses, quotients, commutators and associators](docs/guide/algebra-inverses-and-quotients.md).
- [Compute exponentials, principal logarithms and real powers](docs/guide/algebra-exponentials-logarithms-and-powers.md).
- [Convert split-complex numbers to polar and null coordinates](docs/guide/split-complex-polar-and-null-coordinates.md).
- [Convert split-quaternions (coquaternions) to real matrices](docs/guide/split-quaternion-matrix-form.md).
- [Compute forward-mode derivatives with dual numbers](docs/guide/dual-number-derivatives.md).
- [Build multiplication matrices and a seven-dimensional cross product](docs/guide/multiplication-matrices-and-seven-dimensional-cross-product.md).

## Install and multiply quaternions

Nothing is published yet (`publish = false`). In your Cargo manifest, use a local checkout:

```toml
[dependencies]
ricemath-algebras = { path = "path/to/ricemath-algebras" }
```

Replace the path with your checkout. This quick start multiplies quaternion units and checks a split-complex null element:

```rust
use ricemath_algebras::{Signature, mul, norm};
let sig = Signature::QUATERNION;
let i = [0_i64, 1, 0, 0];
let j = [0_i64, 0, 1, 0];
let mut product = [0_i64; 4];
mul(&sig, &i, &j, &mut product)?;
assert_eq!(product, [0, 0, 0, 1]); // i j = k
assert_eq!(norm(&sig, &product)?, 1);
assert_eq!(norm(&Signature::SPLIT_COMPLEX, &[1_i64, 1])?, 0);
Ok(())
```

The block is a function body returning `Result<(), ricemath_algebras::Error>`.
Its runnable copy is `readme_block_1` in [tests/doc_examples.rs](tests/doc_examples.rs).

## Find a function

Every free function re-exported by [src/lib.rs](src/lib.rs) appears below.
All coefficients and algebraic results are dimensionless (unit `1`); angles use radians (`rad`).
`sig` selects the algebra. An element has `n = sig.dim()` coefficients in basis order, starting with its real coefficient.
Functions that take `out` write there and return `Result<(), Error>`; other numeric functions return `Result<value, Error>`.
The five property predicates return `bool` directly.

| Function | Returns or writes (units) | Main inputs (units) | Note |
|---|---|---|---|
| `basis_product` | Sign and basis index (1) | `sig`, indices `i`, `j` (1) | `e_i e_j = sign e_(i xor j)`; sign may be zero. |
| `mul` | Product `a b` in `out` (1) | `sig`, elements `a`, `b` (1) | Checked Cayley-Dickson doubling rule. |
| `conj` | Conjugate `a*` in `out` (1) | `sig`, element `a` (1) | Negates every non-real coefficient. |
| `norm` | Quadratic norm `N(a) = a a*` (1) | `sig`, element `a` (1) | May be zero or negative; not a Euclidean length. |
| `is_commutative` | Whether `a b = b a` (1) | `sig` (1) | Exact basis test for all elements. |
| `is_associative` | Whether `(a b) c = a (b c)` (1) | `sig` (1) | Exact basis test for all elements. |
| `is_alternative` | Whether both alternative laws hold (1) | `sig` (1) | Exact linearized associator test. |
| `is_flexible` | Whether `(a b) a = a (b a)` (1) | `sig` (1) | Exact linearized associator test. |
| `is_composition` | Whether `N(a b) = N(a) N(b)` (1) | `sig` (1) | Exact coefficient test of the norm identity. |
| `inverse` | `a* / N(a)` in `out` (1) | `sig`, element `a` (1) | Power-of-two scaling; requires nonzero norm. |
| `div_right` | `a inverse(b)` in `out` (1) | `sig`, elements `a`, `b` (1) | Multiplication order matters. |
| `div_left` | `inverse(b) a` in `out` (1) | `sig`, elements `a`, `b` (1) | Uses the inverse on the left. |
| `commutator` | `a b - b a` in `out` (1) | `sig`, elements `a`, `b` (1) | Measures failure to commute. |
| `associator` | `(a b) c - a (b c)` in `out` (1) | `sig`, elements `a`, `b`, `c` (1) | Parentheses define the operation. |
| `exp` | Exponential in `out` (1) | `sig`, element `a` (1) | Elliptic, hyperbolic and null vector branches. |
| `ln` | Principal logarithm in `out` (1) | `sig`, element `a` (1) | Domain depends on the vector norm. |
| `powf` | `exp(p ln(a))` in `out` (1) | `sig`, element `a`, exponent `p` (1) | Uses the logarithm domain even for integer `p`. |
| `split_polar` | `[rho, phi]` (1, rad) | Split-complex `z` (1) | Requires the right sector `z_0 > abs(z_1)`. |
| `split_from_polar` | Split-complex `[z_0, z_1]` (1) | Radius `rho` (1), hyperbolic angle `phi` (rad) | `rho >= 0`; uses cosh and sinh. |
| `to_null_basis` | Idempotent coordinates `[z_0+z_1, z_0-z_1]` (1) | Split-complex `z` (1) | Products are component-wise in this basis. |
| `from_null_basis` | Split-complex coefficients (1) | Idempotent coordinates `p` (1) | Half-sum and half-difference. |
| `split_quaternion_to_matrix` | Real matrix entries (1) | Split-quaternion `q` (1) | Row-major; preserves products and maps norm to determinant. |
| `split_quaternion_from_matrix` | Split-quaternion coefficients (1) | Real matrix entries `m` (1) | Inverts the matrix representation. |
| `split_quaternion_kind` | Kind code (1) | Split-quaternion `q` (1) | `1` elliptic, `0` parabolic, `-1` hyperbolic, from the vector norm. |
| `dual_sin` | `[sin(a), b cos(a)]` (1) | Dual `[a, b]` (1; angle `a` in rad) | Forward-mode sine. |
| `dual_cos` | `[cos(a), -b sin(a)]` (1) | Dual `[a, b]` (1; angle `a` in rad) | Forward-mode cosine. |
| `dual_tan` | `[tan(a), b (1+tan(a)^2)]` (1) | Dual `[a, b]` (1; angle `a` in rad) | Forward-mode tangent. |
| `dual_sinh` | `[sinh(a), b cosh(a)]` (1) | Dual `[a, b]` (1) | Forward-mode hyperbolic sine. |
| `dual_cosh` | `[cosh(a), b sinh(a)]` (1) | Dual `[a, b]` (1) | Forward-mode hyperbolic cosine. |
| `dual_tanh` | `[tanh(a), b sech(a)^2]` (1) | Dual `[a, b]` (1) | Uses a stable derivative form. |
| `dual_atan` | `[atan(a), b/(1+a^2)]` (rad, 1) | Dual `[a, b]` (1) | Scales the derivative for large `a`. |
| `dual_sqrt` | `[sqrt(a), b/(2 sqrt(a))]` (1) | Dual `[a, b]` (1) | Requires `a > 0`, including when `b = 0`. |
| `dual_powf` | `[a^p, b p a^(p-1)]` (1) | Dual `[a, b]`, exponent `p` (1) | Requires `a > 0`. |
| `left_mul_matrix` | Matrix of `x -> a x` in `out` (1) | `sig`, element `a` (1) | Row-major; needs `n*n` output entries. |
| `right_mul_matrix` | Matrix of `x -> x a` in `out` (1) | `sig`, element `a` (1) | Row-major; needs `n*n` output entries. |
| `cross7` | Seven-dimensional cross product (1) | Seven-component vectors `u`, `v` (1) | Imaginary part of their pure-octonion product. |

## Handle errors and choose coefficient types

`Signature` supports up to `MAX_LEVELS = 6` doublings (`MAX_DIM = 64`), with each gamma in `{-1, 0, 1}`.
Use named signatures such as `QUATERNION`, `OCTONION`, `SPLIT_COMPLEX` or `DUAL`, or construct one with `Signature::new`.

`Error` is a non-exhaustive enum with two variants:

- `InvalidInput { name, reason }`: an invalid signature, basis index, element length, output capacity, or nonfinite float input. A negative `rho` in `split_from_polar` also returns this variant. Inputs are checked in argument order.
- `NoValue { reason }`: an integer overflow, a nonfinite arithmetic result, or an operation outside its mathematical domain. Examples include a zero-norm inverse, a split polar form outside the right sector, and `dual_sqrt` or `dual_powf` with a nonpositive real part.

For `ln`, zero and negative real elements have no value. With negative vector norm, the real part must exceed the vector magnitude; with zero vector norm, it must be positive. `powf` inherits these restrictions.
Checked arithmetic can reject an overflowing intermediate even if a rearranged expression would fit.
Do not rely on output contents after an error.

`Scalar` supports checked `i64`, `f32` and `f64`. `Float` supports `f32` and `f64` for division, elementary functions and conversions that require halves.
Choose float precision with typed inputs such as `[0.0_f32; 2]` or `[0.0_f64; 2]`.
Dual arrays store `[a, b]`: the result is `[f(a), b f'(a)]`; use `b = 1` for the derivative itself.
Element slices must contain exactly `sig.dim()` coefficients. Output slices must hold at least that many values, or `n*n` for multiplication matrices.
Fixed-array functions use the lengths shown in their signatures in [spec/](spec/).

For `no_std`, add `default-features = false` to the Cargo dependency above.
The crate allocates nothing, forbids unsafe code, and uses `libm` through `Float` for elementary functions.

## Check accuracy and validation

[The validation report](docs/validation-report.json) covers all 36 functions: 1,387 exact rows (1,195 equal O values, 192 expected errors), 971 f32 rows and 982 f64 rows (242 expected errors each).
Route O uses exact rational doubling and mpmath closed forms at 60 digits; 70 exact rows also carry route X values from sympy or Python complex/cmath where supported.
Route S uses independent basis rules, identities and 90-digit methods; route P tests algebraic identities in Rust. The report does not count S or P checks, and its float X row counts are zero.
Float components must satisfy `abs(result - O) <= k * epsilon * scale`; per-row scales and factors come from the fixtures and [PLAN.md](PLAN.md). Reported worst errors are 1.279 (f32) and 1.898 (f64) in units of `epsilon * scale`, not fractions of the allowed bound or universal relative-error guarantees.
These are fixture measurements. See [examples/validation_report.rs](examples/validation_report.rs) for replay details, including the documented minimum-integer matrix fixture exception. [tools/gate.sh](tools/gate.sh) checks the report, tests both feature modes, and builds rustdoc.

## Citations and licence

The records in [spec/](spec/) cite R. D. Schafer, *An Introduction to Nonassociative Algebras*, and J. C. Baez, *The Octonions*, *Bulletin of the AMS* (2002).
Both have `read: none` and `locator: missing`: their source text was not read to write the formulas.
The specs also cite mpmath, numpy and sympy as generator value sources, with `read: none` and locator `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`.
[PROVENANCE.md](PROVENANCE.md) records permitted sources and their use; scipy supplies version metadata only.

Licence: `MIT OR Apache-2.0`, as declared in [Cargo.toml](Cargo.toml). See [NOTICE](NOTICE).

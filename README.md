# ricemath-algebras

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-09 01:23:30 UTC
Development cycle: 2
Commits ahead of main: 1
Commits to the 500 close: 499

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 116 | 0 | 0 | 0 |

Last 10 merged tasks:
- None recorded.

In work now:
- None.

Last cycle close: none recorded.
<!-- factory-progress:end -->

This crate calculates products, norms, inverses, exponentials and logarithms in hypercomplex algebras.
It supports quaternions, octonions, sedenions, split numbers and dual numbers.
It is for engineers and scientists who use these algebras in Rust.
All algebras come from the Cayley-Dickson construction, with up to six doublings.
Dual-number functions give forward-mode derivatives.

- `no_std` support: the `std` feature is on by default and is optional.
- No allocation and no unsafe code.
- Coefficient types: checked `i64`, `f32` and `f64`.
- Elementary functions use `libm`, so a function gives the same bits on every platform.
- All coefficients are dimensionless (unit `1`). Angles are in radians (`rad`).

## Install

Run this command in your project:

```sh
cargo add ricemath-algebras
```

Or add this line to the `[dependencies]` section of your Cargo.toml:

```toml
ricemath-algebras = "0.1"
```

For `no_std`, add `default-features = false` to the dependency.

## Example

This example multiplies quaternion units and checks a split-complex null element:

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

The block is a function body. It returns `Result<(), ricemath_algebras::Error>`.
Its runnable copy is `readme_block_1` in [tests/doc_examples.rs](tests/doc_examples.rs).

## What you can calculate

Start at the [guide index and “Which function do I need?” map](docs/guide/index.md).

- [Multiply Cayley-Dickson elements and compute norms](docs/guide/cayley-dickson-products-and-norms.md).
- [Check commutativity, associativity and other algebra properties](docs/guide/check-algebra-properties.md).
- [Compute inverses, quotients, commutators and associators](docs/guide/algebra-inverses-and-quotients.md).
- [Compute exponentials, principal logarithms and real powers](docs/guide/algebra-exponentials-logarithms-and-powers.md).
- [Convert split-complex numbers to polar and null coordinates](docs/guide/split-complex-polar-and-null-coordinates.md).
- [Convert split-quaternions (coquaternions) to real matrices](docs/guide/split-quaternion-matrix-form.md).
- [Compute forward-mode derivatives with dual numbers](docs/guide/dual-number-derivatives.md).
- [Build multiplication matrices and a seven-dimensional cross product](docs/guide/multiplication-matrices-and-seven-dimensional-cross-product.md).

## Functions

The two tables below show all 55 public free functions.
The first 36 functions also have crate-root re-exports.
For the 19 functions of the second table, use the module path that the table names.

- `sig` selects the algebra. An element has `n = sig.dim()` coefficients in basis order. The real coefficient is first.
- Functions with an `out` argument write the result there. They return `Result<(), Error>`.
- Other numeric functions return `Result<value, Error>`.
- The five property predicates return `bool` directly.

Ranges come from [`spec/`](spec/):

- `n = sig.dim()` is at most 64, with at most six gammas in {-1, 0, 1}.
- Element slices have n coefficients. Element outputs hold at least n values.
- Float inputs must be finite.
- Checked integer overflow and nonfinite arithmetic results give `NoValue`.
- The logarithm domain excludes zero and negative reals. Let `q = N(v)` and `t = sqrt(abs(q))`. Then `ln` requires `r > t` for q < 0 and `r > 0` for q = 0.
- Dual functions return `[f(a), b f'(a)]`. Their real domains also apply (`tan` excludes poles).

The measurements come from [`docs/validation-report.json`](docs/validation-report.json):

- Exact is the count `equal_o` of successful integer rows equal to route O. Error rows are not counted.
- A float cell shows `worst_o / max_k`. `worst_o` is the largest measured component error in units of `eps * scale_i`. `max_k` is the largest row bound factor.
- Each row is checked against its own `k`, not against the column maximum.
- These are fixture measurements. They are not a bound for all inputs.
- An em dash means that the report has no measurements for that type.

| Function | Returns or writes and note (units) | Main inputs and stated range (units) | Exact equal | f64 error / bound | f32 error / bound |
|---|---|---|---:|---:|---:|
| `associator` | `(a b) c - a (b c)` in `out` (1) Parentheses define the operation. | `sig`, elements `a`, `b`, `c` (1); i64, f32, f64; n coefficients | 26 | 0.499 / 512 | 0.560 / 512 |
| `basis_product` | Sign and basis index (1) `e_i e_j = sign e_(i xor j)`; sign may be zero. | `sig`, indices `i`, `j` (1); Basis indices < sig.dim() | 285 | — | — |
| `commutator` | `a b - b a` in `out` (1) Measures failure to commute. | `sig`, elements `a`, `b` (1); i64, f32, f64; n coefficients | 26 | 0.871 / 256 | 0.916 / 256 |
| `conj` | Conjugate `a*` in `out` (1) Negates every non-real coefficient. | `sig`, element `a` (1); i64, f32, f64; n coefficients | 52 | 0.000 / 16 | 0.000 / 16 |
| `cross7` | Seven-dimensional cross product (1) Imaginary part of their pure-octonion product. | Seven-component vectors `u`, `v` (1); i64, f32, f64; two 7-vectors | 10 | — | — |
| `div_left` | `inverse(b) a` in `out` (1) Uses the inverse on the left. | `sig`, elements `a`, `b` (1); f32, f64; N(b) nonzero | — | 0.513 / 512 | 0.377 / 512 |
| `div_right` | `a inverse(b)` in `out` (1) Multiplication order matters. | `sig`, elements `a`, `b` (1); f32, f64; N(b) nonzero | — | 0.513 / 512 | 0.383 / 512 |
| `dual_atan` | `[atan(a), b/(1+a^2)]` (rad, 1) Scales the derivative for large `a`. | Dual `[a, b]` (1); f32, f64; [a, b] | — | 0.709 / 16 | 0.741 / 16 |
| `dual_cos` | `[cos(a), -b sin(a)]` (1) Forward-mode cosine. | Dual `[a, b]` (1; angle `a` in rad); f32, f64; [a, b] | — | 0.719 / 16 | 0.529 / 16 |
| `dual_cosh` | `[cosh(a), b sinh(a)]` (1) Forward-mode hyperbolic cosine. | Dual `[a, b]` (1); f32, f64; [a, b] | — | 1.118 / 16 | 0.562 / 16 |
| `dual_powf` | `[a^p, b p a^(p-1)]` (1) Requires `a > 0`. | Dual `[a, b]`, exponent `p` (1); f32, f64; [a, b]; a > 0; finite p | — | 0.666 / 16 | 1.279 / 16 |
| `dual_sin` | `[sin(a), b cos(a)]` (1) Forward-mode sine. | Dual `[a, b]` (1; angle `a` in rad); f32, f64; [a, b] | — | 0.754 / 16 | 0.534 / 16 |
| `dual_sinh` | `[sinh(a), b cosh(a)]` (1) Forward-mode hyperbolic sine. | Dual `[a, b]` (1); f32, f64; [a, b] | — | 0.659 / 16 | 0.368 / 16 |
| `dual_sqrt` | `[sqrt(a), b/(2 sqrt(a))]` (1) Requires `a > 0`, including when `b = 0`. | Dual `[a, b]` (1); f32, f64; [a, b]; a > 0 | — | 0.569 / 16 | 0.251 / 16 |
| `dual_tan` | `[tan(a), b (1+tan(a)^2)]` (1) Forward-mode tangent. | Dual `[a, b]` (1; angle `a` in rad); f32, f64; [a, b] | — | 0.710 / 16 | 0.507 / 16 |
| `dual_tanh` | `[tanh(a), b sech(a)^2]` (1) Uses a stable derivative form. | Dual `[a, b]` (1); f32, f64; [a, b] | — | 1.898 / 16 | 0.868 / 16 |
| `exp` | Exponential in `out` (1) Elliptic, hyperbolic and null vector branches. | `sig`, element `a` (1); f32, f64; any signature | — | 1.036 / 16 | 0.587 / 16 |
| `from_null_basis` | Split-complex coefficients (1) Half-sum and half-difference. | Idempotent coordinates `p` (1); f32, f64; 2 null coordinates | — | 0.000 / 16 | 0.273 / 16 |
| `inverse` | `a* / N(a)` in `out` (1) Power-of-two scaling; requires nonzero norm. | `sig`, element `a` (1); f32, f64; N(a) nonzero | — | 0.675 / 256 | 0.617 / 256 |
| `is_alternative` | Whether both alternative laws hold (1) Exact linearized associator test. | `sig` (1); Every signature; exact basis decision | 126 | — | — |
| `is_associative` | Whether `(a b) c = a (b c)` (1) Exact basis test for all elements. | `sig` (1); Every signature; exact basis decision | 126 | — | — |
| `is_commutative` | Whether `a b = b a` (1) Exact basis test for all elements. | `sig` (1); Every signature; exact basis decision | 126 | — | — |
| `is_composition` | Whether `N(a b) = N(a) N(b)` (1) Exact coefficient test of the norm identity. | `sig` (1); Every signature; exact basis decision | 126 | — | — |
| `is_flexible` | Whether `(a b) a = a (b a)` (1) Exact linearized associator test. | `sig` (1); Every signature; exact basis decision | 126 | — | — |
| `left_mul_matrix` | Matrix of `x -> a x` in `out` (1) Row-major; needs `n*n` output entries. | `sig`, element `a` (1); i64, f32, f64; output >= n * n | 12 | — | — |
| `ln` | Principal logarithm in `out` (1) Domain depends on the vector norm. | `sig`, element `a` (1); f32, f64; logarithm domain above | — | 1.318 / 16 | 1.005 / 16 |
| `mul` | Product `a b` in `out` (1) Checked Cayley-Dickson doubling rule. | `sig`, elements `a`, `b` (1); i64, f32, f64; n coefficients | 52 | 1.255 / 128 | 1.175 / 128 |
| `norm` | Quadratic norm `N(a) = a a*` (1) May be zero or negative; not a Euclidean length. | `sig`, element `a` (1); i64, f32, f64; n coefficients | 52 | 0.972 / 128 | 1.157 / 128 |
| `powf` | `exp(p ln(a))` in `out` (1) Uses the logarithm domain even for integer `p`. | `sig`, element `a`, exponent `p` (1); f32, f64; finite p; logarithm domain above | — | 0.668 / 16 | 0.593 / 16 |
| `right_mul_matrix` | Matrix of `x -> x a` in `out` (1) Row-major; needs `n*n` output entries. | `sig`, element `a` (1); i64, f32, f64; output >= n * n | 12 | — | — |
| `split_from_polar` | Split-complex `[z_0, z_1]` (1) `rho >= 0`; uses cosh and sinh. | Radius `rho` (1), hyperbolic angle `phi` (rad); f32, f64; rho >= 0; finite phi | — | 0.977 / 16 | 0.859 / 16 |
| `split_polar` | `[rho, phi]` (1, rad) Requires the right sector `z_0 > abs(z_1)`. | Split-complex `z` (1); f32, f64; z0 > abs(z1) | — | 0.950 / 16 | 0.763 / 16 |
| `split_quaternion_from_matrix` | Split-quaternion coefficients (1) Inverts the matrix representation. | Real matrix entries `m` (1); f32, f64; 4 row-major entries | — | 0.000 / 16 | 0.268 / 16 |
| `split_quaternion_kind` | Kind code (1) `1` elliptic, `0` parabolic, `-1` hyperbolic, from the vector norm. | Split-quaternion `q` (1); i64, f32, f64; 4 coefficients | 15 | 0.000 / 16 | 0.000 / 16 |
| `split_quaternion_to_matrix` | Real matrix entries (1) Row-major; preserves products and maps norm to determinant. | Split-quaternion `q` (1); i64, f32, f64; 4 coefficients | 15 | 0.000 / 16 | 0.911 / 16 |
| `to_null_basis` | Idempotent coordinates `[z_0+z_1, z_0-z_1]` (1) Products are component-wise in this basis. | Split-complex `z` (1); i64, f32, f64; 2 coefficients | 8 | 0.000 / 16 | 0.000 / 16 |

The second table shows the 19 module functions that were added after the first table.

| Function | Result and method | Inputs and range | Exact | f64 | f32 |
|---|---|---|---:|---:|---:|
| `moufang_left` | Left Moufang identity defect (1); `division` module | finite n-component Scalar slices | 10 | — | — |
| `moufang_right` | Right Moufang identity defect (1); `division` module | finite n-component Scalar slices | 10 | — | — |
| `moufang_middle` | Middle Moufang identity defect (1); `division` module | finite n-component Scalar slices | 10 | — | — |
| `dual_asin` | Inverse sine and forward derivative; abs(a) < 1 (1); `dual` module | finite [a,b], Float; domain at left | — | 1.000 / 16 | 0.261 / 16 |
| `dual_acos` | Inverse cosine and forward derivative; abs(a) < 1 (1); `dual` module | finite [a,b], Float; domain at left | — | 1.000 / 16 | 0.810 / 16 |
| `dual_asinh` | Inverse hyperbolic sine and derivative; finite a (1); `dual` module | finite [a,b], Float; domain at left | — | 0.745 / 16 | 0.280 / 16 |
| `dual_acosh` | Inverse hyperbolic cosine and derivative; a > 1 (1); `dual` module | finite [a,b], Float; domain at left | — | 0.866 / 16 | 0.342 / 16 |
| `dual_atanh` | Inverse hyperbolic tangent and derivative; abs(a) < 1 (1); `dual` module | finite [a,b], Float; domain at left | — | 1.000 / 16 | 0.250 / 16 |
| `dual_exp_m1` | Exponential minus one and derivative; finite a (1); `dual` module | finite [a,b], Float; domain at left | — | 0.970 / 16 | 0.640 / 16 |
| `dual_ln_1p` | Logarithm of one plus input and derivative; a > -1 (1); `dual` module | finite [a,b], Float; domain at left | — | 0.800 / 16 | 0.250 / 16 |
| `sin` | Element sine, scaled quadratic relation (1); `exp_log` module | finite n-component Float slices; output >= n | — | 0.250 / 16 | 0.223 / 16 |
| `cos` | Element cosine, scaled quadratic relation (1); `exp_log` module | finite n-component Float slices; output >= n | — | 0.916 / 16 | 0.534 / 16 |
| `sinh` | Element hyperbolic sine, scaled quadratic relation (1); `exp_log` module | finite n-component Float slices; output >= n | — | 0.250 / 16 | 0.109 / 16 |
| `cosh` | Element hyperbolic cosine, scaled quadratic relation (1); `exp_log` module | finite n-component Float slices; output >= n | — | 1.000 / 16 | 0.295 / 16 |
| `split_sqrt` | Principal split square root; z0 >= abs(z1) (1); `split_complex` module | finite two-component Float array | — | 0.943 / 16 | 0.564 / 16 |
| `split_sin` | Split sine via circular addition formula (1); `split_complex` module | finite two-component Float array | — | 0.763 / 16 | 0.675 / 16 |
| `split_cos` | Split cosine via circular addition formula (1); `split_complex` module | finite two-component Float array | — | 0.909 / 16 | 0.993 / 16 |
| `two_term_zero_divisors` | Total ordered two-term basis pairs; writes available slots (1); `matrix` module | valid signature; finite n-component Scalar operands (predicate) or caller pair capacity (search) | 18 | — | — |
| `is_zero_divisor_pair` | Whether nonzero operands have ordered product zero (1); `matrix` module | valid signature; finite n-component Scalar operands (predicate) or caller pair capacity (search) | 6 | — | — |

## Errors and number types

`Signature` supports up to `MAX_LEVELS = 6` doublings (`MAX_DIM = 64`). Each gamma is in `{-1, 0, 1}`.
Use a named signature such as `QUATERNION`, `OCTONION`, `SPLIT_COMPLEX` or `DUAL`, or make one with `Signature::new`.

`Error` is a non-exhaustive enum with two variants:

- `InvalidInput { name, reason }`: an invalid signature, basis index, element length, output capacity, or nonfinite float input. A negative `rho` in `split_from_polar` also gives this variant. The functions check inputs in argument order.
- `NoValue { reason }`: an integer overflow, a nonfinite arithmetic result, or an operation outside its mathematical domain. Examples are a zero-norm inverse, a split polar form outside the right sector, and `dual_sqrt` or `dual_powf` with a nonpositive real part.

For `ln`, zero and negative real elements have no value. With a negative vector norm, the real part must be larger than the vector magnitude. With a zero vector norm, the real part must be positive. `powf` has the same limits.
Checked arithmetic can reject an intermediate value that overflows, even if a different order of operations would fit.
After an error, do not use the contents of the output.

`Scalar` supports checked `i64`, `f32` and `f64`. `Float` supports `f32` and `f64`. Division, elementary functions and conversions that need halves use `Float`.
Calculations use the caller type, including the `libm` f32 entry points.
`ln` converts `core::f64::consts::LN_2` to the caller type before it multiplies. `powf` has the same step.
No current formula uses published f64 approximation coefficients that need promoted evaluation.
Promotion is necessary only for a formula that identifies such coefficients, not for every elementary function.
See the Precision, Range and Citation sections of each item.

Select the float precision with typed inputs such as `[0.0_f32; 2]` or `[0.0_f64; 2]`.
Dual arrays store `[a, b]`. The result is `[f(a), b f'(a)]`. Use `b = 1` to get the derivative itself.
Element slices must have exactly `sig.dim()` coefficients. Output slices must hold at least that many values, or `n*n` values for multiplication matrices.
Fixed-array functions use the lengths in their signatures in [spec/](spec/).

The crate allocates nothing and forbids unsafe code. It uses `libm` through `Float` for elementary functions.

## Accuracy and validation

[The validation report](docs/validation-report.json) covers all 55 functions.

- It replays 1,453 exact rows (1,249 equal O, 204 expected errors), 1,244 f32 rows and 1,255 f64 rows (313 expected errors each).
- The original 36 functions have 1,387 exact rows (1,195 equal O values, 192 expected errors), 971 f32 rows and 982 f64 rows (242 expected errors each).
- Route O uses exact rational doubling and mpmath closed forms at 60 digits. 70 exact rows also have route X values from sympy or Python complex/cmath where possible.
- Route S uses independent basis rules, identities and 90-digit methods. Route P tests algebraic identities in Rust. The report does not count S or P checks. The original float X row counts are zero.
- Supplemental tables in `tests/data/` give more exact and float rows for the 19 added functions. The report replays these rows too.

Float components must satisfy `abs(result - O) <= k * epsilon * scale`.
The per-row scales and factors come from the fixtures and [PLAN.md](PLAN.md).
The worst reported errors are 1.279 (f32) and 1.898 (f64) in units of `epsilon * scale`.
These numbers are not fractions of the allowed bound and not universal relative-error guarantees. They are fixture measurements.
[examples/validation_report.rs](examples/validation_report.rs) shows the replay details, including the documented minimum-integer matrix fixture exception.
[tools/gate.sh](tools/gate.sh) checks the report, tests both feature modes, and builds rustdoc.

## Other languages

### Python

The `python/pyrmathalgebras` package uses standard-library `ctypes` to call the C library. Its PyPI package name is `pyrmathalgebras` (platform wheels with the C library inside; not published yet). See [docs/python.md](docs/python.md) for setup, the API, threads and a checked example.

The repository of this crate also contains a binding over the C library for Python (package `pyrmathalgebras`). Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over the Rust core for C (a C99 header with 55 numeric and property functions and three utilities). Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module with a JavaScript wrapper. Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `algebras`, standard library only). Status: complete, not yet published. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a complete port for Perl (`Math::RiceMath::Algebras`, pure Perl). Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office.js add-in for Excel over the WebAssembly module. Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for 64-bit Excel for Windows. Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (functions `ricemath.algebras.*` through one MEX gateway). Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The records in [spec/](spec/) cite R. D. Schafer, *An Introduction to Nonassociative Algebras*, and J. C. Baez, *The Octonions*, *Bulletin of the AMS* (2002).
Both have `read: none` and `locator: missing`: their source text was not read to write the formulas.
The specs also cite mpmath, numpy and sympy as generator value sources, with `read: none` and locator `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`.
[PROVENANCE.md](PROVENANCE.md) records the permitted sources and their use. scipy supplies only version metadata.

Licence: `MIT OR Apache-2.0`, as declared in [Cargo.toml](Cargo.toml). See [NOTICE](NOTICE).

[PLAN.md](PLAN.md) records the design, the historical seed limitations, the 55-function inventory and the bindings.
[The verification report](docs/sverif/report.md) records the remaining limitations of the audit coverage.

Development cycle 2 (dev-002) starts from the dev-001 close-out (3433c3f67606).

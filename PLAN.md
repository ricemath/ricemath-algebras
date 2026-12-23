# PLAN: ricemath-algebras

Status 2026-12-06: All 58 functions are implemented and available through their modules;
36 also have crate-root re-exports. The validation report covers all 58 functions; `tests/exact.rs` additionally covers
the exact coefficient types and quadratic-field division.
Release verification limitations are recorded in docs/sverif/report.md. Nothing is published.
Plan source: the owner's `ricemathplan` directory (domains/disc-discrete-esoteric.md row DISC-8;
08-owner-decisions.md; 14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Why this crate is still worth it (the overlap notes of DISC-8)

1. Quaternions exist in Rust (`nalgebra`, `quaternion`, `glam`), always as a rotation type; this crate now also provides active quaternion rotations with small-angle covariance (owner extension 2026-12-22).
2. Octonions, sedenions, split-complex, split-quaternion, split-octonion and general Cayley-Dickson algebras have no maintained no_std Rust crate with tests against an oracle; dual numbers exist as autodiff crates (`num-dual`) without the algebra frame.
3. One rule (a signature of gammas in {-1, 0, 1}) gives all of them, with exact `i64`, `Ratio` and `Surd<D>` arithmetic (checked) and `f32`/`f64`; the algebra properties are decided exactly.
4. Every value is checked against exact rationals (the doubling rule on whole vectors) and a second method (the basis sign table, power series, random identities), with sympy where it has the function.
5. Education and esoteric reach (the plan row): small, exact, documented; Clifford algebras exist (`clifford` crate) and are left out (verify only).

## Scope of release 0.1

Cayley-Dickson algebras of at most `MAX_LEVELS = 6` doublings (dimension at most 64):

- Seed (complete): the basis product, the product, the conjugate and the norm, for `i64`, `f32`
  and `f64` (module `cd`).
- The five algebra properties: commutative, associative, alternative, flexible, composition
  (exact, on the basis).
- The inverse with exponent scaling, the right and left quotients, the commutator and the
  associator.
- The exponential, the principal logarithm and the real power of any signature (elliptic,
  hyperbolic and parabolic vector parts).
- Split-complex numbers: the hyperbolic polar form and the null (idempotent) basis.
- Split-quaternions: the isomorphism onto the real 2 x 2 matrices and the kind of an element.
- Dual numbers: nine elementary functions with their forward-mode derivatives.
- The matrices of left and right multiplication, and the cross product of seven dimensions.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; the elementary functions
through `libm`; `no_std` with the default feature `std`; no allocation; no unsafe code;
`publish = false` until the owner publishes; dependency `libm` only, no dev-dependency, no
dependency on another ricemath crate; lint standard v1 from the first commit.

Adjustments to the plan row DISC-8 (2026-12-01):

1. "Quaternions done right (exists)": the quaternions are the signature `(-1, -1)` of the general
   rule. Owner extension 2026-12-22 adds quaternion rotation, slerp, twelve Euler orders and small-angle covariance.
2. "General Cayley-Dickson": one signature type with a gamma in {-1, 0, 1} per level covers the
   standard, split and degenerate (dual) algebras. Other real gammas (for example 2) are later:
   they change no method, but they make the norm weights non-integer.
3. "Clifford algebras exist (`clifford`), so verify only": no Clifford algebra in 0.1. The crate
   `clifford` was not read or run (not on the machine); a check against it is an owner step.
4. Exact arithmetic: checked `i64`, reduced `Ratio` fractions of two `i128`, and
   `Surd<D>` quadratic numbers with rational components. Overflow is `Error::NoValue`.
   Big-integer coefficients remain outside this crate. Exact element division uses
   `inverse_exact`, `div_right_exact` and `div_left_exact` (see `spec/exact.yaml`).
5. Elements are slices (`&[S]`, length `sig.dim()`) and results go into a caller slice, so one
   function serves every dimension without allocation. No element type with operators in 0.1.

Current bindings: C, WebAssembly, Go, Perl, Python ctypes, MATLAB/Octave, Excel Office.js
and Excel XLL are present; their guides are linked from README.md. The implemented
module additions include Moufang identity residuals, two-term zero-divisor searches,
element trigonometric functions, seven further dual functions and split-complex functions.

Later, not in 0.1: Clifford algebras and a check against `clifford`; real gammas other than -1, 0
and 1; element types with operator overloads; big-integer coefficients; Moufang loops beyond the implemented identity residuals; general zero-divisor
searches beyond the implemented two-term enumeration; calculator pages and the remaining
platform matrix of the owner decision of 2026-11-28.

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Scalar` (`i64`, `Ratio`, `Surd<D>`, `f32`, `f64`): `ZERO`, `ONE`, `checked_add`, `checked_sub`, `checked_mul`, `checked_neg` (`None` on an `i64` overflow or a float result that is not finite), `is_valid` (finite for floats), `from_sign`. |
| C2 | A sealed trait `Float: Scalar` (`f32`, `f64`) with the constants `HALF`, `TWO`, `EPSILON`, `MANTISSA_DIGITS`, `MAX`, `MIN_POSITIVE`, `PI` and the functions `from_f64`, `to_f64`, `abs`, `is_finite`, `sqrt`, `hypot`, `exp`, `exp_m1`, `ln`, `ln_1p`, `powf`, `sin`, `cos`, `tan`, `sinh`, `cosh`, `tanh`, `atan`, `atan2`, `atanh`, `scale2` (scalbn), `exponent` (ilogb), all through `libm`. |
| C3 | `Signature`: the gammas `g_1..g_m` (m <= 6), each -1, 0 or 1; `new`, `standard`, `gammas`, `levels`, `dim`; the named constants `REAL`, `COMPLEX`, `QUATERNION`, `OCTONION`, `SEDENION`, `SPLIT_COMPLEX`, `DUAL`, `SPLIT_QUATERNION`, `SPLIT_OCTONION`. The doubling rule `(a, b)(c, d) = (a c + g d* b, d a + b c*)`, `(a, b)* = (a*, -b)`. Crate-internal: `gamma(k)`, `weight(i)` (the norm weight, the product of `-g_k` over the set bits of `i`). |
| C4 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`. Inputs are checked first, in the order of the arguments (`check_element`, `check_out`). |
| C5 | The product: `e_i e_j = s(i, j) e_(i xor j)` with the sign `s` found from the top level down (the rule in the doc of `basis_product`); the product is the double sum, `i` outer and `j` inner, every step checked. The norm is `sum w_i a_i^2`. |
| C6 | One public module per row (`properties`, `division`, `exp_log`, `split_complex`, `split_quaternion`, `dual`, `matrix`), declared in the seed. A stub holds only its doc (row, signatures, input rules, method). Only the seed functions are re-exported at the crate root now; the report row adds the others, so no function row edits `src/lib.rs`. |
| C7 | A float input that is NaN or infinite is `InvalidInput`; a result that is not finite is `NoValue` (also when an intermediate value overflows and the result would fit: the stated methods scale by powers of two where this matters). |

## Fixture format: exact and float in one scheme

Three files, all written by `tools/oracle/gen_fixtures.py` with the same header style and the MANIFEST:

- `tests/fixtures/exact.tsv` (1387 rows; 17 functions; `i64` inputs): columns `function case sig
  args error o x`. `sig` is `m:g1,...,gm` (`0:` the reals, `-` no signature), `args` the
  arguments (`|` between arguments, `;` between coefficients), `o` the exact integers (an element
  as its coefficients, a matrix row-major, `basis_product` as `s;k`, a property as 1 or 0, a kind
  as -1, 0 or 1), `x` the route X integers or `-`. The check is equality with `o` and with `x`.
- `tests/fixtures/values.tsv` (973 rows) and `values_f32.tsv` (962 rows; 27 functions): columns
  `function case sig args error o scale k x`. The inputs are values of the type; `o` is the exact
  or 60-digit value as the nearest binary64; `scale` has one value per component; the check is
  `|y_i - o_i| <= k * eps * scale_i`.
- Error rows (`NoValue`, `InvalidInput:<name>`) have `-` in the value fields in every file.

`tests/common/mod.rs` has one replay helper per kind (`replay_exact`, `replay_float`).

## Tolerances

`scale_i` is at least the smallest positive normal value of the type. `k` is a power of two, at least 16.

| Function | scale_i | k |
|---|---|---|
| mul, commutator, associator | the sum of the absolute values of the terms of output `i` (for the associator: of both products) | the power of two >= 2n, 4n, 8n |
| conj | `|a_i|` | 16 |
| norm | `sum |w_i| a_i^2` | the power of two >= 2n |
| inverse | `|o_i| (kappa + 1)`, `kappa = sum |w_i| a_i^2 / |N(a)|` (rows with kappa > 64 are left out) | the power of two >= 4n |
| div_right, div_left | the sum of `|a_i| |inv(b)_j|` of output `i`, times `kappa(b) + 2` | the power of two >= 8n |
| to_null_basis, from_null_basis, split_quaternion_to_matrix, from_matrix | the sum of the absolute values of the two terms | 16 |
| split_quaternion_kind | 1 (equality) | 16 |
| exp | `max(|o_0|, E H (2 + t))`, `max(|o_i|, 2 E H |v_i|)`; `E = e^r`, `t = sqrt|q|`, `H = cosh t` when `q < 0`, else 1 | from the mirror |
| ln | `max(|o_0|, 1)`, `|o_i|` | from the mirror |
| powf | `max(|o_i|, max|o| (1 + |p| (1 + max|ln a|)))` | from the mirror |
| split_polar, split_from_polar, dual functions | `|o_i|` (relative) | from the mirror |

"From the mirror": the smallest power of two at least 8 times the largest error of the float
mirror `tools/oracle/mirror.py` (the stated method in numpy float64 or float32), at least 16. The
largest mirror error is 1.14 units, so every such k is 16 today. The seed tests met every bound of
`mul`, `conj` and `norm` with the stated method.

The stable forms are needed: the naive inverse overflows or underflows in the rows `*_big` and
`*_small`; `sin t / t` without the branch `q = 0` gives NaN for the dual and null rows; `q` without
scaling overflows in `exp *_huge_v` and `ln *_big`; `0.5 ln(r^2 - t^2)` and `sqrt(z_0^2 - z_1^2)`
lose the digits of the near-null rows (`1 - t^2` needs more bits than the type has); `1 - tanh^2`
and `1 / (1 + a^2)` fail the dual rows `large_a`.

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are written from
the definitions (`PROVENANCE.md`). Each spec cites its books and papers with `read: none` and the
locator `missing`.

| Route | What | Where |
|---|---|---|
| O | The doubling rule on whole vectors in exact rationals (`fractions.Fraction`); the closed forms of exp, ln, atanh, the dual derivatives in mpmath at 60 digits | `tools/oracle/formulas.py`, the `o` column |
| S | A second method sharing no code with O: the basis sign table from the top level down, the norm weights, the five identities on random integer elements, the power series of exp with squaring at 90 digits, exp(ln a) = a, integer powers by repeated products, mpmath.diff for the dual numbers, M(q) M(r) = M(q r) and det M = N for the split-quaternions, the Lagrange identity for cross7. 1125 exact checks; the generator stops on any difference | the generator only |
| X | sympy 1.14.0 `algebras.Quaternion` (quaternion products, the left matrix), sympy symbolic expansion of the identities (named signatures of at most 3 levels), Python complex and cmath in double (complex rows of mul, inverse, exp, ln). None for the split, dual and higher algebras (no library on the machine has them): route S and P take its place | the `x` column |
| P | Properties in the test files: `a a* = N(a)`, `N(a b) = N(a) N(b)` up to the octonions, zero divisors of the sedenions, inverse and quotient identities, `exp(ln a) = a`, the matrix and null-basis isomorphisms | the test files |

The oracle environment `ricemath-oracles` (fluids, ht, gsw, acoustics, miepython, scipy, mpmath,
numpy) has no package for these algebras; it was not used. The system Python (3.14.4, mpmath 1.3.0,
numpy 2.3.5, scipy 1.16.3, sympy 1.14.0) ran the generator.

Hard cases in the fixtures: every signature of at most 4 levels for the properties; dimension 64
(`std5`, `mixed6` at 32 and 64); `i64` rows at the overflow limit and beyond (`*_big`,
`*_overflow`, `*_min`); float inputs near `1e150` and `1e-150` (`f32`: `1e18`, `1e-18`); zero
divisors and null elements (norm 0); the inverse of `1e200` and `1e-200` (`f32`: `1e20`, `1e-20`)
and of a subnormal value; the dual and null vector parts of exp; the near-null rows; ln outside its
domain; tan near its pole; overflow of exp, sinh and the polar form.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. If a row cannot meet a
fixture row with a correct method, the author does not change the fixture and writes in the commit
message: the function, the fixture rows (case, sig, args), the value found, the bound and the method
used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on | Status |
|---|---|---|---|
| seed | Shared API, `cd` (4 functions), oracle, fixtures, stubs, specs, lint standard v1, gate | - | done |
| ALGEBRA-PROPERTIES | `properties`: 5 functions | - | done |
| INVERSE-DIVISION-COMMUTATOR-ASSOCIATOR | `division`: 5 functions | - | done |
| EXPONENTIAL-LOGARITHM-POWER | `exp_log`: 3 functions | - | done |
| SPLIT-COMPLEX-POLAR-AND-NULL-BASIS | `split_complex`: 4 functions | - | done |
| SPLIT-QUATERNION-MATRIX-FORM | `split_quaternion`: 3 functions | - | done |
| DUAL-NUMBER-FUNCTIONS | `dual`: 9 functions | - | done |
| MULTIPLICATION-MATRICES-AND-CROSS-PRODUCT | `matrix`: 3 functions | - | done |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above | done |
| C-LIBRARY-1 to -9 | C library: 55 numeric and property functions, three utilities, C ABI tests and `docs/c-api.md` with a checked example | Rust function rows | done |
| ALGEBRAS-PYTHON-1 to -4 | Python ctypes package: 55 functions, fixture bit replay, threads and `docs/python.md` with a checked example | C library rows | done |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row | done |

Each function row edits only its own module file and spec file and creates its own test file, so the
seven rows run in parallel with disjoint file sets. They call only the public API, the seed functions
and the crate-internal helpers of the seed.

## Historical seed limitations (not current completeness claims)

- At the seed stage the function rows had no code; the seed tests proved fixture consistency
  and that the helpers reject wrong results (`tests/replay_guard.rs`).
- No comparison with `clifford`, `nalgebra`, `num-dual` or another crate (not on the machine).
- The float mirror uses numpy scalars; its transcendental functions are not `libm`, and the factor 8
  in `k` covers the difference.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- At the seed stage there was no CI workflow; current workflows are in `.github/workflows/`.
- Speed is not measured. A product costs `n^2` sign evaluations of `log2 n` steps each.

## Exact coefficient extension

`exact` defines `Ratio`, `Surd<const D: i32>` and the sealed `Exact: Scalar` trait.
All existing generic Scalar operations accept these types. `division` adds the
three exact division functions. `Surd` requires square-free D other than 0 and 1;
negative D is allowed, and positive D supports an exact real sign. The bounded
representations return NoValue on checked intermediate overflow. New fixtures
`coefficients.tsv` are generated only by `tools/oracle/gen_exact.py`; existing
fixture values and generator sources are preserved.

# ricemath-algebras

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-algebras/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-algebras/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-algebras/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-algebras/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-algebras/blob/main/vb/README.md)

This library does arithmetic with quaternions, octonions, sedenions and other numbers that have more than one part.

What makes it special (new in release 0.2.0):

- **Uncertainty:** standard deviations and covariances go through products, quotients, norms, `exp`, `ln` and whole formulas.
- **Exact values:** fractions of any size and numbers `a + b*sqrt(d)`, with no rounding.
- **Guaranteed bounds:** an interval that holds the true result, with every rounding error included.

What it is for:

- A complex number has 2 parts, a quaternion has 4, an octonion has 8 and a sedenion has 16.
- You use such numbers to describe turns in space, motion in space-time and slopes of curves.
- A game maker uses quaternions to turn a 3D model without a flip.
- A physicist uses split-complex numbers to add speeds that are near the speed of light.
- A programmer uses dual numbers to get the exact slope of a formula.
- The library gives you the product, the inverse, the exponential and more for all these numbers.

Technical facts:

- `no_std` support: the `std` feature is on by default and is optional.
- No allocation and no unsafe code.
- Coefficient types: checked `i64`, `Fraction`, `Surd<D>`, `f32` and `f64`.
- Elementary functions use `libm`, so a function gives the same bits on every platform.
- All coefficients have no unit (unit `1`). Angles are in radians (`rad`).

## Install

Run this command in your project:

```sh
cargo add ricemath-algebras
```

Or add this line to the `[dependencies]` section of your Cargo.toml:

```toml
ricemath-algebras = "0.1"
```

- Versions: the crate needs Rust 1.85 or later (edition 2024). The latest release is 0.1.2.
- Platforms: the crate has no operating system code. It builds on any target that Rust supports.
- For `no_std`, add `default-features = false` to the dependency.
- The crate has two dependencies: `libm` for elementary functions and `ricemath-core` for shared exact fractions.

Import what you need in your code:

```rust
use ricemath_algebras::{Signature, mul, norm};
```

### Packages for other languages

The Languages line at the top of this page links to the page of each language.

- Python: PyPI package `pyrmathalgebras`, release 0.1.1 (2026-12-09). Run `pip install pyrmathalgebras`.
- JavaScript and TypeScript: npm package `@ricemath/algebras`, release 0.1.1 (2026-12-12). Run `npm install @ricemath/algebras` (Node 22 or later).
- Go: run `go get ricemath.com/algebras@v0.1.2`. Or build from a checkout, as [docs/go.md](https://github.com/ricemath/ricemath-algebras/blob/main/docs/go.md) shows.
- Ada: native Ada 2022 port; build from a checkout. See [Ada](https://github.com/ricemath/ricemath-algebras/blob/main/docs/ada.md).
- Perl: run `cpanm Math::RiceMath::Algebras`. See [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md).
- C, MATLAB and Octave, Excel: in the repository, in no package registry. Build from a checkout. See [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md), [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) and [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md).

## Quick start

This program gets a result. It multiplies two quaternion units and finds a norm that is zero:

```rust
use ricemath_algebras::{Signature, mul, norm};
let sig = Signature::QUATERNION;
let i = [0_i64, 1, 0, 0];
let j = [0_i64, 0, 1, 0];
let mut product = [0_i64; 4];
mul(&sig, &i, &j, &mut product)?;
println!("i j = {product:?}");
println!("norm = {}", norm(&sig, &product)?);
println!(
    "split-complex null: {}",
    norm(&Signature::SPLIT_COMPLEX, &[1_i64, 1])?,
);
Ok(())
```

Result:

```text
i j = [0, 0, 0, 1]
norm = 1
split-complex null: 0
```

The block is a function body. It returns `Result<(), ricemath_algebras::Error>`.

This program shows an error. A zero quaternion has no inverse, so `inverse` gives `NoValue`:

```rust
use ricemath_algebras::{Signature, inverse};
let mut inv = [0.0_f64; 4];
match inverse(&Signature::QUATERNION, &[0.0, 0.0, 0.0, 0.0], &mut inv) {
    Ok(()) => println!("{inv:?}"),
    Err(error) => println!("error: {error}"),
}
Ok(())
```

Result:

```text
error: no value: the element is 0
```

## Exact coefficient fields

`Fraction` is the exact fraction type that this crate shares with the other exact libraries (the crate `ricemath-core`, alias `num_core`): a reduced fraction of two `i128` values with a positive denominator. `Fraction::new` gives `Option`; `exact::fraction` gives the `Error` of this crate. The name `Ratio` is a deprecated alias.
`Surd<const D: i32>` stores `a + b sqrt(D)` with `Fraction` components; `D` must be
square-free and neither zero nor one. Negative radicands are supported. Both types
implement `Scalar`, so products, conjugation, norms, commutators, associators,
Moufang defects and multiplication matrices accept them. In `division`, use `inverse_exact`,
`div_right_exact` and `div_left_exact` for exact element division. Zero norm and
checked intermediate overflow return `Error::NoValue`; multiplication cancels
fraction factors before taking products. `Surd::sign` computes the exact real sign
for positive `D`, even when coefficient squares would exceed `i128`.

```rust
use ricemath_algebras::{Fraction, Signature, division::inverse_exact, exact::fraction};
fn main() -> Result<(), ricemath_algebras::Error> {
    let mut out = [Fraction::ZERO; 2];
    inverse_exact(&Signature::COMPLEX, &[Fraction::ONE, Fraction::ONE], &mut out)?;
    assert_eq!(out, [fraction(1, 2)?, fraction(-1, 2)?]);
    Ok(())
}
```

### `inverse_exact`

**In plain words:** Finds the inverse with exact fraction or quadratic coefficients.

**Call:** `division::inverse_exact(sig: &Signature, a: &[S], out: &mut [S]) -> Result<(), Error>`, where `S: Exact`.

**Inputs:** Basis-ordered `Fraction` or `Surd<D>` elements, each with `sig.dim()` coefficients; output holds at least that many values.

**Result:** `conj(a) / norm(a)` in exact coefficients, written into `out`.

**Errors:** Invalid lengths or quadratic radicands give `Error::InvalidInput`. Zero divisor norm or an unrepresentable checked intermediate or result gives `Error::NoValue`.

**Example:** `division::inverse_exact(&Signature::REAL, &[Fraction::ONE], &mut [Fraction::ZERO])?` writes one. The Exact coefficient fields example shows the imports.

**Method:** Compute the conjugate and quadratic norm, divide in the exact coefficient field, and multiply in the stated order. In nonalternative algebras a quotient need not solve a multiplication equation.

### `div_right_exact`

**In plain words:** Computes an exact right quotient.

**Call:** `division::div_right_exact(sig: &Signature, a: &[S], b: &[S], out: &mut [S]) -> Result<(), Error>`, where `S: Exact`.

**Inputs:** Basis-ordered `Fraction` or `Surd<D>` elements, each with `sig.dim()` coefficients; output holds at least that many values.

**Result:** `a inverse(b)` in exact coefficients, written into `out`.

**Errors:** Invalid lengths or quadratic radicands give `Error::InvalidInput`. Zero divisor norm or an unrepresentable checked intermediate or result gives `Error::NoValue`.

**Example:** `division::div_right_exact(&Signature::REAL, &[Fraction::ONE], &[Fraction::ONE], &mut [Fraction::ZERO])?` writes one. The Exact coefficient fields example shows the imports.

**Method:** Compute the conjugate and quadratic norm, divide in the exact coefficient field, and multiply in the stated order. In nonalternative algebras a quotient need not solve a multiplication equation.

### `div_left_exact`

**In plain words:** Computes an exact left quotient.

**Call:** `division::div_left_exact(sig: &Signature, a: &[S], b: &[S], out: &mut [S]) -> Result<(), Error>`, where `S: Exact`.

**Inputs:** Basis-ordered `Fraction` or `Surd<D>` elements, each with `sig.dim()` coefficients; output holds at least that many values.

**Result:** `inverse(b) a` in exact coefficients, written into `out`.

**Errors:** Invalid lengths or quadratic radicands give `Error::InvalidInput`. Zero divisor norm or an unrepresentable checked intermediate or result gives `Error::NoValue`.

**Example:** `division::div_left_exact(&Signature::REAL, &[Fraction::ONE], &[Fraction::ONE], &mut [Fraction::ZERO])?` writes one. The Exact coefficient fields example shows the imports.

**Method:** Compute the conjugate and quadratic norm, divide in the exact coefficient field, and multiply in the stated order. In nonalternative algebras a quotient need not solve a multiplication equation.

## Functions

This crate has 65 public free functions. The first 36 are also at the crate root.
For the others, use their module paths. The index below covers all 65.

Use `ricemath_algebras::zero_divisors` for `zero_divisor_quartic`, `left_determinant`, `is_zero_divisor`, `is_zero_divisor_float`, `annihilator`, `annihilator_float` and `zero_divisor_planes`. These test standard sedenions, find a basis of elements whose product with the input is zero, and list the 42 coordinate planes. Exact functions accept integers, fractions and quadratic numbers; float tests give yes, no or unknown. The float basis is orthonormal.

- `sig` selects the algebra. An element has `n = sig.dim()` coefficients in basis order. The real coefficient is first.
- A function with an `out` argument writes the result there. It returns `Result<(), Error>`.
- Other numeric functions return `Result<value, Error>`.
- The five property tests `is_commutative`, `is_associative`, `is_alternative`, `is_flexible` and `is_composition` return `bool` directly.
- `n` is at most 64, with at most six gammas in {-1, 0, 1}.
- Float inputs must be finite.
- Dual functions return `[f(a), b f'(a)]`. Their real domains also apply (`tan` excludes poles).

Guides with longer examples:

- [Multiply Cayley-Dickson elements and compute norms](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/cayley-dickson-products-and-norms.md).
- [Check commutativity, associativity and other algebra properties](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/check-algebra-properties.md).
- [Compute inverses, quotients, commutators and associators](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/algebra-inverses-and-quotients.md).
- [Compute exponentials, principal logarithms and real powers](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/algebra-exponentials-logarithms-and-powers.md).
- [Convert split-complex numbers to polar and null coordinates](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/split-complex-polar-and-null-coordinates.md).
- [Convert split-quaternions (coquaternions) to real matrices](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/split-quaternion-matrix-form.md).
- [Compute forward-mode derivatives with dual numbers](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/dual-number-derivatives.md).
- [Build multiplication matrices and a seven-dimensional cross product](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/multiplication-matrices-and-seven-dimensional-cross-product.md).
- [Read the multiplication tables and their conventions](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/multiplication-tables.md).
- [Guide index and “Which function do I need?” map](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/index.md).
- [Worked examples from daily work](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/examples.md).

This table is the index. The measured accuracy of each function is in [docs/function-accuracy.md](https://github.com/ricemath/ricemath-algebras/blob/main/docs/function-accuracy.md).

| Function | Section | What it does |
|---|---|---|
| `basis_product` | [details](#basis_product) | Tells you what you get when you multiply two basic building blocks of an algebra. |
| `mul` | [details](#mul) | Multiplies two elements of the same algebra. |
| `conj` | [details](#conj) | Flips the sign of every part of an element except its real part. |
| `norm` | [details](#norm) | Tells you the squared size of an element. |
| `inverse` | [details](#inverse) | Tells you the element that undoes `a`, the same as 1 divided by `a`. |
| `div_right` | [details](#div_right) | Divides `a` by `b` when `b` stands on the right. |
| `div_left` | [details](#div_left) | Divides `a` by `b` when `b` stands on the left. |
| `commutator` | [details](#commutator) | Tells you how much the order of two elements changes their product. |
| `associator` | [details](#associator) | Tells you how much the grouping of three elements changes their product. |
| `is_commutative` | [details](#is_commutative) | Tells you if the order of a product never matters in this algebra. |
| `is_associative` | [details](#is_associative) | Tells you if the grouping of a product never matters in this algebra. |
| `is_alternative` | [details](#is_alternative) | Tells you if regrouping a product that repeats one element is safe in this algebra. |
| `is_flexible` | [details](#is_flexible) | Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra. |
| `is_composition` | [details](#is_composition) | Tells you if the size of a product always equals the product of the sizes in this algebra. |
| `exp` | [details](#exp) | Gives `e` raised to an element. |
| `ln` | [details](#ln) | Gives the natural logarithm of an element, the opposite of `exp`. |
| `powf` | [details](#powf) | Raises an element to a real power, such as 0.5 for a square root. |
| `split_polar` | [details](#split_polar) | Turns a split-complex number into a radius and a boost size (rapidity). |
| `split_from_polar` | [details](#split_from_polar) | Builds a split-complex number from a radius and a rapidity. |
| `to_null_basis` | [details](#to_null_basis) | Rewrites a split-complex number with two independent parts, one for each light-like direction. |
| `from_null_basis` | [details](#from_null_basis) | Turns the two light-like parts back into the usual two parts. |
| `split_quaternion_to_matrix` | [details](#split_quaternion_to_matrix) | Writes a split quaternion as a 2 by 2 matrix. |
| `split_quaternion_from_matrix` | [details](#split_quaternion_from_matrix) | Reads a 2 by 2 matrix back as a split quaternion. |
| `split_quaternion_kind` | [details](#split_quaternion_kind) | Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic. |
| `dual_sin` | [details](#dual_sin) | Gives the sine of a number and its slope. |
| `dual_cos` | [details](#dual_cos) | Gives the cosine of a number and its slope. |
| `dual_tan` | [details](#dual_tan) | Gives the tangent of a number and its slope. |
| `dual_sinh` | [details](#dual_sinh) | Gives the hyperbolic sine of a number and its slope. |
| `dual_cosh` | [details](#dual_cosh) | Gives the hyperbolic cosine of a number and its slope. |
| `dual_tanh` | [details](#dual_tanh) | Gives the hyperbolic tangent of a number and its slope. |
| `dual_atan` | [details](#dual_atan) | Gives the angle whose tangent is the number, and its slope. |
| `dual_sqrt` | [details](#dual_sqrt) | Gives the square root of a number and its slope. |
| `dual_powf` | [details](#dual_powf) | Raises a positive number to a real power and gives its slope. |
| `left_mul_matrix` | [details](#left_mul_matrix) | Gives the matrix that multiplies by `a` on the left. |
| `right_mul_matrix` | [details](#right_mul_matrix) | Gives the matrix that multiplies by `a` on the right. |
| `cross7` | [details](#cross7) | Gives a vector at a right angle to two vectors in seven dimensions. |
| `moufang_left` | [details](#moufang_left) | Measures how far three elements are from the left Moufang law. |
| `moufang_middle` | [details](#moufang_middle) | Measures how far three elements are from the middle Moufang law. |
| `moufang_right` | [details](#moufang_right) | Measures how far three elements are from the right Moufang law. |
| `dual_asin` | [details](#dual_asin) | Gives the inverse sine of a dual number and its exact slope. |
| `dual_acos` | [details](#dual_acos) | Gives the inverse cosine of a dual number and its exact slope. |
| `dual_asinh` | [details](#dual_asinh) | Gives the inverse hyperbolic sine of a dual number and its exact slope. |
| `dual_acosh` | [details](#dual_acosh) | Gives the inverse hyperbolic cosine of a dual number and its exact slope. |
| `dual_atanh` | [details](#dual_atanh) | Gives the inverse hyperbolic tangent of a dual number and its exact slope. |
| `dual_exp_m1` | [details](#dual_exp_m1) | Gives the exponential minus one of a dual number and its exact slope. |
| `dual_ln_1p` | [details](#dual_ln_1p) | Gives the logarithm of one plus the input of a dual number and its exact slope. |
| `sin` | [details](#sin) | Gives the sine of an element of any algebra. |
| `cos` | [details](#cos) | Gives the cosine of an element of any algebra. |
| `sinh` | [details](#sinh) | Gives the hyperbolic sine of an element of any algebra. |
| `cosh` | [details](#cosh) | Gives the hyperbolic cosine of an element of any algebra. |
| `split_sqrt` | [details](#split_sqrt) | Gives the square root of a split-complex number. |
| `split_sin` | [details](#split_sin) | Gives the sine of a split-complex number. |
| `split_cos` | [details](#split_cos) | Gives the cosine of a split-complex number. |
| `two_term_zero_divisors` | [details](#two_term_zero_divisors) | Lists the pairs of two-term elements whose product is zero. |
| `is_zero_divisor_pair` | [details](#is_zero_divisor_pair) | Tells you whether two non-zero elements multiply to zero. |
| `inverse_exact` | [details](#inverse_exact) | Finds the inverse with exact fraction or quadratic coefficients. |
| `div_right_exact` | [details](#div_right_exact) | Computes an exact right quotient. |
| `div_left_exact` | [details](#div_left_exact) | Computes an exact left quotient. |
| `zero_divisor_quartic` | [details](#zero_divisor_quartic) | Computes the quartic that vanishes on sedenion zero divisors. |
| `left_determinant` | [details](#left_determinant) | Computes the determinant of left multiplication by a sedenion. |
| `is_zero_divisor` | [details](#is_zero_divisor) | Tests exactly whether a nonzero sedenion has a nonzero factor with product zero. |
| `is_zero_divisor_float` | [details](#is_zero_divisor_float) | Tests a float sedenion with bounds for rounding. |
| `annihilator` | [details](#annihilator) | Finds an exact basis of elements whose product with the input is zero. |
| `annihilator_float` | [details](#annihilator_float) | Finds an orthonormal basis of elements whose product with the input is zero. |
| `zero_divisor_planes` | [details](#zero_divisor_planes) | Lists the 42 coordinate planes of two-term sedenion zero divisors. |

### `basis_product`

- **In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.

- **Call:**

```rust
pub fn basis_product(
    sig: &Signature,
    i: usize,
    j: usize,
) -> Result<(i8, usize), Error>
```

  The function is at the crate root (`ricemath_algebras::basis_product`). The function has no number type.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `i`: type `usize`; unit none. Number of the first basis block. Limits: 0 up to n - 1.
- `j`: type `usize`; unit none. Number of the second basis block. Limits: 0 up to n - 1.

- **Result:** type `Result<(i8, usize), Error>`, unit 1 (no unit). A sign (+1 or -1, or 0 when the algebra has a zero square) and the number of the block that results. The tuple has the sign (`i8`) first and the index (`usize`) second.

  `Signature` is the type that picks the algebra. It has the constants `REAL`, `COMPLEX`, `QUATERNION`, `OCTONION`, `SEDENION`, `SPLIT_COMPLEX`, `DUAL`, `SPLIT_QUATERNION` and `SPLIT_OCTONION`. `Signature::new(&[i8])` makes one from 0 to 6 values in {-1, 0, 1}. `Signature::standard(levels)` makes the standard algebra with that many doublings. `sig.dim()` gives the number of coefficients, `sig.levels()` the number of doublings and `sig.gammas()` the values.

- **Errors:**

  - `InvalidInput`: `i` or `j` is outside its range. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.

- **Example:**

```rust
use ricemath_algebras::{Signature, basis_product};
let sig = Signature::QUATERNION;
let (sign, index) = basis_product(&sig, 1, 2)?;
println!("sign {sign}, index {index}");
Ok(())
```

Result:

```text
sign 1, index 3
```

- **Method:** Follows the doubling rule block by block.

### `mul`

- **In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.

- **Call:**

```rust
pub fn mul<S: Scalar>(
    sig: &Signature,
    a: &[S],
    b: &[S],
    out: &mut [S],
) -> Result<(), Error>
```

  The function is at the crate root (`ricemath_algebras::mul`). Here `S` is `i64`, `f32` or `f64`.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `a`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `b`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `out`: type `&mut [S]`; unit 1 (no unit). Room for the answer. Limits: At least n values.

- **Result:** type `Result<(), Error>`, unit 1 (no unit). The product, written into `out`.

- **Errors:**

  - `InvalidInput`: an input has the wrong length, or holds NaN or infinity, or `out` is too short. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: or a number gets too big for the type, or a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::{Signature, mul};
let sig = Signature::QUATERNION;
let mut product = [0_i64; 4];
mul(&sig, &[0, 1, 0, 0], &[0, 0, 1, 0], &mut product)?;
println!("{product:?}");
Ok(())
```

Result:

```text
[0, 0, 0, 1]
```

- **Method:** Applies the Cayley-Dickson doubling rule level by level.

### `conj`

- **In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.

- **Call:**

```rust
pub fn conj<S: Scalar>(
    sig: &Signature,
    a: &[S],
    out: &mut [S],
) -> Result<(), Error>
```

  The function is at the crate root (`ricemath_algebras::conj`). Here `S` is `i64`, `f32` or `f64`.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `a`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `out`: type `&mut [S]`; unit 1 (no unit). Room for the answer. Limits: At least n values.

- **Result:** type `Result<(), Error>`, unit 1 (no unit). The conjugate, written into `out`.

- **Errors:**

  - `InvalidInput`: `a` has the wrong length or holds NaN or infinity, or `out` is too short. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: an `i64` part is the smallest `i64` and cannot change sign. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::{Signature, conj};
let sig = Signature::QUATERNION;
let mut c = [0.0_f64; 4];
conj(&sig, &[1.0, 2.0, 3.0, 4.0], &mut c)?;
println!("{c:?}");
Ok(())
```

Result:

```text
[1.0, -2.0, -3.0, -4.0]
```

- **Method:** Negates every part except the first.

### `norm`

- **In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.

- **Call:**

```rust
pub fn norm<S: Scalar>(sig: &Signature, a: &[S]) -> Result<S, Error>
```

  The function is at the crate root (`ricemath_algebras::norm`). Here `S` is `i64`, `f32` or `f64`.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `a`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.

- **Result:** type `Result<S, Error>`, unit 1 (no unit). One number, the norm of `a`.

- **Errors:**

  - `InvalidInput`: `a` has the wrong length or holds NaN or infinity. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: a square or a sum gets too big. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::{Signature, norm};
let n = norm(&Signature::QUATERNION, &[1_i64, 2, 3, 4])?;
println!("{n}");
Ok(())
```

Result:

```text
30
```

- **Method:** Adds each part squared, weighted by the signature.

### `inverse`

- **In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.

- **Call:**

```rust
pub fn inverse<T: Float>(
    sig: &Signature,
    a: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

  The function is at the crate root (`ricemath_algebras::inverse`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `a`: type `&[T]`; unit 1 (no unit). An element with a norm that is not zero. Limits: Exactly n finite numbers. The norm is not zero.
- `out`: type `&mut [T]`; unit 1 (no unit). Room for the answer. Limits: At least n values.

- **Result:** type `Result<(), Error>`, unit 1 (no unit). The inverse, written into `out`.

- **Errors:**

  - `InvalidInput`: an input is invalid or `out` is too short. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: `a` is zero, its norm is zero, or a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::{Signature, inverse};
let mut inv = [0.0_f64; 4];
inverse(&Signature::QUATERNION, &[1.0, 2.0, 3.0, 4.0], &mut inv)?;
println!("{inv:?}");
Ok(())
```

Result:

```text
[0.03333333333333333, -0.06666666666666667, -0.1, -0.13333333333333333]
```

- **Method:** Divides the conjugate by the norm.

### `div_right`

- **In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.

- **Call:**

```rust
pub fn div_right<T: Float>(
    sig: &Signature,
    a: &[T],
    b: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

  The function is at the crate root (`ricemath_algebras::div_right`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `a`: type `&[T]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `b`: type `&[T]`; unit 1 (no unit). The divisor. Limits: Exactly n finite numbers. The norm is not zero.
- `out`: type `&mut [T]`; unit 1 (no unit). Room for the answer. Limits: At least n values.

- **Result:** type `Result<(), Error>`, unit 1 (no unit). The quotient, written into `out`.

- **Errors:**

  - `InvalidInput`: an input is invalid or `out` is too short. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: `b` has no inverse or a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::{Signature, div_right};
let mut q = [0.0_f64; 4];
div_right(
    &Signature::QUATERNION,
    &[1.0, 2.0, 3.0, 4.0],
    &[0.0, 1.0, 0.0, 0.0],
    &mut q,
)?;
println!("{q:?}");
Ok(())
```

Result:

```text
[2.0, -1.0, -4.0, 3.0]
```

- **Method:** Multiplies `a` by the inverse of `b`.

### `div_left`

- **In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.

- **Call:**

```rust
pub fn div_left<T: Float>(
    sig: &Signature,
    a: &[T],
    b: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

  The function is at the crate root (`ricemath_algebras::div_left`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `a`: type `&[T]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `b`: type `&[T]`; unit 1 (no unit). The divisor. Limits: Exactly n finite numbers. The norm is not zero.
- `out`: type `&mut [T]`; unit 1 (no unit). Room for the answer. Limits: At least n values.

- **Result:** type `Result<(), Error>`, unit 1 (no unit). The quotient, written into `out`.

- **Errors:**

  - `InvalidInput`: an input is invalid or `out` is too short. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: `b` has no inverse or a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::{Signature, div_left};
let mut q = [0.0_f64; 4];
div_left(
    &Signature::QUATERNION,
    &[1.0, 2.0, 3.0, 4.0],
    &[0.0, 1.0, 0.0, 0.0],
    &mut q,
)?;
println!("{q:?}");
Ok(())
```

Result:

```text
[2.0, -1.0, 4.0, -3.0]
```

- **Method:** Multiplies the inverse of `b` by `a`.

### `commutator`

- **In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.

- **Call:**

```rust
pub fn commutator<S: Scalar>(
    sig: &Signature,
    a: &[S],
    b: &[S],
    out: &mut [S],
) -> Result<(), Error>
```

  The function is at the crate root (`ricemath_algebras::commutator`). Here `S` is `i64`, `f32` or `f64`.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `a`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `b`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `out`: type `&mut [S]`; unit 1 (no unit). Room for the answer. Limits: At least n values.

- **Result:** type `Result<(), Error>`, unit 1 (no unit). `a*b - b*a`, written into `out`.

- **Errors:**

  - `InvalidInput`: an input has the wrong length, or holds NaN or infinity, or `out` is too short. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: or a number gets too big for the type, or a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::{Signature, commutator};
let mut c = [0_i64; 4];
commutator(
    &Signature::QUATERNION,
    &[0, 1, 0, 0],
    &[0, 0, 1, 0],
    &mut c,
)?;
println!("{c:?}");
Ok(())
```

Result:

```text
[0, 0, 0, 2]
```

- **Method:** Computes both products and subtracts.

### `associator`

- **In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.

- **Call:**

```rust
pub fn associator<S: Scalar>(
    sig: &Signature,
    a: &[S],
    b: &[S],
    c: &[S],
    out: &mut [S],
) -> Result<(), Error>
```

  The function is at the crate root (`ricemath_algebras::associator`). Here `S` is `i64`, `f32` or `f64`.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `a`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `b`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `c`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `out`: type `&mut [S]`; unit 1 (no unit). Room for the answer. Limits: At least n values.

- **Result:** type `Result<(), Error>`, unit 1 (no unit). `(a*b)*c - a*(b*c)`, written into `out`.

- **Errors:**

  - `InvalidInput`: an input has the wrong length, or holds NaN or infinity, or `out` is too short. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: or a number gets too big for the type, or a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::{Signature, associator};
let e1 = [0_i64, 1, 0, 0, 0, 0, 0, 0];
let e2 = [0_i64, 0, 1, 0, 0, 0, 0, 0];
let e4 = [0_i64, 0, 0, 0, 1, 0, 0, 0];
let mut r = [0_i64; 8];
associator(&Signature::OCTONION, &e1, &e2, &e4, &mut r)?;
println!("{r:?}");
Ok(())
```

Result:

```text
[0, 0, 0, 0, 0, 0, 0, 2]
```

- **Method:** Computes both groupings and subtracts.

### `is_commutative`

- **In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.

- **Call:**

```rust
pub fn is_commutative(sig: &Signature) -> bool
```

  The function is at the crate root (`ricemath_algebras::is_commutative`). The function has no number type.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.

- **Result:** type `bool`, unit 1 (no unit). `true` or `false`.

- **Errors:**

  - it never fails.

- **Example:**

```rust
use ricemath_algebras::{Signature, is_commutative};
println!("{}", is_commutative(&Signature::QUATERNION));
println!("{}", is_commutative(&Signature::COMPLEX));
Ok(())
```

Result:

```text
false
true
```

- **Method:** Checks every pair of basic blocks.

### `is_associative`

- **In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.

- **Call:**

```rust
pub fn is_associative(sig: &Signature) -> bool
```

  The function is at the crate root (`ricemath_algebras::is_associative`). The function has no number type.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.

- **Result:** type `bool`, unit 1 (no unit). `true` or `false`.

- **Errors:**

  - it never fails.

- **Example:**

```rust
use ricemath_algebras::{Signature, is_associative};
println!("{}", is_associative(&Signature::QUATERNION));
println!("{}", is_associative(&Signature::OCTONION));
Ok(())
```

Result:

```text
true
false
```

- **Method:** Checks every triple of basic blocks.

### `is_alternative`

- **In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.

- **Call:**

```rust
pub fn is_alternative(sig: &Signature) -> bool
```

  The function is at the crate root (`ricemath_algebras::is_alternative`). The function has no number type.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.

- **Result:** type `bool`, unit 1 (no unit). `true` or `false`.

- **Errors:**

  - it never fails.

- **Example:**

```rust
use ricemath_algebras::{Signature, is_alternative};
println!("{}", is_alternative(&Signature::OCTONION));
println!("{}", is_alternative(&Signature::SEDENION));
Ok(())
```

Result:

```text
true
false
```

- **Method:** Checks the alternative law on the basic blocks.

### `is_flexible`

- **In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

- **Call:**

```rust
pub fn is_flexible(sig: &Signature) -> bool
```

  The function is at the crate root (`ricemath_algebras::is_flexible`). The function has no number type.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.

- **Result:** type `bool`, unit 1 (no unit). `true` or `false`.

- **Errors:**

  - it never fails.

- **Example:**

```rust
use ricemath_algebras::{Signature, is_flexible};
println!("{}", is_flexible(&Signature::OCTONION));
println!("{}", is_flexible(&Signature::SEDENION));
Ok(())
```

Result:

```text
true
true
```

- **Method:** Checks the flexible law on the basic blocks.

### `is_composition`

- **In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.

- **Call:**

```rust
pub fn is_composition(sig: &Signature) -> bool
```

  The function is at the crate root (`ricemath_algebras::is_composition`). The function has no number type.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.

- **Result:** type `bool`, unit 1 (no unit). `true` or `false`.

- **Errors:**

  - it never fails.

- **Example:**

```rust
use ricemath_algebras::{Signature, is_composition};
println!("{}", is_composition(&Signature::OCTONION));
println!("{}", is_composition(&Signature::SEDENION));
Ok(())
```

Result:

```text
true
false
```

- **Method:** Checks the composition law on the basic blocks.

### `exp`

- **In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.

- **Call:**

```rust
pub fn exp<T: Float>(
    sig: &Signature,
    a: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

  The function is at the crate root (`ricemath_algebras::exp`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `a`: type `&[T]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `out`: type `&mut [T]`; unit 1 (no unit). Room for the answer. Limits: At least n values.

- **Result:** type `Result<(), Error>`, unit 1 (no unit). The exponential, written into `out`.

- **Errors:**

  - `InvalidInput`: an input has the wrong length, or holds NaN or infinity, or `out` is too short. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: or a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::{Signature, exp};
let mut e = [0.0_f64; 4];
exp(&Signature::QUATERNION, &[0.0, 1.0, 0.0, 0.0], &mut e)?;
println!("{e:?}");
Ok(())
```

Result:

```text
[0.5403023058681398, 0.8414709848078965, 0.0, 0.0]
```

- **Method:** Splits the element into its real and other parts and uses the series of each part.

### `ln`

- **In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.

- **Call:**

```rust
pub fn ln<T: Float>(
    sig: &Signature,
    a: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

  The function is at the crate root (`ricemath_algebras::ln`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `a`: type `&[T]`; unit 1 (no unit). An element that has a logarithm. Limits: Exactly n finite numbers. Zero and negative real elements have no logarithm.
- `out`: type `&mut [T]`; unit 1 (no unit). Room for the answer. Limits: At least n values.

- **Result:** type `Result<(), Error>`, unit 1 (no unit). The logarithm, written into `out`.

- **Errors:**

  - `InvalidInput`: `a` has the wrong length or holds NaN or infinity, or `out` is too short. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: `a` is zero, a negative real number, or outside the set where the logarithm exists, or a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::{Signature, ln};
let mut l = [0.0_f64; 4];
ln(&Signature::QUATERNION, &[1.0, 1.0, 1.0, 1.0], &mut l)?;
println!("{l:?}");
Ok(())
```

Result:

```text
[0.6931471805599453, 0.6045997880780726, 0.6045997880780726, 0.6045997880780726]
```

- **Method:** Splits the element into its real and other parts and uses the log of the size and the angle.

### `powf`

- **In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.

- **Call:**

```rust
pub fn powf<T: Float>(
    sig: &Signature,
    a: &[T],
    p: T,
    out: &mut [T],
) -> Result<(), Error>
```

  The function is at the crate root (`ricemath_algebras::powf`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `a`: type `&[T]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `p`: type `T`; unit 1 (no unit). The real exponent. Limits: Finite.
- `out`: type `&mut [T]`; unit 1 (no unit). Room for the answer. Limits: At least n values.

- **Result:** type `Result<(), Error>`, unit 1 (no unit). `a` to the power `p`, written into `out`.

- **Errors:**

  - `InvalidInput`: `a` or `p` is invalid, or `out` is too short. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: `ln` fails for `a`, or a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::{Signature, powf};
let mut r = [0.0_f64; 4];
powf(&Signature::QUATERNION, &[1.0, 1.0, 1.0, 1.0], 2.0, &mut r)?;
println!("{r:?}");
Ok(())
```

Result:

```text
[-1.9999999999999991, 2.0000000000000004, 2.0000000000000004, 2.0000000000000004]
```

- **Method:** Computes `exp(p * ln(a))`.

### `split_polar`

- **In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.

- **Call:**

```rust
pub fn split_polar<T: Float>(z: &[T; 2]) -> Result<[T; 2], Error>
```

  The function is at the crate root (`ricemath_algebras::split_polar`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `z`: type `&[T; 2]`; unit 1 (no unit). A split-complex number `[z0, z1]`. Limits: Finite. `z0 > abs(z1)`.

- **Result:** type `Result<[T; 2], Error>`, unit 1 (no unit) for `rho`; the hyperbolic angle `phi` has no unit. `[rho, phi]`: the radius (same unit as `z`) and the rapidity (no unit; not an ordinary angle).

- **Errors:**

  - `InvalidInput`: `z` holds NaN or infinity. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: `z0 <= |z1|`, or a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::split_polar;
let p = split_polar(&[5.0_f64, 3.0])?;
println!("{p:?}");
Ok(())
```

Result:

```text
[4.000000000000001, 0.6931471805599453]
```

- **Method:** `rho` is the square root of `z0^2 - z1^2`, and `phi` is the inverse hyperbolic tangent of `z1 / z0`.

### `split_from_polar`

- **In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.

- **Call:**

```rust
pub fn split_from_polar<T: Float>(
    rho: T,
    phi: T,
) -> Result<[T; 2], Error>
```

  The function is at the crate root (`ricemath_algebras::split_from_polar`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `rho`: type `T`; unit 1 (no unit). The radius. Limits: Finite. `rho >= 0`.
- `phi`: type `T`; unit rad (hyperbolic angle). The hyperbolic angle. Limits: Finite.

- **Result:** type `Result<[T; 2], Error>`, unit 1 (no unit). `[rho*cosh(phi), rho*sinh(phi)]`.

- **Errors:**

  - `InvalidInput`: `rho` is negative, or `rho` or `phi` is NaN or infinity. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: `phi` is so large that the result overflows. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::split_from_polar;
let z = split_from_polar(2.0_f64, 0.5)?;
println!("{z:?}");
Ok(())
```

Result:

```text
[2.2552519304127614, 1.0421906109874948]
```

- **Method:** Multiplies the radius by the hyperbolic cosine and sine of the rapidity.

### `to_null_basis`

- **In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

- **Call:**

```rust
pub fn to_null_basis<S: Scalar>(z: &[S; 2]) -> Result<[S; 2], Error>
```

  The function is at the crate root (`ricemath_algebras::to_null_basis`). Here `S` is `i64`, `f32` or `f64`.

- **Inputs:**

- `z`: type `&[S; 2]`; unit 1 (no unit). A split-complex number `[z0, z1]`. Limits: Finite.

- **Result:** type `Result<[S; 2], Error>`, unit 1 (no unit). `[z0 + z1, z0 - z1]`.

- **Errors:**

  - `InvalidInput`: `z` holds NaN or infinity. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: a sum gets too big for the type. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::to_null_basis;
let p = to_null_basis(&[3_i64, 1])?;
println!("{p:?}");
Ok(())
```

Result:

```text
[4, 2]
```

- **Method:** Adds and subtracts the two parts.

### `from_null_basis`

- **In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

- **Call:**

```rust
pub fn from_null_basis<T: Float>(p: &[T; 2]) -> Result<[T; 2], Error>
```

  The function is at the crate root (`ricemath_algebras::from_null_basis`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `p`: type `&[T; 2]`; unit 1 (no unit). The two null coordinates. Limits: Finite.

- **Result:** type `Result<[T; 2], Error>`, unit 1 (no unit). `[(p0 + p1)/2, (p0 - p1)/2]`.

- **Errors:**

  - `InvalidInput`: `p` holds NaN or infinity. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::from_null_basis;
let z = from_null_basis(&[4.0_f64, 2.0])?;
println!("{z:?}");
Ok(())
```

Result:

```text
[3.0, 1.0]
```

- **Method:** Adds and subtracts the two parts, then halves them.

### `split_quaternion_to_matrix`

- **In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.

- **Call:**

```rust
pub fn split_quaternion_to_matrix<S: Scalar>(
    q: &[S; 4],
) -> Result<[S; 4], Error>
```

  The function is at the crate root (`ricemath_algebras::split_quaternion_to_matrix`). Here `S` is `i64`, `f32` or `f64`.

- **Inputs:**

- `q`: type `&[S; 4]`; unit 1 (no unit). A split quaternion. Limits: Finite.

- **Result:** type `Result<[S; 4], Error>`, unit 1 (no unit). Four numbers, the matrix in row order.

- **Errors:**

  - `InvalidInput`: `q` holds NaN or infinity. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: a sum or difference gets too big for the type. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::split_quaternion_to_matrix;
let m = split_quaternion_to_matrix(&[1_i64, 2, 3, 4])?;
println!("{m:?}");
Ok(())
```

Result:

```text
[5, 5, 1, -3]
```

- **Method:** Puts sums and differences of the four parts in the matrix cells.

### `split_quaternion_from_matrix`

- **In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.

- **Call:**

```rust
pub fn split_quaternion_from_matrix<T: Float>(
    m: &[T; 4],
) -> Result<[T; 4], Error>
```

  The function is at the crate root (`ricemath_algebras::split_quaternion_from_matrix`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `m`: type `&[T; 4]`; unit 1 (no unit). The 2 by 2 real matrix, row by row. Limits: Finite.

- **Result:** type `Result<[T; 4], Error>`, unit 1 (no unit). The four parts of the split quaternion.

- **Errors:**

  - `InvalidInput`: `m` holds NaN or infinity. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::split_quaternion_from_matrix;
let q = split_quaternion_from_matrix(&[1.0_f64, 2.0, 3.0, 4.0])?;
println!("{q:?}");
Ok(())
```

Result:

```text
[2.5, -0.5, 2.5, -1.5]
```

- **Method:** Adds and subtracts matrix cells and halves them.

### `split_quaternion_kind`

- **In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.

- **Call:**

```rust
pub fn split_quaternion_kind<S: Scalar>(q: &[S; 4]) -> Result<i8, Error>
```

  The function is at the crate root (`ricemath_algebras::split_quaternion_kind`). Here `S` is `i64`, `f32` or `f64`.

- **Inputs:**

- `q`: type `&[S; 4]`; unit 1 (no unit). A split quaternion. Limits: Finite.

- **Result:** type `Result<i8, Error>`, unit 1 (no unit). 1, 0 or -1.

- **Errors:**

  - `InvalidInput`: `q` holds NaN or infinity. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: a square or a subtraction gets too big for the type. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::split_quaternion_kind;
let k = split_quaternion_kind(&[1_i64, 2, 3, 4])?;
println!("{k}");
Ok(())
```

Result:

```text
-1
```

- **Method:** Takes the sign of `q1^2 - q2^2 - q3^2`.

### `dual_sin`

- **In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.

- **Call:**

```rust
pub fn dual_sin<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
```

  The function is at the crate root (`ricemath_algebras::dual_sin`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `x`: type `&[T; 2]`; unit a in rad; b has no unit. A dual number `[a, b]`: the value `a` and the slope `b`. Limits: Finite.

- **Result:** type `Result<[T; 2], Error>`, unit 1 (no unit). A dual number `[f(value), f'(value) * slope]`.

- **Errors:**

  - `InvalidInput`: an input is NaN or infinity. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: , or a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::dual_sin;
let r = dual_sin(&[0.5_f64, 1.0])?;
println!("{r:?}");
Ok(())
```

Result:

```text
[0.479425538604203, 0.8775825618903728]
```

- **Method:** Uses the rule that the slope of sine is cosine.

### `dual_cos`

- **In plain words:** Gives the cosine of a number and its slope.

- **Call:**

```rust
pub fn dual_cos<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
```

  The function is at the crate root (`ricemath_algebras::dual_cos`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `x`: type `&[T; 2]`; unit a in rad; b has no unit. A dual number `[a, b]`: the value `a` and the slope `b`. Limits: Finite.

- **Result:** type `Result<[T; 2], Error>`, unit 1 (no unit). A dual number `[f(value), f'(value) * slope]`.

- **Errors:**

  - `InvalidInput`: an input is NaN or infinity. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: , or a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::dual_cos;
let r = dual_cos(&[0.5_f64, 1.0])?;
println!("{r:?}");
Ok(())
```

Result:

```text
[0.8775825618903728, -0.479425538604203]
```

- **Method:** Uses the rule that the slope of cosine is minus sine.

### `dual_tan`

- **In plain words:** Gives the tangent of a number and its slope.

- **Call:**

```rust
pub fn dual_tan<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
```

  The function is at the crate root (`ricemath_algebras::dual_tan`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `x`: type `&[T; 2]`; unit a in rad; b has no unit. A dual number `[a, b]`: the value `a` and the slope `b`. Limits: Finite. `a` is not a pole.

- **Result:** type `Result<[T; 2], Error>`, unit 1 (no unit). A dual number `[f(value), f'(value) * slope]`.

- **Errors:**

  - `InvalidInput`: an input is NaN or infinity. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: , or a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::dual_tan;
let r = dual_tan(&[0.5_f64, 1.0])?;
println!("{r:?}");
Ok(())
```

Result:

```text
[0.5463024898437905, 1.2984464104095248]
```

- **Method:** Uses the rule that the slope of tangent is one plus tangent squared.

### `dual_sinh`

- **In plain words:** Gives the hyperbolic sine of a number and its slope.

- **Call:**

```rust
pub fn dual_sinh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
```

  The function is at the crate root (`ricemath_algebras::dual_sinh`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `x`: type `&[T; 2]`; unit 1 (no unit). A dual number `[a, b]`: the value `a` and the slope `b`. Limits: Finite.

- **Result:** type `Result<[T; 2], Error>`, unit 1 (no unit). A dual number `[f(value), f'(value) * slope]`.

- **Errors:**

  - `InvalidInput`: an input is NaN or infinity. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: , or a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::dual_sinh;
let r = dual_sinh(&[0.5_f64, 1.0])?;
println!("{r:?}");
Ok(())
```

Result:

```text
[0.5210953054937474, 1.1276259652063807]
```

- **Method:** Uses the rule that the slope of sinh is cosh.

### `dual_cosh`

- **In plain words:** Gives the hyperbolic cosine of a number and its slope.

- **Call:**

```rust
pub fn dual_cosh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
```

  The function is at the crate root (`ricemath_algebras::dual_cosh`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `x`: type `&[T; 2]`; unit 1 (no unit). A dual number `[a, b]`: the value `a` and the slope `b`. Limits: Finite.

- **Result:** type `Result<[T; 2], Error>`, unit 1 (no unit). A dual number `[f(value), f'(value) * slope]`.

- **Errors:**

  - `InvalidInput`: an input is NaN or infinity. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: , or a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::dual_cosh;
let r = dual_cosh(&[0.5_f64, 1.0])?;
println!("{r:?}");
Ok(())
```

Result:

```text
[1.1276259652063807, 0.5210953054937474]
```

- **Method:** Uses the rule that the slope of cosh is sinh.

### `dual_tanh`

- **In plain words:** Gives the hyperbolic tangent of a number and its slope.

- **Call:**

```rust
pub fn dual_tanh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
```

  The function is at the crate root (`ricemath_algebras::dual_tanh`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `x`: type `&[T; 2]`; unit 1 (no unit). A dual number `[a, b]`: the value `a` and the slope `b`. Limits: Finite.

- **Result:** type `Result<[T; 2], Error>`, unit 1 (no unit). A dual number `[f(value), f'(value) * slope]`.

- **Errors:**

  - `InvalidInput`: an input is NaN or infinity. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: , or a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::dual_tanh;
let r = dual_tanh(&[0.5_f64, 1.0])?;
println!("{r:?}");
Ok(())
```

Result:

```text
[0.46211715726000974, 0.7864477329659276]
```

- **Method:** Uses the rule that the slope of tanh is one minus tanh squared.

### `dual_atan`

- **In plain words:** Gives the angle whose tangent is the number, and its slope.

- **Call:**

```rust
pub fn dual_atan<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
```

  The function is at the crate root (`ricemath_algebras::dual_atan`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `x`: type `&[T; 2]`; unit 1 (no unit). A dual number `[a, b]`: the value `a` and the slope `b`. Limits: Finite.

- **Result:** type `Result<[T; 2], Error>`, unit rad for the value of `dual_atan`; 1 (no unit) for the slope. A dual number `[f(value), f'(value) * slope]`.

- **Errors:**

  - `InvalidInput`: an input is NaN or infinity. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: , or a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::dual_atan;
let r = dual_atan(&[0.5_f64, 1.0])?;
println!("{r:?}");
Ok(())
```

Result:

```text
[0.4636476090008061, 0.8]
```

- **Method:** Uses the rule that the slope of arctangent is one over one plus the square.

### `dual_sqrt`

- **In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.

- **Call:**

```rust
pub fn dual_sqrt<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
```

  The function is at the crate root (`ricemath_algebras::dual_sqrt`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `x`: type `&[T; 2]`; unit 1 (no unit). A dual number `[a, b]`: the value `a` and the slope `b`. Limits: Finite. `a > 0`.

- **Result:** type `Result<[T; 2], Error>`, unit 1 (no unit). A dual number `[f(value), f'(value) * slope]`.

- **Errors:**

  - `InvalidInput`: an input is NaN or infinity. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: the value is 0 or less, or a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::dual_sqrt;
let r = dual_sqrt(&[4.0_f64, 1.0])?;
println!("{r:?}");
Ok(())
```

Result:

```text
[2.0, 0.25]
```

- **Method:** Uses the rule that the slope of the square root is one over twice the root.

### `dual_powf`

- **In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.

- **Call:**

```rust
pub fn dual_powf<T: Float>(x: &[T; 2], p: T) -> Result<[T; 2], Error>
```

  The function is at the crate root (`ricemath_algebras::dual_powf`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `x`: type `&[T; 2]`; unit 1 (no unit). A dual number `[a, b]`: the value `a` and the slope `b`. Limits: Finite. `a > 0`.
- `p`: type `T`; unit 1 (no unit). The real exponent. Limits: Finite.

- **Result:** type `Result<[T; 2], Error>`, unit 1 (no unit). A dual number `[value^p, p * value^(p-1) * slope]`.

- **Errors:**

  - `InvalidInput`: an input is NaN or infinity. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: the value is 0 or less, or a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::dual_powf;
let r = dual_powf(&[2.0_f64, 1.0], 3.0)?;
println!("{r:?}");
Ok(())
```

Result:

```text
[8.0, 12.0]
```

- **Method:** Uses the power rule for the slope.

### `left_mul_matrix`

- **In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.

- **Call:**

```rust
pub fn left_mul_matrix<S: Scalar>(
    sig: &Signature,
    a: &[S],
    out: &mut [S],
) -> Result<(), Error>
```

  The function is at the crate root (`ricemath_algebras::left_mul_matrix`). Here `S` is `i64`, `f32` or `f64`.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `a`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `out`: type `&mut [S]`; unit 1 (no unit). Room for the answer. Limits: At least n * n values.

- **Result:** type `Result<(), Error>`, unit 1 (no unit). The matrix in row order, written into `out`.

- **Errors:**

  - `InvalidInput`: `a` has the wrong length or holds NaN or infinity, or `out` is too short. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: a number gets too big for the type. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::{Signature, left_mul_matrix};
let mut m = [0_i64; 4];
left_mul_matrix(&Signature::COMPLEX, &[1, 2], &mut m)?;
println!("{m:?}");
Ok(())
```

Result:

```text
[1, -2, 2, 1]
```

- **Method:** Fills each column with the product of `a` and one basic block.

### `right_mul_matrix`

- **In plain words:** Gives the matrix that multiplies by `a` on the right.

- **Call:**

```rust
pub fn right_mul_matrix<S: Scalar>(
    sig: &Signature,
    a: &[S],
    out: &mut [S],
) -> Result<(), Error>
```

  The function is at the crate root (`ricemath_algebras::right_mul_matrix`). Here `S` is `i64`, `f32` or `f64`.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `a`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `out`: type `&mut [S]`; unit 1 (no unit). Room for the answer. Limits: At least n * n values.

- **Result:** type `Result<(), Error>`, unit 1 (no unit). The matrix in row order, written into `out`.

- **Errors:**

  - `InvalidInput`: `a` has the wrong length or holds NaN or infinity, or `out` is too short. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: a number gets too big for the type. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::{Signature, right_mul_matrix};
let mut m = [0_i64; 4];
right_mul_matrix(&Signature::COMPLEX, &[1, 2], &mut m)?;
println!("{m:?}");
Ok(())
```

Result:

```text
[1, -2, 2, 1]
```

- **Method:** Fills each column with the product of one basic block and `a`.

### `cross7`

- **In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.

- **Call:**

```rust
pub fn cross7<S: Scalar>(
    u: &[S; 7],
    v: &[S; 7],
) -> Result<[S; 7], Error>
```

  The function is at the crate root (`ricemath_algebras::cross7`). Here `S` is `i64`, `f32` or `f64`.

- **Inputs:**

- `u`: type `&[S; 7]`; unit 1 (no unit). The first vector. Limits: Finite.
- `v`: type `&[S; 7]`; unit 1 (no unit). The second vector. Limits: Finite.

- **Result:** type `Result<[S; 7], Error>`, unit 1 (no unit). Seven numbers, the cross product.

- **Errors:**

  - `InvalidInput`: `u` or `v` holds NaN or infinity. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: a product or sum gets too big for the type. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::cross7;
let w = cross7(&[1_i64, 0, 0, 0, 0, 0, 0], &[0, 1, 0, 0, 0, 0, 0])?;
println!("{w:?}");
Ok(())
```

Result:

```text
[0, 0, 1, 0, 0, 0, 0]
```

- **Method:** Takes the imaginary part of the octonion product of `(0, u)` and `(0, v)`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->.

### `moufang_left`

- **In plain words:** Measures how far three elements are from the left Moufang law. The result is zero in an octonion algebra. You need it to test an algebra that is not associative.

- **Call:**

```rust
pub fn moufang_left<S: Scalar>(
    sig: &Signature,
    x: &[S],
    y: &[S],
    z: &[S],
    out: &mut [S],
) -> Result<(), Error>
```

  The function is in the module `division` (`ricemath_algebras::division::moufang_left`). Here `S` is `i64`, `f32` or `f64`.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `x`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `y`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `z`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `out`: type `&mut [S]`; unit 1 (no unit). Room for the answer. Limits: At least n values.

- **Result:** type `Result<(), Error>`, unit 1 (no unit). The defect of the identity, written into `out`.

- **Errors:**

  - `InvalidInput`: An input has the wrong length or is not finite, or `out` is too short. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.

- **Example:**

```rust
use ricemath_algebras::Signature;
use ricemath_algebras::division::moufang_left;
let e1 = [0_i64, 1, 0, 0, 0, 0, 0, 0];
let e2 = [0_i64, 0, 1, 0, 0, 0, 0, 0];
let e4 = [0_i64, 0, 0, 0, 1, 0, 0, 0];
let mut d = [0_i64; 8];
moufang_left(&Signature::OCTONION, &e1, &e2, &e4, &mut d)?;
println!("{d:?}");
Ok(())
```

Result:

```text
[0, 0, 0, 0, 0, 0, 0, 0]
```

- **Method:** Computes both sides of the left Moufang identity with `mul` and subtracts them.

### `moufang_middle`

- **In plain words:** Measures how far three elements are from the middle Moufang law. The result is zero in an octonion algebra.

- **Call:**

```rust
pub fn moufang_middle<S: Scalar>(
    sig: &Signature,
    x: &[S],
    y: &[S],
    z: &[S],
    out: &mut [S],
) -> Result<(), Error>
```

  The function is in the module `division` (`ricemath_algebras::division::moufang_middle`). Here `S` is `i64`, `f32` or `f64`.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `x`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `y`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `z`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `out`: type `&mut [S]`; unit 1 (no unit). Room for the answer. Limits: At least n values.

- **Result:** type `Result<(), Error>`, unit 1 (no unit). The defect of the identity, written into `out`.

- **Errors:**

  - `InvalidInput`: An input has the wrong length or is not finite, or `out` is too short. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.

- **Example:**

```rust
use ricemath_algebras::Signature;
use ricemath_algebras::division::moufang_middle;
let e1 = [0_i64, 1, 0, 0, 0, 0, 0, 0];
let e2 = [0_i64, 0, 1, 0, 0, 0, 0, 0];
let e4 = [0_i64, 0, 0, 0, 1, 0, 0, 0];
let mut d = [0_i64; 8];
moufang_middle(&Signature::OCTONION, &e1, &e2, &e4, &mut d)?;
println!("{d:?}");
Ok(())
```

Result:

```text
[0, 0, 0, 0, 0, 0, 0, 0]
```

- **Method:** Computes both sides of the middle Moufang identity with `mul` and subtracts them.

### `moufang_right`

- **In plain words:** Measures how far three elements are from the right Moufang law. The result is zero in an octonion algebra.

- **Call:**

```rust
pub fn moufang_right<S: Scalar>(
    sig: &Signature,
    x: &[S],
    y: &[S],
    z: &[S],
    out: &mut [S],
) -> Result<(), Error>
```

  The function is in the module `division` (`ricemath_algebras::division::moufang_right`). Here `S` is `i64`, `f32` or `f64`.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `x`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `y`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `z`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `out`: type `&mut [S]`; unit 1 (no unit). Room for the answer. Limits: At least n values.

- **Result:** type `Result<(), Error>`, unit 1 (no unit). The defect of the identity, written into `out`.

- **Errors:**

  - `InvalidInput`: An input has the wrong length or is not finite, or `out` is too short. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.

- **Example:**

```rust
use ricemath_algebras::Signature;
use ricemath_algebras::division::moufang_right;
let e1 = [0_i64, 1, 0, 0, 0, 0, 0, 0];
let e2 = [0_i64, 0, 1, 0, 0, 0, 0, 0];
let e4 = [0_i64, 0, 0, 0, 1, 0, 0, 0];
let mut d = [0_i64; 8];
moufang_right(&Signature::OCTONION, &e1, &e2, &e4, &mut d)?;
println!("{d:?}");
Ok(())
```

Result:

```text
[0, 0, 0, 0, 0, 0, 0, 0]
```

- **Method:** Computes both sides of the right Moufang identity with `mul` and subtracts them.

### `dual_asin`

- **In plain words:** Gives the inverse sine of a dual number and its exact slope. You need it to get the slope of a function that uses this function.

- **Call:**

```rust
pub fn dual_asin<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
```

  The function is in the module `dual` (`ricemath_algebras::dual::dual_asin`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `x`: type `&[T; 2]`; unit 1 (no unit). A dual number `[a, b]`: the value `a` and the slope `b`. Limits: Finite. `abs(a) < 1`.

- **Result:** type `Result<[T; 2], Error>`, unit 1 (no unit). The dual number `[f(a), b f'(a)]`.

- **Errors:**

  - `InvalidInput`: `a` or `b` is not finite. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: `a` is outside the domain, `abs(a) < 1`. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::dual::dual_asin;
let r = dual_asin(&[0.5_f64, 1.0])?;
println!("{r:?}");
Ok(())
```

Result:

```text
[0.5235987755982989, 1.1547005383792517]
```

- **Method:** Uses the formula `b / sqrt(1 - a^2)` for the slope part.

### `dual_acos`

- **In plain words:** Gives the inverse cosine of a dual number and its exact slope. You need it to get the slope of a function that uses this function.

- **Call:**

```rust
pub fn dual_acos<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
```

  The function is in the module `dual` (`ricemath_algebras::dual::dual_acos`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `x`: type `&[T; 2]`; unit 1 (no unit). A dual number `[a, b]`: the value `a` and the slope `b`. Limits: Finite. `abs(a) < 1`.

- **Result:** type `Result<[T; 2], Error>`, unit 1 (no unit). The dual number `[f(a), b f'(a)]`.

- **Errors:**

  - `InvalidInput`: `a` or `b` is not finite. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: `a` is outside the domain, `abs(a) < 1`. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::dual::dual_acos;
let r = dual_acos(&[0.5_f64, 1.0])?;
println!("{r:?}");
Ok(())
```

Result:

```text
[1.0471975511965976, -1.1547005383792517]
```

- **Method:** Uses the formula `-b / sqrt(1 - a^2)` for the slope part.

### `dual_asinh`

- **In plain words:** Gives the inverse hyperbolic sine of a dual number and its exact slope. You need it to get the slope of a function that uses this function.

- **Call:**

```rust
pub fn dual_asinh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
```

  The function is in the module `dual` (`ricemath_algebras::dual::dual_asinh`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `x`: type `&[T; 2]`; unit 1 (no unit). A dual number `[a, b]`: the value `a` and the slope `b`. Limits: Finite.

- **Result:** type `Result<[T; 2], Error>`, unit 1 (no unit). The dual number `[f(a), b f'(a)]`.

- **Errors:**

  - `InvalidInput`: `a` or `b` is not finite. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: `a` is outside the domain, any finite `a`. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::dual::dual_asinh;
let r = dual_asinh(&[0.5_f64, 1.0])?;
println!("{r:?}");
Ok(())
```

Result:

```text
[0.48121182505960347, 0.8944271909999159]
```

- **Method:** Uses the formula `b / sqrt(a^2 + 1)` for the slope part.

### `dual_acosh`

- **In plain words:** Gives the inverse hyperbolic cosine of a dual number and its exact slope. You need it to get the slope of a function that uses this function.

- **Call:**

```rust
pub fn dual_acosh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
```

  The function is in the module `dual` (`ricemath_algebras::dual::dual_acosh`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `x`: type `&[T; 2]`; unit 1 (no unit). A dual number `[a, b]`: the value `a` and the slope `b`. Limits: Finite. `a > 1`.

- **Result:** type `Result<[T; 2], Error>`, unit 1 (no unit). The dual number `[f(a), b f'(a)]`.

- **Errors:**

  - `InvalidInput`: `a` or `b` is not finite. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: `a` is outside the domain, `a > 1`. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::dual::dual_acosh;
let r = dual_acosh(&[2.0_f64, 1.0])?;
println!("{r:?}");
Ok(())
```

Result:

```text
[1.3169578969248166, 0.5773502691896258]
```

- **Method:** Uses the formula `b / sqrt(a^2 - 1)` for the slope part.

### `dual_atanh`

- **In plain words:** Gives the inverse hyperbolic tangent of a dual number and its exact slope. You need it to get the slope of a function that uses this function.

- **Call:**

```rust
pub fn dual_atanh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
```

  The function is in the module `dual` (`ricemath_algebras::dual::dual_atanh`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `x`: type `&[T; 2]`; unit 1 (no unit). A dual number `[a, b]`: the value `a` and the slope `b`. Limits: Finite. `abs(a) < 1`.

- **Result:** type `Result<[T; 2], Error>`, unit 1 (no unit). The dual number `[f(a), b f'(a)]`.

- **Errors:**

  - `InvalidInput`: `a` or `b` is not finite. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: `a` is outside the domain, `abs(a) < 1`. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::dual::dual_atanh;
let r = dual_atanh(&[0.5_f64, 1.0])?;
println!("{r:?}");
Ok(())
```

Result:

```text
[0.5493061443340548, 1.3333333333333333]
```

- **Method:** Uses the formula `b / (1 - a^2)` for the slope part.

### `dual_exp_m1`

- **In plain words:** Gives the exponential minus one of a dual number and its exact slope. You need it to get the slope of a function that uses this function.

- **Call:**

```rust
pub fn dual_exp_m1<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
```

  The function is in the module `dual` (`ricemath_algebras::dual::dual_exp_m1`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `x`: type `&[T; 2]`; unit 1 (no unit). A dual number `[a, b]`: the value `a` and the slope `b`. Limits: Finite.

- **Result:** type `Result<[T; 2], Error>`, unit 1 (no unit). The dual number `[f(a), b f'(a)]`.

- **Errors:**

  - `InvalidInput`: `a` or `b` is not finite. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: `a` is outside the domain, any finite `a`. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::dual::dual_exp_m1;
let r = dual_exp_m1(&[0.5_f64, 1.0])?;
println!("{r:?}");
Ok(())
```

Result:

```text
[0.6487212707001282, 1.6487212707001282]
```

- **Method:** Uses the formula `b exp(a)` for the slope part.

### `dual_ln_1p`

- **In plain words:** Gives the logarithm of one plus the input of a dual number and its exact slope. You need it to get the slope of a function that uses this function.

- **Call:**

```rust
pub fn dual_ln_1p<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
```

  The function is in the module `dual` (`ricemath_algebras::dual::dual_ln_1p`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `x`: type `&[T; 2]`; unit 1 (no unit). A dual number `[a, b]`: the value `a` and the slope `b`. Limits: Finite. `a > -1`.

- **Result:** type `Result<[T; 2], Error>`, unit 1 (no unit). The dual number `[f(a), b f'(a)]`.

- **Errors:**

  - `InvalidInput`: `a` or `b` is not finite. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: `a` is outside the domain, `a > -1`. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::dual::dual_ln_1p;
let r = dual_ln_1p(&[0.5_f64, 1.0])?;
println!("{r:?}");
Ok(())
```

Result:

```text
[0.4054651081081644, 0.6666666666666666]
```

- **Method:** Uses the formula `b / (1 + a)` for the slope part.

### `sin`

- **In plain words:** Gives the sine of an element of any algebra. You need it when the argument is not a plain number.

- **Call:**

```rust
pub fn sin<T: Float>(
    sig: &Signature,
    a: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

  The function is in the module `exp_log` (`ricemath_algebras::exp_log::sin`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `a`: type `&[T]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `out`: type `&mut [T]`; unit 1 (no unit). Room for the answer. Limits: At least n values.

- **Result:** type `Result<(), Error>`, unit 1 (no unit). The sine, written into `out`.

- **Errors:**

  - `InvalidInput`: An input has the wrong length or is not finite, or `out` is too short. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.

- **Example:**

```rust
use ricemath_algebras::Signature;
use ricemath_algebras::exp_log::sin;
let mut r = [0.0_f64; 2];
sin(&Signature::COMPLEX, &[0.5, 0.25], &mut r)?;
println!("{r:?}");
Ok(())
```

Result:

```text
[0.494485780933195, 0.22168816414957482]
```

- **Method:** Splits the element into its real and other parts and uses the sine formulas with the size of the other parts.

### `cos`

- **In plain words:** Gives the cosine of an element of any algebra. You need it when the argument is not a plain number.

- **Call:**

```rust
pub fn cos<T: Float>(
    sig: &Signature,
    a: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

  The function is in the module `exp_log` (`ricemath_algebras::exp_log::cos`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `a`: type `&[T]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `out`: type `&mut [T]`; unit 1 (no unit). Room for the answer. Limits: At least n values.

- **Result:** type `Result<(), Error>`, unit 1 (no unit). The cosine, written into `out`.

- **Errors:**

  - `InvalidInput`: An input has the wrong length or is not finite, or `out` is too short. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.

- **Example:**

```rust
use ricemath_algebras::Signature;
use ricemath_algebras::exp_log::cos;
let mut r = [0.0_f64; 2];
cos(&Signature::COMPLEX, &[0.5, 0.25], &mut r)?;
println!("{r:?}");
Ok(())
```

Result:

```text
[0.9051501505596068, -0.12110879604381165]
```

- **Method:** Splits the element into its real and other parts and uses the cosine formulas with the size of the other parts.

### `sinh`

- **In plain words:** Gives the hyperbolic sine of an element of any algebra. You need it when the argument is not a plain number.

- **Call:**

```rust
pub fn sinh<T: Float>(
    sig: &Signature,
    a: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

  The function is in the module `exp_log` (`ricemath_algebras::exp_log::sinh`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `a`: type `&[T]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `out`: type `&mut [T]`; unit 1 (no unit). Room for the answer. Limits: At least n values.

- **Result:** type `Result<(), Error>`, unit 1 (no unit). The hyperbolic sine, written into `out`.

- **Errors:**

  - `InvalidInput`: An input has the wrong length or is not finite, or `out` is too short. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.

- **Example:**

```rust
use ricemath_algebras::Signature;
use ricemath_algebras::exp_log::sinh;
let mut r = [0.0_f64; 2];
sinh(&Signature::COMPLEX, &[0.5, 0.25], &mut r)?;
println!("{r:?}");
Ok(())
```

Result:

```text
[0.504895714387995, 0.2789791283502615]
```

- **Method:** Splits the element into its real and other parts and uses the hyperbolic sine formulas with the size of the other parts.

### `cosh`

- **In plain words:** Gives the hyperbolic cosine of an element of any algebra. You need it when the argument is not a plain number.

- **Call:**

```rust
pub fn cosh<T: Float>(
    sig: &Signature,
    a: &[T],
    out: &mut [T],
) -> Result<(), Error>
```

  The function is in the module `exp_log` (`ricemath_algebras::exp_log::cosh`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `a`: type `&[T]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `out`: type `&mut [T]`; unit 1 (no unit). Room for the answer. Limits: At least n values.

- **Result:** type `Result<(), Error>`, unit 1 (no unit). The hyperbolic cosine, written into `out`.

- **Errors:**

  - `InvalidInput`: An input has the wrong length or is not finite, or `out` is too short. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.

- **Example:**

```rust
use ricemath_algebras::Signature;
use ricemath_algebras::exp_log::cosh;
let mut r = [0.0_f64; 2];
cosh(&Signature::COMPLEX, &[0.5, 0.25], &mut r)?;
println!("{r:?}");
Ok(())
```

Result:

```text
[1.0925708047319176, 0.12892104172809826]
```

- **Method:** Splits the element into its real and other parts and uses the hyperbolic cosine formulas with the size of the other parts.

### `split_sqrt`

- **In plain words:** Gives the square root of a split-complex number. You need it to halve a boost.

- **Call:**

```rust
pub fn split_sqrt<T: Float>(z: &[T; 2]) -> Result<[T; 2], Error>
```

  The function is in the module `split_complex` (`ricemath_algebras::split_complex::split_sqrt`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `z`: type `&[T; 2]`; unit 1 (no unit). A split-complex number `[z0, z1]`. Limits: Finite. `z0 >= abs(z1)`.

- **Result:** type `Result<[T; 2], Error>`, unit 1 (no unit). The square root `[s0, s1]`.

- **Errors:**

  - `InvalidInput`: An input is not finite. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: `z0 < abs(z1)`, so no principal root exists. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::split_complex::split_sqrt;
let r = split_sqrt(&[4.0_f64, 0.0])?;
println!("{r:?}");
Ok(())
```

Result:

```text
[2.0, 0.0]
```

- **Method:** Uses the null coordinates, where the square root is component by component.

### `split_sin`

- **In plain words:** Gives the sine of a split-complex number.

- **Call:**

```rust
pub fn split_sin<T: Float>(z: &[T; 2]) -> Result<[T; 2], Error>
```

  The function is in the module `split_complex` (`ricemath_algebras::split_complex::split_sin`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `z`: type `&[T; 2]`; unit 1 (no unit). A split-complex number `[z0, z1]`. Limits: Finite.

- **Result:** type `Result<[T; 2], Error>`, unit 1 (no unit). The sine `[s0, s1]`.

- **Errors:**

  - `InvalidInput`: An input is not finite. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::split_complex::split_sin;
let r = split_sin(&[0.5_f64, 0.25])?;
println!("{r:?}");
Ok(())
```

Result:

```text
[0.46452135963892854, 0.21711740038440563]
```

- **Method:** Uses the addition formula for the sine with the hyperbolic functions.

### `split_cos`

- **In plain words:** Gives the cosine of a split-complex number.

- **Call:**

```rust
pub fn split_cos<T: Float>(z: &[T; 2]) -> Result<[T; 2], Error>
```

  The function is in the module `split_complex` (`ricemath_algebras::split_complex::split_cos`). Here `T` is `f32` or `f64`.

- **Inputs:**

- `z`: type `&[T; 2]`; unit 1 (no unit). A split-complex number `[z0, z1]`. Limits: Finite.

- **Result:** type `Result<[T; 2], Error>`, unit 1 (no unit). The cosine `[c0, c1]`.

- **Errors:**

  - `InvalidInput`: An input is not finite. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.
  - `NoValue`: a step gives no finite number. Correct it: Change the input so that a finite answer exists. See the limits in Inputs.

- **Example:**

```rust
use ricemath_algebras::split_complex::split_cos;
let r = split_cos(&[0.5_f64, 0.25])?;
println!("{r:?}");
Ok(())
```

Result:

```text
[0.8503006452922328, -0.11861177641841196]
```

- **Method:** Uses the addition formula for the cosine with the hyperbolic functions.

### `two_term_zero_divisors`

- **In plain words:** Lists the pairs of two-term elements whose product is zero. A zero divisor is a non-zero element that makes zero when you multiply it by another non-zero element.

- **Call:**

```rust
pub fn two_term_zero_divisors(
    sig: &Signature,
    out: &mut [[i8; 6]],
) -> usize
```

  The function is in the module `matrix` (`ricemath_algebras::matrix::two_term_zero_divisors`). The function has no number type.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `out`: type `&mut [[i8; 6]]`; unit none. Room for the pairs. Limits: Any length.

- **Result:** type `usize`, unit 1 (no unit). The count of pairs. It writes the pairs that fit into `out`.

- **Errors:**

  - This function gives no error. It returns 0 when the signature has no such pair.

- **Example:**

```rust
use ricemath_algebras::Signature;
use ricemath_algebras::matrix::two_term_zero_divisors;
let mut pairs = [[0_i8; 6]; 4];
let count = two_term_zero_divisors(&Signature::SEDENION, &mut pairs);
println!("{count} {:?}", pairs.first());
Ok(())
```

Result:

```text
336 Some([1, 10, 1, 4, 15, -1])
```

- **Method:** Tests all ordered pairs of two-term combinations of basis blocks.

### `is_zero_divisor_pair`

- **In plain words:** Tells you whether two non-zero elements multiply to zero.

- **Call:**

```rust
pub fn is_zero_divisor_pair<S: Scalar>(
    sig: &Signature,
    a: &[S],
    b: &[S],
) -> Result<bool, Error>
```

  The function is in the module `matrix` (`ricemath_algebras::matrix::is_zero_divisor_pair`). Here `S` is `i64`, `f32` or `f64`.

- **Inputs:**

- `sig`: type `&Signature`; unit none. The algebra. Limits: 0 to 6 doublings. n = `sig.dim()` is 1 to 64.
- `a`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.
- `b`: type `&[S]`; unit 1 (no unit). An element. Limits: Exactly n finite numbers.

- **Result:** type `Result<bool, Error>`, unit 1 (no unit). `true` when both elements are non-zero and their product is zero.

- **Errors:**

  - `InvalidInput`: An input has the wrong length or is not finite, or `out` is too short. Correct it: Give slices of the right length, finite numbers and an `out` that is long enough.

- **Example:**

```rust
use ricemath_algebras::Signature;
use ricemath_algebras::matrix::is_zero_divisor_pair;
let mut a = [0_i64; 16];
let mut b = [0_i64; 16];
a[1] = 1;
a[10] = 1;
b[4] = 1;
b[15] = -1;
println!("{}", is_zero_divisor_pair(&Signature::SEDENION, &a, &b)?);
Ok(())
```

Result:

```text
true
```

- **Method:** Multiplies the two elements with `mul` and tests each coefficient for zero.

### `zero_divisor_quartic`

- **In plain words:** Computes the quartic that vanishes on sedenion zero divisors.
- **Call:** `zero_divisor_quartic<S: ExactScalar>(v: &[S]) -> Result<S, Error>` in `ricemath_algebras::zero_divisors`.
- **Inputs:** The standard sedenion v has 16 coefficients. Exact types are `i64`, `Fraction` and `Surd`; float types are `f32` and `f64`, with finite inputs.
- **Result:** An exact scalar. For a nonzero input, a zero result means it is a zero divisor.
- **Errors:** `InvalidInput` for wrong lengths, nonfinite floats or an output that is too short. Exact arithmetic and interval arithmetic return `NoValue` on overflow.
- **Example:** `zero_divisor_quartic(&[0_i64; 16])?` gives `0`. Import the function from `ricemath_algebras::zero_divisors`.
- **Method:** Uses the squared norm and the lengths and dot product of the imaginary octonion halves.

### `left_determinant`

- **In plain words:** Computes the determinant of left multiplication by a sedenion.
- **Call:** `left_determinant<S: ExactScalar>(v: &[S]) -> Result<S, Error>` in `ricemath_algebras::zero_divisors`.
- **Inputs:** The standard sedenion v has 16 coefficients. Exact types are `i64`, `Fraction` and `Surd`; float types are `f32` and `f64`, with finite inputs.
- **Result:** An exact scalar. A zero result means the multiplication matrix has a kernel.
- **Errors:** `InvalidInput` for wrong lengths, nonfinite floats or an output that is too short. Exact arithmetic and interval arithmetic return `NoValue` on overflow.
- **Example:** `left_determinant(&[0_i64; 16])?` gives `0`. Import the function from `ricemath_algebras::zero_divisors`.
- **Method:** Computes the fourth power of the squared norm times the square of the quartic.

### `is_zero_divisor`

- **In plain words:** Tests exactly whether a nonzero sedenion has a nonzero factor with product zero.
- **Call:** `is_zero_divisor<S: ExactScalar>(v: &[S]) -> Result<bool, Error>` in `ricemath_algebras::zero_divisors`.
- **Inputs:** The standard sedenion v has 16 coefficients. Exact types are `i64`, `Fraction` and `Surd`; float types are `f32` and `f64`, with finite inputs.
- **Result:** A boolean. The zero element gives false.
- **Errors:** `InvalidInput` for wrong lengths, nonfinite floats or an output that is too short. Exact arithmetic and interval arithmetic return `NoValue` on overflow.
- **Example:** `is_zero_divisor(&[0_i64; 16])?` gives `false`. Import the function from `ricemath_algebras::zero_divisors`.
- **Method:** Tests that the input is nonzero and the quartic is zero.

### `is_zero_divisor_float`

- **In plain words:** Tests a float sedenion with bounds for rounding.
- **Call:** `is_zero_divisor_float<T: Float>(v: &[T]) -> Result<ZeroDivisorTest, Error>` in `ricemath_algebras::zero_divisors`.
- **Inputs:** The standard sedenion v has 16 coefficients. Exact types are `i64`, `Fraction` and `Surd`; float types are `f32` and `f64`, with finite inputs.
- **Result:** `Yes`, `No` or `Unknown`. Unknown means the bound contains zero and is wider than a point.
- **Errors:** `InvalidInput` for wrong lengths, nonfinite floats or an output that is too short. Exact arithmetic and interval arithmetic return `NoValue` on overflow.
- **Example:** `is_zero_divisor_float(&[0.0_f64; 16])?` gives `ZeroDivisorTest::No`. Import the function from `ricemath_algebras::zero_divisors`.
- **Method:** Evaluates the quartic with intervals.

### `annihilator`

- **In plain words:** Finds an exact basis of elements whose product with the input is zero.
- **Call:** `annihilator<S: ExactScalar>(v: &[S], out: &mut [[S; 16]]) -> Result<usize, Error>` in `ricemath_algebras::zero_divisors`.
- **Inputs:** The standard sedenion v has 16 coefficients. Exact types are `i64`, `Fraction` and `Surd`; float types are `f32` and `f64`, with finite inputs. The output needs room for the returned basis; reserve 16 vectors to cover the zero input.
- **Result:** The number of basis vectors written to out. The count is four for nonzero zero divisors, zero for other nonzero inputs, and 16 for zero.
- **Errors:** `InvalidInput` for wrong lengths, nonfinite floats or an output that is too short. Exact arithmetic and interval arithmetic return `NoValue` on overflow.
- **Example:** With `out = [[0_i64; 16]; 16]`, `annihilator(&[0_i64; 16], &mut out)?` gives `16`. Import the function from `ricemath_algebras::zero_divisors`.
- **Method:** Finds the kernel of the left multiplication matrix with exact elimination.

### `annihilator_float`

- **In plain words:** Finds an orthonormal basis of elements whose product with the input is zero.
- **Call:** `annihilator_float<T: Float>(v: &[T], out: &mut [[T; 16]]) -> Result<usize, Error>` in `ricemath_algebras::zero_divisors`.
- **Inputs:** The standard sedenion v has 16 coefficients. Exact types are `i64`, `Fraction` and `Surd`; float types are `f32` and `f64`, with finite inputs. The output needs room for the returned basis; reserve 16 vectors to cover the zero input.
- **Result:** The number of basis vectors written to out. The matrix rank uses a tolerance of 1024 times machine epsilon times the input length in the Euclidean norm.
- **Errors:** `InvalidInput` for wrong lengths, nonfinite floats or an output that is too short. Exact arithmetic and interval arithmetic return `NoValue` on overflow.
- **Example:** With `out = [[0.0_f64; 16]; 16]`, `annihilator_float(&[0.0_f64; 16], &mut out)?` gives `16`. Import the function from `ricemath_algebras::zero_divisors`.
- **Method:** Uses Gram-Schmidt with two passes to find the kernel.

### `zero_divisor_planes`

- **In plain words:** Lists the 42 coordinate planes of two-term sedenion zero divisors.
- **Call:** `zero_divisor_planes() -> [[u8; 2]; 42]` in `ricemath_algebras::zero_divisors`.
- **Inputs:** None.
- **Result:** 42 pairs of basis indices. Each pair holds both signs of the two-term case, in the order of two_term_zero_divisors.
- **Errors:** None.
- **Example:** `zero_divisor_planes().len()` gives `42`. Import the function from `ricemath_algebras::zero_divisors`.
- **Method:** Tests the two signs of each coordinate pair with the exact quartic.

Forms in `uncertain` take independent measured coefficients and return each result
coefficient with its standard deviation. Result coefficients can be correlated.

| Form | Plain function |
|---|---|
| `conj_u` | `conj` |
| `dual_tan_u` | `dual_tan` |
| `dual_tanh_u` | `dual_tanh` |
| `conj_large_u` | `conj_large` |
| `norm_large_u` | `norm_large` |
| `dual_acos_u` | `dual_acos` |
| `dual_acosh_u` | `dual_acosh` |
| `dual_asin_u` | `dual_asin` |
| `dual_asinh_u` | `dual_asinh` |
| `dual_atan_u` | `dual_atan` |
| `dual_atanh_u` | `dual_atanh` |
| `dual_cos_u` | `dual_cos` |
| `dual_cosh_u` | `dual_cosh` |
| `dual_exp_m1_u` | `dual_exp_m1` |
| `dual_ln_1p_u` | `dual_ln_1p` |
| `dual_sin_u` | `dual_sin` |
| `dual_sinh_u` | `dual_sinh` |
| `dual_sqrt_u` | `dual_sqrt` |

## Errors

`Error` is a non-exhaustive enum with two variants:

- `InvalidInput { name, reason }`: an invalid signature, basis index, element length, output capacity, or float input that is not finite. A negative `rho` in `split_from_polar` also gives this variant. The functions check inputs in argument order.
- `NoValue { reason }`: an integer overflow, a result that is not finite, or an operation outside its mathematical domain. Examples are a zero-norm inverse, a split polar form outside the right sector, and `dual_sqrt` or `dual_powf` with a real part that is not positive.

`Error` implements `Display` and `core::error::Error`.

- For `ln`, zero and negative real elements have no value. With a negative vector norm, the real part must be larger than the vector magnitude. With a zero vector norm, the real part must be positive. `powf` has the same limits.
- Checked arithmetic can reject an intermediate value that overflows, even if a different order of operations would fit.
- After an error, do not use the contents of the output.

## Number types

For each function with real inputs, `name` takes `f64`. Where listed, `name_f32` takes `f32` and rounds once after its calculation; a function marked `native` accepts `f32` directly through `name`. `name_u` takes measured numbers, and `name_ratio` takes integers and exact ratios when those forms are listed. A ratio result is exact when the `ratio` column says `exact`; otherwise each ratio is converted once to `f64`. An integer that `f64` cannot represent exactly, such as `9_007_199_254_740_993_i64`, is an error instead of being rounded. The complete list is in `docs/number-forms.tsv`.

For example, `split_from_polar(3.0_f64, 0.0_f64)` gives `[3.0, 0.0]`; `split_from_polar(3.0_f32, 0.0_f32)` gives `[3.0, 0.0]`; `norm_u` on `[3.0]` with standard deviation `[0.0]` gives `9.0`; and `split_from_polar_ratio(3_i32, 0_i32)` gives `[3.0, 0.0]`.

## Accuracy

The authors compared each function with an independent calculation. [The validation report](https://github.com/ricemath/ricemath-algebras/blob/main/docs/validation-report.json) covers all 55 functions.

- It replays 1,453 exact rows (1,249 equal to the reference, 204 expected errors), 1,244 `f32` rows and 1,255 `f64` rows (313 expected errors each).
- The reference uses exact rational arithmetic and mpmath at 60 digits. A second check uses independent basis rules, identities and 90-digit methods. 70 exact rows also have values from sympy or Python complex numbers.
- Tests in Rust also check algebra identities.
- Float components must satisfy `abs(result - reference) <= k * epsilon * scale`. The report gives each row its own factor `k` and its own `scale`.
- The largest errors are 1.279 (`f32`) and 1.898 (`f64`) in units of `epsilon * scale`.
- These numbers are not fractions of the allowed bound and not guarantees for all inputs. They are measurements on the test rows.
- The tables in [docs/function-accuracy.md](https://github.com/ricemath/ricemath-algebras/blob/main/docs/function-accuracy.md) give the numbers for each function.

## Sources

The [bibliography](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/bibliography.md) names the source of each function.
- The code is new. It follows the mathematics of the Cayley-Dickson construction.
- Reference values for the tests come from mpmath, numpy, scipy and sympy. The library does not use them.
- The books and papers that the specs cite are listed in [PROVENANCE.md](https://github.com/ricemath/ricemath-algebras/blob/main/PROVENANCE.md). That page has a "Read" column: it says which source text the authors read. Where it says `none`, nobody read that source for this crate.
- The authors did not read the code of GPL or LGPL libraries, of Numerical Recipes, or of `nalgebra`, `quaternion`, `num-dual` or `clifford`.

## Release notes

- **Rust 0.1.2 (2026-12-14):** new pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- **Rust 0.1.1 (2026-12-08):** the README of the crate is now written for users: what the crate does, how to install it and an example.
- **Rust 0.1.0 (2026-12-07):** first release of the crate `ricemath-algebras` on crates.io. It has 36 functions at the crate root: products and norms, algebra tests, division, exponentials, split-complex numbers, split quaternions, dual numbers, matrices and the seven-dimensional cross product. The crate has no allocation and no unsafe code. It works with `no_std`. `libm` is the only dependency.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-algebras/blob/main/CHANGELOG.md).

## Help

Quaternion rotations and their small-angle covariance are available in `rotation`; see [the rotation guide](docs/rotation.md).

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-algebras/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

# ricemath-algebras

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#vb)

This library does arithmetic with numbers that have more than one part. A complex number has two parts. A quaternion has four. You use such numbers to describe turns in space, motion in space-time and slopes of curves. A game maker uses quaternions to turn a 3D model without a flip. A physicist uses split-complex numbers to add speeds that are near the speed of light. A programmer uses dual numbers to get the exact slope of a formula. The library gives you the product, the inverse, the exponential and more for all these numbers. For example, you can multiply two turns and get one turn that does both.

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

- The newest release is 0.1.1.
- It needs Rust 1.85 or later (edition 2024).
- It works on every platform that Rust supports. It has no operating system code.
- For `no_std`, add `default-features = false` to the dependency.
- Import line: `use ricemath_algebras::{Signature, mul, norm};`. Functions that are not at the crate root have a module path, for example `ricemath_algebras::dual::dual_asin`.

### Other languages

The same functions exist in other languages. Each page has its own install steps.

- Python: PyPI package `pyrmathalgebras`, release 0.1.1. See [docs/python.md](https://github.com/ricemath/ricemath-algebras/blob/main/docs/python.md).
- JavaScript and TypeScript: npm package `@ricemath/algebras`, release 0.1.1 (Node 22 or later). See [docs/wasm.md](https://github.com/ricemath/ricemath-algebras/blob/main/docs/wasm.md).
- Go: no release yet, so `go get` does not work yet. Build it from a checkout with `cd go` and `go build ./...`. See [docs/go.md](https://github.com/ricemath/ricemath-algebras/blob/main/docs/go.md).
- C: in this repository, in no package registry. Build it from a checkout. See [docs/c-api.md](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md).
- Perl: in this repository, in no package registry. Build it from a checkout. See [docs/perl.md](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md).
- MATLAB and Octave: in this repository, in no package registry. Build it from a checkout. See [docs/matlab.md](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md).
- Excel: in this repository, in no package registry. Build it from a checkout. See [docs/excel.md](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) and [docs/excel-xll.md](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel-xll.md).

## Quick start

This program multiplies two quaternion units and finds the norm of the product. It also shows that a split-complex number can have norm 0:

```rust
use ricemath_algebras::{Signature, mul, norm};

fn main() -> Result<(), ricemath_algebras::Error> {
    let sig = Signature::QUATERNION;
    let i = [0_i64, 1, 0, 0];
    let j = [0_i64, 0, 1, 0];
    let mut product = [0_i64; 4];
    mul(&sig, &i, &j, &mut product)?; // i j = k
    println!("i j = {product:?}");
    println!("norm = {}", norm(&sig, &product)?);
    // A split-complex number can have norm 0 and not be zero.
    println!("null element norm = {}", norm(&Signature::SPLIT_COMPLEX, &[1_i64, 1])?);
    Ok(())
}
```

It prints:

```text
i j = [0, 0, 0, 1]
norm = 1
null element norm = 0
```

This program gives an error. The element has 3 parts, but a quaternion needs 4:

```rust
use ricemath_algebras::{Signature, norm};

fn main() {
    let sig = Signature::QUATERNION;
    let too_short = [1_i64, 2, 3]; // A quaternion has 4 parts.
    match norm(&sig, &too_short) {
        Ok(value) => println!("norm = {value}"),
        Err(error) => println!("error: {error}"),
    }
}
```

It prints:

```text
error: invalid input a: the length must be the dimension of the signature
```

## Functions

The crate has 55 public functions. The first 36 are at the crate root. The other 19 have a module path in their section.

- `sig` selects the algebra. An element has `n = sig.dim()` coefficients in basis order. The real coefficient is first.
- Functions with an `out` argument write the result there. They return `Result<(), Error>`.
- Other numeric functions return `Result<value, Error>`.
- The five property predicates take only `sig`. They return `bool` directly.
- `n = sig.dim()` is at most 64, with at most six gammas in {-1, 0, 1}.
- Element slices have n coefficients. Element outputs hold at least n values.
- Float inputs must be finite.
- Dual functions return `[f(a), b f'(a)]`. Their real domains also apply (`tan` excludes poles).
- The logarithm domain excludes zero and negative reals. Let `q = N(v)` and `t = sqrt(abs(q))`. Then `ln` requires `r > t` for q < 0 and `r > 0` for q = 0.

Guides for common tasks:

- [Multiply Cayley-Dickson elements and compute norms](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/cayley-dickson-products-and-norms.md).
- [Check commutativity, associativity and other algebra properties](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/check-algebra-properties.md).
- [Compute inverses, quotients, commutators and associators](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/algebra-inverses-and-quotients.md).
- [Compute exponentials, principal logarithms and real powers](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/algebra-exponentials-logarithms-and-powers.md).
- [Convert split-complex numbers to polar and null coordinates](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/split-complex-polar-and-null-coordinates.md).
- [Convert split-quaternions (coquaternions) to real matrices](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/split-quaternion-matrix-form.md).
- [Compute forward-mode derivatives with dual numbers](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/dual-number-derivatives.md).
- [Build multiplication matrices and a seven-dimensional cross product](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/multiplication-matrices-and-seven-dimensional-cross-product.md).

Start at the [guide index and “Which function do I need?” map](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/index.md).

### Index

| Function | What it does |
|---|---|
| [`basis_product`](#basis_product) | Tells you what you get when you multiply two basic building blocks of an algebra. |
| [`mul`](#mul) | Multiplies two elements of the same algebra. |
| [`conj`](#conj) | Flips the sign of every part of an element except its real part. |
| [`norm`](#norm) | Tells you the squared size of an element. |
| [`inverse`](#inverse) | Tells you the element that undoes `a`, the same as 1 divided by `a`. |
| [`div_right`](#div_right) | Divides `a` by `b` when `b` stands on the right. |
| [`div_left`](#div_left) | Divides `a` by `b` when `b` stands on the left. |
| [`commutator`](#commutator) | Tells you how much the order of two elements changes their product. |
| [`associator`](#associator) | Tells you how much the grouping of three elements changes their product. |
| [`moufang_left`](#moufang_left) | Measures how far three elements are from the left Moufang rule. |
| [`moufang_right`](#moufang_right) | Measures how far three elements are from the right Moufang rule. |
| [`moufang_middle`](#moufang_middle) | Measures how far three elements are from the middle Moufang rule. |
| [`is_commutative`](#is_commutative) | Tells you if the order of a product never matters in this algebra. |
| [`is_associative`](#is_associative) | Tells you if the grouping of a product never matters in this algebra. |
| [`is_alternative`](#is_alternative) | Tells you if regrouping a product that repeats one element is safe in this algebra. |
| [`is_flexible`](#is_flexible) | Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra. |
| [`is_composition`](#is_composition) | Tells you if the size of a product always equals the product of the sizes in this algebra. |
| [`exp`](#exp) | Gives `e` raised to an element. |
| [`ln`](#ln) | Gives the natural logarithm of an element, the opposite of `exp`. |
| [`powf`](#powf) | Raises an element to a real power, such as 0.5 for a square root. |
| [`sin`](#sin) | Gives the sine of an element. |
| [`cos`](#cos) | Gives the cosine of an element. |
| [`sinh`](#sinh) | Gives the hyperbolic sine of an element. |
| [`cosh`](#cosh) | Gives the hyperbolic cosine of an element. |
| [`split_polar`](#split_polar) | Turns a split-complex number into a radius and a boost size (rapidity). |
| [`split_from_polar`](#split_from_polar) | Builds a split-complex number from a radius and a rapidity. |
| [`to_null_basis`](#to_null_basis) | Rewrites a split-complex number with two independent parts, one for each light-like direction. |
| [`from_null_basis`](#from_null_basis) | Turns the two light-like parts back into the usual two parts. |
| [`split_sqrt`](#split_sqrt) | Gives the square root of a split-complex number. |
| [`split_sin`](#split_sin) | Gives the sine of a split-complex number. |
| [`split_cos`](#split_cos) | Gives the cosine of a split-complex number. |
| [`split_quaternion_to_matrix`](#split_quaternion_to_matrix) | Writes a split quaternion as a 2 by 2 matrix. |
| [`split_quaternion_from_matrix`](#split_quaternion_from_matrix) | Reads a 2 by 2 matrix back as a split quaternion. |
| [`split_quaternion_kind`](#split_quaternion_kind) | Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic. |
| [`dual_sin`](#dual_sin) | Gives the sine of a number and its slope. |
| [`dual_cos`](#dual_cos) | Gives the cosine of a number and its slope. |
| [`dual_tan`](#dual_tan) | Gives the tangent of a number and its slope. |
| [`dual_sinh`](#dual_sinh) | Gives the hyperbolic sine of a number and its slope. |
| [`dual_cosh`](#dual_cosh) | Gives the hyperbolic cosine of a number and its slope. |
| [`dual_tanh`](#dual_tanh) | Gives the hyperbolic tangent of a number and its slope. |
| [`dual_atan`](#dual_atan) | Gives the angle whose tangent is the number, and its slope. |
| [`dual_sqrt`](#dual_sqrt) | Gives the square root of a number and its slope. |
| [`dual_powf`](#dual_powf) | Raises a positive number to a real power and gives its slope. |
| [`dual_asin`](#dual_asin) | Gives the inverse sine of a number and its slope. |
| [`dual_acos`](#dual_acos) | Gives the inverse cosine of a number and its slope. |
| [`dual_asinh`](#dual_asinh) | Gives the inverse hyperbolic sine of a number and its slope. |
| [`dual_acosh`](#dual_acosh) | Gives the inverse hyperbolic cosine of a number and its slope. |
| [`dual_atanh`](#dual_atanh) | Gives the inverse hyperbolic tangent of a number and its slope. |
| [`dual_exp_m1`](#dual_exp_m1) | Gives the exponential minus one of a number and its slope. |
| [`dual_ln_1p`](#dual_ln_1p) | Gives the logarithm of one plus the value of a number and its slope. |
| [`left_mul_matrix`](#left_mul_matrix) | Gives the matrix that multiplies by `a` on the left. |
| [`right_mul_matrix`](#right_mul_matrix) | Gives the matrix that multiplies by `a` on the right. |
| [`cross7`](#cross7) | Gives a vector at a right angle to two vectors in seven dimensions. |
| [`two_term_zero_divisors`](#two_term_zero_divisors) | Finds pairs of two-term elements whose product is zero. |
| [`is_zero_divisor_pair`](#is_zero_divisor_pair) | Tells you if two nonzero elements multiply to zero. |

**Products and norms**

### `basis_product`

- **In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.
- **Call:**

  ```rust,ignore
  pub fn basis_product(sig: &Signature, i: usize, j: usize) -> Result<(i8, usize), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `i` | `usize` | none | The number of a basic block. | From 0 up to `sig.dim() - 1`. |
  | `j` | `usize` | none | The number of a basic block. | From 0 up to `sig.dim() - 1`. |

- **Result:** `Result<(i8, usize), Error>`. The unit is 1 (none), except where the text says rad. A sign (+1 or -1, or 0 when the algebra has a zero square) and the number of the block that results.
  The first value is the sign: 1, -1 or 0. The second value is the number of the result block.
- **Errors:** The function can give `Error` in these cases: `i` or `j` is outside its range (`InvalidInput`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, basis_product};
  let (sign, index) = basis_product(&Signature::QUATERNION, 1, 2)?; // i j
  println!("sign = {sign}, index = {index}");
  Ok(())
  ```

  ```text
  sign = 1, index = 3
  ```

- **Method:** Follows the doubling rule block by block.
- **About `Signature`:** It picks the algebra. Use a named constant (`REAL`, `COMPLEX`, `QUATERNION`, `OCTONION`, `SEDENION`, `SPLIT_COMPLEX`, `DUAL`, `SPLIT_QUATERNION`, `SPLIT_OCTONION`) or make one with `Signature::new(&gammas)` or `Signature::standard(levels)`. It has no public field. `gammas()`, `levels()` and `dim()` read it. `MAX_LEVELS` is 6 and `MAX_DIM` is 64.
- **About `Error`:** It is a non-exhaustive enum. The variant `InvalidInput { name, reason }` has two fields: `name` is the input that failed and `reason` says why. The variant `NoValue { reason }` has one field, `reason`. Both print with `{}`.
- **Accuracy:** exact rows equal to the reference: 285. Largest `f64` error: no measurement. Largest `f32` error: no measurement. The unit is `epsilon * scale` (see Accuracy).

### `mul`

- **In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.
- **Call:** `S` is `i64`, `f32` or `f64`.

  ```rust,ignore
  pub fn mul<S: Scalar>(sig: &Signature, a: &[S], b: &[S], out: &mut [S]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `a` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `b` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `out` | `&mut [S]` | 1 (none) | Room for the answer. | At least n values, with n = `sig.dim()`. The function writes the first n. |

- **Result:** `Result<(), Error>`. The unit is 1 (none), except where the text says rad. The product, written into `out`.
- **Errors:** The function can give `Error` in these cases: an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a number gets too big for the type, or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, mul};
  let sig = Signature::QUATERNION;
  let i = [0_i64, 1, 0, 0];
  let j = [0_i64, 0, 1, 0];
  let mut out = [0_i64; 4];
  mul(&sig, &i, &j, &mut out)?;
  println!("{out:?}");
  Ok(())
  ```

  ```text
  [0, 0, 0, 1]
  ```

- **Method:** Applies the Cayley-Dickson doubling rule level by level.
- **Accuracy:** exact rows equal to the reference: 52. Largest `f64` error: 1.255 of at most 128. Largest `f32` error: 1.175 of at most 128. The unit is `epsilon * scale` (see Accuracy).

### `conj`

- **In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.
- **Call:** `S` is `i64`, `f32` or `f64`.

  ```rust,ignore
  pub fn conj<S: Scalar>(sig: &Signature, a: &[S], out: &mut [S]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `a` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `out` | `&mut [S]` | 1 (none) | Room for the answer. | At least n values, with n = `sig.dim()`. The function writes the first n. |

- **Result:** `Result<(), Error>`. The unit is 1 (none), except where the text says rad. The conjugate, written into `out`.
- **Errors:** The function can give `Error` in these cases: `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); an `i64` part is the smallest `i64` and cannot change sign (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, conj};
  let a = [1_i64, 2, 3, 4];
  let mut out = [0_i64; 4];
  conj(&Signature::QUATERNION, &a, &mut out)?;
  println!("{out:?}");
  Ok(())
  ```

  ```text
  [1, -2, -3, -4]
  ```

- **Method:** Negates every part except the first.
- **Accuracy:** exact rows equal to the reference: 52. Largest `f64` error: 0.000 of at most 16. Largest `f32` error: 0.000 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `norm`

- **In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.
- **Call:** `S` is `i64`, `f32` or `f64`.

  ```rust,ignore
  pub fn norm<S: Scalar>(sig: &Signature, a: &[S]) -> Result<S, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `a` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |

- **Result:** `Result<S, Error>`. The unit is 1 (none), except where the text says rad. One number, the norm of `a`.
- **Errors:** The function can give `Error` in these cases: `a` has the wrong length or holds NaN or infinity (`InvalidInput`); a square or a sum gets too big (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, norm};
  let a = [1_i64, 2, 3, 4];
  println!("{}", norm(&Signature::QUATERNION, &a)?);
  Ok(())
  ```

  ```text
  30
  ```

- **Method:** Adds each part squared, weighted by the signature.
- **Accuracy:** exact rows equal to the reference: 52. Largest `f64` error: 0.972 of at most 128. Largest `f32` error: 1.157 of at most 128. The unit is `epsilon * scale` (see Accuracy).

**Division and algebra tests**

### `inverse`

- **In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.
- **Call:** `T` is `f32` or `f64`.

  ```rust,ignore
  pub fn inverse<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `a` | `&[T]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `out` | `&mut [T]` | 1 (none) | Room for the answer. | At least n values, with n = `sig.dim()`. The function writes the first n. |

- **Result:** `Result<(), Error>`. The unit is 1 (none), except where the text says rad. The inverse, written into `out`.
- **Errors:** The function can give `Error` in these cases: an input is invalid or `out` is too short (`InvalidInput`); `a` is zero, its norm is zero, or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, inverse};
  let a = [1.0_f64, 2.0, 2.0, 4.0];
  let mut out = [0.0_f64; 4];
  inverse(&Signature::QUATERNION, &a, &mut out)?;
  println!("{out:?}");
  Ok(())
  ```

  ```text
  [0.04, -0.08, -0.08, -0.16]
  ```

- **Method:** Divides the conjugate by the norm.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.675 of at most 256. Largest `f32` error: 0.617 of at most 256. The unit is `epsilon * scale` (see Accuracy).

### `div_right`

- **In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.
- **Call:** `T` is `f32` or `f64`.

  ```rust,ignore
  pub fn div_right<T: Float>(sig: &Signature, a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `a` | `&[T]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `b` | `&[T]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `out` | `&mut [T]` | 1 (none) | Room for the answer. | At least n values, with n = `sig.dim()`. The function writes the first n. |

- **Result:** `Result<(), Error>`. The unit is 1 (none), except where the text says rad. The quotient, written into `out`.
- **Errors:** The function can give `Error` in these cases: an input is invalid or `out` is too short (`InvalidInput`); `b` has no inverse or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, div_right};
  let a = [1.0_f64, 2.0, 0.0, 0.0];
  let b = [0.0_f64, 1.0, 0.0, 0.0];
  let mut out = [0.0_f64; 4];
  div_right(&Signature::QUATERNION, &a, &b, &mut out)?;
  println!("{out:?}");
  Ok(())
  ```

  ```text
  [2.0, -1.0, 0.0, 0.0]
  ```

- **Method:** Multiplies `a` by the inverse of `b`.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.513 of at most 512. Largest `f32` error: 0.383 of at most 512. The unit is `epsilon * scale` (see Accuracy).

### `div_left`

- **In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.
- **Call:** `T` is `f32` or `f64`.

  ```rust,ignore
  pub fn div_left<T: Float>(sig: &Signature, a: &[T], b: &[T], out: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `a` | `&[T]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `b` | `&[T]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `out` | `&mut [T]` | 1 (none) | Room for the answer. | At least n values, with n = `sig.dim()`. The function writes the first n. |

- **Result:** `Result<(), Error>`. The unit is 1 (none), except where the text says rad. The quotient, written into `out`.
- **Errors:** The function can give `Error` in these cases: an input is invalid or `out` is too short (`InvalidInput`); `b` has no inverse or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, div_left};
  let a = [1.0_f64, 2.0, 0.0, 0.0];
  let b = [0.0_f64, 1.0, 0.0, 0.0];
  let mut out = [0.0_f64; 4];
  div_left(&Signature::QUATERNION, &a, &b, &mut out)?;
  println!("{out:?}");
  Ok(())
  ```

  ```text
  [2.0, -1.0, 0.0, 0.0]
  ```

- **Method:** Multiplies the inverse of `b` by `a`.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.513 of at most 512. Largest `f32` error: 0.377 of at most 512. The unit is `epsilon * scale` (see Accuracy).

### `commutator`

- **In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.
- **Call:** `S` is `i64`, `f32` or `f64`.

  ```rust,ignore
  pub fn commutator<S: Scalar>(sig: &Signature, a: &[S], b: &[S], out: &mut [S]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `a` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `b` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `out` | `&mut [S]` | 1 (none) | Room for the answer. | At least n values, with n = `sig.dim()`. The function writes the first n. |

- **Result:** `Result<(), Error>`. The unit is 1 (none), except where the text says rad. `a*b - b*a`, written into `out`.
- **Errors:** The function can give `Error` in these cases: an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a number gets too big for the type, or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, commutator};
  let i = [0_i64, 1, 0, 0];
  let j = [0_i64, 0, 1, 0];
  let mut out = [0_i64; 4];
  commutator(&Signature::QUATERNION, &i, &j, &mut out)?;
  println!("{out:?}");
  Ok(())
  ```

  ```text
  [0, 0, 0, 2]
  ```

- **Method:** Computes both products and subtracts.
- **Accuracy:** exact rows equal to the reference: 26. Largest `f64` error: 0.871 of at most 256. Largest `f32` error: 0.916 of at most 256. The unit is `epsilon * scale` (see Accuracy).

### `associator`

- **In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.
- **Call:** `S` is `i64`, `f32` or `f64`.

  ```rust,ignore
  pub fn associator<S: Scalar>(sig: &Signature, a: &[S], b: &[S], c: &[S], out: &mut [S]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `a` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `b` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `c` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `out` | `&mut [S]` | 1 (none) | Room for the answer. | At least n values, with n = `sig.dim()`. The function writes the first n. |

- **Result:** `Result<(), Error>`. The unit is 1 (none), except where the text says rad. `(a*b)*c - a*(b*c)`, written into `out`.
- **Errors:** The function can give `Error` in these cases: an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a number gets too big for the type, or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, associator};
  let a = [0_i64, 1, 0, 0, 0, 0, 0, 0];
  let b = [0_i64, 0, 1, 0, 0, 0, 0, 0];
  let c = [0_i64, 0, 0, 0, 1, 0, 0, 0];
  let mut out = [0_i64; 8];
  associator(&Signature::OCTONION, &a, &b, &c, &mut out)?;
  println!("{out:?}");
  Ok(())
  ```

  ```text
  [0, 0, 0, 0, 0, 0, 0, 2]
  ```

- **Method:** Computes both groupings and subtracts.
- **Accuracy:** exact rows equal to the reference: 26. Largest `f64` error: 0.499 of at most 512. Largest `f32` error: 0.560 of at most 512. The unit is `epsilon * scale` (see Accuracy).

### `moufang_left`

- **In plain words:** Measures how far three elements are from the left Moufang rule. The answer is zero when the rule holds. Use it to test octonions and other algebras that are not associative.
- **Call:** `S` is `i64`, `f32` or `f64`. Import it from the `division` module: `ricemath_algebras::division::moufang_left`.

  ```rust,ignore
  pub fn moufang_left<S: Scalar>(sig: &Signature, x: &[S], y: &[S], z: &[S], out: &mut [S]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `x` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `y` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `z` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `out` | `&mut [S]` | 1 (none) | Room for the answer. | At least n values, with n = `sig.dim()`. The function writes the first n. |

- **Result:** `Result<(), Error>`. The unit is 1 (none), except where the text says rad. The defect of the identity, written into `out`.
- **Errors:** The function can give `Error` in these cases: an input has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); a number gets too big for the type (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, division::moufang_left};
  let x = [0_i64, 1, 0, 0, 0, 0, 0, 0];
  let y = [0_i64, 0, 1, 0, 0, 0, 0, 0];
  let z = [1_i64, 1, 0, 0, 0, 0, 0, 0];
  let mut out = [0_i64; 8];
  moufang_left(&Signature::OCTONION, &x, &y, &z, &mut out)?;
  println!("{out:?}");
  Ok(())
  ```

  ```text
  [0, 0, 0, 0, 0, 0, 0, 0]
  ```

- **Method:** Computes both sides of the left Moufang identity with checked products and subtracts them: `z (x (z y)) - ((z x) z) y`.
- **Accuracy:** exact rows equal to the reference: 10. Largest `f64` error: no measurement. Largest `f32` error: no measurement. The unit is `epsilon * scale` (see Accuracy).

### `moufang_right`

- **In plain words:** Measures how far three elements are from the right Moufang rule. The answer is zero when the rule holds. Use it to test octonions and other algebras that are not associative.
- **Call:** `S` is `i64`, `f32` or `f64`. Import it from the `division` module: `ricemath_algebras::division::moufang_right`.

  ```rust,ignore
  pub fn moufang_right<S: Scalar>(sig: &Signature, x: &[S], y: &[S], z: &[S], out: &mut [S]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `x` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `y` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `z` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `out` | `&mut [S]` | 1 (none) | Room for the answer. | At least n values, with n = `sig.dim()`. The function writes the first n. |

- **Result:** `Result<(), Error>`. The unit is 1 (none), except where the text says rad. The defect of the identity, written into `out`.
- **Errors:** The function can give `Error` in these cases: an input has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); a number gets too big for the type (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, division::moufang_right};
  let x = [0_i64, 1, 0, 0, 0, 0, 0, 0];
  let y = [0_i64, 0, 1, 0, 0, 0, 0, 0];
  let z = [1_i64, 1, 0, 0, 0, 0, 0, 0];
  let mut out = [0_i64; 8];
  moufang_right(&Signature::OCTONION, &x, &y, &z, &mut out)?;
  println!("{out:?}");
  Ok(())
  ```

  ```text
  [0, 0, 0, 0, 0, 0, 0, 0]
  ```

- **Method:** Computes both sides of the right Moufang identity with checked products and subtracts them: `((y z) x) z - y (z (x z))`.
- **Accuracy:** exact rows equal to the reference: 10. Largest `f64` error: no measurement. Largest `f32` error: no measurement. The unit is `epsilon * scale` (see Accuracy).

### `moufang_middle`

- **In plain words:** Measures how far three elements are from the middle Moufang rule. The answer is zero when the rule holds. Use it to test octonions and other algebras that are not associative.
- **Call:** `S` is `i64`, `f32` or `f64`. Import it from the `division` module: `ricemath_algebras::division::moufang_middle`.

  ```rust,ignore
  pub fn moufang_middle<S: Scalar>(sig: &Signature, x: &[S], y: &[S], z: &[S], out: &mut [S]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `x` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `y` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `z` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `out` | `&mut [S]` | 1 (none) | Room for the answer. | At least n values, with n = `sig.dim()`. The function writes the first n. |

- **Result:** `Result<(), Error>`. The unit is 1 (none), except where the text says rad. The defect of the identity, written into `out`.
- **Errors:** The function can give `Error` in these cases: an input has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); a number gets too big for the type (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, division::moufang_middle};
  let x = [0_i64, 1, 0, 0, 0, 0, 0, 0];
  let y = [0_i64, 0, 1, 0, 0, 0, 0, 0];
  let z = [1_i64, 1, 0, 0, 0, 0, 0, 0];
  let mut out = [0_i64; 8];
  moufang_middle(&Signature::OCTONION, &x, &y, &z, &mut out)?;
  println!("{out:?}");
  Ok(())
  ```

  ```text
  [0, 0, 0, 0, 0, 0, 0, 0]
  ```

- **Method:** Computes both sides of the middle Moufang identity with checked products and subtracts them: `(z x)(y z) - (z (x y)) z`.
- **Accuracy:** exact rows equal to the reference: 10. Largest `f64` error: no measurement. Largest `f32` error: no measurement. The unit is `epsilon * scale` (see Accuracy).

### `is_commutative`

- **In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.
- **Call:**

  ```rust,ignore
  pub fn is_commutative(sig: &Signature) -> bool
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |

- **Result:** `bool`. The unit is 1 (none), except where the text says rad. `true` or `false`.
- **Errors:** The function can give `Error` in these cases: it never fails. To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, is_commutative};
  println!("quaternion: {}", is_commutative(&Signature::QUATERNION));
  println!("octonion: {}", is_commutative(&Signature::OCTONION));
  Ok(())
  ```

  ```text
  quaternion: false
  octonion: false
  ```

- **Method:** Checks every pair of basic blocks.
- **Accuracy:** exact rows equal to the reference: 126. Largest `f64` error: no measurement. Largest `f32` error: no measurement. The unit is `epsilon * scale` (see Accuracy).

### `is_associative`

- **In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.
- **Call:**

  ```rust,ignore
  pub fn is_associative(sig: &Signature) -> bool
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |

- **Result:** `bool`. The unit is 1 (none), except where the text says rad. `true` or `false`.
- **Errors:** The function can give `Error` in these cases: it never fails. To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, is_associative};
  println!("quaternion: {}", is_associative(&Signature::QUATERNION));
  println!("octonion: {}", is_associative(&Signature::OCTONION));
  Ok(())
  ```

  ```text
  quaternion: true
  octonion: false
  ```

- **Method:** Checks every triple of basic blocks.
- **Accuracy:** exact rows equal to the reference: 126. Largest `f64` error: no measurement. Largest `f32` error: no measurement. The unit is `epsilon * scale` (see Accuracy).

### `is_alternative`

- **In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.
- **Call:**

  ```rust,ignore
  pub fn is_alternative(sig: &Signature) -> bool
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |

- **Result:** `bool`. The unit is 1 (none), except where the text says rad. `true` or `false`.
- **Errors:** The function can give `Error` in these cases: it never fails. To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, is_alternative};
  println!("quaternion: {}", is_alternative(&Signature::QUATERNION));
  println!("octonion: {}", is_alternative(&Signature::OCTONION));
  Ok(())
  ```

  ```text
  quaternion: true
  octonion: true
  ```

- **Method:** Checks the alternative law on the basic blocks.
- **Accuracy:** exact rows equal to the reference: 126. Largest `f64` error: no measurement. Largest `f32` error: no measurement. The unit is `epsilon * scale` (see Accuracy).

### `is_flexible`

- **In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.
- **Call:**

  ```rust,ignore
  pub fn is_flexible(sig: &Signature) -> bool
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |

- **Result:** `bool`. The unit is 1 (none), except where the text says rad. `true` or `false`.
- **Errors:** The function can give `Error` in these cases: it never fails. To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, is_flexible};
  println!("quaternion: {}", is_flexible(&Signature::QUATERNION));
  println!("octonion: {}", is_flexible(&Signature::OCTONION));
  Ok(())
  ```

  ```text
  quaternion: true
  octonion: true
  ```

- **Method:** Checks the flexible law on the basic blocks.
- **Accuracy:** exact rows equal to the reference: 126. Largest `f64` error: no measurement. Largest `f32` error: no measurement. The unit is `epsilon * scale` (see Accuracy).

### `is_composition`

- **In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.
- **Call:**

  ```rust,ignore
  pub fn is_composition(sig: &Signature) -> bool
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |

- **Result:** `bool`. The unit is 1 (none), except where the text says rad. `true` or `false`.
- **Errors:** The function can give `Error` in these cases: it never fails. To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, is_composition};
  println!("quaternion: {}", is_composition(&Signature::QUATERNION));
  println!("octonion: {}", is_composition(&Signature::OCTONION));
  Ok(())
  ```

  ```text
  quaternion: true
  octonion: true
  ```

- **Method:** Checks the composition law on the basic blocks.
- **Accuracy:** exact rows equal to the reference: 126. Largest `f64` error: no measurement. Largest `f32` error: no measurement. The unit is `epsilon * scale` (see Accuracy).

**Exponentials, logarithms and powers**

### `exp`

- **In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.
- **Call:** `T` is `f32` or `f64`.

  ```rust,ignore
  pub fn exp<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `a` | `&[T]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `out` | `&mut [T]` | 1 (none) | Room for the answer. | At least n values, with n = `sig.dim()`. The function writes the first n. |

- **Result:** `Result<(), Error>`. The unit is 1 (none), except where the text says rad. The exponential, written into `out`.
- **Errors:** The function can give `Error` in these cases: an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, exp};
  let a = [0.0_f64, 1.5707963267948966, 0.0, 0.0]; // pi/2 along i
  let mut out = [0.0_f64; 4];
  exp(&Signature::QUATERNION, &a, &mut out)?;
  println!("{out:?}");
  Ok(())
  ```

  ```text
  [6.123233995736766e-17, 1.0, 0.0, 0.0]
  ```

- **Method:** Splits the element into its real and other parts and uses the series of each part.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 1.036 of at most 16. Largest `f32` error: 0.587 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `ln`

- **In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.
- **Call:** `T` is `f32` or `f64`.

  ```rust,ignore
  pub fn ln<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `a` | `&[T]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `out` | `&mut [T]` | 1 (none) | Room for the answer. | At least n values, with n = `sig.dim()`. The function writes the first n. |

- **Result:** `Result<(), Error>`. The unit is 1 (none), except where the text says rad. The logarithm, written into `out`.
- **Errors:** The function can give `Error` in these cases: `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); `a` is zero, a negative real number, or outside the set where the logarithm exists, or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, ln};
  let a = [1.0_f64, 1.0, 0.0, 0.0];
  let mut out = [0.0_f64; 4];
  ln(&Signature::QUATERNION, &a, &mut out)?;
  println!("{out:?}");
  Ok(())
  ```

  ```text
  [0.34657359027997264, 0.7853981633974483, 0.0, 0.0]
  ```

- **Method:** Splits the element into its real and other parts and uses the log of the size and the angle.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 1.318 of at most 16. Largest `f32` error: 1.005 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `powf`

- **In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.
- **Call:** `T` is `f32` or `f64`.

  ```rust,ignore
  pub fn powf<T: Float>(sig: &Signature, a: &[T], p: T, out: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `a` | `&[T]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `p` | `T` | 1 (none) | The power. | Finite. |
  | `out` | `&mut [T]` | 1 (none) | Room for the answer. | At least n values, with n = `sig.dim()`. The function writes the first n. |

- **Result:** `Result<(), Error>`. The unit is 1 (none), except where the text says rad. `a` to the power `p`, written into `out`.
- **Errors:** The function can give `Error` in these cases: `a` or `p` is invalid, or `out` is too short (`InvalidInput`); `ln` fails for `a`, or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, powf};
  let a = [1.0_f64, 1.0, 0.0, 0.0];
  let mut out = [0.0_f64; 4];
  powf(&Signature::QUATERNION, &a, 2.0, &mut out)?;
  println!("{out:?}");
  Ok(())
  ```

  ```text
  [1.2246467991473532e-16, 2.0, 0.0, 0.0]
  ```

- **Method:** Computes `exp(p * ln(a))`.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.668 of at most 16. Largest `f32` error: 0.593 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `sin`

- **In plain words:** Gives the sine of an element. Use it when the argument is a quaternion, an octonion or another element, not a plain number.
- **Call:** `T` is `f32` or `f64`. Import it from the `exp_log` module: `ricemath_algebras::exp_log::sin`.

  ```rust,ignore
  pub fn sin<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `a` | `&[T]` | rad for the real part | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `out` | `&mut [T]` | 1 (none) | Room for the answer. | At least n values, with n = `sig.dim()`. The function writes the first n. |

- **Result:** `Result<(), Error>`. The unit is 1 (none), except where the text says rad. The sine, written into `out`.
- **Errors:** The function can give `Error` in these cases: `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, exp_log::sin};
  let a = [0.5_f64, 1.0, 0.0, 0.0];
  let mut out = [0.0_f64; 4];
  sin(&Signature::QUATERNION, &a, &mut out)?;
  println!("{out:?}");
  Ok(())
  ```

  ```text
  [0.7397922644560138, 1.0313360742545512, 0.0, 0.0]
  ```

- **Method:** Splits the element into its real part and its vector part, and applies the addition formula for the sine with the norm of the vector part.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.250 of at most 16. Largest `f32` error: 0.223 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `cos`

- **In plain words:** Gives the cosine of an element. Use it when the argument is a quaternion, an octonion or another element, not a plain number.
- **Call:** `T` is `f32` or `f64`. Import it from the `exp_log` module: `ricemath_algebras::exp_log::cos`.

  ```rust,ignore
  pub fn cos<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `a` | `&[T]` | rad for the real part | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `out` | `&mut [T]` | 1 (none) | Room for the answer. | At least n values, with n = `sig.dim()`. The function writes the first n. |

- **Result:** `Result<(), Error>`. The unit is 1 (none), except where the text says rad. The cosine, written into `out`.
- **Errors:** The function can give `Error` in these cases: `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, exp_log::cos};
  let a = [0.5_f64, 1.0, 0.0, 0.0];
  let mut out = [0.0_f64; 4];
  cos(&Signature::QUATERNION, &a, &mut out)?;
  println!("{out:?}");
  Ok(())
  ```

  ```text
  [1.3541806567045844, -0.5634214652309818, -0.0, -0.0]
  ```

- **Method:** Splits the element into its real part and its vector part, and applies the addition formula for the cosine with the norm of the vector part.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.916 of at most 16. Largest `f32` error: 0.534 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `sinh`

- **In plain words:** Gives the hyperbolic sine of an element. Use it when the argument is a quaternion, an octonion or another element, not a plain number.
- **Call:** `T` is `f32` or `f64`. Import it from the `exp_log` module: `ricemath_algebras::exp_log::sinh`.

  ```rust,ignore
  pub fn sinh<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `a` | `&[T]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `out` | `&mut [T]` | 1 (none) | Room for the answer. | At least n values, with n = `sig.dim()`. The function writes the first n. |

- **Result:** `Result<(), Error>`. The unit is 1 (none), except where the text says rad. The hyperbolic sine, written into `out`.
- **Errors:** The function can give `Error` in these cases: `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, exp_log::sinh};
  let a = [0.5_f64, 1.0, 0.0, 0.0];
  let mut out = [0.0_f64; 4];
  sinh(&Signature::QUATERNION, &a, &mut out)?;
  println!("{out:?}");
  Ok(())
  ```

  ```text
  [0.28154899513533443, 0.948864531437168, 0.0, 0.0]
  ```

- **Method:** Splits the element into its real part and its vector part, and applies the addition formula for the hyperbolic sine with the norm of the vector part.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.250 of at most 16. Largest `f32` error: 0.109 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `cosh`

- **In plain words:** Gives the hyperbolic cosine of an element. Use it when the argument is a quaternion, an octonion or another element, not a plain number.
- **Call:** `T` is `f32` or `f64`. Import it from the `exp_log` module: `ricemath_algebras::exp_log::cosh`.

  ```rust,ignore
  pub fn cosh<T: Float>(sig: &Signature, a: &[T], out: &mut [T]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `a` | `&[T]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `out` | `&mut [T]` | 1 (none) | Room for the answer. | At least n values, with n = `sig.dim()`. The function writes the first n. |

- **Result:** `Result<(), Error>`. The unit is 1 (none), except where the text says rad. The hyperbolic cosine, written into `out`.
- **Errors:** The function can give `Error` in these cases: `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, exp_log::cosh};
  let a = [0.5_f64, 1.0, 0.0, 0.0];
  let mut out = [0.0_f64; 4];
  cosh(&Signature::QUATERNION, &a, &mut out)?;
  println!("{out:?}");
  Ok(())
  ```

  ```text
  [0.6092589091577942, 0.4384865798925953, 0.0, 0.0]
  ```

- **Method:** Splits the element into its real part and its vector part, and applies the addition formula for the hyperbolic cosine with the norm of the vector part.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 1.000 of at most 16. Largest `f32` error: 0.295 of at most 16. The unit is `epsilon * scale` (see Accuracy).

**Split-complex numbers**

### `split_polar`

- **In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.
- **Call:** `T` is `f32` or `f64`.

  ```rust,ignore
  pub fn split_polar<T: Float>(z: &[T; 2]) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `&[T; 2]` | 1 (none) | A split-complex number `[z0, z1]`. | Finite, with `z0 > abs(z1)`. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. `[rho, phi]`: the radius (same unit as `z`) and the rapidity (no unit; not an ordinary angle).
- **Errors:** The function can give `Error` in these cases: `z` holds NaN or infinity (`InvalidInput`); `z0 <= |z1|`, or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{split_polar};
  let z = [2.0_f64, 1.0];
  println!("{:?}", split_polar(&z)?);
  Ok(())
  ```

  ```text
  [1.7320508075688772, 0.5493061443340548]
  ```

- **Method:** `rho` is the square root of `z0^2 - z1^2`, and `phi` is the inverse hyperbolic tangent of `z1 / z0`.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.950 of at most 16. Largest `f32` error: 0.763 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `split_from_polar`

- **In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.
- **Call:** `T` is `f32` or `f64`.

  ```rust,ignore
  pub fn split_from_polar<T: Float>(rho: T, phi: T) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `T` | 1 (none) | The radius. | Finite and 0 or more. |
  | `phi` | `T` | 1 (hyperbolic angle) | The hyperbolic angle, also called rapidity. | Finite. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. `[rho*cosh(phi), rho*sinh(phi)]`.
- **Errors:** The function can give `Error` in these cases: `rho` is negative, or `rho` or `phi` is NaN or infinity (`InvalidInput`); `phi` is so large that the result overflows (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{split_from_polar};
  println!("{:?}", split_from_polar(1.7320508075688772_f64, 0.5)?);
  Ok(())
  ```

  ```text
  [1.9531054636713463, 0.9025635447007959]
  ```

- **Method:** Multiplies the radius by the hyperbolic cosine and sine of the rapidity.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.977 of at most 16. Largest `f32` error: 0.859 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `to_null_basis`

- **In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.
- **Call:** `S` is `i64`, `f32` or `f64`.

  ```rust,ignore
  pub fn to_null_basis<S: Scalar>(z: &[S; 2]) -> Result<[S; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `&[S; 2]` | 1 (none) | A split-complex number `[z0, z1]`. | Both finite. |

- **Result:** `Result<[S; 2], Error>`. The unit is 1 (none), except where the text says rad. `[z0 + z1, z0 - z1]`.
- **Errors:** The function can give `Error` in these cases: `z` holds NaN or infinity (`InvalidInput`); a sum gets too big for the type (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{to_null_basis};
  let z = [3_i64, 1];
  println!("{:?}", to_null_basis(&z)?);
  Ok(())
  ```

  ```text
  [4, 2]
  ```

- **Method:** Adds and subtracts the two parts.
- **Accuracy:** exact rows equal to the reference: 8. Largest `f64` error: 0.000 of at most 16. Largest `f32` error: 0.000 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `from_null_basis`

- **In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.
- **Call:** `T` is `f32` or `f64`.

  ```rust,ignore
  pub fn from_null_basis<T: Float>(p: &[T; 2]) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `&[T; 2]` | 1 (none) | The two null coordinates `[p0, p1]`. | Both finite. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. `[(p0 + p1)/2, (p0 - p1)/2]`.
- **Errors:** The function can give `Error` in these cases: `p` holds NaN or infinity (`InvalidInput`); a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{from_null_basis};
  let p = [4.0_f64, 2.0];
  println!("{:?}", from_null_basis(&p)?);
  Ok(())
  ```

  ```text
  [3.0, 1.0]
  ```

- **Method:** Adds and subtracts the two parts, then halves them.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.000 of at most 16. Largest `f32` error: 0.273 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `split_sqrt`

- **In plain words:** Gives the square root of a split-complex number. `z0` must be at least `abs(z1)`. Use it for functions of split-complex numbers.
- **Call:** `T` is `f32` or `f64`. Import it from the `split_complex` module: `ricemath_algebras::split_complex::split_sqrt`.

  ```rust,ignore
  pub fn split_sqrt<T: Float>(z: &[T; 2]) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `&[T; 2]` | 1 (none) | A split-complex number `[z0, z1]`. | Finite, with `z0 >= abs(z1)`. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. The square root as `[r0, r1]`.
- **Errors:** The function can give `Error` in these cases: an input is NaN or infinity (`InvalidInput`); `z0` is less than `abs(z1)`, or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{split_complex::split_sqrt};
  let z = [5.0_f64, 3.0];
  println!("{:?}", split_sqrt(&z)?);
  Ok(())
  ```

  ```text
  [2.121320343559643, 0.7071067811865475]
  ```

- **Method:** Takes the square root in the null basis, part by part, and converts back.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.943 of at most 16. Largest `f32` error: 0.564 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `split_sin`

- **In plain words:** Gives the sine of a split-complex number. Use it for functions of split-complex numbers.
- **Call:** `T` is `f32` or `f64`. Import it from the `split_complex` module: `ricemath_algebras::split_complex::split_sin`.

  ```rust,ignore
  pub fn split_sin<T: Float>(z: &[T; 2]) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `&[T; 2]` | 1 (none) | A split-complex number `[z0, z1]`. | Both finite. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. The sine as `[r0, r1]`.
- **Errors:** The function can give `Error` in these cases: an input is NaN or infinity (`InvalidInput`); a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{split_complex::split_sin};
  let z = [0.5_f64, 0.25];
  println!("{:?}", split_sin(&z)?);
  Ok(())
  ```

  ```text
  [0.46452135963892854, 0.21711740038440563]
  ```

- **Method:** Uses the circular addition formula with the hyperbolic functions of the second part.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.763 of at most 16. Largest `f32` error: 0.675 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `split_cos`

- **In plain words:** Gives the cosine of a split-complex number. Use it for functions of split-complex numbers.
- **Call:** `T` is `f32` or `f64`. Import it from the `split_complex` module: `ricemath_algebras::split_complex::split_cos`.

  ```rust,ignore
  pub fn split_cos<T: Float>(z: &[T; 2]) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `&[T; 2]` | 1 (none) | A split-complex number `[z0, z1]`. | Both finite. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. The cosine as `[r0, r1]`.
- **Errors:** The function can give `Error` in these cases: an input is NaN or infinity (`InvalidInput`); a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{split_complex::split_cos};
  let z = [0.5_f64, 0.25];
  println!("{:?}", split_cos(&z)?);
  Ok(())
  ```

  ```text
  [0.8503006452922328, -0.11861177641841196]
  ```

- **Method:** Uses the circular addition formula with the hyperbolic functions of the second part.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.909 of at most 16. Largest `f32` error: 0.993 of at most 16. The unit is `epsilon * scale` (see Accuracy).

**Split quaternions**

### `split_quaternion_to_matrix`

- **In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.
- **Call:** `S` is `i64`, `f32` or `f64`.

  ```rust,ignore
  pub fn split_quaternion_to_matrix<S: Scalar>(q: &[S; 4]) -> Result<[S; 4], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `&[S; 4]` | 1 (none) | A split quaternion, 4 coefficients. | All finite. |

- **Result:** `Result<[S; 4], Error>`. The unit is 1 (none), except where the text says rad. Four numbers, the matrix in row order.
- **Errors:** The function can give `Error` in these cases: `q` holds NaN or infinity (`InvalidInput`); a sum or difference gets too big for the type (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{split_quaternion_to_matrix};
  let q = [1_i64, 2, 3, 4];
  println!("{:?}", split_quaternion_to_matrix(&q)?);
  Ok(())
  ```

  ```text
  [5, 5, 1, -3]
  ```

- **Method:** Puts sums and differences of the four parts in the matrix cells.
- **Accuracy:** exact rows equal to the reference: 15. Largest `f64` error: 0.000 of at most 16. Largest `f32` error: 0.911 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `split_quaternion_from_matrix`

- **In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.
- **Call:** `T` is `f32` or `f64`.

  ```rust,ignore
  pub fn split_quaternion_from_matrix<T: Float>(m: &[T; 4]) -> Result<[T; 4], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `&[T; 4]` | 1 (none) | A 2 by 2 real matrix, 4 entries in row order `[m00, m01, m10, m11]`. | All finite. |

- **Result:** `Result<[T; 4], Error>`. The unit is 1 (none), except where the text says rad. The four parts of the split quaternion.
- **Errors:** The function can give `Error` in these cases: `m` holds NaN or infinity (`InvalidInput`); a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{split_quaternion_from_matrix};
  let m = [5.0_f64, 5.0, 1.0, -3.0];
  println!("{:?}", split_quaternion_from_matrix(&m)?);
  Ok(())
  ```

  ```text
  [1.0, 2.0, 3.0, 4.0]
  ```

- **Method:** Adds and subtracts matrix cells and halves them.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.000 of at most 16. Largest `f32` error: 0.268 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `split_quaternion_kind`

- **In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.
- **Call:** `S` is `i64`, `f32` or `f64`.

  ```rust,ignore
  pub fn split_quaternion_kind<S: Scalar + PartialOrd>(q: &[S; 4]) -> Result<i8, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `&[S; 4]` | 1 (none) | A split quaternion, 4 coefficients. | All finite. |

- **Result:** `Result<i8, Error>`. The unit is 1 (none), except where the text says rad. 1, 0 or -1.
  The code is `1` for elliptic, `0` for parabolic and `-1` for hyperbolic. It comes from the sign of the vector norm.
- **Errors:** The function can give `Error` in these cases: `q` holds NaN or infinity (`InvalidInput`); a square or a subtraction gets too big for the type (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{split_quaternion_kind};
  let q = [1_i64, 2, 3, 4];
  println!("{}", split_quaternion_kind(&q)?);
  Ok(())
  ```

  ```text
  -1
  ```

- **Method:** Takes the sign of `q1^2 - q2^2 - q3^2`.
- **Accuracy:** exact rows equal to the reference: 15. Largest `f64` error: 0.000 of at most 16. Largest `f32` error: 0.000 of at most 16. The unit is `epsilon * scale` (see Accuracy).

**Dual numbers and derivatives**

### `dual_sin`

- **In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.
- **Call:** `T` is `f32` or `f64`.

  ```rust,ignore
  pub fn dual_sin<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&[T; 2]` | rad for the value | A dual number `[value, slope]`. | Both finite. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. A dual number `[f(value), f'(value) * slope]`.
- **Errors:** The function can give `Error` in these cases: an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{dual_sin};
  let x = [0.5_f64, 1.0]; // value, slope
  println!("{:?}", dual_sin(&x)?);
  Ok(())
  ```

  ```text
  [0.479425538604203, 0.8775825618903728]
  ```

- **Method:** Uses the rule that the slope of sine is cosine.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.754 of at most 16. Largest `f32` error: 0.534 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `dual_cos`

- **In plain words:** Gives the cosine of a number and its slope.
- **Call:** `T` is `f32` or `f64`.

  ```rust,ignore
  pub fn dual_cos<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&[T; 2]` | rad for the value | A dual number `[value, slope]`. | Both finite. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. A dual number `[f(value), f'(value) * slope]`.
- **Errors:** The function can give `Error` in these cases: an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{dual_cos};
  let x = [0.5_f64, 1.0]; // value, slope
  println!("{:?}", dual_cos(&x)?);
  Ok(())
  ```

  ```text
  [0.8775825618903728, -0.479425538604203]
  ```

- **Method:** Uses the rule that the slope of cosine is minus sine.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.719 of at most 16. Largest `f32` error: 0.529 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `dual_tan`

- **In plain words:** Gives the tangent of a number and its slope.
- **Call:** `T` is `f32` or `f64`.

  ```rust,ignore
  pub fn dual_tan<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&[T; 2]` | rad for the value | A dual number `[value, slope]`. | Both finite. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. A dual number `[f(value), f'(value) * slope]`.
- **Errors:** The function can give `Error` in these cases: an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{dual_tan};
  let x = [0.5_f64, 1.0]; // value, slope
  println!("{:?}", dual_tan(&x)?);
  Ok(())
  ```

  ```text
  [0.5463024898437905, 1.2984464104095248]
  ```

- **Method:** Uses the rule that the slope of tangent is one plus tangent squared.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.710 of at most 16. Largest `f32` error: 0.507 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `dual_sinh`

- **In plain words:** Gives the hyperbolic sine of a number and its slope.
- **Call:** `T` is `f32` or `f64`.

  ```rust,ignore
  pub fn dual_sinh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&[T; 2]` | 1 (none) | A dual number `[value, slope]`. | Both finite. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. A dual number `[f(value), f'(value) * slope]`.
- **Errors:** The function can give `Error` in these cases: an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{dual_sinh};
  let x = [0.5_f64, 1.0]; // value, slope
  println!("{:?}", dual_sinh(&x)?);
  Ok(())
  ```

  ```text
  [0.5210953054937474, 1.1276259652063807]
  ```

- **Method:** Uses the rule that the slope of sinh is cosh.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.659 of at most 16. Largest `f32` error: 0.368 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `dual_cosh`

- **In plain words:** Gives the hyperbolic cosine of a number and its slope.
- **Call:** `T` is `f32` or `f64`.

  ```rust,ignore
  pub fn dual_cosh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&[T; 2]` | 1 (none) | A dual number `[value, slope]`. | Both finite. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. A dual number `[f(value), f'(value) * slope]`.
- **Errors:** The function can give `Error` in these cases: an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{dual_cosh};
  let x = [0.5_f64, 1.0]; // value, slope
  println!("{:?}", dual_cosh(&x)?);
  Ok(())
  ```

  ```text
  [1.1276259652063807, 0.5210953054937474]
  ```

- **Method:** Uses the rule that the slope of cosh is sinh.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 1.118 of at most 16. Largest `f32` error: 0.562 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `dual_tanh`

- **In plain words:** Gives the hyperbolic tangent of a number and its slope.
- **Call:** `T` is `f32` or `f64`.

  ```rust,ignore
  pub fn dual_tanh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&[T; 2]` | 1 (none) | A dual number `[value, slope]`. | Both finite. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. A dual number `[f(value), f'(value) * slope]`.
- **Errors:** The function can give `Error` in these cases: an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{dual_tanh};
  let x = [0.5_f64, 1.0]; // value, slope
  println!("{:?}", dual_tanh(&x)?);
  Ok(())
  ```

  ```text
  [0.46211715726000974, 0.7864477329659276]
  ```

- **Method:** Uses the rule that the slope of tanh is one minus tanh squared.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 1.898 of at most 16. Largest `f32` error: 0.868 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `dual_atan`

- **In plain words:** Gives the angle whose tangent is the number, and its slope.
- **Call:** `T` is `f32` or `f64`.

  ```rust,ignore
  pub fn dual_atan<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&[T; 2]` | 1 (none) | A dual number `[value, slope]`. | Both finite. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. A dual number `[f(value), f'(value) * slope]`.
- **Errors:** The function can give `Error` in these cases: an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{dual_atan};
  let x = [0.5_f64, 1.0]; // value, slope
  println!("{:?}", dual_atan(&x)?);
  Ok(())
  ```

  ```text
  [0.4636476090008061, 0.8]
  ```

- **Method:** Uses the rule that the slope of arctangent is one over one plus the square.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.709 of at most 16. Largest `f32` error: 0.741 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `dual_sqrt`

- **In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.
- **Call:** `T` is `f32` or `f64`.

  ```rust,ignore
  pub fn dual_sqrt<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&[T; 2]` | 1 (none) | A dual number `[value, slope]`. | Both finite, and value > 0. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. A dual number `[f(value), f'(value) * slope]`.
- **Errors:** The function can give `Error` in these cases: an input is NaN or infinity (`InvalidInput`); the value is 0 or less, or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{dual_sqrt};
  let x = [4.0_f64, 1.0]; // value, slope
  println!("{:?}", dual_sqrt(&x)?);
  Ok(())
  ```

  ```text
  [2.0, 0.25]
  ```

- **Method:** Uses the rule that the slope of the square root is one over twice the root.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.569 of at most 16. Largest `f32` error: 0.251 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `dual_powf`

- **In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.
- **Call:** `T` is `f32` or `f64`.

  ```rust,ignore
  pub fn dual_powf<T: Float>(x: &[T; 2], p: T) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&[T; 2]` | 1 (none) | A dual number `[value, slope]`. | Both finite, and value > 0. |
  | `p` | `T` | 1 (none) | The power. | Finite. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. A dual number `[value^p, p * value^(p-1) * slope]`.
- **Errors:** The function can give `Error` in these cases: an input is NaN or infinity (`InvalidInput`); the value is 0 or less, or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{dual_powf};
  let x = [2.0_f64, 1.0]; // value, slope
  println!("{:?}", dual_powf(&x, 3.0)?);
  Ok(())
  ```

  ```text
  [8.0, 12.0]
  ```

- **Method:** Uses the power rule for the slope.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.666 of at most 16. Largest `f32` error: 1.279 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `dual_asin`

- **In plain words:** Gives the inverse sine of a number and its slope. Use it when you need the inverse sine and its derivative in one call. The value must be between -1 and 1, and not equal to either.
- **Call:** `T` is `f32` or `f64`. Import it from the `dual` module: `ricemath_algebras::dual::dual_asin`.

  ```rust,ignore
  pub fn dual_asin<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&[T; 2]` | 1 (none) | A dual number `[value, slope]`. | Both finite, and abs(value) < 1. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. A dual number `[f(value), f'(value) * slope]`.
- **Errors:** The function can give `Error` in these cases: an input is NaN or infinity (`InvalidInput`); the value is outside its domain, or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{dual::dual_asin};
  let x = [0.5_f64, 1.0]; // value, slope
  println!("{:?}", dual_asin(&x)?);
  Ok(())
  ```

  ```text
  [0.5235987755982989, 1.1547005383792517]
  ```

- **Method:** Uses the rule that the slope of the inverse sine is one over the square root of one minus the value squared.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 1.000 of at most 16. Largest `f32` error: 0.261 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `dual_acos`

- **In plain words:** Gives the inverse cosine of a number and its slope. Use it when you need the inverse cosine and its derivative in one call. The value must be between -1 and 1, and not equal to either.
- **Call:** `T` is `f32` or `f64`. Import it from the `dual` module: `ricemath_algebras::dual::dual_acos`.

  ```rust,ignore
  pub fn dual_acos<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&[T; 2]` | 1 (none) | A dual number `[value, slope]`. | Both finite, and abs(value) < 1. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. A dual number `[f(value), f'(value) * slope]`.
- **Errors:** The function can give `Error` in these cases: an input is NaN or infinity (`InvalidInput`); the value is outside its domain, or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{dual::dual_acos};
  let x = [0.5_f64, 1.0]; // value, slope
  println!("{:?}", dual_acos(&x)?);
  Ok(())
  ```

  ```text
  [1.0471975511965976, -1.1547005383792517]
  ```

- **Method:** Uses the rule that the slope of the inverse cosine is minus one over the square root of one minus the value squared.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 1.000 of at most 16. Largest `f32` error: 0.810 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `dual_asinh`

- **In plain words:** Gives the inverse hyperbolic sine of a number and its slope. Use it when you need the inverse hyperbolic sine and its derivative in one call.
- **Call:** `T` is `f32` or `f64`. Import it from the `dual` module: `ricemath_algebras::dual::dual_asinh`.

  ```rust,ignore
  pub fn dual_asinh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&[T; 2]` | 1 (none) | A dual number `[value, slope]`. | Both finite. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. A dual number `[f(value), f'(value) * slope]`.
- **Errors:** The function can give `Error` in these cases: an input is NaN or infinity (`InvalidInput`); the value is outside its domain, or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{dual::dual_asinh};
  let x = [0.5_f64, 1.0]; // value, slope
  println!("{:?}", dual_asinh(&x)?);
  Ok(())
  ```

  ```text
  [0.48121182505960347, 0.8944271909999159]
  ```

- **Method:** Uses the rule that the slope of the inverse hyperbolic sine is one over the square root of the value squared plus one.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.745 of at most 16. Largest `f32` error: 0.280 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `dual_acosh`

- **In plain words:** Gives the inverse hyperbolic cosine of a number and its slope. Use it when you need the inverse hyperbolic cosine and its derivative in one call. The value must be greater than 1.
- **Call:** `T` is `f32` or `f64`. Import it from the `dual` module: `ricemath_algebras::dual::dual_acosh`.

  ```rust,ignore
  pub fn dual_acosh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&[T; 2]` | 1 (none) | A dual number `[value, slope]`. | Both finite, and value > 1. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. A dual number `[f(value), f'(value) * slope]`.
- **Errors:** The function can give `Error` in these cases: an input is NaN or infinity (`InvalidInput`); the value is outside its domain, or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{dual::dual_acosh};
  let x = [2.0_f64, 1.0]; // value, slope
  println!("{:?}", dual_acosh(&x)?);
  Ok(())
  ```

  ```text
  [1.3169578969248166, 0.5773502691896258]
  ```

- **Method:** Uses the rule that the slope of the inverse hyperbolic cosine is one over the square root of the value squared minus one.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.866 of at most 16. Largest `f32` error: 0.342 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `dual_atanh`

- **In plain words:** Gives the inverse hyperbolic tangent of a number and its slope. Use it when you need the inverse hyperbolic tangent and its derivative in one call. The value must be between -1 and 1, and not equal to either.
- **Call:** `T` is `f32` or `f64`. Import it from the `dual` module: `ricemath_algebras::dual::dual_atanh`.

  ```rust,ignore
  pub fn dual_atanh<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&[T; 2]` | 1 (none) | A dual number `[value, slope]`. | Both finite, and abs(value) < 1. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. A dual number `[f(value), f'(value) * slope]`.
- **Errors:** The function can give `Error` in these cases: an input is NaN or infinity (`InvalidInput`); the value is outside its domain, or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{dual::dual_atanh};
  let x = [0.5_f64, 1.0]; // value, slope
  println!("{:?}", dual_atanh(&x)?);
  Ok(())
  ```

  ```text
  [0.5493061443340548, 1.3333333333333333]
  ```

- **Method:** Uses the rule that the slope of the inverse hyperbolic tangent is one over one minus the value squared.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 1.000 of at most 16. Largest `f32` error: 0.250 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `dual_exp_m1`

- **In plain words:** Gives the exponential minus one of a number and its slope. Use it when you need the exponential minus one and its derivative in one call.
- **Call:** `T` is `f32` or `f64`. Import it from the `dual` module: `ricemath_algebras::dual::dual_exp_m1`.

  ```rust,ignore
  pub fn dual_exp_m1<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&[T; 2]` | 1 (none) | A dual number `[value, slope]`. | Both finite. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. A dual number `[f(value), f'(value) * slope]`.
- **Errors:** The function can give `Error` in these cases: an input is NaN or infinity (`InvalidInput`); the value is outside its domain, or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{dual::dual_exp_m1};
  let x = [0.5_f64, 1.0]; // value, slope
  println!("{:?}", dual_exp_m1(&x)?);
  Ok(())
  ```

  ```text
  [0.6487212707001282, 1.6487212707001282]
  ```

- **Method:** Uses the rule that the slope of the exponential is the exponential.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.970 of at most 16. Largest `f32` error: 0.640 of at most 16. The unit is `epsilon * scale` (see Accuracy).

### `dual_ln_1p`

- **In plain words:** Gives the logarithm of one plus the value of a number and its slope. Use it when you need the logarithm of one plus the value and its derivative in one call. The value must be greater than -1.
- **Call:** `T` is `f32` or `f64`. Import it from the `dual` module: `ricemath_algebras::dual::dual_ln_1p`.

  ```rust,ignore
  pub fn dual_ln_1p<T: Float>(x: &[T; 2]) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `&[T; 2]` | 1 (none) | A dual number `[value, slope]`. | Both finite, and value > -1. |

- **Result:** `Result<[T; 2], Error>`. The unit is 1 (none), except where the text says rad. A dual number `[f(value), f'(value) * slope]`.
- **Errors:** The function can give `Error` in these cases: an input is NaN or infinity (`InvalidInput`); the value is outside its domain, or a step gives no finite number (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{dual::dual_ln_1p};
  let x = [0.5_f64, 1.0]; // value, slope
  println!("{:?}", dual_ln_1p(&x)?);
  Ok(())
  ```

  ```text
  [0.4054651081081644, 0.6666666666666666]
  ```

- **Method:** Uses the rule that the slope of the logarithm of one plus the value is one over one plus the value.
- **Accuracy:** exact rows equal to the reference: not applicable. Largest `f64` error: 0.800 of at most 16. Largest `f32` error: 0.250 of at most 16. The unit is `epsilon * scale` (see Accuracy).

**Matrices, cross product and zero divisors**

### `left_mul_matrix`

- **In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.
- **Call:** `S` is `i64`, `f32` or `f64`.

  ```rust,ignore
  pub fn left_mul_matrix<S: Scalar>(sig: &Signature, a: &[S], out: &mut [S]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `a` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `out` | `&mut [S]` | 1 (none) | Room for the matrix. | At least n * n values, with n = `sig.dim()`. |

- **Result:** `Result<(), Error>`. The unit is 1 (none), except where the text says rad. The matrix in row order, written into `out`.
- **Errors:** The function can give `Error` in these cases: `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); a number gets too big for the type (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, left_mul_matrix};
  let i = [0_i64, 1, 0, 0];
  let mut out = [0_i64; 16];
  left_mul_matrix(&Signature::QUATERNION, &i, &mut out)?;
  println!("{out:?}");
  Ok(())
  ```

  ```text
  [0, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, -1, 0, 0, 1, 0]
  ```

- **Method:** Fills each column with the product of `a` and one basic block.
- **Accuracy:** exact rows equal to the reference: 12. Largest `f64` error: no measurement. Largest `f32` error: no measurement. The unit is `epsilon * scale` (see Accuracy).

### `right_mul_matrix`

- **In plain words:** Gives the matrix that multiplies by `a` on the right.
- **Call:** `S` is `i64`, `f32` or `f64`.

  ```rust,ignore
  pub fn right_mul_matrix<S: Scalar>(sig: &Signature, a: &[S], out: &mut [S]) -> Result<(), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `a` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `out` | `&mut [S]` | 1 (none) | Room for the matrix. | At least n * n values, with n = `sig.dim()`. |

- **Result:** `Result<(), Error>`. The unit is 1 (none), except where the text says rad. The matrix in row order, written into `out`.
- **Errors:** The function can give `Error` in these cases: `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); a number gets too big for the type (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, right_mul_matrix};
  let i = [0_i64, 1, 0, 0];
  let mut out = [0_i64; 16];
  right_mul_matrix(&Signature::QUATERNION, &i, &mut out)?;
  println!("{out:?}");
  Ok(())
  ```

  ```text
  [0, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 0, 0, -1, 0]
  ```

- **Method:** Fills each column with the product of one basic block and `a`.
- **Accuracy:** exact rows equal to the reference: 12. Largest `f64` error: no measurement. Largest `f32` error: no measurement. The unit is `epsilon * scale` (see Accuracy).

### `cross7`

- **In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.
- **Call:** `S` is `i64`, `f32` or `f64`.

  ```rust,ignore
  pub fn cross7<S: Scalar>(u: &[S; 7], v: &[S; 7]) -> Result<[S; 7], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `&[S; 7]` | 1 (none) | A vector of 7 coefficients, in the order e1 to e7. | All finite. |
  | `v` | `&[S; 7]` | 1 (none) | A vector of 7 coefficients, in the order e1 to e7. | All finite. |

- **Result:** `Result<[S; 7], Error>`. The unit is 1 (none), except where the text says rad. Seven numbers, the cross product.
- **Errors:** The function can give `Error` in these cases: `u` or `v` holds NaN or infinity (`InvalidInput`); a product or sum gets too big for the type (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{cross7};
  let u = [1_i64, 0, 0, 0, 0, 0, 0];
  let v = [0_i64, 1, 0, 0, 0, 0, 0];
  println!("{:?}", cross7(&u, &v)?);
  Ok(())
  ```

  ```text
  [0, 0, 1, 0, 0, 0, 0]
  ```

- **Method:** Takes the imaginary part of the octonion product of `(0, u)` and `(0, v)`.
- **Accuracy:** exact rows equal to the reference: 10. Largest `f64` error: no measurement. Largest `f32` error: no measurement. The unit is `epsilon * scale` (see Accuracy).

### `two_term_zero_divisors`

- **In plain words:** Finds pairs of two-term elements whose product is zero. A zero divisor is a nonzero element that gives zero when you multiply it by another nonzero element. Use it to study sedenions and split algebras.
- **Call:** Import it from the `matrix` module: `ricemath_algebras::matrix::two_term_zero_divisors`.

  ```rust,ignore
  pub fn two_term_zero_divisors(sig: &Signature, out: &mut [[i8; 6]]) -> usize
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `out` | `&mut [[i8; 6]]` | none | Room for the pairs. Each pair is `[i, j, s, k, l, t]`. | Any length, also 0. A short slice keeps the first pairs only. |

- **Result:** `usize`. The unit is 1 (none), except where the text says rad. The total number of pairs, as `usize`. The function writes each pair as `[i, j, s, k, l, t]`, which stands for `(e_i + s e_j)(e_k + t e_l) = 0`, with `i < j`, `k < l` and signs `s`, `t` of 1 or -1. It writes only as many pairs as `out` has room for, and it still counts all of them.
- **Errors:** The function can give `Error` in these cases: none. This function returns no `Error`.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, matrix::two_term_zero_divisors};
  let mut pairs = [[0_i8; 6]; 4];
  let count = two_term_zero_divisors(&Signature::SPLIT_COMPLEX, &mut pairs);
  println!("count = {count}");
  println!("first pair = {:?}", pairs[0]);
  Ok(())
  ```

  ```text
  count = 2
  first pair = [0, 1, 1, 0, 1, -1]
  ```

- **Method:** Tries each pair of two-term elements in the order `i, j, s, k, l, t` and tests the product with exact sign arithmetic. It searches only two-term elements, not every possible zero divisor.
- **Accuracy:** exact rows equal to the reference: 18. Largest `f64` error: no measurement. Largest `f32` error: no measurement. The unit is `epsilon * scale` (see Accuracy).

### `is_zero_divisor_pair`

- **In plain words:** Tells you if two nonzero elements multiply to zero. Use it to check a candidate pair of zero divisors.
- **Call:** `S` is `i64`, `f32` or `f64`. Import it from the `matrix` module: `ricemath_algebras::matrix::is_zero_divisor_pair`.

  ```rust,ignore
  pub fn is_zero_divisor_pair<S: Scalar>(sig: &Signature, a: &[S], b: &[S]) -> Result<bool, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `&Signature` | 1 (none) | The algebra. | 0 to 6 doublings. Then n = `sig.dim()` is 1 to 64. |
  | `a` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |
  | `b` | `&[S]` | 1 (none) | An element. | Exactly n = `sig.dim()` finite coefficients. |

- **Result:** `Result<bool, Error>`. The unit is 1 (none), except where the text says rad. `true` if the product `a b` is zero. It is `false` when `a` or `b` is zero.
- **Errors:** The function can give `Error` in these cases: `a` or `b` has the wrong length or holds NaN or infinity (`InvalidInput`, the message names `a` first, then `b`); a product or sum gets too big for the type (`NoValue`). To fix it, change the input that the message names and call again.
- **Example:** This call uses realistic values. It prints the text below the code.

  ```rust
  use ricemath_algebras::{Signature, matrix::is_zero_divisor_pair};
  let a = [1_i64, 1];
  let b = [1_i64, -1];
  println!("{}", is_zero_divisor_pair(&Signature::SPLIT_COMPLEX, &a, &b)?);
  Ok(())
  ```

  ```text
  true
  ```

- **Method:** Multiplies `a` and `b` with checked arithmetic and tests each coefficient for exact zero.
- **Accuracy:** exact rows equal to the reference: 6. Largest `f64` error: no measurement. Largest `f32` error: no measurement. The unit is `epsilon * scale` (see Accuracy).

## Errors

`Error` is a non-exhaustive enum with two variants:

- `InvalidInput { name, reason }`: an invalid signature, basis index, element length, output capacity, or nonfinite float input. A negative `rho` in `split_from_polar` also gives this variant. The functions check inputs in argument order.
- `NoValue { reason }`: an integer overflow, a nonfinite arithmetic result, or an operation outside its mathematical domain. Examples are a zero-norm inverse, a split polar form outside the right sector, and `dual_sqrt` or `dual_powf` with a nonpositive real part.

For `ln`, zero and negative real elements have no value. With a negative vector norm, the real part must be larger than the vector magnitude. With a zero vector norm, the real part must be positive. `powf` has the same limits.
Checked arithmetic can reject an intermediate value that overflows, even if a different order of operations would fit.
After an error, do not use the contents of the output.

## Number types

`Signature` supports up to `MAX_LEVELS = 6` doublings (`MAX_DIM = 64`). Each gamma is in `{-1, 0, 1}`.
Use a named signature such as `QUATERNION`, `OCTONION`, `SPLIT_COMPLEX` or `DUAL`, or make one with `Signature::new`.

`Scalar` supports checked `i64`, `f32` and `f64`. `Float` supports `f32` and `f64`. Division, elementary functions and conversions that need halves use `Float`.
Calculations use the caller type, including the `libm` f32 entry points.
`ln` converts `core::f64::consts::LN_2` to the caller type before it multiplies. `powf` has the same step.
No current formula uses published f64 approximation coefficients that need promoted evaluation.
Promotion is necessary only for a formula that identifies such coefficients, not for every elementary function.

Select the float precision with typed inputs such as `[0.0_f32; 2]` or `[0.0_f64; 2]`.
Dual arrays store `[a, b]`. The result is `[f(a), b f'(a)]`. Use `b = 1` to get the derivative itself.
Element slices must have exactly `sig.dim()` coefficients. Output slices must hold at least that many values, or `n*n` values for multiplication matrices.
Fixed-array functions use the lengths in their signatures.

The crate allocates nothing and forbids unsafe code. It uses `libm` through `Float` for elementary functions.

## Accuracy

The library was compared with independent values from exact arithmetic and from 60-digit and 90-digit calculations. The check covers all 55 functions.

- It replays 1,453 integer rows (1,249 equal the reference value, 204 give an expected error), 1,244 `f32` rows and 1,255 `f64` rows (313 expected errors each).
- The first 36 functions have 1,387 integer rows (1,195 equal, 192 expected errors), 971 `f32` rows and 982 `f64` rows (242 expected errors each).
- The reference values come from exact fraction arithmetic and from the Python package mpmath at 60 digits. 70 integer rows also have a second value from sympy or Python complex numbers where that is possible.
- A second, independent set of checks uses other basis rules, identities and 90-digit methods. The library tests also check algebra identities.
- More tables give extra integer and float rows for the 19 functions that came later. The report replays these rows too.

A float component passes when `abs(result - reference) <= k * epsilon * scale`. Each row has its own scale and factor `k`.
The largest errors are 1.279 (`f32`) and 1.898 (`f64`), in units of `epsilon * scale`.
These numbers are measurements of the test rows. They are not a bound for all inputs.

- [The validation report](https://github.com/ricemath/ricemath-algebras/blob/main/docs/validation-report.json) lists every measurement.
- [examples/validation_report.rs](https://github.com/ricemath/ricemath-algebras/blob/main/examples/validation_report.rs) shows the replay details. One documented exception is a matrix row with the smallest `i64`.
- [tools/gate.sh](https://github.com/ricemath/ricemath-algebras/blob/main/tools/gate.sh) checks the report, tests both feature modes and builds the documentation.

## Sources

The code is new. It follows the mathematics of the Cayley-Dickson construction. No code of another algebra library was read, copied or ported.
The test values come from the Python packages mpmath, numpy and sympy. Their documentation was used. The authors did not read their source code.
The books and papers that the function records cite are R. D. Schafer, *An Introduction to Nonassociative Algebras*, and J. C. Baez, *The Octonions*, *Bulletin of the AMS* (2002).
The table of citations, with what was read for each, is in [PROVENANCE.md](https://github.com/ricemath/ricemath-algebras/blob/main/PROVENANCE.md). Where that table says `none`, no text of the source was read.

Licence: `MIT OR Apache-2.0`, as declared in [Cargo.toml](https://github.com/ricemath/ricemath-algebras/blob/main/Cargo.toml). See [NOTICE](https://github.com/ricemath/ricemath-algebras/blob/main/NOTICE).

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-algebras/blob/main/CHANGELOG.md).

### Next release

- The README has a section for every function, with an example and its printed result.

### 0.1.1 (2026-12-08)

- The README of the crate is written for users: what the crate does, how to install it and an example.

### 0.1.0 (2026-12-07)

- First release of the crate `ricemath-algebras` on crates.io.
- Algebras: `Signature` picks an algebra with up to 6 doublings (up to 64 parts). The coefficient types are `i64`, `f32` and `f64`, with checked operations.
- Products and norms, algebra tests, division, exponentials, split-complex numbers, split quaternions, dual numbers, matrices and the 7D cross product.
- All 36 functions are at the crate root. The crate has no allocation and no unsafe code. It works with `no_std`. `libm` is the only dependency.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-algebras/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

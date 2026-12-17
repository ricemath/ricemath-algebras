# ricemathalgebras

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#vb)

## What the library does

This library does arithmetic with numbers that have more than one part. A complex number has two
parts. A quaternion has four. You use such numbers to describe turns in space, motion in
space-time and slopes of curves. The R package gives you the product, the inverse, the
exponential and more, for 1 to 64 parts. It calls the same C library as the other languages, so
the answers agree with them.

## Install

Build the C library once, then install the package from the folder `r`:

```
cargo build --release -p ricemath-algebras-capi
R CMD INSTALL r
```

The package needs R, a C compiler and the package `testthat` (only to run the tests).

## Quick start

An element is a plain numeric vector. The signature is a vector of -1, 0 and 1 that picks the
algebra. The signature `c(-1, -1)` gives the quaternions, which have 4 parts.

```r
library(ricemathalgebras)
rm_mul(c(-1, -1), c(1, 3, -4, -3), c(7, -4, -1, 3))
```

Output:

```
[1]  24   2 -26 -37
```

## How to read an error

A call with a wrong input stops with an R error. You can catch it with `tryCatch`. The message
starts with `ricemathalgebras:`, then the name of the function, then the kind of error:

- `invalid_input`: an input is wrong, such as a wrong length or NaN. Correct the input.
- `no_value`: the inputs are right, but the answer does not exist, such as the inverse of zero.

When the library names the argument, the message also gives its position, counted from 1.

```r
tryCatch(rm_norm(integer(0), 4294967296), error = function(e) conditionMessage(e))
```

## Functions

Each function name starts with `rm_`. In R you do not give room for the answer: the function
returns it. A matrix result is a matrix of R. A test result is `TRUE` or `FALSE`.

### basis_product

**In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.

**R call:** `rm_basis_product(sig, i, j)`

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `i`, `j`: the numbers of the two blocks, each from 0 up to `sig.dim() - 1`

**Result:** A sign (+1 or -1, or 0 when the algebra has a zero square) and the number of the block that results.

**It fails when:** `i` or `j` is outside its range (`InvalidInput`).

### mul

**In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.

**R call:** `rm_mul(sig, a, b)`

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `b`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)

**Result:** The product, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a number gets too big for the type, or a step gives no finite number (`NoValue`).

### conj

**In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.

**R call:** `rm_conj(sig, a)`

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)

**Result:** The conjugate, written into `out`.

**It fails when:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); an `i64` part is the smallest `i64` and cannot change sign (`NoValue`).

### norm

**In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.

**R call:** `rm_norm(sig, a)`

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)

**Result:** One number, the norm of `a`.

**It fails when:** `a` has the wrong length or holds NaN or infinity (`InvalidInput`); a square or a sum gets too big (`NoValue`).

### inverse

**In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.

**R call:** `rm_inverse(sig, a)`

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element that is not zero and has a norm that is not zero (`f32` or `f64`), a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)

**Result:** The inverse, written into `out`.

**It fails when:** an input is invalid or `out` is too short (`InvalidInput`); `a` is zero, its norm is zero, or a step gives no finite number (`NoValue`).

### div_right

**In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.

**R call:** `rm_div_right(sig, a, b)`

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element (`f32` or `f64`), a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `b`: an element that can be inverted, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)

**Result:** The quotient, written into `out`.

**It fails when:** an input is invalid or `out` is too short (`InvalidInput`); `b` has no inverse or a step gives no finite number (`NoValue`).

### div_left

**In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.

**R call:** `rm_div_left(sig, a, b)`

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element (`f32` or `f64`), a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `b`: an element that can be inverted, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)

**Result:** The quotient, written into `out`.

**It fails when:** an input is invalid or `out` is too short (`InvalidInput`); `b` has no inverse or a step gives no finite number (`NoValue`).

### commutator

**In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.

**R call:** `rm_commutator(sig, a, b)`

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `b`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)

**Result:** `a*b - b*a`, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a number gets too big for the type, or a step gives no finite number (`NoValue`).

### associator

**In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.

**R call:** `rm_associator(sig, a, b, c)`

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `b`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `c`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)

**Result:** `(a*b)*c - a*(b*c)`, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a number gets too big for the type, or a step gives no finite number (`NoValue`).

### is_commutative

**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.

**R call:** `rm_is_commutative(sig)`

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.

### is_associative

**In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.

**R call:** `rm_is_associative(sig)`

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.

### is_alternative

**In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.

**R call:** `rm_is_alternative(sig)`

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.

### is_flexible

**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

**R call:** `rm_is_flexible(sig)`

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.

### is_composition

**In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.

**R call:** `rm_is_composition(sig)`

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.

### exp

**In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.

**R call:** `rm_exp(sig, a)`

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)

**Result:** The exponential, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a step gives no finite number (`NoValue`).

### ln

**In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.

**R call:** `rm_ln(sig, a)`

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element that has a logarithm, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)

**Result:** The logarithm, written into `out`.

**It fails when:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); `a` is zero, a negative real number, or outside the set where the logarithm exists, or a step gives no finite number (`NoValue`).

### powf

**In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.

**R call:** `rm_powf(sig, a, p)`

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element that has a logarithm, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `p`: the power, one finite real number (no unit)

**Result:** `a` to the power `p`, written into `out`.

**It fails when:** `a` or `p` is invalid, or `out` is too short (`InvalidInput`); `ln` fails for `a`, or a step gives no finite number (`NoValue`).

### split_polar

**In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.

**R call:** `rm_split_polar(z)`

**Inputs:**
- `z`: `[z0, z1]`, two finite numbers with the same unit; `z0` must be greater than `|z1|`

**Result:** `[rho, phi]`: the radius (same unit as `z`) and the rapidity (no unit; not an ordinary angle).

**It fails when:** `z` holds NaN or infinity (`InvalidInput`); `z0 <= |z1|`, or a step gives no finite number (`NoValue`).

### split_from_polar

**In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.

**R call:** `rm_split_from_polar(rho, phi)`

**Inputs:**
- `rho`: radius, finite, 0 or more
- `phi`: rapidity, finite, no unit

**Result:** `[rho*cosh(phi), rho*sinh(phi)]`.

**It fails when:** `rho` is negative, or `rho` or `phi` is NaN or infinity (`InvalidInput`); `phi` is so large that the result overflows (`NoValue`).

### to_null_basis

**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

**R call:** `rm_to_null_basis(z)`

**Inputs:**
- `z`: `[z0, z1]`, two finite numbers

**Result:** `[z0 + z1, z0 - z1]`.

**It fails when:** `z` holds NaN or infinity (`InvalidInput`); a sum gets too big for the type (`NoValue`).

### from_null_basis

**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

**R call:** `rm_from_null_basis(z)`

**Inputs:**
- `p`: `[p0, p1]`, two finite numbers (`f32` or `f64`)

**Result:** `[(p0 + p1)/2, (p0 - p1)/2]`.

**It fails when:** `p` holds NaN or infinity (`InvalidInput`); a step gives no finite number (`NoValue`).

### split_quaternion_to_matrix

**In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.

**R call:** `rm_split_quaternion_to_matrix(z)`

**Inputs:**
- `q`: `[q0, q1, q2, q3]`, four finite numbers (no unit)

**Result:** Four numbers, the matrix in row order.

**It fails when:** `q` holds NaN or infinity (`InvalidInput`); a sum or difference gets too big for the type (`NoValue`).

### split_quaternion_from_matrix

**In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.

**R call:** `rm_split_quaternion_from_matrix(z)`

**Inputs:**
- `m`: four finite numbers, a matrix in row order (`f32` or `f64`)

**Result:** The four parts of the split quaternion.

**It fails when:** `m` holds NaN or infinity (`InvalidInput`); a step gives no finite number (`NoValue`).

### split_quaternion_kind

**In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.

**R call:** `rm_split_quaternion_kind(z)`

**Inputs:**
- `q`: `[q0, q1, q2, q3]`, four finite numbers; `q0` does not change the answer

**Result:** 1, 0 or -1.

**It fails when:** `q` holds NaN or infinity (`InvalidInput`); a square or a subtraction gets too big for the type (`NoValue`).

### dual_sin

**In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.

**R call:** `rm_dual_sin(x)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

### dual_cos

**In plain words:** Gives the cosine of a number and its slope.

**R call:** `rm_dual_cos(x)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

### dual_tan

**In plain words:** Gives the tangent of a number and its slope.

**R call:** `rm_dual_tan(x)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

### dual_sinh

**In plain words:** Gives the hyperbolic sine of a number and its slope.

**R call:** `rm_dual_sinh(x)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

### dual_cosh

**In plain words:** Gives the hyperbolic cosine of a number and its slope.

**R call:** `rm_dual_cosh(x)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

### dual_tanh

**In plain words:** Gives the hyperbolic tangent of a number and its slope.

**R call:** `rm_dual_tanh(x)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

### dual_atan

**In plain words:** Gives the angle whose tangent is the number, and its slope.

**R call:** `rm_dual_atan(x)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

### dual_sqrt

**In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.

**R call:** `rm_dual_sqrt(x)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`); the value is 0 or less, or a step gives no finite number (`NoValue`).

### dual_powf

**In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.

**R call:** `rm_dual_powf(x, p)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit); the value must be greater than 0
- `p`: the power, one finite real number

**Result:** A dual number `[value^p, p * value^(p-1) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`); the value is 0 or less, or a step gives no finite number (`NoValue`).

### left_mul_matrix

**In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.

**R call:** `rm_left_mul_matrix(sig, a)`

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)

**Result:** The matrix in row order, written into `out`.

**It fails when:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); a number gets too big for the type (`NoValue`).

### right_mul_matrix

**In plain words:** Gives the matrix that multiplies by `a` on the right.

**R call:** `rm_right_mul_matrix(sig, a)`

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)

**Result:** The matrix in row order, written into `out`.

**It fails when:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); a number gets too big for the type (`NoValue`).

### cross7

**In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.

**R call:** `rm_cross7(u, v)`

**Inputs:**
- `u`, `v`: each seven finite numbers, in the order `e1` to `e7`

**Result:** Seven numbers, the cross product.

**It fails when:** `u` or `v` holds NaN or infinity (`InvalidInput`); a product or sum gets too big for the type (`NoValue`).

## Release notes

**Unreleased**

- First version of the R package.
- Plain-language pages explain the library and its functions.

## Source

The source of this package is in the folder
[r](https://github.com/ricemath/ricemath-algebras/tree/main/r).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

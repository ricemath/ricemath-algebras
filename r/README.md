# ricemathalgebras

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#vb)

## What the library does

This library does arithmetic with quaternions, octonions, sedenions and other numbers that have more than one part.

- A complex number has 2 parts, a quaternion has 4, an octonion has 8 and a sedenion has 16.
- You use such numbers to describe turns in space, motion in space-time and slopes of curves.
- The R package gives you the product, the inverse, the exponential and more, for 1 to 64 parts.
- It calls the same C library as the other languages, so the answers agree with them.

## Install

Build the C library once, then install the package from the folder `r`:

```
cargo build --release -p ricemath-algebras-capi
R CMD INSTALL r
```

The package needs R, a C compiler and the package `testthat` (only to run the tests).

To run the tests, install the package and run `testthat::test_dir("r/tests/testthat")`. The reference rows that test 64-bit integer overflow are not replayed: the R package works in doubles, which have no such limit.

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

## Exact values, bounds, uncertainty and rotations

A fraction is text `"n/d"`. A list of bounds is a matrix with two columns, lo and hi. The optional argument `std_dev` is a list of the covariances of the inputs; with it a call answers `list(value, covariance)`. Big fractions are text of any size. A call that fails stops with an R error that names the kind.

### ratio_new

**In plain words:** Puts a fraction in lowest terms. You need it before you compare two exact fractions.

**R call:** `rm_ratio_new(x)`

**Inputs:**
- the numerator and the denominator, whole numbers (no unit)

**Result:** The fraction in lowest terms, with a positive denominator.

**It fails when:** the denominator is 0, or a number gets too big (invalid input).

### ratio_inverse

**In plain words:** Gives the exact inverse 1/x of a fraction. You need it when a rounded inverse is not good enough.

**R call:** `rm_ratio_inverse(x)`

**Inputs:**
- the fraction x (the unit of the result is the inverse of the unit of x)

**Result:** The exact inverse, in lowest terms.

**It fails when:** x is zero (no value).

### exact_mul

**In plain words:** Multiplies two elements of an algebra with exact fractions. You need it to check a rounded product.

**R call:** `rm_exact_mul(sig, a, b)`

**Inputs:**
- `sig`: the algebra, 0 to 6 values, each -1, 0 or 1
- `a`, `b`: elements, each exactly 2^n fractions (the unit of the result is the product of the units)

**Result:** The exact product, 2^n fractions.

**It fails when:** an input has the wrong length (invalid input), or a number gets too big (no value).

### exact_conj

**In plain words:** Flips the sign of every part of an element except the real part, with exact fractions.

**R call:** `rm_exact_conj(sig, a)`

**Inputs:**
- `sig`: the algebra
- `a`: an element, 2^n fractions (same unit as the result)

**Result:** The exact conjugate.

**It fails when:** an input has the wrong length (invalid input), or a number gets too big (no value).

### exact_norm

**In plain words:** Gives the exact squared size of an element.

**R call:** `rm_exact_norm(sig, a)`

**Inputs:**
- `sig`: the algebra
- `a`: an element, 2^n fractions (the unit of the result is the square of the unit of a)

**Result:** One exact fraction.

**It fails when:** an input has the wrong length (invalid input), or a number gets too big (no value).

### big_ratio_normalize

**In plain words:** Puts a fraction of any size, written as text, in lowest terms. You need it when 64 or 128 bits are too small.

**R call:** `rm_big_ratio_normalize(x)`

**Inputs:**
- `x`: decimal text `p/q` or `p`, with q above 0 (no unit)

**Result:** Text `p/q` in lowest terms.

**It fails when:** the text is not a fraction (invalid input).

### big_ratio_quotient

**In plain words:** Divides two big fractions that are written as text, exactly.

**R call:** `rm_big_ratio_quotient(x, y)`

**Inputs:**
- `x`, `y`: decimal text `p/q` or `p`

**Result:** Text of x/y in lowest terms.

**It fails when:** the text is not a fraction (invalid input), or y is 0 (no value).

### interval_mul

**In plain words:** Multiplies two elements whose parts are bounds [lo, hi]. The result holds the product of every pair of values in the bounds, so it holds every bracketing.

**R call:** `rm_interval_mul(sig, a, b)`

**Inputs:**
- `sig`: the algebra
- `a`, `b`: elements, each 2^n bounds of finite numbers with lo not above hi (the unit of the result is the product of the units)

**Result:** 2^n bounds.

**It fails when:** an input has the wrong length or a bad bound (invalid input), or a bound is not finite (no value).

### interval_inverse

**In plain words:** Gives bounds that hold the inverse of every element inside the bounds.

**R call:** `rm_interval_inverse(sig, a)`

**Inputs:**
- `sig`: the algebra
- `a`: an element of 2^n bounds (the unit of the result is the inverse of the unit of a)

**Result:** 2^n bounds.

**It fails when:** the bounds of the squared size hold 0 (no value).

### interval_norm

**In plain words:** Gives bounds on the squared size of an element.

**R call:** `rm_interval_norm(sig, a)`

**Inputs:**
- `sig`: the algebra
- `a`: an element of 2^n bounds (the unit of the result is the square of the unit of a)

**Result:** One bound [lo, hi].

**It fails when:** an input has the wrong length (invalid input).

### check_expression

**In plain words:** Checks a list of expression steps.

**R call:** `rm_check_expression(steps, input_count)`

**Inputs:**
- `steps`: integer step codes (`k >= 0` is input `k`; -1 Mul, -2 Add, -3 Sub, -4 Neg, -5 Conj, -6 Inv); `input_count`: the number of inputs

**Result:** The stack size, one number.

**It fails when:** a step is wrong (invalid input).

### left_bracketing, right_bracketing, balanced_bracketing

**In plain words:** Gives the step codes of one bracketing of n factors.

**R call:** `rm_left_bracketing(n)`, `rm_right_bracketing(n)`, `rm_balanced_bracketing(n)`

**Inputs:**
- `n`: the number of factors, at least 1

**Result:** An integer vector of 2n - 1 step codes. `rm_bracketing_length(n)` gives that length.

**It fails when:** `n` is 0 (invalid input).

### bracketing_count

**In plain words:** Counts the bracketings of n factors (a Catalan number).

**R call:** `rm_bracketing_count(n)`

**Inputs:**
- `n`: the number of factors

**Result:** One number.

**It fails when:** `n` is 0 or the count does not fit 64 bits (no value).

### next_bracketing

**In plain words:** Gives the next bracketing after `word`.

**R call:** `rm_next_bracketing(word)`

**Inputs:**
- `word`: step codes of a bracketing

**Result:** The next integer vector, or NULL when `word` is the last one.

**It fails when:** `word` is not a bracketing (invalid input).

### conj_interval

**In plain words:** Gives bounds that hold the conjugate.

**R call:** `rm_conj_interval(sig, a)`

**Inputs:**
- `sig`: the algebra; `a`: an element of 2^n bounds

**Result:** 2^n bounds.

**It fails when:** an input has the wrong length (invalid input).

### associator_interval

**In plain words:** Gives bounds that hold the associator (a b) c - a (b c).

**R call:** `rm_associator_interval(sig, a, b, c)`

**Inputs:**
- `sig`: the algebra; `a`, `b`, `c`: elements of 2^n bounds

**Result:** 2^n bounds.

**It fails when:** an input has the wrong length (invalid input), or a bound is not finite (no value).

### evaluate_interval

**In plain words:** Evaluates an expression with bounds as inputs.

**R call:** `rm_evaluate_interval(sig, steps, inputs)`

**Inputs:**
- `sig`: the algebra; `steps`: step codes; `inputs`: a list of elements of 2^n bounds

**Result:** 2^n bounds.

**It fails when:** the steps or inputs are wrong (invalid input), or an inverse has a norm that holds 0 (no value).

### product_all_orders_interval

**In plain words:** Gives bounds that hold the product in every bracketing.

**R call:** `rm_product_all_orders_interval(sig, factors)`

**Inputs:**
- `sig`: the algebra; `factors`: a list of elements of 2^n bounds

**Result:** 2^n bounds.

**It fails when:** there is no factor or one has the wrong length (invalid input).

### quaternion_mul

**In plain words:** Fast product of two quaternions.

**R call:** `rm_quaternion_mul(a, b)`

**Inputs:**
- `a`, `b`: four finite numbers each (no unit)

**Result:** Four numbers, the same bits as the general product.

**It fails when:** an input has the wrong length, or holds NaN or infinity (invalid input).

### octonion_mul

**In plain words:** Fast product of two octonions.

**R call:** `rm_octonion_mul(a, b)`

**Inputs:**
- `a`, `b`: eight finite numbers each

**Result:** Eight numbers.

**It fails when:** an input has the wrong length, or holds NaN or infinity (invalid input).

### split_octonion_mul

**In plain words:** Fast product of two split octonions.

**R call:** `rm_split_octonion_mul(a, b)`

**Inputs:**
- `a`, `b`: eight finite numbers each

**Result:** Eight numbers.

**It fails when:** an input has the wrong length, or holds NaN or infinity (invalid input).

### octonion_table_product

**In plain words:** Tells the sign and the block of the product of two basic octonions in one of two sign tables (0 doubling, 1 cycling).

**R call:** `rm_octonion_table_product(table, i, j)`

**Inputs:**
- `table`: 0 or 1
- `i`, `j`: block numbers from 0 to 7

**Result:** A sign (+1 or -1) and a block number.

**It fails when:** a number is outside its range (invalid input).

### from_axis_angle

**In plain words:** Makes the unit quaternion of a turn about an axis.

**R call:** `rm_from_axis_angle(axis, angle)`

**Inputs:**
- `axis`: three numbers
- `angle`: the turn in radian

**Result:** Four numbers (w, x, y, z).

**It fails when:** the axis is zero or a number is not finite (invalid input).

### rotate

**In plain words:** Turns a vector by a unit quaternion. With std_dev it also gives the covariance of the result.

**R call:** `rm_rotate(q, v, std_dev = NULL)`

**Inputs:**
- `q`: a unit quaternion (w, x, y, z)
- `v`: a vector of three numbers
- `std_dev`: the 3 by 3 covariances of q and v (the angle squared; the unit of v squared)

**Result:** Three numbers, and with std_dev also a 3 by 3 covariance.

**It fails when:** q is not a unit quaternion or a covariance has the wrong size (invalid input).

### rotation_to_matrix

**In plain words:** Gives the 3 by 3 matrix of a rotation.

**R call:** `rm_rotation_to_matrix(q)`

**Inputs:**
- `q`: a unit quaternion

**Result:** Nine numbers, row by row.

**It fails when:** q is not a unit quaternion (invalid input).

### rotation_from_matrix

**In plain words:** Gives the unit quaternion of a rotation matrix.

**R call:** `rm_rotation_from_matrix(...)`

**Inputs:**
- `matrix`: nine numbers, row by row (a 3 by 3 rotation matrix)

**Result:** A unit quaternion.

**It fails when:** the matrix is not a rotation matrix (invalid input).

### to_axis_angle

**In plain words:** Gives the axis and the angle of a rotation.

**R call:** `rm_to_axis_angle(...)`

**Inputs:**
- `q`: a unit quaternion

**Result:** The unit axis (3 numbers) and the angle in radian.

**It fails when:** q is not a unit quaternion (invalid input).

### from_rotation_vector

**In plain words:** Gives the unit quaternion of a rotation vector.

**R call:** `rm_from_rotation_vector(...)`

**Inputs:**
- `vector`: three numbers; its length is the angle in radian

**Result:** A unit quaternion.

**It fails when:** an input is not finite (invalid input).

### to_rotation_vector

**In plain words:** Gives the rotation vector of a rotation.

**R call:** `rm_to_rotation_vector(...)`

**Inputs:**
- `q`: a unit quaternion

**Result:** Three numbers; the length is the angle in radian.

**It fails when:** q is not a unit quaternion (invalid input).

### from_euler

**In plain words:** Gives the unit quaternion of three Euler angles.

**R call:** `rm_from_euler(...)`

**Inputs:**
- `angles`: three angles in radian
- `order`: the turn order (a name such as `"xyz"` or `"zxz"`)

**Result:** A unit quaternion.

**It fails when:** an angle is not finite or the order is not known (invalid input).

### to_euler

**In plain words:** Gives the three Euler angles of a rotation and a flag for gimbal lock.

**R call:** `rm_to_euler(...)`

**Inputs:**
- `q`: a unit quaternion
- `order`: the turn order (a name such as `"xyz"` or `"zxz"`)

**Result:** Three angles in radian and the gimbal lock flag.

**It fails when:** q is not a unit quaternion or the order is not known (invalid input).

### mean_rotation

**In plain words:** Gives the weighted mean of up to 64 rotations.

**R call:** `rm_mean_rotation(...)`

**Inputs:**
- `quaternions`: unit quaternions (one in each row of a matrix)
- `weights`: one weight for each quaternion, not negative, with a positive sum

**Result:** A unit quaternion.

**It fails when:** an input is not valid (invalid input).

### angle_between

**In plain words:** Gives the angle between two rotations.

**R call:** `rm_angle_between(a, b)`

**Inputs:**
- `a`, `b`: unit quaternions

**Result:** One number, in radian.

**It fails when:** an input is not a unit quaternion (invalid input).

### slerp

**In plain words:** Moves along the shortest turn from one rotation to another.

**R call:** `rm_slerp(a, b, t)`

**Inputs:**
- `a`, `b`: unit quaternions
- `t`: a number from 0 to 1

**Result:** A unit quaternion.

**It fails when:** an input is not valid (invalid input).

### compose

**In plain words:** Joins two rotations. With std_dev it also gives the covariance.

**R call:** `rm_compose(a, b, std_dev = NULL)`

**Inputs:**
- `a`, `b`: unit quaternions
- `std_dev`: the two 3 by 3 covariances (the angle squared)

**Result:** Four numbers, and with std_dev a 3 by 3 covariance.

**It fails when:** an input is not valid (invalid input).

### inverse_rotation

**In plain words:** Gives the opposite rotation. With std_dev it also gives the covariance.

**R call:** `rm_inverse_rotation(q, std_dev = NULL)`

**Inputs:**
- `q`: a unit quaternion
- `std_dev`: the 3 by 3 covariance of q (the angle squared)

**Result:** Four numbers, and with std_dev a 3 by 3 covariance.

**It fails when:** q is not valid (invalid input).

### mul_std_dev

**In plain words:** Multiplies two elements and gives the covariance of the product.

**R call:** `rm_mul_std_dev(sig, a, b, std_dev = NULL)`

**Inputs:**
- `sig`: the algebra
- `a`, `b`: elements of 2^n numbers
- `std_dev`: the two n by n covariances (the unit of a squared and of b squared)

**Result:** The product and its covariance.

**It fails when:** an input has the wrong length (invalid input).

### associator_exact

**In plain words:** Gives the exact associator (a b) c - a (b c).

**R call:** `rm_associator_exact(sig, a, b, c)`

**Inputs:**
- `sig`: the algebra
- `a`, `b`, `c`: elements of 2^n fractions, each as text "n/d"

**Result:** A character vector of 2^n fractions.

**It fails when:** an input has the wrong length or a bad fraction (invalid input), or a step overflows (no value).

### inverse_exact

**In plain words:** Gives the exact inverse of an element.

**R call:** `rm_inverse_exact(sig, a)`

**Inputs:**
- `sig`: the algebra
- `a`: elements of 2^n fractions, each as text "n/d"

**Result:** A character vector of 2^n fractions.

**It fails when:** the length is wrong (invalid input) or the norm is 0 (no value).

### div_right_exact

**In plain words:** Divides a by b exactly, with b on the right: a inverse(b).

**R call:** `rm_div_right_exact(sig, a, b)`

**Inputs:**
- `sig`: the algebra
- `a`, `b`: elements of 2^n fractions, each as text "n/d"

**Result:** A character vector of 2^n fractions.

**It fails when:** the length is wrong (invalid input) or b has no inverse (no value).

### div_left_exact

**In plain words:** Divides a by b exactly, with b on the left: inverse(b) a.

**R call:** `rm_div_left_exact(sig, a, b)`

**Inputs:**
- `sig`: the algebra
- `a`, `b`: elements of 2^n fractions, each as text "n/d"

**Result:** A character vector of 2^n fractions.

**It fails when:** the length is wrong (invalid input) or b has no inverse (no value).

### zero_divisor_quartic

**In plain words:** Gives the exact quartic of a sedenion; it is 0 only for a zero divisor or zero.

**R call:** `rm_zero_divisor_quartic(v)`

**Inputs:**
- `v`: 16 fractions as text

**Result:** One fraction as text.

**It fails when:** v does not have 16 fractions (invalid input) or a step overflows (no value).

### left_determinant

**In plain words:** Gives the exact determinant of the left multiplication matrix of a sedenion.

**R call:** `rm_left_determinant(v)`

**Inputs:**
- `v`: 16 fractions as text

**Result:** One fraction as text.

**It fails when:** v does not have 16 fractions (invalid input) or a step overflows (no value).

### div_right_u

**In plain words:** Gives the right quotient a inverse(b) and its covariance.

**R call:** `rm_div_right_u(sig, a, b, std_dev)`

**Inputs:**
- `sig`: the algebra
- `a`, `b`: elements of 2^n numbers
- `std_dev`: a list of the two n by n covariances

**Result:** A list with `value` and `covariance`.

**It fails when:** an input has the wrong length or b has no inverse (invalid input or no value).

### div_left_u

**In plain words:** Gives the left quotient inverse(b) a and its covariance.

**R call:** `rm_div_left_u(sig, a, b, std_dev)`

**Inputs:**
- `sig`: the algebra
- `a`, `b`: elements of 2^n numbers
- `std_dev`: a list of the two n by n covariances

**Result:** A list with `value` and `covariance`.

**It fails when:** an input has the wrong length or b has no inverse (invalid input or no value).

### evaluate_u

**In plain words:** Runs a postfix expression and gives the covariance of the result. An input used twice is one variable.

**R call:** `rm_evaluate_u(sig, steps, inputs, std_dev)`

**Inputs:**
- `sig`: the algebra
- `steps`: whole numbers; k >= 0 pushes input k, -1 mul, -2 add, -3 sub, -4 neg, -5 conj, -6 inv
- `inputs`: a list of elements
- `std_dev`: a list with one covariance for each input

**Result:** A list with `value` and `covariance`.

**It fails when:** the expression is bad or a covariance has the wrong size (invalid input).

### Three examples

An exact inverse:

```r
rm_ratio_inverse("-3/8")
#> "-8/3"
```

A bound over all bracketings. The bound of `(a b) c` and the bound of `a (b c)` both hold the true product, so the value is inside both:

```r
sig <- c(-1L, -1L, -1L)
a <- matrix(c(0.9, 1.1), 8, 2, byrow = TRUE); b <- a; c3 <- a
left  <- rm_interval_mul(sig, rm_interval_mul(sig, a, b), c3)
right <- rm_interval_mul(sig, a, rm_interval_mul(sig, b, c3))
all(left[, 1] <= right[, 2] & right[, 1] <= left[, 2])
#> TRUE
```

A rotation with uncertainty (a quarter turn about z, input covariance 0.01 for the angle):

```r
q <- rm_from_axis_angle(c(0, 0, 1), pi / 2)
r <- rm_rotate(q, c(1, 0, 0), std_dev = list(0.01 * diag(3), matrix(0, 3, 3)))
r$value        # about 0 1 0, in the unit of v
r$covariance   # 3 by 3, the unit of v squared
```

## Integral octonions, zero divisors and octonion symmetries

An integral element holds **doubled coordinates** (the value 1/2 is the number 1): 4 numbers for a
Hurwitz quaternion, 8 for an integral octonion of a given `order`. Values are whole numbers of at
most 2^53 and have no unit. A flag is `TRUE` or `FALSE`. A matrix of 8 by 8 goes in as 64 numbers row
by row (or as a matrix) and comes out as an 8 by 8 matrix. Angles are in radians. A wrong length or
value stops with `invalid_input`; a result that does not fit stops with `no_value`.

| Function | Inputs | Result |
|---|---|---|
| `rm_is_hurwitz(x)`, `rm_is_integral_octonion(order, x)` | element | flag |
| `rm_hurwitz_mul(a, b)`, `rm_integral_octonion_mul(order, a, b)` | two elements | element |
| `rm_hurwitz_norm(a)`, `rm_octonion_norm(order, a)` | element | norm (whole number) |
| `rm_hurwitz_count(n)`, `rm_octonion_count(n)` | norm `n` | number of elements of that norm |
| `rm_hurwitz_for_each(n)`, `rm_octonion_for_each(order, n)` | norm `n` | matrix, one element per row |
| `rm_hurwitz_unit(index)`, `rm_octonion_unit(order, index)` | index | unit element |
| `rm_hurwitz_nearest(p)`, `rm_octonion_nearest(order, p)` | point (doubles) | nearest integral element |
| `rm_hurwitz_nearest_exact(num, den)`, `rm_octonion_nearest_exact(order, num, den)` | point `num/den` | nearest integral element |
| `rm_hurwitz_div_rem_right/left(a, b)`, `rm_octonion_div_rem_right/left(order, a, b)` | two elements | `list(quotient, remainder)` with `a = b q + r` and a smaller norm for `r` |
| `rm_zero_divisor_work_len(levels)` | doublings | work length (`4^levels`) |
| `rm_is_zero_divisor_in(sig, side, v)`, `rm_is_zero_divisor_float_in(sig, side, v)` | signature, `"left"` or `"right"`, vector of `2^length(sig)` numbers | flag (float test: `NA` when it cannot decide) |
| `rm_annihilator_in(sig, side, v)`, `rm_annihilator_float_in(sig, side, v)` | as above | matrix, one basis vector per row |
| `rm_two_term_zero_divisor_count(levels)` | levels 1 to 6 | `c(elements, planes)` |
| `rm_two_term_zero_divisor_planes(levels)` | levels 1 to 6 | matrix of the planes `[i, j]` |
| `rm_annihilator_angles(v, u)` | two zero divisors of dimension 16 | four angles, radians |
| `rm_zero_divisor_from_octonions(a, b)` | two orthonormal imaginary octonions (7 numbers each) | zero divisor, 16 numbers |
| `rm_derivation_matrix(a, b)`, `_i64` | two octonions | 8 by 8 matrix |
| `rm_is_derivation(m)`, `rm_is_automorphism(m)`, `_i64` | 8 by 8 matrix | flag |
| `rm_derivation_basis()`, `_i64` | none | list of the 14 derivation matrices |
| `rm_automorphism_from_triple(u)`, `_i64` | triple (24 numbers) | 8 by 8 matrix |
| `rm_triality_matrices(u)`, `_i64` | triple (24 numbers) | list of 3 matrices |
| `rm_triality_identity_holds(u, x, y)`, `_i64` | triple, two octonions | flag |
| `rm_derivation_defect(m)`, `rm_automorphism_defect(m)` | 8 by 8 matrix | size of the defect |
| `rm_automorphism_from_triple_float(u, tol)` | triple, tolerance | 8 by 8 matrix |
| `rm_exp_derivation(d)` | derivation matrix | `list(matrix, defect)` |

Division with remainder of integral octonions (order 1, doubled coordinates, `a = 3 + e1`, `b = 2 + e1`):

```r
r <- rm_octonion_div_rem_right(1, c(6, 2, 0, 0, 0, 0, 0, 0), c(4, 2, 0, 0, 0, 0, 0, 0))
r$quotient; r$remainder      # a = b q + r; the norm of r is smaller than the norm of b
```

The zero divisors of dimension 32 (levels 5): 588 elements in 294 planes.

```r
rm_two_term_zero_divisor_count(5)       # 588 294
v <- numeric(32); v[2] <- 1; v[11] <- 1
rm_is_zero_divisor_in(rep(-1L, 5), "left", v)   # TRUE
nrow(rm_annihilator_in(rep(-1L, 5), "left", v)) # basis size of the annihilator
```

## Release notes

**Unreleased**

- First version of the R package.
- New: integral quaternions and octonions, zero divisors to dimension 64 and octonion symmetries.
- Plain-language pages explain the library and its functions.

## Source

The source of this package is in the folder
[r](https://github.com/ricemath/ricemath-algebras/tree/main/r).

## Technical notes

`tools/gate.sh` does this in a temporary library and stops when R or `testthat` is missing.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

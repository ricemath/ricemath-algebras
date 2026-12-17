# ricemath-algebras for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#vb)

## What the library does

This library does arithmetic with numbers that have more than one part. A complex number has two
parts. A quaternion has four. You use such numbers to describe turns in space, motion in
space-time and slopes of curves. The Fortran module gives you the product, the inverse, the
exponential and more, for 1 to 64 parts. It calls the same C library as the other languages, so
the answers agree with them.

## Install

You need gfortran, [fpm](https://fpm.fortran-lang.org) and Rust. Build the C library once, in the
top folder of the source:

```
cargo build --release -p ricemath-algebras-capi
```

Then run the example below, on Linux:

```
export LD_LIBRARY_PATH="$PWD/target/release"
fpm run -C fortran --example quaternions --link-flag "-L$PWD/target/release"
```

To use the module in your own fpm project, add it to your `fpm.toml`, with the path to this
folder, and give the same `--link-flag`:

```toml
[dependencies]
ricemath-algebras = { path = "../ricemath-algebras/fortran" }
```

## Example

An element is an array of `real(c_double)`. The signature is an integer array of -1, 0 and 1 that
picks the algebra. The signature `[-1, -1]` gives the quaternions, which have 4 parts.

```fortran
program quaternions
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_algebras
  implicit none
  integer, parameter :: sig(2) = [-1, -1]
  real(c_double) :: a(4), b(4), product(4)
  type(rm_error) :: err

  a = real([1, 3, -4, -3], c_double)
  b = real([7, -4, -1, 3], c_double)
  call rm_mul(sig, a, b, product, err)
  if (err%code /= RM_OK) stop 1
  print '(a, 4f7.1)', 'product:', product

  a = 0
  call rm_inverse(sig, a, product, err)
  if (err%code /= RM_OK) then
    print '(4a)', 'inverse of zero: ', rm_error_kind_name(err%code), ': ', trim(err%reason)
  end if
end program
```

Output:

```
product:   24.0    2.0  -26.0  -37.0
inverse of zero: no_value: the element is 0
```

## How to read an error

Every routine ends with `err`, of type `rm_error`. A failed call does not stop your program and
leaves the answer as it was. Always test `err%code`:

- `err%code`: `RM_OK` (0) means success.
- `err%kind`: `RM_INVALID_INPUT` (an input is wrong, such as a wrong length or NaN; correct it) or
  `RM_NO_VALUE` (the inputs are right, but the answer does not exist, such as the inverse of
  zero). The other kinds are `RM_NULL_POINTER`, `RM_PANIC` and `RM_UNKNOWN_ERROR`.
- `err%position`: the number of the wrong argument as the C library counts it; 0 if none is named.
- `err%field` and `err%reason`: the name of the wrong argument and what is wrong.

`rm_error_kind_name(err%code)` gives the kind as text. `rm_version()` gives the library version.

## Functions

Numbers are `real(c_double)`. Block numbers `i` and `j` count from 0. You give the arrays for the
answers. A matrix is a list in row order. The routines `rm_norm` and `rm_is_...` give one value.

## Products and norms

These functions multiply elements, flip them and measure their size.

### basis_product

**In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.

**Fortran call:** `call rm_basis_product(sig, i, j, sgn, idx, err)`

**Inputs:**
- `sig`: the algebra, an integer array of 0 to 6 values, each -1, 0 or 1 (an element then has 1 to 64 numbers)
- `i`, `j`: the numbers of the two blocks, each from 0 up to `2**size(sig) - 1`

**Result:** A sign (+1 or -1, or 0 when the algebra has a zero square) and the number of the block that results.

**It fails when:** `i` or `j` is outside its range (`RM_INVALID_INPUT`).

### mul

**In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.

**Fortran call:** `call rm_mul(sig, a, b, out, err)`

**Inputs:**
- `sig`: the algebra, an integer array of 0 to 6 values, each -1, 0 or 1 (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `2**size(sig)` finite numbers (no unit; `real(c_double)`)
- `b`: an element, a list of exactly `2**size(sig)` finite numbers (no unit; `real(c_double)`)
- `out`: room for the answer, at least `2**size(sig)` numbers

**Result:** The product, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`RM_INVALID_INPUT`); or a number gets too big for the type, or a step gives no finite number (`RM_NO_VALUE`).

### conj

**In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.

**Fortran call:** `call rm_conj(sig, a, out, err)`

**Inputs:**
- `sig`: the algebra, an integer array of 0 to 6 values, each -1, 0 or 1 (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `2**size(sig)` finite numbers (no unit; `real(c_double)`)
- `out`: room for the answer, at least `2**size(sig)` numbers

**Result:** The conjugate, written into `out`.

**It fails when:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`RM_INVALID_INPUT`).

### norm

**In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.

**Fortran call:** `call rm_norm(sig, a, out, err)`

**Inputs:**
- `sig`: the algebra, an integer array of 0 to 6 values, each -1, 0 or 1 (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `2**size(sig)` finite numbers (no unit; `real(c_double)`)

**Result:** One number, the norm of `a`.

**It fails when:** `a` has the wrong length or holds NaN or infinity (`RM_INVALID_INPUT`); a square or a sum gets too big (`RM_NO_VALUE`).

## Division and algebra tests

These functions undo products and show how far an algebra is from the rules of school arithmetic.

### inverse

**In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.

**Fortran call:** `call rm_inverse(sig, a, out, err)`

**Inputs:**
- `sig`: the algebra, an integer array of 0 to 6 values, each -1, 0 or 1 (an element then has 1 to 64 numbers)
- `a`: an element that is not zero and has a norm that is not zero, a list of exactly `2**size(sig)` finite numbers (no unit; `real(c_double)`)
- `out`: room for the answer, at least `2**size(sig)` numbers

**Result:** The inverse, written into `out`.

**It fails when:** an input is invalid or `out` is too short (`RM_INVALID_INPUT`); `a` is zero, its norm is zero, or a step gives no finite number (`RM_NO_VALUE`).

### div_right

**In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.

**Fortran call:** `call rm_div_right(sig, a, b, out, err)`

**Inputs:**
- `sig`: the algebra, an integer array of 0 to 6 values, each -1, 0 or 1 (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `2**size(sig)` finite numbers (no unit; `real(c_double)`)
- `b`: an element that can be inverted, a list of exactly `2**size(sig)` finite numbers (no unit; `real(c_double)`)
- `out`: room for the answer, at least `2**size(sig)` numbers

**Result:** The quotient, written into `out`.

**It fails when:** an input is invalid or `out` is too short (`RM_INVALID_INPUT`); `b` has no inverse or a step gives no finite number (`RM_NO_VALUE`).

### div_left

**In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.

**Fortran call:** `call rm_div_left(sig, a, b, out, err)`

**Inputs:**
- `sig`: the algebra, an integer array of 0 to 6 values, each -1, 0 or 1 (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `2**size(sig)` finite numbers (no unit; `real(c_double)`)
- `b`: an element that can be inverted, a list of exactly `2**size(sig)` finite numbers (no unit; `real(c_double)`)
- `out`: room for the answer, at least `2**size(sig)` numbers

**Result:** The quotient, written into `out`.

**It fails when:** an input is invalid or `out` is too short (`RM_INVALID_INPUT`); `b` has no inverse or a step gives no finite number (`RM_NO_VALUE`).

### commutator

**In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.

**Fortran call:** `call rm_commutator(sig, a, b, out, err)`

**Inputs:**
- `sig`: the algebra, an integer array of 0 to 6 values, each -1, 0 or 1 (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `2**size(sig)` finite numbers (no unit; `real(c_double)`)
- `b`: an element, a list of exactly `2**size(sig)` finite numbers (no unit; `real(c_double)`)
- `out`: room for the answer, at least `2**size(sig)` numbers

**Result:** `a*b - b*a`, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`RM_INVALID_INPUT`); or a number gets too big for the type, or a step gives no finite number (`RM_NO_VALUE`).

### associator

**In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.

**Fortran call:** `call rm_associator(sig, a, b, c, out, err)`

**Inputs:**
- `sig`: the algebra, an integer array of 0 to 6 values, each -1, 0 or 1 (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `2**size(sig)` finite numbers (no unit; `real(c_double)`)
- `b`: an element, a list of exactly `2**size(sig)` finite numbers (no unit; `real(c_double)`)
- `c`: an element, a list of exactly `2**size(sig)` finite numbers (no unit; `real(c_double)`)
- `out`: room for the answer, at least `2**size(sig)` numbers

**Result:** `(a*b)*c - a*(b*c)`, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`RM_INVALID_INPUT`); or a number gets too big for the type, or a step gives no finite number (`RM_NO_VALUE`).

### is_commutative

**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.

**Fortran call:** `call rm_is_commutative(sig, out, err)`

**Inputs:**
- `sig`: the algebra, an integer array of 0 to 6 values, each -1, 0 or 1 (an element then has 1 to 64 numbers)

**Result:** `.true.` or `.false.`.

**It fails when:** it never fails.

### is_associative

**In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.

**Fortran call:** `call rm_is_associative(sig, out, err)`

**Inputs:**
- `sig`: the algebra, an integer array of 0 to 6 values, each -1, 0 or 1 (an element then has 1 to 64 numbers)

**Result:** `.true.` or `.false.`.

**It fails when:** it never fails.

### is_alternative

**In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.

**Fortran call:** `call rm_is_alternative(sig, out, err)`

**Inputs:**
- `sig`: the algebra, an integer array of 0 to 6 values, each -1, 0 or 1 (an element then has 1 to 64 numbers)

**Result:** `.true.` or `.false.`.

**It fails when:** it never fails.

### is_flexible

**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

**Fortran call:** `call rm_is_flexible(sig, out, err)`

**Inputs:**
- `sig`: the algebra, an integer array of 0 to 6 values, each -1, 0 or 1 (an element then has 1 to 64 numbers)

**Result:** `.true.` or `.false.`.

**It fails when:** it never fails.

### is_composition

**In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.

**Fortran call:** `call rm_is_composition(sig, out, err)`

**Inputs:**
- `sig`: the algebra, an integer array of 0 to 6 values, each -1, 0 or 1 (an element then has 1 to 64 numbers)

**Result:** `.true.` or `.false.`.

**It fails when:** it never fails.

## Exponentials, logarithms and powers

These functions take the exponential, logarithm and power of an element of an algebra. Use `real(c_double)`.

### exp

**In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.

**Fortran call:** `call rm_exp(sig, a, out, err)`

**Inputs:**
- `sig`: the algebra, an integer array of 0 to 6 values, each -1, 0 or 1 (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `2**size(sig)` finite numbers (no unit; `real(c_double)`)
- `out`: room for the answer, at least `2**size(sig)` numbers

**Result:** The exponential, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`RM_INVALID_INPUT`); or a step gives no finite number (`RM_NO_VALUE`).

### ln

**In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.

**Fortran call:** `call rm_ln(sig, a, out, err)`

**Inputs:**
- `sig`: the algebra, an integer array of 0 to 6 values, each -1, 0 or 1 (an element then has 1 to 64 numbers)
- `a`: an element that has a logarithm, a list of exactly `2**size(sig)` finite numbers (no unit; `real(c_double)`)
- `out`: room for the answer, at least `2**size(sig)` numbers

**Result:** The logarithm, written into `out`.

**It fails when:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`RM_INVALID_INPUT`); `a` is zero, a negative real number, or outside the set where the logarithm exists, or a step gives no finite number (`RM_NO_VALUE`).

### powf

**In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.

**Fortran call:** `call rm_powf(sig, a, p, out, err)`

**Inputs:**
- `sig`: the algebra, an integer array of 0 to 6 values, each -1, 0 or 1 (an element then has 1 to 64 numbers)
- `a`: an element that has a logarithm, a list of exactly `2**size(sig)` finite numbers (no unit; `real(c_double)`)
- `p`: the power, one finite real number (no unit)
- `out`: room for the answer, at least `2**size(sig)` numbers

**Result:** `a` to the power `p`, written into `out`.

**It fails when:** `a` or `p` is invalid, or `out` is too short (`RM_INVALID_INPUT`); `ln` fails for `a`, or a step gives no finite number (`RM_NO_VALUE`).

## Split-complex numbers

A split-complex number has two parts. The square of its second part is +1. It describes boosts in a flat space-time with one space dimension.

### split_polar

**In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.

**Fortran call:** `call rm_split_polar(z, out, err)`

**Inputs:**
- `z`: `[z0, z1]`, two finite numbers with the same unit; `z0` must be greater than `|z1|`

**Result:** `[rho, phi]`: the radius (same unit as `z`) and the rapidity (no unit; not an ordinary angle).

**It fails when:** `z` holds NaN or infinity (`RM_INVALID_INPUT`); `z0 <= |z1|`, or a step gives no finite number (`RM_NO_VALUE`).

### split_from_polar

**In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.

**Fortran call:** `call rm_split_from_polar(rho, phi, out, err)`

**Inputs:**
- `rho`: radius, finite, 0 or more
- `phi`: rapidity, finite, no unit

**Result:** `[rho*cosh(phi), rho*sinh(phi)]`.

**It fails when:** `rho` is negative, or `rho` or `phi` is NaN or infinity (`RM_INVALID_INPUT`); `phi` is so large that the result overflows (`RM_NO_VALUE`).

### to_null_basis

**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

**Fortran call:** `call rm_to_null_basis(z, out, err)`

**Inputs:**
- `z`: `[z0, z1]`, two finite numbers

**Result:** `[z0 + z1, z0 - z1]`.

**It fails when:** `z` holds NaN or infinity (`RM_INVALID_INPUT`); a sum gets too big for the type (`RM_NO_VALUE`).

### from_null_basis

**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

**Fortran call:** `call rm_from_null_basis(p, out, err)`

**Inputs:**
- `p`: `[p0, p1]`, two finite numbers

**Result:** `[(p0 + p1)/2, (p0 - p1)/2]`.

**It fails when:** `p` holds NaN or infinity (`RM_INVALID_INPUT`); a step gives no finite number (`RM_NO_VALUE`).

## Split quaternions

A split quaternion has four parts. It is the same as a 2 by 2 real matrix.

### split_quaternion_to_matrix

**In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.

**Fortran call:** `call rm_split_quaternion_to_matrix(q, out, err)`

**Inputs:**
- `q`: `[q0, q1, q2, q3]`, four finite numbers (no unit)

**Result:** Four numbers, the matrix in row order.

**It fails when:** `q` holds NaN or infinity (`RM_INVALID_INPUT`); a sum or difference gets too big for the type (`RM_NO_VALUE`).

### split_quaternion_from_matrix

**In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.

**Fortran call:** `call rm_split_quaternion_from_matrix(m, out, err)`

**Inputs:**
- `m`: four finite numbers, a matrix in row order

**Result:** The four parts of the split quaternion.

**It fails when:** `m` holds NaN or infinity (`RM_INVALID_INPUT`); a step gives no finite number (`RM_NO_VALUE`).

### split_quaternion_kind

**In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.

**Fortran call:** `call rm_split_quaternion_kind(q, out, err)`

**Inputs:**
- `q`: `[q0, q1, q2, q3]`, four finite numbers; `q0` does not change the answer

**Result:** 1, 0 or -1.

**It fails when:** `q` holds NaN or infinity (`RM_INVALID_INPUT`); a square or a subtraction gets too big for the type (`RM_NO_VALUE`).

## Dual numbers and derivatives

A dual number `[value, slope]` carries a number and its rate of change. When you put it in a function, the answer carries the value and the exact slope of the function. All functions here use `real(c_double)`.

### dual_sin

**In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.

**Fortran call:** `call rm_dual_sin(x, out, err)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`RM_INVALID_INPUT`), or a step gives no finite number (`RM_NO_VALUE`).

### dual_cos

**In plain words:** Gives the cosine of a number and its slope.

**Fortran call:** `call rm_dual_cos(x, out, err)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`RM_INVALID_INPUT`), or a step gives no finite number (`RM_NO_VALUE`).

### dual_tan

**In plain words:** Gives the tangent of a number and its slope.

**Fortran call:** `call rm_dual_tan(x, out, err)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`RM_INVALID_INPUT`), or a step gives no finite number (`RM_NO_VALUE`).

### dual_sinh

**In plain words:** Gives the hyperbolic sine of a number and its slope.

**Fortran call:** `call rm_dual_sinh(x, out, err)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`RM_INVALID_INPUT`), or a step gives no finite number (`RM_NO_VALUE`).

### dual_cosh

**In plain words:** Gives the hyperbolic cosine of a number and its slope.

**Fortran call:** `call rm_dual_cosh(x, out, err)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`RM_INVALID_INPUT`), or a step gives no finite number (`RM_NO_VALUE`).

### dual_tanh

**In plain words:** Gives the hyperbolic tangent of a number and its slope.

**Fortran call:** `call rm_dual_tanh(x, out, err)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`RM_INVALID_INPUT`), or a step gives no finite number (`RM_NO_VALUE`).

### dual_atan

**In plain words:** Gives the angle whose tangent is the number, and its slope.

**Fortran call:** `call rm_dual_atan(x, out, err)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`RM_INVALID_INPUT`), or a step gives no finite number (`RM_NO_VALUE`).

### dual_sqrt

**In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.

**Fortran call:** `call rm_dual_sqrt(x, out, err)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`RM_INVALID_INPUT`); the value is 0 or less, or a step gives no finite number (`RM_NO_VALUE`).

### dual_powf

**In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.

**Fortran call:** `call rm_dual_powf(x, p, out, err)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit); the value must be greater than 0
- `p`: the power, one finite real number

**Result:** A dual number `[value^p, p * value^(p-1) * slope]`.

**It fails when:** an input is NaN or infinity (`RM_INVALID_INPUT`); the value is 0 or less, or a step gives no finite number (`RM_NO_VALUE`).

## Matrices and the seven-dimensional cross product

These functions turn products into matrices and give the cross product of 3D space in seven dimensions.

### left_mul_matrix

**In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.

**Fortran call:** `call rm_left_mul_matrix(sig, a, out, err)`

**Inputs:**
- `sig`: the algebra, an integer array of 0 to 6 values, each -1, 0 or 1 (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `2**size(sig)` finite numbers (no unit; `real(c_double)`)
- `out`: room for `n * n` numbers, where `n = 2**size(sig)`

**Result:** The matrix in row order, written into `out`.

**It fails when:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`RM_INVALID_INPUT`); a number gets too big for the type (`RM_NO_VALUE`).

### right_mul_matrix

**In plain words:** Gives the matrix that multiplies by `a` on the right.

**Fortran call:** `call rm_right_mul_matrix(sig, a, out, err)`

**Inputs:**
- `sig`: the algebra, an integer array of 0 to 6 values, each -1, 0 or 1 (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `2**size(sig)` finite numbers (no unit; `real(c_double)`)
- `out`: room for `n * n` numbers, where `n = 2**size(sig)`

**Result:** The matrix in row order, written into `out`.

**It fails when:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`RM_INVALID_INPUT`); a number gets too big for the type (`RM_NO_VALUE`).

### cross7

**In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.

**Fortran call:** `call rm_cross7(u, v, out, err)`

**Inputs:**
- `u`, `v`: each seven finite numbers, in the order `e1` to `e7`

**Result:** Seven numbers, the cross product.

**It fails when:** `u` or `v` holds NaN or infinity (`RM_INVALID_INPUT`); a product or sum gets too big for the type (`RM_NO_VALUE`).

## More functions

### moufang_left

**In plain words:** Measures how far three elements are from the left Moufang rule. A zero answer means the rule holds for them.

**Fortran call:** `call rm_moufang_left(sig, x, y, z, out, err)`

**Inputs:**
- `sig`: the algebra; the elements: `2**size(sig)` finite numbers each (no unit)

**Result:** An element, written into `out`.

**It fails when:** an input is wrong (`invalid_input`) or no finite answer exists (`no_value`).

### moufang_right

**In plain words:** Measures how far three elements are from the right Moufang rule.

**Fortran call:** `call rm_moufang_right(sig, x, y, z, out, err)`

**Inputs:**
- `sig`: the algebra; the elements: `2**size(sig)` finite numbers each (no unit)

**Result:** An element, written into `out`.

**It fails when:** an input is wrong (`invalid_input`) or no finite answer exists (`no_value`).

### moufang_middle

**In plain words:** Measures how far three elements are from the middle Moufang rule.

**Fortran call:** `call rm_moufang_middle(sig, x, y, z, out, err)`

**Inputs:**
- `sig`: the algebra; the elements: `2**size(sig)` finite numbers each (no unit)

**Result:** An element, written into `out`.

**It fails when:** an input is wrong (`invalid_input`) or no finite answer exists (`no_value`).

### sin

**In plain words:** Gives the sine of an element.

**Fortran call:** `call rm_sin(sig, a, out, err)`

**Inputs:**
- `sig`: the algebra; the elements: `2**size(sig)` finite numbers each (no unit); angles in radians

**Result:** An element, written into `out`.

**It fails when:** an input is wrong (`invalid_input`) or no finite answer exists (`no_value`).

### cos

**In plain words:** Gives the cosine of an element.

**Fortran call:** `call rm_cos(sig, a, out, err)`

**Inputs:**
- `sig`: the algebra; the elements: `2**size(sig)` finite numbers each (no unit); angles in radians

**Result:** An element, written into `out`.

**It fails when:** an input is wrong (`invalid_input`) or no finite answer exists (`no_value`).

### sinh

**In plain words:** Gives the hyperbolic sine of an element.

**Fortran call:** `call rm_sinh(sig, a, out, err)`

**Inputs:**
- `sig`: the algebra; the elements: `2**size(sig)` finite numbers each (no unit)

**Result:** An element, written into `out`.

**It fails when:** an input is wrong (`invalid_input`) or no finite answer exists (`no_value`).

### cosh

**In plain words:** Gives the hyperbolic cosine of an element.

**Fortran call:** `call rm_cosh(sig, a, out, err)`

**Inputs:**
- `sig`: the algebra; the elements: `2**size(sig)` finite numbers each (no unit)

**Result:** An element, written into `out`.

**It fails when:** an input is wrong (`invalid_input`) or no finite answer exists (`no_value`).

### dual_asin

**In plain words:** Gives the angle whose sine is the value, and its slope.

**Fortran call:** `call rm_dual_asin(x, out, err)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit); -1 < value < 1

**Result:** A dual number; the value is in radians.

**It fails when:** an input is wrong (`invalid_input`) or no finite answer exists (`no_value`).

### dual_acos

**In plain words:** Gives the angle whose cosine is the value, and its slope.

**Fortran call:** `call rm_dual_acos(x, out, err)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit); -1 < value < 1

**Result:** A dual number; the value is in radians.

**It fails when:** an input is wrong (`invalid_input`) or no finite answer exists (`no_value`).

### dual_asinh

**In plain words:** Gives the inverse hyperbolic sine and its slope.

**Fortran call:** `call rm_dual_asinh(x, out, err)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number (no unit).

**It fails when:** an input is wrong (`invalid_input`) or no finite answer exists (`no_value`).

### dual_acosh

**In plain words:** Gives the inverse hyperbolic cosine and its slope.

**Fortran call:** `call rm_dual_acosh(x, out, err)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit); value > 1

**Result:** A dual number (no unit).

**It fails when:** an input is wrong (`invalid_input`) or no finite answer exists (`no_value`).

### dual_atanh

**In plain words:** Gives the inverse hyperbolic tangent and its slope.

**Fortran call:** `call rm_dual_atanh(x, out, err)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit); -1 < value < 1

**Result:** A dual number (no unit).

**It fails when:** an input is wrong (`invalid_input`) or no finite answer exists (`no_value`).

### dual_exp_m1

**In plain words:** Gives e to the power of a number, minus 1, and its slope. It stays exact near zero.

**Fortran call:** `call rm_dual_exp_m1(x, out, err)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number (no unit).

**It fails when:** an input is wrong (`invalid_input`) or no finite answer exists (`no_value`).

### dual_ln_1p

**In plain words:** Gives the logarithm of 1 plus a number, and its slope. It stays exact near zero.

**Fortran call:** `call rm_dual_ln_1p(x, out, err)`

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit); value > -1

**Result:** A dual number (no unit).

**It fails when:** an input is wrong (`invalid_input`) or no finite answer exists (`no_value`).

### split_sqrt

**In plain words:** Gives the square root of a split-complex number.

**Fortran call:** `call rm_split_sqrt(z, out, err)`

**Inputs:**
- `z`: two finite numbers, the real and split parts (no unit)

**Result:** Two numbers.

**It fails when:** an input is wrong (`invalid_input`) or no finite answer exists (`no_value`).

### split_sin

**In plain words:** Gives the sine of a split-complex number.

**Fortran call:** `call rm_split_sin(z, out, err)`

**Inputs:**
- `z`: two finite numbers, the real and split parts (no unit); angles in radians

**Result:** Two numbers.

**It fails when:** an input is wrong (`invalid_input`) or no finite answer exists (`no_value`).

### split_cos

**In plain words:** Gives the cosine of a split-complex number.

**Fortran call:** `call rm_split_cos(z, out, err)`

**Inputs:**
- `z`: two finite numbers, the real and split parts (no unit); angles in radians

**Result:** Two numbers.

**It fails when:** an input is wrong (`invalid_input`) or no finite answer exists (`no_value`).

### two_term_zero_divisors

**In plain words:** Lists pairs of simple elements that are not zero but whose product is zero.

**Fortran call:** `call rm_two_term_zero_divisors(sig, pairs, total, err)`

**Inputs:**
- `sig`: the algebra; `pairs`: an integer array of shape `(6, n)` for up to `n` pairs; `total`: an integer

**Result:** Each column is `[i, j, s, k, l, t]`: the pair `e_i + s e_j` and `e_k + t e_l`. `total` is the number of pairs that exist, which can be more than `n`.

**It fails when:** an input is wrong (`invalid_input`) or no finite answer exists (`no_value`).

### is_zero_divisor_pair

**In plain words:** Tells you if two elements are not zero but their product is zero.

**Fortran call:** `call rm_is_zero_divisor_pair(sig, a, b, out, err)`

**Inputs:**
- `sig`: the algebra; the elements: `2**size(sig)` finite numbers each (no unit)

**Result:** `.true.` or `.false.`.

**It fails when:** an input is wrong (`invalid_input`) or no finite answer exists (`no_value`).

## Release notes

**Unreleased**

- First version of the Fortran module.

## Source

The source of this package is in the folder
[fortran](https://github.com/ricemath/ricemath-algebras/tree/main/fortran).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

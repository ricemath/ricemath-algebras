# ricemath-algebras for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-algebras/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-algebras/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-algebras/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-algebras/blob/main/vb/README.md)

## What the library does

This library does arithmetic with quaternions, octonions, sedenions and other numbers that have more than one part.

- A complex number has 2 parts, a quaternion has 4, an octonion has 8 and a sedenion has 16.
- You use such numbers to describe turns in space, motion in space-time and slopes of curves.
- The Fortran module gives you the product, the inverse, the exponential and more, for 1 to 64 parts.
- It calls the same C library as the other languages, so the answers agree with them.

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

## Exact values, bounds, uncertainty and rotations

Use the module `ricemath_algebras_hyper` next to `ricemath_algebras`. A fraction is a pair of `integer(c_int64_t)` (a result that needs more than 64 bits is `RM_NO_VALUE`). A list of bounds is an array `a(2, n)`. The routines with `_u` give the value and the covariance. Every routine ends with `err`.

### ratio_new

**In plain words:** Puts a fraction in lowest terms. You need it before you compare two exact fractions.

**Fortran call:** `call rm_ratio_new(..., err)`

**Inputs:**
- the numerator and the denominator, whole numbers (no unit)

**Result:** The fraction in lowest terms, with a positive denominator.

**It fails when:** the denominator is 0, or a number gets too big (invalid input).

### ratio_inverse

**In plain words:** Gives the exact inverse 1/x of a fraction. You need it when a rounded inverse is not good enough.

**Fortran call:** `call rm_ratio_inverse(..., err)`

**Inputs:**
- the fraction x (the unit of the result is the inverse of the unit of x)

**Result:** The exact inverse, in lowest terms.

**It fails when:** x is zero (no value).

### exact_mul

**In plain words:** Multiplies two elements of an algebra with exact fractions. You need it to check a rounded product.

**Fortran call:** `call rm_exact_mul(..., err)`

**Inputs:**
- `sig`: the algebra, 0 to 6 values, each -1, 0 or 1
- `a`, `b`: elements, each exactly 2^n fractions (the unit of the result is the product of the units)

**Result:** The exact product, 2^n fractions.

**It fails when:** an input has the wrong length (invalid input), or a number gets too big (no value).

### exact_conj

**In plain words:** Flips the sign of every part of an element except the real part, with exact fractions.

**Fortran call:** `call rm_exact_conj(..., err)`

**Inputs:**
- `sig`: the algebra
- `a`: an element, 2^n fractions (same unit as the result)

**Result:** The exact conjugate.

**It fails when:** an input has the wrong length (invalid input), or a number gets too big (no value).

### exact_norm

**In plain words:** Gives the exact squared size of an element.

**Fortran call:** `call rm_exact_norm(..., err)`

**Inputs:**
- `sig`: the algebra
- `a`: an element, 2^n fractions (the unit of the result is the square of the unit of a)

**Result:** One exact fraction.

**It fails when:** an input has the wrong length (invalid input), or a number gets too big (no value).

### big_ratio_normalize

**In plain words:** Puts a fraction of any size, written as text, in lowest terms. You need it when 64 or 128 bits are too small.

**Fortran call:** `call rm_big_ratio_normalize(..., err)`

**Inputs:**
- `x`: decimal text `p/q` or `p`, with q above 0 (no unit)

**Result:** Text `p/q` in lowest terms.

**It fails when:** the text is not a fraction (invalid input).

### big_ratio_quotient

**In plain words:** Divides two big fractions that are written as text, exactly.

**Fortran call:** `call rm_big_ratio_quotient(..., err)`

**Inputs:**
- `x`, `y`: decimal text `p/q` or `p`

**Result:** Text of x/y in lowest terms.

**It fails when:** the text is not a fraction (invalid input), or y is 0 (no value).

### interval_mul

**In plain words:** Multiplies two elements whose parts are bounds [lo, hi]. The result holds the product of every pair of values in the bounds, so it holds every bracketing.

**Fortran call:** `call rm_interval_mul(..., err)`

**Inputs:**
- `sig`: the algebra
- `a`, `b`: elements, each 2^n bounds of finite numbers with lo not above hi (the unit of the result is the product of the units)

**Result:** 2^n bounds.

**It fails when:** an input has the wrong length or a bad bound (invalid input), or a bound is not finite (no value).

### interval_inverse

**In plain words:** Gives bounds that hold the inverse of every element inside the bounds.

**Fortran call:** `call rm_interval_inverse(..., err)`

**Inputs:**
- `sig`: the algebra
- `a`: an element of 2^n bounds (the unit of the result is the inverse of the unit of a)

**Result:** 2^n bounds.

**It fails when:** the bounds of the squared size hold 0 (no value).

### interval_norm

**In plain words:** Gives bounds on the squared size of an element.

**Fortran call:** `call rm_interval_norm(..., err)`

**Inputs:**
- `sig`: the algebra
- `a`: an element of 2^n bounds (the unit of the result is the square of the unit of a)

**Result:** One bound [lo, hi].

**It fails when:** an input has the wrong length (invalid input).

### quaternion_mul

**In plain words:** Fast product of two quaternions.

**Fortran call:** `call rm_quaternion_mul(..., err)`

**Inputs:**
- `a`, `b`: four finite numbers each (no unit)

**Result:** Four numbers, the same bits as the general product.

**It fails when:** an input has the wrong length, or holds NaN or infinity (invalid input).

### octonion_mul

**In plain words:** Fast product of two octonions.

**Fortran call:** `call rm_octonion_mul(..., err)`

**Inputs:**
- `a`, `b`: eight finite numbers each

**Result:** Eight numbers.

**It fails when:** an input has the wrong length, or holds NaN or infinity (invalid input).

### split_octonion_mul

**In plain words:** Fast product of two split octonions.

**Fortran call:** `call rm_split_octonion_mul(..., err)`

**Inputs:**
- `a`, `b`: eight finite numbers each

**Result:** Eight numbers.

**It fails when:** an input has the wrong length, or holds NaN or infinity (invalid input).

### octonion_table_product

**In plain words:** Tells the sign and the block of the product of two basic octonions in one of two sign tables (0 doubling, 1 cycling).

**Fortran call:** `call rm_octonion_table_product(..., err)`

**Inputs:**
- `table`: 0 or 1
- `i`, `j`: block numbers from 0 to 7

**Result:** A sign (+1 or -1) and a block number.

**It fails when:** a number is outside its range (invalid input).

### from_axis_angle

**In plain words:** Makes the unit quaternion of a turn about an axis.

**Fortran call:** `call rm_from_axis_angle(..., err)`

**Inputs:**
- `axis`: three numbers
- `angle`: the turn in radian

**Result:** Four numbers (w, x, y, z).

**It fails when:** the axis is zero or a number is not finite (invalid input).

### rotate

**In plain words:** Turns a vector by a unit quaternion. With std_dev it also gives the covariance of the result.

**Fortran call:** `call rm_rotate(..., err)` and `call rm_rotate_u(..., err)`

**Inputs:**
- `q`: a unit quaternion (w, x, y, z)
- `v`: a vector of three numbers
- `std_dev`: the 3 by 3 covariances of q and v (the angle squared; the unit of v squared)

**Result:** Three numbers, and with std_dev also a 3 by 3 covariance.

**It fails when:** q is not a unit quaternion or a covariance has the wrong size (invalid input).

### rotation_to_matrix

**In plain words:** Gives the 3 by 3 matrix of a rotation.

**Fortran call:** `call rm_rotation_to_matrix(..., err)`

**Inputs:**
- `q`: a unit quaternion

**Result:** Nine numbers, row by row.

**It fails when:** q is not a unit quaternion (invalid input).

### rotation_from_matrix

**In plain words:** Gives the unit quaternion of a rotation matrix.

**Fortran call:** `call rm_rotation_from_matrix(..., err)`

**Inputs:**
- `matrix`: nine numbers, row by row (a 3 by 3 rotation matrix)

**Result:** A unit quaternion.

**It fails when:** the matrix is not a rotation matrix (invalid input).

### to_axis_angle

**In plain words:** Gives the axis and the angle of a rotation.

**Fortran call:** `call rm_to_axis_angle(..., err)`

**Inputs:**
- `q`: a unit quaternion

**Result:** The unit axis (3 numbers) and the angle in radian.

**It fails when:** q is not a unit quaternion (invalid input).

### from_rotation_vector

**In plain words:** Gives the unit quaternion of a rotation vector.

**Fortran call:** `call rm_from_rotation_vector(..., err)`

**Inputs:**
- `vector`: three numbers; its length is the angle in radian

**Result:** A unit quaternion.

**It fails when:** an input is not finite (invalid input).

### to_rotation_vector

**In plain words:** Gives the rotation vector of a rotation.

**Fortran call:** `call rm_to_rotation_vector(..., err)`

**Inputs:**
- `q`: a unit quaternion

**Result:** Three numbers; the length is the angle in radian.

**It fails when:** q is not a unit quaternion (invalid input).

### from_euler

**In plain words:** Gives the unit quaternion of three Euler angles.

**Fortran call:** `call rm_from_euler(..., err)`

**Inputs:**
- `angles`: three angles in radian
- `order`: the turn order (a number from 0 to 11: xyz, xzy, yxz, yzx, zxy, zyx, xyx, xzx, yxy, yzy, zxz, zyz)

**Result:** A unit quaternion.

**It fails when:** an angle is not finite or the order is not known (invalid input).

### to_euler

**In plain words:** Gives the three Euler angles of a rotation and a flag for gimbal lock.

**Fortran call:** `call rm_to_euler(..., err)`

**Inputs:**
- `q`: a unit quaternion
- `order`: the turn order (a number from 0 to 11: xyz, xzy, yxz, yzx, zxy, zyx, xyx, xzx, yxy, yzy, zxz, zyz)

**Result:** Three angles in radian and the gimbal lock flag.

**It fails when:** q is not a unit quaternion or the order is not known (invalid input).

### mean_rotation

**In plain words:** Gives the weighted mean of up to 64 rotations.

**Fortran call:** `call rm_mean_rotation(..., err)`

**Inputs:**
- `quaternions`: unit quaternions (a 4 by n array, one in each column)
- `weights`: one weight for each quaternion, not negative, with a positive sum

**Result:** A unit quaternion.

**It fails when:** an input is not valid (invalid input).

### angle_between

**In plain words:** Gives the angle between two rotations.

**Fortran call:** `call rm_angle_between(..., err)`

**Inputs:**
- `a`, `b`: unit quaternions

**Result:** One number, in radian.

**It fails when:** an input is not a unit quaternion (invalid input).

### slerp

**In plain words:** Moves along the shortest turn from one rotation to another.

**Fortran call:** `call rm_slerp(..., err)`

**Inputs:**
- `a`, `b`: unit quaternions
- `t`: a number from 0 to 1

**Result:** A unit quaternion.

**It fails when:** an input is not valid (invalid input).

### compose

**In plain words:** Joins two rotations. With std_dev it also gives the covariance.

**Fortran call:** `call rm_compose_u(..., err)`

**Inputs:**
- `a`, `b`: unit quaternions
- `std_dev`: the two 3 by 3 covariances (the angle squared)

**Result:** Four numbers, and with std_dev a 3 by 3 covariance.

**It fails when:** an input is not valid (invalid input).

### inverse_rotation

**In plain words:** Gives the opposite rotation. With std_dev it also gives the covariance.

**Fortran call:** `call rm_inverse_rotation_u(..., err)`

**Inputs:**
- `q`: a unit quaternion
- `std_dev`: the 3 by 3 covariance of q (the angle squared)

**Result:** Four numbers, and with std_dev a 3 by 3 covariance.

**It fails when:** q is not valid (invalid input).

### mul_std_dev

**In plain words:** Multiplies two elements and gives the covariance of the product.

**Fortran call:** `call rm_mul_u(..., err)`

**Inputs:**
- `sig`: the algebra
- `a`, `b`: elements of 2^n numbers
- `std_dev`: the two n by n covariances (the unit of a squared and of b squared)

**Result:** The product and its covariance.

**It fails when:** an input has the wrong length (invalid input).

### associator_exact

**In plain words:** Gives the exact associator (a b) c - a (b c).

**Fortran call:** `call rm_associator_exact(sig, anum, aden, bnum, bden, cnum, cden, onum, oden, err)`

**Inputs:**
- `sig`: the algebra
- `anum`, `aden`: the numerators and the denominators of 2^n fractions (64-bit integers)
- `bnum`, `bden`: the numerators and the denominators of 2^n fractions (64-bit integers)
- `cnum`, `cden`: the numerators and the denominators of 2^n fractions (64-bit integers)

**Result:** 2^n fractions in `onum` and `oden`.

**It fails when:** a size is wrong (invalid input) or a result needs more than 64 bits (no value).

### inverse_exact

**In plain words:** Gives the exact inverse of an element.

**Fortran call:** `call rm_inverse_exact(sig, anum, aden, onum, oden, err)`

**Inputs:**
- `sig`: the algebra
- `anum`, `aden`: the numerators and the denominators of 2^n fractions (64-bit integers)

**Result:** 2^n fractions in `onum` and `oden`.

**It fails when:** a size is wrong (invalid input), the norm is 0 or the result needs more than 64 bits (no value).

### div_right_exact

**In plain words:** Divides a by b exactly, with b on the right: a inverse(b).

**Fortran call:** `call rm_div_right_exact(sig, anum, aden, bnum, bden, onum, oden, err)`

**Inputs:**
- `sig`: the algebra
- `anum`, `aden`: the numerators and the denominators of 2^n fractions (64-bit integers)
- `bnum`, `bden`: the numerators and the denominators of 2^n fractions (64-bit integers)

**Result:** 2^n fractions in `onum` and `oden`.

**It fails when:** a size is wrong (invalid input) or b has no inverse (no value).

### div_left_exact

**In plain words:** Divides a by b exactly, with b on the left: inverse(b) a.

**Fortran call:** `call rm_div_left_exact(sig, anum, aden, bnum, bden, onum, oden, err)`

**Inputs:**
- `sig`: the algebra
- `anum`, `aden`: the numerators and the denominators of 2^n fractions (64-bit integers)
- `bnum`, `bden`: the numerators and the denominators of 2^n fractions (64-bit integers)

**Result:** 2^n fractions in `onum` and `oden`.

**It fails when:** a size is wrong (invalid input) or b has no inverse (no value).

### zero_divisor_quartic

**In plain words:** Gives the exact quartic of a sedenion; it is 0 only for zero and zero divisors.

**Fortran call:** `call rm_zero_divisor_quartic(vnum, vden, onum, oden, err)`

**Inputs:**
- `vnum`, `vden`: 16 fractions (64-bit integers)

**Result:** One fraction `onum/oden`.

**It fails when:** v does not have 16 fractions (invalid input) or the result needs more than 64 bits (no value).

### left_determinant

**In plain words:** Gives the exact determinant of the left multiplication matrix of a sedenion.

**Fortran call:** `call rm_left_determinant(vnum, vden, onum, oden, err)`

**Inputs:**
- `vnum`, `vden`: 16 fractions (64-bit integers)

**Result:** One fraction `onum/oden`.

**It fails when:** v does not have 16 fractions (invalid input) or the result needs more than 64 bits (no value).

### div_right_u

**In plain words:** Gives the right quotient a inverse(b) and its covariance.

**Fortran call:** `call rm_div_right_u(sig, a, ca, b, cb, out, cov, err)`

**Inputs:**
- `sig`: the algebra
- `a`, `b`: elements of 2^n numbers
- `ca`, `cb`: the n by n covariances

**Result:** The quotient in `out` and its n by n covariance in `cov`.

**It fails when:** a size is wrong (invalid input) or b has no inverse (no value).

### div_left_u

**In plain words:** Gives the left quotient inverse(b) a and its covariance.

**Fortran call:** `call rm_div_left_u(sig, a, ca, b, cb, out, cov, err)`

**Inputs:**
- `sig`: the algebra
- `a`, `b`: elements of 2^n numbers
- `ca`, `cb`: the n by n covariances

**Result:** The quotient in `out` and its n by n covariance in `cov`.

**It fails when:** a size is wrong (invalid input) or b has no inverse (no value).

### evaluate_u

**In plain words:** Runs a postfix expression and gives the covariance of the result. An input used twice is one variable.

**Fortran call:** `call rm_evaluate_u(sig, steps, inputs, covs, out, cov, err)`

**Inputs:**
- `sig`: the algebra
- `steps`: 32-bit integers; k >= 0 pushes input k; -1 mul, -2 add, -3 sub, -4 neg, -5 conj, -6 inv
- `inputs(n, k)`: one input in each column
- `covs(n, n, k)`: the covariance of each input

**Result:** The value in `out` and its n by n covariance in `cov`.

**It fails when:** the expression is bad or a size is wrong (invalid input).

### Three examples

An exact inverse:

```fortran
call rm_ratio_inverse(-3_c_int64_t, 8_c_int64_t, n, d, err)   ! n = -8, d = 3
```

A bound over all bracketings: call `rm_interval_mul` for `(a b) c` and for `a (b c)`; the true product is inside both bounds, so the two bounds overlap.

```fortran
call rm_interval_mul(sig, a, b, ab, err)
call rm_interval_mul(sig, ab, c, left, err)
call rm_interval_mul(sig, b, c, bc, err)
call rm_interval_mul(sig, a, bc, right, err)
```

A rotation with uncertainty (`cq` and `cv` are 3 by 3 covariances):

```fortran
call rm_from_axis_angle([0.0_c_double, 0.0_c_double, 1.0_c_double], angle, q, err)
call rm_rotate_u(q, cq, v, cv, out, cov, err)   ! cov is in the unit of v squared
```

## Integral octonions, zero divisors and octonion symmetries

These routines are in the module `ricemath_algebras_oct`. Every routine ends with `err`. An integral
element is an array of `integer(c_int64_t)` that holds the DOUBLED coordinates (the value 1/2 is the
number 1): 4 numbers for a Hurwitz quaternion, 8 for an integral octonion. A matrix of 8 by 8 is 64
numbers, row by row. Angles are in radians; every other value has no unit. A wrong array length gives
`RM_INVALID_INPUT` with the argument name in `err%field`.

### Integral quaternions
| Routine | Inputs | Result |
|---|---|---|
| `rm_is_hurwitz(x, flag)` | x(4) int64, doubled coordinates | flag: true when x is a Hurwitz quaternion |
| `rm_hurwitz_mul(a, b, out)` | a(4), b(4) int64 | out(4): the product |
| `rm_hurwitz_norm(a, out)` | a(4) | out: the norm, the sum of the squares of the true coordinates (a whole number) |
| `rm_hurwitz_count(n, out)` | n int64 | out: how many Hurwitz quaternions have norm n or less |
| `rm_hurwitz_for_each(n, list)` | n int64 | list(4, count) allocatable: all of them |
| `rm_hurwitz_unit(index, out)` | index, 0 or more | out(4): the unit with that index |
| `rm_hurwitz_nearest(p, out)` | p(4) real | out(4): the nearest Hurwitz quaternion |
| `rm_hurwitz_nearest_exact(num, den, out)` | num(4), den(4) int64 | out(4): the nearest to num/den |
| `rm_hurwitz_div_rem_right(a, b, quotient, remainder)` | a(4), b(4) | a = quotient * b + remainder, the remainder has a smaller norm than b |
| `rm_hurwitz_div_rem_left(a, b, quotient, remainder)` | a(4), b(4) | a = b * quotient + remainder |

### Integral octonions
| Routine | Inputs | Result |
|---|---|---|
| `rm_is_integral_octonion(order, x, flag)` | order = order of the integral octonions; x(8) int64, doubled coordinates | flag: true when x is a integral octonion |
| `rm_integral_octonion_mul(order, a, b, out)` | order = order of the integral octonions; a(8), b(8) int64 | out(8): the product |
| `rm_octonion_norm(order, a, out)` | order = order of the integral octonions; a(8) | out: the norm, the sum of the squares of the true coordinates (a whole number) |
| `rm_octonion_count(order, n, out)` | order = order of the integral octonions; n int64 | out: how many integral octonions have norm n or less |
| `rm_octonion_for_each(order, n, list)` | order = order of the integral octonions; n int64 | list(4, count) allocatable: all of them |
| `rm_octonion_unit(order, index, out)` | order = order of the integral octonions; index, 0 or more | out(8): the unit with that index |
| `rm_octonion_nearest(order, p, out)` | order = order of the integral octonions; p(8) real | out(8): the nearest integral octonion |
| `rm_octonion_nearest_exact(order, num, den, out)` | order = order of the integral octonions; num(8), den(8) int64 | out(8): the nearest to num/den |
| `rm_octonion_div_rem_right(order, a, b, quotient, remainder)` | order = order of the integral octonions; a(8), b(8) | a = quotient * b + remainder, the remainder has a smaller norm than b |
| `rm_octonion_div_rem_left(order, a, b, quotient, remainder)` | order = order of the integral octonions; a(8), b(8) | a = b * quotient + remainder |

### Zero divisors to dimension 64
| Routine | Inputs | Result |
|---|---|---|
| `rm_zero_divisor_work_len(levels, out)` | levels, 0 or more | out: the size of the work array that the C library uses (the module allocates it for you) |
| `rm_is_zero_divisor_in(sig, side, v, flag)` | sig(levels) values -1, 0 or 1 (at most 6), side RM_LEFT or RM_RIGHT, v(2**levels) whole numbers | flag: true when v is a zero divisor |
| `rm_is_zero_divisor_float_in(sig, side, v, flag, decided)` | as above, v real | flag; decided is false when the float test cannot decide |
| `rm_annihilator_in(sig, side, v, basis)` | as above | basis(2**levels, count): one annihilator vector in each column |
| `rm_annihilator_float_in(sig, side, v, basis)` | as above, v real | basis(2**levels, count) |
| `rm_two_term_zero_divisor_count(levels, elements, planes)` | levels | the number of elements and of planes |
| `rm_two_term_zero_divisor_planes(levels, planes)` | levels | planes(2, count): the index pairs |
| `rm_annihilator_angles(v, u, out)` | v(16), u(16) real, zero divisors of dimension 16 | out(4): four angles, in radians |
| `rm_zero_divisor_from_octonions(a, b, out)` | a(7), b(7) real, orthonormal | out(16): the zero divisor of dimension 16 |

### Octonion symmetries (float)
| Routine | Inputs | Result |
|---|---|---|
| `rm_derivation_matrix(a, b, out)` | a(8), b(8) real | out(64): the derivation matrix, row by row |
| `rm_is_derivation(m, flag)` | m(64) | flag |
| `rm_is_automorphism(m, flag)` | m(64) | flag |
| `rm_derivation_basis(out)` | none | out(896): the 14 derivation matrices, one after the other |
| `rm_automorphism_from_triple(u, out)` | u(8) | out(64) |
| `rm_triality_matrices(u, out)` | u(8) | out(192): three matrices |
| `rm_triality_identity_holds(u, x, y, flag)` | u(8), x(8), y(8) | flag |
| `rm_derivation_defect(m, out)` | m(64) | out: the size of the failure of the derivation rule (no unit) |
| `rm_automorphism_defect(m, out)` | m(64) | out: the size of the failure of the automorphism rule (no unit) |
| `rm_automorphism_from_triple_float(u, tol, out)` | u(8), tol real | out(64) |
| `rm_exp_derivation(d, out_m, out_defect)` | d(64) real | out_m(64): the matrix exponential; out_defect: its defect |

### Octonion symmetries (exact, 64-bit integers)
The routines with the suffix `_i64` take and give `integer(c_int64_t)`.

| Routine | Inputs | Result |
|---|---|---|
| `rm_derivation_matrix_i64(a, b, out)` | a(8), b(8) int64 | out(64): the derivation matrix, row by row |
| `rm_is_derivation_i64(m, flag)` | m(64) | flag |
| `rm_is_automorphism_i64(m, flag)` | m(64) | flag |
| `rm_derivation_basis_i64(out)` | none | out(896): the 14 derivation matrices, one after the other |
| `rm_automorphism_from_triple_i64(u, out)` | u(8) | out(64) |
| `rm_triality_matrices_i64(u, out)` | u(8) | out(192): three matrices |
| `rm_triality_identity_holds_i64(u, x, y, flag)` | u(8), x(8), y(8) | flag |

### Example: division with remainder of integral octonions

```fortran
use ricemath_algebras_oct
integer(c_int64_t) :: a(8), b(8), q(8), r(8)
a = [6, 2, 0, 0, 0, 0, 0, 0]
b = [4, 2, 0, 0, 0, 0, 0, 0]
call rm_octonion_div_rem_right(1, a, b, q, r, err)   ! a = b q + r, norm of r < norm of b
```

### Example: the zero divisors of dimension 32

```fortran
real(c_double) :: v(32)
real(c_double), allocatable :: basis(:, :)
logical :: flag
v = 0
v(2) = 1                  ! e1 + e10 is a zero divisor of dimension 32
v(11) = 1
call rm_is_zero_divisor_in([-1, -1, -1, -1, -1], RM_LEFT, v, flag, err)   ! flag is true
call rm_annihilator_in([-1, -1, -1, -1, -1], RM_LEFT, v, basis, err)     ! basis is 32 by count
call rm_two_term_zero_divisor_count(5, elements, planes, err)            ! 588 and 294
```

## Release notes

**Unreleased**

- First version of the Fortran module.
- Integral quaternions and octonions, zero divisors to dimension 64 and octonion symmetries (module `ricemath_algebras_oct`).

## Source

The source of this package is in the folder
[fortran](https://github.com/ricemath/ricemath-algebras/tree/main/fortran).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Bracketed expressions and interval bounds

`use ricemath_algebras_hyper` for these routines. Counts `n`, `input_count`,
`factor_count`, `written`, `length` and `stack` are default integers. Step arrays
are `integer(c_int32_t)`. A step `k >= 0` selects input `k` (counted from zero);
`-1` multiplies, `-2` adds, `-3` subtracts, `-4` negates, `-5` conjugates and
`-6` inverts. An expression is in postfix order: `[0, 1, -1]` multiplies two inputs.

| Function | Fortran call | Result |
| --- | --- | --- |
| bracketing_length | `call rm_bracketing_length(n, length, err)` | `2*n - 1` steps; rejects zero or negative counts and reports `RM_NO_VALUE` if the length does not fit a default integer. |
| left_bracketing | `call rm_left_bracketing(n, steps, written, err)` | Codes for `((x0*x1)*x2)*...`; `steps` needs at least `2*n - 1` entries. |
| right_bracketing | `call rm_right_bracketing(n, steps, written, err)` | Codes for `x0*(x1*(x2*...))`; the same buffer rule applies. |
| balanced_bracketing | `call rm_balanced_bracketing(n, steps, written, err)` | Codes for a balanced product tree; the same buffer rule applies. |
| bracketing_count | `call rm_bracketing_count(n, count, err)` | Number of trees as `integer(c_int64_t)`; zero or overflow of the C `uint64_t` returns `RM_NO_VALUE`. |
| check_expression | `call rm_check_expression(steps, input_count, stack, err)` | Validates the step codes and returns the maximum live stack size. |
| next_bracketing | `call rm_next_bracketing(steps, more, err)` | Advances from the right tree toward the left tree. Logical `more` is false at the last tree, which stays unchanged. |
| conj_interval | `call rm_conj_interval(sig, a, out, err)` | Conjugates an element of intervals. |
| associator_interval | `call rm_associator_interval(sig, a, b, c, out, err)` | Bounds `(a*b)*c - a*(b*c)`. |
| evaluate_interval | `call rm_evaluate_interval(sig, steps, inputs, input_count, out, err)` | Evaluates a postfix expression with interval bounds. |
| product_all_orders_interval | `call rm_product_all_orders_interval(sig, factors, factor_count, out, err)` | Bounds the product over every bracketing, keeping factor order. |

An interval array is `real(c_double) :: a(2, dim)`, with lower bounds in row 1
and upper bounds in row 2, where `dim = 2**size(sig)`. Bounds must be finite and
ordered. `inputs` and `factors` are flat interval lists of shape `(2, count*dim)`:
the first `dim` columns hold the first element, followed by the next element.
The output needs at least `dim` columns. Array sections can be used for these calls.
An inverse whose norm interval contains zero returns `RM_NO_VALUE`.

The C tree count is unsigned. Fortran keeps all 64 bits in `count`; a negative
value means that bit 63 is set. Use `write(*, '(z16.16)') count` to display all
bits. Other count results fit default integers. On a failed call the output
arrays, scalar results and logical flag keep their previous values.

`fortran/test/expression_interval.f90` replays the generated exact product,
conjugate and associator rows, and the interval bounds in
`tests/data/plain_api.tsv`. It also checks all product trees through eight
factors, invalid shapes and step codes, count overflow and unchanged error outputs.

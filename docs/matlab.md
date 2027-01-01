# ricemath-algebras, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-algebras/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-algebras/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-algebras/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-algebras/blob/main/vb/README.md)

This library does arithmetic with quaternions, octonions, sedenions and other numbers that have more than one part.

- A complex number has 2 parts, a quaternion has 4, an octonion has 8 and a sedenion has 16.
- You use such numbers to describe turns in space, motion in space-time and slopes of curves.
- A game maker uses quaternions to turn a 3D model without a flip.
- A physicist uses split-complex numbers to add speeds that are near the speed of light.
- A programmer uses dual numbers to get the exact slope of a formula.
- The library gives you the product, the inverse, the exponential and more for all these numbers.

## Install

`ricemath.algebras` is in this repository. It is in no package registry, so you build it from a checkout.
Supported hosts: Octave 8.0 or later on Linux (the tested host), and MATLAB with a C compiler set up for `mex`.
You need Rust and `cargo` to build the C library.

From the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-algebras-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_algebras_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_algebras_mex.mex
```

Import line, for MATLAB and Octave:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

To install an Octave package, build the tarball in a folder outside the tree and install it. Then import it with `pkg load`:

```octave
addpath('matlab/pkg');
tarball = build_pkg('/tmp/ricemath-pkg', 'target/matlab/ricemath_algebras_mex.mex');
pkg install -local /tmp/ricemath-pkg/ricemath-algebras-0.1.2.tar.gz
pkg load ricemath-algebras
```

To build with MATLAB, use `mex` in place of `mkoctfile --mex`:

```sh
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c ...
  target/release/libricemath_algebras_capi.a -ldl -lpthread -lm ...
  -outdir target/matlab -output ricemath_algebras_mex
```

The command uses a Unix static library. Change the library names and the system libraries for your host.

## Quick start

This program gets five results and then shows one error (the two-output form returns the error and does not throw).
Run it after the `addpath` line of the Install section.

```matlab
% EXAMPLE Typical calls of ricemath.algebras and one error in the two-output form.
%   Run after addpath of matlab/src, matlab/generated and the MEX file folder.
%
%   Copyright (c) 2026 Kevin J. Rice
q = ricemath.algebras.cd_mul([-1, -1], [1, 2, 3, 4], [5, 6, 7, 8]);
fprintf('quaternion product: %s\n', strtrim(sprintf('%.12g ', q)));
d = ricemath.algebras.dual_sqrt([4; 1]);
fprintf('dual sqrt: %s\n', strtrim(sprintf('%.12g ', d)));
e = ricemath.algebras.exp([-1, -1], [0, 1, 0, 0]);
fprintf('quaternion exp: %s\n', strtrim(sprintf('%.12g ', e)));
n = ricemath.algebras.cd_norm([-1, -1], [1, 2, 3, 4]);
fprintf('quaternion norm: %s\n', strtrim(sprintf('%.12g ', n)));
c = ricemath.algebras.is_commutative([-1, -1, -1]);
fprintf('octonions commute: %s\n', strtrim(sprintf('%.12g ', c)));
[out, err] = ricemath.algebras.dual_sqrt([-1; 1]);
fprintf('error: empty=%d kind=%s status=%d\n', isempty(out), err.kind_name, err.status);
```

It prints this:

<!-- expected output of matlab/examples/example.m -->
```text
quaternion product: -60 12 30 24
dual sqrt: 2 0.25
quaternion exp: 0.540302305868 0.841470984808 0 0
quaternion norm: 30
octonions commute: 0
error: empty=1 kind=no_value status=2
```

To catch an error in the one-output form, use `try` and `catch`:

```matlab
try
  ricemath.algebras.dual_sqrt([-1; 1]);
catch err
  disp(err.identifier)
end
```

The output is `ricemath:algebras:no_value`.

## Functions

Every function is in the package `ricemath.algebras`. All inputs are real arrays. Single-precision, integer and logical inputs
are accepted and converted to `double`. Every result is `double`. A complex or sparse input gives `ricemath:algebras:invalid_input`.
A dual or split number is a column: a 2-by-N array holds one number in each column, and the call works on each column.
An element of an algebra is a vector with `2^numel(sig)` numbers, real part first. `sig` is a vector of at most six values, each -1, 0 or 1.

| Name | MATLAB call |
|---|---|
| [`basis_product`](#basis_product) | `ricemath.algebras.basis_product(sig, x1, x2)` |
| [`mul`](#mul-matlab-name-cd_mul) | `ricemath.algebras.cd_mul(sig, x1, x2)` |
| [`conj`](#conj-matlab-name-cd_conj) | `ricemath.algebras.cd_conj(sig, x1)` |
| [`norm`](#norm-matlab-name-cd_norm) | `ricemath.algebras.cd_norm(sig, x1)` |
| [`inverse`](#inverse-matlab-name-division_inverse) | `ricemath.algebras.division_inverse(sig, x1)` |
| [`div_right`](#div_right-matlab-name-division_div_right) | `ricemath.algebras.division_div_right(sig, x1, x2)` |
| [`div_left`](#div_left-matlab-name-division_div_left) | `ricemath.algebras.division_div_left(sig, x1, x2)` |
| [`commutator`](#commutator-matlab-name-division_commutator) | `ricemath.algebras.division_commutator(sig, x1, x2)` |
| [`associator`](#associator-matlab-name-division_associator) | `ricemath.algebras.division_associator(sig, x1, x2, x3)` |
| [`is_commutative`](#is_commutative) | `ricemath.algebras.is_commutative(sig)` |
| [`is_associative`](#is_associative) | `ricemath.algebras.is_associative(sig)` |
| [`is_alternative`](#is_alternative) | `ricemath.algebras.is_alternative(sig)` |
| [`is_flexible`](#is_flexible) | `ricemath.algebras.is_flexible(sig)` |
| [`is_composition`](#is_composition) | `ricemath.algebras.is_composition(sig)` |
| [`exp`](#exp) | `ricemath.algebras.exp(sig, x1)` |
| [`ln`](#ln) | `ricemath.algebras.ln(sig, x1)` |
| [`powf`](#powf) | `ricemath.algebras.powf(sig, x1, x2)` |
| [`split_polar`](#split_polar) | `ricemath.algebras.split_polar(z)` |
| [`split_from_polar`](#split_from_polar) | `ricemath.algebras.split_from_polar(rho, phi)` |
| [`to_null_basis`](#to_null_basis) | `ricemath.algebras.to_null_basis(z)` |
| [`from_null_basis`](#from_null_basis) | `ricemath.algebras.from_null_basis(p)` |
| [`split_quaternion_to_matrix`](#split_quaternion_to_matrix) | `ricemath.algebras.split_quaternion_to_matrix(q)` |
| [`split_quaternion_from_matrix`](#split_quaternion_from_matrix) | `ricemath.algebras.split_quaternion_from_matrix(m)` |
| [`split_quaternion_kind`](#split_quaternion_kind) | `ricemath.algebras.split_quaternion_kind(q)` |
| [`dual_sin`](#dual_sin) | `ricemath.algebras.dual_sin(x)` |
| [`dual_cos`](#dual_cos) | `ricemath.algebras.dual_cos(x)` |
| [`dual_tan`](#dual_tan) | `ricemath.algebras.dual_tan(x)` |
| [`dual_sinh`](#dual_sinh) | `ricemath.algebras.dual_sinh(x)` |
| [`dual_cosh`](#dual_cosh) | `ricemath.algebras.dual_cosh(x)` |
| [`dual_tanh`](#dual_tanh) | `ricemath.algebras.dual_tanh(x)` |
| [`dual_atan`](#dual_atan) | `ricemath.algebras.dual_atan(x)` |
| [`dual_sqrt`](#dual_sqrt) | `ricemath.algebras.dual_sqrt(x)` |
| [`dual_powf`](#dual_powf) | `ricemath.algebras.dual_powf(x, p)` |
| [`left_mul_matrix`](#left_mul_matrix) | `ricemath.algebras.left_mul_matrix(sig, x1)` |
| [`right_mul_matrix`](#right_mul_matrix) | `ricemath.algebras.right_mul_matrix(sig, x1)` |
| [`cross7`](#cross7) | `ricemath.algebras.cross7(u, v)` |
| [`version`](#version) | `ricemath.algebras.version()` |
| [`division_moufang_left`](#division_moufang_left) | `ricemath.algebras.division_moufang_left(sig, x1, x2, x3)` |
| [`division_moufang_right`](#division_moufang_right) | `ricemath.algebras.division_moufang_right(sig, x1, x2, x3)` |
| [`division_moufang_middle`](#division_moufang_middle) | `ricemath.algebras.division_moufang_middle(sig, x1, x2, x3)` |
| [`sin`](#sin) | `ricemath.algebras.sin(sig, x1)` |
| [`cos`](#cos) | `ricemath.algebras.cos(sig, x1)` |
| [`sinh`](#sinh) | `ricemath.algebras.sinh(sig, x1)` |
| [`cosh`](#cosh) | `ricemath.algebras.cosh(sig, x1)` |
| [`dual_asin`](#dual_asin) | `ricemath.algebras.dual_asin(x)` |
| [`dual_acos`](#dual_acos) | `ricemath.algebras.dual_acos(x)` |
| [`dual_asinh`](#dual_asinh) | `ricemath.algebras.dual_asinh(x)` |
| [`dual_acosh`](#dual_acosh) | `ricemath.algebras.dual_acosh(x)` |
| [`dual_atanh`](#dual_atanh) | `ricemath.algebras.dual_atanh(x)` |
| [`dual_exp_m1`](#dual_exp_m1) | `ricemath.algebras.dual_exp_m1(x)` |
| [`dual_ln_1p`](#dual_ln_1p) | `ricemath.algebras.dual_ln_1p(x)` |
| [`split_sqrt`](#split_sqrt) | `ricemath.algebras.split_sqrt(z)` |
| [`split_sin`](#split_sin) | `ricemath.algebras.split_sin(z)` |
| [`split_cos`](#split_cos) | `ricemath.algebras.split_cos(z)` |
| [`two_term_zero_divisors`](#two_term_zero_divisors) | `ricemath.algebras.two_term_zero_divisors(sig)` |
| [`is_zero_divisor_pair`](#is_zero_divisor_pair) | `ricemath.algebras.is_zero_divisor_pair(sig, x1, x2)` |

### `basis_product`

**In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.

- **Call:** `ricemath.algebras.basis_product(sig, x1, x2)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double scalar | none | number of the first basic block | 0 up to `2^numel(sig) - 1` |
  | `x2` | double scalar | none | number of the second basic block | 0 up to `2^numel(sig) - 1` |

- **Result:** Column `[sign; index]`: the sign (+1, -1 or 0 for a zero square) and the number of the resulting block.
- **Errors:** `i` or `j` is outside its range (`ricemath:algebras:invalid_input`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.basis_product([-1, -1], 1, 2), 8))
```

```text
[1;3]
```

- **Method:** Follows the doubling rule block by block.

### `mul` (MATLAB name `cd_mul`)

**In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.

- **Call:** `ricemath.algebras.cd_mul(sig, x1, x2)` (heading name: `mul`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |
  | `x2` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |

- **Result:** Column vector of `2^numel(sig)` doubles, the result element, real part first.
- **Errors:** an input has the wrong length, or holds NaN or infinity (`ricemath:algebras:invalid_input`); or a number gets too big for the type, or a step gives no finite number (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.cd_mul([-1, -1], [1, 2, 3, 4], [5, 6, 7, 8]), 8))
```

```text
[-60;12;30;24]
```

- **Method:** Applies the Cayley-Dickson doubling rule level by level.

### `conj` (MATLAB name `cd_conj`)

**In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.

- **Call:** `ricemath.algebras.cd_conj(sig, x1)` (heading name: `conj`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |

- **Result:** Column vector of `2^numel(sig)` doubles, the result element, real part first.
- **Errors:** `a` has the wrong length or holds NaN or infinity (`ricemath:algebras:invalid_input`); an `i64` part is the smallest `i64` and cannot change sign (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.cd_conj([-1, -1], [1, 2, 3, 4]), 8))
```

```text
[1;-2;-3;-4]
```

- **Method:** Negates every part except the first.

### `norm` (MATLAB name `cd_norm`)

**In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.

- **Call:** `ricemath.algebras.cd_norm(sig, x1)` (heading name: `norm`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |

- **Result:** Double scalar, the norm (the squared size, with the unit of the input squared).
- **Errors:** `a` has the wrong length or holds NaN or infinity (`ricemath:algebras:invalid_input`); a square or a sum gets too big (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.cd_norm([-1, -1], [1, 2, 3, 4]), 8))
```

```text
30
```

- **Method:** Adds each part squared, weighted by the signature.

### `inverse` (MATLAB name `division_inverse`)

**In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.

- **Call:** `ricemath.algebras.division_inverse(sig, x1)` (heading name: `inverse`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |

- **Result:** Column vector of `2^numel(sig)` doubles, the result element, real part first.
- **Errors:** an input is invalid (`ricemath:algebras:invalid_input`); `a` is zero, its norm is zero, or a step gives no finite number (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.division_inverse([-1, -1], [1, 2, 3, 4]), 8))
```

```text
[0.033333333;-0.066666667;-0.1;-0.13333333]
```

- **Method:** Divides the conjugate by the norm.

### `div_right` (MATLAB name `division_div_right`)

**In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.

- **Call:** `ricemath.algebras.division_div_right(sig, x1, x2)` (heading name: `div_right`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |
  | `x2` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |

- **Result:** Column vector of `2^numel(sig)` doubles, the result element, real part first.
- **Errors:** an input is invalid (`ricemath:algebras:invalid_input`); `b` has no inverse or a step gives no finite number (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.division_div_right([-1, -1], [1, 2, 3, 4], [5, 6, 7, 8]), 8))
```

```text
[0.40229885;0.045977011;0;0.091954023]
```

- **Method:** Multiplies `a` by the inverse of `b`.

### `div_left` (MATLAB name `division_div_left`)

**In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.

- **Call:** `ricemath.algebras.division_div_left(sig, x1, x2)` (heading name: `div_left`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |
  | `x2` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |

- **Result:** Column vector of `2^numel(sig)` doubles, the result element, real part first.
- **Errors:** an input is invalid (`ricemath:algebras:invalid_input`); `b` has no inverse or a step gives no finite number (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.division_div_left([-1, -1], [1, 2, 3, 4], [5, 6, 7, 8]), 8))
```

```text
[0.40229885;0;0.091954023;0.045977011]
```

- **Method:** Multiplies the inverse of `b` by `a`.

### `commutator` (MATLAB name `division_commutator`)

**In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.

- **Call:** `ricemath.algebras.division_commutator(sig, x1, x2)` (heading name: `commutator`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |
  | `x2` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |

- **Result:** Column vector of `2^numel(sig)` doubles, the result element, real part first.
- **Errors:** an input has the wrong length, or holds NaN or infinity (`ricemath:algebras:invalid_input`); or a number gets too big for the type, or a step gives no finite number (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.division_commutator([-1, -1], [1, 2, 3, 4], [5, 6, 7, 8]), 8))
```

```text
[0;-8;16;-8]
```

- **Method:** Computes both products and subtracts.

### `associator` (MATLAB name `division_associator`)

**In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.

- **Call:** `ricemath.algebras.division_associator(sig, x1, x2, x3)` (heading name: `associator`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |
  | `x2` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |
  | `x3` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |

- **Result:** Column vector of `2^numel(sig)` doubles, the result element, real part first.
- **Errors:** an input has the wrong length, or holds NaN or infinity (`ricemath:algebras:invalid_input`); or a number gets too big for the type, or a step gives no finite number (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.division_associator([-1, -1, -1], [0, 1, 0, 0, 0, 0, 0, 0], [0, 0, 1, 0, 0, 0, 0, 0], [0, 0, 0, 0, 1, 0, 0, 0]), 8))
```

```text
[0;0;0;0;0;0;0;2]
```

- **Method:** Computes both groupings and subtracts.

### `is_commutative`

**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.

- **Call:** `ricemath.algebras.is_commutative(sig)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |

- **Result:** Double scalar: 1 when the law holds, else 0.
- **Errors:** none from the library. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.is_commutative([-1, -1, -1]), 8))
```

```text
0
```

- **Method:** Checks every pair of basic blocks.

### `is_associative`

**In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.

- **Call:** `ricemath.algebras.is_associative(sig)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |

- **Result:** Double scalar: 1 when the law holds, else 0.
- **Errors:** none from the library. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.is_associative([-1, -1, -1]), 8))
```

```text
0
```

- **Method:** Checks every triple of basic blocks.

### `is_alternative`

**In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.

- **Call:** `ricemath.algebras.is_alternative(sig)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |

- **Result:** Double scalar: 1 when the law holds, else 0.
- **Errors:** none from the library. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.is_alternative([-1, -1, -1]), 8))
```

```text
1
```

- **Method:** Checks the alternative law on the basic blocks.

### `is_flexible`

**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

- **Call:** `ricemath.algebras.is_flexible(sig)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |

- **Result:** Double scalar: 1 when the law holds, else 0.
- **Errors:** none from the library. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.is_flexible([-1, -1, -1]), 8))
```

```text
1
```

- **Method:** Checks the flexible law on the basic blocks.

### `is_composition`

**In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.

- **Call:** `ricemath.algebras.is_composition(sig)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |

- **Result:** Double scalar: 1 when the law holds, else 0.
- **Errors:** none from the library. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.is_composition([-1, -1, -1]), 8))
```

```text
1
```

- **Method:** Checks the composition law on the basic blocks.

### `exp`

**In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.

- **Call:** `ricemath.algebras.exp(sig, x1)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |

- **Result:** Column vector of `2^numel(sig)` doubles, the result element, real part first.
- **Errors:** an input has the wrong length, or holds NaN or infinity (`ricemath:algebras:invalid_input`); or a step gives no finite number (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.exp([-1, -1], [0, 1, 0, 0]), 8))
```

```text
[0.54030231;0.84147098;0;0]
```

- **Method:** Splits the element into its real and other parts and uses the series of each part.

### `ln`

**In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.

- **Call:** `ricemath.algebras.ln(sig, x1)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |

- **Result:** Column vector of `2^numel(sig)` doubles, the result element, real part first.
- **Errors:** `a` has the wrong length or holds NaN or infinity (`ricemath:algebras:invalid_input`); `a` is zero, a negative real number, or outside the set where the logarithm exists, or a step gives no finite number (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.ln([-1, -1], [1, 2, 3, 4]), 8))
```

```text
[1.7005987;0.51519029;0.77278544;1.0303806]
```

- **Method:** Splits the element into its real and other parts and uses the log of the size and the angle.

### `powf`

**In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.

- **Call:** `ricemath.algebras.powf(sig, x1, x2)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |
  | `x2` | double scalar | none | the exponent | finite |

- **Result:** Column vector of `2^numel(sig)` doubles, `x1` to the power `x2`.
- **Errors:** `a` or `p` is invalid (`ricemath:algebras:invalid_input`); `ln` fails for `a`, or a step gives no finite number (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.powf([-1, -1], [1, 2, 3, 4], 2), 8))
```

```text
[-28;4;6;8]
```

- **Method:** Computes `exp(p * ln(a))`.

### `split_polar`

**In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.

- **Call:** `ricemath.algebras.split_polar(z)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | double 2-by-N array | one unit for both rows | each column is a split-complex number `[part 0; part 1]` | finite |

- **Result:** Double 2-by-N array, one split-complex result for each column.
- **Errors:** `z` holds NaN or infinity (`ricemath:algebras:invalid_input`); `z0 <= |z1|`, or a step gives no finite number (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.split_polar([5; 3]), 8))
```

```text
[4;0.69314718]
```

- **Method:** `rho` is the square root of `z0^2 - z1^2`, and `phi` is the inverse hyperbolic tangent of `z1 / z0`.

### `split_from_polar`

**In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.

- **Call:** `ricemath.algebras.split_from_polar(rho, phi)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | double scalar | same unit as the result | radius | finite, 0 or more |
  | `phi` | double scalar | none | rapidity (not an ordinary angle) | finite |

- **Result:** Double column `[rho*cosh(phi); rho*sinh(phi)]`.
- **Errors:** `rho` is negative, or `rho` or `phi` is NaN or infinity (`ricemath:algebras:invalid_input`); `phi` is so large that the result overflows (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.split_from_polar(2, 0.5), 8))
```

```text
[2.2552519;1.0421906]
```

- **Method:** Multiplies the radius by the hyperbolic cosine and sine of the rapidity.

### `to_null_basis`

**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

- **Call:** `ricemath.algebras.to_null_basis(z)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | double 2-by-N array | one unit for both rows | each column is a split-complex number `[part 0; part 1]` | finite |

- **Result:** Double 2-by-N array, one split-complex result for each column.
- **Errors:** `z` holds NaN or infinity (`ricemath:algebras:invalid_input`); a sum gets too big for the type (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.to_null_basis([3; 1]), 8))
```

```text
[4;2]
```

- **Method:** Adds and subtracts the two parts.

### `from_null_basis`

**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

- **Call:** `ricemath.algebras.from_null_basis(p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | double 2-by-N array | one unit for both rows | each column is a split-complex number `[part 0; part 1]` | finite |

- **Result:** Double 2-by-N array, one split-complex result for each column.
- **Errors:** `p` holds NaN or infinity (`ricemath:algebras:invalid_input`); a step gives no finite number (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.from_null_basis([4; 2]), 8))
```

```text
[3;1]
```

- **Method:** Adds and subtracts the two parts, then halves them.

### `split_quaternion_to_matrix`

**In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.

- **Call:** `ricemath.algebras.split_quaternion_to_matrix(q)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | double 4-by-N array | one unit for all rows | each column is `[q0; q1; q2; q3]` (the matrix cells in row order for `m`) | finite |

- **Result:** Double 4-by-N array, one result for each column.
- **Errors:** `q` holds NaN or infinity (`ricemath:algebras:invalid_input`); a sum or difference gets too big for the type (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.split_quaternion_to_matrix([1; 2; 3; 4]), 8))
```

```text
[5;5;1;-3]
```

- **Method:** Puts sums and differences of the four parts in the matrix cells.

### `split_quaternion_from_matrix`

**In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.

- **Call:** `ricemath.algebras.split_quaternion_from_matrix(m)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | double 4-by-N array | one unit for all rows | each column is `[q0; q1; q2; q3]` (the matrix cells in row order for `m`) | finite |

- **Result:** Double 4-by-N array, one result for each column.
- **Errors:** `m` holds NaN or infinity (`ricemath:algebras:invalid_input`); a step gives no finite number (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.split_quaternion_from_matrix([1; 2; 3; 4]), 8))
```

```text
[2.5;-0.5;2.5;-1.5]
```

- **Method:** Adds and subtracts matrix cells and halves them.

### `split_quaternion_kind`

**In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.

- **Call:** `ricemath.algebras.split_quaternion_kind(q)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | double 4-by-N array | one unit for all rows | each column is a split quaternion `[q0; q1; q2; q3]` | finite |

- **Result:** Double row, one value for each column: 1 (elliptic), 0 (parabolic) or -1 (hyperbolic).
- **Errors:** `q` holds NaN or infinity (`ricemath:algebras:invalid_input`); a square or a subtraction gets too big for the type (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.split_quaternion_kind([0; 3; 1; 1]), 8))
```

```text
1
```

- **Method:** Takes the sign of `q1^2 - q2^2 - q3^2`.

### `dual_sin`

**In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.

- **Call:** `ricemath.algebras.dual_sin(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double 2-by-N array | row 1: any unit; row 2: unit of row 1 per unit of the variable | each column is a dual number `[value; slope]` | finite |

- **Result:** Double 2-by-N array: each column is `[f(value); f'(value) * slope]`.
- **Errors:** an input is NaN or infinity (`ricemath:algebras:invalid_input`), or a step gives no finite number (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.dual_sin([0.5; 1]), 8))
```

```text
[0.47942554;0.87758256]
```

- **Method:** Uses the rule that the slope of sine is cosine.

### `dual_cos`

**In plain words:** Gives the cosine of a number and its slope.

- **Call:** `ricemath.algebras.dual_cos(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double 2-by-N array | row 1: any unit; row 2: unit of row 1 per unit of the variable | each column is a dual number `[value; slope]` | finite |

- **Result:** Double 2-by-N array: each column is `[f(value); f'(value) * slope]`.
- **Errors:** an input is NaN or infinity (`ricemath:algebras:invalid_input`), or a step gives no finite number (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.dual_cos([0.5; 1]), 8))
```

```text
[0.87758256;-0.47942554]
```

- **Method:** Uses the rule that the slope of cosine is minus sine.

### `dual_tan`

**In plain words:** Gives the tangent of a number and its slope.

- **Call:** `ricemath.algebras.dual_tan(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double 2-by-N array | row 1: any unit; row 2: unit of row 1 per unit of the variable | each column is a dual number `[value; slope]` | finite |

- **Result:** Double 2-by-N array: each column is `[f(value); f'(value) * slope]`.
- **Errors:** an input is NaN or infinity (`ricemath:algebras:invalid_input`), or a step gives no finite number (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.dual_tan([0.5; 1]), 8))
```

```text
[0.54630249;1.2984464]
```

- **Method:** Uses the rule that the slope of tangent is one plus tangent squared.

### `dual_sinh`

**In plain words:** Gives the hyperbolic sine of a number and its slope.

- **Call:** `ricemath.algebras.dual_sinh(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double 2-by-N array | row 1: any unit; row 2: unit of row 1 per unit of the variable | each column is a dual number `[value; slope]` | finite |

- **Result:** Double 2-by-N array: each column is `[f(value); f'(value) * slope]`.
- **Errors:** an input is NaN or infinity (`ricemath:algebras:invalid_input`), or a step gives no finite number (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.dual_sinh([0.5; 1]), 8))
```

```text
[0.52109531;1.127626]
```

- **Method:** Uses the rule that the slope of sinh is cosh.

### `dual_cosh`

**In plain words:** Gives the hyperbolic cosine of a number and its slope.

- **Call:** `ricemath.algebras.dual_cosh(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double 2-by-N array | row 1: any unit; row 2: unit of row 1 per unit of the variable | each column is a dual number `[value; slope]` | finite |

- **Result:** Double 2-by-N array: each column is `[f(value); f'(value) * slope]`.
- **Errors:** an input is NaN or infinity (`ricemath:algebras:invalid_input`), or a step gives no finite number (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.dual_cosh([0.5; 1]), 8))
```

```text
[1.127626;0.52109531]
```

- **Method:** Uses the rule that the slope of cosh is sinh.

### `dual_tanh`

**In plain words:** Gives the hyperbolic tangent of a number and its slope.

- **Call:** `ricemath.algebras.dual_tanh(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double 2-by-N array | row 1: any unit; row 2: unit of row 1 per unit of the variable | each column is a dual number `[value; slope]` | finite |

- **Result:** Double 2-by-N array: each column is `[f(value); f'(value) * slope]`.
- **Errors:** an input is NaN or infinity (`ricemath:algebras:invalid_input`), or a step gives no finite number (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.dual_tanh([0.5; 1]), 8))
```

```text
[0.46211716;0.78644773]
```

- **Method:** Uses the rule that the slope of tanh is one minus tanh squared.

### `dual_atan`

**In plain words:** Gives the angle whose tangent is the number, and its slope.

- **Call:** `ricemath.algebras.dual_atan(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double 2-by-N array | row 1: any unit; row 2: unit of row 1 per unit of the variable | each column is a dual number `[value; slope]` | finite |

- **Result:** Double 2-by-N array: each column is `[f(value); f'(value) * slope]`.
- **Errors:** an input is NaN or infinity (`ricemath:algebras:invalid_input`), or a step gives no finite number (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.dual_atan([0.5; 1]), 8))
```

```text
[0.46364761;0.8]
```

- **Method:** Uses the rule that the slope of arctangent is one over one plus the square.

### `dual_sqrt`

**In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.

- **Call:** `ricemath.algebras.dual_sqrt(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double 2-by-N array | row 1: any unit; row 2: unit of row 1 per unit of the variable | each column is a dual number `[value; slope]` | finite |

- **Result:** Double 2-by-N array: each column is `[f(value); f'(value) * slope]`.
- **Errors:** an input is NaN or infinity (`ricemath:algebras:invalid_input`); the value is 0 or less, or a step gives no finite number (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.dual_sqrt([4; 1]), 8))
```

```text
[2;0.25]
```

- **Method:** Uses the rule that the slope of the square root is one over twice the root.

### `dual_powf`

**In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.

- **Call:** `ricemath.algebras.dual_powf(x, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double 2-by-N array | row 1: any unit; row 2: unit of row 1 per unit of the variable | each column is a dual number `[value; slope]` | finite; value above 0 |
  | `p` | double scalar | none | the exponent | finite |

- **Result:** Double 2-by-N array: each column is `[value^p; p * value^(p-1) * slope]`.
- **Errors:** an input is NaN or infinity (`ricemath:algebras:invalid_input`); the value is 0 or less, or a step gives no finite number (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.dual_powf([4; 1], 0.5), 8))
```

```text
[2;0.25]
```

- **Method:** Uses the power rule for the slope.

### `left_mul_matrix`

**In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.

- **Call:** `ricemath.algebras.left_mul_matrix(sig, x1)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |

- **Result:** Column vector of `(2^numel(sig))^2` doubles: the matrix, row by row.
- **Errors:** `a` has the wrong length or holds NaN or infinity (`ricemath:algebras:invalid_input`); a number gets too big for the type (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.left_mul_matrix([-1], [1, 2]), 8))
```

```text
[1;-2;2;1]
```

- **Method:** Fills each column with the product of `a` and one basic block.

### `right_mul_matrix`

**In plain words:** Gives the matrix that multiplies by `a` on the right.

- **Call:** `ricemath.algebras.right_mul_matrix(sig, x1)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |

- **Result:** Column vector of `(2^numel(sig))^2` doubles: the matrix, row by row.
- **Errors:** `a` has the wrong length or holds NaN or infinity (`ricemath:algebras:invalid_input`); a number gets too big for the type (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.right_mul_matrix([-1], [1, 2]), 8))
```

```text
[1;-2;2;1]
```

- **Method:** Fills each column with the product of one basic block and `a`.

### `cross7`

**In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.

- **Call:** `ricemath.algebras.cross7(u, v)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double 7-by-N array | any unit | each column is a vector of 7 numbers | finite |
  | `v` | double 7-by-N array | any unit | each column is a vector of 7 numbers | finite |

- **Result:** Double 7-by-N array: the cross product of each pair of columns.
- **Errors:** `u` or `v` holds NaN or infinity (`ricemath:algebras:invalid_input`); a product or sum gets too big for the type (`ricemath:algebras:no_value`).. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.cross7([1; 0; 0; 0; 0; 0; 0], [0; 1; 0; 0; 0; 0; 0]), 8))
```

```text
[0;0;1;0;0;0;0]
```

- **Method:** Takes the imaginary part of the octonion product of `(0, u)` and `(0, v)`.

### `version`

**In plain words:** Tells you the version of the C library that the package uses.

- **Call:** `ricemath.algebras.version()`
- **Inputs:**
  none

- **Result:** Character vector, the version of the C library.
- **Errors:** none. A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(ricemath.algebras.version())
```

```text
0.1.2
```

- **Method:** Reads the version text of the C library.

### `division_moufang_left`

**In plain words:** Checks the left Moufang law for three elements. The answer is zero when the law holds, as it does in an octonion algebra.

- **Call:** `ricemath.algebras.division_moufang_left(sig, x1, x2, x3)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |
  | `x2` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |
  | `x3` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |

- **Result:** Column vector of `2^numel(sig)` doubles, the result element, real part first.
- **Errors:** a value or step that gives no finite number (`ricemath:algebras:no_value`); an input that holds NaN or infinity (`ricemath:algebras:invalid_input`). A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.division_moufang_left([-1, -1, -1], [0, 1, 0, 0, 0, 0, 0, 0], [0, 0, 1, 0, 0, 0, 0, 0], [0, 0, 0, 0, 1, 0, 0, 0]), 8))
```

```text
[0;0;0;0;0;0;0;0]
```

- **Method:** Computes both sides of the left Moufang law and subtracts them.

### `division_moufang_right`

**In plain words:** Checks the right Moufang law for three elements. The answer is zero when the law holds, as it does in an octonion algebra.

- **Call:** `ricemath.algebras.division_moufang_right(sig, x1, x2, x3)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |
  | `x2` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |
  | `x3` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |

- **Result:** Column vector of `2^numel(sig)` doubles, the result element, real part first.
- **Errors:** a value or step that gives no finite number (`ricemath:algebras:no_value`); an input that holds NaN or infinity (`ricemath:algebras:invalid_input`). A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.division_moufang_right([-1, -1, -1], [0, 1, 0, 0, 0, 0, 0, 0], [0, 0, 1, 0, 0, 0, 0, 0], [0, 0, 0, 0, 1, 0, 0, 0]), 8))
```

```text
[0;0;0;0;0;0;0;0]
```

- **Method:** Computes both sides of the right Moufang law and subtracts them.

### `division_moufang_middle`

**In plain words:** Checks the middle Moufang law for three elements. The answer is zero when the law holds, as it does in an octonion algebra.

- **Call:** `ricemath.algebras.division_moufang_middle(sig, x1, x2, x3)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |
  | `x2` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |
  | `x3` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |

- **Result:** Column vector of `2^numel(sig)` doubles, the result element, real part first.
- **Errors:** a value or step that gives no finite number (`ricemath:algebras:no_value`); an input that holds NaN or infinity (`ricemath:algebras:invalid_input`). A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.division_moufang_middle([-1, -1, -1], [0, 1, 0, 0, 0, 0, 0, 0], [0, 0, 1, 0, 0, 0, 0, 0], [0, 0, 0, 0, 1, 0, 0, 0]), 8))
```

```text
[0;0;0;0;0;0;0;0]
```

- **Method:** Computes both sides of the middle Moufang law and subtracts them.

### `sin`

**In plain words:** Gives the sine of an element of any algebra of the library.

- **Call:** `ricemath.algebras.sin(sig, x1)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |

- **Result:** Column vector of `2^numel(sig)` doubles, the result element, real part first.
- **Errors:** a value or step that gives no finite number (`ricemath:algebras:no_value`); an input that holds NaN or infinity (`ricemath:algebras:invalid_input`). A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.sin([-1, -1], [1, 2, 3, 4]), 8))
```

```text
[91.783716;21.886487;32.82973;43.772974]
```

- **Method:** Splits the element into its real and other parts and uses the series of each part.

### `cos`

**In plain words:** Gives the cosine of an element of any algebra of the library.

- **Call:** `ricemath.algebras.cos(sig, x1)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |

- **Result:** Column vector of `2^numel(sig)` doubles, the result element, real part first.
- **Errors:** a value or step that gives no finite number (`ricemath:algebras:no_value`); an input that holds NaN or infinity (`ricemath:algebras:invalid_input`). A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.cos([-1, -1], [1, 2, 3, 4]), 8))
```

```text
[58.933646;-34.086184;-51.129276;-68.172367]
```

- **Method:** Splits the element into its real and other parts and uses the series of each part.

### `sinh`

**In plain words:** Gives the hyperbolic sine of an element of any algebra of the library.

- **Call:** `ricemath.algebras.sinh(sig, x1)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |

- **Result:** Column vector of `2^numel(sig)` doubles, the result element, real part first.
- **Errors:** a value or step that gives no finite number (`ricemath:algebras:no_value`); an input that holds NaN or infinity (`ricemath:algebras:invalid_input`). A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.sinh([-1, -1], [1, 2, 3, 4]), 8))
```

```text
[0.73233761;-0.44820745;-0.67231117;-0.8964149]
```

- **Method:** Splits the element into its real and other parts and uses the series of each part.

### `cosh`

**In plain words:** Gives the hyperbolic cosine of an element of any algebra of the library.

- **Call:** `ricemath.algebras.cosh(sig, x1)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |

- **Result:** Column vector of `2^numel(sig)` doubles, the result element, real part first.
- **Errors:** a value or step that gives no finite number (`ricemath:algebras:no_value`); an input that holds NaN or infinity (`ricemath:algebras:invalid_input`). A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.cosh([-1, -1], [1, 2, 3, 4]), 8))
```

```text
[0.96158512;-0.34135217;-0.51202826;-0.68270435]
```

- **Method:** Splits the element into its real and other parts and uses the series of each part.

### `dual_asin`

**In plain words:** Gives the arcsine of a number and its slope in one call.

- **Call:** `ricemath.algebras.dual_asin(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double 2-by-N array | row 1: any unit; row 2: unit of row 1 per unit of the variable | each column is a dual number `[value; slope]` | finite |

- **Result:** Double 2-by-N array: each column is `[f(value); f'(value) * slope]`.
- **Errors:** the value is outside -1 to 1 (`ricemath:algebras:no_value`). A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.dual_asin([0.5; 1]), 8))
```

```text
[0.52359878;1.1547005]
```

- **Method:** Uses the rule that the slope of arcsine is one over the square root of one minus the square.

### `dual_acos`

**In plain words:** Gives the arccosine of a number and its slope in one call.

- **Call:** `ricemath.algebras.dual_acos(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double 2-by-N array | row 1: any unit; row 2: unit of row 1 per unit of the variable | each column is a dual number `[value; slope]` | finite |

- **Result:** Double 2-by-N array: each column is `[f(value); f'(value) * slope]`.
- **Errors:** the value is outside -1 to 1 (`ricemath:algebras:no_value`). A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.dual_acos([0.5; 1]), 8))
```

```text
[1.0471976;-1.1547005]
```

- **Method:** Uses the rule that the slope of arccosine is minus one over the square root of one minus the square.

### `dual_asinh`

**In plain words:** Gives the inverse hyperbolic sine of a number and its slope in one call.

- **Call:** `ricemath.algebras.dual_asinh(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double 2-by-N array | row 1: any unit; row 2: unit of row 1 per unit of the variable | each column is a dual number `[value; slope]` | finite |

- **Result:** Double 2-by-N array: each column is `[f(value); f'(value) * slope]`.
- **Errors:** a value or step that gives no finite number (`ricemath:algebras:no_value`); an input that holds NaN or infinity (`ricemath:algebras:invalid_input`). A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.dual_asinh([0.5; 1]), 8))
```

```text
[0.48121183;0.89442719]
```

- **Method:** Uses the rule that the slope is one over the square root of the square plus one.

### `dual_acosh`

**In plain words:** Gives the inverse hyperbolic cosine of a number and its slope in one call.

- **Call:** `ricemath.algebras.dual_acosh(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double 2-by-N array | row 1: any unit; row 2: unit of row 1 per unit of the variable | each column is a dual number `[value; slope]` | finite |

- **Result:** Double 2-by-N array: each column is `[f(value); f'(value) * slope]`.
- **Errors:** the value is less than 1 (`ricemath:algebras:no_value`). A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.dual_acosh([2; 1]), 8))
```

```text
[1.3169579;0.57735027]
```

- **Method:** Uses the rule that the slope is one over the square root of the square minus one.

### `dual_atanh`

**In plain words:** Gives the inverse hyperbolic tangent of a number and its slope in one call.

- **Call:** `ricemath.algebras.dual_atanh(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double 2-by-N array | row 1: any unit; row 2: unit of row 1 per unit of the variable | each column is a dual number `[value; slope]` | finite |

- **Result:** Double 2-by-N array: each column is `[f(value); f'(value) * slope]`.
- **Errors:** the value is outside -1 to 1 (`ricemath:algebras:no_value`). A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.dual_atanh([0.5; 1]), 8))
```

```text
[0.54930614;1.3333333]
```

- **Method:** Uses the rule that the slope is one over one minus the square.

### `dual_exp_m1`

**In plain words:** Gives `exp(x) - 1` and its slope. It stays exact for a value near 0.

- **Call:** `ricemath.algebras.dual_exp_m1(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double 2-by-N array | row 1: any unit; row 2: unit of row 1 per unit of the variable | each column is a dual number `[value; slope]` | finite |

- **Result:** Double 2-by-N array: each column is `[f(value); f'(value) * slope]`.
- **Errors:** a value or step that gives no finite number (`ricemath:algebras:no_value`); an input that holds NaN or infinity (`ricemath:algebras:invalid_input`). A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.dual_exp_m1([0.5; 1]), 8))
```

```text
[0.64872127;1.6487213]
```

- **Method:** Uses the rule that the slope of `exp(x) - 1` is `exp(x)`.

### `dual_ln_1p`

**In plain words:** Gives `ln(1 + x)` and its slope. It stays exact for a value near 0.

- **Call:** `ricemath.algebras.dual_ln_1p(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double 2-by-N array | row 1: any unit; row 2: unit of row 1 per unit of the variable | each column is a dual number `[value; slope]` | finite |

- **Result:** Double 2-by-N array: each column is `[f(value); f'(value) * slope]`.
- **Errors:** the value is -1 or less (`ricemath:algebras:no_value`). A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.dual_ln_1p([0.5; 1]), 8))
```

```text
[0.40546511;0.66666667]
```

- **Method:** Uses the rule that the slope of `ln(1 + x)` is one over `1 + x`.

### `split_sqrt`

**In plain words:** Gives the square root of a split-complex number.

- **Call:** `ricemath.algebras.split_sqrt(z)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | double 2-by-N array | one unit for both rows | each column is a split-complex number `[part 0; part 1]` | finite |

- **Result:** Double 2-by-N array, one split-complex result for each column.
- **Errors:** a value or step that gives no finite number (`ricemath:algebras:no_value`); an input that holds NaN or infinity (`ricemath:algebras:invalid_input`). A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.split_sqrt([5; 3]), 8))
```

```text
[2.1213203;0.70710678]
```

- **Method:** Takes the square root in the null basis, one part at a time.

### `split_sin`

**In plain words:** Gives the sine of a split-complex number.

- **Call:** `ricemath.algebras.split_sin(z)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | double 2-by-N array | one unit for both rows | each column is a split-complex number `[part 0; part 1]` | finite |

- **Result:** Double 2-by-N array, one split-complex result for each column.
- **Errors:** a value or step that gives no finite number (`ricemath:algebras:no_value`); an input that holds NaN or infinity (`ricemath:algebras:invalid_input`). A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.split_sin([0.5; 0.25]), 8))
```

```text
[0.46452136;0.2171174]
```

- **Method:** Uses the sine in the null basis, one part at a time.

### `split_cos`

**In plain words:** Gives the cosine of a split-complex number.

- **Call:** `ricemath.algebras.split_cos(z)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | double 2-by-N array | one unit for both rows | each column is a split-complex number `[part 0; part 1]` | finite |

- **Result:** Double 2-by-N array, one split-complex result for each column.
- **Errors:** a value or step that gives no finite number (`ricemath:algebras:no_value`); an input that holds NaN or infinity (`ricemath:algebras:invalid_input`). A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.split_cos([0.5; 0.25]), 8))
```

```text
[0.85030065;-0.11861178]
```

- **Method:** Uses the cosine in the null basis, one part at a time.

### `two_term_zero_divisors`

**In plain words:** Lists the pairs of two-term elements of an algebra whose product is zero. A zero divisor is a non-zero element that gives zero when you multiply it by another non-zero element.

- **Call:** `ricemath.algebras.two_term_zero_divisors(sig)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |

- **Result:** Column vector of the entries `[i; j; s; k; l; t]`, six numbers for each pair (block numbers and signs).
- **Errors:** a value or step that gives no finite number (`ricemath:algebras:no_value`); an input that holds NaN or infinity (`ricemath:algebras:invalid_input`). A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(numel(ricemath.algebras.two_term_zero_divisors([-1, -1, -1, -1])))
```

```text
2016
```

- **Method:** Tests every pair of two-term sums of basic blocks.

### `is_zero_divisor_pair`

**In plain words:** Tells you whether two non-zero elements multiply to zero.

- **Call:** `ricemath.algebras.is_zero_divisor_pair(sig, x1, x2)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | picks the algebra | 0 to 6 values, each -1, 0 or 1 |
  | `x1` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |
  | `x2` | double vector | none | element, real part first | exactly `2^numel(sig)` finite numbers |

- **Result:** Double scalar: 1 when the product is zero, else 0.
- **Errors:** a value or step that gives no finite number (`ricemath:algebras:no_value`); an input that holds NaN or infinity (`ricemath:algebras:invalid_input`). A complex or sparse input, or an array of the wrong size, gives `ricemath:algebras:invalid_input`. Catch it with `try` and `catch err` (`err.identifier`), or use the two-output form.

- **Example:**

```matlab
disp(mat2str(ricemath.algebras.is_zero_divisor_pair([-1, -1, -1, -1], [0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, -1]), 8))
```

```text
1
```

- **Method:** Multiplies the two elements and tests the result for zero.

## Exact values, bounds, uncertainty and rotations

These functions come from a second MEX file, `ricemath_algebras_exact_mex` (`matlab/src/mex_exact.c`). Build it with the same
command as the first one, with `matlab/src/mex_exact.c` in place of `matlab/src/mex_core.c` and the output name
`ricemath_algebras_exact_mex`. They have the same errors and the same two output forms as the functions above: one output throws
`ricemath:algebras:<kind>`; `[out, err]` returns the error as a struct. The functions that return a covariance throw their errors.

**Fractions.** A list of `n` fractions is a 2 by `n` array: row 1 holds the numerators, row 2 the denominators, each a whole number
below 2^53. A result is in lowest terms with a positive denominator. A result part above 2^53 gives `ricemath:algebras:overflow`;
use the text functions `big_ratio_normalize` and `big_ratio_quotient` for long fractions (any number of digits, text `'p/q'` or
`'p'`). **Intervals.** A list of `n` intervals is a 2 by `n` array: row 1 holds `lo`, row 2 holds `hi`. The result interval holds
the exact result for every point of the input intervals, and for every bracketing of a chain of products.
**Uncertainty.** A covariance is a square matrix: 3 by 3 for a rotation (unit: angle squared, or the unit of the vector squared), and
`2^n` by `2^n` for a product. The functions `rotate`, `compose`, `inverse_rotation` and `mul_std_dev` take the optional last argument
`std_dev`; with it the result is a struct with the fields `value` and `covariance`.

| Function | Inputs (unit) | Result (unit) |
|---|---|---|
| `ricemath.algebras.ratio_new(num, den)` | whole numbers | 2 by 1 `[num; den]` in lowest terms |
| `ricemath.algebras.ratio_inverse(num, den)` | whole numbers (unit u) | 2 by 1 `[num; den]` (unit 1/u); 0 is `no_value` |
| `ricemath.algebras.exact_mul(sig, a, b)` | `sig`, fractions `a` (u), `b` (v) | 2 by 2^n fractions (u v) |
| `ricemath.algebras.exact_conj(sig, a)` | `sig`, fractions `a` (u) | 2 by 2^n fractions (u) |
| `ricemath.algebras.exact_norm(sig, a)` | `sig`, fractions `a` (u) | 2 by 1 fraction (u^2) |
| `ricemath.algebras.associator_exact(sig, a, b, c)` | `sig`, fractions `a` (u), `b` (v), `c` (w) | 2 by 2^n fractions (u v w) |
| `ricemath.algebras.inverse_exact(sig, a)` | `sig`, fractions `a` (u) | 2 by 2^n fractions (1/u); a zero norm is `no_value` |
| `ricemath.algebras.div_right_exact(sig, a, b)` | `sig`, fractions `a` (u), `b` (v) | 2 by 2^n fractions (u/v), the quotient a inverse(b); a zero norm of `b` is `no_value` |
| `ricemath.algebras.div_left_exact(sig, a, b)` | `sig`, fractions `a` (u), `b` (v) | 2 by 2^n fractions (u/v), the quotient inverse(b) a |
| `ricemath.algebras.zero_divisor_quartic(v)` | 2 by 16 fractions (u) | 2 by 1 fraction (u^4) |
| `ricemath.algebras.left_determinant(v)` | 2 by 16 fractions (u) | 2 by 1 fraction (u^16) |
| `ricemath.algebras.big_ratio_normalize(x)` | text (any unit) | text in lowest terms |
| `ricemath.algebras.big_ratio_quotient(x, y)` | text `x` (u), text `y` (v) | text `x/y` (u/v); `y = 0` is `no_value` |
| `ricemath.algebras.interval_mul(sig, a, b)` | `sig`, intervals `a` (u), `b` (v) | 2 by 2^n intervals (u v) |
| `ricemath.algebras.interval_inverse(sig, a)` | `sig`, intervals `a` (u) | 2 by 2^n intervals (1/u); a norm interval that holds 0 is `no_value` |
| `ricemath.algebras.interval_norm(sig, a)` | `sig`, intervals `a` (u) | 2 by 1 interval (u^2) |
| `ricemath.algebras.quaternion_mul(a, b)` | 4 coefficients each (u, v) | 4 by 1 (u v) |
| `ricemath.algebras.octonion_mul(a, b)` | 8 coefficients each (u, v) | 8 by 1 (u v) |
| `ricemath.algebras.split_octonion_mul(a, b)` | 8 coefficients each (u, v) | 8 by 1 (u v) |
| `ricemath.algebras.octonion_table_product(table, i, j)` | table 0 (doubling) or 1 (cycling); basis numbers 0 to 7 | `[sign; index]` |
| `ricemath.algebras.rotate(q, v, std_dev)` | quaternion `q`, vector `v` (u), optional `{cq, cv}` | 3 by 1 (u); with `std_dev` a struct (covariance in u^2) |
| `ricemath.algebras.rotate_u(q, cq, v, cv)` | as `rotate`, covariances required | `[value, covariance]` |
| `ricemath.algebras.compose(a, b, std_dev)` | quaternions, optional `{ca, cb}` (angle^2) | 4 by 1; with `std_dev` a struct |
| `ricemath.algebras.compose_u(a, ca, b, cb)` | as `compose`, covariances required | `[value, covariance]` |
| `ricemath.algebras.inverse_rotation(q, std_dev)` | quaternion, optional covariance (angle^2) | 4 by 1; with `std_dev` a struct |
| `ricemath.algebras.inverse_rotation_u(q, cq)` | quaternion and covariance | `[value, covariance]` |
| `ricemath.algebras.mul_std_dev(sig, a, b, std_dev)` | `sig`, `a` (u), `b` (v), optional `{ca, cb}` (u^2, v^2) | 2^n by 1 (u v); with `std_dev` a struct |
| `ricemath.algebras.mul_u(sig, a, ca, b, cb)` | as `mul_std_dev`, covariances required | `[value, covariance]` ((u v)^2) |
| `ricemath.algebras.div_right_u(sig, a, ca, b, cb)` | as `mul_u` | `[value, covariance]` of a inverse(b) ((u/v)^2) |
| `ricemath.algebras.div_left_u(sig, a, ca, b, cb)` | as `mul_u` | `[value, covariance]` of inverse(b) a ((u/v)^2) |
| `ricemath.algebras.evaluate_u(sig, steps, inputs, covs)` | `steps` whole numbers (k >= 0 pushes input k; -1 mul, -2 add, -3 sub, -4 neg, -5 conj, -6 inv), `inputs` 2^n by k, `covs` 2^n by 2^n by k | `[value, covariance]`; an input used twice is one variable |
| `ricemath.algebras.rotation_to_matrix(q)` | quaternion (w, x, y, z) | 3 by 3 matrix |
| `ricemath.algebras.from_axis_angle(axis, angle)` | axis (3 numbers), angle (radian) | 4 by 1 unit quaternion |
| `ricemath.algebras.angle_between(a, b)` | quaternions | angle (radian) |
| `ricemath.algebras.slerp(a, b, t)` | quaternions, `t` unitless | 4 by 1 quaternion |
| `ricemath.algebras.rotation_from_matrix(matrix)` | 3 by 3 rotation matrix | 4 by 1 unit quaternion |
| `ricemath.algebras.to_axis_angle(q)` | quaternion (w, x, y, z) | `[axis, angle]`: 3 by 1 and radian |
| `ricemath.algebras.from_rotation_vector(vector)` | 3 numbers (length is the angle in radian) | 4 by 1 unit quaternion |
| `ricemath.algebras.to_rotation_vector(q)` | quaternion (w, x, y, z) | 3 by 1 (length is the angle in radian) |
| `ricemath.algebras.from_euler(angles, order)` | 3 angles (radian), order 0 to 11 (0 xyz, 1 xzy, 2 yxz, 3 yzx, 4 zxy, 5 zyx, 6 xyx, 7 xzx, 8 yxy, 9 yzy, 10 zxz, 11 zyz) | 4 by 1 unit quaternion |
| `ricemath.algebras.to_euler(q, order)` | quaternion, order 0 to 11 | `[angles, gimbal]`: 3 by 1 (radian) and 1 at gimbal lock, else 0 |
| `ricemath.algebras.mean_rotation(quaternions, weights)` | 4 by n quaternions, n weights, n at most 64 | 4 by 1 unit quaternion |
| `ricemath.algebras.bracketing_length(n)` | number of factors n | steps of a bracketing: 2n - 1 |
| `ricemath.algebras.check_expression(steps, input_count)` | `steps` (k >= 0 pushes input k; -1 mul, -2 add, -3 sub, -4 neg, -5 conj, -6 inv), number of inputs | stack size; a bad step is `invalid_input` |
| `ricemath.algebras.left_bracketing(n)` | number of factors n | column of 2n - 1 step codes of ((x0 x1) x2) ... |
| `ricemath.algebras.right_bracketing(n)` | number of factors n | column of 2n - 1 step codes of x0 (x1 (x2 ...)) |
| `ricemath.algebras.balanced_bracketing(n)` | number of factors n | column of 2n - 1 step codes |
| `ricemath.algebras.bracketing_count(n)` | number of factors n | Catalan number; `no_value` for n = 0 or an overflow of uint64 |
| `ricemath.algebras.next_bracketing(word)` | step codes of a bracketing | `[word, more]`: the next bracketing, and 1 or 0 when `word` was the last one |
| `ricemath.algebras.conj_interval(sig, a)` | `sig`, intervals `a` (u) | 2 by 2^n intervals (u) |
| `ricemath.algebras.associator_interval(sig, a, b, c)` | `sig`, intervals `a` (u), `b` (v), `c` (w) | 2 by 2^n intervals (u v w) |
| `ricemath.algebras.evaluate_interval(sig, steps, inputs, input_count)` | `sig`, `steps`, 2 by (input_count 2^n) intervals | 2 by 2^n intervals; an inverse of a norm interval that holds 0 is `no_value` |
| `ricemath.algebras.product_all_orders_interval(sig, factors, factor_count)` | `sig`, 2 by (factor_count 2^n) intervals | 2 by 2^n intervals that hold every bracketing |

The sedenion zero divisors are `ricemath.algebras.two_term_zero_divisors` and `ricemath.algebras.is_zero_divisor_pair` (above).

### Three examples

An exact inverse: the inverse of the quaternion 1/2 + (1/3) i (`sig` with two gammas of -1 is the quaternions; the other parts are zero).

```matlab
a = [1 1 0 0; 2 3 1 1];
n = ricemath.algebras.exact_norm([-1, -1], a);
c = ricemath.algebras.exact_conj([-1, -1], a);
inv = ricemath.algebras.exact_mul([-1, -1], c, [n(2) 0 0 0; n(1) 1 1 1]);
fprintf('%d/%d ', inv); fprintf('\n');
```

```text
18/13 -12/13 0/1 0/1
```

A bound over all bracketings: the hull of `(a b) c` and `a (b c)` for three interval elements.

```matlab
a = [1 0; 2 1]; b = [0.5 0; 0.75 1]; c = [-1 0; 2 1];
left = ricemath.algebras.interval_mul(-1, ricemath.algebras.interval_mul(-1, a, b), c);
right = ricemath.algebras.interval_mul(-1, a, ricemath.algebras.interval_mul(-1, b, c));
hull = [min(left(1, :), right(1, :)); max(left(2, :), right(2, :))];
fprintf('%g ', hull); fprintf('\n');
```

```text
-6.25 4 -3.75 7
```

A rotation with uncertainty: rotate the vector `(1, 0, 0)` by 120 degrees about `(1, 1, 1)`, with the standard covariance `1e-4` on the
rotation and none on the vector. The value and the diagonal of the covariance:

```matlab
r = ricemath.algebras.rotate([0.5; 0.5; 0.5; 0.5], [1; 0; 0], {1e-4 * eye(3), zeros(3)});
fprintf('%g ', r.value); fprintf('| '); fprintf('%g ', diag(r.covariance)); fprintf('\n');
```

```text
0 1 0 | 0.0001 0 0.0001
```

## Integral quaternions and octonions

These functions work on the Hurwitz quaternions and the integral octonions of the three orders (1 to 3). An element is a column of whole numbers in doubled coordinates: the value 1/2 is stored as 1, so a Hurwitz quaternion has four coordinates that are all even or all odd. Every input is a real array of whole numbers below 2^53 (the nearest functions with float input take any finite number). Every result comes from the C library; the wrappers do no arithmetic. A norm is the whole-number norm of the element itself, not of the doubled coordinates. An input that is not an element of the set throws `ricemath:algebras:invalid_input`; a result that does not fit throws `ricemath:algebras:overflow`. With two outputs, `[out, err] = ...` returns the error as a struct.

| Function | Inputs (unit) | Result (unit) |
|---|---|---|
| `ricemath.algebras.is_hurwitz(x)` | 4 doubled coordinates `x` (u) | 0 or 1 |
| `ricemath.algebras.is_integral_octonion(order, x)` | `order` 1 to 3; 8 doubled coordinates `x` (u) | 0 or 1 |
| `ricemath.algebras.hurwitz_mul(a, b)` | 4 doubled coordinates each, Hurwitz (u, v) | 4 by 1 doubled (u v) |
| `ricemath.algebras.hurwitz_norm(a)` | 4 doubled coordinates, Hurwitz (u) | whole number (u^2) |
| `ricemath.algebras.integral_octonion_mul(order, a, b)` | `order`; 8 doubled coordinates each (u, v) | 8 by 1 doubled (u v) |
| `ricemath.algebras.octonion_norm(order, a)` | `order`; 8 doubled coordinates (u) | whole number (u^2) |
| `ricemath.algebras.hurwitz_count(n)` | positive whole number `n` (u^2) | number of Hurwitz quaternions of norm `n` |
| `ricemath.algebras.octonion_count(n)` | positive whole number `n` (u^2) | number of integral octonions of norm `n` |
| `ricemath.algebras.hurwitz_for_each(n)` | positive whole number `n` (u^2) | 4 by K doubled, one per column (u); K at most 2^20, else `overflow` |
| `ricemath.algebras.octonion_for_each(order, n)` | `order`; positive whole number `n` (u^2) | 8 by K doubled, one per column (u); K at most 2^20, else `overflow` |
| `ricemath.algebras.hurwitz_unit(index)` | `index` 0 to 23 | 4 by 1 doubled unit |
| `ricemath.algebras.octonion_unit(order, index)` | `order`; `index` from 0 | 8 by 1 doubled unit |
| `ricemath.algebras.hurwitz_nearest(p)` | 4 finite numbers (u, not doubled) | 4 by 1 doubled (u) |
| `ricemath.algebras.hurwitz_nearest_exact(p)` | 2 by 4 fractions, numerators in row 1, denominators in row 2 (u) | 4 by 1 doubled (u) |
| `ricemath.algebras.octonion_nearest(order, p)` | `order`; 8 finite numbers (u, not doubled) | 8 by 1 doubled (u) |
| `ricemath.algebras.octonion_nearest_exact(order, p)` | `order`; 2 by 8 fractions (u) | 8 by 1 doubled (u) |
| `ricemath.algebras.hurwitz_div_rem_right(a, b)` | 4 doubled coordinates each, `b` not zero (u, v) | 4 by 2: quotient `q`, remainder `r` with `a = q b + r`, norm `r` below norm `b` |
| `ricemath.algebras.hurwitz_div_rem_left(a, b)` | as above | 4 by 2: `a = b q + r` |
| `ricemath.algebras.octonion_div_rem_right(order, a, b)` | `order`; 8 doubled coordinates each, `b` not zero (u, v) | 8 by 2: quotient `q`, remainder `r` with `a = q b + r`, norm `r` below norm `b` |
| `ricemath.algebras.octonion_div_rem_left(order, a, b)` | as above | 8 by 2: `a = b q + r` |

### Example: division with remainder of integral octonions

Divide the integral octonion `a` by `b` (order 1, doubled coordinates). The result has the quotient in column 1 and the remainder in column 2. The norm of the remainder is smaller than the norm of `b`.

```matlab
a = [0 0 0 0 0 0 -4 2]'; b = [0 0 0 0 0 0 -2 -2]';
qr = ricemath.algebras.octonion_div_rem_right(1, a, b);
fprintf('q = %s\nr = %s\n', mat2str(qr(:, 1).'), mat2str(qr(:, 2).'));
fprintf('norm b = %d, norm r = %d\n', ricemath.algebras.octonion_norm(1, b), ricemath.algebras.octonion_norm(1, qr(:, 2)));
```

```text
q = [2 4 0 0 0 0 0 0]
r = [0 0 0 0 0 0 2 0]
norm b = 2, norm r = 1
```

## Zero divisors and octonion symmetries

These functions cover the zero divisors of the Cayley-Dickson algebras to dimension 64, the annihilator angles of sedenion zero divisors, and the symmetries of the octonions (derivations, automorphisms and triality). Every numeric result comes from the C library; the wrappers do no arithmetic. A signature `sig` lists the gammas of the doublings, so `[-1 -1 -1 -1 -1]` is the standard algebra of dimension 32. A matrix argument is a MATLAB matrix, and a list of matrices is an 8 by 8 by K array. The functions with the suffix `_i64` are exact: every input must be a whole number below 2^53. A wrong size, a gamma outside -1, 0 and 1, or a side other than 0 and 1 throws `ricemath:algebras:invalid_input`; an overflow of an exact result throws `ricemath:algebras:no_value`. With two outputs, `[out, err] = ...` returns the error as a struct (`exp_derivation` returns `[m, defect]` and throws its errors).

| Function | Inputs (unit) | Result (unit) |
|---|---|---|
| `ricemath.algebras.zero_divisor_work_len(levels)` | levels integer 0 to 6, the number of doublings; unitless. | scalar 4^levels, the entries of a work array; unitless. |
| `ricemath.algebras.is_zero_divisor_in(sig, side, v)` | sig gamma list, each -1, 0 or 1, at most 6 entries (dimension 2^length); unitless.; side 0 (left: v w = 0) or 1 (right: w v = 0); unitless.; v 2^length(sig) whole numbers; unit u. | scalar 1 (zero divisor) or 0; the zero element gives 0. |
| `ricemath.algebras.is_zero_divisor_float_in(sig, side, v)` | sig gamma list, each -1, 0 or 1, at most 6 entries (dimension 2^length); unitless.; side 0 (left: v w = 0) or 1 (right: w v = 0); unitless.; v 2^length(sig) finite numbers; unit u. | scalar 1 (zero divisor), 0 (not) or 2 (the test cannot decide). |
| `ricemath.algebras.annihilator_in(sig, side, v)` | sig gamma list, each -1, 0 or 1, at most 6 entries (dimension 2^length); unitless.; side 0 (left: v w = 0) or 1 (right: w v = 0); unitless.; v 2^length(sig) whole numbers; unit u. | matrix of 2^length(sig) rows, one basis vector per column, scaled to a common pivot; unit u^-1. |
| `ricemath.algebras.annihilator_float_in(sig, side, v)` | sig gamma list, each -1, 0 or 1, at most 6 entries (dimension 2^length); unitless.; side 0 (left: v w = 0) or 1 (right: w v = 0); unitless.; v 2^length(sig) finite numbers; unit u. | matrix of 2^length(sig) rows, one orthonormal basis vector per column; unitless. |
| `ricemath.algebras.two_term_zero_divisor_count(levels)` | levels integer 1 to 6, the number of doublings; unitless. | 2 by 1 column: elements, planes; unitless. |
| `ricemath.algebras.two_term_zero_divisor_planes(levels)` | levels integer 1 to 6, the number of doublings; unitless. | 2 by K array, one plane per column, in order; indices from 0; unitless. |
| `ricemath.algebras.annihilator_angles(v, u)` | v 16 numbers, a sedenion zero divisor; unit u.; u 16 numbers, a sedenion zero divisor; unit v. | 4 by 1 angles from smallest to largest, in [0, pi/2]; unit rad. |
| `ricemath.algebras.zero_divisor_from_octonions(a, b)` | a 7 numbers (e1 to e7), unit length; unitless.; b 7 numbers (e1 to e7), unit length, orthogonal to a; unitless. | 16 by 1 sedenion with a in entries 2 to 8 and b in entries 10 to 16 (e1 to e7, e9 to e15); unitless. |
| `ricemath.algebras.derivation_matrix(a, b)` | a 8 by 1 octonion (e0 to e7); unit u.; b 8 by 1 octonion (e0 to e7); unit u. | 8 by 8 matrix; unit u v. |
| `ricemath.algebras.is_derivation(m)` | m 8 by 8 matrix; unit u. | scalar 1 or 0. |
| `ricemath.algebras.is_automorphism(m)` | m 8 by 8 matrix; unit u. | scalar 1 or 0. |
| `ricemath.algebras.derivation_basis()` | none | 8 by 8 by 14 array; unitless. |
| `ricemath.algebras.automorphism_from_triple(u)` | u 8 by 3 array: three octonions, one per column; unit u. | 8 by 8 matrix; unitless. |
| `ricemath.algebras.triality_matrices(u)` | u 8 by 1 octonion (e0 to e7); unit u. | 8 by 8 by 3 array; unit u. |
| `ricemath.algebras.triality_identity_holds(u, x, y)` | u 8 by 1 octonion (e0 to e7); unit u.; x 8 by 1 octonion (e0 to e7); unit v.; y 8 by 1 octonion (e0 to e7); unit w. | scalar 1 or 0. |
| `ricemath.algebras.derivation_defect(m)` | m 8 by 8 matrix; unit u. | scalar, 0 for a derivation; unit u. |
| `ricemath.algebras.automorphism_defect(m)` | m 8 by 8 matrix; unit u. | scalar, 0 for an automorphism; unit u. |
| `ricemath.algebras.automorphism_from_triple_float(u, tol)` | u 8 by 3 array: three octonions, one per column; unit u.; tol non-negative number, the tolerance of the checks; unit u. | 8 by 8 matrix; unitless. |
| `ricemath.algebras.exp_derivation(d)` | d 8 by 8 derivation matrix; unit u. | [m, defect]: 8 by 8 automorphism and the scalar defect; unit u. |
| `ricemath.algebras.derivation_matrix_i64(a, b)` | a 8 by 1 octonion of whole numbers (e0 to e7); unit u.; b 8 by 1 octonion of whole numbers (e0 to e7); unit u. | 8 by 8 matrix; unit u v. |
| `ricemath.algebras.is_derivation_i64(m)` | m 8 by 8 matrix of whole numbers; unit u. | scalar 1 or 0. |
| `ricemath.algebras.is_automorphism_i64(m)` | m 8 by 8 matrix of whole numbers; unit u. | scalar 1 or 0. |
| `ricemath.algebras.derivation_basis_i64()` | none | 8 by 8 by 14 array; unitless. |
| `ricemath.algebras.automorphism_from_triple_i64(u)` | u 8 by 3 array of whole numbers: three octonions, one per column; unit u. | 8 by 8 matrix; unitless. |
| `ricemath.algebras.triality_matrices_i64(u)` | u 8 by 1 octonion of whole numbers (e0 to e7); unit u. | 8 by 8 by 3 array; unit u. |
| `ricemath.algebras.triality_identity_holds_i64(u, x, y)` | u 8 by 1 octonion of whole numbers (e0 to e7); unit u.; x 8 by 1 octonion of whole numbers (e0 to e7); unit v.; y 8 by 1 octonion of whole numbers (e0 to e7); unit w. | scalar 1 or 0. |

### Example: the zero divisors of dimension 32

The element `e1 + e10` of the algebra of dimension 32 is a zero divisor. Test it, count the vectors of its left annihilator, and count the two-term zero divisors of the algebra.

```matlab
sig = [-1 -1 -1 -1 -1];
v = zeros(32, 1); v(2) = 1; v(11) = 1;
fprintf('zero divisor: %d\n', ricemath.algebras.is_zero_divisor_in(sig, 0, v));
w = ricemath.algebras.annihilator_in(sig, 0, v);
fprintf('annihilator: %d vectors of %d coordinates\n', size(w, 2), size(w, 1));
c = ricemath.algebras.two_term_zero_divisor_count(5);
fprintf('two-term: %d elements in %d planes\n', c(1), c(2));
```

```text
zero divisor: 1
annihilator: 8 vectors of 32 coordinates
two-term: 588 elements in 294 planes
```

## Products of large elements

These functions work with elements that have up to 4096 parts. The plain call `ricemath.algebras.mul_large(gammas, a, b)` multiplies two elements. `gammas` lists one gamma (-1, 0 or 1) for each doubling, so an element has 2^length(gammas) parts. The fast form uses fewer operations for large sizes. The direct form is the plain sum of all pairs, and it is a check for the fast form. Inputs are real double arrays; MATLAB and Octave have one number type here, so there is no separate single-precision call. Each result is a column. An input of the wrong size or a gamma outside -1, 0, 1 gives `ricemath:algebras:invalid_input`.

| Call | Inputs | Result |
|---|---|---|
| `ricemath.algebras.large_work_len(n)` | n number of parts, a power of two up to 4096; unitless. | scalar, the length of the work array for n parts; unitless. |
| `ricemath.algebras.mul_large(gammas, a, b)` | gammas list of -1, 0 or 1; a, b 2^length(gammas) numbers; unit u and unit v. | column of 2^length(gammas) numbers; unit u v. |
| `ricemath.algebras.mul_large_fast(gammas, a, b)` | the same as mul_large. | the same as mul_large, with the fast method. |
| `ricemath.algebras.mul_large_direct(gammas, a, b)` | the same as mul_large. | the same as mul_large, by the sum of all pairs. |
| `ricemath.algebras.conj_large(gammas, a)` | gammas as above; a 2^length(gammas) numbers; unit u. | column, the conjugate of a; unit u. |
| `ricemath.algebras.norm_large(gammas, a)` | gammas as above; a 2^length(gammas) numbers; unit u. | scalar, the squared norm of a; unit u^2. |
| `ricemath.algebras.large_fast_multiplication_count(gammas)` | gammas as above. | scalar, the number of real multiplications of the fast method; unitless. |
| `ricemath.algebras.large_multiplication_count(gammas)` | gammas as above. | scalar, the number of real multiplications of the direct method; unitless. |

## Errors

There are two output forms:

- `out = ricemath.algebras.f(...)` throws an error. Its identifier is `ricemath:algebras:<kind>`. Catch it with `try` and `catch err`, and read `err.identifier` and `err.message`.
- `[out, err] = ricemath.algebras.f(...)` does not throw. On success `err` is empty. On a library error `out` is empty and `err` is a struct with the fields `status`, `kind_name`, `field`, `message` and `set`.

The identifiers:

| Identifier | Cause | What to correct |
|---|---|---|
| `ricemath:algebras:invalid_input` | A wrong class (complex, sparse), a wrong size, NaN, infinity or a value out of range | Change the input to a real finite array of the size that the function section gives |
| `ricemath:algebras:no_value` | The input is valid but no finite answer exists (for example the square root of a negative number) | Use an input in the domain of the function |

The library can also give the kinds `null_pointer`, `panic` and `unknown_error`. They show a fault in the package, not in your call.

## Number types

Every input is converted to `double`, and every result is `double`. Single-precision, integer and logical inputs are accepted. The result carries the bits of the Rust result of the C library, without rounding. The library is exact for integers that a `double` holds, and its float results follow the same checks as the Rust crate.

## Accuracy

The same functions in Rust are compared with exact and high-precision reference values. The report covers all 55 functions, with 1,453 exact rows, 1,244 single-precision rows and 1,255 double-precision rows.
A float result must be within `k * epsilon * scale` of the reference. The largest errors found are 1.279 (single precision) and 1.898 (double precision) in units of `epsilon * scale`.
These are measurements, not proofs for all inputs. The MATLAB and Octave package adds no rounding: an Octave test compares the bits of every test row with `typecast` to `uint64`.

## Release notes

- Unreleased: the package `ricemath.algebras` with 55 functions and the one-output and two-output error forms. It builds from a checkout with Octave 8.0 or later or with MATLAB. It is in no package registry.
- For the Rust crate (0.1.0 on 2026-12-07, 0.1.1 on 2026-12-08), the Python package (0.1.1 on 2026-12-09) and the JavaScript package (0.1.1 on 2026-12-12), see the full [CHANGELOG.md](https://github.com/ricemath/ricemath-algebras/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-algebras/issues).

## Technical notes

The wrapper files in `matlab/generated/+ricemath/+algebras/` are written by `tools/matlab/gen_mex.py`. Do not edit them by hand.
One MEX gateway, `matlab/src/mex_core.c`, calls the C library (`rm_algebras_<name>`, see [c-api.md](c-api.md)). Every argument of size k greater than 1 holds one element per column and the arguments broadcast.

`build_pkg(out_dir, mex_file)` copies `matlab/src`, `matlab/generated/+ricemath`, the MEX file, `DESCRIPTION`, an `INDEX` written from `gen_mex.py --list`, both licence files and an MIT `COPYING` file into a staging folder in `out_dir`. It writes `ricemath-algebras-<version>.tar.gz` there and never writes into the tree. The version is the version of `Cargo.toml`.

The MATLAB build is not run here: there is no MATLAB licence. `checkcode` is a check that you can run.

Checks:

- `miss_hit` (`mh_style`, `mh_lint`, `mh_metric --ci`) checks `matlab/`; the limits are in `matlab/miss_hit.cfg`.
- The gateway C file passes gcc with `-Werror`, `clang-tidy` and `cppcheck`.
- `python3 -I tools/matlab/gen_mex.py --check` finds a hand edit of `matlab/generated/`.
- `matlab/tests/run_tests.m` runs every `matlab/tests/test_*.m` with Octave `%!test` blocks: the replay of every test row, the quick start, every function example of this page, and the package.
- A lint exception is written as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

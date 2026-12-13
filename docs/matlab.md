# ricemath.algebras, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#vb)

This library does arithmetic with numbers that have more than one part. A complex number has two parts. A quaternion has four. You use such numbers to describe turns in space, motion in space-time and slopes of curves. A game maker uses quaternions to turn a 3D model without a flip. A physicist uses split-complex numbers to add speeds that are near the speed of light. A programmer uses dual numbers to get the exact slope of a formula. The library gives you the product, the inverse, the exponential and more for all these numbers. For example, you can multiply two turns and get one turn that does both.

## Install

The package is not in a registry. Build it from a checkout of this repository. You need Rust, a C compiler and Octave 8.0 or later (the tested host) or MATLAB.

- Supported hosts: Octave 8.0 or later on Linux (tested with Octave 11.1). MATLAB works with a MEX build that you make yourself. Nobody has run MATLAB on this package here.
- Import line: `addpath('matlab/src', 'matlab/generated', 'target/matlab');`. Then call `ricemath.algebras.<function>`.

### Build with Octave

From the repository root (these are the commands of `tools/gate.sh`):

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-algebras-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_algebras_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_algebras_mex.mex
```

Then use the functions from the tree:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
ricemath.algebras.dual_sqrt([4; 1])
```

To install an Octave package, build the tarball in a folder outside the tree and install it:

```octave
addpath('matlab/pkg');
tarball = build_pkg('/tmp/ricemath-pkg', 'target/matlab/ricemath_algebras_mex.mex');
pkg install -local /tmp/ricemath-pkg/ricemath-algebras-0.1.1.tar.gz
pkg load ricemath-algebras
```

`build_pkg(out_dir, mex_file)` copies `matlab/src`, `matlab/generated/+ricemath`, the MEX file,
`DESCRIPTION`, an `INDEX` written from `gen_mex.py --list`, both licence files and an MIT `COPYING` file into a staging
folder in `out_dir`, and writes `ricemath-algebras-<version>.tar.gz` there. It never writes into the
tree. The version is the version of `Cargo.toml`.

### Build with MATLAB

```sh
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c ...
  target/release/libricemath_algebras_capi.a -ldl -lpthread -lm ...
  -outdir target/matlab -output ricemath_algebras_mex
```

Build the C library first with the cargo command above. The command uses a Unix static library;
adapt library names and system libraries for the MATLAB host. The tests of this repository do not run this step, because they have no MATLAB licence.

## Quick start

This program gets a result and then shows an error. Run it after the `addpath` line above.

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

<!-- expected output of matlab/examples/example.m -->
```text
quaternion product: -60 12 30 24
dual sqrt: 2 0.25
quaternion exp: 0.540302305868 0.841470984808 0 0
quaternion norm: 30
octonions commute: 0
error: empty=1 kind=no_value status=2
```

## Functions

Every input is converted to `double`. Single precision, integer and logical inputs are accepted and converted. The library has no separate single-precision function: the result is always `double`.

`sig` is a vector of at most 6 values, each -1, 0 or 1. It picks the algebra. The element has `2^numel(sig)` coefficients, real part first. A dual number has 2 rows: value, then slope.

Two output forms:

- `out = ricemath.algebras.f(...)` throws an error.
- `[out, err] = ricemath.algebras.f(...)` does not throw. On success `err` is empty. On a library error `out` is empty and `err` is a struct. Its fields are `status`, `kind_name`, `field`, `message` and `set`.

**Index**

| Name | Section |
|---|---|
| `version` | [version](#version) |
| `dual_sin` | [dual_sin](#dual_sin) |
| `dual_cos` | [dual_cos](#dual_cos) |
| `dual_tan` | [dual_tan](#dual_tan) |
| `dual_sinh` | [dual_sinh](#dual_sinh) |
| `dual_cosh` | [dual_cosh](#dual_cosh) |
| `dual_tanh` | [dual_tanh](#dual_tanh) |
| `dual_atan` | [dual_atan](#dual_atan) |
| `dual_sqrt` | [dual_sqrt](#dual_sqrt) |
| `dual_powf` | [dual_powf](#dual_powf) |
| `dual_asin` | [dual_asin](#dual_asin) |
| `dual_acos` | [dual_acos](#dual_acos) |
| `dual_asinh` | [dual_asinh](#dual_asinh) |
| `dual_acosh` | [dual_acosh](#dual_acosh) |
| `dual_atanh` | [dual_atanh](#dual_atanh) |
| `dual_exp_m1` | [dual_exp_m1](#dual_exp_m1) |
| `dual_ln_1p` | [dual_ln_1p](#dual_ln_1p) |
| `cross7` | [cross7](#cross7) |
| `split_polar` | [split_polar](#split_polar) |
| `to_null_basis` | [to_null_basis](#to_null_basis) |
| `from_null_basis` | [from_null_basis](#from_null_basis) |
| `split_sqrt` | [split_sqrt](#split_sqrt) |
| `split_sin` | [split_sin](#split_sin) |
| `split_cos` | [split_cos](#split_cos) |
| `split_quaternion_to_matrix` | [split_quaternion_to_matrix](#split_quaternion_to_matrix) |
| `split_quaternion_from_matrix` | [split_quaternion_from_matrix](#split_quaternion_from_matrix) |
| `split_from_polar` | [split_from_polar](#split_from_polar) |
| `split_quaternion_kind` | [split_quaternion_kind](#split_quaternion_kind) |
| `basis_product` | [basis_product](#basis_product) |
| `cd_mul` | [mul (MATLAB name cd_mul)](#mul-matlab-name-cd_mul) |
| `cd_conj` | [conj (MATLAB name cd_conj)](#conj-matlab-name-cd_conj) |
| `cd_norm` | [norm (MATLAB name cd_norm)](#norm-matlab-name-cd_norm) |
| `division_inverse` | [inverse (MATLAB name division_inverse)](#inverse-matlab-name-division_inverse) |
| `division_div_right` | [div_right (MATLAB name division_div_right)](#div_right-matlab-name-division_div_right) |
| `division_div_left` | [div_left (MATLAB name division_div_left)](#div_left-matlab-name-division_div_left) |
| `division_commutator` | [commutator (MATLAB name division_commutator)](#commutator-matlab-name-division_commutator) |
| `division_associator` | [associator (MATLAB name division_associator)](#associator-matlab-name-division_associator) |
| `division_moufang_left` | [division_moufang_left](#division_moufang_left) |
| `division_moufang_right` | [division_moufang_right](#division_moufang_right) |
| `division_moufang_middle` | [division_moufang_middle](#division_moufang_middle) |
| `exp` | [exp](#exp) |
| `ln` | [ln](#ln) |
| `sin` | [sin](#sin) |
| `cos` | [cos](#cos) |
| `sinh` | [sinh](#sinh) |
| `cosh` | [cosh](#cosh) |
| `powf` | [powf](#powf) |
| `left_mul_matrix` | [left_mul_matrix](#left_mul_matrix) |
| `right_mul_matrix` | [right_mul_matrix](#right_mul_matrix) |
| `two_term_zero_divisors` | [two_term_zero_divisors](#two_term_zero_divisors) |
| `is_zero_divisor_pair` | [is_zero_divisor_pair](#is_zero_divisor_pair) |
| `is_commutative` | [is_commutative](#is_commutative) |
| `is_associative` | [is_associative](#is_associative) |
| `is_alternative` | [is_alternative](#is_alternative) |
| `is_flexible` | [is_flexible](#is_flexible) |
| `is_composition` | [is_composition](#is_composition) |

**Products, norms and division**

### `mul` (MATLAB name `cd_mul`)

**In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.

- **Call:** `out = ricemath.algebras.cd_mul(sig, x1, x2)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double vector | none | The first element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |
  | `x2` | double vector | none | The second element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |

- **Result:** Column of `2^numel(sig)` doubles: the product.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A number gets too big, or a step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:**

```matlab
%   Copyright (c) 2026 Kevin J. Rice
q = ricemath.algebras.cd_mul([-1, -1], [1, 2, 3, 4], [5, 6, 7, 8]);
```

<!-- expected output of the example above -->
```text
quaternion product: -60 12 30 24
```

- **Method:** Applies the Cayley-Dickson doubling rule level by level.

### `conj` (MATLAB name `cd_conj`)

**In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.

- **Call:** `out = ricemath.algebras.cd_conj(sig, x1)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double vector | none | The element. The real part comes first. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |

- **Result:** Column of `2^numel(sig)` doubles: the conjugate.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Negates every part except the first.

### `norm` (MATLAB name `cd_norm`)

**In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.

- **Call:** `out = ricemath.algebras.cd_norm(sig, x1)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double vector | none | The element. The real part comes first. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |

- **Result:** Double scalar: the norm.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A square or a sum gets too big. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:**

```matlab
fprintf('quaternion exp: %s\n', strtrim(sprintf('%.12g ', e)));
n = ricemath.algebras.cd_norm([-1, -1], [1, 2, 3, 4]);
```

<!-- expected output of the example above -->
```text
quaternion norm: 30
```

- **Method:** Adds each part squared, weighted by the signature.

### `basis_product`

**In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.

- **Call:** `out = ricemath.algebras.basis_product(sig, x1, x2)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double scalar | none | The number of the first block. | whole number, 0 to `2^numel(sig)-1` |
  | `x2` | double scalar | none | The number of the second block. | whole number, 0 to `2^numel(sig)-1` |

- **Result:** 2-by-1 double array `[sign; index]`. The sign is -1, 0 or 1. The index is the number of the result block.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Follows the doubling rule block by block.

### `inverse` (MATLAB name `division_inverse`)

**In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.

- **Call:** `out = ricemath.algebras.division_inverse(sig, x1)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double vector | none | An element that is not zero and has a norm that is not zero. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |

- **Result:** Column of `2^numel(sig)` doubles: the inverse.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: `x1` is zero, its norm is zero, or a step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Divides the conjugate by the norm.

### `div_right` (MATLAB name `division_div_right`)

**In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.

- **Call:** `out = ricemath.algebras.division_div_right(sig, x1, x2)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double vector | none | The element to divide. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |
  | `x2` | double vector | none | The divisor. It must have an inverse. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |

- **Result:** Column of `2^numel(sig)` doubles: the quotient.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: `x2` has no inverse, or a step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Multiplies `a` by the inverse of `b`.

### `div_left` (MATLAB name `division_div_left`)

**In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.

- **Call:** `out = ricemath.algebras.division_div_left(sig, x1, x2)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double vector | none | The element to divide. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |
  | `x2` | double vector | none | The divisor. It must have an inverse. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |

- **Result:** Column of `2^numel(sig)` doubles: the quotient.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: `x2` has no inverse, or a step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Multiplies the inverse of `b` by `a`.

### `commutator` (MATLAB name `division_commutator`)

**In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.

- **Call:** `out = ricemath.algebras.division_commutator(sig, x1, x2)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double vector | none | The first element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |
  | `x2` | double vector | none | The second element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |

- **Result:** Column of `2^numel(sig)` doubles: the commutator.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Computes both products and subtracts.

### `associator` (MATLAB name `division_associator`)

**In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.

- **Call:** `out = ricemath.algebras.division_associator(sig, x1, x2, x3)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double vector | none | The first element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |
  | `x2` | double vector | none | The second element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |
  | `x3` | double vector | none | The third element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |

- **Result:** Column of `2^numel(sig)` doubles: the associator.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Computes both groupings and subtracts.

### `division_moufang_left`

**In plain words:** Tests the left Moufang law for three elements. The result is zero when the law holds.

- **Call:** `out = ricemath.algebras.division_moufang_left(sig, x1, x2, x3)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double vector | none | The first element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |
  | `x2` | double vector | none | The second element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |
  | `x3` | double vector | none | The third element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |

- **Result:** Column of `2^numel(sig)` doubles: the difference of the two sides of the left Moufang law. It is zero when the law holds.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Computes both sides of the left Moufang law with `cd_mul` and subtracts them.

### `division_moufang_right`

**In plain words:** Tests the right Moufang law for three elements. The result is zero when the law holds.

- **Call:** `out = ricemath.algebras.division_moufang_right(sig, x1, x2, x3)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double vector | none | The first element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |
  | `x2` | double vector | none | The second element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |
  | `x3` | double vector | none | The third element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |

- **Result:** Column of `2^numel(sig)` doubles: the difference of the two sides of the right Moufang law. It is zero when the law holds.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Computes both sides of the right Moufang law with `cd_mul` and subtracts them.

### `division_moufang_middle`

**In plain words:** Tests the middle Moufang law for three elements. The result is zero when the law holds.

- **Call:** `out = ricemath.algebras.division_moufang_middle(sig, x1, x2, x3)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double vector | none | The first element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |
  | `x2` | double vector | none | The second element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |
  | `x3` | double vector | none | The third element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |

- **Result:** Column of `2^numel(sig)` doubles: the difference of the two sides of the middle Moufang law. It is zero when the law holds.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Computes both sides of the middle Moufang law with `cd_mul` and subtracts them.

**Exponentials and powers**

### `exp`

**In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.

- **Call:** `out = ricemath.algebras.exp(sig, x1)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double vector | none | The element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |

- **Result:** Column of `2^numel(sig)` doubles: the exponential.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:**

```matlab
fprintf('dual sqrt: %s\n', strtrim(sprintf('%.12g ', d)));
e = ricemath.algebras.exp([-1, -1], [0, 1, 0, 0]);
```

<!-- expected output of the example above -->
```text
quaternion exp: 0.540302305868 0.841470984808 0 0
```

- **Method:** Splits the element into its real and other parts and uses the series of each part.

### `ln`

**In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.

- **Call:** `out = ricemath.algebras.ln(sig, x1)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double vector | none | An element that has a logarithm. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |

- **Result:** Column of `2^numel(sig)` doubles: the logarithm.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: `x1` is zero, a negative real number, or outside the set where the logarithm exists; or a step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Splits the element into its real and other parts and uses the log of the size and the angle.

### `powf`

**In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.

- **Call:** `out = ricemath.algebras.powf(sig, x1, x2)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double vector | none | An element that has a logarithm. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |
  | `x2` | double scalar | none | The power. | finite |

- **Result:** Column of `2^numel(sig)` doubles: `x1` to the power `x2`.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: `ln` fails for `x1`, or a step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Computes `exp(p * ln(a))`.

### `sin`

**In plain words:** Gives the sine of an element of an algebra.

- **Call:** `out = ricemath.algebras.sin(sig, x1)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double vector | none | The element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |

- **Result:** Column of `2^numel(sig)` doubles: the sine.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Splits the element into its real and other parts and uses the series of each part.

### `cos`

**In plain words:** Gives the cosine of an element of an algebra.

- **Call:** `out = ricemath.algebras.cos(sig, x1)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double vector | none | The element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |

- **Result:** Column of `2^numel(sig)` doubles: the cosine.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Splits the element into its real and other parts and uses the series of each part.

### `sinh`

**In plain words:** Gives the hyperbolic sine of an element of an algebra.

- **Call:** `out = ricemath.algebras.sinh(sig, x1)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double vector | none | The element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |

- **Result:** Column of `2^numel(sig)` doubles: the hyperbolic sine.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Splits the element into its real and other parts and uses the series of each part.

### `cosh`

**In plain words:** Gives the hyperbolic cosine of an element of an algebra.

- **Call:** `out = ricemath.algebras.cosh(sig, x1)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double vector | none | The element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |

- **Result:** Column of `2^numel(sig)` doubles: the hyperbolic cosine.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Splits the element into its real and other parts and uses the series of each part.

**Algebra tests**

### `is_commutative`

**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.

- **Call:** `out = ricemath.algebras.is_commutative(sig)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |

- **Result:** Double scalar: 1 when the algebra has the property, else 0.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:**

```matlab
fprintf('quaternion norm: %s\n', strtrim(sprintf('%.12g ', n)));
c = ricemath.algebras.is_commutative([-1, -1, -1]);
```

<!-- expected output of the example above -->
```text
octonions commute: 0
```

- **Method:** Checks every pair of basic blocks.

### `is_associative`

**In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.

- **Call:** `out = ricemath.algebras.is_associative(sig)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |

- **Result:** Double scalar: 1 when the algebra has the property, else 0.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Checks every triple of basic blocks.

### `is_alternative`

**In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.

- **Call:** `out = ricemath.algebras.is_alternative(sig)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |

- **Result:** Double scalar: 1 when the algebra has the property, else 0.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Checks the alternative law on the basic blocks.

### `is_flexible`

**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

- **Call:** `out = ricemath.algebras.is_flexible(sig)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |

- **Result:** Double scalar: 1 when the algebra has the property, else 0.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Checks the flexible law on the basic blocks.

### `is_composition`

**In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.

- **Call:** `out = ricemath.algebras.is_composition(sig)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |

- **Result:** Double scalar: 1 when the algebra has the property, else 0.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Checks the composition law on the basic blocks.

### `two_term_zero_divisors`

**In plain words:** Lists the pairs of two-term elements of an algebra whose product is zero.

- **Call:** `out = ricemath.algebras.two_term_zero_divisors(sig)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |

- **Result:** Column of doubles: entries `[i,j,s,k,l,t]`, one entry after the other.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Searches all pairs of two-term elements for products that are zero.

### `is_zero_divisor_pair`

**In plain words:** Tells you if two non-zero elements multiply to zero.

- **Call:** `out = ricemath.algebras.is_zero_divisor_pair(sig, x1, x2)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double vector | none | The first element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |
  | `x2` | double vector | none | The second element. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |

- **Result:** Double scalar: 1 when the pair is a zero-divisor pair, else 0.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Multiplies the two elements and tests the product for zero.

**Matrices and cross product**

### `left_mul_matrix`

**In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.

- **Call:** `out = ricemath.algebras.left_mul_matrix(sig, x1)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double vector | none | The element. The real part comes first. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |

- **Result:** Column of `(2^numel(sig))^2` doubles: the matrix, row by row.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Fills each column with the product of `a` and one basic block.

### `right_mul_matrix`

**In plain words:** Gives the matrix that multiplies by `a` on the right.

- **Call:** `out = ricemath.algebras.right_mul_matrix(sig, x1)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | double vector | none | Picks the algebra. It has at most 6 values. | each value is -1, 0 or 1 |
  | `x1` | double vector | none | The element. The real part comes first. | `numel(sig)` set the length to `2^numel(sig)`; all values finite |

- **Result:** Column of `(2^numel(sig))^2` doubles: the matrix, row by row.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Fills each column with the product of one basic block and `a`.

### `cross7`

**In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.

- **Call:** `out = ricemath.algebras.cross7(u, v)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double array, 7-by-N | none | One 7-part vector in each column. | 7 rows; all values finite |
  | `v` | double array, 7-by-N | none | One 7-part vector in each column. | 7 rows; all values finite |

- **Result:** 7-by-N double array: the cross product of each pair of columns.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Takes the imaginary part of the octonion product of `(0, u)` and `(0, v)`.

**Split-complex numbers and split quaternions**

### `split_polar`

**In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.

- **Call:** `out = ricemath.algebras.split_polar(z)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | double array, 2-by-N | none | One split-complex number in each column. | 2 rows; all values finite |

- **Result:** 2-by-N double array: `[rho; phi]`. `rho` is the radius. `phi` is the rapidity (no unit).
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: `z` has no polar form, for example it lies on a light line. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** `rho` is the square root of `z0^2 - z1^2`, and `phi` is the inverse hyperbolic tangent of `z1 / z0`.

### `split_from_polar`

**In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.

- **Call:** `out = ricemath.algebras.split_from_polar(rho, phi)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | double scalar | none | The radius. | finite |
  | `phi` | double scalar | none | The rapidity. | finite |

- **Result:** 2-by-1 double array: the split-complex number.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Multiplies the radius by the hyperbolic cosine and sine of the rapidity.

### `to_null_basis`

**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

- **Call:** `out = ricemath.algebras.to_null_basis(z)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | double array, 2-by-N | none | One split-complex number in each column. | 2 rows; all values finite |

- **Result:** 2-by-N double array: the two null-basis parts.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Adds and subtracts the two parts.

### `from_null_basis`

**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

- **Call:** `out = ricemath.algebras.from_null_basis(p)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | double array, 2-by-N | none | Two null-basis parts in each column. | 2 rows; all values finite |

- **Result:** 2-by-N double array: the split-complex number.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Adds and subtracts the two parts, then halves them.

### `split_sqrt`

**In plain words:** Gives the square root of a split-complex number.

- **Call:** `out = ricemath.algebras.split_sqrt(z)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | double array, 2-by-N | none | One split-complex number in each column. | 2 rows; all values finite |

- **Result:** 2-by-N double array: the square root of each split-complex number.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: The number has no square root, or a step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Works on the two null-basis parts, one real function on each part.

### `split_sin`

**In plain words:** Gives the sine of a split-complex number.

- **Call:** `out = ricemath.algebras.split_sin(z)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | double array, 2-by-N | none | One split-complex number in each column. | 2 rows; all values finite |

- **Result:** 2-by-N double array: the sine of each split-complex number.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: The number has no sine, or a step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Works on the two null-basis parts, one real function on each part.

### `split_cos`

**In plain words:** Gives the cosine of a split-complex number.

- **Call:** `out = ricemath.algebras.split_cos(z)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | double array, 2-by-N | none | One split-complex number in each column. | 2 rows; all values finite |

- **Result:** 2-by-N double array: the cosine of each split-complex number.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: The number has no cosine, or a step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Works on the two null-basis parts, one real function on each part.

### `split_quaternion_to_matrix`

**In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.

- **Call:** `out = ricemath.algebras.split_quaternion_to_matrix(q)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | double array, 4-by-N | none | One split quaternion in each column. | 4 rows; all values finite |

- **Result:** 4-by-N double array: the 4 entries of the 2 by 2 matrix, row by row.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Puts sums and differences of the four parts in the matrix cells.

### `split_quaternion_from_matrix`

**In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.

- **Call:** `out = ricemath.algebras.split_quaternion_from_matrix(m)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | double array, 4-by-N | none | The 4 entries of one 2 by 2 matrix in each column, row by row. | 4 rows; all values finite |

- **Result:** 4-by-N double array: the split quaternions.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Adds and subtracts matrix cells and halves them.

### `split_quaternion_kind`

**In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.

- **Call:** `out = ricemath.algebras.split_quaternion_kind(q)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | double array, 4-by-N | none | One split quaternion in each column. | 4 rows; all values finite |

- **Result:** Double scalar for each column: the kind code of the split quaternion.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: A step gives no finite number. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Takes the sign of `q1^2 - q2^2 - q3^2`.

**Dual numbers**

### `dual_sin`

**In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.

- **Call:** `out = ricemath.algebras.dual_sin(x)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double array, 2-by-N | none | One dual number in each column: value, then slope. | 2 rows; all values finite |

- **Result:** 2-by-N double array: value and slope of the result.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: The value or the slope has no finite result, for example `dual_sqrt` of a negative value. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Uses the rule that the slope of sine is cosine.

### `dual_cos`

**In plain words:** Gives the cosine of a number and its slope.

- **Call:** `out = ricemath.algebras.dual_cos(x)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double array, 2-by-N | none | One dual number in each column: value, then slope. | 2 rows; all values finite |

- **Result:** 2-by-N double array: value and slope of the result.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: The value or the slope has no finite result, for example `dual_sqrt` of a negative value. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Uses the rule that the slope of cosine is minus sine.

### `dual_tan`

**In plain words:** Gives the tangent of a number and its slope.

- **Call:** `out = ricemath.algebras.dual_tan(x)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double array, 2-by-N | none | One dual number in each column: value, then slope. | 2 rows; all values finite |

- **Result:** 2-by-N double array: value and slope of the result.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: The value or the slope has no finite result, for example `dual_sqrt` of a negative value. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Uses the rule that the slope of tangent is one plus tangent squared.

### `dual_sinh`

**In plain words:** Gives the hyperbolic sine of a number and its slope.

- **Call:** `out = ricemath.algebras.dual_sinh(x)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double array, 2-by-N | none | One dual number in each column: value, then slope. | 2 rows; all values finite |

- **Result:** 2-by-N double array: value and slope of the result.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: The value or the slope has no finite result, for example `dual_sqrt` of a negative value. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Uses the rule that the slope of sinh is cosh.

### `dual_cosh`

**In plain words:** Gives the hyperbolic cosine of a number and its slope.

- **Call:** `out = ricemath.algebras.dual_cosh(x)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double array, 2-by-N | none | One dual number in each column: value, then slope. | 2 rows; all values finite |

- **Result:** 2-by-N double array: value and slope of the result.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: The value or the slope has no finite result, for example `dual_sqrt` of a negative value. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Uses the rule that the slope of cosh is sinh.

### `dual_tanh`

**In plain words:** Gives the hyperbolic tangent of a number and its slope.

- **Call:** `out = ricemath.algebras.dual_tanh(x)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double array, 2-by-N | none | One dual number in each column: value, then slope. | 2 rows; all values finite |

- **Result:** 2-by-N double array: value and slope of the result.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: The value or the slope has no finite result, for example `dual_sqrt` of a negative value. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Uses the rule that the slope of tanh is one minus tanh squared.

### `dual_atan`

**In plain words:** Gives the angle whose tangent is the number, and its slope.

- **Call:** `out = ricemath.algebras.dual_atan(x)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double array, 2-by-N | none | One dual number in each column: value, then slope. | 2 rows; all values finite |

- **Result:** 2-by-N double array: value and slope of the result.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: The value or the slope has no finite result, for example `dual_sqrt` of a negative value. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Uses the rule that the slope of arctangent is one over one plus the square.

### `dual_sqrt`

**In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.

- **Call:** `out = ricemath.algebras.dual_sqrt(x)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double array, 2-by-N | none | One dual number in each column: value, then slope. | 2 rows; all values finite |

- **Result:** 2-by-N double array: value and slope of the result.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: The value or the slope has no finite result, for example `dual_sqrt` of a negative value. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:**

```matlab
fprintf('quaternion product: %s\n', strtrim(sprintf('%.12g ', q)));
d = ricemath.algebras.dual_sqrt([4; 1]);
```

<!-- expected output of the example above -->
```text
dual sqrt: 2 0.25
```

- **Method:** Uses the rule that the slope of the square root is one over twice the root.

### `dual_powf`

**In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.

- **Call:** `out = ricemath.algebras.dual_powf(x, p)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double array, 2-by-N | none | One dual number in each column: value, then slope. | 2 rows; all values finite |
  | `p` | double scalar | none | The power. | finite |

- **Result:** 2-by-N double array: value and slope of the result.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: The value or the slope has no finite result, for example `dual_sqrt` of a negative value. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Uses the power rule for the slope.

### `dual_asin`

**In plain words:** Gives the arc sine of a dual number and its exact slope.

- **Call:** `out = ricemath.algebras.dual_asin(x)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double array, 2-by-N | none | One dual number in each column: value, then slope. | 2 rows; all values finite |

- **Result:** 2-by-N double array: value and slope of the result.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: The value part must be in the range -1 to 1. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Applies the chain rule to the real function `asin`.

### `dual_acos`

**In plain words:** Gives the arc cosine of a dual number and its exact slope.

- **Call:** `out = ricemath.algebras.dual_acos(x)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double array, 2-by-N | none | One dual number in each column: value, then slope. | 2 rows; all values finite |

- **Result:** 2-by-N double array: value and slope of the result.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: The value part must be in the range -1 to 1. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Applies the chain rule to the real function `acos`.

### `dual_asinh`

**In plain words:** Gives the inverse hyperbolic sine of a dual number and its exact slope.

- **Call:** `out = ricemath.algebras.dual_asinh(x)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double array, 2-by-N | none | One dual number in each column: value, then slope. | 2 rows; all values finite |

- **Result:** 2-by-N double array: value and slope of the result.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: The value or the slope has no finite result, for example `dual_sqrt` of a negative value. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Applies the chain rule to the real function `asinh`.

### `dual_acosh`

**In plain words:** Gives the inverse hyperbolic cosine of a dual number and its exact slope.

- **Call:** `out = ricemath.algebras.dual_acosh(x)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double array, 2-by-N | none | One dual number in each column: value, then slope. | 2 rows; all values finite |

- **Result:** 2-by-N double array: value and slope of the result.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: The value part must be 1 or more. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Applies the chain rule to the real function `acosh`.

### `dual_atanh`

**In plain words:** Gives the inverse hyperbolic tangent of a dual number and its exact slope.

- **Call:** `out = ricemath.algebras.dual_atanh(x)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double array, 2-by-N | none | One dual number in each column: value, then slope. | 2 rows; all values finite |

- **Result:** 2-by-N double array: value and slope of the result.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: The value part must be between -1 and 1. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Applies the chain rule to the real function `atanh`.

### `dual_exp_m1`

**In plain words:** Gives `e` to the power x, minus 1, for a dual number and its exact slope. It is exact for small x.

- **Call:** `out = ricemath.algebras.dual_exp_m1(x)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double array, 2-by-N | none | One dual number in each column: value, then slope. | 2 rows; all values finite |

- **Result:** 2-by-N double array: value and slope of the result.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: The value or the slope has no finite result, for example `dual_sqrt` of a negative value. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Applies the chain rule to the real function `exp m1`.

### `dual_ln_1p`

**In plain words:** Gives the natural logarithm of 1 plus x, for a dual number and its exact slope. It is exact for small x.

- **Call:** `out = ricemath.algebras.dual_ln_1p(x)`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | double array, 2-by-N | none | One dual number in each column: value, then slope. | 2 rows; all values finite |

- **Result:** 2-by-N double array: value and slope of the result.
- **Errors:**
  - `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse. Correct the input.
  - `ricemath:algebras:no_value`: The value part must be more than -1. Use other input values.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Applies the chain rule to the real function `ln 1p`.

**Utilities**

### `version`

**In plain words:** Tells you the version of the library.

- **Call:** `out = ricemath.algebras.version()`. The two-output form `[out, err] = ...` does not throw.
- **Inputs:**

  This function takes no input.

- **Result:** Character row vector: the library version.
- **Errors:**
  - None.
  - Catch an error with `try ... catch e, disp(e.identifier), end`, or use the two-output form.
- **Example:** Use the Call line with your own values. The Quick start shows the printed form.
- **Method:** Returns the version text of the C library.

## Errors

The error identifier is `ricemath:algebras:<kind>`.

- `ricemath:algebras:invalid_input`: an input has the wrong size, holds NaN or infinity, or is complex or sparse.
- `ricemath:algebras:no_value`: no finite answer exists for these inputs.

Catch an error in MATLAB and Octave in the same way:

```matlab
try
  ricemath.algebras.dual_sqrt([-1; 1]);
catch e
  disp(e.identifier)
end
```

<!-- expected output of the example above -->
```text
ricemath:algebras:no_value
```

## Number types

All results are `double`. All inputs become `double`. Integer, single and logical inputs are converted. Complex and sparse inputs give `ricemath:algebras:invalid_input`.

## Accuracy

The test compared the result of each call with the result of the Rust library. The results are bit for bit the same: the largest error is 0. The test compares the 64 bits of each `double`.

## Release notes

- Unreleased: the package is in this repository only. It is in no package registry. Build it from a checkout, as the Install section shows.
- See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-algebras/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-algebras/issues).

## Technical notes

`ricemath.algebras` calls the C library of this repository (`rm_algebras_*`, see [c-api.md](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md)) through one MEX gateway, `matlab/src/mex_core.c`. The wrapper files in `matlab/generated/+ricemath/+algebras/` are written by `tools/matlab/gen_mex.py`. Do not edit them by hand. Each function has the C export `rm_algebras_<name>`.

### Bits

The result is `double` and carries the bits of the Rust result of the C library, without rounding.
The Octave replay test compares the bits of every test row with `typecast` to `uint64`.

#### Lint and tests

- `miss_hit` (`mh_style`, `mh_lint`, `mh_metric --ci`) checks `matlab/`; the limits are in
  `matlab/miss_hit.cfg`.
- The gateway C file `matlab/src/mex_core.c` passes gcc with `-Werror`, `clang-tidy` and `cppcheck`.
- `python3 -I tools/matlab/gen_mex.py --check` finds a hand edit of `matlab/generated/`.
- `matlab/tests/run_tests.m` runs every `matlab/tests/test_*.m` with Octave `%!test` blocks, among them
  the replay of every test row and the tests of this document and of the package.
- A lint exception is written as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
  `% mh:ignore_style -- <reason>`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

# ricemath-algebras, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#vb)

This library does arithmetic with numbers that have more than one part. A complex number has two parts. A quaternion has four. You use such numbers to describe turns in space, motion in space-time and slopes of curves. A game maker uses quaternions to turn a 3D model without a flip. A physicist uses split-complex numbers to add speeds that are near the speed of light. A programmer uses dual numbers to get the exact slope of a formula. The library gives you the product, the inverse, the exponential and more for all these numbers. For example, you can multiply two turns and get one turn that does both.

The C library `ricemath-algebras-capi` is a C99 interface with 55 numeric and property functions and three utilities (58 exported functions). It has no formula of its own. It calls the Rust core with `double` numbers and gives back the same bits as the Rust result. The header `ricemath_algebras.h` also works in C++ (C++11 and later).

## Install

The C library is in this repository. It is in no package registry. Build it from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-algebras.git
cd ricemath-algebras
cargo build --release -p ricemath-algebras-capi
```

- Supported: Linux with a C99 compiler and a Rust toolchain of version 1.85 or later. The commands below use Linux file names and linker flags. Other platforms need their own flags and library names.
- The build makes `target/release/libricemath_algebras_capi.a` (static library) and `target/release/libricemath_algebras_capi.so` (shared library).
- The import line in your C file is `#include "ricemath_algebras.h"`. Give the compiler the folder `capi/include` with `-I`.
- `rm_algebras_version()` gives the package version as static text. Do not free it.

Link the static library. It also needs the system libraries of the Rust standard library:

```sh
cc -std=c99 -I capi/include main.c target/release/libricemath_algebras_capi.a -ldl -lpthread -lm -o main
```

Link the shared library. Set a run-time search path to the folder of the library:

```sh
cc -std=c99 -I capi/include main.c -L target/release -lricemath_algebras_capi -Wl,-rpath,"$PWD/target/release" -o main
```

## Quick start

A program that gets a result. It multiplies two quaternions. A quaternion is an element with 4 parts, picked by the signature `{-1, -1}`:

<!-- example: program -->
```c
#include "ricemath_algebras.h"
#include <stdio.h>

int main(void)
{
    const int8_t sig[] = {-1, -1};
    const double a[] = {1.0, 2.0, 3.0, 4.0};
    const double b[] = {0.5, -1.0, 2.0, 0.0};
    double out[4] = {0.0};
    if (rm_algebras_cd_mul(sig, 2, a, 4, b, 4, out, 4, NULL) != RM_ALGEBRAS_OK) {
        return 1;
    }
    (void)printf("%.15g %.15g %.15g %.15g\n", out[0], out[1], out[2], out[3]);
    return 0;
}
```

Printed result:

```text
-3.5 -8 -0.5 9
```

A program that shows an error. It gives a dual number input with one part instead of two. It reads the code and the error detail:

<!-- example: program -->
```c
#include "ricemath_algebras.h"
#include <stdio.h>

int main(void)
{
    const double x[] = {4.0};
    double out[2] = {0.0, 0.0};
    RmAlgebrasErrorDetail detail = {0};
    int32_t code = rm_algebras_dual_sqrt(x, 1, out, 2, &detail);
    (void)printf("code=%d kind=%s argument=%d field=%s reason=%s\n", (int)code,
                 rm_algebras_error_kind_name(code), (int)(code / 256 - 1), detail.field, detail.reason);
    return code == RM_ALGEBRAS_OK ? 0 : 1;
}
```

Printed result (the program exits with 1):

```text
code=257 kind=invalid_input argument=0 field=x reason=must contain exactly two coefficients
```

The full example program is [capi/examples/example.c](https://github.com/ricemath/ricemath-algebras/blob/main/capi/examples/example.c). It checks each success code and prints five results and one error. The gate builds it with both link modes and compares its output with this block:

<!-- expected output of capi/examples/example.c -->
```text
norm: 25
inverse: 0.12 -0.16
dual sqrt: 2 0.25
null basis: 7 -1
exp: 1 0
error: code=257 kind=1 name=invalid_input position=0 field=x reason=must contain exactly two coefficients
```

## Functions

All functions use the prefix `rm_algebras_`. All numeric functions return an `int32_t` status code and take the error detail pointer last. The examples below run in a function with the includes of the quick start. The word *element* means a list of `double` numbers, real part first. The *signature* is a list of `int8_t` numbers in {-1, 0, 1} with at most 6 entries. The element size is `1 << sig_len`, at most 64.

**Products and norms:** [`basis_product`](#basis_product-rm_algebras_basis_product), [`mul`](#mul-rm_algebras_cd_mul), [`conj`](#conj-rm_algebras_cd_conj), [`norm`](#norm-rm_algebras_cd_norm)

**Division and identities:** [`inverse`](#inverse-rm_algebras_division_inverse), [`div_right`](#div_right-rm_algebras_division_div_right), [`div_left`](#div_left-rm_algebras_division_div_left), [`commutator`](#commutator-rm_algebras_division_commutator), [`associator`](#associator-rm_algebras_division_associator), [`moufang_left`](#moufang_left-rm_algebras_division_moufang_left), [`moufang_right`](#moufang_right-rm_algebras_division_moufang_right), [`moufang_middle`](#moufang_middle-rm_algebras_division_moufang_middle)

**Exponential, logarithm, power and trigonometry:** [`exp`](#exp-rm_algebras_exp), [`ln`](#ln-rm_algebras_ln), [`powf`](#powf-rm_algebras_powf), [`sin`](#sin-rm_algebras_sin), [`cos`](#cos-rm_algebras_cos), [`sinh`](#sinh-rm_algebras_sinh), [`cosh`](#cosh-rm_algebras_cosh)

**Algebra tests:** [`is_commutative`](#is_commutative-rm_algebras_is_commutative), [`is_associative`](#is_associative-rm_algebras_is_associative), [`is_alternative`](#is_alternative-rm_algebras_is_alternative), [`is_flexible`](#is_flexible-rm_algebras_is_flexible), [`is_composition`](#is_composition-rm_algebras_is_composition), [`two_term_zero_divisors`](#two_term_zero_divisors-rm_algebras_two_term_zero_divisors), [`is_zero_divisor_pair`](#is_zero_divisor_pair-rm_algebras_is_zero_divisor_pair)

**Matrices and the 7D cross product:** [`left_mul_matrix`](#left_mul_matrix-rm_algebras_left_mul_matrix), [`right_mul_matrix`](#right_mul_matrix-rm_algebras_right_mul_matrix), [`cross7`](#cross7-rm_algebras_cross7)

**Split-complex numbers:** [`split_polar`](#split_polar-rm_algebras_split_polar), [`split_from_polar`](#split_from_polar-rm_algebras_split_from_polar), [`to_null_basis`](#to_null_basis-rm_algebras_to_null_basis), [`from_null_basis`](#from_null_basis-rm_algebras_from_null_basis), [`split_sqrt`](#split_sqrt-rm_algebras_split_sqrt), [`split_sin`](#split_sin-rm_algebras_split_sin), [`split_cos`](#split_cos-rm_algebras_split_cos)

**Split quaternions:** [`split_quaternion_to_matrix`](#split_quaternion_to_matrix-rm_algebras_split_quaternion_to_matrix), [`split_quaternion_from_matrix`](#split_quaternion_from_matrix-rm_algebras_split_quaternion_from_matrix), [`split_quaternion_kind`](#split_quaternion_kind-rm_algebras_split_quaternion_kind)

**Dual numbers and derivatives:** [`dual_sin`](#dual_sin-rm_algebras_dual_sin), [`dual_cos`](#dual_cos-rm_algebras_dual_cos), [`dual_tan`](#dual_tan-rm_algebras_dual_tan), [`dual_sinh`](#dual_sinh-rm_algebras_dual_sinh), [`dual_cosh`](#dual_cosh-rm_algebras_dual_cosh), [`dual_tanh`](#dual_tanh-rm_algebras_dual_tanh), [`dual_atan`](#dual_atan-rm_algebras_dual_atan), [`dual_sqrt`](#dual_sqrt-rm_algebras_dual_sqrt), [`dual_powf`](#dual_powf-rm_algebras_dual_powf), [`dual_asin`](#dual_asin-rm_algebras_dual_asin), [`dual_acos`](#dual_acos-rm_algebras_dual_acos), [`dual_asinh`](#dual_asinh-rm_algebras_dual_asinh), [`dual_acosh`](#dual_acosh-rm_algebras_dual_acosh), [`dual_atanh`](#dual_atanh-rm_algebras_dual_atanh), [`dual_exp_m1`](#dual_exp_m1-rm_algebras_dual_exp_m1), [`dual_ln_1p`](#dual_ln_1p-rm_algebras_dual_ln_1p)

**Products and norms**

### `basis_product`: `rm_algebras_basis_product`

- **In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.
- **Call:**

```c
int32_t rm_algebras_basis_product(const int8_t *gammas, size_t gammas_len, size_t i, size_t j, int8_t *out_sign, size_t *out_index, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gammas` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `gammas_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << gammas_len`. |
| `i` | `size_t` | none | Number of a basis block. | 0 up to the element size minus 1. |
| `j` | `size_t` | none | Number of a basis block. | 0 up to the element size minus 1. |
| `out_sign` | `int8_t *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_index` | `size_t *` | none | Caller-owned place for the result. | Not `NULL`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, a sign (+1 or -1, or 0 when the algebra has a zero square) and the number of the block that results. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when `i` or `j` is outside its range (`RM_ALGEBRAS_INVALID_INPUT`: correct the input). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1, -1};
int8_t sign = 0;
size_t index = 0;
int32_t code = rm_algebras_basis_product(sig, 2, 1, 2, &sign, &index, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
(void)printf("sign=%d index=%zu\n", (int)sign, index);
```

Printed result:

```text
sign=1 index=3
```

- **Method:** Follows the doubling rule block by block.

### `mul`: `rm_algebras_cd_mul`

- **In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.
- **Call:**

```c
int32_t rm_algebras_cd_mul(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, const double *b, size_t b_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `a_len` | `size_t` | count | Number of doubles in `a`. | Must equal the element size. |
| `b` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `b_len` | `size_t` | count | Number of doubles in `b`. | Must equal the element size. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the product, written into `out`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input has the wrong length, or holds NaN or infinity, or `out_len` is too small (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); or a number gets too big for the type, or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1, -1};
const double a[] = {1.0, 2.0, 3.0, 4.0};
const double b[] = {0.5, -1.0, 2.0, 0.0};
double out[4] = {0.0};
int32_t code = rm_algebras_cd_mul(sig, 2, a, 4, b, 4, out, 4, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 4; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 4 == 0 ? "\n" : " "); }
```

Printed result:

```text
-3.5 -8 -0.5 9
```

- **Method:** Applies the Cayley-Dickson doubling rule level by level.

### `conj`: `rm_algebras_cd_conj`

- **In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.
- **Call:**

```c
int32_t rm_algebras_cd_conj(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `a_len` | `size_t` | count | Number of doubles in `a`. | Must equal the element size. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the conjugate, written into `out`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when `a` has the wrong length or holds NaN or infinity, or `out_len` is too small (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); an `i64` part is the smallest `i64` and cannot change sign (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1, -1};
const double a[] = {1.0, 2.0, 3.0, 4.0};
double out[4] = {0.0};
int32_t code = rm_algebras_cd_conj(sig, 2, a, 4, out, 4, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 4; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 4 == 0 ? "\n" : " "); }
```

Printed result:

```text
1 -2 -3 -4
```

- **Method:** Negates every part except the first.

### `norm`: `rm_algebras_cd_norm`

- **In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.
- **Call:**

```c
int32_t rm_algebras_cd_norm(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `a_len` | `size_t` | count | Number of doubles in `a`. | Must equal the element size. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, one number, the norm of `a`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when `a` has the wrong length or holds NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); a square or a sum gets too big (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1};
const double a[] = {3.0, 4.0};
double out = 0.0;
int32_t code = rm_algebras_cd_norm(sig, 1, a, 2, &out, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
(void)printf("%.15g\n", out);
```

Printed result:

```text
25
```

- **Method:** Adds each part squared, weighted by the signature.

**Division and identities**

### `inverse`: `rm_algebras_division_inverse`

- **In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.
- **Call:**

```c
int32_t rm_algebras_division_inverse(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `a_len` | `size_t` | count | Number of doubles in `a`. | Must equal the element size. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the inverse, written into `out`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid or `out_len` is too small (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); `a` is zero, its norm is zero, or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1};
const double a[] = {3.0, 4.0};
double out[2] = {0.0};
int32_t code = rm_algebras_division_inverse(sig, 1, a, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
0.12 -0.16
```

- **Method:** Divides the conjugate by the norm.

### `div_right`: `rm_algebras_division_div_right`

- **In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.
- **Call:**

```c
int32_t rm_algebras_division_div_right(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, const double *b, size_t b_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `a_len` | `size_t` | count | Number of doubles in `a`. | Must equal the element size. |
| `b` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `b_len` | `size_t` | count | Number of doubles in `b`. | Must equal the element size. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the quotient, written into `out`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid or `out_len` is too small (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); `b` has no inverse or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1, -1};
const double a[] = {1.0, 2.0, 3.0, 4.0};
const double b[] = {0.5, -1.0, 2.0, 0.0};
double out[4] = {0.0};
int32_t code = rm_algebras_division_div_right(sig, 2, a, 4, b, 4, out, 4, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 4; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 4 == 0 ? "\n" : " "); }
```

Printed result:

```text
0.857142857142857 1.9047619047619 0.666666666666667 -0.952380952380952
```

- **Method:** Multiplies `a` by the inverse of `b`.

### `div_left`: `rm_algebras_division_div_left`

- **In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.
- **Call:**

```c
int32_t rm_algebras_division_div_left(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, const double *b, size_t b_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `a_len` | `size_t` | count | Number of doubles in `a`. | Must equal the element size. |
| `b` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `b_len` | `size_t` | count | Number of doubles in `b`. | Must equal the element size. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the quotient, written into `out`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid or `out_len` is too small (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); `b` has no inverse or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1, -1};
const double a[] = {1.0, 2.0, 3.0, 4.0};
const double b[] = {0.5, -1.0, 2.0, 0.0};
double out[4] = {0.0};
int32_t code = rm_algebras_division_div_left(sig, 2, a, 4, b, 4, out, 4, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 4; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 4 == 0 ? "\n" : " "); }
```

Printed result:

```text
0.857142857142857 -1.14285714285714 -0.857142857142857 1.71428571428571
```

- **Method:** Multiplies the inverse of `b` by `a`.

### `commutator`: `rm_algebras_division_commutator`

- **In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.
- **Call:**

```c
int32_t rm_algebras_division_commutator(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, const double *b, size_t b_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `a_len` | `size_t` | count | Number of doubles in `a`. | Must equal the element size. |
| `b` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `b_len` | `size_t` | count | Number of doubles in `b`. | Must equal the element size. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, `a*b - b*a`, written into `out`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input has the wrong length, or holds NaN or infinity, or `out_len` is too small (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); or a number gets too big for the type, or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1, -1};
const double a[] = {1.0, 2.0, 3.0, 4.0};
const double b[] = {0.5, -1.0, 2.0, 0.0};
double out[4] = {0.0};
int32_t code = rm_algebras_division_commutator(sig, 2, a, 4, b, 4, out, 4, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 4; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 4 == 0 ? "\n" : " "); }
```

Printed result:

```text
0 -16 -8 14
```

- **Method:** Computes both products and subtracts.

### `associator`: `rm_algebras_division_associator`

- **In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.
- **Call:**

```c
int32_t rm_algebras_division_associator(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, const double *b, size_t b_len, const double *c, size_t c_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `a_len` | `size_t` | count | Number of doubles in `a`. | Must equal the element size. |
| `b` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `b_len` | `size_t` | count | Number of doubles in `b`. | Must equal the element size. |
| `c` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `c_len` | `size_t` | count | Number of doubles in `c`. | Must equal the element size. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, `(a*b)*c - a*(b*c)`, written into `out`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input has the wrong length, or holds NaN or infinity, or `out_len` is too small (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); or a number gets too big for the type, or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1, -1, -1};
const double a[] = {0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
const double b[] = {0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0};
const double c[] = {0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0};
double out[8] = {0.0};
int32_t code = rm_algebras_division_associator(sig, 3, a, 8, b, 8, c, 8, out, 8, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 8; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 8 == 0 ? "\n" : " "); }
```

Printed result:

```text
0 0 0 0 0 0 0 2
```

- **Method:** Computes both groupings and subtracts.

### `moufang_left`: `rm_algebras_division_moufang_left`

- **In plain words:** Checks the left Moufang identity for three elements. It gives the difference of the two sides, which is zero in a quaternion or octonion algebra.
- **Call:**

```c
int32_t rm_algebras_division_moufang_left(const int8_t *sig, size_t sig_len, const double *x, size_t x_len, const double *y, size_t y_len, const double *z, size_t z_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `x` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `x_len` | `size_t` | count | Number of doubles in `x`. | Must equal the element size. |
| `y` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `y_len` | `size_t` | count | Number of doubles in `y`. | Must equal the element size. |
| `z` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `z_len` | `size_t` | count | Number of doubles in `z`. | Must equal the element size. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the difference of the two sides, an element in `out`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or the result is outside the domain (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1, -1};
const double x[] = {1.0, 2.0, 3.0, 4.0};
const double y[] = {0.5, -1.0, 2.0, 0.0};
const double z[] = {1.0, 2.0, 3.0, 4.0};
double out[4] = {0.0};
int32_t code = rm_algebras_division_moufang_left(sig, 2, x, 4, y, 4, z, 4, out, 4, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 4; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 4 == 0 ? "\n" : " "); }
```

Printed result:

```text
0 0 0 0
```

- **Method:** Computes both sides of the identity with the product and subtracts them.

### `moufang_right`: `rm_algebras_division_moufang_right`

- **In plain words:** Checks the right Moufang identity for three elements. It gives the difference of the two sides, which is zero in a quaternion or octonion algebra.
- **Call:**

```c
int32_t rm_algebras_division_moufang_right(const int8_t *sig, size_t sig_len, const double *x, size_t x_len, const double *y, size_t y_len, const double *z, size_t z_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `x` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `x_len` | `size_t` | count | Number of doubles in `x`. | Must equal the element size. |
| `y` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `y_len` | `size_t` | count | Number of doubles in `y`. | Must equal the element size. |
| `z` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `z_len` | `size_t` | count | Number of doubles in `z`. | Must equal the element size. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the difference of the two sides, an element in `out`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or the result is outside the domain (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1, -1};
const double x[] = {1.0, 2.0, 3.0, 4.0};
const double y[] = {0.5, -1.0, 2.0, 0.0};
const double z[] = {1.0, 2.0, 3.0, 4.0};
double out[4] = {0.0};
int32_t code = rm_algebras_division_moufang_right(sig, 2, x, 4, y, 4, z, 4, out, 4, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 4; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 4 == 0 ? "\n" : " "); }
```

Printed result:

```text
0 0 0 0
```

- **Method:** Computes both sides of the identity with the product and subtracts them.

### `moufang_middle`: `rm_algebras_division_moufang_middle`

- **In plain words:** Checks the middle Moufang identity for three elements. It gives the difference of the two sides, which is zero in a quaternion or octonion algebra.
- **Call:**

```c
int32_t rm_algebras_division_moufang_middle(const int8_t *sig, size_t sig_len, const double *x, size_t x_len, const double *y, size_t y_len, const double *z, size_t z_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `x` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `x_len` | `size_t` | count | Number of doubles in `x`. | Must equal the element size. |
| `y` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `y_len` | `size_t` | count | Number of doubles in `y`. | Must equal the element size. |
| `z` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `z_len` | `size_t` | count | Number of doubles in `z`. | Must equal the element size. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the difference of the two sides, an element in `out`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or the result is outside the domain (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1, -1};
const double x[] = {1.0, 2.0, 3.0, 4.0};
const double y[] = {0.5, -1.0, 2.0, 0.0};
const double z[] = {1.0, 2.0, 3.0, 4.0};
double out[4] = {0.0};
int32_t code = rm_algebras_division_moufang_middle(sig, 2, x, 4, y, 4, z, 4, out, 4, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 4; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 4 == 0 ? "\n" : " "); }
```

Printed result:

```text
0 0 0 0
```

- **Method:** Computes both sides of the identity with the product and subtracts them.

**Exponential, logarithm, power and trigonometry**

### `exp`: `rm_algebras_exp`

- **In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.
- **Call:**

```c
int32_t rm_algebras_exp(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `a_len` | `size_t` | count | Number of doubles in `a`. | Must equal the element size. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the exponential, written into `out`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input has the wrong length, or holds NaN or infinity, or `out_len` is too small (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1};
const double a[] = {0.0, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_exp(sig, 1, a, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
0.54030230586814 0.841470984807897
```

- **Method:** Splits the element into its real and other parts and uses the series of each part.

### `ln`: `rm_algebras_ln`

- **In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.
- **Call:**

```c
int32_t rm_algebras_ln(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `a_len` | `size_t` | count | Number of doubles in `a`. | Must equal the element size. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the logarithm, written into `out`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when `a` has the wrong length or holds NaN or infinity, or `out_len` is too small (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); `a` is zero, a negative real number, or outside the set where the logarithm exists, or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1};
const double a[] = {3.0, 4.0};
double out[2] = {0.0};
int32_t code = rm_algebras_ln(sig, 1, a, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
1.6094379124341 0.927295218001612
```

- **Method:** Splits the element into its real and other parts and uses the log of the size and the angle.

### `powf`: `rm_algebras_powf`

- **In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.
- **Call:**

```c
int32_t rm_algebras_powf(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double p, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `a_len` | `size_t` | count | Number of doubles in `a`. | Must equal the element size. |
| `p` | `double` | none | The power. | Finite. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, `a` to the power `p`, written into `out`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when `a` or `p` is invalid, or `out_len` is too small (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); `ln` fails for `a`, or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1};
const double a[] = {3.0, 4.0};
double out[2] = {0.0};
int32_t code = rm_algebras_powf(sig, 1, a, 2, 2.0, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
-7 24
```

- **Method:** Computes `exp(p * ln(a))`.

### `sin`: `rm_algebras_sin`

- **In plain words:** Gives the sine of an element of an algebra. For a dual input `[r, v]` the answer is `[sin(r), cos(r) * v]`.
- **Call:**

```c
int32_t rm_algebras_sin(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `a_len` | `size_t` | count | Number of doubles in `a`. | Must equal the element size. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the answer is written to the output pointer. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or the result is outside the domain (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1};
const double a[] = {0.5, 0.25};
double out[2] = {0.0};
int32_t code = rm_algebras_sin(sig, 1, a, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
0.494485780933195 0.221688164149575
```

- **Method:** Splits the element into a real part and a rest, then applies the sine rule to each.

### `cos`: `rm_algebras_cos`

- **In plain words:** Gives the cosine of an element of an algebra.
- **Call:**

```c
int32_t rm_algebras_cos(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `a_len` | `size_t` | count | Number of doubles in `a`. | Must equal the element size. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the answer is written to the output pointer. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or the result is outside the domain (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1};
const double a[] = {0.5, 0.25};
double out[2] = {0.0};
int32_t code = rm_algebras_cos(sig, 1, a, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
0.905150150559607 -0.121108796043812
```

- **Method:** Splits the element into a real part and a rest, then applies the cosine rule to each.

### `sinh`: `rm_algebras_sinh`

- **In plain words:** Gives the hyperbolic sine of an element of an algebra. For a dual input `[r, v]` the answer is `[sinh(r), cosh(r) * v]`.
- **Call:**

```c
int32_t rm_algebras_sinh(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `a_len` | `size_t` | count | Number of doubles in `a`. | Must equal the element size. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the answer is written to the output pointer. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or the result is outside the domain (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1};
const double a[] = {0.5, 0.25};
double out[2] = {0.0};
int32_t code = rm_algebras_sinh(sig, 1, a, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
0.504895714387995 0.278979128350262
```

- **Method:** Splits the element into a real part and a rest, then applies the hyperbolic sine rule to each.

### `cosh`: `rm_algebras_cosh`

- **In plain words:** Gives the hyperbolic cosine of an element of an algebra.
- **Call:**

```c
int32_t rm_algebras_cosh(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `a_len` | `size_t` | count | Number of doubles in `a`. | Must equal the element size. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the answer is written to the output pointer. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or the result is outside the domain (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1};
const double a[] = {0.5, 0.25};
double out[2] = {0.0};
int32_t code = rm_algebras_cosh(sig, 1, a, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
1.09257080473192 0.128921041728098
```

- **Method:** Splits the element into a real part and a rest, then applies the hyperbolic cosine rule to each.

**Algebra tests**

### `is_commutative`: `rm_algebras_is_commutative`

- **In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.
- **Call:**

```c
int32_t rm_algebras_is_commutative(const int8_t *sig, size_t sig_len, int32_t *out, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `out` | `int32_t *` | none | Caller-owned place for the result. | Not `NULL`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, `true` or `false`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when it never fails. A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1, -1};
int32_t out = 0;
int32_t code = rm_algebras_is_commutative(sig, 2, &out, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
(void)printf("%d\n", (int)out);
```

Printed result:

```text
0
```

- **Method:** Checks every pair of basic blocks.

### `is_associative`: `rm_algebras_is_associative`

- **In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.
- **Call:**

```c
int32_t rm_algebras_is_associative(const int8_t *sig, size_t sig_len, int32_t *out, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `out` | `int32_t *` | none | Caller-owned place for the result. | Not `NULL`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, `true` or `false`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when it never fails. A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1, -1};
int32_t out = 0;
int32_t code = rm_algebras_is_associative(sig, 2, &out, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
(void)printf("%d\n", (int)out);
```

Printed result:

```text
1
```

- **Method:** Checks every triple of basic blocks.

### `is_alternative`: `rm_algebras_is_alternative`

- **In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.
- **Call:**

```c
int32_t rm_algebras_is_alternative(const int8_t *sig, size_t sig_len, int32_t *out, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `out` | `int32_t *` | none | Caller-owned place for the result. | Not `NULL`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, `true` or `false`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when it never fails. A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1, -1};
int32_t out = 0;
int32_t code = rm_algebras_is_alternative(sig, 2, &out, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
(void)printf("%d\n", (int)out);
```

Printed result:

```text
1
```

- **Method:** Checks the alternative law on the basic blocks.

### `is_flexible`: `rm_algebras_is_flexible`

- **In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.
- **Call:**

```c
int32_t rm_algebras_is_flexible(const int8_t *sig, size_t sig_len, int32_t *out, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `out` | `int32_t *` | none | Caller-owned place for the result. | Not `NULL`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, `true` or `false`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when it never fails. A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1, -1};
int32_t out = 0;
int32_t code = rm_algebras_is_flexible(sig, 2, &out, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
(void)printf("%d\n", (int)out);
```

Printed result:

```text
1
```

- **Method:** Checks the flexible law on the basic blocks.

### `is_composition`: `rm_algebras_is_composition`

- **In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.
- **Call:**

```c
int32_t rm_algebras_is_composition(const int8_t *sig, size_t sig_len, int32_t *out, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `out` | `int32_t *` | none | Caller-owned place for the result. | Not `NULL`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, `true` or `false`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when it never fails. A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1, -1};
int32_t out = 0;
int32_t code = rm_algebras_is_composition(sig, 2, &out, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
(void)printf("%d\n", (int)out);
```

Printed result:

```text
1
```

- **Method:** Checks the composition law on the basic blocks.

### `two_term_zero_divisors`: `rm_algebras_two_term_zero_divisors`

- **In plain words:** Lists pairs of two-term elements whose product is zero, such as `(e0 + e1)` and `(e0 - e1)` in the split-complex numbers. It searches only elements with two terms, not every zero divisor.
- **Call:**

```c
int32_t rm_algebras_two_term_zero_divisors(const int8_t *sig, size_t sig_len, int8_t (*out)[6], size_t out_len, size_t *out_count, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `out` | `int8_t (*)[6]` | none | Caller buffer for the pairs. | Not `NULL`, even with capacity 0. |
| `out_len` | `size_t` | count | Room in `out`, counted in entries of 6 numbers. | Any size, 0 included. |
| `out_count` | `size_t *` | count | Total number of pairs found. | Not `NULL`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, pairs `[i, j, s, k, l, t]`, which stand for `(e_i + s e_j, e_k + t e_l)`, are in `out`. `out_count` holds the total number of pairs. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or the result is outside the domain (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {1};
int8_t pairs[4][6] = {{0}};
size_t count = 0;
int32_t code = rm_algebras_two_term_zero_divisors(sig, 1, pairs, 4, &count, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
(void)printf("count=%zu first=%d %d %d %d %d %d\n", count, pairs[0][0], pairs[0][1], pairs[0][2], pairs[0][3], pairs[0][4], pairs[0][5]);
```

Printed result:

```text
count=2 first=0 1 1 0 1 -1
```

- **Method:** Tries each pair of two-term elements and keeps the pairs whose product is zero.

### `is_zero_divisor_pair`: `rm_algebras_is_zero_divisor_pair`

- **In plain words:** Tells you if two non-zero elements multiply to zero. The answer is 1 for yes and 0 for no. A zero input gives 0.
- **Call:**

```c
int32_t rm_algebras_is_zero_divisor_pair(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, const double *b, size_t b_len, int32_t *out, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `a_len` | `size_t` | count | Number of doubles in `a`. | Must equal the element size. |
| `b` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `b_len` | `size_t` | count | Number of doubles in `b`. | Must equal the element size. |
| `out` | `int32_t *` | none | Caller-owned place for the result. | Not `NULL`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the answer is written to the output pointer. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or the result is outside the domain (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {1};
const double a[] = {1.0, 1.0};
const double b[] = {1.0, -1.0};
int32_t out = 0;
int32_t code = rm_algebras_is_zero_divisor_pair(sig, 1, a, 2, b, 2, &out, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
(void)printf("%d\n", (int)out);
```

Printed result:

```text
1
```

- **Method:** Multiplies `a` by `b` and tests whether every part of the product is zero.

**Matrices and the 7D cross product**

### `left_mul_matrix`: `rm_algebras_left_mul_matrix`

- **In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.
- **Call:**

```c
int32_t rm_algebras_left_mul_matrix(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `a_len` | `size_t` | count | Number of doubles in `a`. | Must equal the element size. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the matrix in row order, written into `out`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when `a` has the wrong length or holds NaN or infinity, or `out_len` is too small (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); a number gets too big for the type (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1};
const double a[] = {3.0, 4.0};
double out[4] = {0.0};
int32_t code = rm_algebras_left_mul_matrix(sig, 1, a, 2, out, 4, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 4; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
3 -4
4 3
```

- **Method:** Fills each column with the product of `a` and one basic block.

### `right_mul_matrix`: `rm_algebras_right_mul_matrix`

- **In plain words:** Gives the matrix that multiplies by `a` on the right.
- **Call:**

```c
int32_t rm_algebras_right_mul_matrix(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one number in {-1, 0, 1} for each doubling. | Not `NULL`, even with length 0. At most 6 entries. |
| `sig_len` | `size_t` | count | Number of entries in the signature. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | An element, real part first. | Not `NULL`. Finite doubles, exactly the element size. |
| `a_len` | `size_t` | count | Number of doubles in `a`. | Must equal the element size. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the matrix in row order, written into `out`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when `a` has the wrong length or holds NaN or infinity, or `out_len` is too small (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); a number gets too big for the type (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const int8_t sig[] = {-1};
const double a[] = {3.0, 4.0};
double out[4] = {0.0};
int32_t code = rm_algebras_right_mul_matrix(sig, 1, a, 2, out, 4, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 4; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
3 -4
4 3
```

- **Method:** Fills each column with the product of one basic block and `a`.

### `cross7`: `rm_algebras_cross7`

- **In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.
- **Call:**

```c
int32_t rm_algebras_cross7(const double *u, const double *v, double *out, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `const double *` | none | An element, real part first. | Not `NULL`. 7 finite doubles. |
| `v` | `const double *` | none | An element, real part first. | Not `NULL`. 7 finite doubles. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, seven numbers, the cross product. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when `u` or `v` holds NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); a product or sum gets too big for the type (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double u[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
const double v[] = {0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double out[7] = {0.0};
int32_t code = rm_algebras_cross7(u, v, out, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 7; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 7 == 0 ? "\n" : " "); }
```

Printed result:

```text
0 0 1 0 0 0 0
```

- **Method:** Takes the imaginary part of the octonion product of `(0, u)` and `(0, v)`.

**Split-complex numbers**

### `split_polar`: `rm_algebras_split_polar`

- **In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.
- **Call:**

```c
int32_t rm_algebras_split_polar(const double *z, double *out, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `const double *` | none | An element, real part first. | Not `NULL`. 2 finite doubles. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, `[rho, phi]`: the radius (same unit as `z`) and the rapidity (no unit; not an ordinary angle). The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when `z` holds NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); `z0 <= |z1|`, or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double z[] = {3.0, 2.0};
double out[2] = {0.0};
int32_t code = rm_algebras_split_polar(z, out, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
2.23606797749979 0.80471895621705
```

- **Method:** `rho` is the square root of `z0^2 - z1^2`, and `phi` is the inverse hyperbolic tangent of `z1 / z0`.

### `split_from_polar`: `rm_algebras_split_from_polar`

- **In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.
- **Call:**

```c
int32_t rm_algebras_split_from_polar(double rho, double phi, double *out, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `double` | none | The size. | Finite. |
| `phi` | `double` | none | The rapidity (not an ordinary angle). | Finite. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, `[rho*cosh(phi), rho*sinh(phi)]`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when `rho` is negative, or `rho` or `phi` is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); `phi` is so large that the result overflows (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
double out[2] = {0.0};
int32_t code = rm_algebras_split_from_polar(2.0, 0.5, out, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
2.25525193041276 1.04219061098749
```

- **Method:** Multiplies the radius by the hyperbolic cosine and sine of the rapidity.

### `to_null_basis`: `rm_algebras_to_null_basis`

- **In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.
- **Call:**

```c
int32_t rm_algebras_to_null_basis(const double *z, double *out, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `const double *` | none | An element, real part first. | Not `NULL`. 2 finite doubles. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, `[z0 + z1, z0 - z1]`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when `z` holds NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); a sum gets too big for the type (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double z[] = {3.0, 4.0};
double out[2] = {0.0};
int32_t code = rm_algebras_to_null_basis(z, out, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
7 -1
```

- **Method:** Adds and subtracts the two parts.

### `from_null_basis`: `rm_algebras_from_null_basis`

- **In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.
- **Call:**

```c
int32_t rm_algebras_from_null_basis(const double *p, double *out, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` | none | The power. | Finite. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, `[(p0 + p1)/2, (p0 - p1)/2]`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when `p` holds NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double p[] = {7.0, -1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_from_null_basis(p, out, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
3 4
```

- **Method:** Adds and subtracts the two parts, then halves them.

### `split_sqrt`: `rm_algebras_split_sqrt`

- **In plain words:** Gives the square root of a split-complex number. It fails when the number has no real square root.
- **Call:**

```c
int32_t rm_algebras_split_sqrt(const double *z, double *out, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `const double *` | none | An element, real part first. | Not `NULL`. 2 finite doubles. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the answer is written to the output pointer. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or the result is outside the domain (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double z[] = {4.0, 0.0};
double out[2] = {0.0};
int32_t code = rm_algebras_split_sqrt(z, out, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
2 0
```

- **Method:** Works in the null basis, where each part has its own square root.

### `split_sin`: `rm_algebras_split_sin`

- **In plain words:** Gives the sine of a split-complex number. Both parts are angles in radians.
- **Call:**

```c
int32_t rm_algebras_split_sin(const double *z, double *out, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `const double *` | none | An element, real part first. | Not `NULL`. 2 finite doubles. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the answer is written to the output pointer. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or the result is outside the domain (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double z[] = {0.5, 0.25};
double out[2] = {0.0};
int32_t code = rm_algebras_split_sin(z, out, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
0.464521359638929 0.217117400384406
```

- **Method:** Returns `[sin(z0) cos(z1), cos(z0) sin(z1)]` in the basis `1, j`.

### `split_cos`: `rm_algebras_split_cos`

- **In plain words:** Gives the cosine of a split-complex number. Both parts are angles in radians.
- **Call:**

```c
int32_t rm_algebras_split_cos(const double *z, double *out, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `const double *` | none | An element, real part first. | Not `NULL`. 2 finite doubles. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the answer is written to the output pointer. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or the result is outside the domain (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double z[] = {0.5, 0.25};
double out[2] = {0.0};
int32_t code = rm_algebras_split_cos(z, out, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
0.850300645292233 -0.118611776418412
```

- **Method:** Returns `[cos(z0) cos(z1), -sin(z0) sin(z1)]` in the basis `1, j`.

**Split quaternions**

### `split_quaternion_to_matrix`: `rm_algebras_split_quaternion_to_matrix`

- **In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.
- **Call:**

```c
int32_t rm_algebras_split_quaternion_to_matrix(const double *q, double *out, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `const double *` | none | An element, real part first. | Not `NULL`. 4 finite doubles. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, four numbers, the matrix in row order. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when `q` holds NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); a sum or difference gets too big for the type (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double q[] = {1.0, 2.0, 3.0, 4.0};
double out[4] = {0.0};
int32_t code = rm_algebras_split_quaternion_to_matrix(q, out, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 4; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
5 5
1 -3
```

- **Method:** Puts sums and differences of the four parts in the matrix cells.

### `split_quaternion_from_matrix`: `rm_algebras_split_quaternion_from_matrix`

- **In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.
- **Call:**

```c
int32_t rm_algebras_split_quaternion_from_matrix(const double *m, double *out, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `const double *` | none | An element, real part first. | Not `NULL`. 4 finite doubles. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the four parts of the split quaternion. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when `m` holds NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double m[] = {1.0, 2.0, 3.0, 4.0};
double out[4] = {0.0};
int32_t code = rm_algebras_split_quaternion_from_matrix(m, out, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 4; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 4 == 0 ? "\n" : " "); }
```

Printed result:

```text
2.5 -0.5 2.5 -1.5
```

- **Method:** Adds and subtracts matrix cells and halves them.

### `split_quaternion_kind`: `rm_algebras_split_quaternion_kind`

- **In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.
- **Call:**

```c
int32_t rm_algebras_split_quaternion_kind(const double *q, int8_t *out, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `const double *` | none | An element, real part first. | Not `NULL`. 4 finite doubles. |
| `out` | `int8_t *` | none | Caller-owned place for the result. | Not `NULL`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, 1, 0 or -1. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when `q` holds NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); a square or a subtraction gets too big for the type (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double q[] = {0.0, 2.0, 1.0, 1.0};
int8_t out = 0;
int32_t code = rm_algebras_split_quaternion_kind(q, &out, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
(void)printf("%d\n", (int)out);
```

Printed result:

```text
1
```

- **Method:** Takes the sign of `q1^2 - q2^2 - q3^2`.

**Dual numbers and derivatives**

### `dual_sin`: `rm_algebras_dual_sin`

- **In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.
- **Call:**

```c
int32_t rm_algebras_dual_sin(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | A dual number `[value, slope]`. | Not `NULL`. 2 finite doubles. |
| `x_len` | `size_t` | count | Number of doubles in `x`. | Must equal the element size (2 for a dual number). |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, a dual number `[f(value), f'(value) * slope]`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_sin(x, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
0.479425538604203 0.877582561890373
```

- **Method:** Uses the rule that the slope of sine is cosine.
- **Single precision:** The C library has no single-precision call. Pass `double` values.

### `dual_cos`: `rm_algebras_dual_cos`

- **In plain words:** Gives the cosine of a number and its slope.
- **Call:**

```c
int32_t rm_algebras_dual_cos(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | A dual number `[value, slope]`. | Not `NULL`. 2 finite doubles. |
| `x_len` | `size_t` | count | Number of doubles in `x`. | Must equal the element size (2 for a dual number). |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, a dual number `[f(value), f'(value) * slope]`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_cos(x, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
0.877582561890373 -0.479425538604203
```

- **Method:** Uses the rule that the slope of cosine is minus sine.
- **Single precision:** The C library has no single-precision call. Pass `double` values.

### `dual_tan`: `rm_algebras_dual_tan`

- **In plain words:** Gives the tangent of a number and its slope.
- **Call:**

```c
int32_t rm_algebras_dual_tan(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | A dual number `[value, slope]`. | Not `NULL`. 2 finite doubles. |
| `x_len` | `size_t` | count | Number of doubles in `x`. | Must equal the element size (2 for a dual number). |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, a dual number `[f(value), f'(value) * slope]`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_tan(x, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
0.54630248984379 1.29844641040952
```

- **Method:** Uses the rule that the slope of tangent is one plus tangent squared.
- **Single precision:** The C library has no single-precision call. Pass `double` values.

### `dual_sinh`: `rm_algebras_dual_sinh`

- **In plain words:** Gives the hyperbolic sine of a number and its slope.
- **Call:**

```c
int32_t rm_algebras_dual_sinh(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | A dual number `[value, slope]`. | Not `NULL`. 2 finite doubles. |
| `x_len` | `size_t` | count | Number of doubles in `x`. | Must equal the element size (2 for a dual number). |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, a dual number `[f(value), f'(value) * slope]`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_sinh(x, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
0.521095305493747 1.12762596520638
```

- **Method:** Uses the rule that the slope of sinh is cosh.
- **Single precision:** The C library has no single-precision call. Pass `double` values.

### `dual_cosh`: `rm_algebras_dual_cosh`

- **In plain words:** Gives the hyperbolic cosine of a number and its slope.
- **Call:**

```c
int32_t rm_algebras_dual_cosh(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | A dual number `[value, slope]`. | Not `NULL`. 2 finite doubles. |
| `x_len` | `size_t` | count | Number of doubles in `x`. | Must equal the element size (2 for a dual number). |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, a dual number `[f(value), f'(value) * slope]`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_cosh(x, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
1.12762596520638 0.521095305493747
```

- **Method:** Uses the rule that the slope of cosh is sinh.
- **Single precision:** The C library has no single-precision call. Pass `double` values.

### `dual_tanh`: `rm_algebras_dual_tanh`

- **In plain words:** Gives the hyperbolic tangent of a number and its slope.
- **Call:**

```c
int32_t rm_algebras_dual_tanh(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | A dual number `[value, slope]`. | Not `NULL`. 2 finite doubles. |
| `x_len` | `size_t` | count | Number of doubles in `x`. | Must equal the element size (2 for a dual number). |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, a dual number `[f(value), f'(value) * slope]`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_tanh(x, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
0.46211715726001 0.786447732965928
```

- **Method:** Uses the rule that the slope of tanh is one minus tanh squared.
- **Single precision:** The C library has no single-precision call. Pass `double` values.

### `dual_atan`: `rm_algebras_dual_atan`

- **In plain words:** Gives the angle whose tangent is the number, and its slope.
- **Call:**

```c
int32_t rm_algebras_dual_atan(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | A dual number `[value, slope]`. | Not `NULL`. 2 finite doubles. |
| `x_len` | `size_t` | count | Number of doubles in `x`. | Must equal the element size (2 for a dual number). |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, a dual number `[f(value), f'(value) * slope]`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_atan(x, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
0.463647609000806 0.8
```

- **Method:** Uses the rule that the slope of arctangent is one over one plus the square.
- **Single precision:** The C library has no single-precision call. Pass `double` values.

### `dual_sqrt`: `rm_algebras_dual_sqrt`

- **In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.
- **Call:**

```c
int32_t rm_algebras_dual_sqrt(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | A dual number `[value, slope]`. | Not `NULL`. 2 finite doubles. |
| `x_len` | `size_t` | count | Number of doubles in `x`. | Must equal the element size (2 for a dual number). |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, a dual number `[f(value), f'(value) * slope]`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); the value is 0 or less, or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double x[] = {4.0, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_sqrt(x, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
2 0.25
```

- **Method:** Uses the rule that the slope of the square root is one over twice the root.
- **Single precision:** The C library has no single-precision call. Pass `double` values.

### `dual_powf`: `rm_algebras_dual_powf`

- **In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.
- **Call:**

```c
int32_t rm_algebras_dual_powf(const double *x, size_t x_len, double p, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | A dual number `[value, slope]`. | Not `NULL`. 2 finite doubles. |
| `x_len` | `size_t` | count | Number of doubles in `x`. | Must equal the element size (2 for a dual number). |
| `p` | `double` | none | The power. | Finite. |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, a dual number `[value^p, p * value^(p-1) * slope]`. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`: correct the input); the value is 0 or less, or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain and smaller numbers). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double x[] = {4.0, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_powf(x, 2, 3.0, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
64 48
```

- **Method:** Uses the power rule for the slope.
- **Single precision:** The C library has no single-precision call. Pass `double` values.

### `dual_asin`: `rm_algebras_dual_asin`

- **In plain words:** Gives the inverse sine of a dual number `[value, slope]`, in radians, with its exact slope. The value must be between -1 and 1.
- **Call:**

```c
int32_t rm_algebras_dual_asin(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | A dual number `[value, slope]`. | Not `NULL`. 2 finite doubles. |
| `x_len` | `size_t` | count | Number of doubles in `x`. | Must equal the element size (2 for a dual number). |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the answer is written to the output pointer. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or the result is outside the domain (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_asin(x, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
0.523598775598299 1.15470053837925
```

- **Method:** The slope is `b / sqrt(1 - a * a)` for the input `[a, b]`.
- **Single precision:** The C library has no single-precision call. Pass `double` values.

### `dual_acos`: `rm_algebras_dual_acos`

- **In plain words:** Gives the inverse cosine of a dual number `[value, slope]`, in radians, with its exact slope. The value must be between -1 and 1.
- **Call:**

```c
int32_t rm_algebras_dual_acos(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | A dual number `[value, slope]`. | Not `NULL`. 2 finite doubles. |
| `x_len` | `size_t` | count | Number of doubles in `x`. | Must equal the element size (2 for a dual number). |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the answer is written to the output pointer. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or the result is outside the domain (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_acos(x, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
1.0471975511966 -1.15470053837925
```

- **Method:** The slope is `-b / sqrt(1 - a * a)` for the input `[a, b]`.
- **Single precision:** The C library has no single-precision call. Pass `double` values.

### `dual_asinh`: `rm_algebras_dual_asinh`

- **In plain words:** Gives the inverse hyperbolic sine of a dual number `[value, slope]` with its exact slope.
- **Call:**

```c
int32_t rm_algebras_dual_asinh(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | A dual number `[value, slope]`. | Not `NULL`. 2 finite doubles. |
| `x_len` | `size_t` | count | Number of doubles in `x`. | Must equal the element size (2 for a dual number). |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the answer is written to the output pointer. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or the result is outside the domain (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_asinh(x, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
0.481211825059603 0.894427190999916
```

- **Method:** The slope is `b / sqrt(a * a + 1)` for the input `[a, b]`.
- **Single precision:** The C library has no single-precision call. Pass `double` values.

### `dual_acosh`: `rm_algebras_dual_acosh`

- **In plain words:** Gives the inverse hyperbolic cosine of a dual number `[value, slope]` with its exact slope. The value must be above 1.
- **Call:**

```c
int32_t rm_algebras_dual_acosh(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | A dual number `[value, slope]`. | Not `NULL`. 2 finite doubles. |
| `x_len` | `size_t` | count | Number of doubles in `x`. | Must equal the element size (2 for a dual number). |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the answer is written to the output pointer. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or the result is outside the domain (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double x[] = {2.0, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_acosh(x, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
1.31695789692482 0.577350269189626
```

- **Method:** The slope is `b / sqrt(a * a - 1)` for the input `[a, b]`.
- **Single precision:** The C library has no single-precision call. Pass `double` values.

### `dual_atanh`: `rm_algebras_dual_atanh`

- **In plain words:** Gives the inverse hyperbolic tangent of a dual number `[value, slope]` with its exact slope. The value must be between -1 and 1.
- **Call:**

```c
int32_t rm_algebras_dual_atanh(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | A dual number `[value, slope]`. | Not `NULL`. 2 finite doubles. |
| `x_len` | `size_t` | count | Number of doubles in `x`. | Must equal the element size (2 for a dual number). |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the answer is written to the output pointer. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or the result is outside the domain (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_atanh(x, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
0.549306144334055 1.33333333333333
```

- **Method:** The slope is `b / (1 - a * a)` for the input `[a, b]`.
- **Single precision:** The C library has no single-precision call. Pass `double` values.

### `dual_exp_m1`: `rm_algebras_dual_exp_m1`

- **In plain words:** Gives `exp(x) - 1` of a dual number `[value, slope]` with its exact slope. It stays accurate when the value is near zero.
- **Call:**

```c
int32_t rm_algebras_dual_exp_m1(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | A dual number `[value, slope]`. | Not `NULL`. 2 finite doubles. |
| `x_len` | `size_t` | count | Number of doubles in `x`. | Must equal the element size (2 for a dual number). |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the answer is written to the output pointer. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or the result is outside the domain (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_exp_m1(x, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
0.648721270700128 1.64872127070013
```

- **Method:** The slope is `b * exp(a)` for the input `[a, b]`.
- **Single precision:** The C library has no single-precision call. Pass `double` values.

### `dual_ln_1p`: `rm_algebras_dual_ln_1p`

- **In plain words:** Gives `ln(1 + x)` of a dual number `[value, slope]` with its exact slope. It stays accurate when the value is near zero. The value must be above -1.
- **Call:**

```c
int32_t rm_algebras_dual_ln_1p(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | A dual number `[value, slope]`. | Not `NULL`. 2 finite doubles. |
| `x_len` | `size_t` | count | Number of doubles in `x`. | Must equal the element size (2 for a dual number). |
| `out` | `double *` | none | Caller-owned place for the result. | Not `NULL`. |
| `out_len` | `size_t` | count | Room in `out`. | At least the result size. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Caller-owned error record. | May be `NULL`. |

- **Result:** The function returns an `int32_t` status code: 0 for success. On success, the answer is written to the output pointer. The numbers have no unit. Do not use the outputs when the code is not 0.
- **Errors:** It fails when an input is invalid (`RM_ALGEBRAS_INVALID_INPUT`: correct the input), or the result is outside the domain (`RM_ALGEBRAS_NO_VALUE`: use inputs inside the domain). A required null pointer gives `RM_ALGEBRAS_NULL_POINTER`: pass a valid pointer. The position in the code names the argument.
- **Example:**

<!-- example: body -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_ln_1p(x, 2, out, 2, NULL);
if (code != RM_ALGEBRAS_OK) { return 1; }
for (size_t k = 0; k < 2; k++) { (void)printf("%.15g%s", out[k], (k + 1) % 2 == 0 ? "\n" : " "); }
```

Printed result:

```text
0.405465108108164 0.666666666666667
```

- **Method:** The slope is `b / (1 + a)` for the input `[a, b]`.
- **Single precision:** The C library has no single-precision call. Pass `double` values.


## Errors

Each numeric call returns an `int32_t`. The value 0 means success. Any other value holds the kind and the argument position:

```text
code = kind + 256 * (position + 1)
kind = code & 255
position = code / 256 - 1
```

The position is the zero-based place in the C argument list, with pointer and length arguments counted. It is -1 when the error names no argument.

| Kind constant | Value | `rm_algebras_error_kind_name(code)` | Meaning | What to correct |
|---|---|---|---|---|
| `RM_ALGEBRAS_OK` | 0 | `ok` | Success | Nothing. |
| `RM_ALGEBRAS_INVALID_INPUT` | 1 | `invalid_input` | Invalid signature, length, index or non-finite input | Correct the named argument. |
| `RM_ALGEBRAS_NO_VALUE` | 2 | `no_value` | Domain failure or checked arithmetic failure | Use inputs inside the domain of the function and not too large. |
| `RM_ALGEBRAS_NULL_POINTER` | 3 | `null_pointer` | A required pointer is null | Pass a valid pointer. |
| `RM_ALGEBRAS_PANIC` | 4 | `panic` | The library caught an internal Rust panic | Report it as an issue. |
| `RM_ALGEBRAS_UNKNOWN_ERROR` | 5 | `unknown_error` | A Rust error that the C library does not know | Report it as an issue. |

- `rm_algebras_error_kind(code)` gives the kind. `rm_algebras_error_kind_name(code)` takes the full code and gives static text. Do not free it. An unknown kind gives `unknown`.
- Null checks run first, in argument order. Then the Rust core runs.
- Pass `NULL` for `detail` when only the code matters. Or pass a pointer to this caller-owned structure:

```c
typedef struct RmAlgebrasErrorDetail {
    int32_t code;
    uint32_t set;
    uint64_t expected;
    uint64_t found;
    uint64_t index;
    double expected_value;
    double found_value;
    char field[32];
    char reason[128];
} RmAlgebrasErrorDetail;
```

- A call writes `detail` once. On success it is all zero. On failure it holds the code, the argument name in `field` and a reason in `reason`. The text ends with NUL. It is cut to 31 and 127 bytes. An error with no named argument has an empty `field`.
- Read the number fields only when their bit in `set` is on. The bits are `RM_ALGEBRAS_DETAIL_EXPECTED` (1), `RM_ALGEBRAS_DETAIL_FOUND` (2), `RM_ALGEBRAS_DETAIL_INDEX` (4), `RM_ALGEBRAS_DETAIL_EXPECTED_VALUE` (8) and `RM_ALGEBRAS_DETAIL_FOUND_VALUE` (16). Today the calls leave `set` at zero. Use `field` and `reason`.
- The library keeps no last error, no thread-local error and no allocated text. Threads can call at the same time with their own output and detail storage.
- A null pointer is found and reported. A non-null pointer that is not valid, or a length that is false, cannot be found. The result is then undefined.
- The library turns a panic into `RM_ALGEBRAS_PANIC` only in a build that unwinds. It does not catch an abort.

## Number types

- All numbers are C `double` (binary64). The C library has no single-precision call.
- A slice of the Rust core is a pointer and a `size_t` length. Memory belongs to the caller. The library keeps no pointer after a call. Use separate buffers for input, output and detail.
- A signature is an array of `int8_t` with entries in {-1, 0, 1}. `{-1}` is the complex numbers. `{-1, -1}` is the quaternions. An empty signature still needs a non-null pointer with length 0.
- Element inputs have exactly the element size in numbers, real part first. Element outputs need room for at least that many. A multiplication matrix needs the square of the element size, row by row.
- A dual number is two doubles `[value, slope]`. Set the second input to 1 to get the slope itself.
- Split-complex calls use 2 doubles. Split-quaternion calls use 4 doubles. `cross7` uses 7 doubles per array. These pointers have no length argument.
- `split_quaternion_kind` writes an `int8_t`: 1 for elliptic, 0 for parabolic and -1 for hyperbolic. The algebra tests and `is_zero_divisor_pair` write an `int32_t`, 0 or 1. `basis_product` writes an `int8_t` sign and a `size_t` index.
- `two_term_zero_divisors` fills a caller buffer of `int8_t[6]` entries. `out_len` counts entries, not bytes. It writes the pairs that fit, leaves the other entries as they were, and gives the total in `out_count`.
- The C library and the Rust core use the same domains and the same checked arithmetic.

## Accuracy

The C library calls the same Rust core as the Rust crate. It has no other formula. The tests run every test row through the C library and compare the binary64 bits with the Rust results. The tests also check the mathematics against an independent oracle that uses exact rational numbers and 60-digit arithmetic. The largest reported f64 error is 1.898 in units of `epsilon * scale`. The [validation report](https://github.com/ricemath/ricemath-algebras/blob/main/docs/validation-report.json) covers all 55 functions.

## Release notes

Newest first. Only what a C user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-algebras/blob/main/CHANGELOG.md).

- **Unreleased:** the C library: 55 numeric and property functions, three utilities and a checked example. Build it from a checkout.

## Help

Questions and faults go to the [issues page](https://github.com/ricemath/ricemath-algebras/issues).

## Technical notes

These notes are for people who work on the C library.

### How the library is built

From the repository root, build with:

```sh
cargo build --release -p ricemath-algebras-capi
```

On Linux this produces `target/release/libricemath_algebras_capi.a` (static) and
`target/release/libricemath_algebras_capi.so` (shared). The following C99 commands
build and run the example from the repository root. Static linking also needs
the Rust standard library's system libraries:

```sh
cc -std=c99 -I capi/include capi/examples/example.c \
  target/release/libricemath_algebras_capi.a -ldl -lpthread -lm -o /tmp/algebras-static
/tmp/algebras-static
```

For shared linking, set a runtime search path to the built library:

```sh
cc -std=c99 -I capi/include capi/examples/example.c \
  -L target/release -lricemath_algebras_capi \
  -Wl,-rpath,"$PWD/target/release" -o /tmp/algebras-shared
/tmp/algebras-shared
```

These system-library flags and the `.so` name are Linux-specific; other targets
need their platform's linker flags and shared-library name. Include
`ricemath_algebras.h`; its `extern "C"` guards also permit C++11 clients.
The header is generated from the wrapper declarations, never edited by hand:

```sh
python3 -I tools/gen_capi.py
python3 -I tools/gen_capi.py --check
```

The second command verifies that [the checked-in header](../capi/include/ricemath_algebras.h)
is current. `rm_algebras_version()` returns the C library package version as
static, NUL-terminated text; callers must not free it.

### Names

Names start with `rm_algebras_`. The `cd_`, `division_` and `dual_` names identify
their Rust modules; the table below gives the precise mapping for each export.
Inputs come first, then output pointers, then optional `detail`. The three
utilities have no `detail` and return a value directly.

A Rust slice becomes a pointer and `size_t` length. Signatures are arrays of
`int8_t` gammas in {-1, 0, 1}, at most six entries; dimension is `1 << sig_len`
(at most 64). For example, `{-1}` selects complex numbers and `{-1, -1}`
quaternions. An empty real signature still requires a non-null pointer with
length zero. Element inputs have exactly dimension coefficients, real part
first. Element outputs need at least dimension entries, and multiplication
matrices need dimension squared entries in row-major order.

Dual inputs and outputs have exactly two doubles, `[value, seeded derivative]`;
set the second input coefficient to 1 for the derivative itself. Fixed-array
split-complex calls use two doubles, split-quaternion calls use four doubles,
and `cross7` uses seven doubles per array; these pointers have no length argument.
`split_quaternion_kind` writes `int8_t` (1 elliptic, 0 parabolic, -1 hyperbolic).
Property predicates and `is_zero_divisor_pair` write `int32_t` 0 or 1.
`basis_product` writes an `int8_t` sign and `size_t` basis index.

`two_term_zero_divisors` accepts a caller buffer of `int8_t[6]` entries
`[i,j,s,k,l,t]` describing `(e_i + s e_j, e_k + t e_l)`. Its `out_len` counts
entries, not bytes. It writes the available prefix, leaves unused entries intact
and reports the total available count through `out_count`, even if capacity is
smaller. A zero capacity still requires a non-null buffer pointer.

Callers own storage, guarantee alignment and validity for every stated length,
and should use separate input, output and detail buffers. Null pointers other
than `detail` return a null-pointer code. A non-null invalid pointer or false
length cannot be diagnosed safely by the interface. Check the return code before
using outputs; discard numeric outputs on failure.

### Codes

Numeric and property calls return `int32_t`: 0 means success. Otherwise:

```text
code = kind + 256 * (position + 1)
kind = code & 255
position = code / 256 - 1
```

Position is the zero-based position in the C argument list, including pointer
and length arguments. It is -1 when no argument is named (for example a
`NO_VALUE` error). A core slice error names its pointer argument; a signature
construction error names the signature pointer. Null checks run first, in
argument order, before the Rust core is called.

| Kind constant | Value | `rm_algebras_error_kind_name(code)` | Meaning |
|---|---|---|---|
| `RM_ALGEBRAS_OK` | 0 | `ok` | Success |
| `RM_ALGEBRAS_INVALID_INPUT` | 1 | `invalid_input` | Invalid signature, length, index or nonfinite input |
| `RM_ALGEBRAS_NO_VALUE` | 2 | `no_value` | Domain failure or checked arithmetic failure |
| `RM_ALGEBRAS_NULL_POINTER` | 3 | `null_pointer` | Required pointer is null |
| `RM_ALGEBRAS_PANIC` | 4 | `panic` | Caught internal Rust panic in the default std build |
| `RM_ALGEBRAS_UNKNOWN_ERROR` | 5 | `unknown_error` | Unrecognized Rust error variant |

`rm_algebras_error_kind(code)` extracts the kind. The name utility accepts the
full code and returns static, NUL-terminated text (do not free it); an unknown
kind gives `unknown`. Panic conversion requires an unwinding std build; it does
not catch an abort or make invalid memory accesses recoverable.

Pass `NULL` for `detail` when only the code matters, or a pointer to this
caller-owned structure (declared by the header):

```c
typedef struct RmAlgebrasErrorDetail {
    int32_t code;
    uint32_t set;
    uint64_t expected;
    uint64_t found;
    uint64_t index;
    double expected_value;
    double found_value;
    char field[32];
    char reason[128];
} RmAlgebrasErrorDetail;
```

Each call writes `detail` once: zeroed on success, or the returned code plus the
argument `field` and explanatory `reason` on failure. Text is NUL-terminated,
cut to at most 31 and 127 bytes respectively, with unused bytes zeroed. An error
with no named argument has an empty `field`.

Read numeric detail fields only when their bit in `set` is present:

| Bit constant | Value | Field |
|---|---|---|
| `RM_ALGEBRAS_DETAIL_EXPECTED` | 1 | `expected` |
| `RM_ALGEBRAS_DETAIL_FOUND` | 2 | `found` |
| `RM_ALGEBRAS_DETAIL_INDEX` | 4 | `index` |
| `RM_ALGEBRAS_DETAIL_EXPECTED_VALUE` | 8 | `expected_value` |
| `RM_ALGEBRAS_DETAIL_FOUND_VALUE` | 16 | `found_value` |

The current wrappers leave these number fields and `set` zero; use `field` and
`reason` for the available details. The library stores no last error, thread-local
error, or allocated error text. Threads can call independently with their own
output and detail storage; callers synchronize access to shared writable buffers.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

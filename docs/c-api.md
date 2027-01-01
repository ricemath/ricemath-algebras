# ricemath-algebras, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-algebras/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-algebras/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-algebras/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-algebras/blob/main/vb/README.md)

This library does arithmetic with quaternions, octonions, sedenions and other numbers that have more than one part.

- A complex number has 2 parts, a quaternion has 4, an octonion has 8 and a sedenion has 16.
- You use such numbers to describe turns in space, motion in space-time and slopes of curves.
- A game maker uses quaternions to turn a 3D model without a flip.
- A physicist uses split-complex numbers to add speeds that are near the speed of light.
- A programmer uses dual numbers to get the exact slope of a formula.
- The library gives you the product, the inverse, the exponential and more for all these numbers.

The C library is a thin C99 interface to the same core as the other languages. It has 55 numeric and property functions and three utilities, 58 in all. The header `ricemath_algebras.h` also works in C++ (C++11 and later).

## Install

The C library is in no package registry. You can use a prebuilt archive or build it from a checkout.

- **What you need:** a Rust toolchain (version 1.85 or later) with `cargo`, and a C99 compiler.
- **Platforms:** the build and the tests run on Linux. Other platforms need their own linker flags and library name.
- **Build:** from the repository root:

```sh
cargo build --release -p ricemath-algebras-capi
```

This makes `target/release/libricemath_algebras_capi.a` (static) and `target/release/libricemath_algebras_capi.so` (shared). The header is `capi/include/ricemath_algebras.h`.

- **Import line:**

```c
#include "ricemath_algebras.h"
```

- **Link, static** (Linux; the Rust standard library needs system libraries):

```sh
cc -std=c99 -I capi/include main.c target/release/libricemath_algebras_capi.a -ldl -lpthread -lm -o main
```

- **Link, shared** (set a runtime search path to the built library):

```sh
cc -std=c99 -I capi/include main.c -L target/release -lricemath_algebras_capi \
  -Wl,-rpath,"$PWD/target/release" -o main
```

The shared library names itself `libricemath_algebras_capi.so` (Linux) or `@rpath/libricemath_algebras_capi.dylib` (macOS), so a program finds it through an rpath or a standard folder, not through the build folder.

## Prebuilt archives

Get the archives from [GitHub Releases](https://github.com/ricemath/ricemath-algebras/releases).
Each baseline archive has the name `ricemath-algebras-capi-<version>-<target>.tar.gz`.
Windows archives use `ricemath-algebras-capi-<version>-<target>.zip`.
An archive for a fixed processor level has the name `ricemath-algebras-capi-<version>-<target>-<level>` with the same extension.

Use the baseline archive. It is the normal archive and the recommended one. It runs on every processor of its target.

| Archive | Target | System | Level | Libraries in `lib/` |
|---|---|---|---|---|
| `ricemath-algebras-capi-<version>-x86_64-unknown-linux-gnu` (normal, recommended) | `x86_64-unknown-linux-gnu` | Linux x86-64 (GNU) | baseline | `.so` and `.a` |
| `ricemath-algebras-capi-<version>-aarch64-unknown-linux-gnu` (normal, recommended) | `aarch64-unknown-linux-gnu` | Linux ARM64 (GNU) | baseline | `.so` and `.a` |
| `ricemath-algebras-capi-<version>-x86_64-apple-darwin` (normal, recommended) | `x86_64-apple-darwin` | macOS Intel | baseline | `.dylib` and `.a` |
| `ricemath-algebras-capi-<version>-aarch64-apple-darwin` (normal, recommended) | `aarch64-apple-darwin` | macOS Apple silicon | baseline | `.dylib` and `.a` |
| `ricemath-algebras-capi-<version>-x86_64-pc-windows-msvc` (normal, recommended) | `x86_64-pc-windows-msvc` | Windows x64 (MSVC) | baseline | `.dll` and `.dll.lib`; `.lib` when built |
| `ricemath-algebras-capi-<version>-aarch64-pc-windows-msvc` (normal, recommended) | `aarch64-pc-windows-msvc` | Windows on ARM64 (MSVC) | baseline | `.dll` and `.dll.lib`; `.lib` when built |
| `ricemath-algebras-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | `x86_64-unknown-linux-gnu` | Linux x86-64 (GNU) | `x86-64-v3` | `.so` and `.a` |
| `ricemath-algebras-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | `x86_64-unknown-linux-gnu` | Linux x86-64 (GNU) | `x86-64-v4` | `.so` and `.a` |
| `ricemath-algebras-capi-<version>-x86_64-pc-windows-msvc-x86-64-v3` | `x86_64-pc-windows-msvc` | Windows x64 (MSVC) | `x86-64-v3` | `.dll` and `.dll.lib`; `.lib` when built |
| `ricemath-algebras-capi-<version>-x86_64-pc-windows-msvc-x86-64-v4` | `x86_64-pc-windows-msvc` | Windows x64 (MSVC) | `x86-64-v4` | `.dll` and `.dll.lib`; `.lib` when built |

The level archives are built with `-C target-cpu=<level> -C target-feature=-fma`, so no fused multiply-add changes a result bit.
Each level archive is replayed against the baseline reference results before release.
When the build runner has no `x86-64-v4` processor, the archive is built and not run.
The release text then has the line `<target> <level>: built and not run`.

A program built with a level archive stops on a processor below that level.
To see the level of a Linux processor, run:

```sh
/lib64/ld-linux-x86-64.so.2 --help
```

The list at the end of the output marks each level with `supported`. Use a level archive only when its level is marked.

Each archive contains one folder with the same name as the archive, without its extension.
The folder contains `include/ricemath_algebras.h`, `include/ricemath_algebras_exact.h`, `include/ricemath_algebras_octonion.h`, `lib/`, `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`. The `include/` folder has every public header; include the one for the functions you call.
The Windows `.dll.lib` file is the DLL import library.
The Windows `.lib` file is the static library.
Linux archives are built on Ubuntu 24.04.
They need a compatible GNU C library.

Download `SHA256SUMS.txt` from the same release.
Put it and all the archives that you downloaded in one folder.
Run this command in that folder before you extract an archive:

```sh
sha256sum -c SHA256SUMS.txt
```

Each archive must show `OK`.
The command fails if a file is absent or its checksum differs.
Use a system with `sha256sum` to run this command.

Tag pushes with `v<version>` or `c-v<version>` build and attach these files.
The tag version must match the root and C library `Cargo.toml` versions.
A manual workflow run builds workflow artifacts only.
It does not attach files to a release.

## Quick start

A program that gets a result. It multiplies the quaternions i and j. A quaternion is a number with 4 parts, and the signature `{-1, -1}` selects it.

<!-- program -->
```c
#include "ricemath_algebras.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void)
{
    const int8_t sig[] = {-1, -1};
    const double i[] = {0.0, 1.0, 0.0, 0.0};
    const double j[] = {0.0, 0.0, 1.0, 0.0};
    double out[4] = {0.0, 0.0, 0.0, 0.0};
    int32_t code = rm_algebras_cd_mul(sig, 2, i, 4, j, 4, out, 4, NULL);

    if (code != RM_ALGEBRAS_OK) {
        return EXIT_FAILURE;
    }
    (void)printf("i * j = %.15g %.15g %.15g %.15g\n", out[0], out[1], out[2], out[3]);
    return EXIT_SUCCESS;
}
```

```text
i * j = 0 0 0 1
```

A program that shows an error. A dual number needs 2 numbers, and this call gives 1. The call fails. The error detail names the wrong argument.

<!-- program -->
```c
#include "ricemath_algebras.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void)
{
    const double x[] = {4.0};
    double out[2] = {0.0, 0.0};
    RmAlgebrasErrorDetail detail = {0};
    int32_t code = rm_algebras_dual_sqrt(x, 1, out, 2, &detail);

    if (code != RM_ALGEBRAS_OK) {
        (void)printf("code=%d kind=%s field=%s reason=%s\n", (int)code,
                     rm_algebras_error_kind_name(code), detail.field, detail.reason);
        return EXIT_SUCCESS;
    }
    return EXIT_FAILURE;
}
```

```text
code=257 kind=invalid_input field=x reason=must contain exactly two coefficients
```

A longer program, [capi/examples/example.c](https://github.com/ricemath/ricemath-algebras/blob/main/capi/examples/example.c), checks each success code, prints five module results with `%.15g`, then gives a short dual input on purpose and prints the error detail. It is built with both link modes, and its output is compared with this block.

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

Each C function has its own section below. Each section has the plain words, the call, the inputs, the result, the errors, an example and the method. Every numeric function takes `RmAlgebrasErrorDetail *detail` last. Pass `NULL` when you need only the code. The Rust name in the table is the function of the Rust core that the C function calls.

| Function | Rust name | Plain words |
|---|---|---|
| [`rm_algebras_error_kind`](#error_kind-c-rm_algebras_error_kind) | `C ABI utility (no core call)` | Takes a status code and gives back its kind number. |
| [`rm_algebras_error_kind_name`](#error_kind_name-c-rm_algebras_error_kind_name) | `C ABI utility (no core call)` | Takes a status code and gives the name of its kind as text. |
| [`rm_algebras_version`](#version-c-rm_algebras_version) | `C ABI utility (no core call)` | Tells you the version of the C library. |
| [`rm_algebras_basis_product`](#basis_product-c-rm_algebras_basis_product) | `cd::basis_product` | Tells you what you get when you multiply two basic building blocks of an algebra. |
| [`rm_algebras_cd_mul`](#mul-c-rm_algebras_cd_mul) | `cd::mul` | Multiplies two elements of the same algebra. |
| [`rm_algebras_cd_conj`](#conj-c-rm_algebras_cd_conj) | `cd::conj` | Flips the sign of every part of an element except its real part. |
| [`rm_algebras_division_inverse`](#inverse-c-rm_algebras_division_inverse) | `division::inverse` | Tells you the element that undoes `a`, the same as 1 divided by `a`. |
| [`rm_algebras_division_div_right`](#div_right-c-rm_algebras_division_div_right) | `division::div_right` | Divides `a` by `b` when `b` stands on the right. |
| [`rm_algebras_division_div_left`](#div_left-c-rm_algebras_division_div_left) | `division::div_left` | Divides `a` by `b` when `b` stands on the left. |
| [`rm_algebras_division_commutator`](#commutator-c-rm_algebras_division_commutator) | `division::commutator` | Tells you how much the order of two elements changes their product. |
| [`rm_algebras_division_associator`](#associator-c-rm_algebras_division_associator) | `division::associator` | Tells you how much the grouping of three elements changes their product. |
| [`rm_algebras_division_moufang_left`](#moufang_left-c-rm_algebras_division_moufang_left) | `division::moufang_left` | Tests the left Moufang identity for three elements. |
| [`rm_algebras_division_moufang_right`](#moufang_right-c-rm_algebras_division_moufang_right) | `division::moufang_right` | Tests the right Moufang identity for three elements. |
| [`rm_algebras_division_moufang_middle`](#moufang_middle-c-rm_algebras_division_moufang_middle) | `division::moufang_middle` | Tests the middle Moufang identity for three elements. |
| [`rm_algebras_cd_norm`](#norm-c-rm_algebras_cd_norm) | `cd::norm` | Tells you the squared size of an element. |
| [`rm_algebras_dual_sin`](#dual_sin-c-rm_algebras_dual_sin) | `dual::dual_sin` | Gives the sine of a number and its slope. |
| [`rm_algebras_dual_cos`](#dual_cos-c-rm_algebras_dual_cos) | `dual::dual_cos` | Gives the cosine of a number and its slope. |
| [`rm_algebras_dual_tan`](#dual_tan-c-rm_algebras_dual_tan) | `dual::dual_tan` | Gives the tangent of a number and its slope. |
| [`rm_algebras_dual_sinh`](#dual_sinh-c-rm_algebras_dual_sinh) | `dual::dual_sinh` | Gives the hyperbolic sine of a number and its slope. |
| [`rm_algebras_dual_cosh`](#dual_cosh-c-rm_algebras_dual_cosh) | `dual::dual_cosh` | Gives the hyperbolic cosine of a number and its slope. |
| [`rm_algebras_dual_tanh`](#dual_tanh-c-rm_algebras_dual_tanh) | `dual::dual_tanh` | Gives the hyperbolic tangent of a number and its slope. |
| [`rm_algebras_dual_atan`](#dual_atan-c-rm_algebras_dual_atan) | `dual::dual_atan` | Gives the angle whose tangent is the number, and its slope. |
| [`rm_algebras_dual_sqrt`](#dual_sqrt-c-rm_algebras_dual_sqrt) | `dual::dual_sqrt` | Gives the square root of a number and its slope. |
| [`rm_algebras_dual_powf`](#dual_powf-c-rm_algebras_dual_powf) | `dual::dual_powf` | Raises a positive number to a real power and gives its slope. |
| [`rm_algebras_dual_asin`](#dual_asin-c-rm_algebras_dual_asin) | `dual::dual_asin` | Gives the inverse sine of a number and its slope. |
| [`rm_algebras_dual_acos`](#dual_acos-c-rm_algebras_dual_acos) | `dual::dual_acos` | Gives the inverse cosine of a number and its slope. |
| [`rm_algebras_dual_asinh`](#dual_asinh-c-rm_algebras_dual_asinh) | `dual::dual_asinh` | Gives the inverse hyperbolic sine of a number and its slope. |
| [`rm_algebras_dual_acosh`](#dual_acosh-c-rm_algebras_dual_acosh) | `dual::dual_acosh` | Gives the inverse hyperbolic cosine of a number and its slope. |
| [`rm_algebras_dual_atanh`](#dual_atanh-c-rm_algebras_dual_atanh) | `dual::dual_atanh` | Gives the inverse hyperbolic tangent of a number and its slope. |
| [`rm_algebras_dual_exp_m1`](#dual_exp_m1-c-rm_algebras_dual_exp_m1) | `dual::dual_exp_m1` | Gives e to the power of a number, minus 1, and its slope. |
| [`rm_algebras_dual_ln_1p`](#dual_ln_1p-c-rm_algebras_dual_ln_1p) | `dual::dual_ln_1p` | Gives the natural logarithm of 1 plus a number, and its slope. |
| [`rm_algebras_exp`](#exp-c-rm_algebras_exp) | `exp_log::exp` | Gives `e` raised to an element. |
| [`rm_algebras_ln`](#ln-c-rm_algebras_ln) | `exp_log::ln` | Gives the natural logarithm of an element, the opposite of `exp`. |
| [`rm_algebras_powf`](#powf-c-rm_algebras_powf) | `exp_log::powf` | Raises an element to a real power, such as 0.5 for a square root. |
| [`rm_algebras_sin`](#sin-c-rm_algebras_sin) | `exp_log::sin` | Gives the sine of an element. |
| [`rm_algebras_cos`](#cos-c-rm_algebras_cos) | `exp_log::cos` | Gives the cosine of an element. |
| [`rm_algebras_sinh`](#sinh-c-rm_algebras_sinh) | `exp_log::sinh` | Gives the hyperbolic sine of an element. |
| [`rm_algebras_cosh`](#cosh-c-rm_algebras_cosh) | `exp_log::cosh` | Gives the hyperbolic cosine of an element. |
| [`rm_algebras_left_mul_matrix`](#left_mul_matrix-c-rm_algebras_left_mul_matrix) | `matrix::left_mul_matrix` | Gives the matrix that multiplies by `a` on the left. |
| [`rm_algebras_right_mul_matrix`](#right_mul_matrix-c-rm_algebras_right_mul_matrix) | `matrix::right_mul_matrix` | Gives the matrix that multiplies by `a` on the right. |
| [`rm_algebras_cross7`](#cross7-c-rm_algebras_cross7) | `matrix::cross7` | Gives a vector at a right angle to two vectors in seven dimensions. |
| [`rm_algebras_two_term_zero_divisors`](#two_term_zero_divisors-c-rm_algebras_two_term_zero_divisors) | `matrix::two_term_zero_divisors` | Lists the pairs of simple elements that multiply to zero in an algebra. |
| [`rm_algebras_is_zero_divisor_pair`](#is_zero_divisor_pair-c-rm_algebras_is_zero_divisor_pair) | `matrix::is_zero_divisor_pair` | Tells you whether two non-zero elements multiply to zero. |
| [`rm_algebras_is_commutative`](#is_commutative-c-rm_algebras_is_commutative) | `properties::is_commutative` | Tells you if the order of a product never matters in this algebra. |
| [`rm_algebras_is_associative`](#is_associative-c-rm_algebras_is_associative) | `properties::is_associative` | Tells you if the grouping of a product never matters in this algebra. |
| [`rm_algebras_is_alternative`](#is_alternative-c-rm_algebras_is_alternative) | `properties::is_alternative` | Tells you if regrouping a product that repeats one element is safe in this algebra. |
| [`rm_algebras_is_flexible`](#is_flexible-c-rm_algebras_is_flexible) | `properties::is_flexible` | Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra. |
| [`rm_algebras_is_composition`](#is_composition-c-rm_algebras_is_composition) | `properties::is_composition` | Tells you if the size of a product always equals the product of the sizes in this algebra. |
| [`rm_algebras_split_polar`](#split_polar-c-rm_algebras_split_polar) | `split_complex::split_polar` | Turns a split-complex number into a radius and a boost size (rapidity). |
| [`rm_algebras_to_null_basis`](#to_null_basis-c-rm_algebras_to_null_basis) | `split_complex::to_null_basis` | Rewrites a split-complex number with two independent parts, one for each light-like direction. |
| [`rm_algebras_from_null_basis`](#from_null_basis-c-rm_algebras_from_null_basis) | `split_complex::from_null_basis` | Turns the two light-like parts back into the usual two parts. |
| [`rm_algebras_split_sqrt`](#split_sqrt-c-rm_algebras_split_sqrt) | `split_complex::split_sqrt` | Gives the square root of a split-complex number. |
| [`rm_algebras_split_sin`](#split_sin-c-rm_algebras_split_sin) | `split_complex::split_sin` | Gives the sine of a split-complex number. |
| [`rm_algebras_split_cos`](#split_cos-c-rm_algebras_split_cos) | `split_complex::split_cos` | Gives the cosine of a split-complex number. |
| [`rm_algebras_split_quaternion_to_matrix`](#split_quaternion_to_matrix-c-rm_algebras_split_quaternion_to_matrix) | `split_quaternion::split_quaternion_to_matrix` | Writes a split quaternion as a 2 by 2 matrix. |
| [`rm_algebras_split_quaternion_from_matrix`](#split_quaternion_from_matrix-c-rm_algebras_split_quaternion_from_matrix) | `split_quaternion::split_quaternion_from_matrix` | Reads a 2 by 2 matrix back as a split quaternion. |
| [`rm_algebras_split_from_polar`](#split_from_polar-c-rm_algebras_split_from_polar) | `split_complex::split_from_polar` | Builds a split-complex number from a radius and a rapidity. |
| [`rm_algebras_split_quaternion_kind`](#split_quaternion_kind-c-rm_algebras_split_quaternion_kind) | `split_quaternion::split_quaternion_kind` | Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic. |

### `error_kind` (C: `rm_algebras_error_kind`)

- **In plain words:** Takes a status code and gives back its kind number. Use it to tell what type of failure a call had.
- **Call:** `int32_t rm_algebras_error_kind(int32_t code);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | none | A status code from another call. | Any `int32_t`. |

- **Result:** Return value: The kind, an `int32_t` from 0 to 5 (the low 8 bits of `code`).
- **Errors:** It does not fail.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
(void)printf("%d\n", (int)rm_algebras_error_kind(257));
```

```text
1
```

- **Method:** Keeps the low 8 bits of the code.

### `error_kind_name` (C: `rm_algebras_error_kind_name`)

- **In plain words:** Takes a status code and gives the name of its kind as text. Use it to print a clear message.
- **Call:** `const char *rm_algebras_error_kind_name(int32_t code);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | none | A status code from another call. | Any `int32_t`. |

- **Result:** Return value: A `const char *` to static, NUL-terminated text, such as `invalid_input`. Do not free it. An unknown kind gives `unknown`.
- **Errors:** It does not fail.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
(void)printf("%s\n", rm_algebras_error_kind_name(257));
```

```text
invalid_input
```

- **Method:** Looks the kind up in a fixed list of names.

### `version` (C: `rm_algebras_version`)

- **In plain words:** Tells you the version of the C library. Use it to log which build you run.
- **Call:** `const char *rm_algebras_version(void);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| (none) | | | | |

- **Result:** Return value: A `const char *` to static, NUL-terminated text. Do not free it.
- **Errors:** It does not fail.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
(void)printf("%s\n", rm_algebras_version());
```

```text
0.1.2
```

- **Method:** Returns the package version fixed at build time.

### `basis_product` (C: `rm_algebras_basis_product`)

- **In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.
- **Call:** `int32_t rm_algebras_basis_product(const int8_t *gammas, size_t gammas_len, size_t i, size_t j, int8_t *out_sign, size_t *out_index, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gammas` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `gammas_len` | `size_t` | count | Number of entries in `gammas`. | 0 to 6. The element size is `1 << sig_len`. |
| `i` | `size_t` | index | Number of a basic block. | 0 up to the element size minus 1. |
| `j` | `size_t` | index | Number of a basic block. | 0 up to the element size minus 1. |
| `out_sign` | `int8_t *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_index` | `size_t *` | see Result | Output, owned by the caller. | Not NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: A sign (+1 or -1, or 0 when the algebra has a zero square) and the number of the block that results.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `i` or `j` is outside its range (`RM_ALGEBRAS_INVALID_INPUT`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t gammas[] = {-1, -1};
int8_t sign = 0;
size_t index = 0;
int32_t code = rm_algebras_basis_product(gammas, 2, 1, 2, &sign, &index, NULL);
(void)printf("code=%d sign=%d index=%zu\n", (int)code, (int)sign, index);
```

```text
code=0 sign=1 index=3
```

- **Method:** Follows the doubling rule block by block.

### `mul` (C: `rm_algebras_cd_mul`)

- **In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.
- **Call:** `int32_t rm_algebras_cd_mul(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, const double *b, size_t b_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `a_len` | `size_t` | count | Number of entries in `a`. | Must equal the element size `1 << sig_len`. |
| `b` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `b_len` | `size_t` | count | Number of entries in `b`. | Must equal the element size `1 << sig_len`. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least the element size `1 << sig_len`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: The product, written into `out`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input has the wrong length, or holds NaN or infinity, or `out` is too short (`RM_ALGEBRAS_INVALID_INPUT`); or a number gets too big for the type, or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1};
const double a[] = {3.0, 4.0};
const double b[] = {1.0, 2.0};
double out[2] = {0.0};
int32_t code = rm_algebras_cd_mul(sig, 1, a, 2, b, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 -5 10
```

- **Method:** Applies the Cayley-Dickson doubling rule level by level.

### `conj` (C: `rm_algebras_cd_conj`)

- **In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.
- **Call:** `int32_t rm_algebras_cd_conj(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `a_len` | `size_t` | count | Number of entries in `a`. | Must equal the element size `1 << sig_len`. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least the element size `1 << sig_len`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: The conjugate, written into `out`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `a` has the wrong length or holds NaN or infinity, or `out` is too short (`RM_ALGEBRAS_INVALID_INPUT`); an `i64` part is the smallest `i64` and cannot change sign (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1};
const double a[] = {1.0, 2.0};
double out[2] = {0.0};
int32_t code = rm_algebras_cd_conj(sig, 1, a, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 1 -2
```

- **Method:** Negates every part except the first.

### `inverse` (C: `rm_algebras_division_inverse`)

- **In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.
- **Call:** `int32_t rm_algebras_division_inverse(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `a_len` | `size_t` | count | Number of entries in `a`. | Must equal the element size `1 << sig_len`. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least the element size `1 << sig_len`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: The inverse, written into `out`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input is invalid or `out` is too short (`RM_ALGEBRAS_INVALID_INPUT`); `a` is zero, its norm is zero, or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1};
const double a[] = {3.0, 4.0};
double out[2] = {0.0};
int32_t code = rm_algebras_division_inverse(sig, 1, a, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 0.12 -0.16
```

- **Method:** Divides the conjugate by the norm.

### `div_right` (C: `rm_algebras_division_div_right`)

- **In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.
- **Call:** `int32_t rm_algebras_division_div_right(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, const double *b, size_t b_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `a_len` | `size_t` | count | Number of entries in `a`. | Must equal the element size `1 << sig_len`. |
| `b` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `b_len` | `size_t` | count | Number of entries in `b`. | Must equal the element size `1 << sig_len`. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least the element size `1 << sig_len`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: The quotient, written into `out`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input is invalid or `out` is too short (`RM_ALGEBRAS_INVALID_INPUT`); `b` has no inverse or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1, -1};
const double a[] = {1.0, 2.0, 3.0, 4.0};
const double b[] = {2.0, 0.0, 1.0, -1.0};
double out[4] = {0.0};
int32_t code = rm_algebras_division_div_right(sig, 2, a, 4, b, 4, out, 4, NULL);
(void)printf("code=%d %.15g %.15g %.15g %.15g\n", (int)code, out[0], out[1], out[2], out[3]);
```

```text
code=0 0.166666666666667 1.83333333333333 0.5 1.16666666666667
```

- **Method:** Multiplies `a` by the inverse of `b`.

### `div_left` (C: `rm_algebras_division_div_left`)

- **In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.
- **Call:** `int32_t rm_algebras_division_div_left(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, const double *b, size_t b_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `a_len` | `size_t` | count | Number of entries in `a`. | Must equal the element size `1 << sig_len`. |
| `b` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `b_len` | `size_t` | count | Number of entries in `b`. | Must equal the element size `1 << sig_len`. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least the element size `1 << sig_len`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: The quotient, written into `out`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input is invalid or `out` is too short (`RM_ALGEBRAS_INVALID_INPUT`); `b` has no inverse or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1, -1};
const double a[] = {1.0, 2.0, 3.0, 4.0};
const double b[] = {2.0, 0.0, 1.0, -1.0};
double out[4] = {0.0};
int32_t code = rm_algebras_division_div_left(sig, 2, a, 4, b, 4, out, 4, NULL);
(void)printf("code=%d %.15g %.15g %.15g %.15g\n", (int)code, out[0], out[1], out[2], out[3]);
```

```text
code=0 0.166666666666667 -0.5 1.16666666666667 1.83333333333333
```

- **Method:** Multiplies the inverse of `b` by `a`.

### `commutator` (C: `rm_algebras_division_commutator`)

- **In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.
- **Call:** `int32_t rm_algebras_division_commutator(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, const double *b, size_t b_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `a_len` | `size_t` | count | Number of entries in `a`. | Must equal the element size `1 << sig_len`. |
| `b` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `b_len` | `size_t` | count | Number of entries in `b`. | Must equal the element size `1 << sig_len`. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least the element size `1 << sig_len`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: `a*b - b*a`, written into `out`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input has the wrong length, or holds NaN or infinity, or `out` is too short (`RM_ALGEBRAS_INVALID_INPUT`); or a number gets too big for the type, or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1, -1};
const double a[] = {1.0, 2.0, 3.0, 4.0};
const double b[] = {2.0, 0.0, 1.0, -1.0};
double out[4] = {0.0};
int32_t code = rm_algebras_division_commutator(sig, 2, a, 4, b, 4, out, 4, NULL);
(void)printf("code=%d %.15g %.15g %.15g %.15g\n", (int)code, out[0], out[1], out[2], out[3]);
```

```text
code=0 0 -14 4 4
```

- **Method:** Computes both products and subtracts.

### `associator` (C: `rm_algebras_division_associator`)

- **In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.
- **Call:** `int32_t rm_algebras_division_associator(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, const double *b, size_t b_len, const double *c, size_t c_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `a_len` | `size_t` | count | Number of entries in `a`. | Must equal the element size `1 << sig_len`. |
| `b` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `b_len` | `size_t` | count | Number of entries in `b`. | Must equal the element size `1 << sig_len`. |
| `c` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `c_len` | `size_t` | count | Number of entries in `c`. | Must equal the element size `1 << sig_len`. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least the element size `1 << sig_len`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: `(a*b)*c - a*(b*c)`, written into `out`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input has the wrong length, or holds NaN or infinity, or `out` is too short (`RM_ALGEBRAS_INVALID_INPUT`); or a number gets too big for the type, or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1, -1};
const double a[] = {1.0, 2.0, 3.0, 4.0};
const double b[] = {2.0, 0.0, 1.0, -1.0};
const double c[] = {1.0, 1.0, 0.0, 2.0};
double out[4] = {0.0};
int32_t code = rm_algebras_division_associator(sig, 2, a, 4, b, 4, c, 4, out, 4, NULL);
(void)printf("code=%d %.15g %.15g %.15g %.15g\n", (int)code, out[0], out[1], out[2], out[3]);
```

```text
code=0 0 0 0 0
```

- **Method:** Computes both groupings and subtracts.

### `moufang_left` (C: `rm_algebras_division_moufang_left`)

- **In plain words:** Tests the left Moufang identity for three elements. The result is 0 when the identity holds, so you can use it to check that an algebra is alternative.
- **Call:** `int32_t rm_algebras_division_moufang_left(const int8_t *sig, size_t sig_len, const double *x, size_t x_len, const double *y, size_t y_len, const double *z, size_t z_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `x` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `x_len` | `size_t` | count | Number of entries in `x`. | Must equal the element size `1 << sig_len`. |
| `y` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `y_len` | `size_t` | count | Number of entries in `y`. | Must equal the element size `1 << sig_len`. |
| `z` | `const double *` | none | Split-complex number `[z0, z1]`. | Exactly 2 finite numbers; no length argument. |
| `z_len` | `size_t` | count | Number of entries in `z`. | Must equal the element size `1 << sig_len`. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least the element size `1 << sig_len`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: The difference of the two sides of the identity, written into `out`. All parts are 0 when the identity holds.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An element has the wrong length or holds NaN or infinity, or `out` is too short (`RM_ALGEBRAS_INVALID_INPUT`); a number gets too big (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1, -1};
const double x[] = {1.0, 2.0, 3.0, 4.0};
const double y[] = {2.0, 0.0, 1.0, -1.0};
const double z[] = {1.0, 1.0, 0.0, 2.0};
double out[4] = {0.0};
int32_t code = rm_algebras_division_moufang_left(sig, 2, x, 4, y, 4, z, 4, out, 4, NULL);
(void)printf("code=%d %.15g %.15g %.15g %.15g\n", (int)code, out[0], out[1], out[2], out[3]);
```

```text
code=0 0 0 0 0
```

- **Method:** Computes both sides of the left Moufang identity with the product and subtracts them.

### `moufang_right` (C: `rm_algebras_division_moufang_right`)

- **In plain words:** Tests the right Moufang identity for three elements. The result is 0 when the identity holds.
- **Call:** `int32_t rm_algebras_division_moufang_right(const int8_t *sig, size_t sig_len, const double *x, size_t x_len, const double *y, size_t y_len, const double *z, size_t z_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `x` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `x_len` | `size_t` | count | Number of entries in `x`. | Must equal the element size `1 << sig_len`. |
| `y` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `y_len` | `size_t` | count | Number of entries in `y`. | Must equal the element size `1 << sig_len`. |
| `z` | `const double *` | none | Split-complex number `[z0, z1]`. | Exactly 2 finite numbers; no length argument. |
| `z_len` | `size_t` | count | Number of entries in `z`. | Must equal the element size `1 << sig_len`. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least the element size `1 << sig_len`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: The difference of the two sides of the identity, written into `out`. All parts are 0 when the identity holds.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An element has the wrong length or holds NaN or infinity, or `out` is too short (`RM_ALGEBRAS_INVALID_INPUT`); a number gets too big (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1, -1};
const double x[] = {1.0, 2.0, 3.0, 4.0};
const double y[] = {2.0, 0.0, 1.0, -1.0};
const double z[] = {1.0, 1.0, 0.0, 2.0};
double out[4] = {0.0};
int32_t code = rm_algebras_division_moufang_right(sig, 2, x, 4, y, 4, z, 4, out, 4, NULL);
(void)printf("code=%d %.15g %.15g %.15g %.15g\n", (int)code, out[0], out[1], out[2], out[3]);
```

```text
code=0 0 0 0 0
```

- **Method:** Computes both sides of the right Moufang identity with the product and subtracts them.

### `moufang_middle` (C: `rm_algebras_division_moufang_middle`)

- **In plain words:** Tests the middle Moufang identity for three elements. The result is 0 when the identity holds.
- **Call:** `int32_t rm_algebras_division_moufang_middle(const int8_t *sig, size_t sig_len, const double *x, size_t x_len, const double *y, size_t y_len, const double *z, size_t z_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `x` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `x_len` | `size_t` | count | Number of entries in `x`. | Must equal the element size `1 << sig_len`. |
| `y` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `y_len` | `size_t` | count | Number of entries in `y`. | Must equal the element size `1 << sig_len`. |
| `z` | `const double *` | none | Split-complex number `[z0, z1]`. | Exactly 2 finite numbers; no length argument. |
| `z_len` | `size_t` | count | Number of entries in `z`. | Must equal the element size `1 << sig_len`. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least the element size `1 << sig_len`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: The difference of the two sides of the identity, written into `out`. All parts are 0 when the identity holds.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An element has the wrong length or holds NaN or infinity, or `out` is too short (`RM_ALGEBRAS_INVALID_INPUT`); a number gets too big (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1, -1};
const double x[] = {1.0, 2.0, 3.0, 4.0};
const double y[] = {2.0, 0.0, 1.0, -1.0};
const double z[] = {1.0, 1.0, 0.0, 2.0};
double out[4] = {0.0};
int32_t code = rm_algebras_division_moufang_middle(
    sig, 2, x, 4, y, 4, z, 4, out, 4, NULL);
(void)printf("code=%d %.15g %.15g %.15g %.15g\n", (int)code, out[0], out[1], out[2], out[3]);
```

```text
code=0 0 0 0 0
```

- **Method:** Computes both sides of the middle Moufang identity with the product and subtracts them.

### `norm` (C: `rm_algebras_cd_norm`)

- **In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.
- **Call:** `int32_t rm_algebras_cd_norm(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `a_len` | `size_t` | count | Number of entries in `a`. | Must equal the element size `1 << sig_len`. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: One number, the norm of `a`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `a` has the wrong length or holds NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); a square or a sum gets too big (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1, -1};
const double a[] = {1.0, 2.0, 3.0, 4.0};
double out = 0.0;
int32_t code = rm_algebras_cd_norm(sig, 2, a, 4, &out, NULL);
(void)printf("code=%d %.15g\n", (int)code, out);
```

```text
code=0 30
```

- **Method:** Adds each part squared, weighted by the signature.

### `dual_sin` (C: `rm_algebras_dual_sin`)

- **In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.
- **Call:** `int32_t rm_algebras_dual_sin(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | Dual number `[value, slope]`. | Exactly 2 finite numbers; give `x_len` as 2. |
| `x_len` | `size_t` | count | Number of entries in `x`. | Must be 2. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least 2. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: A dual number `[f(value), f'(value) * slope]`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`), or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_sin(x, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 0.479425538604203 0.877582561890373
```

- **Method:** Uses the rule that the slope of sine is cosine.

### `dual_cos` (C: `rm_algebras_dual_cos`)

- **In plain words:** Gives the cosine of a number and its slope.
- **Call:** `int32_t rm_algebras_dual_cos(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | Dual number `[value, slope]`. | Exactly 2 finite numbers; give `x_len` as 2. |
| `x_len` | `size_t` | count | Number of entries in `x`. | Must be 2. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least 2. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: A dual number `[f(value), f'(value) * slope]`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`), or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_cos(x, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 0.877582561890373 -0.479425538604203
```

- **Method:** Uses the rule that the slope of cosine is minus sine.

### `dual_tan` (C: `rm_algebras_dual_tan`)

- **In plain words:** Gives the tangent of a number and its slope.
- **Call:** `int32_t rm_algebras_dual_tan(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | Dual number `[value, slope]`. | Exactly 2 finite numbers; give `x_len` as 2. |
| `x_len` | `size_t` | count | Number of entries in `x`. | Must be 2. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least 2. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: A dual number `[f(value), f'(value) * slope]`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`), or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_tan(x, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 0.54630248984379 1.29844641040952
```

- **Method:** Uses the rule that the slope of tangent is one plus tangent squared.

### `dual_sinh` (C: `rm_algebras_dual_sinh`)

- **In plain words:** Gives the hyperbolic sine of a number and its slope.
- **Call:** `int32_t rm_algebras_dual_sinh(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | Dual number `[value, slope]`. | Exactly 2 finite numbers; give `x_len` as 2. |
| `x_len` | `size_t` | count | Number of entries in `x`. | Must be 2. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least 2. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: A dual number `[f(value), f'(value) * slope]`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`), or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_sinh(x, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 0.521095305493747 1.12762596520638
```

- **Method:** Uses the rule that the slope of sinh is cosh.

### `dual_cosh` (C: `rm_algebras_dual_cosh`)

- **In plain words:** Gives the hyperbolic cosine of a number and its slope.
- **Call:** `int32_t rm_algebras_dual_cosh(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | Dual number `[value, slope]`. | Exactly 2 finite numbers; give `x_len` as 2. |
| `x_len` | `size_t` | count | Number of entries in `x`. | Must be 2. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least 2. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: A dual number `[f(value), f'(value) * slope]`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`), or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_cosh(x, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 1.12762596520638 0.521095305493747
```

- **Method:** Uses the rule that the slope of cosh is sinh.

### `dual_tanh` (C: `rm_algebras_dual_tanh`)

- **In plain words:** Gives the hyperbolic tangent of a number and its slope.
- **Call:** `int32_t rm_algebras_dual_tanh(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | Dual number `[value, slope]`. | Exactly 2 finite numbers; give `x_len` as 2. |
| `x_len` | `size_t` | count | Number of entries in `x`. | Must be 2. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least 2. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: A dual number `[f(value), f'(value) * slope]`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`), or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_tanh(x, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 0.46211715726001 0.786447732965928
```

- **Method:** Uses the rule that the slope of tanh is one minus tanh squared.

### `dual_atan` (C: `rm_algebras_dual_atan`)

- **In plain words:** Gives the angle whose tangent is the number, and its slope.
- **Call:** `int32_t rm_algebras_dual_atan(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | Dual number `[value, slope]`. | Exactly 2 finite numbers; give `x_len` as 2. |
| `x_len` | `size_t` | count | Number of entries in `x`. | Must be 2. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least 2. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: A dual number `[f(value), f'(value) * slope]`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`), or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_atan(x, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 0.463647609000806 0.8
```

- **Method:** Uses the rule that the slope of arctangent is one over one plus the square.

### `dual_sqrt` (C: `rm_algebras_dual_sqrt`)

- **In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.
- **Call:** `int32_t rm_algebras_dual_sqrt(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | Dual number `[value, slope]`. | Exactly 2 finite numbers; give `x_len` as 2. |
| `x_len` | `size_t` | count | Number of entries in `x`. | Must be 2. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least 2. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: A dual number `[f(value), f'(value) * slope]`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); the value is 0 or less, or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double x[] = {4.0, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_sqrt(x, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 2 0.25
```

- **Method:** Uses the rule that the slope of the square root is one over twice the root.

### `dual_powf` (C: `rm_algebras_dual_powf`)

- **In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.
- **Call:** `int32_t rm_algebras_dual_powf(const double *x, size_t x_len, double p, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | Dual number `[value, slope]`. | Exactly 2 finite numbers; give `x_len` as 2. |
| `x_len` | `size_t` | count | Number of entries in `x`. | Must be 2. |
| `p` | `double` | none | The power. | Finite. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least 2. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: A dual number `[value^p, p * value^(p-1) * slope]`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); the value is 0 or less, or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_powf(x, 2, 3.0, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 0.125 0.75
```

- **Method:** Uses the power rule for the slope.

### `dual_asin` (C: `rm_algebras_dual_asin`)

- **In plain words:** Gives the inverse sine of a number and its slope. Use it for a value between -1 and 1.
- **Call:** `int32_t rm_algebras_dual_asin(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | Dual number `[value, slope]`. | Exactly 2 finite numbers; give `x_len` as 2. |
| `x_len` | `size_t` | count | Number of entries in `x`. | Must be 2. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least 2. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: A dual number `[f(value), f'(value) * slope]`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); the value is outside -1 to 1 (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_asin(x, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 0.523598775598299 1.15470053837925
```

- **Method:** Uses the rule that the slope of the inverse sine is one over the square root of 1 minus the square.

### `dual_acos` (C: `rm_algebras_dual_acos`)

- **In plain words:** Gives the inverse cosine of a number and its slope. Use it for a value between -1 and 1.
- **Call:** `int32_t rm_algebras_dual_acos(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | Dual number `[value, slope]`. | Exactly 2 finite numbers; give `x_len` as 2. |
| `x_len` | `size_t` | count | Number of entries in `x`. | Must be 2. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least 2. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: A dual number `[f(value), f'(value) * slope]`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); the value is outside -1 to 1 (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_acos(x, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 1.0471975511966 -1.15470053837925
```

- **Method:** Uses the rule that the slope of the inverse cosine is minus one over the square root of 1 minus the square.

### `dual_asinh` (C: `rm_algebras_dual_asinh`)

- **In plain words:** Gives the inverse hyperbolic sine of a number and its slope.
- **Call:** `int32_t rm_algebras_dual_asinh(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | Dual number `[value, slope]`. | Exactly 2 finite numbers; give `x_len` as 2. |
| `x_len` | `size_t` | count | Number of entries in `x`. | Must be 2. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least 2. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: A dual number `[f(value), f'(value) * slope]`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_asinh(x, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 0.481211825059603 0.894427190999916
```

- **Method:** Uses the rule that the slope is one over the square root of the square plus 1.

### `dual_acosh` (C: `rm_algebras_dual_acosh`)

- **In plain words:** Gives the inverse hyperbolic cosine of a number and its slope. Use it for a value of 1 or more.
- **Call:** `int32_t rm_algebras_dual_acosh(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | Dual number `[value, slope]`. | Exactly 2 finite numbers; give `x_len` as 2. |
| `x_len` | `size_t` | count | Number of entries in `x`. | Must be 2. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least 2. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: A dual number `[f(value), f'(value) * slope]`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); the value is less than 1 (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double x[] = {2.0, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_acosh(x, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 1.31695789692482 0.577350269189626
```

- **Method:** Uses the rule that the slope is one over the square root of the square minus 1.

### `dual_atanh` (C: `rm_algebras_dual_atanh`)

- **In plain words:** Gives the inverse hyperbolic tangent of a number and its slope. Use it for a value between -1 and 1.
- **Call:** `int32_t rm_algebras_dual_atanh(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | Dual number `[value, slope]`. | Exactly 2 finite numbers; give `x_len` as 2. |
| `x_len` | `size_t` | count | Number of entries in `x`. | Must be 2. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least 2. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: A dual number `[f(value), f'(value) * slope]`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); the value is outside -1 to 1 (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_atanh(x, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 0.549306144334055 1.33333333333333
```

- **Method:** Uses the rule that the slope is one over 1 minus the square.

### `dual_exp_m1` (C: `rm_algebras_dual_exp_m1`)

- **In plain words:** Gives e to the power of a number, minus 1, and its slope. It is exact for a value close to 0.
- **Call:** `int32_t rm_algebras_dual_exp_m1(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | Dual number `[value, slope]`. | Exactly 2 finite numbers; give `x_len` as 2. |
| `x_len` | `size_t` | count | Number of entries in `x`. | Must be 2. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least 2. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: A dual number `[f(value), f'(value) * slope]`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); the result is too big (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double x[] = {0.5, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_exp_m1(x, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 0.648721270700128 1.64872127070013
```

- **Method:** Uses the rule that the slope is e to the power of the value.

### `dual_ln_1p` (C: `rm_algebras_dual_ln_1p`)

- **In plain words:** Gives the natural logarithm of 1 plus a number, and its slope. It is exact for a value close to 0. Use it for a value above -1.
- **Call:** `int32_t rm_algebras_dual_ln_1p(const double *x, size_t x_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | none | Dual number `[value, slope]`. | Exactly 2 finite numbers; give `x_len` as 2. |
| `x_len` | `size_t` | count | Number of entries in `x`. | Must be 2. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least 2. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: A dual number `[f(value), f'(value) * slope]`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); the value is -1 or less (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double x[] = {1.0, 1.0};
double out[2] = {0.0};
int32_t code = rm_algebras_dual_ln_1p(x, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 0.693147180559945 0.5
```

- **Method:** Uses the rule that the slope is one over 1 plus the value.

### `exp` (C: `rm_algebras_exp`)

- **In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.
- **Call:** `int32_t rm_algebras_exp(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `a_len` | `size_t` | count | Number of entries in `a`. | Must equal the element size `1 << sig_len`. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least the element size `1 << sig_len`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: The exponential, written into `out`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An input has the wrong length, or holds NaN or infinity, or `out` is too short (`RM_ALGEBRAS_INVALID_INPUT`); or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1};
const double a[] = {1.0, 2.0};
double out[2] = {0.0};
int32_t code = rm_algebras_exp(sig, 1, a, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 -1.13120438375681 2.47172667200482
```

- **Method:** Splits the element into its real and other parts and uses the series of each part.

### `ln` (C: `rm_algebras_ln`)

- **In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.
- **Call:** `int32_t rm_algebras_ln(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `a_len` | `size_t` | count | Number of entries in `a`. | Must equal the element size `1 << sig_len`. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least the element size `1 << sig_len`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: The logarithm, written into `out`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `a` has the wrong length or holds NaN or infinity, or `out` is too short (`RM_ALGEBRAS_INVALID_INPUT`); `a` is zero, a negative real number, or outside the set where the logarithm exists, or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1};
const double a[] = {3.0, 4.0};
double out[2] = {0.0};
int32_t code = rm_algebras_ln(sig, 1, a, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 1.6094379124341 0.927295218001612
```

- **Method:** Splits the element into its real and other parts and uses the log of the size and the angle.

### `powf` (C: `rm_algebras_powf`)

- **In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.
- **Call:** `int32_t rm_algebras_powf(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double p, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `a_len` | `size_t` | count | Number of entries in `a`. | Must equal the element size `1 << sig_len`. |
| `p` | `double` | none | The power. | Finite. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least the element size `1 << sig_len`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: `a` to the power `p`, written into `out`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `a` or `p` is invalid, or `out` is too short (`RM_ALGEBRAS_INVALID_INPUT`); `ln` fails for `a`, or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1};
const double a[] = {3.0, 4.0};
double out[2] = {0.0};
int32_t code = rm_algebras_powf(sig, 1, a, 2, 0.5, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 2 1
```

- **Method:** Computes `exp(p * ln(a))`.

### `sin` (C: `rm_algebras_sin`)

- **In plain words:** Gives the sine of an element. For a complex number it is the usual sine.
- **Call:** `int32_t rm_algebras_sin(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `a_len` | `size_t` | count | Number of entries in `a`. | Must equal the element size `1 << sig_len`. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least the element size `1 << sig_len`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: The sine, written into `out`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `a` has the wrong length or holds NaN or infinity, or `out` is too short (`RM_ALGEBRAS_INVALID_INPUT`); a number gets too big (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1};
const double a[] = {1.0, 2.0};
double out[2] = {0.0};
int32_t code = rm_algebras_sin(sig, 1, a, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 3.16577851321617 1.95960104142161
```

- **Method:** Sums the power series of the sine with the product of the algebra.

### `cos` (C: `rm_algebras_cos`)

- **In plain words:** Gives the cosine of an element. For a complex number it is the usual cosine.
- **Call:** `int32_t rm_algebras_cos(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `a_len` | `size_t` | count | Number of entries in `a`. | Must equal the element size `1 << sig_len`. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least the element size `1 << sig_len`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: The cosine, written into `out`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `a` has the wrong length or holds NaN or infinity, or `out` is too short (`RM_ALGEBRAS_INVALID_INPUT`); a number gets too big (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1};
const double a[] = {1.0, 2.0};
double out[2] = {0.0};
int32_t code = rm_algebras_cos(sig, 1, a, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 2.03272300701967 -3.0518977991518
```

- **Method:** Sums the power series of the cosine with the product of the algebra.

### `sinh` (C: `rm_algebras_sinh`)

- **In plain words:** Gives the hyperbolic sine of an element.
- **Call:** `int32_t rm_algebras_sinh(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `a_len` | `size_t` | count | Number of entries in `a`. | Must equal the element size `1 << sig_len`. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least the element size `1 << sig_len`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: The hyperbolic sine, written into `out`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `a` has the wrong length or holds NaN or infinity, or `out` is too short (`RM_ALGEBRAS_INVALID_INPUT`); a number gets too big (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1};
const double a[] = {1.0, 2.0};
double out[2] = {0.0};
int32_t code = rm_algebras_sinh(sig, 1, a, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 -0.489056259041294 1.40311925062204
```

- **Method:** Sums the power series of the hyperbolic sine with the product of the algebra.

### `cosh` (C: `rm_algebras_cosh`)

- **In plain words:** Gives the hyperbolic cosine of an element.
- **Call:** `int32_t rm_algebras_cosh(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `a_len` | `size_t` | count | Number of entries in `a`. | Must equal the element size `1 << sig_len`. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least the element size `1 << sig_len`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: The hyperbolic cosine, written into `out`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `a` has the wrong length or holds NaN or infinity, or `out` is too short (`RM_ALGEBRAS_INVALID_INPUT`); a number gets too big (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1};
const double a[] = {1.0, 2.0};
double out[2] = {0.0};
int32_t code = rm_algebras_cosh(sig, 1, a, 2, out, 2, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 -0.64214812471552 1.06860742138278
```

- **Method:** Sums the power series of the hyperbolic cosine with the product of the algebra.

### `left_mul_matrix` (C: `rm_algebras_left_mul_matrix`)

- **In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.
- **Call:** `int32_t rm_algebras_left_mul_matrix(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `a_len` | `size_t` | count | Number of entries in `a`. | Must equal the element size `1 << sig_len`. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least `dim * dim`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: The matrix in row order, written into `out`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `a` has the wrong length or holds NaN or infinity, or `out` is too short (`RM_ALGEBRAS_INVALID_INPUT`); a number gets too big for the type (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1};
const double a[] = {3.0, 4.0};
double out[4] = {0.0};
int32_t code = rm_algebras_left_mul_matrix(sig, 1, a, 2, out, 4, NULL);
(void)printf("code=%d %.15g %.15g %.15g %.15g\n", (int)code, out[0], out[1], out[2], out[3]);
```

```text
code=0 3 -4 4 3
```

- **Method:** Fills each column with the product of `a` and one basic block.

### `right_mul_matrix` (C: `rm_algebras_right_mul_matrix`)

- **In plain words:** Gives the matrix that multiplies by `a` on the right.
- **Call:** `int32_t rm_algebras_right_mul_matrix(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `a_len` | `size_t` | count | Number of entries in `a`. | Must equal the element size `1 << sig_len`. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `out_len` | `size_t` | count | Room in `out`. | At least `dim * dim`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: The matrix in row order, written into `out`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `a` has the wrong length or holds NaN or infinity, or `out` is too short (`RM_ALGEBRAS_INVALID_INPUT`); a number gets too big for the type (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1};
const double a[] = {3.0, 4.0};
double out[4] = {0.0};
int32_t code = rm_algebras_right_mul_matrix(sig, 1, a, 2, out, 4, NULL);
(void)printf("code=%d %.15g %.15g %.15g %.15g\n", (int)code, out[0], out[1], out[2], out[3]);
```

```text
code=0 3 -4 4 3
```

- **Method:** Fills each column with the product of one basic block and `a`.

### `cross7` (C: `rm_algebras_cross7`)

- **In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.
- **Call:** `int32_t rm_algebras_cross7(const double *u, const double *v, double *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `const double *` | none | Vector of 7 numbers. | Exactly 7 finite numbers; no length argument. |
| `v` | `const double *` | none | Vector of 7 numbers. | Exactly 7 finite numbers; no length argument. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: Seven numbers, the cross product.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `u` or `v` holds NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); a product or sum gets too big for the type (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double u[] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
const double v[] = {0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0};
double out[7] = {0.0};
int32_t code = rm_algebras_cross7(u, v, out, NULL);
(void)printf("code=%d %.15g %.15g %.15g %.15g %.15g %.15g %.15g\n", (int)code, out[0], out[1], out[2], out[3], out[4], out[5], out[6]);
```

```text
code=0 0 0 1 0 0 0 0
```

- **Method:** Takes the imaginary part of the octonion product of `(0, u)` and `(0, v)`.

### `two_term_zero_divisors` (C: `rm_algebras_two_term_zero_divisors`)

- **In plain words:** Lists the pairs of simple elements that multiply to zero in an algebra. Such pairs show where division fails.
- **Call:** `int32_t rm_algebras_two_term_zero_divisors(const int8_t *sig, size_t sig_len, int8_t (*out)[6], size_t out_len, size_t *out_count, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `out_len` | `size_t` | count | Room in `out`. | Entry count of `out` (the total in `out_count` may be larger). |
| `out_count` | `size_t *` | see Result | Output, owned by the caller. | Not NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: Entries `[i, j, s, k, l, t]` written into `out`, each for the pair `(e_i + s e_j, e_k + t e_l)`. `out_count` gets the total number, even when `out` is too short.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). The signature is invalid (`RM_ALGEBRAS_INVALID_INPUT`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1, -1, -1, -1};
int8_t out[4][6] = {{0}};
size_t count = 0;
int32_t code = rm_algebras_two_term_zero_divisors(sig, 4, out, 4, &count, NULL);
(void)printf("code=%d count=%zu first=%d %d %d %d %d %d\n", (int)code, count, (int)out[0][0], (int)out[0][1], (int)out[0][2], (int)out[0][3], (int)out[0][4], (int)out[0][5]);
```

```text
code=0 count=336 first=1 10 1 4 15 -1
```

- **Method:** Tests each pair of two-term elements with the product and keeps those that give zero.

### `is_zero_divisor_pair` (C: `rm_algebras_is_zero_divisor_pair`)

- **In plain words:** Tells you whether two non-zero elements multiply to zero. You use it to find where division fails.
- **Call:** `int32_t rm_algebras_is_zero_divisor_pair(const int8_t *sig, size_t sig_len, const double *a, size_t a_len, const double *b, size_t b_len, int32_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `a` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `a_len` | `size_t` | count | Number of entries in `a`. | Must equal the element size `1 << sig_len`. |
| `b` | `const double *` | none | Element: its parts, real part first. | Exactly `1 << sig_len` finite numbers. |
| `b_len` | `size_t` | count | Number of entries in `b`. | Must equal the element size `1 << sig_len`. |
| `out` | `int32_t *` | see Result | Output, owned by the caller. | Not NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: `1` when the product is zero and both elements are not zero, else `0`, written into `out`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). An element has the wrong length or holds NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); a number gets too big (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {1};
const double a[] = {1.0, 1.0};
const double b[] = {1.0, -1.0};
int32_t out = 0;
int32_t code = rm_algebras_is_zero_divisor_pair(sig, 1, a, 2, b, 2, &out, NULL);
(void)printf("code=%d %d\n", (int)code, (int)out);
```

```text
code=0 1
```

- **Method:** Multiplies the elements and tests the result for zero.

### `is_commutative` (C: `rm_algebras_is_commutative`)

- **In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.
- **Call:** `int32_t rm_algebras_is_commutative(const int8_t *sig, size_t sig_len, int32_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `out` | `int32_t *` | see Result | Output, owned by the caller. | Not NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: `true` or `false`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). It never fails. A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1, -1};
int32_t out = 0;
int32_t code = rm_algebras_is_commutative(sig, 2, &out, NULL);
(void)printf("code=%d %d\n", (int)code, (int)out);
```

```text
code=0 0
```

- **Method:** Checks every pair of basic blocks.

### `is_associative` (C: `rm_algebras_is_associative`)

- **In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.
- **Call:** `int32_t rm_algebras_is_associative(const int8_t *sig, size_t sig_len, int32_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `out` | `int32_t *` | see Result | Output, owned by the caller. | Not NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: `true` or `false`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). It never fails. A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1, -1};
int32_t out = 0;
int32_t code = rm_algebras_is_associative(sig, 2, &out, NULL);
(void)printf("code=%d %d\n", (int)code, (int)out);
```

```text
code=0 1
```

- **Method:** Checks every triple of basic blocks.

### `is_alternative` (C: `rm_algebras_is_alternative`)

- **In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.
- **Call:** `int32_t rm_algebras_is_alternative(const int8_t *sig, size_t sig_len, int32_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `out` | `int32_t *` | see Result | Output, owned by the caller. | Not NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: `true` or `false`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). It never fails. A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1, -1};
int32_t out = 0;
int32_t code = rm_algebras_is_alternative(sig, 2, &out, NULL);
(void)printf("code=%d %d\n", (int)code, (int)out);
```

```text
code=0 1
```

- **Method:** Checks the alternative law on the basic blocks.

### `is_flexible` (C: `rm_algebras_is_flexible`)

- **In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.
- **Call:** `int32_t rm_algebras_is_flexible(const int8_t *sig, size_t sig_len, int32_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `out` | `int32_t *` | see Result | Output, owned by the caller. | Not NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: `true` or `false`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). It never fails. A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1, -1};
int32_t out = 0;
int32_t code = rm_algebras_is_flexible(sig, 2, &out, NULL);
(void)printf("code=%d %d\n", (int)code, (int)out);
```

```text
code=0 1
```

- **Method:** Checks the flexible law on the basic blocks.

### `is_composition` (C: `rm_algebras_is_composition`)

- **In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.
- **Call:** `int32_t rm_algebras_is_composition(const int8_t *sig, size_t sig_len, int32_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling. | Each entry is -1, 0 or 1. Not NULL, even when `sig_len` is 0. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. | 0 to 6. The element size is `1 << sig_len`. |
| `out` | `int32_t *` | see Result | Output, owned by the caller. | Not NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: `true` or `false`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). It never fails. A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const int8_t sig[] = {-1, -1};
int32_t out = 0;
int32_t code = rm_algebras_is_composition(sig, 2, &out, NULL);
(void)printf("code=%d %d\n", (int)code, (int)out);
```

```text
code=0 1
```

- **Method:** Checks the composition law on the basic blocks.

### `split_polar` (C: `rm_algebras_split_polar`)

- **In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.
- **Call:** `int32_t rm_algebras_split_polar(const double *z, double *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `const double *` | none | Split-complex number `[z0, z1]`. | Exactly 2 finite numbers; no length argument. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: `[rho, phi]`: the radius (same unit as `z`) and the rapidity (no unit; not an ordinary angle).
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `z` holds NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); `z0 <= |z1|`, or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double z[] = {5.0, 3.0};
double out[2] = {0.0};
int32_t code = rm_algebras_split_polar(z, out, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 4 0.693147180559945
```

- **Method:** `rho` is the square root of `z0^2 - z1^2`, and `phi` is the inverse hyperbolic tangent of `z1 / z0`.

### `to_null_basis` (C: `rm_algebras_to_null_basis`)

- **In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.
- **Call:** `int32_t rm_algebras_to_null_basis(const double *z, double *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `const double *` | none | Split-complex number `[z0, z1]`. | Exactly 2 finite numbers; no length argument. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: `[z0 + z1, z0 - z1]`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `z` holds NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); a sum gets too big for the type (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double z[] = {5.0, 3.0};
double out[2] = {0.0};
int32_t code = rm_algebras_to_null_basis(z, out, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 8 2
```

- **Method:** Adds and subtracts the two parts.

### `from_null_basis` (C: `rm_algebras_from_null_basis`)

- **In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.
- **Call:** `int32_t rm_algebras_from_null_basis(const double *p, double *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `const double *` | none | The power. | Finite. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: `[(p0 + p1)/2, (p0 - p1)/2]`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `p` holds NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double p[] = {8.0, 2.0};
double out[2] = {0.0};
int32_t code = rm_algebras_from_null_basis(p, out, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 5 3
```

- **Method:** Adds and subtracts the two parts, then halves them.

### `split_sqrt` (C: `rm_algebras_split_sqrt`)

- **In plain words:** Gives the square root of a split-complex number. Not every split-complex number has one.
- **Call:** `int32_t rm_algebras_split_sqrt(const double *z, double *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `const double *` | none | Split-complex number `[z0, z1]`. | Exactly 2 finite numbers; no length argument. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: The square root as `[w0, w1]`, written into `out`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `z` holds NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); the number has no real square root, or a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double z[] = {5.0, 3.0};
double out[2] = {0.0};
int32_t code = rm_algebras_split_sqrt(z, out, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 2.12132034355964 0.707106781186547
```

- **Method:** Uses the null basis, where the square root acts on each part separately.

### `split_sin` (C: `rm_algebras_split_sin`)

- **In plain words:** Gives the sine of a split-complex number.
- **Call:** `int32_t rm_algebras_split_sin(const double *z, double *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `const double *` | none | Split-complex number `[z0, z1]`. | Exactly 2 finite numbers; no length argument. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: The sine as `[w0, w1]`, written into `out`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `z` holds NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double z[] = {5.0, 3.0};
double out[2] = {0.0};
int32_t code = rm_algebras_split_sin(z, out, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 0.949327836724532 0.04003040989885
```

- **Method:** Uses the null basis, where the sine acts on each part separately.

### `split_cos` (C: `rm_algebras_split_cos`)

- **In plain words:** Gives the cosine of a split-complex number.
- **Call:** `int32_t rm_algebras_split_cos(const double *z, double *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `const double *` | none | Split-complex number `[z0, z1]`. | Exactly 2 finite numbers; no length argument. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: The cosine as `[w0, w1]`, written into `out`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `z` holds NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double z[] = {5.0, 3.0};
double out[2] = {0.0};
int32_t code = rm_algebras_split_cos(z, out, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 -0.280823435177878 0.135323401369264
```

- **Method:** Uses the null basis, where the cosine acts on each part separately.

### `split_quaternion_to_matrix` (C: `rm_algebras_split_quaternion_to_matrix`)

- **In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.
- **Call:** `int32_t rm_algebras_split_quaternion_to_matrix(const double *q, double *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `const double *` | none | Split quaternion, 4 parts. | Exactly 4 finite numbers; no length argument. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: Four numbers, the matrix in row order.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `q` holds NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); a sum or difference gets too big for the type (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double q[] = {1.0, 2.0, 3.0, 4.0};
double out[4] = {0.0};
int32_t code = rm_algebras_split_quaternion_to_matrix(q, out, NULL);
(void)printf("code=%d %.15g %.15g %.15g %.15g\n", (int)code, out[0], out[1], out[2], out[3]);
```

```text
code=0 5 5 1 -3
```

- **Method:** Puts sums and differences of the four parts in the matrix cells.

### `split_quaternion_from_matrix` (C: `rm_algebras_split_quaternion_from_matrix`)

- **In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.
- **Call:** `int32_t rm_algebras_split_quaternion_from_matrix(const double *m, double *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `const double *` | none | A 2 by 2 matrix in row order, 4 numbers. | Exactly 4 finite numbers; no length argument. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: The four parts of the split quaternion.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `m` holds NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); a step gives no finite number (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double m[] = {1.0, 2.0, 3.0, 4.0};
double out[4] = {0.0};
int32_t code = rm_algebras_split_quaternion_from_matrix(m, out, NULL);
(void)printf("code=%d %.15g %.15g %.15g %.15g\n", (int)code, out[0], out[1], out[2], out[3]);
```

```text
code=0 2.5 -0.5 2.5 -1.5
```

- **Method:** Adds and subtracts matrix cells and halves them.

### `split_from_polar` (C: `rm_algebras_split_from_polar`)

- **In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.
- **Call:** `int32_t rm_algebras_split_from_polar(double rho, double phi, double *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `double` | same as the result | Radius. | Finite, 0 or more. |
| `phi` | `double` | none | Rapidity (a boost size; not an ordinary angle). | Finite. |
| `out` | `double *` | see Result | Output, owned by the caller. | Not NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: `[rho*cosh(phi), rho*sinh(phi)]`.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `rho` is negative, or `rho` or `phi` is NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); `phi` is so large that the result overflows (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
double out[2] = {0.0};
int32_t code = rm_algebras_split_from_polar(5.0, 0.5, out, NULL);
(void)printf("code=%d %.15g %.15g\n", (int)code, out[0], out[1]);
```

```text
code=0 5.6381298260319 2.60547652746874
```

- **Method:** Multiplies the radius by the hyperbolic cosine and sine of the rapidity.

### `split_quaternion_kind` (C: `rm_algebras_split_quaternion_kind`)

- **In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.
- **Call:** `int32_t rm_algebras_split_quaternion_kind(const double *q, int8_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `const double *` | none | Split quaternion, 4 parts. | Exactly 4 finite numbers; no length argument. |
| `out` | `int8_t *` | see Result | Output, owned by the caller. | Not NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. | May be NULL. |

- **Result:** Return value: `int32_t` status code, 0 for success. Output: 1, 0 or -1.
- **Errors:** Each failure gives a non-zero code with a kind and an argument position (see Errors). `q` holds NaN or infinity (`RM_ALGEBRAS_INVALID_INPUT`); a square or a subtraction gets too big for the type (`RM_ALGEBRAS_NO_VALUE`). A required pointer that is NULL gives `RM_ALGEBRAS_NULL_POINTER`. Correct the input that the cause names and call again.
- **Example:** a short call and its printed result. A test runs this block and compares the output.

<!-- example -->
```c
const double q[] = {1.0, 2.0, 3.0, 4.0};
int8_t out = 0;
int32_t code = rm_algebras_split_quaternion_kind(q, &out, NULL);
(void)printf("code=%d %d\n", (int)code, (int)out);
```

```text
code=0 -1
```

- **Method:** Takes the sign of `q1^2 - q2^2 - q3^2`.

## Integral numbers, zero divisors and octonion symmetries

These functions take and give elements in caller arrays. An integral element is `int64_t` with doubled coordinates (the value 1/2 is stored as 1). A matrix is 64 values, row by row. A flag is `int32_t` 0 or 1. A function that needs a work area has a function that gives its length. Every function takes `RmAlgebrasErrorDetail *detail` last.

Errors: an input that is not valid gives `RM_ALGEBRAS_INVALID_INPUT` (for example a bad `order`, a short array, a value that is not finite or an element that is not a member); a result that does not exist or an overflow gives `RM_ALGEBRAS_NO_VALUE`; a NULL pointer gives `RM_ALGEBRAS_NULL_POINTER`. Each code carries the argument position.

### `is_hurwitz` (C: `rm_algebras_is_hurwitz`)

- **In plain words:** Tells you whether a quaternion is a Hurwitz quaternion (all coordinates whole, or all halves).
- **Call:** `int32_t rm_algebras_is_hurwitz(const int64_t *x, int32_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `x` | `const int64_t *` | none | Element to test (4 or 8 `int64_t`, doubled coordinates: the value 1/2 is stored as 1). |
| `out` | `int32_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. `1` or `0` in `out`.

### `is_integral_octonion` (C: `rm_algebras_is_integral_octonion`)

- **In plain words:** Tells you whether an octonion belongs to the integral order of that number.
- **Call:** `int32_t rm_algebras_is_integral_octonion(size_t order, const int64_t *x, int32_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `order` | `size_t` | none | Maximal order of the octonions, 1 to 7. |
| `x` | `const int64_t *` | none | Element to test (4 or 8 `int64_t`, doubled coordinates: the value 1/2 is stored as 1). |
| `out` | `int32_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. `1` or `0` in `out`.

### `hurwitz_mul` (C: `rm_algebras_hurwitz_mul`)

- **In plain words:** Multiplies two Hurwitz quaternions.
- **Call:** `int32_t rm_algebras_hurwitz_mul(const int64_t *a, const int64_t *b, int64_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `a` | `const int64_t *` | none | First element (see the function for its type and length). |
| `b` | `const int64_t *` | none | Second element (same type and length as `a`). |
| `out` | `int64_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. The product (4 `int64_t`, doubled) in `out`.

### `hurwitz_norm` (C: `rm_algebras_hurwitz_norm`)

- **In plain words:** Gives the norm of a Hurwitz quaternion.
- **Call:** `int32_t rm_algebras_hurwitz_norm(const int64_t *a, int64_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `a` | `const int64_t *` | none | First element (see the function for its type and length). |
| `out` | `int64_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. The norm in `out`.

### `integral_octonion_mul` (C: `rm_algebras_integral_octonion_mul`)

- **In plain words:** Multiplies two integral octonions.
- **Call:** `int32_t rm_algebras_integral_octonion_mul(size_t order, const int64_t *a, const int64_t *b, int64_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `order` | `size_t` | none | Maximal order of the octonions, 1 to 7. |
| `a` | `const int64_t *` | none | First element (see the function for its type and length). |
| `b` | `const int64_t *` | none | Second element (same type and length as `a`). |
| `out` | `int64_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. The product (8 `int64_t`, doubled) in `out`.

### `octonion_norm` (C: `rm_algebras_octonion_norm`)

- **In plain words:** Gives the norm of an integral octonion.
- **Call:** `int32_t rm_algebras_octonion_norm(size_t order, const int64_t *a, int64_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `order` | `size_t` | none | Maximal order of the octonions, 1 to 7. |
| `a` | `const int64_t *` | none | First element (see the function for its type and length). |
| `out` | `int64_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. The norm in `out`.

### `hurwitz_count` (C: `rm_algebras_hurwitz_count`)

- **In plain words:** Counts the Hurwitz quaternions of a norm.
- **Call:** `int32_t rm_algebras_hurwitz_count(uint64_t n, uint64_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `n` | `uint64_t` | none | Norm to count or list. |
| `out` | `uint64_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. The count in `out`.

### `octonion_count` (C: `rm_algebras_octonion_count`)

- **In plain words:** Counts the integral octonions of a norm.
- **Call:** `int32_t rm_algebras_octonion_count(uint64_t n, uint64_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `n` | `uint64_t` | none | Norm to count or list. |
| `out` | `uint64_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. The count in `out`.

### `hurwitz_for_each` (C: `rm_algebras_hurwitz_for_each`)

- **In plain words:** Calls your function for each Hurwitz quaternion of a norm.
- **Call:** `int32_t rm_algebras_hurwitz_for_each(uint64_t n, RmAlgebrasElementCallback callback, void *ctx, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `n` | `uint64_t` | none | Norm to count or list. |
| `callback` | `RmAlgebrasElementCallback` | none | Function called once for each element: `void f(const int64_t *element, void *ctx)`. Not NULL. |
| `ctx` | `void *` | none | Pointer that goes to the callback unchanged. May be NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. No output; the callback gets each element.

### `octonion_for_each` (C: `rm_algebras_octonion_for_each`)

- **In plain words:** Calls your function for each integral octonion of a norm.
- **Call:** `int32_t rm_algebras_octonion_for_each(size_t order, uint64_t n, RmAlgebrasElementCallback callback, void *ctx, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `order` | `size_t` | none | Maximal order of the octonions, 1 to 7. |
| `n` | `uint64_t` | none | Norm to count or list. |
| `callback` | `RmAlgebrasElementCallback` | none | Function called once for each element: `void f(const int64_t *element, void *ctx)`. Not NULL. |
| `ctx` | `void *` | none | Pointer that goes to the callback unchanged. May be NULL. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. No output; the callback gets each element.

### `hurwitz_unit` (C: `rm_algebras_hurwitz_unit`)

- **In plain words:** Gives one of the 24 units of the Hurwitz quaternions.
- **Call:** `int32_t rm_algebras_hurwitz_unit(size_t index, int64_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `index` | `size_t` | none | Number of the unit. |
| `out` | `int64_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. The unit (4 `int64_t`) in `out`.

### `octonion_unit` (C: `rm_algebras_octonion_unit`)

- **In plain words:** Gives one unit of the integral octonions.
- **Call:** `int32_t rm_algebras_octonion_unit(size_t order, size_t index, int64_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `order` | `size_t` | none | Maximal order of the octonions, 1 to 7. |
| `index` | `size_t` | none | Number of the unit. |
| `out` | `int64_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. The unit (8 `int64_t`) in `out`.

### `hurwitz_nearest` (C: `rm_algebras_hurwitz_nearest`)

- **In plain words:** Gives the Hurwitz quaternion nearest to a point.
- **Call:** `int32_t rm_algebras_hurwitz_nearest(const double *p, int64_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `p` | `const double *` | none | Point (4 or 8 `double`, plain coordinates). |
| `out` | `int64_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. The element (4 `int64_t`) in `out`.

### `hurwitz_nearest_exact` (C: `rm_algebras_hurwitz_nearest_exact`)

- **In plain words:** Gives the Hurwitz quaternion nearest to a point of exact fractions.
- **Call:** `int32_t rm_algebras_hurwitz_nearest_exact(const int64_t *num, const int64_t *den, int64_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `num` | `const int64_t *` | none | Numerators of the point, one `int64_t` for each coordinate. |
| `den` | `const int64_t *` | none | Denominators of the point, one `int64_t` for each coordinate; not 0. |
| `out` | `int64_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. The element (4 `int64_t`) in `out`.

### `octonion_nearest` (C: `rm_algebras_octonion_nearest`)

- **In plain words:** Gives the integral octonion nearest to a point.
- **Call:** `int32_t rm_algebras_octonion_nearest(size_t order, const double *p, int64_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `order` | `size_t` | none | Maximal order of the octonions, 1 to 7. |
| `p` | `const double *` | none | Point (4 or 8 `double`, plain coordinates). |
| `out` | `int64_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. The element (8 `int64_t`) in `out`.

### `octonion_nearest_exact` (C: `rm_algebras_octonion_nearest_exact`)

- **In plain words:** Gives the integral octonion nearest to a point of exact fractions.
- **Call:** `int32_t rm_algebras_octonion_nearest_exact(size_t order, const int64_t *num, const int64_t *den, int64_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `order` | `size_t` | none | Maximal order of the octonions, 1 to 7. |
| `num` | `const int64_t *` | none | Numerators of the point, one `int64_t` for each coordinate. |
| `den` | `const int64_t *` | none | Denominators of the point, one `int64_t` for each coordinate; not 0. |
| `out` | `int64_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. The element (8 `int64_t`) in `out`.

### `hurwitz_div_rem_right` (C: `rm_algebras_hurwitz_div_rem_right`)

- **In plain words:** Divides with remainder: `a = q b + r`.
- **Call:** `int32_t rm_algebras_hurwitz_div_rem_right(const int64_t *a, const int64_t *b, int64_t *quotient, int64_t *remainder, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `a` | `const int64_t *` | none | First element (see the function for its type and length). |
| `b` | `const int64_t *` | none | Second element (same type and length as `a`). |
| `quotient` | `int64_t *` | none | Output: quotient `q`, same length as `a`. |
| `remainder` | `int64_t *` | none | Output: remainder `r`, same length as `a`, with `2 norm(r) <= norm(b)`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. `q` and `r` (4 `int64_t` each).

### `hurwitz_div_rem_left` (C: `rm_algebras_hurwitz_div_rem_left`)

- **In plain words:** Divides with remainder: `a = b q + r`.
- **Call:** `int32_t rm_algebras_hurwitz_div_rem_left(const int64_t *a, const int64_t *b, int64_t *quotient, int64_t *remainder, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `a` | `const int64_t *` | none | First element (see the function for its type and length). |
| `b` | `const int64_t *` | none | Second element (same type and length as `a`). |
| `quotient` | `int64_t *` | none | Output: quotient `q`, same length as `a`. |
| `remainder` | `int64_t *` | none | Output: remainder `r`, same length as `a`, with `2 norm(r) <= norm(b)`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. `q` and `r` (4 `int64_t` each).

### `octonion_div_rem_right` (C: `rm_algebras_octonion_div_rem_right`)

- **In plain words:** Divides integral octonions with remainder: `a = q b + r`.
- **Call:** `int32_t rm_algebras_octonion_div_rem_right(size_t order, const int64_t *a, const int64_t *b, int64_t *quotient, int64_t *remainder, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `order` | `size_t` | none | Maximal order of the octonions, 1 to 7. |
| `a` | `const int64_t *` | none | First element (see the function for its type and length). |
| `b` | `const int64_t *` | none | Second element (same type and length as `a`). |
| `quotient` | `int64_t *` | none | Output: quotient `q`, same length as `a`. |
| `remainder` | `int64_t *` | none | Output: remainder `r`, same length as `a`, with `2 norm(r) <= norm(b)`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. `q` and `r` (8 `int64_t` each).

### `octonion_div_rem_left` (C: `rm_algebras_octonion_div_rem_left`)

- **In plain words:** Divides integral octonions with remainder: `a = b q + r`.
- **Call:** `int32_t rm_algebras_octonion_div_rem_left(size_t order, const int64_t *a, const int64_t *b, int64_t *quotient, int64_t *remainder, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `order` | `size_t` | none | Maximal order of the octonions, 1 to 7. |
| `a` | `const int64_t *` | none | First element (see the function for its type and length). |
| `b` | `const int64_t *` | none | Second element (same type and length as `a`). |
| `quotient` | `int64_t *` | none | Output: quotient `q`, same length as `a`. |
| `remainder` | `int64_t *` | none | Output: remainder `r`, same length as `a`, with `2 norm(r) <= norm(b)`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. `q` and `r` (8 `int64_t` each).

### `zero_divisor_work_len` (C: `rm_algebras_zero_divisor_work_len`)

- **In plain words:** Gives the length of the work area that the zero divisor functions need.
- **Call:** `int32_t rm_algebras_zero_divisor_work_len(size_t levels, size_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `levels` | `size_t` | count | Number of doublings: 1 to 6 (dimension 2 to 64). |
| `out` | `size_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. `4^levels` in `out`.

### `is_zero_divisor_in` (C: `rm_algebras_is_zero_divisor_in`)

- **In plain words:** Tells you exactly whether an element is a zero divisor of one side, in dimension up to 64.
- **Call:** `int32_t rm_algebras_is_zero_divisor_in(const int8_t *sig, size_t sig_len, int32_t side_code, const int64_t *v, size_t v_len, int64_t *work, size_t work_len, int32_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling, each -1, 0 or 1. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. |
| `side_code` | `int32_t` | none | 0 for the left side (`v w = 0`), 1 for the right side (`w v = 0`). |
| `v` | `const int64_t *` | none | The element to test (its length is `1 << sig_len`, or 16 for the angle functions). |
| `v_len` | `size_t` | count | Number of entries in `v`. |
| `work` | `int64_t *` | none | Work area of the caller. Its content is lost. |
| `work_len` | `size_t` | count | Number of entries in `work`: at least the result of `rm_algebras_zero_divisor_work_len` (4 to the power `sig_len`). |
| `out` | `int32_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. `1` or `0` in `out`.

### `is_zero_divisor_float_in` (C: `rm_algebras_is_zero_divisor_float_in`)

- **In plain words:** Tests with floating point numbers whether an element is a zero divisor.
- **Call:** `int32_t rm_algebras_is_zero_divisor_float_in(const int8_t *sig, size_t sig_len, int32_t side_code, const double *v, size_t v_len, double *work, size_t work_len, int32_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling, each -1, 0 or 1. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. |
| `side_code` | `int32_t` | none | 0 for the left side (`v w = 0`), 1 for the right side (`w v = 0`). |
| `v` | `const double *` | none | The element to test (its length is `1 << sig_len`, or 16 for the angle functions). |
| `v_len` | `size_t` | count | Number of entries in `v`. |
| `work` | `double *` | none | Work area of the caller. Its content is lost. |
| `work_len` | `size_t` | count | Number of entries in `work`: at least the result of `rm_algebras_zero_divisor_work_len` (4 to the power `sig_len`). |
| `out` | `int32_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. `1` (yes), `0` (no) or `2` (unknown) in `out`.

### `annihilator_in` (C: `rm_algebras_annihilator_in`)

- **In plain words:** Gives an exact basis of the elements that `v` multiplies to zero.
- **Call:** `int32_t rm_algebras_annihilator_in(const int8_t *sig, size_t sig_len, int32_t side_code, const int64_t *v, size_t v_len, int64_t *work, size_t work_len, int64_t *out, size_t out_len, size_t *out_count, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling, each -1, 0 or 1. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. |
| `side_code` | `int32_t` | none | 0 for the left side (`v w = 0`), 1 for the right side (`w v = 0`). |
| `v` | `const int64_t *` | none | The element to test (its length is `1 << sig_len`, or 16 for the angle functions). |
| `v_len` | `size_t` | count | Number of entries in `v`. |
| `work` | `int64_t *` | none | Work area of the caller. Its content is lost. |
| `work_len` | `size_t` | count | Number of entries in `work`: at least the result of `rm_algebras_zero_divisor_work_len` (4 to the power `sig_len`). |
| `out` | `int64_t *` | see Result | Output, owned by the caller. |
| `out_len` | `size_t` | count | Number of entries the caller owns in `out`. |
| `out_count` | `size_t *` | count | Output: number of results written (or counted, when `out` is too short). |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. `out_count` vectors, each of length `1 << sig_len`, one after the other in `out`.

### `annihilator_float_in` (C: `rm_algebras_annihilator_float_in`)

- **In plain words:** Gives a basis, in floating point numbers, of the elements that `v` multiplies to zero.
- **Call:** `int32_t rm_algebras_annihilator_float_in(const int8_t *sig, size_t sig_len, int32_t side_code, const double *v, size_t v_len, double *work, size_t work_len, double *out, size_t out_len, size_t *out_count, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `sig` | `const int8_t *` | none | The algebra: one gamma for each doubling, each -1, 0 or 1. |
| `sig_len` | `size_t` | count | Number of entries in `sig`. |
| `side_code` | `int32_t` | none | 0 for the left side (`v w = 0`), 1 for the right side (`w v = 0`). |
| `v` | `const double *` | none | The element to test (its length is `1 << sig_len`, or 16 for the angle functions). |
| `v_len` | `size_t` | count | Number of entries in `v`. |
| `work` | `double *` | none | Work area of the caller. Its content is lost. |
| `work_len` | `size_t` | count | Number of entries in `work`: at least the result of `rm_algebras_zero_divisor_work_len` (4 to the power `sig_len`). |
| `out` | `double *` | see Result | Output, owned by the caller. |
| `out_len` | `size_t` | count | Number of entries the caller owns in `out`. |
| `out_count` | `size_t *` | count | Output: number of results written (or counted, when `out` is too short). |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. `out_count` vectors, each of length `1 << sig_len`, one after the other in `out`.

### `two_term_zero_divisor_count` (C: `rm_algebras_two_term_zero_divisor_count`)

- **In plain words:** Counts the zero divisors with two terms in dimension 2^levels.
- **Call:** `int32_t rm_algebras_two_term_zero_divisor_count(size_t levels, size_t *out_elements, size_t *out_planes, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `levels` | `size_t` | count | Number of doublings: 1 to 6 (dimension 2 to 64). |
| `out_elements` | `size_t *` | count | Output: number of elements. |
| `out_planes` | `size_t *` | count | Output: number of planes. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. Elements and planes (16: 84 and 42; 32: 588 and 294; 64: 3036 and 1518).

### `two_term_zero_divisor_planes` (C: `rm_algebras_two_term_zero_divisor_planes`)

- **In plain words:** Lists the planes `[i, j]` that hold a zero divisor with two terms.
- **Call:** `int32_t rm_algebras_two_term_zero_divisor_planes(size_t levels, uint8_t *out, size_t out_len, size_t *out_count, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `levels` | `size_t` | count | Number of doublings: 1 to 6 (dimension 2 to 64). |
| `out` | `uint8_t *` | see Result | Output, owned by the caller. |
| `out_len` | `size_t` | count | Number of entries the caller owns in `out`. |
| `out_count` | `size_t *` | count | Output: number of results written (or counted, when `out` is too short). |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. Pairs of `uint8_t` in `out`; `out_count` is the total, also when `out` is too short.

### `annihilator_angles` (C: `rm_algebras_annihilator_angles`)

- **In plain words:** Gives the 4 angles between the annihilators of two zero divisors of dimension 16.
- **Call:** `int32_t rm_algebras_annihilator_angles(const double *v, size_t v_len, const double *u, size_t u_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `v` | `const double *` | none | The element to test (its length is `1 << sig_len`, or 16 for the angle functions). |
| `v_len` | `size_t` | count | Number of entries in `v`. |
| `u` | `const double *` | none | Second element or triple (see the function). |
| `u_len` | `size_t` | count | Number of entries in `u`. |
| `out` | `double *` | see Result | Output, owned by the caller. |
| `out_len` | `size_t` | count | Number of entries the caller owns in `out`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. 4 angles in radians in `out`.

### `zero_divisor_from_octonions` (C: `rm_algebras_zero_divisor_from_octonions`)

- **In plain words:** Builds a zero divisor of dimension 16 from two orthonormal imaginary octonions.
- **Call:** `int32_t rm_algebras_zero_divisor_from_octonions(const double *a, size_t a_len, const double *b, size_t b_len, double *out, size_t out_len, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `a` | `const double *` | none | First element (see the function for its type and length). |
| `a_len` | `size_t` | count | Number of entries in `a`. |
| `b` | `const double *` | none | Second element (same type and length as `a`). |
| `b_len` | `size_t` | count | Number of entries in `b`. |
| `out` | `double *` | see Result | Output, owned by the caller. |
| `out_len` | `size_t` | count | Number of entries the caller owns in `out`. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. 16 `double` in `out`.

### `derivation_matrix` (C: `rm_algebras_derivation_matrix`)

- **In plain words:** Gives the derivation `D(a, b)` of the octonions.
- **Call:** `int32_t rm_algebras_derivation_matrix(const double *a, const double *b, double *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `a` | `const double *` | none | First element (see the function for its type and length). |
| `b` | `const double *` | none | Second element (same type and length as `a`). |
| `out` | `double *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. 64 values in `out`.

### `is_derivation` (C: `rm_algebras_is_derivation`)

- **In plain words:** Tells you whether a matrix is a derivation of the octonions.
- **Call:** `int32_t rm_algebras_is_derivation(const double *m, int32_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `m` | `const double *` | none | Matrix, 64 values, row by row (`m[i * 8 + j]`). |
| `out` | `int32_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. `1` or `0` in `out`.

### `is_automorphism` (C: `rm_algebras_is_automorphism`)

- **In plain words:** Tells you whether a matrix is an automorphism of the octonions.
- **Call:** `int32_t rm_algebras_is_automorphism(const double *m, int32_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `m` | `const double *` | none | Matrix, 64 values, row by row (`m[i * 8 + j]`). |
| `out` | `int32_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. `1` or `0` in `out`.

### `derivation_basis` (C: `rm_algebras_derivation_basis`)

- **In plain words:** Gives the basis of 14 derivations.
- **Call:** `int32_t rm_algebras_derivation_basis(double *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. 14 matrices, one after the other (896 values), in `out`.

### `automorphism_from_triple` (C: `rm_algebras_automorphism_from_triple`)

- **In plain words:** Gives the automorphism of a basic triple of unit imaginary octonions.
- **Call:** `int32_t rm_algebras_automorphism_from_triple(const double *u, double *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `u` | `const double *` | none | Second element or triple (see the function). |
| `out` | `double *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. 64 values in `out`.

### `triality_matrices` (C: `rm_algebras_triality_matrices`)

- **In plain words:** Gives the three triality matrices of a unit octonion.
- **Call:** `int32_t rm_algebras_triality_matrices(const double *u, double *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `u` | `const double *` | none | Second element or triple (see the function). |
| `out` | `double *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. 3 matrices, one after the other (192 values), in `out`.

### `triality_identity_holds` (C: `rm_algebras_triality_identity_holds`)

- **In plain words:** Tests the identity `u (x y) u = (u x) (y u)`.
- **Call:** `int32_t rm_algebras_triality_identity_holds(const double *u, const double *x, const double *y, int32_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `u` | `const double *` | none | Second element or triple (see the function). |
| `x` | `const double *` | none | Element to test (4 or 8 `int64_t`, doubled coordinates: the value 1/2 is stored as 1). |
| `y` | `const double *` | none | see the call |
| `out` | `int32_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. `1` or `0` in `out`.

### `derivation_matrix_i64` (C: `rm_algebras_derivation_matrix_i64`)

- **In plain words:** Gives the derivation `D(a, b)` of the octonions. Exact: `int64_t` values.
- **Call:** `int32_t rm_algebras_derivation_matrix_i64(const int64_t *a, const int64_t *b, int64_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `a` | `const int64_t *` | none | First element (see the function for its type and length). |
| `b` | `const int64_t *` | none | Second element (same type and length as `a`). |
| `out` | `int64_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. 64 values in `out`.

### `is_derivation_i64` (C: `rm_algebras_is_derivation_i64`)

- **In plain words:** Tells you whether a matrix is a derivation of the octonions. Exact: `int64_t` values.
- **Call:** `int32_t rm_algebras_is_derivation_i64(const int64_t *m, int32_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `m` | `const int64_t *` | none | Matrix, 64 values, row by row (`m[i * 8 + j]`). |
| `out` | `int32_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. `1` or `0` in `out`.

### `is_automorphism_i64` (C: `rm_algebras_is_automorphism_i64`)

- **In plain words:** Tells you whether a matrix is an automorphism of the octonions. Exact: `int64_t` values.
- **Call:** `int32_t rm_algebras_is_automorphism_i64(const int64_t *m, int32_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `m` | `const int64_t *` | none | Matrix, 64 values, row by row (`m[i * 8 + j]`). |
| `out` | `int32_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. `1` or `0` in `out`.

### `derivation_basis_i64` (C: `rm_algebras_derivation_basis_i64`)

- **In plain words:** Gives the basis of 14 derivations. Exact: `int64_t` values.
- **Call:** `int32_t rm_algebras_derivation_basis_i64(int64_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `out` | `int64_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. 14 matrices, one after the other (896 values), in `out`.

### `automorphism_from_triple_i64` (C: `rm_algebras_automorphism_from_triple_i64`)

- **In plain words:** Gives the automorphism of a basic triple of unit imaginary octonions. Exact: `int64_t` values.
- **Call:** `int32_t rm_algebras_automorphism_from_triple_i64(const int64_t *u, int64_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `u` | `const int64_t *` | none | Second element or triple (see the function). |
| `out` | `int64_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. 64 values in `out`.

### `triality_matrices_i64` (C: `rm_algebras_triality_matrices_i64`)

- **In plain words:** Gives the three triality matrices of a unit octonion. Exact: `int64_t` values.
- **Call:** `int32_t rm_algebras_triality_matrices_i64(const int64_t *u, int64_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `u` | `const int64_t *` | none | Second element or triple (see the function). |
| `out` | `int64_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. 3 matrices, one after the other (192 values), in `out`.

### `triality_identity_holds_i64` (C: `rm_algebras_triality_identity_holds_i64`)

- **In plain words:** Tests the identity `u (x y) u = (u x) (y u)`. Exact: `int64_t` values.
- **Call:** `int32_t rm_algebras_triality_identity_holds_i64(const int64_t *u, const int64_t *x, const int64_t *y, int32_t *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `u` | `const int64_t *` | none | Second element or triple (see the function). |
| `x` | `const int64_t *` | none | Element to test (4 or 8 `int64_t`, doubled coordinates: the value 1/2 is stored as 1). |
| `y` | `const int64_t *` | none | see the call |
| `out` | `int32_t *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. `1` or `0` in `out`.

### `derivation_defect` (C: `rm_algebras_derivation_defect`)

- **In plain words:** Measures how far a matrix is from a derivation.
- **Call:** `int32_t rm_algebras_derivation_defect(const double *m, double *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `m` | `const double *` | none | Matrix, 64 values, row by row (`m[i * 8 + j]`). |
| `out` | `double *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. The defect in `out`.

### `automorphism_defect` (C: `rm_algebras_automorphism_defect`)

- **In plain words:** Measures how far a matrix is from an automorphism.
- **Call:** `int32_t rm_algebras_automorphism_defect(const double *m, double *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `m` | `const double *` | none | Matrix, 64 values, row by row (`m[i * 8 + j]`). |
| `out` | `double *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. The defect in `out`.

### `automorphism_from_triple_float` (C: `rm_algebras_automorphism_from_triple_float`)

- **In plain words:** Gives the automorphism of a triple that is basic within a gap.
- **Call:** `int32_t rm_algebras_automorphism_from_triple_float(const double *u, double tol, double *out, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `u` | `const double *` | none | Second element or triple (see the function). |
| `tol` | `double` | none | Largest accepted gap, finite and not negative. |
| `out` | `double *` | see Result | Output, owned by the caller. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. 64 values in `out`.

### `exp_derivation` (C: `rm_algebras_exp_derivation`)

- **In plain words:** Gives the exponential of a derivation: an automorphism, and its measured defect.
- **Call:** `int32_t rm_algebras_exp_derivation(const double *d, double *out_m, double *out_defect, RmAlgebrasErrorDetail *detail);`
- **Inputs:**

| Name | Type | Unit | Meaning |
|---|---|---|---|
| `d` | `const double *` | none | Derivation matrix, 64 `double`, row by row. |
| `out_m` | `double *` | none | Output: matrix, 64 values. |
| `out_defect` | `double *` | none | Output: measured defect of the result. |
| `detail` | `RmAlgebrasErrorDetail *` | none | Optional error detail, owned by the caller. May be NULL. |

- **Result:** return value `int32_t` status code, 0 for success. `out_m` (64 values) and `out_defect`.
### Example: division with remainder of integral octonions

Divide `a = 3 + e1` by `b = 2 + e1` (doubled coordinates: 3 is stored as 6, 1 as 2). The quotient is 1 and the remainder is 1 (both stored as 2). The remainder is small: `2 norm(r) <= norm(b)`. Include `ricemath_algebras_octonion.h` for these functions.

<!-- example -->
```c
const int64_t a[8] = {6, 2, 0, 0, 0, 0, 0, 0};
const int64_t b[8] = {4, 2, 0, 0, 0, 0, 0, 0};
int64_t q[8], r[8];
int32_t code = rm_algebras_octonion_div_rem_right(1, a, b, q, r, NULL);
(void)printf("code=%d q=%" PRId64 " %" PRId64 " r=%" PRId64 " %" PRId64 "\n", (int)code, q[0], q[1], r[0], r[1]);
```

```text
code=0 q=2 0 r=2 0
```

### Example: zero divisors of dimension 32

The element `e1 + e10` of the algebra of 32 dimensions (5 doublings) is a zero divisor. The call tests it and counts the vectors of its left annihilator. The work area has `4^5 = 1024` entries (`rm_algebras_zero_divisor_work_len` gives this number).

<!-- example -->
```c
const int8_t sig[] = {1, 1, 1, 1, 1};
int64_t v[32] = {0};
int64_t work[1024];
int64_t out[1024];
int32_t flag = 0;
size_t count = 0;
v[1] = 1;
v[10] = 1;
int32_t c1 = rm_algebras_is_zero_divisor_in(sig, 5, 0, v, 32, work, 1024, &flag, NULL);
int32_t c2 = rm_algebras_annihilator_in(sig, 5, 0, v, 32, work, 1024, out, 1024, &count, NULL);
(void)printf("code=%d,%d zero divisor=%d annihilator vectors=%d\n", (int)c1, (int)c2, (int)flag, (int)count);
```

```text
code=0,0 zero divisor=1 annihilator vectors=8
```

## Bracketed products and interval bounds

The header `ricemath_algebras_exact.h` has ten functions for bracketed products and guaranteed bounds: `rm_algebras_check_expression`, `rm_algebras_left_bracketing`, `rm_algebras_right_bracketing`, `rm_algebras_balanced_bracketing`, `rm_algebras_bracketing_count`, `rm_algebras_next_bracketing`, `rm_algebras_conj_interval`, `rm_algebras_associator_interval`, `rm_algebras_evaluate_interval` and `rm_algebras_product_all_orders_interval`. The function `rm_algebras_bracketing_length` gives the size of the buffer of a bracketing. A step of an expression is one `int32_t`: `k >= 0` is input `k`; -1 is `Mul`, -2 `Add`, -3 `Sub`, -4 `Neg`, -5 `Conj`, -6 `Inv`. Only `double` exists, because `RmAlgebrasInterval` holds doubles. Each function returns a status code and fills `detail`. The table of `docs/c-api-exact.md` lists the arguments.

## Errors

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

## Number types

- `double`: IEEE 754 binary64. All numeric input and output is `double`. The C library has no single-precision (`float`) function.
- `int8_t`: signature entries (-1, 0 or 1), signs, and the kind of a split quaternion.
- `int32_t`: status codes and the 0 or 1 of a property.
- `size_t`: lengths, indexes and counts.
- `uint32_t`, `uint64_t`: fields of `RmAlgebrasErrorDetail`.
- `char`: the text fields `field` and `reason` of `RmAlgebrasErrorDetail`.

## Accuracy

The C library calls the same Rust core as the Rust crate and has no other numeric formula. It returns the binary64 bits of the Rust result.
Tests replay all test rows through the C functions and compare the bits with the Rust results.
The Rust tests check the mathematics against an independent method with exact fractions and 60-digit numbers.
The worst reported error is 1.898 in units of `epsilon * scale`, where `epsilon` is the double precision step.
The [validation report](https://github.com/ricemath/ricemath-algebras/blob/main/docs/validation-report.json) covers all 55 functions.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-algebras/blob/main/CHANGELOG.md).

### Unreleased

- C library: 55 numeric and property functions, three utilities and a checked example. Build it from a checkout. It is in no package registry.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-algebras/issues).

## Exact division, determinant and uncertain quotient

The functions `rm_algebras_associator_exact`, `rm_algebras_inverse_exact`, `rm_algebras_div_right_exact`, `rm_algebras_div_left_exact`, `rm_algebras_zero_divisor_quartic`, `rm_algebras_left_determinant`, `rm_algebras_div_right_u`, `rm_algebras_div_left_u` and `rm_algebras_evaluate_u` are in `ricemath_algebras_exact.h`. They are described in [c-api-exact.md](c-api-exact.md). The library has only the `double` form of the uncertain functions, as for `rm_algebras_mul_u`.

## Technical notes

These notes are for people who maintain the C library.

### Header

The header is generated from the wrapper declarations and is never edited by hand:

```sh
python3 -I tools/gen_capi.py
python3 -I tools/gen_capi.py --check
```

The second command verifies that [the checked-in header](https://github.com/ricemath/ricemath-algebras/blob/main/capi/include/ricemath_algebras.h) is current. The `.so` name and the system-library flags are Linux-specific.

### Names, arguments and memory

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

### Tests of this page

The test `capi/tests/page_examples.rs` compiles each program and each example block of this page against the static library. It compares the printed output with the text block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

<!-- number types: begin -->
## Number types

The plain functions take `double`. For example, the norm of complex `[2, 0]` is `4`.
The `_f32` forms take and return `float`; `rm_algebras_cd_norm_f32` on `[2, 0]` returns `4.0f`.
They calculate through the plain function and check the result before narrowing to float.
The `_ratio` forms take `rm_ratio { num, den }` for each real input. A denominator of zero is an error.
The index currently marks all available ratio results as rounded: these outputs remain `double`.
For example, `rm_algebras_cd_norm_ratio` on `[{2,1}, {0,1}]` returns `4.0`.
The `_i64` forms take `int64_t` real inputs and return the same output as `_ratio`:
`rm_algebras_cd_norm_i64` on `[2, 0]` returns `4.0`.
C silently converts an integer to double, including integers above 2^53; these forms check the integer
before conversion. The integer 2^53 + 1 is an error. Every `int32_t` fits an `_i64` input without loss.
Caller-owned buffers need no allocation. Conversion buffers hold at most 4096 components per argument;
a larger buffer is refused. A result outside the finite float range is an error and leaves outputs unchanged.
Forms marked `-` in the shared index are absent here too. The remaining layout exceptions are below.

| Function | Form | Reason |
| --- | --- | --- |
| `division::inverse_exact` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `exact_scalar::mul_exact` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `exact_scalar::conj_exact` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `exact_scalar::norm_exact` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `exact_scalar::associator_exact` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `interval::mul_interval` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `interval::conj_interval` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `interval::norm_interval` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `interval::inverse_interval` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `interval::associator_interval` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `interval::evaluate_interval` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `interval::product_all_orders_interval` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `interval::is_zero` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `large::mul_large` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `large::mul_large_fast` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `matrix::is_zero_divisor_float` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `matrix::is_zero_divisor_float` | `ratio` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `matrix::is_zero_divisor_float` | `i64` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `matrix::annihilator_float` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `matrix::annihilator_float` | `ratio` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `matrix::annihilator_float` | `i64` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `octonion_symmetry::derivation_matrix` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `octonion_symmetry::is_derivation` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `octonion_symmetry::derivation_defect` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `octonion_symmetry::is_automorphism` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `octonion_symmetry::automorphism_defect` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `octonion_symmetry::automorphism_from_triple` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `octonion_symmetry::automorphism_from_triple_float` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `octonion_symmetry::automorphism_from_triple_float` | `ratio` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `octonion_symmetry::automorphism_from_triple_float` | `i64` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `octonion_symmetry::exp_derivation` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `octonion_symmetry::triality_matrices` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `octonion_symmetry::triality_identity_holds` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `rotation::rotate` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `rotation::rotation_to_matrix` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `rotation::rotation_from_matrix` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `rotation::from_axis_angle` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `rotation::from_axis_angle` | `ratio` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `rotation::from_axis_angle` | `i64` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `rotation::to_axis_angle` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `rotation::from_rotation_vector` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `rotation::to_rotation_vector` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `rotation::from_euler` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `rotation::to_euler` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `rotation::angle_between` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `rotation::slerp` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `rotation::slerp` | `ratio` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `rotation::slerp` | `i64` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `rotation::mean_rotation` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `rotation::mean_rotation` | `ratio` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `rotation::mean_rotation` | `i64` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `rotation::compose_u` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `rotation::inverse_rotation_u` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `split_complex::split_polar` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `split_complex::to_null_basis` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `split_complex::from_null_basis` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `split_complex::split_sqrt` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `split_complex::split_sin` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `split_complex::split_cos` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `split_quaternion::split_quaternion_to_matrix` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `split_quaternion::split_quaternion_from_matrix` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `split_quaternion::split_quaternion_kind` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `uncertainty::std_devs` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `zero_divisors::is_zero_divisor_float_in` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
| `zero_divisors::annihilator_float_in` | `f32` | The present C layout needs a structure or fixed-array adapter, or has no C entry point. |
<!-- number types: end -->

# C library

`capi/` is an unpublished, thin C99 interface to `ricemath-algebras`: 55 numeric
and property functions and three utilities (58 exported functions). It contains
no formula of its own. Numeric calls use the Rust core with `f64` coefficients
and return the bits of that Rust result as C `double`, without rounding or
conversion to a different precision. The core's domains and checked arithmetic
apply; see [the Rust API guide](guide/index.md) and [the specs](../spec/).

## Build and link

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

## Names, arguments and memory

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

## Codes and caller-owned details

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

## Function table

Each numeric or property row returns the status code described above, and takes
`RmAlgebrasErrorDetail *detail` last (omitted from the table for space). Outputs
are caller-owned pointers; the header gives the complete declarations. Rust
paths below are relative to `ricemath_algebras` and use `f64` where generic.

| C function | Input arguments | Outputs | Rust function |
|---|---|---|---|
| `rm_algebras_error_kind` | `int32_t code` | `int32_t return` | `C ABI utility (no core call)` |
| `rm_algebras_error_kind_name` | `int32_t code` | `const char *` return | C ABI utility (no core call) |
| `rm_algebras_version` | none | `const char *` return | C ABI utility (no core call) |
| `rm_algebras_basis_product` | `const int8_t *gammas`, `size_t gammas_len`, `size_t i`, `size_t j` | `int8_t *out_sign`, `size_t *out_index` | `cd::basis_product` |
| `rm_algebras_cd_mul` | `const int8_t *sig`, `size_t sig_len`, `const double *a`, `size_t a_len`, `const double *b`, `size_t b_len` | `double *out`, `size_t out_len` | `cd::mul` |
| `rm_algebras_cd_conj` | `const int8_t *sig`, `size_t sig_len`, `const double *a`, `size_t a_len` | `double *out`, `size_t out_len` | `cd::conj` |
| `rm_algebras_division_inverse` | `const int8_t *sig`, `size_t sig_len`, `const double *a`, `size_t a_len` | `double *out`, `size_t out_len` | `division::inverse` |
| `rm_algebras_division_div_right` | `const int8_t *sig`, `size_t sig_len`, `const double *a`, `size_t a_len`, `const double *b`, `size_t b_len` | `double *out`, `size_t out_len` | `division::div_right` |
| `rm_algebras_division_div_left` | `const int8_t *sig`, `size_t sig_len`, `const double *a`, `size_t a_len`, `const double *b`, `size_t b_len` | `double *out`, `size_t out_len` | `division::div_left` |
| `rm_algebras_division_commutator` | `const int8_t *sig`, `size_t sig_len`, `const double *a`, `size_t a_len`, `const double *b`, `size_t b_len` | `double *out`, `size_t out_len` | `division::commutator` |
| `rm_algebras_division_associator` | `const int8_t *sig`, `size_t sig_len`, `const double *a`, `size_t a_len`, `const double *b`, `size_t b_len`, `const double *c`, `size_t c_len` | `double *out`, `size_t out_len` | `division::associator` |
| `rm_algebras_division_moufang_left` | `const int8_t *sig`, `size_t sig_len`, `const double *x`, `size_t x_len`, `const double *y`, `size_t y_len`, `const double *z`, `size_t z_len` | `double *out`, `size_t out_len` | `division::moufang_left` |
| `rm_algebras_division_moufang_right` | `const int8_t *sig`, `size_t sig_len`, `const double *x`, `size_t x_len`, `const double *y`, `size_t y_len`, `const double *z`, `size_t z_len` | `double *out`, `size_t out_len` | `division::moufang_right` |
| `rm_algebras_division_moufang_middle` | `const int8_t *sig`, `size_t sig_len`, `const double *x`, `size_t x_len`, `const double *y`, `size_t y_len`, `const double *z`, `size_t z_len` | `double *out`, `size_t out_len` | `division::moufang_middle` |
| `rm_algebras_cd_norm` | `const int8_t *sig`, `size_t sig_len`, `const double *a`, `size_t a_len` | `double *out` | `cd::norm` |
| `rm_algebras_dual_sin` | `const double *x`, `size_t x_len` | `double *out`, `size_t out_len` | `dual::dual_sin` |
| `rm_algebras_dual_cos` | `const double *x`, `size_t x_len` | `double *out`, `size_t out_len` | `dual::dual_cos` |
| `rm_algebras_dual_tan` | `const double *x`, `size_t x_len` | `double *out`, `size_t out_len` | `dual::dual_tan` |
| `rm_algebras_dual_sinh` | `const double *x`, `size_t x_len` | `double *out`, `size_t out_len` | `dual::dual_sinh` |
| `rm_algebras_dual_cosh` | `const double *x`, `size_t x_len` | `double *out`, `size_t out_len` | `dual::dual_cosh` |
| `rm_algebras_dual_tanh` | `const double *x`, `size_t x_len` | `double *out`, `size_t out_len` | `dual::dual_tanh` |
| `rm_algebras_dual_atan` | `const double *x`, `size_t x_len` | `double *out`, `size_t out_len` | `dual::dual_atan` |
| `rm_algebras_dual_sqrt` | `const double *x`, `size_t x_len` | `double *out`, `size_t out_len` | `dual::dual_sqrt` |
| `rm_algebras_dual_powf` | `const double *x`, `size_t x_len`, `double p` | `double *out`, `size_t out_len` | `dual::dual_powf` |
| `rm_algebras_dual_asin` | `const double *x`, `size_t x_len` | `double *out`, `size_t out_len` | `dual::dual_asin` |
| `rm_algebras_dual_acos` | `const double *x`, `size_t x_len` | `double *out`, `size_t out_len` | `dual::dual_acos` |
| `rm_algebras_dual_asinh` | `const double *x`, `size_t x_len` | `double *out`, `size_t out_len` | `dual::dual_asinh` |
| `rm_algebras_dual_acosh` | `const double *x`, `size_t x_len` | `double *out`, `size_t out_len` | `dual::dual_acosh` |
| `rm_algebras_dual_atanh` | `const double *x`, `size_t x_len` | `double *out`, `size_t out_len` | `dual::dual_atanh` |
| `rm_algebras_dual_exp_m1` | `const double *x`, `size_t x_len` | `double *out`, `size_t out_len` | `dual::dual_exp_m1` |
| `rm_algebras_dual_ln_1p` | `const double *x`, `size_t x_len` | `double *out`, `size_t out_len` | `dual::dual_ln_1p` |
| `rm_algebras_exp` | `const int8_t *sig`, `size_t sig_len`, `const double *a`, `size_t a_len` | `double *out`, `size_t out_len` | `exp_log::exp` |
| `rm_algebras_ln` | `const int8_t *sig`, `size_t sig_len`, `const double *a`, `size_t a_len` | `double *out`, `size_t out_len` | `exp_log::ln` |
| `rm_algebras_powf` | `const int8_t *sig`, `size_t sig_len`, `const double *a`, `size_t a_len`, `double p` | `double *out`, `size_t out_len` | `exp_log::powf` |
| `rm_algebras_sin` | `const int8_t *sig`, `size_t sig_len`, `const double *a`, `size_t a_len` | `double *out`, `size_t out_len` | `exp_log::sin` |
| `rm_algebras_cos` | `const int8_t *sig`, `size_t sig_len`, `const double *a`, `size_t a_len` | `double *out`, `size_t out_len` | `exp_log::cos` |
| `rm_algebras_sinh` | `const int8_t *sig`, `size_t sig_len`, `const double *a`, `size_t a_len` | `double *out`, `size_t out_len` | `exp_log::sinh` |
| `rm_algebras_cosh` | `const int8_t *sig`, `size_t sig_len`, `const double *a`, `size_t a_len` | `double *out`, `size_t out_len` | `exp_log::cosh` |
| `rm_algebras_left_mul_matrix` | `const int8_t *sig`, `size_t sig_len`, `const double *a`, `size_t a_len` | `double *out`, `size_t out_len` | `matrix::left_mul_matrix` |
| `rm_algebras_right_mul_matrix` | `const int8_t *sig`, `size_t sig_len`, `const double *a`, `size_t a_len` | `double *out`, `size_t out_len` | `matrix::right_mul_matrix` |
| `rm_algebras_cross7` | `const double *u`, `const double *v` | `double *out` | `matrix::cross7` |
| `rm_algebras_two_term_zero_divisors` | `const int8_t *sig`, `size_t sig_len` | `int8_t (*out)[6]`, `size_t out_len`, `size_t *out_count` | `matrix::two_term_zero_divisors` |
| `rm_algebras_is_zero_divisor_pair` | `const int8_t *sig`, `size_t sig_len`, `const double *a`, `size_t a_len`, `const double *b`, `size_t b_len` | `int32_t *out` | `matrix::is_zero_divisor_pair` |
| `rm_algebras_is_commutative` | `const int8_t *sig`, `size_t sig_len` | `int32_t *out` | `properties::is_commutative` |
| `rm_algebras_is_associative` | `const int8_t *sig`, `size_t sig_len` | `int32_t *out` | `properties::is_associative` |
| `rm_algebras_is_alternative` | `const int8_t *sig`, `size_t sig_len` | `int32_t *out` | `properties::is_alternative` |
| `rm_algebras_is_flexible` | `const int8_t *sig`, `size_t sig_len` | `int32_t *out` | `properties::is_flexible` |
| `rm_algebras_is_composition` | `const int8_t *sig`, `size_t sig_len` | `int32_t *out` | `properties::is_composition` |
| `rm_algebras_split_polar` | `const double *z` | `double *out` | `split_complex::split_polar` |
| `rm_algebras_to_null_basis` | `const double *z` | `double *out` | `split_complex::to_null_basis` |
| `rm_algebras_from_null_basis` | `const double *p` | `double *out` | `split_complex::from_null_basis` |
| `rm_algebras_split_sqrt` | `const double *z` | `double *out` | `split_complex::split_sqrt` |
| `rm_algebras_split_sin` | `const double *z` | `double *out` | `split_complex::split_sin` |
| `rm_algebras_split_cos` | `const double *z` | `double *out` | `split_complex::split_cos` |
| `rm_algebras_split_quaternion_to_matrix` | `const double *q` | `double *out` | `split_quaternion::split_quaternion_to_matrix` |
| `rm_algebras_split_quaternion_from_matrix` | `const double *m` | `double *out` | `split_quaternion::split_quaternion_from_matrix` |
| `rm_algebras_split_from_polar` | `double rho`, `double phi` | `double *out` | `split_complex::split_from_polar` |
| `rm_algebras_split_quaternion_kind` | `const double *q` | `int8_t *out` | `split_quaternion::split_quaternion_kind` |

## Example

[capi/examples/example.c](../capi/examples/example.c) checks each success code,
prints five module results with `%.15g`, then deliberately supplies a short dual
input and prints its error details. The gate builds both link modes and compares
their output with this block.

<!-- expected output of capi/examples/example.c -->
```text
norm: 25
inverse: 0.12 -0.16
dual sqrt: 2 0.25
null basis: 7 -1
exp: 1 0
error: code=257 kind=1 name=invalid_input position=0 field=x reason=must contain exactly two coefficients
```

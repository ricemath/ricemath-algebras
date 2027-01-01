# C library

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
Caller-owned buffers need no allocation. Conversion buffers hold at most 2048 components per argument;
a larger buffer is refused. A result outside the finite float range is an error and leaves outputs unchanged.
Forms marked `-` in the shared index are absent here too. The remaining layout exceptions are below.

| Function | Form | Reason |
| --- | --- | --- |
| `division::inverse_exact` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `exact_scalar::mul_exact` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `exact_scalar::conj_exact` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `exact_scalar::norm_exact` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `exact_scalar::associator_exact` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `interval::mul_interval` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `interval::conj_interval` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `interval::norm_interval` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `interval::inverse_interval` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `interval::associator_interval` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `interval::evaluate_interval` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `interval::product_all_orders_interval` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `interval::is_zero` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `large::mul_large` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `large::mul_large_fast` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `matrix::is_zero_divisor_float` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `matrix::is_zero_divisor_float` | `ratio` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `matrix::is_zero_divisor_float` | `i64` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `matrix::annihilator_float` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `matrix::annihilator_float` | `ratio` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `matrix::annihilator_float` | `i64` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `octonion_symmetry::exp_derivation` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `rotation::to_axis_angle` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `rotation::mean_rotation` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `rotation::mean_rotation` | `ratio` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `rotation::mean_rotation` | `i64` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `uncertainty::std_devs` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `zero_divisors::is_zero_divisor_float_in` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |
| `zero_divisors::annihilator_float_in` | `f32` | The C entry uses a structure, a dynamic workspace, or has no plain entry point; this layout cannot use the numeric buffer adapter. |

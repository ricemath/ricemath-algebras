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

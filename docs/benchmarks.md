# Batch calls and SIMD candidates

## Choice

Selected scalar `f64` batch functions: **none**. This library uses the task's
whole-array exemption. Its numerical calls operate on complete algebra elements,
vectors, or matrices. For example, `cd::mul` takes coefficient slices whose length
is the algebra dimension; those coefficients form one element, rather than rows
of independent scalar inputs. `cd::norm` returns a scalar but reduces a complete
element. Dual functions take two coefficients and return a dual element.
`split_from_polar` takes scalar radius and rapidity but returns both coefficients
of one split-complex element. Integer enumeration and exact arithmetic are also
outside the plain `f64` table-call scope.

Consequently this task adds no scalar batch API in Rust, C, or Python. A packed
array of algebra elements would need its own shape and error contract. The draft
[packed-product proposal](sverif/proposed/mul_batch.yaml) describes such a separate
API; it is proposed, not an existing batch implementation or part of this change.

## SIMD decisions

The following are representative existing operations considered for `f64` SIMD.
They are reviewed candidates, not selected scalar batch calls. A **yes** means
the main arithmetic is add, subtract, multiply, divide, square root, or an array
sum. It identifies work that could use SIMD; it does not claim a speedup.
A **no** means transcendental work or branching prevents that classification.
The decisions follow the implementations linked below; no external source or
performance measurement is used.

| Function | SIMD candidate | Reason |
| --- | --- | --- |
| [`cd::mul`](../src/cd.rs) | Yes | Coefficient products and ordered sums; independent output coefficients offer parallel work. |
| [`cd::conj`](../src/cd.rs) | Yes | Copy the real coefficient and negate the others. This small operation may be limited by data movement. |
| [`cd::norm`](../src/cd.rs) | Yes | Weighted sum of squared coefficients; the accumulation order must remain unchanged. |
| [`matrix::left_mul_matrix`](../src/matrix.rs) | Yes | Build matrix entries from signed coefficients; arithmetic is simple and output writes may dominate. |
| [`matrix::cross7`](../src/matrix.rs) | Yes | Fixed coefficient products and sums through the octonion product. |
| [`split_complex::to_null_basis`](../src/split_complex.rs) | Yes | One sum and one difference on two coefficients. |
| [`split_complex::from_null_basis`](../src/split_complex.rs) | Yes | One sum and one difference, each scaled by one half. |
| [`dual::dual_sqrt`](../src/dual.rs) | Yes | Square root and derivative scaling by multiplication and division, with domain checks. |
| [`split_complex::split_polar`](../src/split_complex.rs) | No | Rapidity uses a logarithm even though the radius uses square roots. |
| [`split_complex::split_from_polar`](../src/split_complex.rs) | No | Reconstruction uses hyperbolic sine and cosine. |
| [`dual::dual_sin`](../src/dual.rs) | No | Value and derivative require sine and cosine. |
| [`exp_log::exp`](../src/exp_log.rs) | No | Exponential and trigonometric or hyperbolic functions depend on the vector part. |

## Numerical and measurement limits

A future vector implementation that promises scalar bit equality must preserve
each scalar operation, its rounding, checked intermediate values, and error
behavior. In particular, it cannot fuse multiply-add operations or reorder sums.
A reduction such as `cd::norm` cannot replace its sequential sum with a tree sum
under that promise. Parallel work across independent elements or output
coefficients is a possible direction, subject to those constraints.

Fewer multiplications alone do not establish bit equality or improved speed:
the existing [`fast` module](../src/fast.rs) explicitly documents different
floating-point rounding and intermediate-overflow behavior from `cd::mul`.
It cannot stand in for a bit-identical scalar batch loop.

No timing benchmark was run for this page. There are no measured speedups,
throughput figures, or claims that SIMD is faster here. No SIMD kernel is added.
A future measurement should identify the operation, signature and dimension,
input size, scalar reference, compiler options and target, and verify numerical
and error behavior before comparing elapsed time.

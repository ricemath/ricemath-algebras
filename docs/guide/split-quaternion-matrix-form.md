# Convert split-quaternions to real matrices

Convert split-quaternions (coquaternions) to real 2 x 2 matrices and back, and classify their vector part as elliptic, parabolic or hyperbolic; coefficients and matrix entries here are dimensionless (unit `1`).

## Convert a coquaternion and recover its coefficients

Use the [README dependency](../../README.md#install-and-multiply-quaternions); the block returns `Result<(), ricemath_algebras::Error>`.

```rust
use ricemath_algebras::{
    split_quaternion_from_matrix, split_quaternion_kind, split_quaternion_to_matrix,
};
let q = [1.0_f64, 2.0, 3.0, 4.0]; // Dimensionless, in the split-quaternion basis.
let matrix = split_quaternion_to_matrix(&q)?; // Row-major [m00, m01, m10, m11].
let recovered = split_quaternion_from_matrix(&matrix)?;
let kind = split_quaternion_kind(&q)?;
println!("matrix = {matrix:?}; recovered = {recovered:?}; kind = {kind}");
for (actual, expected) in recovered.iter().zip(q) {
    assert!((actual - expected).abs() <= f64::EPSILON * expected.abs());
}
assert_eq!(kind, -1); // Hyperbolic vector part.
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `q` | 1 | Four `i64` or finite `f32`/`f64` coefficients | Nonfinite: `InvalidInput` |
| `m` for `split_quaternion_from_matrix` | 1 | Four finite `f32`/`f64` entries, row-major | `InvalidInput` |

Array lengths are fixed by the API. The basis is `Signature::SPLIT_QUATERNION`: `e1^2 = -1`, `e2^2 = e3^2 = 1`, and `e3 = e1 e2`.

## Errors

Propagate errors with `?`. `InvalidInput` names `q` or `m` for a nonfinite input. `NoValue` means a checked sum, difference, square or result overflowed. Converting back takes sums before halving; an intermediate sum can overflow even when the final coefficient would fit.

## Accuracy

The [report](../validation-report.json) gives worst errors in units of `epsilon * scale`:

| Function | f32 | f64 |
|---|---:|---:|
| `split_quaternion_to_matrix` | 0.911 | 0.000 |
| `split_quaternion_from_matrix` | 0.268 | 0.000 |
| `split_quaternion_kind` | 0.000 | 0.000 |

All have maximum fixture factor `k = 16`. The forward map and kind each have 15 successful exact rows. [PLAN](../../PLAN.md#tolerances) defines term-sum scales for conversion and equality for kind. These measurements are not global error guarantees.

## Pitfalls

The map is `[q0 + q3, q1 + q2, q2 - q1, q0 - q3]`, with determinant equal to the full norm. Kind instead uses the sign of `q1^2 - q2^2 - q3^2`: `1` elliptic, `0` parabolic (including a zero vector part), `-1` hyperbolic. Near zero, float rounding can change that sign. This map uses the split-quaternion basis, so do not substitute ordinary quaternion coefficients. See [the spec](../../spec/split_quaternion.yaml).

## Related

[Compute norms](cayley-dickson-products-and-norms.md), [invert non-null elements](algebra-inverses-and-quotients.md), or [build multiplication matrices](multiplication-matrices-and-seven-dimensional-cross-product.md). Browse the [guide index](index.md).

A real element `[7, 0, 0, 0]` therefore has kind 0, full norm 49 and matrix determinant 49.
The Rust API takes fixed four-entry arrays and has no signature parameter. Arithmetic stays
in the caller type (checked integers or caller-precision floats); the matrix inverse map halves
caller-type sums and differences.

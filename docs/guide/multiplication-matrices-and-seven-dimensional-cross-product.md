# Build multiplication matrices and a seven-dimensional cross product

Build left and right Cayley-Dickson multiplication matrices, or compute the seven-dimensional cross product from imaginary octonions; coefficients, matrix entries and vector components here are dimensionless (unit `1`).

## Build quaternion linear maps and cross octonion basis vectors

Use the [README dependency](../../README.md#install-and-multiply-quaternions); the block returns `Result<(), ricemath_algebras::Error>`.

```rust
use ricemath_algebras::{Signature, cross7, left_mul_matrix, right_mul_matrix};
let sig = Signature::QUATERNION;
let a = [0_i64, 1, 0, 0]; // Dimensionless quaternion i.
let [mut left, mut right] = [[0_i64; 16]; 2];
left_mul_matrix(&sig, &a, &mut left)?;
right_mul_matrix(&sig, &a, &mut right)?;
assert_ne!(left, right); // a x and x a are different maps.
let u = [1_i64, 0, 0, 0, 0, 0, 0]; // e1 through e7, without a real coefficient.
let v = [0_i64, 1, 0, 0, 0, 0, 0];
let cross = cross7(&u, &v)?;
assert_eq!(cross, [0, 0, 1, 0, 0, 0, 0]);
assert_eq!(cross7(&u, &u)?, [0; 7]);
println!("left = {left:?}; right = {right:?}; cross = {cross:?}");
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `sig` | 1 | At most 6 gammas in {-1, 0, 1}; dimension at most 64 | Constructor: `InvalidInput` |
| `a` | 1 | Exactly `n = sig.dim()` coefficients, `i64` or finite `f32`/`f64` | `InvalidInput` |
| `out` | 1 | At least `n * n` entries; first entries receive the row-major matrix | `InvalidInput` |
| `u`, `v` | 1 | Fixed arrays of seven `i64` or finite `f32`/`f64` coefficients | Nonfinite: `InvalidInput` |

## Errors

Propagate errors with `?`. `InvalidInput` identifies a malformed element, short output or nonfinite vector. `NoValue` means checked arithmetic overflowed, including negating `i64::MIN`. `cross7` computes a full octonion product internally, so an intermediate real component can overflow too.

## Accuracy

The [report](../validation-report.json) records 12 successful exact rows for each multiplication matrix and 10 for `cross7`. It has no float fixture measurements for these functions, so it gives no measured `f32` or `f64` error bound for them. The [spec](../../spec/matrix.yaml) also names product-action, orthogonality and cross-product identity checks in [tests/matrix.rs](../../tests/matrix.rs).

## Pitfalls

`left_mul_matrix` represents `x -> a x`; `right_mul_matrix` represents `x -> x a`. Columns are the images of basis vectors, but storage is row-major. In a nonassociative algebra, do not assume `L_(a b) = L_a L_b`. `cross7` uses the standard octonion basis `e1` through `e7`; other sign conventions can give different component signs. Float arithmetic can round or overflow even for finite inputs.

## Related

[Multiply elements directly](cayley-dickson-products-and-norms.md), [check algebra identities](check-algebra-properties.md), or [convert a split-quaternion to a real 2 x 2 matrix](split-quaternion-matrix-form.md). Browse the [guide index](index.md).

## Additional module functions

The module also provides `two_term_zero_divisors`, returning the total count regardless of output capacity, and `is_zero_divisor_pair`, testing ordered products of two nonzero elements with exact zero comparison. The search is restricted to two-term basis elements.

Arithmetic uses the caller type; Float elementary calls use the matching libm precision.
See the [complete inventory](index.md#complete-module-inventory) and per-item rustdoc contracts.

## Additional module functions

The module also provides `two_term_zero_divisors`, returning the total count regardless of output capacity, and `is_zero_divisor_pair`, testing ordered products of two nonzero elements with exact zero comparison. The search is restricted to two-term basis elements.

Arithmetic uses the caller type; Float elementary calls use the matching libm precision.
See the [complete inventory](index.md#complete-module-inventory) and per-item rustdoc contracts.

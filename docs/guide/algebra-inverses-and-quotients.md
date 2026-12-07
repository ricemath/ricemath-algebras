# Compute algebra inverses, quotients, commutators and associators

Compute a quaternion or Cayley-Dickson inverse as `a* / N(a)`, and choose right or left quotients explicitly; coefficients and results are dimensionless (unit `1`). `commutator` computes `a b - b a`; `associator` computes `(a b) c - a (b c)`.

## Divide quaternion basis elements in both orders

Use the [README dependency](../../README.md#install-and-multiply-quaternions); the block returns `Result<(), ricemath_algebras::Error>`.

```rust
use ricemath_algebras::{Signature, div_left, div_right, inverse};
let sig = Signature::QUATERNION;
let i = [0.0_f64, 1.0, 0.0, 0.0]; // Dimensionless coefficients.
let j = [0.0_f64, 0.0, 1.0, 0.0];
let [mut inv, mut right, mut left] = [[0.0_f64; 4]; 3];
inverse(&sig, &j, &mut inv)?;
div_right(&sig, &i, &j, &mut right)?;
div_left(&sig, &i, &j, &mut left)?;
println!("inverse(j) = {inv:?}; i inverse(j) = {right:?}; inverse(j) i = {left:?}");
assert!((right[3] + 1.0).abs() <= f64::EPSILON);
assert!((left[3] - 1.0).abs() <= f64::EPSILON);
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `sig` | 1 | At most 6 gammas in {-1, 0, 1}; dimension at most 64 | Constructor: `InvalidInput` |
| `a`, `b`, `c` | 1 | Exactly `sig.dim()` coefficients, finite for floats | `InvalidInput` |
| Inverse operand / divisor | 1 | Nonzero norm; `f32` or `f64` | Zero norm: `NoValue` |
| `out` | 1 | Capacity at least `sig.dim()` | `InvalidInput` |
`commutator` and `associator` also accept `i64`; division requires floating-point coefficients.

## Errors

Use `?` to propagate errors, or handle a zero-norm divisor before retrying. `InvalidInput` identifies malformed inputs; `NoValue` also covers integer overflow and nonfinite intermediate or final results. A nonzero element can have zero norm. Discard output after an error; use a fallback arm when matching the non-exhaustive enum.

## Accuracy

The [report](../validation-report.json) gives these worst errors in units of `epsilon * scale`:

| Function | f32 | f64 |
|---|---:|---:|
| `inverse` | 0.617 | 0.675 |
| `div_right` | 0.383 | 0.513 |
| `div_left` | 0.377 | 0.513 |
| `commutator` | 0.916 | 0.871 |
| `associator` | 0.560 | 0.499 |
The last two also have 26 successful exact rows each. Fixture bounds are `k * epsilon * scale`, not uniform relative errors; [PLAN](../../PLAN.md#tolerances) defines conditioning and term-sum scales. Inverse fixture rows exclude condition numbers above 64.

## Pitfalls

`div_right(a, b)` means `a inverse(b)`; `div_left(a, b)` means `inverse(b) a`. Cancellation laws require algebraic hypotheses: do not assume associativity for octonions or cancellation from a nonzero norm in every higher algebra. Scaling protects the inverse from extreme magnitudes, but `f32` still has less range and precision; near-null divisors are ill-conditioned. See [the spec](../../spec/division.yaml).

## Related

[Check algebra properties](check-algebra-properties.md), [compute norms](cayley-dickson-products-and-norms.md), or [compute real powers](algebra-exponentials-logarithms-and-powers.md).

## Additional module functions

The module also provides `moufang_left`, `moufang_right` and `moufang_middle`: checked identity defects, zero in alternative algebras, with the same slice and Scalar ranges as associator.

Arithmetic uses the caller type; Float elementary calls use the matching libm precision.
See the [complete inventory](index.md#complete-module-inventory) and per-item rustdoc contracts.

## Additional module functions

The module also provides `moufang_left`, `moufang_right` and `moufang_middle`: checked identity defects, zero in alternative algebras, with the same slice and Scalar ranges as associator.

Arithmetic uses the caller type; Float elementary calls use the matching libm precision.
See the [complete inventory](index.md#complete-module-inventory) and per-item rustdoc contracts.

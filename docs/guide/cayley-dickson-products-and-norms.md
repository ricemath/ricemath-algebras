# Multiply Cayley-Dickson elements and compute norms

Multiply quaternions, octonions and other Cayley-Dickson elements with `mul`, and compute their quadratic norm with `norm`; coefficients and results are dimensionless (unit `1`).
`conj` negates the non-real coefficients; `basis_product` returns a basis product's sign and index.

## Multiply quaternion basis elements

Use a local dependency as shown in the [README](../../README.md#install-and-multiply-quaternions).
This block is a function body returning `Result<(), ricemath_algebras::Error>`.

```rust
use ricemath_algebras::{Error, Signature, basis_product, conj, mul, norm};
let sig = Signature::QUATERNION;
let i = [0_i64, 1, 0, 0]; // Dimensionless basis coefficients.
let j = [0_i64, 0, 1, 0];
let mut product = [0_i64; 4];
mul(&sig, &i, &j, &mut product)?;
let mut conjugate = [0_i64; 4];
conj(&sig, &product, &mut conjugate)?;
assert_eq!(basis_product(&sig, 1, 2)?, (1, 3));
assert_eq!(product, [0, 0, 0, 1]);
println!(
    "i j = {product:?}; conjugate = {conjugate:?}; N = {}",
    norm(&sig, &product)?
);
assert_eq!(norm(&Signature::SPLIT_COMPLEX, &[1_i64, 1])?, 0);
assert!(matches!(
    norm(&Signature::REAL, &[i64::MAX]),
    Err(Error::NoValue { .. })
));
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `sig` | 1 | At most 6 gammas, each -1, 0 or 1; dimension at most 64 | Constructor returns `InvalidInput` |
| `a`, `b` | 1 | Exactly `sig.dim()` coefficients; `i64` or finite `f32`/`f64` | `InvalidInput` |
| `out` | 1 | Capacity at least `sig.dim()` | `InvalidInput` |
| `i`, `j` | 1 | Basis indices below `sig.dim()` | `InvalidInput` |

## Errors

Propagate errors with `?`, as above, or match `Error::InvalidInput { .. }` to correct an input.
`Error::NoValue { .. }` means checked arithmetic overflowed, including an intermediate result; reduce magnitudes or reconsider the coefficient type.
Do not use output contents after an error. Include a fallback arm when matching the non-exhaustive `Error` enum.

## Accuracy

The [report](../validation-report.json) records exact equality for 285 successful `basis_product` rows and 52 each for `mul`, `conj` and `norm`.
Worst float errors, in units of `epsilon * scale`, are:

| Function | f32 | f64 |
|---|---:|---:|
| `mul` | 1.175 | 1.255 |
| `conj` | 0.000 | 0.000 |
| `norm` | 1.157 | 0.972 |
These are fixture measurements, not global error guarantees. The bound is `abs(result - O) <= k * epsilon * scale`; [PLAN](../../PLAN.md#tolerances) defines the term-sum scales and per-function factors.

## Pitfalls

The quadratic norm is not a Euclidean length: split elements can have zero or negative norm.
Multiplication order and parentheses can matter. `f32` has less precision and range than `f64`; finite inputs can still overflow during arithmetic.
The definitions and ranges are in [spec/cd.yaml](../../spec/cd.yaml).

## Related

[Check algebra properties](check-algebra-properties.md) before assuming identities.
[Compute inverses and quotients](algebra-inverses-and-quotients.md) or [convert split-complex coordinates](split-complex-polar-and-null-coordinates.md).

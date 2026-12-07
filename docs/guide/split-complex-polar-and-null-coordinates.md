# Convert split-complex numbers to hyperbolic polar and null coordinates

Convert a split-complex number `z0 + j z1`, with `j` squared equal to 1, to hyperbolic polar form or the null (idempotent) basis; coefficients and radius are dimensionless (unit `1`), and the hyperbolic angle is in radians (`rad`). `split_polar` covers the right sector; the null basis also represents boundary elements.

## Convert coordinates and recover the coefficients

Use the [README dependency](../../README.md#install-and-multiply-quaternions); the block returns `Result<(), ricemath_algebras::Error>`.

```rust
use ricemath_algebras::{from_null_basis, split_from_polar, split_polar, to_null_basis};
let z = [2.0_f64, 1.0]; // Dimensionless coefficients in the right sector.
let [rho, phi] = split_polar(&z)?; // rho: unit 1; phi: rad.
let recovered = split_from_polar(rho, phi)?;
let null = to_null_basis(&z)?;
let cartesian = from_null_basis(&null)?;
println!("rho = {rho}, phi = {phi} rad; recovered = {recovered:?}; null = {null:?}");
for (actual, expected) in recovered.iter().zip(z) {
    assert!((actual - expected).abs() <= 16.0 * f64::EPSILON * expected.abs());
}
assert!((cartesian[0] - z[0]).abs() <= f64::EPSILON);
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `z` for `split_polar` | 1 | Two finite floats, `z0 > abs(z1)` | Nonfinite: `InvalidInput`; sector: `NoValue` |
| `rho` | 1 | Finite, nonnegative | `InvalidInput` |
| `phi` | rad | Any finite float | `InvalidInput` |
| `z` for `to_null_basis` | 1 | Two `i64` or finite float coefficients | Nonfinite: `InvalidInput` |
| `p` for `from_null_basis` | 1 | Two finite floats | `InvalidInput` |

The array lengths are fixed by the API. Polar conversion and `from_null_basis` accept `f32` or `f64`.

## Errors

Use `?` to propagate errors. For `NoValue` outside the right sector, keep Cartesian or null coordinates instead of requesting a polar angle. `NoValue` also covers overflow in sums, differences or hyperbolic functions; finite inputs do not guarantee a finite result. Match errors with a fallback arm because `Error` is non-exhaustive.

## Accuracy

The [report](../validation-report.json) gives worst errors in units of `epsilon * scale`:

| Function | f32 | f64 |
|---|---:|---:|
| `split_polar` | 0.763 | 0.950 |
| `split_from_polar` | 0.859 | 0.977 |
| `to_null_basis` | 0.000 | 0.000 |
| `from_null_basis` | 0.273 | 0.000 |
All have maximum fixture factor `k = 16`; `to_null_basis` also has 8 successful exact rows. [PLAN](../../PLAN.md#tolerances) uses relative scales for polar functions and term-sum scales for null conversions, with a smallest-normal floor. Fixture measurements are not global error guarantees.

## Pitfalls

The null coordinates are `[z0 + z1, z0 - z1]`; recover with the half-sum and half-difference. They are coefficients of the idempotent basis, not ordinary Cartesian coordinates. Near `z0 = abs(z1)`, `f32` rounding can erase a small difference or put the input on the excluded boundary. Do not substitute a circular angle or degrees for `phi`. See [the spec](../../spec/split_complex.yaml).

## Related

[Compute split norms and products](cayley-dickson-products-and-norms.md), [invert non-null elements](algebra-inverses-and-quotients.md), or [compute exponentials and logarithms](algebra-exponentials-logarithms-and-powers.md).

## Additional module functions

The module also provides `split_sqrt` on z0 >= |z1| (including null lines), and `split_sin` and `split_cos` on finite angles. All use fixed two-component arrays.

Arithmetic uses the caller type; Float elementary calls use the matching libm precision.
See the [complete inventory](index.md#complete-module-inventory) and per-item rustdoc contracts.

## Additional module functions

The module also provides `split_sqrt` on z0 >= |z1| (including null lines), and `split_sin` and `split_cos` on finite angles. All use fixed two-component arrays.

Arithmetic uses the caller type; Float elementary calls use the matching libm precision.
See the [complete inventory](index.md#complete-module-inventory) and per-item rustdoc contracts.

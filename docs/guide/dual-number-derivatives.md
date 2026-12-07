# Compute forward-mode derivatives with dual numbers

Compute elementary functions and forward-mode automatic derivatives with dual numbers `a + b epsilon`, where `epsilon^2 = 0`; coefficients are dimensionless (unit `1`), and trigonometric arguments use radians (`rad`).

## Seed a derivative and pass it through a square root

Use the [README dependency](../../README.md#install-and-multiply-quaternions); the block returns `Result<(), ricemath_algebras::Error>`.

```rust
use ricemath_algebras::{dual_powf, dual_sqrt};
let x = [2.0_f64, 1.0]; // Value and derivative seed, both dimensionless.
let squared = dual_powf(&x, 2.0)?;
let recovered = dual_sqrt(&squared)?; // Carries the derivative through the chain.
println!("x squared = {squared:?}; square root = {recovered:?}");
for (actual, expected) in recovered.iter().zip(x) {
    assert!((actual - expected).abs() <= 16.0 * f64::EPSILON * expected.abs());
}
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `x = [a, b]` | 1; `a` in rad for trig functions | Two finite `f32`/`f64` coefficients | `InvalidInput` |
| `a` for `dual_sqrt`, `dual_powf` | 1 | Strictly positive, even when `b = 0` | `NoValue` |
| `p` for `dual_powf` | 1 | Any finite real exponent | `InvalidInput` |

Use `dual_sin`, `dual_cos`, `dual_tan`, `dual_sinh`, `dual_cosh`, `dual_tanh`, `dual_atan`, `dual_sqrt` or `dual_powf`. Each returns `[f(a), b f'(a)]`; seed `b = 1` for the derivative with respect to `a`. `dual_atan` returns its value in radians.

## Errors

Propagate errors with `?`. `InvalidInput` names `x` or `p` for nonfinite input. `NoValue` means the positive-domain requirement failed or an intermediate or output was nonfinite. Tangent is undefined at poles; a finite float near a pole can instead produce a large finite value and derivative.

## Accuracy

The [report](../validation-report.json) records worst errors in units of `epsilon * scale`:

| Function | f32 | f64 |
|---|---:|---:|
| `dual_sin` | 0.534 | 0.754 |
| `dual_cos` | 0.529 | 0.719 |
| `dual_tan` | 0.507 | 0.710 |
| `dual_sinh` | 0.368 | 0.659 |
| `dual_cosh` | 0.562 | 1.118 |
| `dual_tanh` | 0.868 | 1.898 |
| `dual_atan` | 0.741 | 0.709 |
| `dual_sqrt` | 0.251 | 0.569 |
| `dual_powf` | 1.279 | 0.666 |

All have maximum fixture factor `k = 16`. [PLAN](../../PLAN.md#tolerances) defines relative component scales with a smallest-normal floor. These fixture measurements do not guarantee relative error for all inputs.

## Pitfalls

The second component is a derivative multiplied by its seed, not a finite-difference step or an imaginary part. Keep it when chaining functions. `f32` rounding and range can lose a small derivative or overflow. The implementation uses stable derivative forms for large arguments of tanh and atan; see [the spec](../../spec/dual.yaml).

## Related

Use [algebra exp and ln with `Signature::DUAL`](algebra-exponentials-logarithms-and-powers.md) for exponential and logarithmic derivatives, or [multiply dual elements](cayley-dickson-products-and-norms.md). Browse the [guide index](index.md).

## Additional module functions

The module also provides `dual_asin`, `dual_acos`, `dual_asinh`, `dual_acosh`, `dual_atanh`, `dual_exp_m1` and `dual_ln_1p`. Their domains are respectively |a|<1, |a|<1, all finite a, a>1, |a|<1, all finite a and a>-1. Singular derivative boundaries are rejected even with a zero seed.

Arithmetic uses the caller type; Float elementary calls use the matching libm precision.
See the [complete inventory](index.md#complete-module-inventory) and per-item rustdoc contracts.

## Additional module functions

The module also provides `dual_asin`, `dual_acos`, `dual_asinh`, `dual_acosh`, `dual_atanh`, `dual_exp_m1` and `dual_ln_1p`. Their domains are respectively |a|<1, |a|<1, all finite a, a>1, |a|<1, all finite a and a>-1. Singular derivative boundaries are rejected even with a zero seed.

Arithmetic uses the caller type; Float elementary calls use the matching libm precision.
See the [complete inventory](index.md#complete-module-inventory) and per-item rustdoc contracts.

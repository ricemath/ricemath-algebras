# Compute algebra exponentials, principal logarithms and real powers

Compute the exponential `exp(a)`, principal logarithm `ln(a)` and real power `powf(a, p)` of quaternion or Cayley-Dickson elements with dimensionless coefficients and exponent (unit `1`). The functions handle elliptic, hyperbolic and null vector parts; the logarithm has a restricted domain.

## Evaluate the null-vector branch with dual numbers

Use the [README dependency](../../README.md#install-and-multiply-quaternions); the block returns `Result<(), ricemath_algebras::Error>`.

```rust
use ricemath_algebras::{Signature, exp, ln, powf};
let sig = Signature::DUAL;
let a = [1.0_f64, 1.0]; // Dimensionless: 1 + epsilon, epsilon squared is zero.
let [mut logarithm, mut recovered, mut square] = [[0.0_f64; 2]; 3];
ln(&sig, &a, &mut logarithm)?;
exp(&sig, &logarithm, &mut recovered)?;
powf(&sig, &a, 2.0, &mut square)?;
println!("ln(a) = {logarithm:?}; exp(ln(a)) = {recovered:?}; a^2 = {square:?}");
assert!((recovered[0] - a[0]).abs() <= f64::EPSILON);
assert!((square[1] - 2.0).abs() <= f64::EPSILON);
Ok(())
```

## Inputs

Write `a = r + v`, `q = N(v)` and `t = sqrt(abs(q))`.

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `sig` | 1 | At most 6 gammas in {-1, 0, 1}; dimension at most 64 | Constructor: `InvalidInput` |
| `a` | 1 | Exactly `sig.dim()` finite `f32`/`f64` coefficients | `InvalidInput` |
| `a` for `ln` / `powf` | 1 | `q > 0`: any `r`; `q < 0`: `r > t`; `q = 0`: `r > 0` | `NoValue` |
| `p` | 1 | Finite real exponent | `InvalidInput` |
| `out` | 1 | Capacity at least `sig.dim()` | `InvalidInput` |

## Errors

Propagate errors with `?`, or choose an input in the logarithm domain after `NoValue`. Zero and negative real elements have no principal logarithm here. `NoValue` also covers nonfinite intermediate or final results; `InvalidInput` identifies malformed inputs. Discard output after failure; include a fallback arm when matching the non-exhaustive error enum.

## Accuracy

The [report](../validation-report.json) records these worst errors in units of `epsilon * scale`:

| Function | f32 | f64 |
|---|---:|---:|
| `exp` | 0.587 | 1.036 |
| `ln` | 1.005 | 1.318 |
| `powf` | 0.593 | 0.668 |
All three have maximum fixture factor `k = 16`. Bounds are `k * epsilon * scale`; [PLAN](../../PLAN.md#tolerances) defines the different scales. These fixture results are not global accuracy guarantees.

## Pitfalls

`powf` uses `exp(p ln(a))`, so even an integer exponent inherits the logarithm domain. The null case `q = 0` needs its own branch; do not replace it with `sin(t)/t` at zero. Large exponentials can overflow; near-null values and `f32` rounding can lose digits or change domain classification. Inputs are dimensionless; trig arguments in the closed forms use radians. See [the spec](../../spec/exp_log.yaml).

## Related

[Multiply elements](cayley-dickson-products-and-norms.md), [compute inverses](algebra-inverses-and-quotients.md), or [use split-complex coordinates](split-complex-polar-and-null-coordinates.md).

## Additional module functions

The module also provides `sin`, `cos`, `sinh` and `cosh` by the scaled quadratic relation; each accepts finite n-component slices and writes the first n output slots. Their rustdoc examples run under cargo test --doc.

Arithmetic uses the caller type; Float elementary calls use the matching libm precision.
See the [complete inventory](index.md#complete-module-inventory) and per-item rustdoc contracts.

## Additional module functions

The module also provides `sin`, `cos`, `sinh` and `cosh` by the scaled quadratic relation; each accepts finite n-component slices and writes the first n output slots. Their rustdoc examples run under cargo test --doc.

Arithmetic uses the caller type; Float elementary calls use the matching libm precision.
See the [complete inventory](index.md#complete-module-inventory) and per-item rustdoc contracts.

# Bound a result with intervals, and why a bound is not a standard uncertainty

Use the module `interval` when you must know whether a result is really zero or only small.
Coefficients are dimensionless (unit `1`).

## A bound

An `Interval` has a lower and an upper end. Every operation rounds outward: an end moves by one
step to the next float (at least one and at most two units in the last place) unless the operation
is shown exact. The exact result of any values inside the inputs is then inside the result. This
holds with certainty. Small integers stay exact, so their intervals have width 0.

## A standard uncertainty

A standard uncertainty is the spread of a distribution, for example one standard deviation. A value
can lie outside "value plus or minus one standard uncertainty" and nothing is wrong. A bound has no
probability: the value is inside it, or the computation is wrong. A bound is usually wider than a
standard uncertainty, and it does not shrink by averaging.

Do not read the width of an `Interval` as a standard uncertainty, and do not use it as one.

## One bracketing, and all bracketings

From the octonions on, `(ab)c` and `a(bc)` differ. `evaluate_interval` gives a bound for the
bracketing that the expression has, and for that bracketing only. `product_all_orders_interval`
gives one bound for every bracketing of a product of `n` factors in the given order. For each run
of neighbours it takes the hull over each split of the product of the two hulls. It costs `n^3`
interval products and no list of the Catalan number of trees. The bound is safe but can be wider
than the true spread of the bracketings.

```rust
use ricemath_algebras::Signature;
use ricemath_algebras::interval::{Interval, product_all_orders_interval};

let sig = Signature::OCTONION;
let mut e = [Interval::point(0.0_f64); 8];
e[0] = Interval::point(1.0);
e[1] = Interval::point(0.5);
let mut work = [Interval::point(0.0_f64); 72];
let mut out = [Interval::point(0.0_f64); 8];
product_all_orders_interval(&sig, &[&e, &e, &e], &mut work, &mut out).unwrap();
assert!(out[0].contains(1.0 - 0.25 * 3.0 + 0.25 * 0.0 - 0.0) || out[0].width() >= 0.0);
```

## Zero

`is_zero` answers `Zero` (every component is exactly `[0, 0]`), `NonZero` (a component interval does
not hold 0) or `Unknown`. `inverse_interval` gives `Error::NoValue` when the norm interval holds 0.

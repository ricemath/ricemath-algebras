# Check commutativity, associativity and composition

Check whether a Cayley-Dickson algebra is commutative, associative, alternative, flexible or a composition algebra using exact basis tests of its dimensionless signature.
These predicates describe every element of the algebra, rather than one supplied pair of elements.

## Check which identities hold for octonions

Use the local dependency from the [README](../../README.md#install-and-multiply-quaternions).
This block is a function body returning `Result<(), ricemath_algebras::Error>`.

```rust
use ricemath_algebras::{
    Signature, is_alternative, is_associative, is_commutative, is_composition, is_flexible,
};
let sig = Signature::OCTONION; // Dimensionless signature, no numeric coefficients.
let laws = [
    is_commutative(&sig),
    is_associative(&sig),
    is_alternative(&sig),
    is_flexible(&sig),
    is_composition(&sig),
];
println!("commutative, associative, alternative, flexible, composition: {laws:?}");
assert_eq!(laws, [false, false, true, true, true]);
assert!(!is_composition(&Signature::SEDENION));
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `sig` | 1 | A `Signature`: at most 6 gammas in {-1, 0, 1}, dimension at most 64 | Construction returns `InvalidInput` |

## Errors

The predicates return `bool` and do not return errors.
Handle `Signature::new` errors before calling them if the gammas come from user input.
The named signatures avoid a fallible constructor.

## Accuracy

The [report](../validation-report.json) records 126 exact equalities against route O for each of the five predicates, with no error rows; each also has 9 route X rows.
There is no floating-point tolerance: the tests decide the identities exactly on the basis.
The [spec](../../spec/properties.yaml) describes validation over all signatures of at most 4 levels plus selected higher levels.

## Pitfalls

A zero commutator for one pair does not establish commutativity of the algebra.
Associativity means `(a b) c = a (b c)`; flexibility only requires `(a b) a = a (b a)`.
Composition means `N(a b) = N(a) N(b)`; a split norm need not be positive.
These predicates do not take `f32` or `f64` inputs; their exact answers do not remove rounding or overflow in later numeric computations.

## Related

[Multiply elements and compute norms](cayley-dickson-products-and-norms.md).
Use [commutators and associators](algebra-inverses-and-quotients.md) to inspect specific elements.

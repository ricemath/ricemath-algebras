# Find a Cayley-Dickson algebra guide

Find Rust examples for quaternion, octonion, sedenion, split-number and dual-number calculations with dimensionless coefficients (unit `1`); polar and trigonometric angles use radians (`rad`).

## What you can compute

These task groups follow the order in the [README](../../README.md#what-you-can-compute).

- [Multiply Cayley-Dickson elements and compute norms](cayley-dickson-products-and-norms.md): Multiply basis-ordered elements, conjugate them and compute the quadratic norm.
- [Check commutativity, associativity and other algebra properties](check-algebra-properties.md): Decide which identities hold for a signature using exact basis tests.
- [Compute inverses, quotients, commutators and associators](algebra-inverses-and-quotients.md): Invert a non-null element and choose the side and order of operations.
- [Compute exponentials, principal logarithms and real powers](algebra-exponentials-logarithms-and-powers.md): Evaluate the elliptic, hyperbolic and null-vector branches within their domains.
- [Convert split-complex numbers to polar and null coordinates](split-complex-polar-and-null-coordinates.md): Convert between Cartesian coefficients, hyperbolic polar form and idempotent coordinates.
- [Convert split-quaternions (coquaternions) to real matrices](split-quaternion-matrix-form.md): Convert to and from a real matrix and classify the vector part.
- [Compute forward-mode derivatives with dual numbers](dual-number-derivatives.md): Seed and propagate derivatives through elementary functions.
- [Build multiplication matrices and a seven-dimensional cross product](multiplication-matrices-and-seven-dimensional-cross-product.md): Represent multiplication as a linear map or cross imaginary octonion vectors.

## Which function do I need?

| Question or search term | Functions | Guide |
|---|---|---|
| How do I multiply quaternions, octonions or sedenions, conjugate an element, or find its quadratic norm? | `mul`, `basis_product`, `conj`, `norm` | [Products and norms](cayley-dickson-products-and-norms.md) |
| Is this algebra commutative, associative, alternative, flexible or norm-composing? | `is_commutative`, `is_associative`, `is_alternative`, `is_flexible`, `is_composition` | [Check algebra properties](check-algebra-properties.md) |
| How do I invert or divide elements, measure noncommutativity, or compare parentheses? | `inverse`, `div_right`, `div_left`, `commutator`, `associator` | [Inverses and quotients](algebra-inverses-and-quotients.md) |
| How do I compute an algebra exponential, principal log or real power, including dual exp and ln? | `exp`, `ln`, `powf` | [Exponentials, logarithms and powers](algebra-exponentials-logarithms-and-powers.md) |
| How do I convert split-complex (hyperbolic) numbers to a radius and rapidity, or a null/idempotent basis? | `split_polar`, `split_from_polar`, `to_null_basis`, `from_null_basis` | [Split-complex coordinates](split-complex-polar-and-null-coordinates.md) |
| How do I represent a coquaternion as a real matrix, or classify an elliptic, parabolic or hyperbolic vector part? | `split_quaternion_to_matrix`, `split_quaternion_from_matrix`, `split_quaternion_kind` | [Split-quaternion matrix form](split-quaternion-matrix-form.md) |
| How do I get automatic differentiation, a forward-mode derivative, or a chain rule with dual numbers? | `dual_sin`, `dual_cos`, `dual_tan`, `dual_sinh`, `dual_cosh`, `dual_tanh`, `dual_atan`, `dual_sqrt`, `dual_powf` | [Dual-number derivatives](dual-number-derivatives.md) |
| How do I build left/right multiplication operators or a 7D cross product of imaginary octonions? | `left_mul_matrix`, `right_mul_matrix`, `cross7` | [Multiplication matrices and cross product](multiplication-matrices-and-seven-dimensional-cross-product.md) |

All README task groups have a page. For input ranges, error cases and measured accuracy, follow the selected guide. The [README function table](../../README.md#find-a-function) lists all 55 module functions (36 also at the root); the [validation report](../validation-report.json) records fixture results.

## Complete module inventory

- `cd`: `basis_product`, `mul`, `conj`, `norm`.
- `division`: `inverse`, `div_right`, `div_left`, `commutator`, `associator`.
- `dual`: `dual_sin`, `dual_cos`, `dual_tan`, `dual_sinh`.
- `exp_log`: `exp`, `ln`.
- `matrix`: `left_mul_matrix`, `right_mul_matrix`, `cross7`, `two_term_zero_divisors`.
- `properties`: `is_commutative`, `is_associative`, `is_alternative`, `is_flexible`, `is_composition`.
- `split_complex`: `split_polar`, `split_from_polar`, `to_null_basis`, `from_null_basis`, `split_sqrt`, `split_sin`, `split_cos`.
- `split_quaternion`: `split_quaternion_to_matrix`, `split_quaternion_from_matrix`, `split_quaternion_kind`.

All Float algorithms evaluate in the caller type, including libm calls. No published f64
approximation coefficient set is identified in these formulas; no blanket f64 promotion rule
applies. `ln` converts the binary64 LN_2 constant before caller-type arithmetic.

## Complete module inventory

- `cd`: `basis_product`, `mul`, `conj`, `norm`.
- `division`: `inverse`, `div_right`, `div_left`, `commutator`, `associator`.
- `dual`: `dual_sin`, `dual_cos`, `dual_tan`, `dual_sinh`.
- `exp_log`: `exp`, `ln`.
- `matrix`: `left_mul_matrix`, `right_mul_matrix`, `cross7`, `two_term_zero_divisors`.
- `properties`: `is_commutative`, `is_associative`, `is_alternative`, `is_flexible`, `is_composition`.
- `split_complex`: `split_polar`, `split_from_polar`, `to_null_basis`, `from_null_basis`, `split_sqrt`, `split_sin`, `split_cos`.
- `split_quaternion`: `split_quaternion_to_matrix`, `split_quaternion_from_matrix`, `split_quaternion_kind`.

All Float algorithms evaluate in the caller type, including libm calls. No published f64
approximation coefficient set is identified in these formulas; no blanket f64 promotion rule
applies. `ln` converts the binary64 LN_2 constant before caller-type arithmetic.

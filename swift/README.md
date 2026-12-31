# algebras

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-algebras/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-algebras/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-algebras/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-algebras/blob/main/vb/README.md)

This package calls the C library of algebras from Swift 6 on Linux.
It multiplies quaternions, octonions, sedenions and the other algebras
of the library, and it reads an error when a call cannot return a value.
The parts for iPhone and Mac are not in this release.

## Install

Build the C library, then add a path dependency on the `swift` folder.

```text
cargo build --release --offline --locked -p ricemath-algebras-capi
```

In `Package.swift`, depend on the `swift` folder of this repository:

```swift
.package(path: "../swift")
```

Link the shared library when you build a program.
Pass `-Xlinker -L` and `-Xlinker -rpath` with the folder
that holds `libricemath_algebras_capi.so`.

## Example

This program multiplies two complex numbers and then inverts zero.

```swift
import RiceMathAlgebras

let product = try mul([-1], [1.0, 2.0], [3.0, 4.0])
print("(1 + 2i)(3 + 4i) = \(product)")
do {
    _ = try inverse([-1], [0.0, 0.0])
} catch let error as AlgebraError {
    print("kind: \(error.kind)")
    print("message: \(error.message)")
}
```

```text
(1 + 2i)(3 + 4i) = [-5.0, 10.0]
kind: noValue
message: noValue: the element is 0
```

## How to read an error

A failed call throws `AlgebraError`.
Read `kind` first. The names are `invalidInput`, `noValue`,
`nullPointer`, `panic` and `unknown`.
Then read `field` and `reason`.
`position` is the input index, or -1 when the code has no index.
Some errors also set `expected`, `found`, `index`,
`expectedValue` and `foundValue`.
`message` joins the kind and the reason.

## How to read a standard deviation

Calls such as `mulU` return `UncertainResult`.
`value` is the result.
`covariance` is the covariance matrix, row by row.
`standardDeviations` is the square root of each diagonal entry.
Read `note` with the deviations:

> The standard deviation is one sigma. It is not a sure bound.
> The first derivative leaves out a small second-order term.

## Functions

<!-- swift-function-table: start -->
| Function | Inputs | Result |
| --- | --- | --- |
| `error_kind` | code (unitless) | result (unitless). |
| `error_kind_name` | code (unitless) | result (unitless). |
| `version` | none (unitless) | result (unitless). |
| `basis_product` | gammas, i, j (-1 or 1, unitless) | result (-1 or 1, unitless). |
| `mul` | sig, a, b (unitless) | result (unitless). The uncertain form uses this line. |
| `conj` | sig, a (unitless) | result (unitless). |
| `inverse` | sig, a (unitless) | result (unitless). |
| `div_right` | sig, a, b (unitless) | result (unitless). |
| `div_left` | sig, a, b (unitless) | result (unitless). |
| `commutator` | sig, a, b (unitless) | result (unitless). |
| `associator` | sig, a, b, c (unitless) | result (unitless). |
| `moufang_left` | sig, x, y, z (unitless) | result (unitless). |
| `moufang_right` | sig, x, y, z (unitless) | result (unitless). |
| `moufang_middle` | sig, x, y, z (unitless) | result (unitless). |
| `norm` | sig, a (unitless) | result (unitless). |
| `dual_sin` | x (unitless) | result (unitless). |
| `dual_cos` | x (unitless) | result (unitless). |
| `dual_tan` | x (unitless) | result (unitless). |
| `dual_sinh` | x (unitless) | result (unitless). |
| `dual_cosh` | x (unitless) | result (unitless). |
| `dual_tanh` | x (unitless) | result (unitless). |
| `dual_atan` | x (unitless) | result (unitless). |
| `dual_sqrt` | x (unitless) | result (unitless). |
| `dual_powf` | x, p (unitless) | result (unitless). |
| `dual_asin` | x (unitless) | result (unitless). |
| `dual_acos` | x (unitless) | result (unitless). |
| `dual_asinh` | x (unitless) | result (unitless). |
| `dual_acosh` | x (unitless) | result (unitless). |
| `dual_atanh` | x (unitless) | result (unitless). |
| `dual_exp_m1` | x (unitless) | result (unitless). |
| `dual_ln_1p` | x (unitless) | result (unitless). |
| `exp` | sig, a (dimensionless) | result (dimensionless). |
| `ln` | sig, a (dimensionless) | result (dimensionless). |
| `powf` | sig, a, p (dimensionless) | result (dimensionless). |
| `sin` | sig, a (radians) | result (radians). |
| `cos` | sig, a (radians) | result (radians). |
| `sinh` | sig, a (dimensionless) | result (dimensionless). |
| `cosh` | sig, a (dimensionless) | result (dimensionless). |
| `left_mul_matrix` | sig, a (units of a) | result (units of a). |
| `right_mul_matrix` | sig, a (units of a) | result (units of a). |
| `cross7` | u, v (unitless) | result (unitless). |
| `two_term_zero_divisors` | sig (dimensionless) | result (dimensionless). |
| `is_zero_divisor_pair` | sig, a, b (dimensionless) | result (dimensionless). |
| `is_commutative` | sig (dimensionless) | result (dimensionless). |
| `is_associative` | sig (dimensionless) | result (dimensionless). |
| `is_alternative` | sig (dimensionless) | result (dimensionless). |
| `is_flexible` | sig (dimensionless) | result (dimensionless). |
| `is_composition` | sig (dimensionless) | result (dimensionless). |
| `split_polar` | z (unitless) | result (unitless). |
| `to_null_basis` | z (unitless) | result (unitless). |
| `from_null_basis` | p (unitless) | result (unitless). |
| `split_sqrt` | z (unitless) | result (unitless). |
| `split_sin` | z (radians) | result (radians). |
| `split_cos` | z (radians) | result (radians). |
| `split_quaternion_to_matrix` | q (row-major, unitless) | result (row-major, unitless). |
| `split_quaternion_from_matrix` | m (unitless) | result (unitless). |
| `split_from_polar` | rho, phi (unitless) | result (unitless). |
| `split_quaternion_kind` | q (`int8_t`, unitless) | result (`int8_t`, unitless). |
| `ratio_new` | x (unitless) | result (unitless). |
| `ratio_inverse` | x (unit: inverse of the unit of x) | result (unit: inverse of the unit of x). |
| `exact_mul` | sig, a, b (unit: product of the units) | result (unit: product of the units). |
| `exact_conj` | sig, a (same unit as a) | result (same unit as a). |
| `exact_norm` | sig, a (unit: square of the unit of a) | result (unit: square of the unit of a). |
| `big_ratio_normalize` | x (unitless) | result (unitless). |
| `big_ratio_quotient` | x, y (unitless) | result (unitless). |
| `interval_mul` | sig, a, b (unit: product of the units) | result (unit: product of the units). |
| `interval_inverse` | sig, a (unit: inverse of the unit of a) | result (unit: inverse of the unit of a). |
| `interval_norm` | sig, a (unit: square of the unit of a) | result (unit: square of the unit of a). |
| `bracketing_length` | n (unitless) | result (unitless). |
| `check_expression` | steps, inputCount (unitless) | result (unitless). |
| `left_bracketing` | n (unitless) | result (unitless). |
| `right_bracketing` | n (unitless) | result (unitless). |
| `balanced_bracketing` | n (unitless) | result (unitless). |
| `bracketing_count` | n (unitless) | result (unitless). |
| `next_bracketing` | none (unitless) | result (unitless). |
| `conj_interval` | sig, a (unitless) | result (unitless). |
| `associator_interval` | sig, a, b, c (unitless) | result (unitless). |
| `evaluate_interval` | sig, steps, inputs, inputCount (unitless) | result (unitless). |
| `product_all_orders_interval` | sig, factors, factorCount (unitless) | result (unitless). |
| `quaternion_mul` | a, b (unitless) | result (unitless). |
| `octonion_mul` | a, b (unitless) | result (unitless). |
| `split_octonion_mul` | a, b (unitless) | result (unitless). |
| `rotate` | q, v (units of the angle squared) | result (units of the angle squared). The uncertain form uses this line. |
| `rotation_to_matrix` | q (units of the angle squared) | result (units of the angle squared). |
| `from_axis_angle` | axis, angle (units of the angle squared) | result (units of the angle squared). |
| `angle_between` | a, b (units of the angle squared) | result (units of the angle squared). |
| `slerp` | a, b, t (units of the angle squared) | result (units of the angle squared). |
| `compose_u` | a, ca, b, cb (units of the angle squared) | result (units of the angle squared). The uncertain form uses this line. |
| `inverse_rotation_u` | q, cq (units of the angle squared) | result (units of the angle squared). The uncertain form uses this line. |
| `rotation_from_matrix` | matrix (units of the angle squared) | result (units of the angle squared). |
| `to_axis_angle` | q (units of the angle squared) | result (units of the angle squared). |
| `from_rotation_vector` | vector (units of the angle squared) | result (units of the angle squared). |
| `to_rotation_vector` | q (units of the angle squared) | result (units of the angle squared). |
| `from_euler` | angles, order (units of the angle squared) | result (units of the angle squared). |
| `to_euler` | q, order (units of the angle squared) | result (units of the angle squared). |
| `mean_rotation` | quaternions, weights, n (units of the angle squared) | result (units of the angle squared). |
| `associator_exact` | sig, a, b, c (unit: product of the three units) | result (unit: product of the three units). |
| `inverse_exact` | sig, a (unit: inverse of the unit of a) | result (unit: inverse of the unit of a). |
| `div_right_exact` | sig, a, b (unit: unit of a over unit of b) | result (unit: unit of a over unit of b). |
| `div_left_exact` | sig, a, b (unit: unit of a over unit of b) | result (unit: unit of a over unit of b). |
| `zero_divisor_quartic` | v (unit: fourth power of the unit of v) | result (unit: fourth power of the unit of v). |
| `left_determinant` | v (unit: 16th power of the unit of v) | result (unit: 16th power of the unit of v). |
| `div_right_u` | sig, a, covA, b, covB (unitless) | result (unitless). The uncertain form uses this line. |
| `div_left_u` | sig, a, covA, b, covB (unitless) | result (unitless). The uncertain form uses this line. |
| `evaluate_u` | sig, steps, inputs, covs, inputCount (unitless) | result (unitless). The uncertain form uses this line. |
| `octonion_table_product` | table, i, j (unitless) | result (unitless). |
| `large_work_len` | n (unitless) | result (unitless). |
| `mul_large` | gammas, a, b (unitless) | result (unitless). The float form uses this line. |
| `mul_large_fast` | gammas, a, b (unitless) | result (unitless). The float form uses this line. |
| `mul_large_direct` | gammas, a, b (unitless) | result (unitless). The float form uses this line. |
| `conj_large` | gammas, a (unitless) | result (unitless). The float form uses this line. |
| `norm_large` | gammas, a (unitless) | result (unitless). The float form uses this line. |
| `large_fast_multiplication_count` | gammas (unitless) | result (unitless). |
| `large_multiplication_count` | gammas (unitless) | result (unitless). |
| `is_hurwitz` | x (unitless) | result (unitless). |
| `is_integral_octonion` | order, x (unitless) | result (unitless). |
| `hurwitz_mul` | a, b (unitless) | result (unitless). |
| `hurwitz_norm` | a (unitless) | result (unitless). |
| `integral_octonion_mul` | order, a, b (unitless) | result (unitless). |
| `octonion_norm` | order, a (unitless) | result (unitless). |
| `hurwitz_count` | n (unitless) | result (unitless). |
| `octonion_count` | n (unitless) | result (unitless). |
| `hurwitz_for_each` | n (unitless) | result (unitless). |
| `octonion_for_each` | order, n (unitless) | result (unitless). |
| `hurwitz_unit` | index (unitless) | result (unitless). |
| `octonion_unit` | order, index (unitless) | result (unitless). |
| `hurwitz_nearest` | p (unitless) | result (unitless). |
| `hurwitz_nearest_exact` | num, den (unitless) | result (unitless). |
| `octonion_nearest` | order, p (unitless) | result (unitless). |
| `octonion_nearest_exact` | order, num, den (unitless) | result (unitless). |
| `hurwitz_div_rem_right` | a, b (unitless) | result (unitless). |
| `hurwitz_div_rem_left` | a, b (unitless) | result (unitless). |
| `octonion_div_rem_right` | order, a, b (unitless) | result (unitless). |
| `octonion_div_rem_left` | order, a, b (unitless) | result (unitless). |
| `zero_divisor_work_len` | levels (unitless) | result (unitless). |
| `is_zero_divisor_in` | sig, sideCode, v (unitless) | result (unitless). The float form uses this line. |
| `annihilator_in` | sig, sideCode, v (unitless) | result (unitless). The float form uses this line. |
| `two_term_zero_divisor_count` | levels (unitless) | result (unitless). |
| `two_term_zero_divisor_planes` | levels (unitless) | result (unitless). |
| `annihilator_angles` | v, u (unitless) | result (unitless). |
| `zero_divisor_from_octonions` | a, b (unitless) | result (unitless). |
| `derivation_matrix` | a, b (unitless) | result (unitless). |
| `is_derivation` | m (unitless) | result (unitless). |
| `is_automorphism` | m (unitless) | result (unitless). |
| `derivation_basis` | none (unitless) | result (unitless). |
| `automorphism_from_triple` | u (unitless) | result (unitless). |
| `triality_matrices` | u (unitless) | result (unitless). |
| `triality_identity_holds` | u, x, y (unitless) | result (unitless). |
| `derivation_matrix_i64` | a, b (unitless) | result (unitless). |
| `is_derivation_i64` | m (unitless) | result (unitless). |
| `is_automorphism_i64` | m (unitless) | result (unitless). |
| `derivation_basis_i64` | none (unitless) | result (unitless). |
| `automorphism_from_triple_i64` | u (unitless) | result (unitless). |
| `triality_matrices_i64` | u (unitless) | result (unitless). |
| `triality_identity_holds_i64` | u, x, y (unitless) | result (unitless). |
| `derivation_defect` | m (unitless) | result (unitless). |
| `automorphism_defect` | m (unitless) | result (unitless). |
| `automorphism_from_triple_float` | u, tol (unitless) | result (unitless). |
| `exp_derivation` | d (unitless) | result (unitless). |
<!-- swift-function-table: end -->

### basis_product

**In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.

### conj

**In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.

### mul

**In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.

### norm

**In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.

### associator

**In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.

### commutator

**In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.

### div_left

**In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.

### div_right

**In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.

### inverse

**In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.

### dual_atan

**In plain words:** Gives the angle whose tangent is the number, and its slope.

### dual_cos

**In plain words:** Gives the cosine of a number and its slope.

### dual_cosh

**In plain words:** Gives the hyperbolic cosine of a number and its slope.

### dual_powf

**In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.

### dual_sin

**In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.

### dual_sinh

**In plain words:** Gives the hyperbolic sine of a number and its slope.

### dual_sqrt

**In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.

### dual_tan

**In plain words:** Gives the tangent of a number and its slope.

### dual_tanh

**In plain words:** Gives the hyperbolic tangent of a number and its slope.

### exp

**In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.

### ln

**In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.

### powf

**In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.

### cross7

**In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.

### left_mul_matrix

**In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.

### right_mul_matrix

**In plain words:** Gives the matrix that multiplies by `a` on the right.

### is_alternative

**In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.

### is_associative

**In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.

### is_commutative

**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.

### is_composition

**In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.

### is_flexible

**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

### from_null_basis

**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

### split_from_polar

**In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.

Not in this language: split_from_polar_ratio

### split_polar

**In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.

### to_null_basis

**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

### split_quaternion_from_matrix

**In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.

### split_quaternion_kind

**In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.

### split_quaternion_to_matrix

**In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.

## Release notes

This release adds the Swift package for Linux.
It calls the C library. It has no iPhone or Mac parts.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

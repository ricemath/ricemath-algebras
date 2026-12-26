## Rotations, intervals, exact values and tables

These methods call the functions of `ricemath_algebras_exact.h`. A length that is not right gives an `AlgebrasException` of the kind `INVALID_INPUT` with the name of the argument.

- `Rotate(q, v)`, `RotationToMatrix(q)`, `FromAxisAngle(axis, angle)`, `AngleBetween(a, b)` and `Slerp(a, b, t)` work with a quaternion `[w, x, y, z]`.
- `RotateU`, `ComposeU`, `InverseRotationU` and `MulU` are the forms with an uncertainty (`rm_algebras_rotate_u`, `rm_algebras_compose_u`, `rm_algebras_inverse_rotation_u` and `rm_algebras_mul_u`). Each gives the value and the covariance as an `UncertainResult`.
- `SplitOctonionMul(a, b)` is the fast product of two split octonions.
- `IntervalMul(sig, a, b)` and `IntervalNorm(sig, a)` take an element as an array of `Interval` values and give the bounds.
- `BigRatioQuotient(x, y)` divides two big fractions that are written as text; a zero divisor gives `NO_VALUE`. `RatioInverse(num, den)` gives the exact inverse of a fraction (`BigInteger`, 127 bits at most); zero gives `NO_VALUE`.
- `TableProduct(table, i, j)` gives the sign and the index of the product of two basis elements of the octonions (`rm_algebras_octonion_table_product`).


## Release notes

### Unreleased

- The C# binding calls the C library with source-generated `LibraryImport`.
- It has a method for each function of the C library, one exception class and the loader described above.

See the [full release notes](https://github.com/ricemath/ricemath-algebras/blob/main/CHANGELOG.md).
The binding version follows the version of the C library.

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-algebras/issues).
The source of this binding is in the [csharp folder](https://github.com/ricemath/ricemath-algebras/tree/main/csharp).

## Technical notes

The tests are a console program. They replay results of the C library, check the error values,
check that every function of the header has a method or a reason above, and call the methods from 4 threads.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

# pyrmathalgebras

This package calculates products, norms, inverses, exponentials and logarithms in hypercomplex algebras.
It supports complex numbers, quaternions, octonions, sedenions, split numbers and dual numbers.
It is for engineers and scientists who use these algebras in Python.
All algebras come from the Cayley-Dickson construction, with up to six doublings.
Dual-number functions give forward-mode derivatives.

## Install

```sh
pip install pyrmathalgebras
```

- Python: CPython 3.11 or later. One `abi3` wheel on each platform serves all these versions.
- Wheels: Linux (manylinux, x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (AMD64).
- A wheel has no runtime dependency.

Read the [install guide](https://github.com/ricemath/ricemath-algebras/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-algebras/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-algebras/blob/main/docs/python-notes.md).

## Example

```python
import pyrmathalgebras as algebra

sig = [-1]
a = [3.0, 4.0]
out = [0.0, 0.0]
print(algebra.norm(sig, a))
algebra.inverse(sig, a, out)
print(f"{out[0]:.15g} {out[1]:.15g}")
print(algebra.dual_sqrt([4.0, 1.0]))
```

Output:

```text
25.0
0.12 -0.16
(2.0, 0.25)
```

The signature `sig` selects the algebra.
`[]` selects the real numbers, `[-1]` the complex numbers, and `[-1, -1]` the quaternions.
A signature has at most six integers in {-1, 0, 1}.
An element has exactly `2**len(sig)` coefficients, real coefficient first.
A dual input `[a, b]` gives `[f(a), b*f'(a)]`. Set `b = 1` to get the derivative.

## What you can calculate

- Products and basis: `basis_product`, `mul`, `conj`, `norm`, `left_mul_matrix`, `right_mul_matrix`.
- Division: `inverse`, `div_left`, `div_right`.
- Identities: `commutator`, `associator`, `moufang_left`, `moufang_middle`, `moufang_right`.
- Elementary functions of an element: `exp`, `ln`, `sin`, `cos`, `sinh`, `cosh`, `powf`.
- Dual numbers (forward-mode derivatives): `dual_sin`, `dual_cos`, `dual_tan`, `dual_sinh`,
  `dual_cosh`, `dual_tanh`, `dual_asin`, `dual_acos`, `dual_atan`, `dual_asinh`, `dual_acosh`,
  `dual_atanh`, `dual_sqrt`, `dual_powf`, `dual_exp_m1`, `dual_ln_1p`.
- Split-complex numbers: `split_polar`, `split_from_polar`, `split_sqrt`, `split_sin`,
  `split_cos`, `to_null_basis`, `from_null_basis`.
- Split-quaternions: `split_quaternion_to_matrix`, `split_quaternion_from_matrix`,
  `split_quaternion_kind` (1 elliptic, 0 parabolic, -1 hyperbolic).
- Seven-dimensional cross product: `cross7`.
- Algebra properties: `is_commutative`, `is_associative`, `is_alternative`, `is_flexible`,
  `is_composition`.
- Zero divisors: `two_term_zero_divisors`, `is_zero_divisor_pair`.

Functions with an `out` argument write into that mutable sequence and return `None`.
Fixed-size functions return tuples.
Matrix coefficients are row-major. Basis indices start at zero.

## Errors and number types

All errors of the library are subclasses of `AlgebrasError`:

| Class | Kind | Also inherits |
|---|---|---|
| `InvalidInputError` | 1, invalid_input | `ValueError` |
| `NoValueError` | 2, no_value | `ArithmeticError` |
| `NullPointerError` | 3, null_pointer | `ValueError` |
| `PanicError` | 4, panic | `AlgebrasError` |
| `UnknownError` | 5, unknown_error | `AlgebrasError` |

Each exception has the attributes `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
The package rejects invalid signatures, lengths, indices and non-finite inputs.
Domain errors and checked arithmetic errors raise `NoValueError`.
Argument conversion can also raise `TypeError`, `ValueError` or `OverflowError`.
The package writes an output only when the call succeeds.

Inputs are sequences of numbers. Coefficients are Python `float` values (IEEE 754 binary64).
All coefficients are dimensionless (unit `1`). Angles are in radians (`rad`).

## Accuracy

The Python package calls the same Rust core as the Rust crate, with no other numeric formulas.
Tests replay all fixture rows through Python and compare the binary64 bits with the Rust results.
The Rust fixtures check the mathematics against an independent oracle with exact rational and 60-digit methods.
The worst reported f64 error is 1.898 in units of `epsilon * scale`.
The [validation report](https://github.com/ricemath/ricemath-algebras/blob/main/docs/validation-report.json) covers all 55 functions.
The [Python guide](https://github.com/ricemath/ricemath-algebras/blob/main/docs/python.md) gives the full API.

## Rust core

This package calls the Rust crate [`ricemath-algebras`](https://crates.io/crates/ricemath-algebras).
The wheel holds a compiled pyo3 module and the C library of the crate.

## Licence

`MIT OR Apache-2.0`

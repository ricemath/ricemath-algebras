# pyrmathalgebras

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#vb)

This library does arithmetic with quaternions, octonions, sedenions and other numbers that have more than one part.

- A complex number has 2 parts, a quaternion has 4, an octonion has 8 and a sedenion has 16.
- You use such numbers to describe turns in space, motion in space-time and slopes of curves.
- A game maker uses quaternions to turn a 3D model without a flip.
- A physicist uses split-complex numbers to add speeds that are near the speed of light.
- A programmer uses dual numbers to get the exact slope of a formula.
- The library gives you the product, the inverse, the exponential and more for all these numbers.

This package is for engineers and scientists who use these algebras in Python.
A coefficient is one part of an element.
An element is a list of parts.
An algebra gives rules for adding and multiplying elements.
The Cayley-Dickson construction doubles the number of parts at each step.
This package supports up to six steps, or 64 parts.
An octonion has eight parts.
A sedenion has sixteen parts.
A split-complex number has two parts; its second basis element squares to +1.
A split quaternion has four parts and can be written as a 2 by 2 real matrix.
A dual number carries a value and a slope.
A derivative is the rate at which a function changes.

## Install

```sh
pip install pyrmathalgebras
```

- Python: CPython 3.11 or later. One wheel per platform serves all these versions.
- Wheels: Linux (manylinux, x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (AMD64).
- A wheel has no runtime dependency.

Read the [install guide](https://github.com/ricemath/ricemath-algebras/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-algebras/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-algebras/blob/main/docs/python-notes.md).

Import the package with `import pyrmathalgebras as algebra`.

## Quick start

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

To handle a value with no inverse:

```python
import pyrmathalgebras as algebra

try:
    algebra.inverse([-1], [0.0, 0.0], [0.0, 0.0])
except algebra.NoValueError as error:
    print(type(error).__name__)
    print(error.kind_name)
    print(error.reason)
```

Output:

```text
NoValueError
no_value
the element is 0
```

## Functions

Types below come from `collections.abc`: `Sequence` is a list or tuple of inputs.
`MutableSequence` is a writable list for an output.
`n = 2**len(sig)` is the number of parts.
Most functions with `out` return `None`.
The exception is `two_term_zero_divisors`, which returns a count.
All functions write outputs only on success.
Each output entry holds a Python `float`, except the integer entries of `two_term_zero_divisors`.
Extra output entries stay as they were.
Fixed-size functions return tuples.
A matrix is a rectangular table of numbers.
Matrix entries are in row order: the first row comes first.
A basis element `e_i` has a 1 at index `i` and zeros elsewhere.
Indices start at zero.
Unless a table says otherwise, unit `1` means no physical unit.
An angle in `rad` is in radians.
Rapidity is a size for a space-time boost; it has no unit.
Hyperbolic sine and cosine are the functions `sinh` and `cosh` used for boosts.

All functions can raise the [conversion and system exceptions](#errors) listed below.
Python has no `_f32` forms.

- Products and basis: [`basis_product`](#basis_product), [`mul`](#mul), [`conj`](#conj), [`norm`](#norm), [`left_mul_matrix`](#left_mul_matrix), [`right_mul_matrix`](#right_mul_matrix).
- Division: [`inverse`](#inverse), [`div_left`](#div_left), [`div_right`](#div_right).
- Identities: [`commutator`](#commutator), [`associator`](#associator), [`moufang_left`](#moufang_left), [`moufang_middle`](#moufang_middle), [`moufang_right`](#moufang_right).
- Elementary functions: [`exp`](#exp), [`ln`](#ln), [`sin`](#sin), [`cos`](#cos), [`sinh`](#sinh), [`cosh`](#cosh), [`powf`](#powf).
- Dual numbers and derivatives: [`dual_sin`](#dual_sin), [`dual_cos`](#dual_cos), [`dual_tan`](#dual_tan), [`dual_sinh`](#dual_sinh), [`dual_cosh`](#dual_cosh), [`dual_tanh`](#dual_tanh), [`dual_asin`](#dual_asin), [`dual_acos`](#dual_acos), [`dual_atan`](#dual_atan), [`dual_asinh`](#dual_asinh), [`dual_acosh`](#dual_acosh), [`dual_atanh`](#dual_atanh), [`dual_sqrt`](#dual_sqrt), [`dual_powf`](#dual_powf), [`dual_exp_m1`](#dual_exp_m1), [`dual_ln_1p`](#dual_ln_1p).
- Split-complex numbers: [`split_polar`](#split_polar), [`split_from_polar`](#split_from_polar), [`split_sqrt`](#split_sqrt), [`split_sin`](#split_sin), [`split_cos`](#split_cos), [`to_null_basis`](#to_null_basis), [`from_null_basis`](#from_null_basis).
- Split quaternions: [`split_quaternion_to_matrix`](#split_quaternion_to_matrix), [`split_quaternion_from_matrix`](#split_quaternion_from_matrix), [`split_quaternion_kind`](#split_quaternion_kind).
- Seven-dimensional cross product: [`cross7`](#cross7).
- Algebra properties: [`is_commutative`](#is_commutative), [`is_associative`](#is_associative), [`is_alternative`](#is_alternative), [`is_flexible`](#is_flexible), [`is_composition`](#is_composition).
- Zero divisors: [`two_term_zero_divisors`](#two_term_zero_divisors), [`is_zero_divisor_pair`](#is_zero_divisor_pair).
- Exact values, bounds and fast products (named imports): [`ratio_new`](#ratio_new), [`ratio_inverse`](#ratio_inverse), [`exact_mul`](#exact_mul), [`exact_conj`](#exact_conj), [`exact_norm`](#exact_norm), [`big_ratio_normalize`](#big_ratio_normalize), [`big_ratio_quotient`](#big_ratio_quotient), [`interval_mul`](#interval_mul), [`interval_inverse`](#interval_inverse), [`interval_norm`](#interval_norm), [`quaternion_mul`](#quaternion_mul), [`octonion_mul`](#octonion_mul), [`split_octonion_mul`](#split_octonion_mul).
- Integral octonions, zero divisors and octonion symmetries (named imports): [`is_hurwitz`](#is_hurwitz), [`is_integral_octonion`](#is_integral_octonion), [`hurwitz_mul`](#hurwitz_mul), [`hurwitz_norm`](#hurwitz_norm), [`integral_octonion_mul`](#integral_octonion_mul), [`octonion_norm`](#octonion_norm), [`hurwitz_count`](#hurwitz_count), [`octonion_count`](#octonion_count), [`hurwitz_for_each`](#hurwitz_for_each), [`octonion_for_each`](#octonion_for_each), [`hurwitz_unit`](#hurwitz_unit), [`octonion_unit`](#octonion_unit), [`hurwitz_nearest`](#hurwitz_nearest), [`hurwitz_nearest_exact`](#hurwitz_nearest_exact), [`octonion_nearest`](#octonion_nearest), [`octonion_nearest_exact`](#octonion_nearest_exact), [`hurwitz_div_rem_right`](#hurwitz_div_rem_right), [`hurwitz_div_rem_left`](#hurwitz_div_rem_left), [`octonion_div_rem_right`](#octonion_div_rem_right), [`octonion_div_rem_left`](#octonion_div_rem_left), [`zero_divisor_work_len`](#zero_divisor_work_len), [`is_zero_divisor_in`](#is_zero_divisor_in), [`is_zero_divisor_float_in`](#is_zero_divisor_float_in), [`annihilator_in`](#annihilator_in), [`annihilator_float_in`](#annihilator_float_in), [`two_term_zero_divisor_count`](#two_term_zero_divisor_count), [`two_term_zero_divisor_planes`](#two_term_zero_divisor_planes), [`annihilator_angles`](#annihilator_angles), [`zero_divisor_from_octonions`](#zero_divisor_from_octonions), [`derivation_matrix`](#derivation_matrix), [`is_derivation`](#is_derivation), [`is_automorphism`](#is_automorphism), [`derivation_basis`](#derivation_basis), [`automorphism_from_triple`](#automorphism_from_triple), [`triality_matrices`](#triality_matrices), [`triality_identity_holds`](#triality_identity_holds), [`derivation_matrix_i64`](#derivation_matrix_i64), [`is_derivation_i64`](#is_derivation_i64), [`is_automorphism_i64`](#is_automorphism_i64), [`derivation_basis_i64`](#derivation_basis_i64), [`automorphism_from_triple_i64`](#automorphism_from_triple_i64), [`triality_matrices_i64`](#triality_matrices_i64), [`triality_identity_holds_i64`](#triality_identity_holds_i64), [`derivation_defect`](#derivation_defect), [`automorphism_defect`](#automorphism_defect), [`automorphism_from_triple_float`](#automorphism_from_triple_float), [`exp_derivation`](#exp_derivation).

### basis_product

**In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.

**Call:** `basis_product(sig: Sequence[int], i: int, j: int) -> tuple[int, int]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `i` | `int` | 1 | Basis index | 0 <= index < n |
| `j` | `int` | 1 | Basis index | 0 <= index < n |

**Result:** `tuple[int, int]`, unit `1`: `(sign, index)` with sign -1, 0 or +1 and index `i ^ j`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, or an index is outside 0..n-1. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.basis_product([-1], 1, 1))
```

Output:

```text
(-1, 0)
```

**Method:** Follows the doubling rule block by block.

### mul

**In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.

**Call:** `mul(sig: Sequence[int], a: Sequence[float], b: Sequence[float], out: MutableSequence[float]) -> None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `b` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `out` | `MutableSequence[float]` | 1 | Output buffer | At least n writable entries |

**Result:** `None`; the product is written into `out`. Output coefficients have unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, an element has the wrong length or a nonfinite coefficient, or out is too short. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

out = [0.0] * 2
algebra.mul([-1], [3.0, 4.0], [1.0, 2.0], out)
print(out)
```

Output:

```text
[-5.0, 10.0]
```

**Method:** Applies the Cayley-Dickson doubling rule level by level.

### conj

**In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.

**Call:** `conj(sig: Sequence[int], a: Sequence[float], out: MutableSequence[float]) -> None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `out` | `MutableSequence[float]` | 1 | Output buffer | At least n writable entries |

**Result:** `None`; the conjugate is written into `out`. Output coefficients have unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, an element has the wrong length or a nonfinite coefficient, or out is too short. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

out = [0.0] * 2
algebra.conj([-1], [3.0, 4.0], out)
print(out)
```

Output:

```text
[3.0, -4.0]
```

**Method:** Negates every part except the first.

### inverse

**In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.

**Call:** `inverse(sig: Sequence[int], a: Sequence[float], out: MutableSequence[float]) -> None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers; The norm of `a` must be nonzero. |
| `out` | `MutableSequence[float]` | 1 | Output buffer | At least n writable entries |

**Result:** `None`; the inverse is written into `out`. Output coefficients have unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, an element has the wrong length or a nonfinite coefficient, or out is too short. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): the domain limit in the table fails, or an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

out = [0.0] * 2
algebra.inverse([-1], [3.0, 4.0], out)
print(out)
```

Output:

```text
[0.12, -0.16]
```

**Method:** Divides the conjugate by the norm.

### div_right

**In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.

**Call:** `div_right(sig: Sequence[int], a: Sequence[float], b: Sequence[float], out: MutableSequence[float]) -> None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers; The norm of `b` must be nonzero. |
| `b` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers; The norm of `b` must be nonzero. |
| `out` | `MutableSequence[float]` | 1 | Output buffer | At least n writable entries |

**Result:** `None`; the quotient is written into `out`. Output coefficients have unit `1`.

For algebras where grouping changes a product, this quotient need not solve every multiplication equation.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, an element has the wrong length or a nonfinite coefficient, or out is too short. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): the domain limit in the table fails, or an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

out = [0.0] * 2
algebra.div_right([-1], [3.0, 4.0], [1.0, 2.0], out)
print(out)
```

Output:

```text
[2.2, -0.40000000000000013]
```

**Method:** Multiplies `a` by the inverse of `b`.

### div_left

**In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.

**Call:** `div_left(sig: Sequence[int], a: Sequence[float], b: Sequence[float], out: MutableSequence[float]) -> None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers; The norm of `b` must be nonzero. |
| `b` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers; The norm of `b` must be nonzero. |
| `out` | `MutableSequence[float]` | 1 | Output buffer | At least n writable entries |

**Result:** `None`; the quotient is written into `out`. Output coefficients have unit `1`.

For algebras where grouping changes a product, this quotient need not solve every multiplication equation.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, an element has the wrong length or a nonfinite coefficient, or out is too short. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): the domain limit in the table fails, or an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

out = [0.0] * 2
algebra.div_left([-1], [3.0, 4.0], [1.0, 2.0], out)
print(out)
```

Output:

```text
[2.2, -0.40000000000000013]
```

**Method:** Multiplies the inverse of `b` by `a`.

### commutator

**In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.

**Call:** `commutator(sig: Sequence[int], a: Sequence[float], b: Sequence[float], out: MutableSequence[float]) -> None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `b` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `out` | `MutableSequence[float]` | 1 | Output buffer | At least n writable entries |

**Result:** `None`; writes `a*b - b*a` into `out`. Output coefficients have unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, an element has the wrong length or a nonfinite coefficient, or out is too short. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

out = [0.0] * 2
algebra.commutator([-1], [3.0, 4.0], [1.0, 2.0], out)
print(out)
```

Output:

```text
[0.0, 0.0]
```

**Method:** Computes both products and subtracts.

### associator

**In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.

**Call:** `associator(sig: Sequence[int], a: Sequence[float], b: Sequence[float], c: Sequence[float], out: MutableSequence[float]) -> None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `b` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `c` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `out` | `MutableSequence[float]` | 1 | Output buffer | At least n writable entries |

**Result:** `None`; writes `(a*b)*c - a*(b*c)` into `out`. Output coefficients have unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, an element has the wrong length or a nonfinite coefficient, or out is too short. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

out = [0.0] * 2
algebra.associator([-1], [3.0, 4.0], [1.0, 2.0], [2.0, -1.0], out)
print(out)
```

Output:

```text
[0.0, 0.0]
```

**Method:** Computes both groupings and subtracts.

### moufang_left

**In plain words:** Tells you how far three elements are from the left Moufang rule for grouping products. A zero result means that the rule holds for these inputs.

**Call:** `moufang_left(sig: Sequence[int], x: Sequence[float], y: Sequence[float], z: Sequence[float], out: MutableSequence[float]) -> None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `x` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `y` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `z` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `out` | `MutableSequence[float]` | 1 | Output buffer | At least n writable entries |

**Result:** `None`; writes the difference of the two grouped products into `out`. Output coefficients have unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, an element has the wrong length or a nonfinite coefficient, or out is too short. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

out = [0.0] * 2
algebra.moufang_left([-1], [1.0, 2.0], [2.0, 1.0], [3.0, -1.0], out)
print(out)
```

Output:

```text
[0.0, 0.0]
```

**Method:** Computes `z*(x*(z*y)) - ((z*x)*z)*y` with the stated grouping.

### moufang_right

**In plain words:** Tells you how far three elements are from the right Moufang rule for grouping products. A zero result means that the rule holds for these inputs.

**Call:** `moufang_right(sig: Sequence[int], x: Sequence[float], y: Sequence[float], z: Sequence[float], out: MutableSequence[float]) -> None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `x` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `y` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `z` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `out` | `MutableSequence[float]` | 1 | Output buffer | At least n writable entries |

**Result:** `None`; writes the difference of the two grouped products into `out`. Output coefficients have unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, an element has the wrong length or a nonfinite coefficient, or out is too short. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

out = [0.0] * 2
algebra.moufang_right([-1], [1.0, 2.0], [2.0, 1.0], [3.0, -1.0], out)
print(out)
```

Output:

```text
[0.0, 0.0]
```

**Method:** Computes `x*(z*(y*z)) - ((x*z)*y)*z` with the stated grouping.

### moufang_middle

**In plain words:** Tells you how far three elements are from the middle Moufang rule for grouping products. A zero result means that the rule holds for these inputs.

**Call:** `moufang_middle(sig: Sequence[int], x: Sequence[float], y: Sequence[float], z: Sequence[float], out: MutableSequence[float]) -> None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `x` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `y` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `z` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `out` | `MutableSequence[float]` | 1 | Output buffer | At least n writable entries |

**Result:** `None`; writes the difference of the two grouped products into `out`. Output coefficients have unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, an element has the wrong length or a nonfinite coefficient, or out is too short. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

out = [0.0] * 2
algebra.moufang_middle([-1], [1.0, 2.0], [2.0, 1.0], [3.0, -1.0], out)
print(out)
```

Output:

```text
[0.0, 0.0]
```

**Method:** Computes `(z*x)*(y*z) - (z*(x*y))*z` with the stated grouping.

### norm

**In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.

**Call:** `norm(sig: Sequence[int], a: Sequence[float]) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |

**Result:** `float`, unit `1`: the weighted sum of squared coefficients. It can be zero or negative in split algebras.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, an element has the wrong length or a nonfinite coefficient. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.norm([-1], [3.0, 4.0]))
```

Output:

```text
25.0
```

**Method:** Adds each part squared, weighted by the signature.

### dual_sin

**In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.

**Call:** `dual_sin(x: Sequence[float]) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | rad (angle) | Dual number [value, input slope] | Exactly 2 finite numbers |

**Result:** `tuple[float, float]`: `(f(x[0]), x[1]*f'(x[0]))`. The first entry is the value. The second is the output slope. Set `x[1] = 1` for the derivative. Unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): x has the wrong length. Supply exactly two coefficients.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_sin([0.5, 1.0]))
```

Output:

```text
(0.479425538604203, 0.8775825618903728)
```

**Method:** Uses the rule that the slope of sine is cosine.

### dual_cos

**In plain words:** Gives the cosine of a number and its slope.

**Call:** `dual_cos(x: Sequence[float]) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | rad (angle) | Dual number [value, input slope] | Exactly 2 finite numbers |

**Result:** `tuple[float, float]`: `(f(x[0]), x[1]*f'(x[0]))`. The first entry is the value. The second is the output slope. Set `x[1] = 1` for the derivative. Unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): x has the wrong length. Supply exactly two coefficients.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_cos([0.5, 1.0]))
```

Output:

```text
(0.8775825618903728, -0.479425538604203)
```

**Method:** Uses the rule that the slope of cosine is minus sine.

### dual_tan

**In plain words:** Gives the tangent of a number and its slope.

**Call:** `dual_tan(x: Sequence[float]) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | rad (angle) | Dual number [value, input slope] | Exactly 2 finite numbers |

**Result:** `tuple[float, float]`: `(f(x[0]), x[1]*f'(x[0]))`. The first entry is the value. The second is the output slope. Set `x[1] = 1` for the derivative. Unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): x has the wrong length. Supply exactly two coefficients.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_tan([0.5, 1.0]))
```

Output:

```text
(0.5463024898437905, 1.2984464104095248)
```

**Method:** Uses the rule that the slope of tangent is one plus tangent squared.

### dual_sinh

**In plain words:** Gives the hyperbolic sine of a number and its slope.

**Call:** `dual_sinh(x: Sequence[float]) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | 1 | Dual number [value, input slope] | Exactly 2 finite numbers |

**Result:** `tuple[float, float]`: `(f(x[0]), x[1]*f'(x[0]))`. The first entry is the value. The second is the output slope. Set `x[1] = 1` for the derivative. Unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): x has the wrong length. Supply exactly two coefficients.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_sinh([0.5, 1.0]))
```

Output:

```text
(0.5210953054937474, 1.1276259652063807)
```

**Method:** Uses the rule that the slope of sinh is cosh.

### dual_cosh

**In plain words:** Gives the hyperbolic cosine of a number and its slope.

**Call:** `dual_cosh(x: Sequence[float]) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | 1 | Dual number [value, input slope] | Exactly 2 finite numbers |

**Result:** `tuple[float, float]`: `(f(x[0]), x[1]*f'(x[0]))`. The first entry is the value. The second is the output slope. Set `x[1] = 1` for the derivative. Unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): x has the wrong length. Supply exactly two coefficients.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_cosh([0.5, 1.0]))
```

Output:

```text
(1.1276259652063807, 0.5210953054937474)
```

**Method:** Uses the rule that the slope of cosh is sinh.

### dual_tanh

**In plain words:** Gives the hyperbolic tangent of a number and its slope.

**Call:** `dual_tanh(x: Sequence[float]) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | 1 | Dual number [value, input slope] | Exactly 2 finite numbers |

**Result:** `tuple[float, float]`: `(f(x[0]), x[1]*f'(x[0]))`. The first entry is the value. The second is the output slope. Set `x[1] = 1` for the derivative. Unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): x has the wrong length. Supply exactly two coefficients.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_tanh([0.5, 1.0]))
```

Output:

```text
(0.46211715726000974, 0.7864477329659276)
```

**Method:** Uses the rule that the slope of tanh is one minus tanh squared.

### dual_atan

**In plain words:** Gives the angle whose tangent is the number, and its slope.

**Call:** `dual_atan(x: Sequence[float]) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | 1 | Dual number [value, input slope] | Exactly 2 finite numbers |

**Result:** `tuple[float, float]`: `(f(x[0]), x[1]*f'(x[0]))`. The first entry is the value. The second is the output slope. Set `x[1] = 1` for the derivative. Unit `1`; the first entry is in radians.

**Errors:**

- `InvalidInputError` (also `ValueError`): x has the wrong length. Supply exactly two coefficients.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_atan([0.5, 1.0]))
```

Output:

```text
(0.4636476090008061, 0.8)
```

**Method:** Uses the rule that the slope of arctangent is one over one plus the square.

### dual_sqrt

**In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.

**Call:** `dual_sqrt(x: Sequence[float]) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | 1 | Dual number [value, input slope] | Exactly 2 finite numbers; `x[0] > 0`. |

**Result:** `tuple[float, float]`: `(f(x[0]), x[1]*f'(x[0]))`. The first entry is the value. The second is the output slope. Set `x[1] = 1` for the derivative. Unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): x has the wrong length. Supply exactly two coefficients.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): the domain limit in the table fails, or an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_sqrt([4.0, 1.0]))
```

Output:

```text
(2.0, 0.25)
```

**Method:** Uses the rule that the slope of the square root is one over twice the root.

### dual_powf

**In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.

**Call:** `dual_powf(x: Sequence[float], p: float) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | 1 | Dual number [value, input slope] | Exactly 2 finite numbers; `x[0] > 0`. |
| `p` | `float` | 1 | Real exponent | Finite; `x[0] > 0`. |

**Result:** `tuple[float, float]`: `(f(x[0]), x[1]*f'(x[0]))`. The first entry is the value. The second is the output slope. Set `x[1] = 1` for the derivative. Unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): x has the wrong length. Supply exactly two coefficients.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): the domain limit in the table fails, or an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_powf([4.0, 1.0], 0.5))
```

Output:

```text
(2.0, 0.25)
```

**Method:** Uses the power rule for the slope.

### dual_asin

**In plain words:** Gives the angle whose sine is the value and its slope.

**Call:** `dual_asin(x: Sequence[float]) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | 1 | Dual number [value, input slope] | Exactly 2 finite numbers; `-1 < x[0] < 1`. |

**Result:** `tuple[float, float]`: `(f(x[0]), x[1]*f'(x[0]))`. The first entry is the value. The second is the output slope. Set `x[1] = 1` for the derivative. Unit `1`; the first entry is in radians.

**Errors:**

- `InvalidInputError` (also `ValueError`): x has the wrong length. Supply exactly two coefficients.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): the domain limit in the table fails, or an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_asin([0.5, 1.0]))
```

Output:

```text
(0.5235987755982989, 1.1547005383792517)
```

**Method:** Uses the derivative `1/sqrt((1-a)*(1+a))` at `a = x[0]`.

### dual_acos

**In plain words:** Gives the angle whose cosine is the value and its slope.

**Call:** `dual_acos(x: Sequence[float]) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | 1 | Dual number [value, input slope] | Exactly 2 finite numbers; `-1 < x[0] < 1`. |

**Result:** `tuple[float, float]`: `(f(x[0]), x[1]*f'(x[0]))`. The first entry is the value. The second is the output slope. Set `x[1] = 1` for the derivative. Unit `1`; the first entry is in radians.

**Errors:**

- `InvalidInputError` (also `ValueError`): x has the wrong length. Supply exactly two coefficients.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): the domain limit in the table fails, or an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_acos([0.5, 1.0]))
```

Output:

```text
(1.0471975511965976, -1.1547005383792517)
```

**Method:** Uses the derivative `-1/sqrt((1-a)*(1+a))` at `a = x[0]`.

### dual_asinh

**In plain words:** Gives the inverse hyperbolic sine and its slope.

**Call:** `dual_asinh(x: Sequence[float]) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | 1 | Dual number [value, input slope] | Exactly 2 finite numbers |

**Result:** `tuple[float, float]`: `(f(x[0]), x[1]*f'(x[0]))`. The first entry is the value. The second is the output slope. Set `x[1] = 1` for the derivative. Unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): x has the wrong length. Supply exactly two coefficients.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_asinh([0.5, 1.0]))
```

Output:

```text
(0.48121182505960347, 0.8944271909999159)
```

**Method:** Uses a stable logarithm for the value and `1/hypot(1,a)` for the derivative.

### dual_acosh

**In plain words:** Gives the inverse hyperbolic cosine and its slope.

**Call:** `dual_acosh(x: Sequence[float]) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | 1 | Dual number [value, input slope] | Exactly 2 finite numbers; `x[0] > 1`. |

**Result:** `tuple[float, float]`: `(f(x[0]), x[1]*f'(x[0]))`. The first entry is the value. The second is the output slope. Set `x[1] = 1` for the derivative. Unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): x has the wrong length. Supply exactly two coefficients.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): the domain limit in the table fails, or an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_acosh([4.0, 1.0]))
```

Output:

```text
(2.0634370688955608, 0.2581988897471611)
```

**Method:** Uses a stable logarithm for the value and `1/(sqrt(a-1)*sqrt(a+1))` for the derivative.

### dual_atanh

**In plain words:** Gives the inverse hyperbolic tangent and its slope.

**Call:** `dual_atanh(x: Sequence[float]) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | 1 | Dual number [value, input slope] | Exactly 2 finite numbers; `-1 < x[0] < 1`. |

**Result:** `tuple[float, float]`: `(f(x[0]), x[1]*f'(x[0]))`. The first entry is the value. The second is the output slope. Set `x[1] = 1` for the derivative. Unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): x has the wrong length. Supply exactly two coefficients.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): the domain limit in the table fails, or an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_atanh([0.5, 1.0]))
```

Output:

```text
(0.5493061443340548, 1.3333333333333333)
```

**Method:** Uses the inverse hyperbolic tangent and the derivative `1/(1-a*a)`.

### dual_exp_m1

**In plain words:** Gives the exponential minus one and its slope.

**Call:** `dual_exp_m1(x: Sequence[float]) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | 1 | Dual number [value, input slope] | Exactly 2 finite numbers |

**Result:** `tuple[float, float]`: `(f(x[0]), x[1]*f'(x[0]))`. The first entry is the value. The second is the output slope. Set `x[1] = 1` for the derivative. Unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): x has the wrong length. Supply exactly two coefficients.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_exp_m1([0.5, 1.0]))
```

Output:

```text
(0.6487212707001282, 1.6487212707001282)
```

**Method:** Uses `expm1(a)` for the value and `exp(a)` for the derivative.

### dual_ln_1p

**In plain words:** Gives the natural logarithm of one plus the value and its slope.

**Call:** `dual_ln_1p(x: Sequence[float]) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | 1 | Dual number [value, input slope] | Exactly 2 finite numbers; `x[0] > -1`. |

**Result:** `tuple[float, float]`: `(f(x[0]), x[1]*f'(x[0]))`. The first entry is the value. The second is the output slope. Set `x[1] = 1` for the derivative. Unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): x has the wrong length. Supply exactly two coefficients.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): the domain limit in the table fails, or an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_ln_1p([0.5, 1.0]))
```

Output:

```text
(0.4054651081081644, 0.6666666666666666)
```

**Method:** Uses `log1p(a)` for the value and `1/(1+a)` for the derivative.

### exp

**In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.

**Call:** `exp(sig: Sequence[int], a: Sequence[float], out: MutableSequence[float]) -> None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `out` | `MutableSequence[float]` | 1 | Output buffer | At least n writable entries |

**Result:** `None`; the exponential is written into `out`. Output coefficients have unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, an element has the wrong length or a nonfinite coefficient, or out is too short. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

out = [0.0] * 2
algebra.exp([-1], [3.0, 4.0], out)
print(out)
```

Output:

```text
[-13.128783081462158, -15.200784463067954]
```

**Method:** Splits the element into its real and other parts and uses the series of each part.

### ln

**In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.

**Call:** `ln(sig: Sequence[int], a: Sequence[float], out: MutableSequence[float]) -> None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers; a positive real input is valid; zero and negative real inputs are not. For other elements, the principal real logarithm must exist. |
| `out` | `MutableSequence[float]` | 1 | Output buffer | At least n writable entries |

**Result:** `None`; the logarithm is written into `out`. Output coefficients have unit `1`.

For a general element, write `a = r + v`, where `r = a[0]` and `v` has real part zero.
Let `q` be the norm of `v`.
For `q > 0`, a nonzero vector part has a principal logarithm.
For `q < 0`, require `r > sqrt(-q)`.
For `q = 0`, require `r > 0`.
The principal logarithm chooses one value when several logarithms could exist.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, an element has the wrong length or a nonfinite coefficient, or out is too short. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): the domain limit in the table fails, or an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

out = [0.0] * 2
algebra.ln([-1], [3.0, 4.0], out)
print(out)
```

Output:

```text
[1.6094379124341003, 0.9272952180016122]
```

**Method:** Splits the element into its real and other parts and uses the log of the size and the angle.

### powf

**In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.

**Call:** `powf(sig: Sequence[int], a: Sequence[float], p: float, out: MutableSequence[float]) -> None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers; the [logarithm limits](#ln) apply, including when `p = 0`. |
| `p` | `float` | 1 | Real exponent | Finite |
| `out` | `MutableSequence[float]` | 1 | Output buffer | At least n writable entries |

**Result:** `None`; the power `a**p` is written into `out`. Output coefficients have unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, an element has the wrong length or a nonfinite coefficient, or out is too short. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): the domain limit in the table fails, or an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

out = [0.0] * 2
algebra.powf([-1], [3.0, 4.0], 0.5, out)
print(out)
```

Output:

```text
[2.0, 1.0]
```

**Method:** Computes `exp(p * ln(a))`.

### sin

**In plain words:** Gives the sine of an element of the selected algebra.

**Call:** `sin(sig: Sequence[int], a: Sequence[float], out: MutableSequence[float]) -> None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[float]` | rad (angle) | Element coefficients | Exactly n finite numbers |
| `out` | `MutableSequence[float]` | 1 | Output buffer | At least n writable entries |

**Result:** `None`; writes the sine of `a` into `out`. Output coefficients have unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, an element has the wrong length or a nonfinite coefficient, or out is too short. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

out = [0.0] * 2
algebra.sin([-1], [3.0, 4.0], out)
print(out)
```

Output:

```text
[3.853738037919377, -27.016813258003932]
```

**Method:** Splits the element into its real and other parts and uses circular or hyperbolic functions according to the square of the other part.

### cos

**In plain words:** Gives the cosine of an element of the selected algebra.

**Call:** `cos(sig: Sequence[int], a: Sequence[float], out: MutableSequence[float]) -> None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[float]` | rad (angle) | Element coefficients | Exactly n finite numbers |
| `out` | `MutableSequence[float]` | 1 | Output buffer | At least n writable entries |

**Result:** `None`; writes the cosine of `a` into `out`. Output coefficients have unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, an element has the wrong length or a nonfinite coefficient, or out is too short. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

out = [0.0] * 2
algebra.cos([-1], [3.0, 4.0], out)
print(out)
```

Output:

```text
[-27.034945603074224, -3.851153334811777]
```

**Method:** Splits the element into its real and other parts and uses circular or hyperbolic functions according to the square of the other part.

### sinh

**In plain words:** Gives the hyperbolic sine of an element of the selected algebra.

**Call:** `sinh(sig: Sequence[int], a: Sequence[float], out: MutableSequence[float]) -> None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `out` | `MutableSequence[float]` | 1 | Output buffer | At least n writable entries |

**Result:** `None`; writes the hyperbolic sine of `a` into `out`. Output coefficients have unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, an element has the wrong length or a nonfinite coefficient, or out is too short. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

out = [0.0] * 2
algebra.sinh([-1], [3.0, 4.0], out)
print(out)
```

Output:

```text
[-6.5481200409110025, -7.61923172032141]
```

**Method:** Splits the element into its real and other parts and uses circular or hyperbolic functions according to the square of the other part.

### cosh

**In plain words:** Gives the hyperbolic cosine of an element of the selected algebra.

**Call:** `cosh(sig: Sequence[int], a: Sequence[float], out: MutableSequence[float]) -> None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `out` | `MutableSequence[float]` | 1 | Output buffer | At least n writable entries |

**Result:** `None`; writes the hyperbolic cosine of `a` into `out`. Output coefficients have unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, an element has the wrong length or a nonfinite coefficient, or out is too short. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

out = [0.0] * 2
algebra.cosh([-1], [3.0, 4.0], out)
print(out)
```

Output:

```text
[-6.580663040551157, -7.581552742746545]
```

**Method:** Splits the element into its real and other parts and uses circular or hyperbolic functions according to the square of the other part.

### left_mul_matrix

**In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.

**Call:** `left_mul_matrix(sig: Sequence[int], a: Sequence[float], out: MutableSequence[float]) -> None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `out` | `MutableSequence[float]` | 1 | Output buffer | At least n*n writable entries |

**Result:** `None`; the matrix in row order is written into `out`. Output coefficients have unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, an element has the wrong length or a nonfinite coefficient, or out is too short. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

out = [0.0] * 4
algebra.left_mul_matrix([-1], [3.0, 4.0], out)
print(out)
```

Output:

```text
[3.0, -4.0, 4.0, 3.0]
```

**Method:** Fills each column with the product of `a` and one basic block.

### right_mul_matrix

**In plain words:** Gives the matrix that multiplies by `a` on the right.

**Call:** `right_mul_matrix(sig: Sequence[int], a: Sequence[float], out: MutableSequence[float]) -> None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `out` | `MutableSequence[float]` | 1 | Output buffer | At least n*n writable entries |

**Result:** `None`; the matrix in row order is written into `out`. Output coefficients have unit `1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, an element has the wrong length or a nonfinite coefficient, or out is too short. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

out = [0.0] * 4
algebra.right_mul_matrix([-1], [3.0, 4.0], out)
print(out)
```

Output:

```text
[3.0, -4.0, 4.0, 3.0]
```

**Method:** Fills each column with the product of one basic block and `a`.

### cross7

**In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.

**Call:** `cross7(u: Sequence[float], v: Sequence[float]) -> tuple[float, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Sequence[float]` | 1 | First vector, e1 to e7 | Exactly 7 finite numbers |
| `v` | `Sequence[float]` | 1 | Second vector, e1 to e7 | Exactly 7 finite numbers |

**Result:** `tuple[float, ...]`, unit `1`: seven cross-product coefficients in order `e1` to `e7`.

**Errors:**

- `ValueError`: a sequence has the wrong length. Supply the exact length in the table.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.cross7([1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0]))
```

Output:

```text
(0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0)
```

**Method:** Takes the imaginary part of the octonion product of `(0, u)` and `(0, v)`.

### two_term_zero_divisors

**In plain words:** Finds pairs of elements with two parts each whose product is zero.

**Call:** `two_term_zero_divisors(sig: Sequence[int], out: MutableSequence[Sequence[int]]) -> int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `out` | `MutableSequence[Sequence[int]]` | 1 | Buffer for pairs | Any length, including zero; each entry has six integers in -128 to 127 |

**Result:** `int`, unit `1`: total number of ordered pairs, even if the buffer is short.
Writes the available prefix of `out`; extra entries stay as they were.
Each entry `(i, j, s, k, l, t)` means `(e_i + s*e_j)*(e_k + t*e_l) = 0`.
Indices `i < j` and `k < l` are in `0..n-1`; signs `s` and `t` are +1 or -1.
This search finds only two-term pairs.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

out = [(0, 0, 0, 0, 0, 0)] * 2
print(algebra.two_term_zero_divisors([1], out))
print(out)
```

Output:

```text
2
[(0, 1, 1, 0, 1, -1), (0, 1, -1, 0, 1, 1)]
```

**Method:** Enumerates pairs of two basis terms and checks their four product terms exactly.

### is_zero_divisor_pair

**In plain words:** Tells you if two nonzero elements give zero when you multiply them in the given order.

**Call:** `is_zero_divisor_pair(sig: Sequence[int], a: Sequence[float], b: Sequence[float]) -> bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |
| `b` | `Sequence[float]` | 1 | Element coefficients | Exactly n finite numbers |

**Result:** `bool`, unit `1`: `True` when the stated property holds; otherwise `False`. Either zero operand gives `False`. The check uses exact float zero, with no tolerance.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1, an element has the wrong length or a nonfinite coefficient. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.is_zero_divisor_pair([1], [1.0, 1.0], [1.0, -1.0]))
```

Output:

```text
True
```

**Method:** Checks that both elements are nonzero and that the ordered product is exactly zero.

### is_commutative

**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.

**Call:** `is_commutative(sig: Sequence[int]) -> bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |

**Result:** `bool`, unit `1`: `True` when the stated property holds; otherwise `False`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.is_commutative([-1]))
```

Output:

```text
True
```

**Method:** Checks every pair of basic blocks.

### is_associative

**In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.

**Call:** `is_associative(sig: Sequence[int]) -> bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |

**Result:** `bool`, unit `1`: `True` when the stated property holds; otherwise `False`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.is_associative([-1]))
```

Output:

```text
True
```

**Method:** Checks every triple of basic blocks.

### is_alternative

**In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.

**Call:** `is_alternative(sig: Sequence[int]) -> bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |

**Result:** `bool`, unit `1`: `True` when the stated property holds; otherwise `False`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.is_alternative([-1]))
```

Output:

```text
True
```

**Method:** Checks the alternative law on the basic blocks.

### is_flexible

**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

**Call:** `is_flexible(sig: Sequence[int]) -> bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |

**Result:** `bool`, unit `1`: `True` when the stated property holds; otherwise `False`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.is_flexible([-1]))
```

Output:

```text
True
```

**Method:** Checks the flexible law on the basic blocks.

### is_composition

**In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.

**Call:** `is_composition(sig: Sequence[int]) -> bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |

**Result:** `bool`, unit `1`: `True` when the stated property holds; otherwise `False`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is too long or contains a value other than -1, 0 or 1. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.is_composition([-1]))
```

Output:

```text
True
```

**Method:** Checks the composition law on the basic blocks.

### split_polar

**In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.

**Call:** `split_polar(z: Sequence[float]) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Sequence[float]` | 1 | Split-complex [real part, split part] | Exactly 2 finite numbers; `z[0] > abs(z[1])`. |

**Result:** `tuple[float, float]`, unit `1`: `(rho, phi)`, the positive radius and rapidity.

**Errors:**

- `ValueError`: a sequence has the wrong length. Supply the exact length in the table.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): the domain limit in the table fails, or an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.split_polar([3.0, 1.0]))
```

Output:

```text
(2.8284271247461903, 0.34657359027997264)
```

**Method:** `rho` is the square root of `z0^2 - z1^2`, and `phi` is the inverse hyperbolic tangent of `z1 / z0`.

### split_from_polar

**In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.

**Call:** `split_from_polar(rho: float, phi: float) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `float` | 1 | Radius | Finite and >= 0 |
| `phi` | `float` | 1 | Rapidity | Finite |

**Result:** `tuple[float, float]`, unit `1`: `(rho*cosh(phi), rho*sinh(phi))`, the real and split parts.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input is NaN or infinite or rho is negative. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.split_from_polar(2.0, 0.5))
```

Output:

```text
(2.2552519304127614, 1.0421906109874948)
```

**Method:** Multiplies the radius by the hyperbolic cosine and sine of the rapidity.

### to_null_basis

**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

**Call:** `to_null_basis(z: Sequence[float]) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Sequence[float]` | 1 | Split-complex [real part, split part] | Exactly 2 finite numbers |

**Result:** `tuple[float, float]`, unit `1`: `(z0+z1, z0-z1)`, the two light-like coefficients.

**Errors:**

- `ValueError`: a sequence has the wrong length. Supply the exact length in the table.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.to_null_basis([3.0, 1.0]))
```

Output:

```text
(4.0, 2.0)
```

**Method:** Adds and subtracts the two parts.

### from_null_basis

**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

**Call:** `from_null_basis(p: Sequence[float]) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Sequence[float]` | 1 | Null-basis [p0, p1] | Exactly 2 finite numbers |

**Result:** `tuple[float, float]`, unit `1`: `((p0+p1)/2, (p0-p1)/2)`, the real and split parts.

**Errors:**

- `ValueError`: a sequence has the wrong length. Supply the exact length in the table.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.from_null_basis([4.0, 2.0]))
```

Output:

```text
(3.0, 1.0)
```

**Method:** Adds and subtracts the two parts, then halves them.

### split_sqrt

**In plain words:** Gives the square root of a split-complex number, including the boundary where its norm is zero.

**Call:** `split_sqrt(z: Sequence[float]) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Sequence[float]` | 1 | Split-complex [real part, split part] | Exactly 2 finite numbers; `z[0] >= abs(z[1])`. |

**Result:** `tuple[float, float]`, unit `1`: the real and split parts of the result, in that order.

**Errors:**

- `ValueError`: a sequence has the wrong length. Supply the exact length in the table.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): the domain limit in the table fails, or an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.split_sqrt([3.0, 1.0]))
```

Output:

```text
(1.7071067811865475, 0.2928932188134525)
```

**Method:** Takes the nonnegative square roots in the null basis and converts back.

### split_sin

**In plain words:** Gives the sine of a split-complex number.

**Call:** `split_sin(z: Sequence[float]) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Sequence[float]` | rad (angle) | Split-complex [real part, split part] | Exactly 2 finite numbers |

**Result:** `tuple[float, float]`, unit `1`: the real and split parts of the result, in that order.

**Errors:**

- `ValueError`: a sequence has the wrong length. Supply the exact length in the table.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.split_sin([3.0, 1.0]))
```

Output:

```text
(0.07624746575887673, -0.833049961066805)
```

**Method:** Computes `(sin(z0)*cos(z1), cos(z0)*sin(z1))`.

### split_cos

**In plain words:** Gives the cosine of a split-complex number.

**Call:** `split_cos(z: Sequence[float]) -> tuple[float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Sequence[float]` | rad (angle) | Split-complex [real part, split part] | Exactly 2 finite numbers |

**Result:** `tuple[float, float]`, unit `1`: the real and split parts of the result, in that order.

**Errors:**

- `ValueError`: a sequence has the wrong length. Supply the exact length in the table.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.split_cos([3.0, 1.0]))
```

Output:

```text
(-0.5348952287053772, -0.11874839215823475)
```

**Method:** Computes `(cos(z0)*cos(z1), -sin(z0)*sin(z1))`.

### split_quaternion_to_matrix

**In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.

**Call:** `split_quaternion_to_matrix(q: Sequence[float]) -> tuple[float, float, float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `Sequence[float]` | 1 | Split quaternion [q0, q1, q2, q3] | Exactly 4 finite numbers |

**Result:** `tuple[float, float, float, float]`, unit `1`: `(m00, m01, m10, m11)`, the two rows of the real matrix.

**Errors:**

- `ValueError`: a sequence has the wrong length. Supply the exact length in the table.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.split_quaternion_to_matrix([1.0, 2.0, 0.5, 0.25]))
```

Output:

```text
(1.25, 2.5, -1.5, 0.75)
```

**Method:** Puts sums and differences of the four parts in the matrix cells.

### split_quaternion_from_matrix

**In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.

**Call:** `split_quaternion_from_matrix(m: Sequence[float]) -> tuple[float, float, float, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `Sequence[float]` | 1 | 2 by 2 matrix [m00, m01, m10, m11] | Exactly 4 finite numbers |

**Result:** `tuple[float, float, float, float]`, unit `1`: `(q0, q1, q2, q3)`, real part first.

**Errors:**

- `ValueError`: a sequence has the wrong length. Supply the exact length in the table.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.split_quaternion_from_matrix([2.0, 1.0, 3.0, 4.0]))
```

Output:

```text
(3.0, -1.0, 2.0, -1.0)
```

**Method:** Adds and subtracts matrix cells and halves them.

### split_quaternion_kind

**In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.

**Call:** `split_quaternion_kind(q: Sequence[float]) -> int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `Sequence[float]` | 1 | Split quaternion [q0, q1, q2, q3] | Exactly 4 finite numbers |

**Result:** `int`, unit `1`: 1 for elliptic (positive vector square test), 0 for parabolic (zero), -1 for hyperbolic (negative). The test is `q1*q1-q2*q2-q3*q3`.

**Errors:**

- `ValueError`: a sequence has the wrong length. Supply the exact length in the table.
- `InvalidInputError` (also `ValueError`): an input is NaN or infinite. Use finite inputs within the limits.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result. Correct the domain or reduce the input size.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.split_quaternion_kind([1.0, 2.0, 0.5, 0.25]))
```

Output:

```text
1
```

**Method:** Takes the sign of `q1^2 - q2^2 - q3^2`.

### ratio_new

**In plain words:** Builds an exact fraction in lowest terms.

**Call:** `ratio_new(numerator: int, denominator: int) -> _Fraction`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `numerator` | `int` | 1 | Top of the fraction | Fits a 64-bit signed integer |
| `denominator` | `int` | 1 | Bottom of the fraction | Nonzero; fits a 64-bit signed integer |

**Result:** `fractions.Fraction`, unit `1`: numerator over denominator, in lowest terms with a positive denominator.

**Errors:**

- `InvalidInputError` (also `ValueError`): the denominator is zero or a value does not fit. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): the reduced value does not fit.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.ratio_new(6, -4))
```

Output:

```text
-3/2
```

**Method:** Divides both numbers by their greatest common divisor and moves the sign to the top.

### ratio_inverse

**In plain words:** Gives the exact reciprocal of a fraction.

**Call:** `ratio_inverse(x: _Fraction | int) -> _Fraction`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `_Fraction | int` | 1 | Fraction to invert | Nonzero |

**Result:** `fractions.Fraction`, unit `1/unit of x`: 1 divided by x.

**Errors:**

- `InvalidInputError` (also `ValueError`): x does not fit. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): x is zero or the result does not fit.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

from fractions import Fraction

print(algebra.ratio_inverse(Fraction(2, 3)))
```

Output:

```text
3/2
```

**Method:** Swaps the top and the bottom and keeps the sign on the top.

### exact_mul

**In plain words:** Multiplies two elements of the same algebra with no rounding.

**Call:** `exact_mul(sig: Sequence[int], a: _Q, b: _Q) -> list[_Fraction]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `_Q` | 1 | Exact element coefficients | Exactly n integers or fractions |
| `b` | `_Q` | 1 | Exact element coefficients | Exactly n integers or fractions |

**Result:** `list[fractions.Fraction]` of n entries, unit `1`: the exact product.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is invalid or an element has the wrong length. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an exact value does not fit.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.exact_mul([-1], [1, 2], [3, 4]))
```

Output:

```text
[Fraction(-5, 1), Fraction(10, 1)]
```

**Method:** Applies the Cayley-Dickson doubling rule with exact fractions.

### exact_conj

**In plain words:** Gives the exact conjugate of an element.

**Call:** `exact_conj(sig: Sequence[int], a: _Q) -> list[_Fraction]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `_Q` | 1 | Exact element coefficients | Exactly n integers or fractions |

**Result:** `list[fractions.Fraction]` of n entries, unit `1`: the conjugate.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is invalid or the element has the wrong length. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.exact_conj([-1], [1, 2]))
```

Output:

```text
[Fraction(1, 1), Fraction(-2, 1)]
```

**Method:** Keeps the first part and negates all others.

### exact_norm

**In plain words:** Gives the exact squared size of an element.

**Call:** `exact_norm(sig: Sequence[int], a: _Q) -> _Fraction`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `_Q` | 1 | Exact element coefficients | Exactly n integers or fractions |

**Result:** `fractions.Fraction`, unit `1`: the weighted sum of squared coefficients.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is invalid or the element has the wrong length. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an exact value does not fit.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.exact_norm([-1], [3, 4]))
```

Output:

```text
25
```

**Method:** Adds each part squared, weighted by the signature.

### big_ratio_normalize

**In plain words:** Reduces a fraction of any size to lowest terms.

**Call:** `big_ratio_normalize(x: str) -> _Fraction`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `str` | 1 | Decimal text `p/q` or `p` | Integers of any size; q positive |

**Result:** `fractions.Fraction`, unit `1`: x in lowest terms.

**Errors:**

- `InvalidInputError` (also `ValueError`): x is not decimal text of a fraction or q is not positive. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.big_ratio_normalize("12/18"))
```

Output:

```text
2/3
```

**Method:** Divides both parts by their greatest common divisor, with big integers.

### big_ratio_quotient

**In plain words:** Divides one fraction of any size by another, exactly.

**Call:** `big_ratio_quotient(x: str, y: str) -> _Fraction`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `str` | 1 | Decimal text `p/q` or `p` | Integers of any size |
| `y` | `str` | 1 | Decimal text `p/q` or `p` | Nonzero |

**Result:** `fractions.Fraction`, unit `1`: x divided by y in lowest terms.

**Errors:**

- `InvalidInputError` (also `ValueError`): a text is not a decimal fraction. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): y is zero.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.big_ratio_quotient("1", "3"))
```

Output:

```text
1/3
```

**Method:** Multiplies x by the inverse of y and reduces, with big integers.

### interval_mul

**In plain words:** Multiplies two bounded elements and gives bounds for the product.

**Call:** `interval_mul(sig: Sequence[int], a: Sequence[_Pair], b: Sequence[_Pair]) -> list[_Pair]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[_Pair]` | 1 | Interval coefficients, each (low, high) | Exactly n finite pairs with low at most high |
| `b` | `Sequence[_Pair]` | 1 | Interval coefficients, each (low, high) | Exactly n finite pairs with low at most high |

**Result:** `list[tuple[float, float]]` of n pairs, unit `1`: each pair holds the product part for every choice of values inside a and b.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is invalid, a length is wrong, a bound is nonfinite or low is above high. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): a bound has no finite result.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.interval_mul([-1], [(1.0, 2.0), (0.0, 0.0)], [(3.0, 4.0), (0.0, 0.0)]))
```

Output:

```text
[(3.0, 8.0), (0.0, 0.0)]
```

**Method:** Rounds each bound outward after every step of the doubling rule.

### interval_inverse

**In plain words:** Gives bounds for the inverse of a bounded element.

**Call:** `interval_inverse(sig: Sequence[int], a: Sequence[_Pair]) -> list[_Pair]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[_Pair]` | 1 | Interval coefficients, each (low, high) | Exactly n finite pairs with low at most high |

**Result:** `list[tuple[float, float]]` of n pairs, unit `1/unit of a`: bounds that hold the inverse of every value inside a.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is invalid, the length is wrong or a bound is invalid. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): the norm bound holds zero.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.interval_inverse([-1], [(3.0, 3.0), (4.0, 4.0)]))
```

Output:

```text
[(0.11999999999999997, 0.12000000000000002), (-0.16000000000000003, -0.15999999999999998)]
```

**Method:** Divides the conjugate by the norm, with outward rounding.

### interval_norm

**In plain words:** Gives bounds for the squared size of a bounded element.

**Call:** `interval_norm(sig: Sequence[int], a: Sequence[_Pair]) -> _Pair`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[_Pair]` | 1 | Interval coefficients, each (low, high) | Exactly n finite pairs with low at most high |

**Result:** `tuple[float, float]`, unit `1`: low and high bound of the norm.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is invalid, the length is wrong or a bound is invalid. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.interval_norm([-1], [(3.0, 3.0), (4.0, 4.0)]))
```

Output:

```text
(25.0, 25.0)
```

**Method:** Adds the weighted squares of the parts, with outward rounding.

### quaternion_mul

**In plain words:** Multiplies two quaternions with a fixed table, which is faster than `mul`.

**Call:** `quaternion_mul(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[float]` | 1 | Element coefficients | Exactly 4 finite numbers |
| `b` | `Sequence[float]` | 1 | Element coefficients | Exactly 4 finite numbers |

**Result:** `tuple[float, ...]` of 4 numbers, unit `1`: the product, with the same bits as `mul` on the matching signature.

**Errors:**

- `InvalidInputError` (also `ValueError`): a length is wrong or a coefficient is nonfinite. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.quaternion_mul([0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]))
```

Output:

```text
(0.0, 0.0, 0.0, 1.0)
```

**Method:** Applies the multiplication table of the algebra directly.

### octonion_mul

**In plain words:** Multiplies two octonions with a fixed table, which is faster than `mul`.

**Call:** `octonion_mul(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[float]` | 1 | Element coefficients | Exactly 8 finite numbers |
| `b` | `Sequence[float]` | 1 | Element coefficients | Exactly 8 finite numbers |

**Result:** `tuple[float, ...]` of 8 numbers, unit `1`: the product, with the same bits as `mul` on the matching signature.

**Errors:**

- `InvalidInputError` (also `ValueError`): a length is wrong or a coefficient is nonfinite. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(
    algebra.octonion_mul(
        [0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0]
    )
)
```

Output:

```text
(0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0)
```

**Method:** Applies the multiplication table of the algebra directly.

### split_octonion_mul

**In plain words:** Multiplies two split octonions with a fixed table, which is faster than `mul`.

**Call:** `split_octonion_mul(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[float]` | 1 | Element coefficients | Exactly 8 finite numbers |
| `b` | `Sequence[float]` | 1 | Element coefficients | Exactly 8 finite numbers |

**Result:** `tuple[float, ...]` of 8 numbers, unit `1`: the product, with the same bits as `mul` on the matching signature.

**Errors:**

- `InvalidInputError` (also `ValueError`): a length is wrong or a coefficient is nonfinite. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step has no finite result.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(
    algebra.split_octonion_mul(
        [0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0]
    )
)
```

Output:

```text
(0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0)
```

**Method:** Applies the multiplication table of the algebra directly.

### is_hurwitz

**In plain words:** Whether x (4 integers, doubled coordinates) is a Hurwitz quaternion.

**Call:** `is_hurwitz(x: Sequence[int]) -> bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[int]` | 1 | Integral element in doubled coordinates | Exactly 4 integers |

**Result:** `bool`, unit `1`: the answer.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.is_hurwitz([1, 1, 1, 1]))
```

Output:

```text
True
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### is_integral_octonion

**In plain words:** Whether x (8 integers, doubled coordinates) is an integral octonion of order.

**Call:** `is_integral_octonion(order: int, x: Sequence[int]) -> bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | Order: 0 is the Gravesian order, 1 is the maximal order | 0 or 1 |
| `x` | `Sequence[int]` | 1 | Integral element in doubled coordinates | Exactly 8 integers |

**Result:** `bool`, unit `1`: the answer.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.is_integral_octonion(1, [4, 2, 0, 0, 0, 0, 0, 0]))
```

Output:

```text
True
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### hurwitz_mul

**In plain words:** Product a b of Hurwitz quaternions (4 integers each, doubled coordinates).

**Call:** `hurwitz_mul(a: Sequence[int], b: Sequence[int]) -> tuple[int, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[int]` | 1 | First factor, or the dividend (doubled coordinates) | Exactly 4 integers |
| `b` | `Sequence[int]` | 1 | Second factor, or the divisor (doubled coordinates) | Exactly 4 integers |

**Result:** `tuple[int, ...]`, unit `1`: integers in doubled coordinates.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.hurwitz_mul([1, 1, 1, 1], [4, 0, 0, 0]))
```

Output:

```text
(2, 2, 2, 2)
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### hurwitz_norm

**In plain words:** Norm of a Hurwitz quaternion (an integer; the unit is the square of the unit of a).

**Call:** `hurwitz_norm(a: Sequence[int]) -> int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[int]` | 1 | First factor, or the dividend (doubled coordinates) | Exactly 4 integers |

**Result:** `int`, unit `1`: the integer value.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.hurwitz_norm([1, 1, 1, 1]))
```

Output:

```text
1
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### integral_octonion_mul

**In plain words:** Product a b of integral octonions of order (8 integers each, doubled coordinates).

**Call:** `integral_octonion_mul(order: int, a: Sequence[int], b: Sequence[int]) -> tuple[int, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | Order: 0 is the Gravesian order, 1 is the maximal order | 0 or 1 |
| `a` | `Sequence[int]` | 1 | First factor, or the dividend (doubled coordinates) | Exactly 8 integers |
| `b` | `Sequence[int]` | 1 | Second factor, or the divisor (doubled coordinates) | Exactly 8 integers |

**Result:** `tuple[int, ...]`, unit `1`: integers in doubled coordinates.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.integral_octonion_mul(1, [4, 2, 0, 0, 0, 0, 0, 0], [4, 2, 0, 0, 0, 0, 0, 0]))
```

Output:

```text
(6, 8, 0, 0, 0, 0, 0, 0)
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### octonion_norm

**In plain words:** Norm of an integral octonion of order (an integer).

**Call:** `octonion_norm(order: int, a: Sequence[int]) -> int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | Order: 0 is the Gravesian order, 1 is the maximal order | 0 or 1 |
| `a` | `Sequence[int]` | 1 | First factor, or the dividend (doubled coordinates) | Exactly 8 integers |

**Result:** `int`, unit `1`: the integer value.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.octonion_norm(1, [4, 2, 0, 0, 0, 0, 0, 0]))
```

Output:

```text
5
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### hurwitz_count

**In plain words:** Return the number of Hurwitz quaternions of norm n.

**Call:** `hurwitz_count(n: int) -> int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | 1 | Norm | A nonnegative integer |

**Result:** `int`, unit `1`: the integer value.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.hurwitz_count(1))
```

Output:

```text
24
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### octonion_count

**In plain words:** Return the number of integral octonions of norm n (maximal order).

**Call:** `octonion_count(n: int) -> int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | 1 | Norm | A nonnegative integer |

**Result:** `int`, unit `1`: the integer value.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.octonion_count(1))
```

Output:

```text
240
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### hurwitz_for_each

**In plain words:** All Hurwitz quaternions of norm n, each as 4 integers.

**Call:** `hurwitz_for_each(n: int) -> list[tuple[int, ...]]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | 1 | Norm | A nonnegative integer |

**Result:** `list[tuple[int, ...]]`, unit `1`: the values in the order of the inputs.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(len(algebra.hurwitz_for_each(1)))
```

Output:

```text
24
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### octonion_for_each

**In plain words:** All integral octonions of order and norm n, each as 8 integers.

**Call:** `octonion_for_each(order: int, n: int) -> list[tuple[int, ...]]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | Order: 0 is the Gravesian order, 1 is the maximal order | 0 or 1 |
| `n` | `int` | 1 | Norm | A nonnegative integer |

**Result:** `list[tuple[int, ...]]`, unit `1`: the values in the order of the inputs.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(len(algebra.octonion_for_each(1, 1)))
```

Output:

```text
240
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### hurwitz_unit

**In plain words:** Return the unit number index of the Hurwitz quaternions (4 integers).

**Call:** `hurwitz_unit(index: int) -> tuple[int, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index` | `int` | 1 | Number of the unit | 0 up to the number of units less 1 |

**Result:** `tuple[int, ...]`, unit `1`: integers in doubled coordinates.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.hurwitz_unit(0))
```

Output:

```text
(0, 0, 0, 2)
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### octonion_unit

**In plain words:** Return the unit number index of the integral octonions of order (8 integers).

**Call:** `octonion_unit(order: int, index: int) -> tuple[int, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | Order: 0 is the Gravesian order, 1 is the maximal order | 0 or 1 |
| `index` | `int` | 1 | Number of the unit | 0 up to the number of units less 1 |

**Result:** `tuple[int, ...]`, unit `1`: integers in doubled coordinates.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.octonion_unit(1, 0))
```

Output:

```text
(0, 0, 0, 0, 0, 0, 0, 2)
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### hurwitz_nearest

**In plain words:** Nearest Hurwitz quaternion to the point p (4 numbers), in doubled coordinates.

**Call:** `hurwitz_nearest(p: Sequence[float]) -> tuple[int, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Sequence[float]` | 1 | Point in the space of the element | Exactly 4 numbers |

**Result:** `tuple[int, ...]`, unit `1`: integers in doubled coordinates.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.hurwitz_nearest([1.9, 0.1, 0.0, 0.0]))
```

Output:

```text
(4, 0, 0, 0)
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### hurwitz_nearest_exact

**In plain words:** Nearest Hurwitz quaternion to the exact point p (4 fractions).

**Call:** `hurwitz_nearest_exact(p: Sequence[_Fraction | int]) -> tuple[int, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Sequence[_Fraction | int]` | 1 | Point as exact fractions | Exactly 4 or 8 fractions |

**Result:** `tuple[int, ...]`, unit `1`: integers in doubled coordinates.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.hurwitz_nearest_exact([2, 0, 0, 0]))
```

Output:

```text
(4, 0, 0, 0)
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### octonion_nearest

**In plain words:** Nearest integral octonion of order to the point p (8 numbers).

**Call:** `octonion_nearest(order: int, p: Sequence[float]) -> tuple[int, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | Order: 0 is the Gravesian order, 1 is the maximal order | 0 or 1 |
| `p` | `Sequence[float]` | 1 | Point in the space of the element | Exactly 8 numbers |

**Result:** `tuple[int, ...]`, unit `1`: integers in doubled coordinates.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.octonion_nearest(1, [3.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]))
```

Output:

```text
(6, 2, 0, 0, 0, 0, 0, 0)
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### octonion_nearest_exact

**In plain words:** Nearest integral octonion of order to the exact point p (8 fractions).

**Call:** `octonion_nearest_exact(order: int, p: Sequence[_Fraction | int]) -> tuple[int, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | Order: 0 is the Gravesian order, 1 is the maximal order | 0 or 1 |
| `p` | `Sequence[_Fraction | int]` | 1 | Point as exact fractions | Exactly 4 or 8 fractions |

**Result:** `tuple[int, ...]`, unit `1`: integers in doubled coordinates.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.octonion_nearest_exact(1, [3, 1, 0, 0, 0, 0, 0, 0]))
```

Output:

```text
(6, 2, 0, 0, 0, 0, 0, 0)
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### hurwitz_div_rem_right

**In plain words:** Division with remainder a = q b + r of Hurwitz quaternions; returns (q, r).

**Call:** `hurwitz_div_rem_right(a: Sequence[int], b: Sequence[int]) -> tuple`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[int]` | 1 | First factor, or the dividend (doubled coordinates) | Exactly 4 integers |
| `b` | `Sequence[int]` | 1 | Second factor, or the divisor (doubled coordinates) | Exactly 4 integers |

**Result:** `tuple`, unit `1`: the values in the order of the inputs.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.hurwitz_div_rem_right([1, 1, 1, 1], [2, 0, 0, 0]))
```

Output:

```text
((1, 1, 1, 1), (0, 0, 0, 0))
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### hurwitz_div_rem_left

**In plain words:** Division with remainder a = b q + r of Hurwitz quaternions; returns (q, r).

**Call:** `hurwitz_div_rem_left(a: Sequence[int], b: Sequence[int]) -> tuple`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[int]` | 1 | First factor, or the dividend (doubled coordinates) | Exactly 4 integers |
| `b` | `Sequence[int]` | 1 | Second factor, or the divisor (doubled coordinates) | Exactly 4 integers |

**Result:** `tuple`, unit `1`: the values in the order of the inputs.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.hurwitz_div_rem_left([1, 1, 1, 1], [2, 0, 0, 0]))
```

Output:

```text
((1, 1, 1, 1), (0, 0, 0, 0))
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### octonion_div_rem_right

**In plain words:** Division with remainder a = q b + r of integral octonions of order; returns (q, r).

**Call:** `octonion_div_rem_right(order: int, a: Sequence[int], b: Sequence[int]) -> tuple`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | Order: 0 is the Gravesian order, 1 is the maximal order | 0 or 1 |
| `a` | `Sequence[int]` | 1 | First factor, or the dividend (doubled coordinates) | Exactly 8 integers |
| `b` | `Sequence[int]` | 1 | Second factor, or the divisor (doubled coordinates) | Exactly 8 integers |

**Result:** `tuple`, unit `1`: the values in the order of the inputs.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

q, r = algebra.octonion_div_rem_right(1, [6, 2, 0, 0, 0, 0, 0, 0], [4, 2, 0, 0, 0, 0, 0, 0])
print(q, r)
```

Output:

```text
(2, 0, 0, 0, 0, 0, 0, 0) (2, 0, 0, 0, 0, 0, 0, 0)
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### octonion_div_rem_left

**In plain words:** Division with remainder a = b q + r of integral octonions of order; returns (q, r).

**Call:** `octonion_div_rem_left(order: int, a: Sequence[int], b: Sequence[int]) -> tuple`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | Order: 0 is the Gravesian order, 1 is the maximal order | 0 or 1 |
| `a` | `Sequence[int]` | 1 | First factor, or the dividend (doubled coordinates) | Exactly 8 integers |
| `b` | `Sequence[int]` | 1 | Second factor, or the divisor (doubled coordinates) | Exactly 8 integers |

**Result:** `tuple`, unit `1`: the values in the order of the inputs.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

q, r = algebra.octonion_div_rem_left(1, [6, 2, 0, 0, 0, 0, 0, 0], [4, 2, 0, 0, 0, 0, 0, 0])
print(q, r)
```

Output:

```text
(2, 0, 0, 0, 0, 0, 0, 0) (2, 0, 0, 0, 0, 0, 0, 0)
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### zero_divisor_work_len

**In plain words:** Length of the work list for levels doublings: 4**levels.

**Call:** `zero_divisor_work_len(levels: int) -> int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | `int` | 1 | Number of doublings | 1 to 6 |

**Result:** `int`, unit `1`: the integer value.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.zero_divisor_work_len(5))
```

Output:

```text
1024
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### is_zero_divisor_in

**In plain words:** Return whether v (2**len(sig) integers) is a zero divisor of side (exact).

**Call:** `is_zero_divisor_in(sig: Sequence[int], v: Sequence[int], side: str='left') -> bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 1 to 6 integers; each -1, 0 or 1 |
| `v` | `Sequence[int]` | 1 | Element, integers | Exactly 2**len(sig) numbers, or 16 for the angles |
| `side` | `str` | 1 | Side of the product | `"left"` or `"right"` |

**Result:** `bool`, unit `1`: the answer.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

v = [0] * 32
v[1] = v[10] = 1
print(algebra.is_zero_divisor_in([-1] * 5, v))
```

Output:

```text
True
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### is_zero_divisor_float_in

**In plain words:** Float test: 1 is yes, 0 is no, 2 is unknown.

**Call:** `is_zero_divisor_float_in(sig: Sequence[int], v: Sequence[float], side: str='left') -> int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 1 to 6 integers; each -1, 0 or 1 |
| `v` | `Sequence[float]` | 1 | Element, floats | Exactly 2**len(sig) numbers, or 16 for the angles |
| `side` | `str` | 1 | Side of the product | `"left"` or `"right"` |

**Result:** `int`, unit `1`: the integer value.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

v = [0.0] * 32
v[1] = v[10] = 1.0
print(algebra.is_zero_divisor_float_in([-1] * 5, v))
```

Output:

```text
1
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### annihilator_in

**In plain words:** Exact basis of the annihilator of v: a list of vectors of 2**len(sig) integers.

**Call:** `annihilator_in(sig: Sequence[int], v: Sequence[int], side: str='left') -> list`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 1 to 6 integers; each -1, 0 or 1 |
| `v` | `Sequence[int]` | 1 | Element, integers | Exactly 2**len(sig) numbers, or 16 for the angles |
| `side` | `str` | 1 | Side of the product | `"left"` or `"right"` |

**Result:** `list`, unit `1`: the values in the order of the inputs.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

v = [0] * 32
v[1] = v[10] = 1
print(len(algebra.annihilator_in([-1] * 5, v)))
```

Output:

```text
8
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### annihilator_float_in

**In plain words:** Float basis of the annihilator of v: a list of vectors of 2**len(sig) numbers.

**Call:** `annihilator_float_in(sig: Sequence[int], v: Sequence[float], side: str='left') -> list`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 1 to 6 integers; each -1, 0 or 1 |
| `v` | `Sequence[float]` | 1 | Element, floats | Exactly 2**len(sig) numbers, or 16 for the angles |
| `side` | `str` | 1 | Side of the product | `"left"` or `"right"` |

**Result:** `list`, unit `1`: the values in the order of the inputs.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

v = [0.0] * 32
v[1] = v[10] = 1.0
print(len(algebra.annihilator_float_in([-1] * 5, v)))
```

Output:

```text
8
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### two_term_zero_divisor_count

**In plain words:** Return the number of elements and planes of the two-term zero divisors (levels 1 to 6).

**Call:** `two_term_zero_divisor_count(levels: int) -> tuple[int, int]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | `int` | 1 | Number of doublings | 1 to 6 |

**Result:** `tuple[int, int]`, unit `1`: the values in the order of the inputs.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.two_term_zero_divisor_count(4))
```

Output:

```text
(84, 42)
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### two_term_zero_divisor_planes

**In plain words:** Return the planes (i, j) of the two-term zero divisors for levels (1 to 6).

**Call:** `two_term_zero_divisor_planes(levels: int) -> list[tuple[int, int]]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | `int` | 1 | Number of doublings | 1 to 6 |

**Result:** `list[tuple[int, int]]`, unit `1`: the values in the order of the inputs.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(len(algebra.two_term_zero_divisor_planes(4)))
```

Output:

```text
42
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### annihilator_angles

**In plain words:** Return the 4 annihilator angles (radians) of the zero divisors v and u (16 numbers each).

**Call:** `annihilator_angles(v: Sequence[float], u: Sequence[float]) -> tuple[float, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `Sequence[float]` | 1 | Zero divisor or element | Exactly 16 numbers |
| `u` | `Sequence[float]` | 1 | Second zero divisor | Exactly 16 numbers |

**Result:** `tuple[float, ...]`, unit `1` (angles in radians): the numbers, row by row for a matrix.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

v = [0.0] * 16
v[1] = v[10] = 1.0
print(algebra.annihilator_angles(v, v))
```

Output:

```text
(0.0, 0.0, 0.0, 0.0)
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### zero_divisor_from_octonions

**In plain words:** Return the zero divisor of dimension 16 of the orthonormal imaginary octonions a, b.

**Call:** `zero_divisor_from_octonions(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[float]` | 1 | First factor, or the dividend (doubled coordinates) | Exactly 8 integers |
| `b` | `Sequence[float]` | 1 | Second factor, or the divisor (doubled coordinates) | Exactly 8 integers |

**Result:** `tuple[float, ...]`, unit `1` (angles in radians): the numbers, row by row for a matrix.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

z = algebra.zero_divisor_from_octonions([1.0, 0, 0, 0, 0, 0, 0], [0, 1.0, 0, 0, 0, 0, 0])
print(len(z))
```

Output:

```text
16
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### derivation_matrix

**In plain words:** The derivation matrix D(a, b) (64 numbers, row by row); a, b have 8. Floats.

**Call:** `derivation_matrix(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[float]` | 1 | Octonion | Exactly 8 numbers |
| `b` | `Sequence[float]` | 1 | Octonion | Exactly 8 numbers |

**Result:** `tuple[float, ...]`, unit `1` (angles in radians): the numbers, row by row for a matrix.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra


def ef(i):
    return [float(i == j) for j in range(8)]


print(len(algebra.derivation_matrix(ef(1), ef(2))))
```

Output:

```text
64
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### is_derivation

**In plain words:** Whether the matrix m (64 numbers) is a derivation of the octonions. Floats.

**Call:** `is_derivation(m: Sequence[float]) -> bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `Sequence[float]` | 1 | Matrix of 8 by 8, row by row | Exactly 64 numbers |

**Result:** `bool`, unit `1`: the answer.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra


def ef(i):
    return [float(i == j) for j in range(8)]


m = algebra.derivation_matrix(ef(1), ef(2))
print(algebra.is_derivation(m))
```

Output:

```text
True
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### is_automorphism

**In plain words:** Whether the matrix m (64 numbers) is an automorphism of the octonions. Floats.

**Call:** `is_automorphism(m: Sequence[float]) -> bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `Sequence[float]` | 1 | Matrix of 8 by 8, row by row | Exactly 64 numbers |

**Result:** `bool`, unit `1`: the answer.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra


def ef(i):
    return [float(i == j) for j in range(8)]


t = [*ef(1), *ef(2), *ef(4)]
m = algebra.automorphism_from_triple(t)
print(algebra.is_automorphism(m))
```

Output:

```text
True
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### derivation_basis

**In plain words:** The 14 basis derivations: 896 numbers, matrix after matrix. Floats.

**Call:** `derivation_basis() -> tuple[float, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** `tuple[float, ...]`, unit `1` (angles in radians): the numbers, row by row for a matrix.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(len(algebra.derivation_basis()))
```

Output:

```text
896
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### automorphism_from_triple

**In plain words:** The automorphism of a basic triple u (24 numbers); 64 numbers. Floats.

**Call:** `automorphism_from_triple(u: Sequence[float]) -> tuple[float, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Sequence[float]` | 1 | Basic triple of 3 octonions | Exactly 24 numbers |

**Result:** `tuple[float, ...]`, unit `1` (angles in radians): the numbers, row by row for a matrix.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra


def ef(i):
    return [float(i == j) for j in range(8)]


t = [*ef(1), *ef(2), *ef(4)]
print(len(algebra.automorphism_from_triple(t)))
```

Output:

```text
64
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### triality_matrices

**In plain words:** The three triality matrices of the unit u (8 numbers); 192 numbers. Floats.

**Call:** `triality_matrices(u: Sequence[float]) -> tuple[float, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Sequence[float]` | 1 | Unit octonion | Exactly 8 numbers |

**Result:** `tuple[float, ...]`, unit `1` (angles in radians): the numbers, row by row for a matrix.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra


def ef(i):
    return [float(i == j) for j in range(8)]


print(len(algebra.triality_matrices(ef(0))))
```

Output:

```text
192
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### triality_identity_holds

**In plain words:** Whether u (x y) u = (u x)(y u) for u, x, y (8 numbers each). Floats.

**Call:** `triality_identity_holds(u: Sequence[float], x: Sequence[float], y: Sequence[float]) -> bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Sequence[float]` | 1 | Unit octonion | Exactly 8 numbers |
| `x` | `Sequence[float]` | 1 | Octonion | Exactly 8 numbers |
| `y` | `Sequence[float]` | 1 | Octonion | Exactly 8 numbers |

**Result:** `bool`, unit `1`: the answer.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra


def ef(i):
    return [float(i == j) for j in range(8)]


print(algebra.triality_identity_holds(ef(0), ef(1), ef(2)))
```

Output:

```text
True
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### derivation_matrix_i64

**In plain words:** The derivation matrix D(a, b) (64 numbers, row by row); a, b have 8. Integers, exact.

**Call:** `derivation_matrix_i64(a: Sequence[int], b: Sequence[int]) -> tuple[int, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[int]` | 1 | Octonion | Exactly 8 numbers |
| `b` | `Sequence[int]` | 1 | Octonion | Exactly 8 numbers |

**Result:** `tuple[int, ...]`, unit `1`: integers in doubled coordinates.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra


def e(i):
    return [int(i == j) for j in range(8)]


print(len(algebra.derivation_matrix_i64(e(1), e(2))))
```

Output:

```text
64
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### is_derivation_i64

**In plain words:** Whether the matrix m (64 numbers) is a derivation of the octonions. Integers, exact.

**Call:** `is_derivation_i64(m: Sequence[int]) -> bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `Sequence[int]` | 1 | Matrix of 8 by 8, row by row | Exactly 64 numbers |

**Result:** `bool`, unit `1`: the answer.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra


def e(i):
    return [int(i == j) for j in range(8)]


m = algebra.derivation_matrix_i64(e(1), e(2))
print(algebra.is_derivation_i64(m))
```

Output:

```text
True
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### is_automorphism_i64

**In plain words:** Whether the matrix m (64 numbers) is an automorphism of the octonions. Integers, exact.

**Call:** `is_automorphism_i64(m: Sequence[int]) -> bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `Sequence[int]` | 1 | Matrix of 8 by 8, row by row | Exactly 64 numbers |

**Result:** `bool`, unit `1`: the answer.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra


def e(i):
    return [int(i == j) for j in range(8)]


t = [*e(1), *e(2), *e(4)]
m = algebra.automorphism_from_triple_i64(t)
print(algebra.is_automorphism_i64(m))
```

Output:

```text
True
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### derivation_basis_i64

**In plain words:** The 14 basis derivations: 896 numbers, matrix after matrix. Integers, exact.

**Call:** `derivation_basis_i64() -> tuple[int, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|

**Result:** `tuple[int, ...]`, unit `1`: integers in doubled coordinates.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(len(algebra.derivation_basis_i64()))
```

Output:

```text
896
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### automorphism_from_triple_i64

**In plain words:** The automorphism of a basic triple u (24 numbers); 64 numbers. Integers, exact.

**Call:** `automorphism_from_triple_i64(u: Sequence[int]) -> tuple[int, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Sequence[int]` | 1 | Basic triple of 3 octonions | Exactly 24 numbers |

**Result:** `tuple[int, ...]`, unit `1`: integers in doubled coordinates.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra


def e(i):
    return [int(i == j) for j in range(8)]


t = [*e(1), *e(2), *e(4)]
print(len(algebra.automorphism_from_triple_i64(t)))
```

Output:

```text
64
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### triality_matrices_i64

**In plain words:** The three triality matrices of the unit u (8 numbers); 192 numbers. Integers, exact.

**Call:** `triality_matrices_i64(u: Sequence[int]) -> tuple[int, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Sequence[int]` | 1 | Unit octonion | Exactly 8 numbers |

**Result:** `tuple[int, ...]`, unit `1`: integers in doubled coordinates.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra


def e(i):
    return [int(i == j) for j in range(8)]


print(len(algebra.triality_matrices_i64(e(0))))
```

Output:

```text
192
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### triality_identity_holds_i64

**In plain words:** Whether u (x y) u = (u x)(y u) for u, x, y (8 numbers each). Integers, exact.

**Call:** `triality_identity_holds_i64(u: Sequence[int], x: Sequence[int], y: Sequence[int]) -> bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Sequence[int]` | 1 | Unit octonion | Exactly 8 numbers |
| `x` | `Sequence[int]` | 1 | Octonion | Exactly 8 numbers |
| `y` | `Sequence[int]` | 1 | Octonion | Exactly 8 numbers |

**Result:** `bool`, unit `1`: the answer.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra


def e(i):
    return [int(i == j) for j in range(8)]


print(algebra.triality_identity_holds_i64(e(0), e(1), e(2)))
```

Output:

```text
True
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### derivation_defect

**In plain words:** Return the size of the defect of the derivation m (64 numbers).

**Call:** `derivation_defect(m: Sequence[float]) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `Sequence[float]` | 1 | Matrix of 8 by 8, row by row | Exactly 64 numbers |

**Result:** `float`, unit `1`: the number.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra


def ef(i):
    return [float(i == j) for j in range(8)]


m = algebra.derivation_matrix(ef(1), ef(2))
print(algebra.derivation_defect(m) < 1e-12)
```

Output:

```text
True
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### automorphism_defect

**In plain words:** Return the size of the defect of the automorphism m (64 numbers).

**Call:** `automorphism_defect(m: Sequence[float]) -> float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `Sequence[float]` | 1 | Matrix of 8 by 8, row by row | Exactly 64 numbers |

**Result:** `float`, unit `1`: the number.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra


def ef(i):
    return [float(i == j) for j in range(8)]


m = algebra.derivation_matrix(ef(1), ef(2))
exp, _ = algebra.exp_derivation(m)
print(algebra.automorphism_defect(exp) < 1e-9)
```

Output:

```text
True
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### automorphism_from_triple_float

**In plain words:** Return the automorphism (64 numbers) of a triple u (24 numbers) that is basic within tol.

**Call:** `automorphism_from_triple_float(u: Sequence[float], tol: float) -> tuple[float, ...]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Sequence[float]` | 1 | Basic triple of 3 octonions | Exactly 24 numbers |
| `tol` | `float` | 1 | Tolerance for the triple | Finite, not negative |

**Result:** `tuple[float, ...]`, unit `1` (angles in radians): the numbers, row by row for a matrix.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra


def ef(i):
    return [float(i == j) for j in range(8)]


t = [*ef(1), *ef(2), *ef(4)]
print(algebra.is_automorphism(algebra.automorphism_from_triple_float(t, 1e-9)))
```

Output:

```text
True
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

### exp_derivation

**In plain words:** Return the exponential of the derivation d: (automorphism of 64 numbers, defect).

**Call:** `exp_derivation(d: Sequence[float]) -> tuple[tuple[float, ...], float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `Sequence[float]` | 1 | Derivation matrix of 8 by 8, row by row | Exactly 64 numbers |

**Result:** `tuple[tuple[float, ...], float]`, unit `1`: the values in the order of the inputs.

**Errors:**

- `InvalidInputError` (also `ValueError`): an input has the wrong length, side or range. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an arithmetic step overflows `int64` or has no finite result.
- `OverflowError`: an integer is outside the range of `int64`.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra


def ef(i):
    return [float(i == j) for j in range(8)]


m = algebra.derivation_matrix(ef(1), ef(2))
exp, defect = algebra.exp_derivation(m)
print(len(exp), defect < 1e-9)
```

Output:

```text
64 True
```

**Method:** Calls the C function of the same name; the Rust function does the work and the result is exact for integers.

## Errors

All numeric errors of the library are subclasses of `AlgebrasError`:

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

A nonfinite input is NaN (not a number) or positive or negative infinity.
Use the limits in each function table to correct the input.
Dual functions report a wrong length as `InvalidInputError` (also `ValueError`).
Other fixed-size inputs report it as `ValueError`.
Argument binding or conversion can raise `TypeError`, `ValueError` or `OverflowError`.
Use numeric values, the named arguments and integers within their stated ranges.
Import can raise `LibraryNotFoundError` (also `OSError`); see the Python notes linked under Install.

`NullPointerError`, `PanicError` and `UnknownError` report unexpected library failures.
They inherit from `AlgebrasError`; its built-in base is `Exception`.
Save the exception details and report the call on the issues page.

`status` is the full error code.
`kind` and `kind_name` identify the category.
`name` names the input, if known.
`reason` explains the failure.
`position` is a low-level argument position, or `None`; it is not a Python argument index.
The attributes `expected`, `found`, `index`, `expected_value` and `found_value` are optional.
Use `getattr` to read an optional attribute.

```python
import pyrmathalgebras as algebra

try:
    algebra.norm([-1], [3.0])
except algebra.InvalidInputError as error:
    print(error.kind_name, error.name)
    print(error.reason)
    print(getattr(error, "expected", None), getattr(error, "found", None))
    print(isinstance(error, ValueError))
```

Output:

```text
invalid_input a
the length must be the dimension of the signature
None None
True
```

## Number types

Inputs are sequences of numbers.
Coefficients use Python `float`: IEEE 754 binary64.
This is a 64-bit number format with about 15 to 17 significant decimal digits.
Integer inputs are converted to floats; they do not select exact integer arithmetic.
Finite means that a number is neither NaN nor infinity.
Python does not expose binary32 (`f32`) functions.
The tables use dimensionless coefficients (unit `1`) unless an angle is required.
For ordinary sine, cosine and tangent, use radians, not degrees.
Inverse circular functions return angles in radians.
Dual outputs carry the value and the input slope times the derivative.
The slope's units follow the input and output quantities.
Split polar conversions also work with shared physical units: the radius keeps the units of the two coefficients.
Rapidity has no unit.
A split norm can be negative, and a nonzero element can have norm zero.

## Accuracy

Python and the Rust implementation use the same numeric calculations.
Tests compare the binary64 results bit for bit.
The mathematics is checked against independent exact rational and 60-digit calculations.
The largest reported binary64 error is 1.898 times `epsilon * scale`.
Here `epsilon` is the gap from 1.0 to the next binary64 number (about 2.22e-16).
The scale accounts for the size of the terms in each calculation.
This is a measured error on the tested inputs, not a bound for every possible input.
The [validation report](https://github.com/ricemath/ricemath-algebras/blob/main/docs/validation-report.json) covers all 55 functions.

## Release notes

**0.1.2 — 2026-12-14**

- Plain-language pages explain the library and its functions.

**0.1.1 — 2026-12-09**

- First PyPI release of `pyrmathalgebras`.
- Results are bit for bit the same as in Rust.

Read the [full release notes](https://github.com/ricemath/ricemath-algebras/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-algebras/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

# pyrmathalgebras

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-algebras/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-algebras/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-algebras/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-algebras/blob/main/vb/README.md)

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

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (CPython 3.11 or later) | abi3 wheel | On PyPI. |
| Other systems with Rust (for example FreeBSD, riscv64 or ppc64le) | Source package | Build it from the source. |
| Free-threaded Python 3.14t (Linux, macOS and Windows) | Wheel for 3.14t | Built by the release workflow; install the wheel file it builds. |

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
- Exact values, bounds and fast products (named imports): [`ratio_new`](#ratio_new), [`ratio_inverse`](#ratio_inverse), [`exact_mul`](#exact_mul), [`exact_conj`](#exact_conj), [`exact_norm`](#exact_norm), [`associator_exact`](#associator_exact), [`inverse_exact`](#inverse_exact), [`div_right_exact`](#div_right_exact), [`div_left_exact`](#div_left_exact), [`zero_divisor_quartic`](#zero_divisor_quartic), [`left_determinant`](#left_determinant), [`div_right_std_dev`](#div_right_std_dev), [`div_left_std_dev`](#div_left_std_dev), [`evaluate_std_dev`](#evaluate_std_dev), [`big_ratio_normalize`](#big_ratio_normalize), [`big_ratio_quotient`](#big_ratio_quotient), [`interval_mul`](#interval_mul), [`interval_inverse`](#interval_inverse), [`interval_norm`](#interval_norm), [`bracketing_length`](#bracketing_length), [`check_expression`](#check_expression), [`left_bracketing`](#left_bracketing), [`right_bracketing`](#right_bracketing), [`balanced_bracketing`](#balanced_bracketing), [`bracketing_count`](#bracketing_count), [`next_bracketing`](#next_bracketing), [`conj_interval`](#conj_interval), [`associator_interval`](#associator_interval), [`evaluate_interval`](#evaluate_interval), [`product_all_orders_interval`](#product_all_orders_interval), [`quaternion_mul`](#quaternion_mul), [`octonion_mul`](#octonion_mul), [`split_octonion_mul`](#split_octonion_mul), [`hurwitz_nearest_exact`](#hurwitz_nearest_exact), [`octonion_nearest_exact`](#octonion_nearest_exact), [`hurwitz_div_rem_right`](#hurwitz_div_rem_right), [`hurwitz_div_rem_left`](#hurwitz_div_rem_left), [`octonion_div_rem_right`](#octonion_div_rem_right), [`octonion_div_rem_left`](#octonion_div_rem_left).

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

**In plain words:** Measures how far three elements are from the left Moufang identity.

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

**In plain words:** Measures how far three elements are from the right Moufang identity.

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

**In plain words:** Measures how far three elements are from the middle Moufang identity.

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

**In plain words:** Gives the inverse sine of a dual number, with its exact slope.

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

**In plain words:** Gives the inverse cosine of a dual number, with its exact slope.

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

**In plain words:** Gives the inverse hyperbolic sine of a dual number, with its exact slope.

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

**In plain words:** Gives the inverse hyperbolic cosine of a dual number, with its exact slope.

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

**In plain words:** Gives the inverse hyperbolic tangent of a dual number, with its exact slope.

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

**In plain words:** Gives the sine of an element of any algebra with a quadratic relation.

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

**In plain words:** Gives the cosine of an element of any algebra with a quadratic relation.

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

**In plain words:** Gives the hyperbolic sine of an element.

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

**In plain words:** Gives the hyperbolic cosine of an element.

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

**In plain words:** Lists the pairs of two-term elements that multiply to zero. You need it to find zero divisors in any small algebra, for example the split-complex numbers.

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

**In plain words:** Tells you if two elements that are not zero multiply to zero. You need it to check a pair you found.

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

**In plain words:** Gives the square root of a split-complex number, also on the null lines.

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

### associator_exact

**In plain words:** Measures, with exact parts, how much the grouping of a product matters for three elements. You need it to prove that a grouping gives the same result.

**Call:** `associator_exact(sig: Sequence[int], a: _Q, b: _Q, c: _Q) -> list[_Fraction]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `_Q` | 1 | Exact element coefficients | Exactly n integers or fractions |
| `b` | `_Q` | 1 | Exact element coefficients | Exactly n integers or fractions |
| `c` | `_Q` | 1 | Exact element coefficients | Exactly n integers or fractions |

**Result:** `list[fractions.Fraction]` of n entries, unit: product of the three units.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is invalid or an element has the wrong length. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an exact value does not fit.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.associator_exact([-1], [1, 2], [3, 4], [5, 6]))
```

Output:

```text
[Fraction(0, 1), Fraction(0, 1)]
```

**Method:** Computes (a b) c - a (b c) with exact checked arithmetic.

### inverse_exact

**In plain words:** Gives the exact inverse of an element. You need it to undo a product with no rounding.

**Call:** `inverse_exact(sig: Sequence[int], a: _Q) -> list[_Fraction]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `_Q` | 1 | Exact element coefficients | Exactly n integers or fractions |

**Result:** `list[fractions.Fraction]` of n entries, unit: inverse of the unit of `a`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is invalid or an element has the wrong length. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): the norm is zero, or an exact value does not fit.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.inverse_exact([], [2]))
```

Output:

```text
[Fraction(1, 2)]
```

**Method:** Divides the conjugate by the exact norm.

### div_right_exact

**In plain words:** Divides one exact element by another from the right: `a` times the inverse of `b`. You need it for an exact quotient.

**Call:** `div_right_exact(sig: Sequence[int], a: _Q, b: _Q) -> list[_Fraction]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `_Q` | 1 | Exact element coefficients | Exactly n integers or fractions |
| `b` | `_Q` | 1 | Exact divisor coefficients | Exactly n integers or fractions |

**Result:** `list[fractions.Fraction]` of n entries, unit: unit of `a` over unit of `b`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is invalid or an element has the wrong length. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): the norm is zero, or an exact value does not fit.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.div_right_exact([], [3], [2]))
```

Output:

```text
[Fraction(3, 2)]
```

**Method:** Multiplies by the exact inverse of `b`, in the order of the name.

### div_left_exact

**In plain words:** Divides one exact element by another from the left: the inverse of `b` times `a`. You need it for an exact quotient when the order matters.

**Call:** `div_left_exact(sig: Sequence[int], a: _Q, b: _Q) -> list[_Fraction]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `_Q` | 1 | Exact element coefficients | Exactly n integers or fractions |
| `b` | `_Q` | 1 | Exact divisor coefficients | Exactly n integers or fractions |

**Result:** `list[fractions.Fraction]` of n entries, unit: unit of `a` over unit of `b`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is invalid or an element has the wrong length. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): the norm is zero, or an exact value does not fit.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.div_left_exact([], [3], [2]))
```

Output:

```text
[Fraction(3, 2)]
```

**Method:** Multiplies by the exact inverse of `b`, in the order of the name.

### zero_divisor_quartic

**In plain words:** Computes one number `D2` for a sedenion. It is 0 exactly when the element is a zero divisor.

**Call:** `zero_divisor_quartic(v: _Q) -> _Fraction`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `_Q` | 1 | Sedenion coefficients | Exactly 16 integers or fractions |

**Result:** `fractions.Fraction`, unit: a power of the unit of `v`.

**Errors:**

- `InvalidInputError` (also `ValueError`): `v` does not have 16 entries. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an exact value does not fit.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

v = [0] * 16
v[1] = v[10] = 1
print(algebra.zero_divisor_quartic(v))
```

Output:

```text
0
```

**Method:** Uses exact checked arithmetic on the 16 coefficients.

### left_determinant

**In plain words:** Computes the determinant of the matrix of left multiplication by a sedenion. It is 0 exactly when the element is a zero divisor or zero.

**Call:** `left_determinant(v: _Q) -> _Fraction`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `_Q` | 1 | Sedenion coefficients | Exactly 16 integers or fractions |

**Result:** `fractions.Fraction`, unit: a power of the unit of `v`.

**Errors:**

- `InvalidInputError` (also `ValueError`): `v` does not have 16 entries. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an exact value does not fit.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

v = [1] + [0] * 15
print(algebra.left_determinant(v))
```

Output:

```text
1
```

**Method:** Uses exact checked arithmetic on the 16 coefficients.

### div_right_std_dev

**In plain words:** Gives the right quotient `a * inverse(b)` and, when asked, its covariance.

**Call:** `div_right_std_dev(sig: Sequence[int], a: Sequence[float], b: Sequence[float], std_dev: _Pair | None=None) -> _Result`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `_V` | 1 | Dividend | Exactly n finite numbers |
| `b` | `_V` | 1 | Divisor | Exactly n finite numbers |
| `std_dev` | `tuple` or `None` | 1 | Pair of covariances of `a` and `b` | Each dim x dim, row by row |

**Result:** `tuple` of the value; with `std_dev`, a pair (value, covariance), unit `1` and its square.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is invalid or an element has the wrong length. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): the divisor has no inverse.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.div_right_std_dev([], [6.0], [2.0]))
```

Output:

```text
(3.0,)
```

**Method:** Propagates the covariances through the first-order Jacobian of the quotient (C function `rm_algebras_div_right_u`).

### div_left_std_dev

**In plain words:** Gives the left quotient `inverse(b) * a` and, when asked, its covariance.

**Call:** `div_left_std_dev(sig: Sequence[int], a: Sequence[float], b: Sequence[float], std_dev: _Pair | None=None) -> _Result`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `_V` | 1 | Dividend | Exactly n finite numbers |
| `b` | `_V` | 1 | Divisor | Exactly n finite numbers |
| `std_dev` | `tuple` or `None` | 1 | Pair of covariances of `a` and `b` | Each dim x dim, row by row |

**Result:** `tuple` of the value; with `std_dev`, a pair (value, covariance), unit `1` and its square.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is invalid or an element has the wrong length. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): the divisor has no inverse.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.div_left_std_dev([], [6.0], [2.0]))
```

Output:

```text
(3.0,)
```

**Method:** Propagates the covariances through the first-order Jacobian of the quotient (C function `rm_algebras_div_left_u`).

### evaluate_std_dev

**In plain words:** Evaluates a list of postfix steps and, when asked, the covariance of the result.

**Call:** `evaluate_std_dev(sig: Sequence[int], steps: Sequence[int], inputs: Sequence[Sequence[float]], std_dev: Sequence[Sequence[float] | None] | None=None) -> _Result`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `steps` | `Sequence[int]` | 1 | Postfix steps | k >= 0 is input k; -1 Mul, -2 Add, -3 Sub, -4 Neg, -5 Conj, -6 Inv |
| `inputs` | `Sequence[_V]` | 1 | Input elements | Each exactly n finite numbers |
| `std_dev` | `Sequence` or `None` | 1 | One covariance for each input | Each dim x dim, row by row |

**Result:** `tuple` of the value; with `std_dev`, a pair (value, covariance).

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is invalid or an element has the wrong length. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): an inverse has no value.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.evaluate_std_dev([], [0, 0, -1], [[2.0]], [[0.25]]))
```

Output:

```text
((4.0,), (4.0,))
```

**Method:** Evaluates the steps and propagates the covariance through the Jacobian of each step (C function `rm_algebras_evaluate_u`).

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

### bracketing_length

**In plain words:** Gives the number of steps of a bracketing word for `n` factors.

**Call:** `bracketing_length(n: int) -> int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | 1 | Number of factors | 1 or more |

**Result:** `int`, unit `1`: the word length, `2n - 1`.

**Errors:**

- `InvalidInputError` (also `ValueError`): `n` is below 1. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.bracketing_length(4))
```

Output:

```text
7
```

**Method:** Counts one step for each factor and one for each product.

### check_expression

**In plain words:** Checks an expression and tells how big a stack it needs. You need it before you run `evaluate`.

**Call:** `check_expression(steps: Sequence[int], input_count: int) -> int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `steps` | `Sequence[int]` | 1 | Expression steps: a factor index, or -1 for a product | Each at least -1 |
| `input_count` | `int` | 1 | Number of factors | 1 or more |

**Result:** `int`, unit `1`: the stack depth that the expression needs.

**Errors:**

- `InvalidInputError` (also `ValueError`): a step is below -1, a factor index is out of range, a product has too few values, or the expression leaves more than one value. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.check_expression([0, 1, -1], 2))
```

Output:

```text
2
```

**Method:** Walks the steps once and counts the values on the stack.

### left_bracketing

**In plain words:** Writes the steps of `((x0 x1) x2) ...` for `n` factors. You need it for the grouping that multiplies the running product by the next factor.

**Call:** `left_bracketing(n: int) -> list[int]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | 1 | Number of factors | 1 or more |

**Result:** `list[int]` of `2n - 1` steps.

**Errors:**

- `InvalidInputError` (also `ValueError`): `n` is below 1. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.left_bracketing(3))
```

Output:

```text
[0, 1, -1, 2, -1]
```

**Method:** Writes factor 0, then each next factor followed by a product step.

### right_bracketing

**In plain words:** Writes the steps of `x0 (x1 (x2 ...))` for `n` factors. You need it as the first grouping when you walk over all groupings.

**Call:** `right_bracketing(n: int) -> list[int]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | 1 | Number of factors | 1 or more |

**Result:** `list[int]` of `2n - 1` steps.

**Errors:**

- `InvalidInputError` (also `ValueError`): `n` is below 1. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.right_bracketing(3))
```

Output:

```text
[0, 1, 2, -1, -1]
```

**Method:** Writes all factors, then all product steps.

### balanced_bracketing

**In plain words:** Writes a grouping that splits the factors in halves at every level. You need it for a product tree that is as flat as possible.

**Call:** `balanced_bracketing(n: int) -> list[int]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | 1 | Number of factors | 1 or more |

**Result:** `list[int]` of `2n - 1` steps.

**Errors:**

- `InvalidInputError` (also `ValueError`): `n` is below 1. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.balanced_bracketing(4))
```

Output:

```text
[0, 1, -1, 2, 3, -1, -1]
```

**Method:** Splits the factors in halves, level by level.

### bracketing_count

**In plain words:** Tells how many groupings a product of `n` factors has. You need it to know how long a walk over all groupings is.

**Call:** `bracketing_count(n: int) -> int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | 1 | Number of factors | 1 or more |

**Result:** `int`, unit `1`: the number of groupings (a Catalan number).

**Errors:**

- `InvalidInputError` (also `ValueError`): `n` is below 1. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.bracketing_count(4))
```

Output:

```text
5
```

**Method:** Computes the Catalan number of n - 1.

### next_bracketing

**In plain words:** Changes a grouping of `n` factors to the next grouping. You need it to visit every grouping once.

**Call:** `next_bracketing(word: Sequence[int]) -> list[int] | None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `word` | `Sequence[int]` | 1 | A bracketing word | A valid word for n factors |

**Result:** `list[int]` with the next grouping, or `None` after the last one.

**Errors:**

- `InvalidInputError` (also `ValueError`): the word is not a valid bracketing. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.next_bracketing([0, 1, 2, -1, -1]))
```

Output:

```text
[0, 1, -1, 2, -1]
```

**Method:** Steps to the next word in a fixed order.

### conj_interval

**In plain words:** Gives the conjugate of an element that is given as intervals. You need it to build an inverse with a sure bound.

**Call:** `conj_interval(sig: Sequence[int], a: Sequence[_Pair]) -> list[_Pair]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[_Pair]` | 1 | Interval coefficients, each (low, high) | Exactly n finite pairs with low at most high |

**Result:** `list[tuple[float, float]]` of n pairs, unit `1`: bounds of the conjugate.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is invalid, the length is wrong, or a bound is invalid. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.conj_interval([-1], [(1.0, 1.0), (2.0, 2.0)]))
```

Output:

```text
[(1.0, 1.0), (-2.0, -2.0)]
```

**Method:** Keeps the real part and flips the sign of the other parts, with outward rounding.

### associator_interval

**In plain words:** Gives a sure bound for `(a b) c - a (b c)` of three elements that are given as intervals. You need it to see how far the grouping of a product matters.

**Call:** `associator_interval(sig: Sequence[int], a: Sequence[_Pair], b: Sequence[_Pair], c: Sequence[_Pair]) -> list[_Pair]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `a` | `Sequence[_Pair]` | 1 | Interval coefficients, each (low, high) | Exactly n finite pairs with low at most high |
| `b` | `Sequence[_Pair]` | 1 | Interval coefficients, each (low, high) | Exactly n finite pairs with low at most high |
| `c` | `Sequence[_Pair]` | 1 | Interval coefficients, each (low, high) | Exactly n finite pairs with low at most high |

**Result:** `list[tuple[float, float]]` of n pairs, unit `1`: bounds of `(a b) c - a (b c)`.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is invalid, a length is wrong, or a bound is invalid. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(
    algebra.associator_interval(
        [-1], [(1.0, 1.0), (2.0, 2.0)], [(3.0, 3.0), (-4.0, -4.0)], [(1.0, 1.0), (2.0, 2.0)]
    )
)
```

Output:

```text
[(0.0, 0.0), (0.0, 0.0)]
```

**Method:** Forms both groupings with outward rounding and subtracts the bounds.

### evaluate_interval

**In plain words:** Works out an expression on intervals and gives a sure bound for the result. You need it to bound a whole formula with your own brackets.

**Call:** `evaluate_interval(sig: Sequence[int], steps: Sequence[int], inputs: Sequence[Sequence[_Pair]]) -> list[_Pair]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `steps` | `Sequence[int]` | 1 | Expression steps: a factor index, or -1 for a product | Each at least -1 |
| `inputs` | `Sequence[Sequence[_Pair]]` | 1 | One interval element for each factor | Exactly n finite pairs with low at most high |

**Result:** `list[tuple[float, float]]` of n pairs, unit `1`: bounds of the result.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is invalid, the expression is invalid, the number of inputs is wrong, or a bound is invalid. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(
    algebra.evaluate_interval(
        [-1], [0, 1, -1], [[(1.0, 1.0), (2.0, 2.0)], [(3.0, 3.0), (-4.0, -4.0)]]
    )
)
```

Output:

```text
[(11.0, 11.0), (2.0, 2.0)]
```

**Method:** Runs the steps on a stack of intervals, with outward rounding at each product.

### product_all_orders_interval

**In plain words:** Gives one sure bound that holds for every bracketing of a product of `n` factors. You need it when you do not know how the product will be grouped.

**Call:** `product_all_orders_interval(sig: Sequence[int], factors: Sequence[Sequence[_Pair]]) -> list[_Pair]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | 1 | Algebra signature | 0 to 6 integers; each -1, 0 or 1 |
| `factors` | `Sequence[Sequence[_Pair]]` | 1 | Interval elements to multiply | 1 or more elements, each with exactly n finite pairs |

**Result:** `list[tuple[float, float]]` of n pairs, unit `1`: bounds that hold for every grouping.

**Errors:**

- `InvalidInputError` (also `ValueError`): signature is invalid, there is no factor, or a bound is invalid. Correct the listed inputs.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(
    algebra.product_all_orders_interval(
        [-1], [[(1.0, 1.0), (2.0, 2.0)], [(3.0, 3.0), (-4.0, -4.0)]]
    )
)
```

Output:

```text
[(11.0, 11.0), (2.0, 2.0)]
```

**Method:** Joins the bounds of every grouping into one box.

### quaternion_mul

**In plain words:** Multiplies two quaternions with 12 multiplications. You need it when you want a short fixed formula for the quaternion product.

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

**In plain words:** Multiplies two octonions with 48 multiplications. You need it when you want a short fixed formula for the octonion product.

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

**In plain words:** Multiplies two split octonions with 48 multiplications.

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

### hurwitz_nearest_exact

**In plain words:** Finds the Hurwitz quaternion that is nearest to an exact point of fractions.

**Call:** `hurwitz_nearest_exact(p: _Q) -> list[int]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `_Q` | 1 | Exact point | Exactly 4 fractions |

**Result:** `list[int]` of 4 integers in doubled coordinates: the nearest Hurwitz quaternion.

**Errors:**

- `InvalidInputError` (also `ValueError`): `p` does not have 4 entries. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): a number gets too big.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

from fractions import Fraction

print(algebra.hurwitz_nearest_exact([Fraction(1, 2)] * 4))
```

Output:

```text
[1, 1, 1, 1]
```

**Method:** Rounds in exact fractions.

### octonion_nearest_exact

**In plain words:** Finds the integral octonion of one order that is nearest to an exact point.

**Call:** `octonion_nearest_exact(order: int, p: _Q) -> list[int]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | Order of the integral octonions | 1 to 7 |
| `p` | `_Q` | 1 | Exact point | Exactly 8 fractions |

**Result:** `list[int]` of 8 integers in doubled coordinates: the nearest integral octonion.

**Errors:**

- `InvalidInputError` (also `ValueError`): the order is bad or `p` does not have 8 entries. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): a number gets too big.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.octonion_nearest_exact(1, [0] * 8))
```

Output:

```text
[0, 0, 0, 0, 0, 0, 0, 0]
```

**Method:** Rounds in exact fractions.

### hurwitz_div_rem_right

**In plain words:** Divides one Hurwitz quaternion by another and gives a quotient and a remainder.

**Call:** `hurwitz_div_rem_right(a: Sequence[int], b: Sequence[int]) -> tuple[list[int], list[int]]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[int]` | 1 | Hurwitz quaternion, doubled coordinates | Exactly 4 integers |
| `b` | `Sequence[int]` | 1 | Divisor, doubled coordinates | Exactly 4 integers; not zero |

**Result:** `tuple[list[int], list[int]]`: the quotient and the remainder, with `a = q b + r`.

**Errors:**

- `InvalidInputError` (also `ValueError`): a length is wrong, an input is not a member or `b` is 0. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): a number gets too big.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.hurwitz_div_rem_right([2, 0, 0, 0], [2, 0, 0, 0]))
```

Output:

```text
([2, 0, 0, 0], [0, 0, 0, 0])
```

**Method:** Rounds the exact quotient to the nearest member.

### hurwitz_div_rem_left

**In plain words:** Divides one Hurwitz quaternion by another from the left and gives a quotient and a remainder.

**Call:** `hurwitz_div_rem_left(a: Sequence[int], b: Sequence[int]) -> tuple[list[int], list[int]]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[int]` | 1 | Hurwitz quaternion, doubled coordinates | Exactly 4 integers |
| `b` | `Sequence[int]` | 1 | Divisor, doubled coordinates | Exactly 4 integers; not zero |

**Result:** `tuple[list[int], list[int]]`: the quotient and the remainder, with `a = b q + r`.

**Errors:**

- `InvalidInputError` (also `ValueError`): a length is wrong, an input is not a member or `b` is 0. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): a number gets too big.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

print(algebra.hurwitz_div_rem_left([2, 0, 0, 0], [2, 0, 0, 0]))
```

Output:

```text
([2, 0, 0, 0], [0, 0, 0, 0])
```

**Method:** Rounds the exact quotient to the nearest member.

### octonion_div_rem_right

**In plain words:** Divides one integral octonion by another and gives a quotient and a remainder.

**Call:** `octonion_div_rem_right(order: int, a: Sequence[int], b: Sequence[int]) -> tuple[list[int], list[int]]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | Order of the integral octonions | 1 to 7 |
| `a` | `Sequence[int]` | 1 | Integral octonion, doubled coordinates | Exactly 8 integers |
| `b` | `Sequence[int]` | 1 | Divisor, doubled coordinates | Exactly 8 integers; not zero |

**Result:** `tuple[list[int], list[int]]`: the quotient and the remainder, with `a = q b + r`.

**Errors:**

- `InvalidInputError` (also `ValueError`): the order is bad, a length is wrong, an input is not a member or `b` is 0. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): a number gets too big.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

one = [2, 0, 0, 0, 0, 0, 0, 0]
print(algebra.octonion_div_rem_right(1, one, one))
```

Output:

```text
([2, 0, 0, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 0, 0, 0])
```

**Method:** Rounds the exact quotient to the nearest member.

### octonion_div_rem_left

**In plain words:** Divides one integral octonion by another from the left and gives a quotient and a remainder.

**Call:** `octonion_div_rem_left(order: int, a: Sequence[int], b: Sequence[int]) -> tuple[list[int], list[int]]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | Order of the integral octonions | 1 to 7 |
| `a` | `Sequence[int]` | 1 | Integral octonion, doubled coordinates | Exactly 8 integers |
| `b` | `Sequence[int]` | 1 | Divisor, doubled coordinates | Exactly 8 integers; not zero |

**Result:** `tuple[list[int], list[int]]`: the quotient and the remainder, with `a = b q + r`.

**Errors:**

- `InvalidInputError` (also `ValueError`): the order is bad, a length is wrong, an input is not a member or `b` is 0. Correct the listed inputs.
- `NoValueError` (also `ArithmeticError`): a number gets too big.
- See [Errors](#errors) for argument conversion and unexpected failures.

**Example:**

```python
import pyrmathalgebras as algebra

one = [2, 0, 0, 0, 0, 0, 0, 0]
print(algebra.octonion_div_rem_left(1, one, one))
```

Output:

```text
([2, 0, 0, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 0, 0, 0])
```

**Method:** Rounds the exact quotient to the nearest member.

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
A function keeps one name. It looks at the types of its real arguments and picks the form:

- All `float`: the plain form, with the same result as before.
- `numpy.float32` in all of them: the `f32` form. numpy is not imported by this package.
- `int` or `fractions.Fraction` in all of them: the ratio form. The library reads each value as a fraction.
- An `int` beside a `float`: the plain form. An `int` above 2^53 is an error, because a float cannot hold it.
- A `bool` is refused with a `TypeError`.

```python
from fractions import Fraction

import numpy as np
from pyrmathalgebras import norm

print(norm([-1], [3.0, 4.0]))
print(repr(norm([-1], [np.float32(3), np.float32(4)])))
print(norm([-1], [3, 4]))
print(norm([-1], [Fraction(3, 2), 4]))
```

Output:

```text
25.0
np.float32(25.0)
25.0
18.25
```

A value above the range of `f32` or a ratio with a denominator of 0 is an error.
Results that a form gives in a buffer are flat tuples of numbers, in the order of the C buffer.
A function that has no form here is named in the table of `docs/number-forms.tsv` and has one of these reasons:

- the C function takes a structure, a callback, a text or a count that needs a copy;
- the C library has no function of this form;
- the Python package has no function with this name.

Finite means that a number is neither NaN nor infinity.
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

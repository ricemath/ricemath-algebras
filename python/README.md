# pyrmathalgebras

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#vb)

This library does arithmetic with numbers that have more than one part. A complex number has two parts. A quaternion has four. You use such numbers to describe turns in space, motion in space-time and slopes of curves. A game maker uses quaternions to turn a 3D model without a flip. A physicist uses split-complex numbers to add speeds that are near the speed of light. A programmer uses dual numbers to get the exact slope of a formula. The library gives you the product, the inverse, the exponential and more for all these numbers. For example, you can multiply two turns and get one turn that does both.

`pyrmathalgebras` is the Python package of this library. You need no knowledge of Rust to use it.

## Install

```sh
pip install pyrmathalgebras
```

- Python: CPython 3.11 or later. One `abi3` wheel (a ready-made package file) on each platform serves all these versions.
- Wheels: Linux (manylinux, x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (AMD64).
- A wheel has no runtime dependency.
- Import the package with this line:

```python
import pyrmathalgebras as algebra
```

Read the [install guide](https://github.com/ricemath/ricemath-algebras/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-algebras/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-algebras/blob/main/docs/python-notes.md).
The [Python guide](https://github.com/ricemath/ricemath-algebras/blob/main/docs/python.md) has the details of how the package loads and how to build it from source.

## Quick start

The first program gets a result. The signature `sig` picks the algebra: `[-1]` is the complex numbers. An element is a list of numbers, the real number first. The program finds the norm (the squared size) of `3 + 4i`, then its inverse, then the square root of the dual number `4 + 1e` (a value `4` with slope `1`).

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

The second program shows an error. The square root of a negative number has no real answer, so the call raises `NoValueError`.

```python
import pyrmathalgebras as algebra

try:
    algebra.dual_sqrt([-4.0, 1.0])
except algebra.NoValueError as error:
    print(type(error).__name__, error.kind_name)
    print(error.reason)
```

Output:

```text
NoValueError no_value
the derivative does not exist or the power is not real
```

The signature `sig` selects the algebra.
`[]` selects the real numbers, `[-1]` the complex numbers, and `[-1, -1]` the quaternions.
A signature has at most six integers in {-1, 0, 1}.
An element has exactly `2**len(sig)` coefficients, real coefficient first.
A dual input `[a, b]` gives `[f(a), b*f'(a)]`. Set `b = 1` to get the derivative.

## Words to know

- **Element**: one number of an algebra. It is a list of parts, such as the 4 parts of a quaternion.
- **Algebra**: a set of elements with a way to add and multiply them.
- **Signature**: a short list of -1, 0 and 1 that picks the algebra. It has up to 6 values.
- **Doubling**: one step that makes an algebra twice as big. Six doublings give 64 parts.
- **Cayley-Dickson construction**: the rule that makes each new algebra from the one before.
- **Complex number**: a number with 2 parts. The second part squared is -1.
- **Quaternion**: a number with 4 parts. It describes turns in 3D space. The order of a product matters.
- **Octonion**: a number with 8 parts. The grouping of a product matters.
- **Sedenion**: a number with 16 parts.
- **Split-complex number**: a number with 2 parts. The second part squared is +1.
- **Split quaternion**: a number with 4 parts. It is the same as a 2 by 2 real matrix.
- **Dual number**: a number `[value, slope]`. The second part squared is 0. It gives exact slopes.
- **Conjugate**: the same element with the sign of every part changed except the real part.
- **Norm**: the squared size of an element.
- **Commutative**: the order of a product does not matter.
- **Associative**: the grouping of a product does not matter.
- **Rapidity**: the size of a boost. It has no unit and is not an ordinary angle.
- **Basic block**: one of the `2**len(sig)` simple elements that build every element. Its number starts at 0.
- **Out list**: a list that you give to a function. The function writes the answer into it.

## Functions

All functions are in the package `pyrmathalgebras`. A function with an `out` argument writes into that mutable list and returns `None`. A function with a fixed size returns a tuple. Matrix coefficients are in row order. Basic block numbers start at zero. The Python package has no `_f32` form: it uses `float` (binary64) only.

Index:

- **Products and norms**: [`basis_product`](#basis_product), [`mul`](#mul), [`conj`](#conj), [`norm`](#norm)
- **Division and identities**: [`inverse`](#inverse), [`div_right`](#div_right), [`div_left`](#div_left), [`commutator`](#commutator), [`associator`](#associator), [`moufang_left`](#moufang_left), [`moufang_middle`](#moufang_middle), [`moufang_right`](#moufang_right)
- **Algebra tests**: [`is_commutative`](#is_commutative), [`is_associative`](#is_associative), [`is_alternative`](#is_alternative), [`is_flexible`](#is_flexible), [`is_composition`](#is_composition)
- **Exponentials, logarithms and powers**: [`exp`](#exp), [`ln`](#ln), [`powf`](#powf), [`sin`](#sin), [`cos`](#cos), [`sinh`](#sinh), [`cosh`](#cosh)
- **Split-complex numbers**: [`split_polar`](#split_polar), [`split_from_polar`](#split_from_polar), [`to_null_basis`](#to_null_basis), [`from_null_basis`](#from_null_basis), [`split_sqrt`](#split_sqrt), [`split_sin`](#split_sin), [`split_cos`](#split_cos)
- **Split quaternions**: [`split_quaternion_to_matrix`](#split_quaternion_to_matrix), [`split_quaternion_from_matrix`](#split_quaternion_from_matrix), [`split_quaternion_kind`](#split_quaternion_kind)
- **Dual numbers and derivatives**: [`dual_sin`](#dual_sin), [`dual_cos`](#dual_cos), [`dual_tan`](#dual_tan), [`dual_sinh`](#dual_sinh), [`dual_cosh`](#dual_cosh), [`dual_tanh`](#dual_tanh), [`dual_atan`](#dual_atan), [`dual_sqrt`](#dual_sqrt), [`dual_powf`](#dual_powf), [`dual_asin`](#dual_asin), [`dual_acos`](#dual_acos), [`dual_asinh`](#dual_asinh), [`dual_acosh`](#dual_acosh), [`dual_atanh`](#dual_atanh), [`dual_exp_m1`](#dual_exp_m1), [`dual_ln_1p`](#dual_ln_1p)
- **Matrices and the seven-dimensional cross product**: [`left_mul_matrix`](#left_mul_matrix), [`right_mul_matrix`](#right_mul_matrix), [`cross7`](#cross7)
- **Zero divisors**: [`two_term_zero_divisors`](#two_term_zero_divisors), [`is_zero_divisor_pair`](#is_zero_divisor_pair)

### `basis_product`

- **In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.
- **Call:** `def basis_product(sig: Sequence[int], i: int, j: int) -> tuple[int, int]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `i` | `int` | none | Number of the first basic block, from 0. | 0 up to `2**len(sig) - 1` |
| `j` | `int` | none | Number of the second basic block, from 0. | 0 up to `2**len(sig) - 1` |

- **Result:** `tuple[int, int]`: a sign (+1 or -1, or 0 when the algebra has a zero square) and the number of the block that results.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):`i` or `j` is outside its range. Use `i` and `j` in range.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.basis_product([-1, -1], 1, 2))
```

Output:

```text
(1, 3)
```

- **Method:** Follows the doubling rule block by block.

### `mul`

- **In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.
- **Call:** `def mul(sig: Sequence[int], a: Sequence[float], b: Sequence[float], out: MutableSequence[float]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `a` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `b` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `out` | `MutableSequence[float]` | none | A list that receives the answer. The function writes it only when the call succeeds. | at least `2**len(sig)` entries |

- **Result:** `None`. The product, written into `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input has the wrong length, or holds NaN or infinity, or `out` is too short. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A number gets too big for the type, or a step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

sig = [-1, -1]
out = [0.0] * 4
algebra.mul(sig, [1.0, 2.0, 3.0, 4.0], [0.5, -1.0, 2.0, 0.0], out)
print(out)
```

Output:

```text
[-3.5, -8.0, -0.5, 9.0]
```

- **Method:** Applies the Cayley-Dickson doubling rule level by level.

### `conj`

- **In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.
- **Call:** `def conj(sig: Sequence[int], a: Sequence[float], out: MutableSequence[float]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `a` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `out` | `MutableSequence[float]` | none | A list that receives the answer. The function writes it only when the call succeeds. | at least `2**len(sig)` entries |

- **Result:** `None`. The conjugate, written into `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):`a` has the wrong length or holds NaN or infinity, or `out` is too short. Correct the input: use the right length and finite numbers, and give `out` enough room.

- **Example:**

```python
import pyrmathalgebras as algebra

sig = [-1, -1]
out = [0.0] * 4
algebra.conj(sig, [1.0, 2.0, 3.0, 4.0], out)
print(out)
```

Output:

```text
[1.0, -2.0, -3.0, -4.0]
```

- **Method:** Negates every part except the first.

### `norm`

- **In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.
- **Call:** `def norm(sig: Sequence[int], a: Sequence[float]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `a` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |

- **Result:** `float`: the norm of `a`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):`a` has the wrong length or holds NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A square or a sum gets too big. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.norm([-1, -1], [1.0, 2.0, 3.0, 4.0]))
```

Output:

```text
30.0
```

- **Method:** Adds each part squared, weighted by the signature.

### `inverse`

- **In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.
- **Call:** `def inverse(sig: Sequence[int], a: Sequence[float], out: MutableSequence[float]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `a` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `out` | `MutableSequence[float]` | none | A list that receives the answer. The function writes it only when the call succeeds. | at least `2**len(sig)` entries |

- **Result:** `None`. The inverse, written into `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input is invalid or `out` is too short. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):`a` is zero, its norm is zero, or a step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

sig = [-1]
out = [0.0] * 2
algebra.inverse(sig, [3.0, 4.0], out)
print(out)
```

Output:

```text
[0.12, -0.16]
```

- **Method:** Divides the conjugate by the norm.

### `div_right`

- **In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.
- **Call:** `def div_right(sig: Sequence[int], a: Sequence[float], b: Sequence[float], out: MutableSequence[float]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `a` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `b` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `out` | `MutableSequence[float]` | none | A list that receives the answer. The function writes it only when the call succeeds. | at least `2**len(sig)` entries |

- **Result:** `None`. The quotient, written into `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input is invalid or `out` is too short. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):`b` has no inverse or a step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

sig = [-1, -1]
out = [0.0] * 4
algebra.div_right(sig, [1.0, 2.0, 3.0, 4.0], [0.5, -1.0, 2.0, 0.0], out)
print(out)
```

Output:

```text
[0.8571428571428571, 1.9047619047619047, 0.6666666666666666, -0.9523809523809523]
```

- **Method:** Multiplies `a` by the inverse of `b`.

### `div_left`

- **In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.
- **Call:** `def div_left(sig: Sequence[int], a: Sequence[float], b: Sequence[float], out: MutableSequence[float]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `a` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `b` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `out` | `MutableSequence[float]` | none | A list that receives the answer. The function writes it only when the call succeeds. | at least `2**len(sig)` entries |

- **Result:** `None`. The quotient, written into `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input is invalid or `out` is too short. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):`b` has no inverse or a step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

sig = [-1, -1]
out = [0.0] * 4
algebra.div_left(sig, [1.0, 2.0, 3.0, 4.0], [0.5, -1.0, 2.0, 0.0], out)
print(out)
```

Output:

```text
[0.8571428571428571, -1.1428571428571428, -0.8571428571428571, 1.7142857142857142]
```

- **Method:** Multiplies the inverse of `b` by `a`.

### `commutator`

- **In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.
- **Call:** `def commutator(sig: Sequence[int], a: Sequence[float], b: Sequence[float], out: MutableSequence[float]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `a` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `b` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `out` | `MutableSequence[float]` | none | A list that receives the answer. The function writes it only when the call succeeds. | at least `2**len(sig)` entries |

- **Result:** `None`. `a*b - b*a`, written into `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input has the wrong length, or holds NaN or infinity, or `out` is too short. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A number gets too big for the type, or a step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

sig = [-1, -1]
out = [0.0] * 4
algebra.commutator(sig, [1.0, 2.0, 3.0, 4.0], [0.5, -1.0, 2.0, 0.0], out)
print(out)
```

Output:

```text
[0.0, -16.0, -8.0, 14.0]
```

- **Method:** Computes both products and subtracts.

### `associator`

- **In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.
- **Call:** `def associator(sig: Sequence[int], a: Sequence[float], b: Sequence[float], c: Sequence[float], out: MutableSequence[float]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `a` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `b` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `c` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `out` | `MutableSequence[float]` | none | A list that receives the answer. The function writes it only when the call succeeds. | at least `2**len(sig)` entries |

- **Result:** `None`. `(a*b)*c - a*(b*c)`, written into `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input has the wrong length, or holds NaN or infinity, or `out` is too short. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A number gets too big for the type, or a step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

sig = [-1, -1, -1]
out = [0.0] * 8
a = [0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
b = [0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0]
c = [0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]
algebra.associator(sig, a, b, c, out)
print(out)
```

Output:

```text
[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0]
```

- **Method:** Computes both groupings and subtracts.

### `moufang_left`

- **In plain words:** Shows how far three elements are from the left Moufang identity (a law about the order of products). The answer is zero in every alternative algebra, such as the quaternions and the octonions. You need it to test a law of an algebra.
- **Call:** `def moufang_left(sig: Sequence[int], x: Sequence[float], y: Sequence[float], z: Sequence[float], out: MutableSequence[float]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `x` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `y` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `z` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `out` | `MutableSequence[float]` | none | A list that receives the answer. The function writes it only when the call succeeds. | at least `2**len(sig)` entries |

- **Result:** `None`. The difference of the two sides of the identity, written into `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input has the wrong length, or holds NaN or infinity, or `out` is too short. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A number gets too big, or a step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

sig = [-1, -1]
out = [0.0] * 4
algebra.moufang_left(sig, [1.0, 2.0, 3.0, 4.0], [0.5, -1.0, 2.0, 0.0], [0.0, 1.0, 0.0, 2.0], out)
print(out)
```

Output:

```text
[0.0, 0.0, 0.0, 0.0]
```

- **Method:** Computes both sides of the left Moufang identity and subtracts one from the other.

### `moufang_middle`

- **In plain words:** Shows how far three elements are from the middle Moufang identity (a law about the order of products). The answer is zero in every alternative algebra, such as the quaternions and the octonions. You need it to test a law of an algebra.
- **Call:** `def moufang_middle(sig: Sequence[int], x: Sequence[float], y: Sequence[float], z: Sequence[float], out: MutableSequence[float]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `x` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `y` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `z` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `out` | `MutableSequence[float]` | none | A list that receives the answer. The function writes it only when the call succeeds. | at least `2**len(sig)` entries |

- **Result:** `None`. The difference of the two sides of the identity, written into `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input has the wrong length, or holds NaN or infinity, or `out` is too short. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A number gets too big, or a step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

sig = [-1, -1]
out = [0.0] * 4
algebra.moufang_middle(sig, [1.0, 2.0, 3.0, 4.0], [0.5, -1.0, 2.0, 0.0], [0.0, 1.0, 0.0, 2.0], out)
print(out)
```

Output:

```text
[0.0, 0.0, 0.0, 0.0]
```

- **Method:** Computes both sides of the middle Moufang identity and subtracts one from the other.

### `moufang_right`

- **In plain words:** Shows how far three elements are from the right Moufang identity (a law about the order of products). The answer is zero in every alternative algebra, such as the quaternions and the octonions. You need it to test a law of an algebra.
- **Call:** `def moufang_right(sig: Sequence[int], x: Sequence[float], y: Sequence[float], z: Sequence[float], out: MutableSequence[float]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `x` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `y` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `z` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `out` | `MutableSequence[float]` | none | A list that receives the answer. The function writes it only when the call succeeds. | at least `2**len(sig)` entries |

- **Result:** `None`. The difference of the two sides of the identity, written into `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input has the wrong length, or holds NaN or infinity, or `out` is too short. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A number gets too big, or a step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

sig = [-1, -1]
out = [0.0] * 4
algebra.moufang_right(sig, [1.0, 2.0, 3.0, 4.0], [0.5, -1.0, 2.0, 0.0], [0.0, 1.0, 0.0, 2.0], out)
print(out)
```

Output:

```text
[0.0, 0.0, 0.0, 0.0]
```

- **Method:** Computes both sides of the right Moufang identity and subtracts one from the other.

### `is_commutative`

- **In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.
- **Call:** `def is_commutative(sig: Sequence[int]) -> bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |

- **Result:** `bool`: `True` or `False`.
- **Errors:**
  - None. The function always gives a result for a valid `sig`. A wrong `sig` raises `InvalidInputError` (a `ValueError`). Correct the signature.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.is_commutative([-1]), algebra.is_commutative([-1, -1]))
```

Output:

```text
True False
```

- **Method:** Checks every pair of basic blocks.

### `is_associative`

- **In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.
- **Call:** `def is_associative(sig: Sequence[int]) -> bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |

- **Result:** `bool`: `True` or `False`.
- **Errors:**
  - None. The function always gives a result for a valid `sig`. A wrong `sig` raises `InvalidInputError` (a `ValueError`). Correct the signature.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.is_associative([-1, -1]), algebra.is_associative([-1, -1, -1]))
```

Output:

```text
True False
```

- **Method:** Checks every triple of basic blocks.

### `is_alternative`

- **In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.
- **Call:** `def is_alternative(sig: Sequence[int]) -> bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |

- **Result:** `bool`: `True` or `False`.
- **Errors:**
  - None. The function always gives a result for a valid `sig`. A wrong `sig` raises `InvalidInputError` (a `ValueError`). Correct the signature.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.is_alternative([-1, -1, -1]), algebra.is_alternative([-1, -1, -1, -1]))
```

Output:

```text
True False
```

- **Method:** Checks the alternative law on the basic blocks.

### `is_flexible`

- **In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.
- **Call:** `def is_flexible(sig: Sequence[int]) -> bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |

- **Result:** `bool`: `True` or `False`.
- **Errors:**
  - None. The function always gives a result for a valid `sig`. A wrong `sig` raises `InvalidInputError` (a `ValueError`). Correct the signature.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.is_flexible([-1, -1, -1]), algebra.is_flexible([-1, -1, -1, -1]))
```

Output:

```text
True True
```

- **Method:** Checks the flexible law on the basic blocks.

### `is_composition`

- **In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.
- **Call:** `def is_composition(sig: Sequence[int]) -> bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |

- **Result:** `bool`: `True` or `False`.
- **Errors:**
  - None. The function always gives a result for a valid `sig`. A wrong `sig` raises `InvalidInputError` (a `ValueError`). Correct the signature.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.is_composition([-1, -1, -1]), algebra.is_composition([-1, -1, -1, -1]))
```

Output:

```text
True False
```

- **Method:** Checks the composition law on the basic blocks.

### `exp`

- **In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.
- **Call:** `def exp(sig: Sequence[int], a: Sequence[float], out: MutableSequence[float]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `a` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `out` | `MutableSequence[float]` | none | A list that receives the answer. The function writes it only when the call succeeds. | at least `2**len(sig)` entries |

- **Result:** `None`. The exponential, written into `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input has the wrong length, or holds NaN or infinity, or `out` is too short. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

sig = [-1]
out = [0.0] * 2
algebra.exp(sig, [0.0, 3.141592653589793], out)
print(out)
```

Output:

```text
[-1.0, 1.2246467991473532e-16]
```

- **Method:** Splits the element into its real and other parts and uses the series of each part.

### `ln`

- **In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.
- **Call:** `def ln(sig: Sequence[int], a: Sequence[float], out: MutableSequence[float]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `a` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `out` | `MutableSequence[float]` | none | A list that receives the answer. The function writes it only when the call succeeds. | at least `2**len(sig)` entries |

- **Result:** `None`. The logarithm, written into `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):`a` has the wrong length or holds NaN or infinity, or `out` is too short. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):`a` is zero, a negative real number, or outside the set where the logarithm exists, or a step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

sig = [-1]
out = [0.0] * 2
algebra.ln(sig, [3.0, 4.0], out)
print(out)
```

Output:

```text
[1.6094379124341003, 0.9272952180016122]
```

- **Method:** Splits the element into its real and other parts and uses the log of the size and the angle.

### `powf`

- **In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.
- **Call:** `def powf(sig: Sequence[int], a: Sequence[float], p: float, out: MutableSequence[float]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `a` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `p` | `float` | none | The power. | finite |
| `out` | `MutableSequence[float]` | none | A list that receives the answer. The function writes it only when the call succeeds. | at least `2**len(sig)` entries |

- **Result:** `None`. `a` to the power `p`, written into `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):`a` or `p` is invalid, or `out` is too short. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):`ln` fails for `a`, or a step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

sig = [-1]
out = [0.0] * 2
algebra.powf(sig, [3.0, 4.0], 0.5, out)
print(out)
```

Output:

```text
[2.0, 1.0]
```

- **Method:** Computes `exp(p * ln(a))`.

### `sin`

- **In plain words:** Gives the sine of an element of an algebra, not only of a plain number. You need it when an angle is an element, for example a quaternion.
- **Call:** `def sin(sig: Sequence[int], a: Sequence[float], out: MutableSequence[float]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `a` | `Sequence[float]` | rad (the real part) | An element. | exactly `2**len(sig)` finite numbers |
| `out` | `MutableSequence[float]` | none | A list that receives the answer. The function writes it only when the call succeeds. | at least `2**len(sig)` entries |

- **Result:** `None`. The sine, written into `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input has the wrong length, or holds NaN or infinity, or `out` is too short. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

sig = [-1]
out = [0.0] * 2
algebra.sin(sig, [1.0, 1.0], out)
print(out)
```

Output:

```text
[1.2984575814159773, 0.6349639147847361]
```

- **Method:** Splits the element into its real part and its other parts, as `exp` does, then applies the sine.

### `cos`

- **In plain words:** Gives the cosine of an element of an algebra, not only of a plain number. You need it when an angle is an element, for example a quaternion.
- **Call:** `def cos(sig: Sequence[int], a: Sequence[float], out: MutableSequence[float]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `a` | `Sequence[float]` | rad (the real part) | An element. | exactly `2**len(sig)` finite numbers |
| `out` | `MutableSequence[float]` | none | A list that receives the answer. The function writes it only when the call succeeds. | at least `2**len(sig)` entries |

- **Result:** `None`. The cosine, written into `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input has the wrong length, or holds NaN or infinity, or `out` is too short. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

sig = [-1]
out = [0.0] * 2
algebra.cos(sig, [1.0, 1.0], out)
print(out)
```

Output:

```text
[0.8337300251311492, -0.9888977057628651]
```

- **Method:** Splits the element into its real part and its other parts, as `exp` does, then applies the cosine.

### `sinh`

- **In plain words:** Gives the hyperbolic sine of an element of an algebra, not only of a plain number. You need it when an angle is an element, for example a quaternion.
- **Call:** `def sinh(sig: Sequence[int], a: Sequence[float], out: MutableSequence[float]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `a` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `out` | `MutableSequence[float]` | none | A list that receives the answer. The function writes it only when the call succeeds. | at least `2**len(sig)` entries |

- **Result:** `None`. The hyperbolic sine, written into `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input has the wrong length, or holds NaN or infinity, or `out` is too short. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

sig = [-1]
out = [0.0] * 2
algebra.sinh(sig, [1.0, 1.0], out)
print(out)
```

Output:

```text
[0.6349639147847361, 1.2984575814159773]
```

- **Method:** Splits the element into its real part and its other parts, as `exp` does, then applies the hyperbolic sine.

### `cosh`

- **In plain words:** Gives the hyperbolic cosine of an element of an algebra, not only of a plain number. You need it when an angle is an element, for example a quaternion.
- **Call:** `def cosh(sig: Sequence[int], a: Sequence[float], out: MutableSequence[float]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `a` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `out` | `MutableSequence[float]` | none | A list that receives the answer. The function writes it only when the call succeeds. | at least `2**len(sig)` entries |

- **Result:** `None`. The hyperbolic cosine, written into `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input has the wrong length, or holds NaN or infinity, or `out` is too short. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

sig = [-1]
out = [0.0] * 2
algebra.cosh(sig, [1.0, 1.0], out)
print(out)
```

Output:

```text
[0.8337300251311492, 0.9888977057628651]
```

- **Method:** Splits the element into its real part and its other parts, as `exp` does, then applies the hyperbolic cosine.

### `split_polar`

- **In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.
- **Call:** `def split_polar(z: Sequence[float]) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Sequence[float]` | none | A split-complex number `[z0, z1]`. | exactly 2 finite numbers, with `z0 > |z1|` |

- **Result:** `tuple[float, float]`: `[rho, phi]`: the radius (same unit as `z`) and the rapidity (no unit; not an ordinary angle).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):`z` holds NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):`z0 <= |z1|`, or a step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.split_polar([5.0, 3.0]))
```

Output:

```text
(4.000000000000001, 0.6931471805599453)
```

- **Method:** `rho` is the square root of `z0^2 - z1^2`, and `phi` is the inverse hyperbolic tangent of `z1 / z0`.

### `split_from_polar`

- **In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.
- **Call:** `def split_from_polar(rho: float, phi: float) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `float` | same as the result | The radius. | 0 or more, finite |
| `phi` | `float` | none (rapidity) | The rapidity, the size of a boost. It is not an ordinary angle. | finite |

- **Result:** `tuple[float, float]`: `[rho*cosh(phi), rho*sinh(phi)]`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):`rho` is negative, or `rho` or `phi` is NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):`phi` is so large that the result overflows. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.split_from_polar(4.0, 0.5))
```

Output:

```text
(4.510503860825523, 2.0843812219749895)
```

- **Method:** Multiplies the radius by the hyperbolic cosine and sine of the rapidity.

### `to_null_basis`

- **In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.
- **Call:** `def to_null_basis(z: Sequence[float]) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Sequence[float]` | none | A split-complex number `[z0, z1]`. | exactly 2 finite numbers |

- **Result:** `tuple[float, float]`: `[z0 + z1, z0 - z1]`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):`z` holds NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A sum gets too big for the type. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.to_null_basis([5.0, 3.0]))
```

Output:

```text
(8.0, 2.0)
```

- **Method:** Adds and subtracts the two parts.

### `from_null_basis`

- **In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.
- **Call:** `def from_null_basis(p: Sequence[float]) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Sequence[float]` | none | A pair in the null basis `[p0, p1]`. | exactly 2 finite numbers |

- **Result:** `tuple[float, float]`: `[(p0 + p1)/2, (p0 - p1)/2]`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):`p` holds NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.from_null_basis([8.0, 2.0]))
```

Output:

```text
(5.0, 3.0)
```

- **Method:** Adds and subtracts the two parts, then halves them.

### `split_sqrt`

- **In plain words:** Gives the square root of a split-complex number. You need it to halve a boost or to solve `w*w = z`.
- **Call:** `def split_sqrt(z: Sequence[float]) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Sequence[float]` | none | A split-complex number `[z0, z1]`. | exactly 2 finite numbers, with `z0 >= |z1|` |

- **Result:** `tuple[float, float]`: the root, a split-complex number `[w0, w1]`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):`z` holds NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):`z0` is less than `|z1|`, or a step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.split_sqrt([4.0, 0.0]))
```

Output:

```text
(2.0, 0.0)
```

- **Method:** Moves to the null basis, takes the square root of each part and moves back.

### `split_sin`

- **In plain words:** Gives the sine of a split-complex number. You need it for waves in split-complex form.
- **Call:** `def split_sin(z: Sequence[float]) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Sequence[float]` | none | A split-complex number `[z0, z1]`. | exactly 2 finite numbers |

- **Result:** `tuple[float, float]`: the sine, a split-complex number.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):`z` holds NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.split_sin([1.0, 0.5]))
```

Output:

```text
(0.7384602626041288, 0.2590347239999257)
```

- **Method:** Moves to the null basis, takes the sine of each part and moves back.

### `split_cos`

- **In plain words:** Gives the cosine of a split-complex number. You need it for waves in split-complex form.
- **Call:** `def split_cos(z: Sequence[float]) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Sequence[float]` | none | A split-complex number `[z0, z1]`. | exactly 2 finite numbers |

- **Result:** `tuple[float, float]`: the cosine, a split-complex number.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):`z` holds NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.split_cos([1.0, 0.5]))
```

Output:

```text
(0.4741598817790379, -0.4034226801113349)
```

- **Method:** Moves to the null basis, takes the cosine of each part and moves back.

### `split_quaternion_to_matrix`

- **In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.
- **Call:** `def split_quaternion_to_matrix(q: Sequence[float]) -> tuple[float, float, float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `Sequence[float]` | none | A split quaternion, 4 parts. | exactly 4 finite numbers |

- **Result:** `tuple[float, float, float, float]`: four numbers, the matrix in row order.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):`q` holds NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A sum or difference gets too big for the type. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.split_quaternion_to_matrix([1.0, 2.0, 3.0, 4.0]))
```

Output:

```text
(5.0, 5.0, 1.0, -3.0)
```

- **Method:** Puts sums and differences of the four parts in the matrix cells.

### `split_quaternion_from_matrix`

- **In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.
- **Call:** `def split_quaternion_from_matrix(m: Sequence[float]) -> tuple[float, float, float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `Sequence[float]` | none | A 2 by 2 matrix in row order `[m00, m01, m10, m11]`. | exactly 4 finite numbers |

- **Result:** `tuple[float, float, float, float]`: the four parts of the split quaternion.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):`m` holds NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.split_quaternion_from_matrix([4.0, 6.0, 2.0, -2.0]))
```

Output:

```text
(1.0, 2.0, 4.0, 3.0)
```

- **Method:** Adds and subtracts matrix cells and halves them.

### `split_quaternion_kind`

- **In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.
- **Call:** `def split_quaternion_kind(q: Sequence[float]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `Sequence[float]` | none | A split quaternion, 4 parts. | exactly 4 finite numbers |

- **Result:** `int`: 1 (elliptic), 0 (parabolic) or -1 (hyperbolic).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):`q` holds NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A square or a subtraction gets too big for the type. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.split_quaternion_kind([1.0, 3.0, 1.0, 1.0]))
```

Output:

```text
1
```

- **Method:** Takes the sign of `q1^2 - q2^2 - q3^2`.

### `dual_sin`

- **In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.
- **Call:** `def dual_sin(x: Sequence[float]) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | rad (the value part) | A dual number `[value, slope]`. Set `slope` to 1 to get the derivative. | exactly 2 finite numbers |

- **Result:** `tuple[float, float]`: a dual number `(f(value), f'(value) * slope)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input is NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_sin([0.5, 1.0]))
```

Output:

```text
(0.479425538604203, 0.8775825618903728)
```

- **Method:** Uses the rule that the slope of sine is cosine.

### `dual_cos`

- **In plain words:** Gives the cosine of a number and its slope.
- **Call:** `def dual_cos(x: Sequence[float]) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | rad (the value part) | A dual number `[value, slope]`. Set `slope` to 1 to get the derivative. | exactly 2 finite numbers |

- **Result:** `tuple[float, float]`: a dual number `(f(value), f'(value) * slope)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input is NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_cos([0.5, 1.0]))
```

Output:

```text
(0.8775825618903728, -0.479425538604203)
```

- **Method:** Uses the rule that the slope of cosine is minus sine.

### `dual_tan`

- **In plain words:** Gives the tangent of a number and its slope.
- **Call:** `def dual_tan(x: Sequence[float]) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | rad (the value part) | A dual number `[value, slope]`. Set `slope` to 1 to get the derivative. | exactly 2 finite numbers, with `value` away from odd multiples of pi/2 |

- **Result:** `tuple[float, float]`: a dual number `(f(value), f'(value) * slope)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input is NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_tan([0.5, 1.0]))
```

Output:

```text
(0.5463024898437905, 1.2984464104095248)
```

- **Method:** Uses the rule that the slope of tangent is one plus tangent squared.

### `dual_sinh`

- **In plain words:** Gives the hyperbolic sine of a number and its slope.
- **Call:** `def dual_sinh(x: Sequence[float]) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | none | A dual number `[value, slope]`. Set `slope` to 1 to get the derivative. | exactly 2 finite numbers |

- **Result:** `tuple[float, float]`: a dual number `(f(value), f'(value) * slope)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input is NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_sinh([0.5, 1.0]))
```

Output:

```text
(0.5210953054937474, 1.1276259652063807)
```

- **Method:** Uses the rule that the slope of sinh is cosh.

### `dual_cosh`

- **In plain words:** Gives the hyperbolic cosine of a number and its slope.
- **Call:** `def dual_cosh(x: Sequence[float]) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | none | A dual number `[value, slope]`. Set `slope` to 1 to get the derivative. | exactly 2 finite numbers |

- **Result:** `tuple[float, float]`: a dual number `(f(value), f'(value) * slope)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input is NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_cosh([0.5, 1.0]))
```

Output:

```text
(1.1276259652063807, 0.5210953054937474)
```

- **Method:** Uses the rule that the slope of cosh is sinh.

### `dual_tanh`

- **In plain words:** Gives the hyperbolic tangent of a number and its slope.
- **Call:** `def dual_tanh(x: Sequence[float]) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | none | A dual number `[value, slope]`. Set `slope` to 1 to get the derivative. | exactly 2 finite numbers |

- **Result:** `tuple[float, float]`: a dual number `(f(value), f'(value) * slope)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input is NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_tanh([0.5, 1.0]))
```

Output:

```text
(0.46211715726000974, 0.7864477329659276)
```

- **Method:** Uses the rule that the slope of tanh is one minus tanh squared.

### `dual_atan`

- **In plain words:** Gives the angle whose tangent is the number, and its slope.
- **Call:** `def dual_atan(x: Sequence[float]) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | none | A dual number `[value, slope]`. Set `slope` to 1 to get the derivative. | exactly 2 finite numbers |

- **Result:** `tuple[float, float]`: a dual number `(f(value), f'(value) * slope)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input is NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_atan([0.5, 1.0]))
```

Output:

```text
(0.4636476090008061, 0.8)
```

- **Method:** Uses the rule that the slope of arctangent is one over one plus the square.

### `dual_sqrt`

- **In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.
- **Call:** `def dual_sqrt(x: Sequence[float]) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | none | A dual number `[value, slope]`. Set `slope` to 1 to get the derivative. | exactly 2 finite numbers, with `value > 0` |

- **Result:** `tuple[float, float]`: a dual number `(f(value), f'(value) * slope)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input is NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):The value is 0 or less, or a step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_sqrt([4.0, 1.0]))
```

Output:

```text
(2.0, 0.25)
```

- **Method:** Uses the rule that the slope of the square root is one over twice the root.

### `dual_powf`

- **In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.
- **Call:** `def dual_powf(x: Sequence[float], p: float) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | none | A dual number `[value, slope]`. Set `slope` to 1 to get the derivative. | exactly 2 finite numbers, with `value > 0` |
| `p` | `float` | none | The power. | finite |

- **Result:** `tuple[float, float]`: a dual number `(value**p, p * value**(p-1) * slope)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input is NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):The value is 0 or less, or a step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_powf([2.0, 1.0], 3.0))
```

Output:

```text
(8.0, 12.0)
```

- **Method:** Uses the power rule for the slope.

### `dual_asin`

- **In plain words:** Gives the arcsine of a dual number and its exact slope. You need it to get a derivative with no rounding error from a formula.
- **Call:** `def dual_asin(x: Sequence[float]) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | none | A dual number `[value, slope]`. Set `slope` to 1 to get the derivative. | exactly 2 finite numbers, with `-1 < value < 1` |

- **Result:** `tuple[float, float]`: a dual number `(f(value), f'(value) * slope)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input is NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):The value is not between -1 and 1, or a step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_asin([0.5, 1.0]))
```

Output:

```text
(0.5235987755982989, 1.1547005383792517)
```

- **Method:** Uses the rule that the slope of arcsine is one over the square root of one minus the square.

### `dual_acos`

- **In plain words:** Gives the arccosine of a dual number and its exact slope. You need it to get a derivative with no rounding error from a formula.
- **Call:** `def dual_acos(x: Sequence[float]) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | none | A dual number `[value, slope]`. Set `slope` to 1 to get the derivative. | exactly 2 finite numbers, with `-1 < value < 1` |

- **Result:** `tuple[float, float]`: a dual number `(f(value), f'(value) * slope)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input is NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):The value is not between -1 and 1, or a step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_acos([0.5, 1.0]))
```

Output:

```text
(1.0471975511965976, -1.1547005383792517)
```

- **Method:** Uses the rule that the slope of arccosine is minus one over the square root of one minus the square.

### `dual_asinh`

- **In plain words:** Gives the inverse hyperbolic sine of a dual number and its exact slope. You need it to get a derivative with no rounding error from a formula.
- **Call:** `def dual_asinh(x: Sequence[float]) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | none | A dual number `[value, slope]`. Set `slope` to 1 to get the derivative. | exactly 2 finite numbers |

- **Result:** `tuple[float, float]`: a dual number `(f(value), f'(value) * slope)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input is NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_asinh([0.5, 1.0]))
```

Output:

```text
(0.48121182505960347, 0.8944271909999159)
```

- **Method:** Uses the rule that the slope of arcsinh is one over the square root of the square plus one.

### `dual_acosh`

- **In plain words:** Gives the inverse hyperbolic cosine of a dual number and its exact slope. You need it to get a derivative with no rounding error from a formula.
- **Call:** `def dual_acosh(x: Sequence[float]) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | none | A dual number `[value, slope]`. Set `slope` to 1 to get the derivative. | exactly 2 finite numbers, with `value > 1` |

- **Result:** `tuple[float, float]`: a dual number `(f(value), f'(value) * slope)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input is NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):The value is 1 or less, or a step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_acosh([2.0, 1.0]))
```

Output:

```text
(1.3169578969248166, 0.5773502691896258)
```

- **Method:** Uses the rule that the slope of arccosh is one over the square root of the square minus one.

### `dual_atanh`

- **In plain words:** Gives the inverse hyperbolic tangent of a dual number and its exact slope. You need it to get a derivative with no rounding error from a formula.
- **Call:** `def dual_atanh(x: Sequence[float]) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | none | A dual number `[value, slope]`. Set `slope` to 1 to get the derivative. | exactly 2 finite numbers, with `-1 < value < 1` |

- **Result:** `tuple[float, float]`: a dual number `(f(value), f'(value) * slope)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input is NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):The value is not between -1 and 1, or a step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_atanh([0.5, 1.0]))
```

Output:

```text
(0.5493061443340548, 1.3333333333333333)
```

- **Method:** Uses the rule that the slope of arctanh is one over one minus the square.

### `dual_exp_m1`

- **In plain words:** Gives the exponential minus one, `exp(value) - 1`, of a dual number and its exact slope. It is exact for values near zero. You need it to get a derivative with no rounding error from a formula.
- **Call:** `def dual_exp_m1(x: Sequence[float]) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | none | A dual number `[value, slope]`. Set `slope` to 1 to get the derivative. | exactly 2 finite numbers |

- **Result:** `tuple[float, float]`: a dual number `(f(value), f'(value) * slope)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input is NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_exp_m1([0.5, 1.0]))
```

Output:

```text
(0.6487212707001282, 1.6487212707001282)
```

- **Method:** Uses the rule that the slope is the exponential.

### `dual_ln_1p`

- **In plain words:** Gives the logarithm of one plus the value of a dual number and its exact slope. It is exact for values near zero. You need it to get a derivative with no rounding error from a formula.
- **Call:** `def dual_ln_1p(x: Sequence[float]) -> tuple[float, float]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Sequence[float]` | none | A dual number `[value, slope]`. Set `slope` to 1 to get the derivative. | exactly 2 finite numbers, with `value > -1` |

- **Result:** `tuple[float, float]`: a dual number `(f(value), f'(value) * slope)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input is NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):The value is -1 or less, or a step gives no finite number. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.dual_ln_1p([0.5, 1.0]))
```

Output:

```text
(0.4054651081081644, 0.6666666666666666)
```

- **Method:** Uses the rule that the slope is one over one plus the value.

### `left_mul_matrix`

- **In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.
- **Call:** `def left_mul_matrix(sig: Sequence[int], a: Sequence[float], out: MutableSequence[float]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `a` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `out` | `MutableSequence[float]` | none | A list that receives the answer. The function writes it only when the call succeeds. | at least `(2**len(sig))**2` entries |

- **Result:** `None`. The matrix in row order, written into `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):`a` has the wrong length or holds NaN or infinity, or `out` is too short. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A number gets too big for the type. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

sig = [-1]
out = [0.0] * 4
algebra.left_mul_matrix(sig, [3.0, 4.0], out)
print(out)
```

Output:

```text
[3.0, -4.0, 4.0, 3.0]
```

- **Method:** Fills each column with the product of `a` and one basic block.

### `right_mul_matrix`

- **In plain words:** Gives the matrix that multiplies by `a` on the right.
- **Call:** `def right_mul_matrix(sig: Sequence[int], a: Sequence[float], out: MutableSequence[float]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `a` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `out` | `MutableSequence[float]` | none | A list that receives the answer. The function writes it only when the call succeeds. | at least `(2**len(sig))**2` entries |

- **Result:** `None`. The matrix in row order, written into `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):`a` has the wrong length or holds NaN or infinity, or `out` is too short. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A number gets too big for the type. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

sig = [-1]
out = [0.0] * 4
algebra.right_mul_matrix(sig, [3.0, 4.0], out)
print(out)
```

Output:

```text
[3.0, -4.0, 4.0, 3.0]
```

- **Method:** Fills each column with the product of one basic block and `a`.

### `cross7`

- **In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.
- **Call:** `def cross7(u: Sequence[float], v: Sequence[float]) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Sequence[float]` | none | A vector of 7 parts, in the order `e1` to `e7`. | exactly 7 finite numbers |
| `v` | `Sequence[float]` | none | A vector of 7 parts, in the order `e1` to `e7`. | exactly 7 finite numbers |

- **Result:** `tuple[float, ...]`: seven numbers, the cross product.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):`u` or `v` holds NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A product or sum gets too big for the type. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

u = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
v = [0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0]
print(algebra.cross7(u, v))
```

Output:

```text
(0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0)
```

- **Method:** Takes the imaginary part of the octonion product of `(0, u)` and `(0, v)`.

### `two_term_zero_divisors`

- **In plain words:** Lists the pairs of two-term elements that multiply to zero. You need it to find the zero divisors (non-zero elements with a zero product) of an algebra.
- **Call:** `def two_term_zero_divisors(sig: Sequence[int], out: MutableSequence[Sequence[int]]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `out` | `MutableSequence[Sequence[int]]` | none | A list of six-integer tuples that receives the pairs. Its length is the room. | any length, also 0 |

- **Result:** `int`. The number of pairs found. The function also writes the pairs into `out`, as `(i, j, s, k, l, t)`, which stands for `(e_i + s*e_j) * (e_k + t*e_l) = 0`. The count is the full count, also when `out` is shorter.
- **Errors:**
  - None. The function always gives a result for a valid `sig`. A wrong `sig` raises `InvalidInputError` (a `ValueError`). Correct the signature.

- **Example:**

```python
import pyrmathalgebras as algebra

pairs = [(0, 0, 0, 0, 0, 0)] * 3
count = algebra.two_term_zero_divisors([-1, -1, -1, -1], pairs)
print(count)
print(pairs)
```

Output:

```text
336
[(1, 10, 1, 4, 15, -1), (1, 10, 1, 5, 14, 1), (1, 10, 1, 6, 13, -1)]
```

- **Method:** Tries each pair of two-term elements, in the order `i, j, s, k, l, t`.

### `is_zero_divisor_pair`

- **In plain words:** Tells you if two non-zero elements multiply to zero. You need it to find zero divisors.
- **Call:** `def is_zero_divisor_pair(sig: Sequence[int], a: Sequence[float], b: Sequence[float]) -> bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `Sequence[int]` | none | The algebra. `[]` is the real numbers, `[-1]` the complex numbers, `[-1, -1]` the quaternions, `[0]` the dual numbers, `[1]` the split-complex numbers. | 0 to 6 integers, each -1, 0 or 1 |
| `a` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |
| `b` | `Sequence[float]` | none | An element. | exactly `2**len(sig)` finite numbers |

- **Result:** `bool`. `True` when `a` and `b` are both non-zero and `a*b` is zero, else `False`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`):An input has the wrong length or holds NaN or infinity. Correct the input: use the right length and finite numbers, and give `out` enough room.
  - `NoValueError` (also an `ArithmeticError`):A product or sum gets too big. Use other values: the answer does not exist or is too big.

- **Example:**

```python
import pyrmathalgebras as algebra

print(algebra.is_zero_divisor_pair([1], [1.0, 1.0], [1.0, -1.0]))
```

Output:

```text
True
```

- **Method:** Multiplies `a` by `b` and tests every part for zero.

## Errors

All errors of the library are subclasses of `AlgebrasError`:

| Class | Kind | Also inherits |
|---|---|---|
| `InvalidInputError` | 1, invalid_input | `ValueError` |
| `NoValueError` | 2, no_value | `ArithmeticError` |
| `NullPointerError` | 3, null_pointer | `ValueError` |
| `PanicError` | 4, panic | `AlgebrasError` |
| `UnknownError` | 5, unknown_error | `AlgebrasError` |

- `InvalidInputError`: the input is wrong. Examples: a wrong length, a bad signature, an index out of range, NaN or infinity. Correct the input.
- `NoValueError`: the input is valid, but no finite answer exists. Examples: the inverse of zero, the square root of a negative dual value, a result that is too big. Use other values.
- The other three classes show a fault in the package. Report them on the issues page.

Each exception has the attributes `status`, `kind`, `kind_name`, `name`, `reason` and `position`. `name` is the name of the input that is wrong, `reason` tells why, and `position` is the place in that input, or `None`.

```python
import pyrmathalgebras as algebra

try:
    algebra.norm([-1], [1.0])
except ValueError as error:
    print(type(error).__name__, error.kind, error.kind_name)
    print(error.name, error.position)
    print(error.reason)
    print(error)
```

Output:

```text
InvalidInputError 1 invalid_input
a 2
the length must be the dimension of the signature
invalid_input: a: the length must be the dimension of the signature
```

The package writes an output only when the call succeeds.
Argument conversion can also raise `TypeError`, `ValueError` or `OverflowError`.

## Number types

Inputs are sequences of numbers. Coefficients are Python `float` values (IEEE 754 binary64). The package also accepts `int` values and converts them to `float`.
All coefficients are dimensionless (unit `1`). Angles are in radians (`rad`).
Signatures and indices are `int` values. Fixed-size results are tuples of `float`; counts and signs are `int`.

## Accuracy

The Python package calls the same Rust core as the Rust crate, with no other numeric formulas.
Tests replay all test rows through Python and compare the binary64 bits (the exact bits of each number) with the Rust results.
The Rust tests check the mathematics against an independent method with exact fractions and 60-digit numbers.
The largest error found for `float` (binary64) is 1.898 times `epsilon * scale`. Here `epsilon` is the size of one rounding step (about 2.2e-16) and `scale` is the size of the numbers in the calculation.
The [validation report](https://github.com/ricemath/ricemath-algebras/blob/main/docs/validation-report.json) covers all 55 functions.
The [Python guide](https://github.com/ricemath/ricemath-algebras/blob/main/docs/python.md) gives the full API and the build steps.

## Release notes

Newest first. This list holds what a Python user can see. The [full changelog](https://github.com/ricemath/ricemath-algebras/blob/main/CHANGELOG.md) lists all languages.

- Unreleased: this page explains each function in plain words, with inputs, result, errors and an example.
- Python 0.1.1 (2026-12-09): first release of the PyPI package `pyrmathalgebras`. It has the same functions as the Rust crate. Results are bit for bit the same as in Rust.
- Rust core 0.1.1 (2026-12-08) and 0.1.0 (2026-12-07): the crate `ricemath-algebras` on crates.io. The package calls this core.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-algebras/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

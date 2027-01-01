# algebras

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-algebras/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-algebras/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-algebras/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-algebras/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-algebras/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-algebras/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-algebras/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-algebras/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-algebras/blob/main/vb/README.md)

This library does arithmetic with quaternions, octonions, sedenions and other numbers that have more than one part.

- A complex number has 2 parts, a quaternion has 4, an octonion has 8 and a sedenion has 16.
- You use such numbers to describe turns in space, motion in space-time and slopes of curves.
- A game maker uses quaternions to turn a 3D model without a flip.
- A physicist uses split-complex numbers to add speeds that are near the speed of light.
- A programmer uses dual numbers to get the exact slope of a formula.
- The library gives you the product, the inverse, the exponential and more for all these numbers.

Package `algebras` calculates in Cayley-Dickson algebras.
The Cayley-Dickson rule doubles the number of parts at each step.
It covers real, complex, quaternion, octonion and sedenion numbers.
It also covers split and dual forms.

## Install

Run `go get ricemath.com/algebras@v0.1.2`.
Or build from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-algebras
cd ricemath-algebras/go
go build ./...
go test ./...
```

Use Go 1.24 or later.
The package uses only the Go standard library.
It needs no C compiler and no cgo.
Builds are checked for linux/amd64, linux/arm64, darwin/arm64,
windows/amd64, js/wasm and linux/s390x.
These build checks do not promise runtime tests on every platform.
The module path is `ricemath.com/algebras`.
The import line is `import "ricemath.com/algebras"`.

To run the programs below, save one as `go/cmd/demo/main.go` in the checkout.
From `go/`, run `go run ./cmd/demo`.

## Quick start

This complete program calculates a product of basis elements.
A basis element is one building block of an algebra.

```go
package main

import (
	"fmt"

	"ricemath.com/algebras"
)

func main() {
	sig := new(algebras.Signature) // The zero value is the real algebra.
	sign, index, err := algebras.BasisProduct(sig, 0, 0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("e0 * e0 = %d e%d\n", sign, index)
}
```

```text
e0 * e0 = 1 e0
```

This complete program shows how to inspect an error.

```go
package main

import (
	"errors"
	"fmt"

	"ricemath.com/algebras"
)

func main() {
	sig := new(algebras.Signature)
	_, _, err := algebras.BasisProduct(sig, 1, 0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, algebras.ErrInvalidInput))
	var invalid *algebras.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("argument: %s\nreason: %s\n", invalid.Name, invalid.Reason)
	}
}
```

```text
invalid input: true
argument: i
reason: must be below the dimension of the signature
```

## Functions

An element is a list of coefficients, with the real part first.
A coefficient is one number in that list.
A signature selects the algebra with up to six values from -1, 0 and 1.
Its dimension is `sig.Dim()`, from 1 to 64.
Use a non-nil `*Signature` in every call.
The zero value of `Signature` selects the real numbers.

Unit `1` means no physical unit. Unit `rad` means radians.
A radian measures an ordinary angle.
Rapidity measures a hyperbolic angle and has unit `1`.
A dual number `[a, b]` stores a value and a slope.
Its result is `[f(a), f'(a)*b]`, where `f'` is the derivative (rate of change).
The slope has the output unit per input unit, multiplied by the seed `b`.
All examples below use coefficients with no physical unit.
A matrix in row order lists one complete row before the next.

The following index lists the 55 numeric and property functions.
The [NewSignature](#newsignature) and [SignatureStandard](#signaturestandard)
sections explain how to select an algebra.

| Go function | Rust function | Units |
|---|---|---|
| [`Associator`](#associator) | `associator` | 1 |
| [`BasisProduct`](#basisproduct) | `basis_product` | 1 |
| [`Commutator`](#commutator) | `commutator` | 1 |
| [`Conj`](#conj) | `conj` | 1 |
| [`Cos`](#cos) | `cos` | input angles rad; output 1 |
| [`Cosh`](#cosh) | `cosh` | 1 |
| [`Cross7`](#cross7) | `cross7` | 1 |
| [`DivLeft`](#divleft) | `div_left` | 1 |
| [`DivRight`](#divright) | `div_right` | 1 |
| [`DualAcos`](#dualacos) | `dual_acos` | input 1; circular result rad |
| [`DualAcosh`](#dualacosh) | `dual_acosh` | 1 |
| [`DualAsin`](#dualasin) | `dual_asin` | input 1; circular result rad |
| [`DualAsinh`](#dualasinh) | `dual_asinh` | 1 |
| [`DualAtan`](#dualatan) | `dual_atan` | input 1; circular result rad |
| [`DualAtanh`](#dualatanh) | `dual_atanh` | 1 |
| [`DualCos`](#dualcos) | `dual_cos` | input angles rad; output 1 |
| [`DualCosh`](#dualcosh) | `dual_cosh` | 1 |
| [`DualExpM1`](#dualexpm1) | `dual_exp_m1` | 1 |
| [`DualLn1p`](#dualln1p) | `dual_ln_1p` | 1 |
| [`DualPowf`](#dualpowf) | `dual_powf` | 1 |
| [`DualSin`](#dualsin) | `dual_sin` | input angles rad; output 1 |
| [`DualSinh`](#dualsinh) | `dual_sinh` | 1 |
| [`DualSqrt`](#dualsqrt) | `dual_sqrt` | 1 |
| [`DualTan`](#dualtan) | `dual_tan` | input angles rad; output 1 |
| [`DualTanh`](#dualtanh) | `dual_tanh` | 1 |
| [`Exp`](#exp) | `exp` | 1 |
| [`FromNullBasis`](#fromnullbasis) | `from_null_basis` | 1 |
| [`Inverse`](#inverse) | `inverse` | 1 |
| [`IsAlternative`](#isalternative) | `is_alternative` | 1 |
| [`IsAssociative`](#isassociative) | `is_associative` | 1 |
| [`IsCommutative`](#iscommutative) | `is_commutative` | 1 |
| [`IsComposition`](#iscomposition) | `is_composition` | 1 |
| [`IsFlexible`](#isflexible) | `is_flexible` | 1 |
| [`IsZeroDivisorPair`](#iszerodivisorpair) | `is_zero_divisor_pair` | 1 |
| [`LeftMulMatrix`](#leftmulmatrix) | `left_mul_matrix` | 1 |
| [`Ln`](#ln) | `ln` | 1 |
| [`MoufangLeft`](#moufangleft) | `moufang_left` | 1 |
| [`MoufangMiddle`](#moufangmiddle) | `moufang_middle` | 1 |
| [`MoufangRight`](#moufangright) | `moufang_right` | 1 |
| [`Mul`](#mul) | `mul` | 1 |
| [`Norm`](#norm) | `norm` | 1 |
| [`Powf`](#powf) | `powf` | 1 |
| [`RightMulMatrix`](#rightmulmatrix) | `right_mul_matrix` | 1 |
| [`Sin`](#sin) | `sin` | input angles rad; output 1 |
| [`Sinh`](#sinh) | `sinh` | 1 |
| [`SplitCos`](#splitcos) | `split_cos` | input angles rad; output 1 |
| [`SplitFromPolar`](#splitfrompolar) | `split_from_polar` | 1 |
| [`SplitPolar`](#splitpolar) | `split_polar` | 1 |
| [`FromEuler`](#fromeuler) | `from_euler` | 1 |
| [`FromRotationVector`](#fromrotationvector) | `from_rotation_vector` | 1 |
| [`MeanRotation`](#meanrotation) | `mean_rotation` | 1 |
| [`RotationFromMatrix`](#rotationfrommatrix) | `rotation_from_matrix` | 1 |
| [`ToAxisAngle`](#toaxisangle) | `to_axis_angle` | 1 |
| [`ToEuler`](#toeuler) | `to_euler` | 1 |
| [`ToRotationVector`](#torotationvector) | `to_rotation_vector` | 1 |
| [`SplitQuaternionFromMatrix`](#splitquaternionfrommatrix) | `split_quaternion_from_matrix` | 1 |
| [`AngleBetween`](#anglebetween) | `angle_between` | rad |
| [`FromAxisAngle`](#fromaxisangle) | `from_axis_angle` | input angle rad; output 1 |
| [`RotationToMatrix`](#rotationtomatrix) | `rotation_to_matrix` | 1 |
| [`Rotate`](#rotate) | `rotate` | 1 |
| [`Slerp`](#slerp) | `slerp` | 1 |
| [`SplitQuaternionKind`](#splitquaternionkind) | `split_quaternion_kind` | 1 |
| [`SplitQuaternionToMatrix`](#splitquaterniontomatrix) | `split_quaternion_to_matrix` | 1 |
| [`SplitSin`](#splitsin) | `split_sin` | input angles rad; output 1 |
| [`SplitSqrt`](#splitsqrt) | `split_sqrt` | 1 |
| [`ToNullBasis`](#tonullbasis) | `to_null_basis` | 1 |
| [`TwoTermZeroDivisors`](#twotermzerodivisors) | `two_term_zero_divisors` | 1 |


Generic calls show their full Go declarations.
`T` is the coefficient type in the brackets.
Use `float32` for single precision or `float64` for double precision in the same call.
The types must agree for all arguments.
Examples use `float64` unless a different type is shown.
For short examples, use the imports `fmt` and `ricemath.com/algebras`
in a `main` function, as in Quick start.

### Associator

**In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.

**Call:** `func Associator[T int64 | float32 | float64](sig *Signature, a, b, c, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `a` | `[]T` | 1 | an element, a list of exactly `sig.Dim()` finite numbers (no unit) | Exactly sig.Dim() entries; finite |
| `b` | `[]T` | 1 | an element, a list of exactly `sig.Dim()` finite numbers (no unit) | Exactly sig.Dim() entries; finite |
| `c` | `[]T` | 1 | an element, a list of exactly `sig.Dim()` finite numbers (no unit) | Exactly sig.Dim() entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | Length at least sig.Dim() |

**Result:** `out []T; error`; unit 1 unless stated otherwise. `(a*b)*c - a*(b*c)`, written into `out`.

**Errors:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`ErrInvalidInput`); or a number gets too big for the type, or a step gives no finite number (`ErrNoValue`). Correct invalid inputs and provide the stated output size. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(1)
if err != nil {
	panic(err)
}
a := []float64{2, 0.5}
out := make([]float64, 2)
if err := algebras.Associator(sig, a, []float64{1, -0.25}, []float64{0.5, 1}, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[0.000000 0.000000]
```

**Method:** Computes both groupings and subtracts.

### BasisProduct

**In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.

**Call:** `func BasisProduct(sig *Signature, i, j int) (s int8, k int, err error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `i` | `int` | 1 | Basis index | 0 <= index < sig.Dim() |
| `j` | `int` | 1 | Basis index | 0 <= index < sig.Dim() |

**Result:** `(s int8, k int, err error)`; unit 1 unless stated otherwise. A sign (+1 or -1, or 0 when the algebra has a zero square) and the number of the block that results.

**Errors:** `i` or `j` is outside its range (`ErrInvalidInput`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(2)
if err != nil {
	panic(err)
}
sign, index, err := algebras.BasisProduct(sig, 1, 2)
if err != nil {
	panic(err)
}
fmt.Println(sign, index)
```

```text
1 3
```

**Method:** Follows the doubling rule block by block.

### Commutator

**In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.

**Call:** `func Commutator[T int64 | float32 | float64](sig *Signature, a, b, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `a` | `[]T` | 1 | an element, a list of exactly `sig.Dim()` finite numbers (no unit) | Exactly sig.Dim() entries; finite |
| `b` | `[]T` | 1 | an element, a list of exactly `sig.Dim()` finite numbers (no unit) | Exactly sig.Dim() entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | Length at least sig.Dim() |

**Result:** `out []T; error`; unit 1 unless stated otherwise. `a*b - b*a`, written into `out`.

**Errors:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`ErrInvalidInput`); or a number gets too big for the type, or a step gives no finite number (`ErrNoValue`). Correct invalid inputs and provide the stated output size. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(1)
if err != nil {
	panic(err)
}
a := []float64{2, 0.5}
out := make([]float64, 2)
if err := algebras.Commutator(sig, a, []float64{1, -0.25}, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[0.000000 0.000000]
```

**Method:** Computes both products and subtracts.

### Conj

**In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.

**Call:** `func Conj[T int64 | float32 | float64](sig *Signature, a, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `a` | `[]T` | 1 | an element, a list of exactly `sig.Dim()` finite numbers (no unit) | Exactly sig.Dim() entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | Length at least sig.Dim() |

**Result:** `out []T; error`; unit 1 unless stated otherwise. The conjugate, written into `out`.

**Errors:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`ErrInvalidInput`); an `int64` part is the smallest `int64` and cannot change sign (`ErrNoValue`). Correct invalid inputs and provide the stated output size. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(1)
if err != nil {
	panic(err)
}
a := []float64{2, 0.5}
out := make([]float64, 2)
if err := algebras.Conj(sig, a, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[2.000000 -0.500000]
```

**Method:** Negates every part except the first.

### Cos

**In plain words:** Gives the cosine of an element, including all its parts.

**Call:** `func Cos[T float32 | float64](sig *Signature, a, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `a` | `[]T` | rad | Element in basis order | Exactly sig.Dim() entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | Length at least sig.Dim() |

**Result:** `out []T; error`; unit 1 unless stated otherwise. 

**Errors:** A wrong input length, NaN, infinity, or an output slice shorter than sig.Dim() gives `ErrInvalidInput`. A step with no finite result gives `ErrNoValue`. Correct invalid inputs and provide the stated output size. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(1)
if err != nil {
	panic(err)
}
a := []float64{2, 0.5}
out := make([]float64, 2)
if err := algebras.Cos(sig, a, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[-0.469258 -0.473831]
```

**Method:** Splits the real and vector parts and uses circular or hyperbolic cosine factors.

### Cosh

**In plain words:** Gives the hyperbolic cosine of an element, including all its parts.

**Call:** `func Cosh[T float32 | float64](sig *Signature, a, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `a` | `[]T` | 1 | Element in basis order | Exactly sig.Dim() entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | Length at least sig.Dim() |

**Result:** `out []T; error`; unit 1 unless stated otherwise. 

**Errors:** A wrong input length, NaN, infinity, or an output slice shorter than sig.Dim() gives `ErrInvalidInput`. A step with no finite result gives `ErrNoValue`. Correct invalid inputs and provide the stated output size. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(1)
if err != nil {
	panic(err)
}
a := []float64{2, 0.5}
out := make([]float64, 2)
if err := algebras.Cosh(sig, a, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[3.301637 1.738810]
```

**Method:** Splits the real and vector parts and uses hyperbolic or circular cosine factors.

### Cross7

**In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.

**Call:** `func Cross7[T int64 | float32 | float64](u, v [7]T) ([7]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `[7]T` | 1 | First vector | Finite numbers |
| `v` | `[7]T` | 1 | Second vector | Finite numbers |

**Result:** `([7]T, error)`; unit 1 unless stated otherwise. Seven numbers, the cross product.

**Errors:** `u` or `v` holds NaN or infinity (`ErrInvalidInput`); a product or sum gets too big for the type (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.Cross7([7]int64{1, 0, 0, 0, 0, 0, 0}, [7]int64{0, 1, 0, 0, 0, 0, 0})
if err != nil {
	panic(err)
}
fmt.Println(value)
```

```text
[0 0 1 0 0 0 0]
```

**Method:** Takes the imaginary part of the octonion product of `(0, u)` and `(0, v)`.

### DivLeft

**In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.

**Call:** `func DivLeft[T float32 | float64](sig *Signature, a, b, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `a` | `[]T` | 1 | an element (`float32` or `float64`), a list of exactly `sig.Dim()` finite numbers (no unit) | Exactly sig.Dim() entries; finite |
| `b` | `[]T` | 1 | an element that can be inverted, a list of exactly `sig.Dim()` finite numbers (no unit) | Exactly sig.Dim() entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | Length at least sig.Dim() |

**Result:** `out []T; error`; unit 1 unless stated otherwise. The quotient, written into `out`.

**Errors:** an input is invalid or `out` is too short (`ErrInvalidInput`); `b` has no inverse or a step gives no finite number (`ErrNoValue`). Correct invalid inputs and provide the stated output size. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(1)
if err != nil {
	panic(err)
}
a := []float64{2, 0.5}
out := make([]float64, 2)
if err := algebras.DivLeft(sig, a, []float64{1, -0.25}, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[1.764706 0.941176]
```

**Method:** Multiplies the inverse of `b` by `a`.

### DivRight

**In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.

**Call:** `func DivRight[T float32 | float64](sig *Signature, a, b, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `a` | `[]T` | 1 | an element (`float32` or `float64`), a list of exactly `sig.Dim()` finite numbers (no unit) | Exactly sig.Dim() entries; finite |
| `b` | `[]T` | 1 | an element that can be inverted, a list of exactly `sig.Dim()` finite numbers (no unit) | Exactly sig.Dim() entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | Length at least sig.Dim() |

**Result:** `out []T; error`; unit 1 unless stated otherwise. The quotient, written into `out`.

**Errors:** an input is invalid or `out` is too short (`ErrInvalidInput`); `b` has no inverse or a step gives no finite number (`ErrNoValue`). Correct invalid inputs and provide the stated output size. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(1)
if err != nil {
	panic(err)
}
a := []float64{2, 0.5}
out := make([]float64, 2)
if err := algebras.DivRight(sig, a, []float64{1, -0.25}, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[1.764706 0.941176]
```

**Method:** Multiplies `a` by the inverse of `b`.

### DualAcos

**In plain words:** Gives the angle whose cosine is the value and its slope.

**Call:** `func DualAcos[T float32 | float64](x [2]T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[2]T` | 1 | Dual value and input slope | Finite numbers; -1 < x[0] < 1 |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. A dual pair [f(x[0]), f'(x[0])*x[1]]. The value is in rad; the slope follows the derivative units.

**Errors:** NaN or infinity gives `ErrInvalidInput`. A step with no finite result gives `ErrNoValue`. The first part must be strictly between -1 and 1; otherwise `ErrNoValue`. Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.DualAcos([2]float64{0.5, 1})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[1.047198 -1.154701]
```

**Method:** Uses the inverse cosine derivative -1/sqrt(1-a*a), with stable forms for large or small inputs.

### DualAcosh

**In plain words:** Gives the inverse hyperbolic cosine and its slope.

**Call:** `func DualAcosh[T float32 | float64](x [2]T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[2]T` | 1 | Dual value and input slope | Finite numbers; x[0] > 1 |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. A dual pair [f(x[0]), f'(x[0])*x[1]].

**Errors:** NaN or infinity gives `ErrInvalidInput`. A step with no finite result gives `ErrNoValue`. The first part must be greater than 1; otherwise `ErrNoValue`. Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.DualAcosh([2]float64{2, 1})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[1.316958 0.577350]
```

**Method:** Uses the derivative 1/sqrt(a*a-1), with stable forms for large or small inputs.

### DualAsin

**In plain words:** Gives the angle whose sine is the value and its slope.

**Call:** `func DualAsin[T float32 | float64](x [2]T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[2]T` | 1 | Dual value and input slope | Finite numbers; -1 < x[0] < 1 |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. A dual pair [f(x[0]), f'(x[0])*x[1]]. The value is in rad; the slope follows the derivative units.

**Errors:** NaN or infinity gives `ErrInvalidInput`. A step with no finite result gives `ErrNoValue`. The first part must be strictly between -1 and 1; otherwise `ErrNoValue`. Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.DualAsin([2]float64{0.5, 1})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[0.523599 1.154701]
```

**Method:** Uses the inverse sine derivative 1/sqrt(1-a*a), with stable forms for large or small inputs.

### DualAsinh

**In plain words:** Gives the inverse hyperbolic sine and its slope.

**Call:** `func DualAsinh[T float32 | float64](x [2]T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[2]T` | 1 | Dual value and input slope | Finite numbers |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. A dual pair [f(x[0]), f'(x[0])*x[1]].

**Errors:** NaN or infinity gives `ErrInvalidInput`. A step with no finite result gives `ErrNoValue`. Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.DualAsinh([2]float64{0.25, 1})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[0.247466 0.970143]
```

**Method:** Uses the derivative 1/hypot(1,a), with stable forms for large or small inputs.

### DualAtan

**In plain words:** Gives the angle whose tangent is the number, and its slope.

**Call:** `func DualAtan[T float32 | float64](x [2]T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[2]T` | 1 | a dual number `[value, slope]`, two finite numbers (no unit) | Finite numbers |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. A dual number `[f(value), f'(value) * slope]`. The value is in rad; the slope follows the derivative units.

**Errors:** an input is NaN or infinity (`ErrInvalidInput`), or a step gives no finite number (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.DualAtan([2]float64{0.25, 1})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[0.244979 0.941176]
```

**Method:** Uses the rule that the slope of arctangent is one over one plus the square.

### DualAtanh

**In plain words:** Gives the inverse hyperbolic tangent and its slope.

**Call:** `func DualAtanh[T float32 | float64](x [2]T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[2]T` | 1 | Dual value and input slope | Finite numbers; -1 < x[0] < 1 |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. A dual pair [f(x[0]), f'(x[0])*x[1]].

**Errors:** NaN or infinity gives `ErrInvalidInput`. A step with no finite result gives `ErrNoValue`. The first part must be strictly between -1 and 1; otherwise `ErrNoValue`. Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.DualAtanh([2]float64{0.5, 1})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[0.549306 1.333333]
```

**Method:** Uses the derivative 1/(1-a*a), with stable forms for large or small inputs.

### DualCos

**In plain words:** Gives the cosine of a number and its slope.

**Call:** `func DualCos[T float32 | float64](x [2]T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[2]T` | rad | a dual number `[value, slope]`, two finite numbers (no unit) | Finite numbers |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. A dual number `[f(value), f'(value) * slope]`.

**Errors:** an input is NaN or infinity (`ErrInvalidInput`), or a step gives no finite number (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.DualCos([2]float64{0.25, 1})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[0.968912 -0.247404]
```

**Method:** Uses the rule that the slope of cosine is minus sine.

### DualCosh

**In plain words:** Gives the hyperbolic cosine of a number and its slope.

**Call:** `func DualCosh[T float32 | float64](x [2]T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[2]T` | 1 | a dual number `[value, slope]`, two finite numbers (no unit) | Finite numbers |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. A dual number `[f(value), f'(value) * slope]`.

**Errors:** an input is NaN or infinity (`ErrInvalidInput`), or a step gives no finite number (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.DualCosh([2]float64{0.25, 1})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[1.031413 0.252612]
```

**Method:** Uses the rule that the slope of cosh is sinh.

### DualExpM1

**In plain words:** Gives the exponential minus one and its slope.

**Call:** `func DualExpM1[T float32 | float64](x [2]T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[2]T` | 1 | Dual value and input slope | Finite numbers |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. A dual pair [f(x[0]), f'(x[0])*x[1]].

**Errors:** NaN or infinity gives `ErrInvalidInput`. A step with no finite result gives `ErrNoValue`. Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.DualExpM1([2]float64{0.25, 1})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[0.284025 1.284025]
```

**Method:** Uses expm1(a) and the derivative exp(a), with stable forms for large or small inputs.

### DualLn1p

**In plain words:** Gives the natural logarithm of one plus the value and its slope.

**Call:** `func DualLn1p[T float32 | float64](x [2]T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[2]T` | 1 | Dual value and input slope | Finite numbers; x[0] > -1 |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. A dual pair [f(x[0]), f'(x[0])*x[1]].

**Errors:** NaN or infinity gives `ErrInvalidInput`. A step with no finite result gives `ErrNoValue`. The first part must be greater than -1; otherwise `ErrNoValue`. Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.DualLn1p([2]float64{0.25, 1})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[0.223144 0.800000]
```

**Method:** Uses log1p(a) and the derivative 1/(1+a), with stable forms for large or small inputs.

### DualPowf

**In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.

**Call:** `func DualPowf[T float32 | float64](x [2]T, p T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[2]T` | 1 | a dual number `[value, slope]`, two finite numbers (no unit); the value must be greater than 0 | Finite numbers; x[0] > 0 |
| `p` | `T` | 1 | the power, one finite real number | Finite numbers |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. A dual number `[value^p, p * value^(p-1) * slope]`.

**Errors:** an input is NaN or infinity (`ErrInvalidInput`); the value is 0 or less, or a step gives no finite number (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.DualPowf([2]float64{4, 1}, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[2.000000 0.250000]
```

**Method:** Uses the power rule for the slope.

### DualSin

**In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.

**Call:** `func DualSin[T float32 | float64](x [2]T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[2]T` | rad | a dual number `[value, slope]`, two finite numbers (no unit) | Finite numbers |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. A dual number `[f(value), f'(value) * slope]`.

**Errors:** an input is NaN or infinity (`ErrInvalidInput`), or a step gives no finite number (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.DualSin([2]float64{0.25, 1})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[0.247404 0.968912]
```

**Method:** Uses the rule that the slope of sine is cosine.

### DualSinh

**In plain words:** Gives the hyperbolic sine of a number and its slope.

**Call:** `func DualSinh[T float32 | float64](x [2]T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[2]T` | 1 | a dual number `[value, slope]`, two finite numbers (no unit) | Finite numbers |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. A dual number `[f(value), f'(value) * slope]`.

**Errors:** an input is NaN or infinity (`ErrInvalidInput`), or a step gives no finite number (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.DualSinh([2]float64{0.25, 1})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[0.252612 1.031413]
```

**Method:** Uses the rule that the slope of sinh is cosh.

### DualSqrt

**In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.

**Call:** `func DualSqrt[T float32 | float64](x [2]T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[2]T` | 1 | a dual number `[value, slope]`, two finite numbers (no unit) | Finite numbers; x[0] > 0 |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. A dual number `[f(value), f'(value) * slope]`.

**Errors:** an input is NaN or infinity (`ErrInvalidInput`); the value is 0 or less, or a step gives no finite number (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.DualSqrt([2]float64{4, 1})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[2.000000 0.250000]
```

**Method:** Uses the rule that the slope of the square root is one over twice the root.

### DualTan

**In plain words:** Gives the tangent of a number and its slope.

**Call:** `func DualTan[T float32 | float64](x [2]T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[2]T` | rad | a dual number `[value, slope]`, two finite numbers (no unit) | Finite numbers |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. A dual number `[f(value), f'(value) * slope]`.

**Errors:** an input is NaN or infinity (`ErrInvalidInput`), or a step gives no finite number (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.DualTan([2]float64{0.25, 1})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[0.255342 1.065199]
```

**Method:** Uses the rule that the slope of tangent is one plus tangent squared.

### DualTanh

**In plain words:** Gives the hyperbolic tangent of a number and its slope.

**Call:** `func DualTanh[T float32 | float64](x [2]T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[2]T` | 1 | a dual number `[value, slope]`, two finite numbers (no unit) | Finite numbers |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. A dual number `[f(value), f'(value) * slope]`.

**Errors:** an input is NaN or infinity (`ErrInvalidInput`), or a step gives no finite number (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.DualTanh([2]float64{0.25, 1})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[0.244919 0.940015]
```

**Method:** Uses the rule that the slope of tanh is one minus tanh squared.

### Exp

**In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.

**Call:** `func Exp[T float32 | float64](sig *Signature, a, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `a` | `[]T` | 1 | an element, a list of exactly `sig.Dim()` finite numbers (no unit) | Exactly sig.Dim() entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | Length at least sig.Dim() |

**Result:** `out []T; error`; unit 1 unless stated otherwise. The exponential, written into `out`.

**Errors:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`ErrInvalidInput`); or a step gives no finite number (`ErrNoValue`). Correct invalid inputs and provide the stated output size. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(1)
if err != nil {
	panic(err)
}
a := []float64{2, 0.5}
out := make([]float64, 2)
if err := algebras.Exp(sig, a, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[6.484507 3.542502]
```

**Method:** Splits the element into its real and other parts and uses the series of each part.

### FromNullBasis

**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

**Call:** `func FromNullBasis[T float32 | float64](p [2]T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `[2]T` | 1 | `[p0, p1]`, two finite numbers (`float32` or `float64`) | Finite numbers |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. `[(p0 + p1)/2, (p0 - p1)/2]`.

**Errors:** `p` holds NaN or infinity (`ErrInvalidInput`); a step gives no finite number (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.FromNullBasis([2]float64{8, 2})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[5.000000 3.000000]
```

**Method:** Adds and subtracts the two parts, then halves them.

### QuaternionMul

**In plain words:** Multiplies two quaternions with 12 multiplications instead of 16. The exact result equals `Mul`; in `float32` and `float64` the rounding error is larger.

**Call:** `func QuaternionMul[T int64 | float32 | float64](a, b, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]T` | 1 | Left factor, dimensionless coefficients | Exactly 4 entries; finite |
| `b` | `[]T` | 1 | Right factor, dimensionless coefficients | Exactly 4 entries; finite |
| `out` | `[]T` | 1 | Caller storage for the product | Length at least 4 |

**Result:** `out []T; error`; the product `a*b` is written into `out`, unit 1 unless stated otherwise.

**Errors:** an input has the wrong length or a nonfinite value, or `out` is too short (`ErrInvalidInput`); a partial sum or product overflows although `Mul` would not (`ErrNoValue`). Correct the inputs, or use `Mul`.

**Example:** `QuaternionMul([]int64{1,2,3,4}, []int64{5,6,7,8}, out)` gives the same four numbers as `Mul` with the quaternion signature (TestFastProductsEqualMul).

**Method:** The doubling (a, b)(c, d) = (a c + g d* b, d a + b c*) with a complex product of 3 multiplications. Citation: none, read: none, locator: missing.

### OctonionMul

**In plain words:** Multiplies two octonions with 48 multiplications instead of 64. The exact result equals `Mul`; in `float32` and `float64` the rounding error is larger.

**Call:** `func OctonionMul[T int64 | float32 | float64](a, b, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]T` | 1 | Left factor, dimensionless coefficients | Exactly 8 entries; finite |
| `b` | `[]T` | 1 | Right factor, dimensionless coefficients | Exactly 8 entries; finite |
| `out` | `[]T` | 1 | Caller storage for the product | Length at least 8 |

**Result:** `out []T; error`; the product `a*b` is written into `out`, unit 1 unless stated otherwise.

**Errors:** an input has the wrong length or a nonfinite value, or `out` is too short (`ErrInvalidInput`); a partial sum or product overflows although `Mul` would not (`ErrNoValue`). Correct the inputs, or use `Mul`.

**Example:** `QuaternionMul([]int64{1,2,3,4}, []int64{5,6,7,8}, out)` gives the same four numbers as `Mul` with the quaternion signature (TestFastProductsEqualMul).

**Method:** The doubling (a, b)(c, d) = (a c + g d* b, d a + b c*) with a complex product of 3 multiplications. Citation: none, read: none, locator: missing.

### SplitOctonionMul

**In plain words:** Multiplies two split octonions (gammas -1, -1, 1) with 48 multiplications instead of 64. The exact result equals `Mul`; in `float32` and `float64` the rounding error is larger.

**Call:** `func SplitOctonionMul[T int64 | float32 | float64](a, b, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]T` | 1 | Left factor, dimensionless coefficients | Exactly 8 entries; finite |
| `b` | `[]T` | 1 | Right factor, dimensionless coefficients | Exactly 8 entries; finite |
| `out` | `[]T` | 1 | Caller storage for the product | Length at least 8 |

**Result:** `out []T; error`; the product `a*b` is written into `out`, unit 1 unless stated otherwise.

**Errors:** an input has the wrong length or a nonfinite value, or `out` is too short (`ErrInvalidInput`); a partial sum or product overflows although `Mul` would not (`ErrNoValue`). Correct the inputs, or use `Mul`.

**Example:** `QuaternionMul([]int64{1,2,3,4}, []int64{5,6,7,8}, out)` gives the same four numbers as `Mul` with the quaternion signature (TestFastProductsEqualMul).

**Method:** The doubling (a, b)(c, d) = (a c + g d* b, d a + b c*) with a complex product of 3 multiplications. Citation: none, read: none, locator: missing.

### Inverse

**In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.

**Call:** `func Inverse[T float32 | float64](sig *Signature, a, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `a` | `[]T` | 1 | an element that is not zero and has a norm that is not zero (`float32` or `float64`), a list of exactly `sig.Dim()` finite numbers (no unit) | Exactly sig.Dim() entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | Length at least sig.Dim() |

**Result:** `out []T; error`; unit 1 unless stated otherwise. The inverse, written into `out`.

**Errors:** an input is invalid or `out` is too short (`ErrInvalidInput`); `a` is zero, its norm is zero, or a step gives no finite number (`ErrNoValue`). Correct invalid inputs and provide the stated output size. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(1)
if err != nil {
	panic(err)
}
a := []float64{2, 0.5}
out := make([]float64, 2)
if err := algebras.Inverse(sig, a, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[0.470588 -0.117647]
```

**Method:** Divides the conjugate by the norm.

### IsAlternative

**In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.

**Call:** `func IsAlternative(sig *Signature) bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |

**Result:** `bool`; unit 1 unless stated otherwise. `true` or `false`.

**Errors:** None for a non-nil signature.

**Example:**

```go
sig, err := algebras.SignatureStandard(3)
if err != nil {
	panic(err)
}
fmt.Println(algebras.IsAlternative(sig))
```

```text
true
```

**Method:** Checks the alternative law on the basic blocks.

### IsAssociative

**In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.

**Call:** `func IsAssociative(sig *Signature) bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |

**Result:** `bool`; unit 1 unless stated otherwise. `true` or `false`.

**Errors:** None for a non-nil signature.

**Example:**

```go
sig, err := algebras.SignatureStandard(3)
if err != nil {
	panic(err)
}
fmt.Println(algebras.IsAssociative(sig))
```

```text
false
```

**Method:** Checks every triple of basic blocks.

### IsCommutative

**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.

**Call:** `func IsCommutative(sig *Signature) bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |

**Result:** `bool`; unit 1 unless stated otherwise. `true` or `false`.

**Errors:** None for a non-nil signature.

**Example:**

```go
sig, err := algebras.SignatureStandard(3)
if err != nil {
	panic(err)
}
fmt.Println(algebras.IsCommutative(sig))
```

```text
false
```

**Method:** Checks every pair of basic blocks.

### IsComposition

**In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.

**Call:** `func IsComposition(sig *Signature) bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |

**Result:** `bool`; unit 1 unless stated otherwise. `true` or `false`.

**Errors:** None for a non-nil signature.

**Example:**

```go
sig, err := algebras.SignatureStandard(3)
if err != nil {
	panic(err)
}
fmt.Println(algebras.IsComposition(sig))
```

```text
true
```

**Method:** Checks the composition law on the basic blocks.

### IsFlexible

**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

**Call:** `func IsFlexible(sig *Signature) bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |

**Result:** `bool`; unit 1 unless stated otherwise. `true` or `false`.

**Errors:** None for a non-nil signature.

**Example:**

```go
sig, err := algebras.SignatureStandard(3)
if err != nil {
	panic(err)
}
fmt.Println(algebras.IsFlexible(sig))
```

```text
true
```

**Method:** Checks the flexible law on the basic blocks.

### IsZeroDivisorPair

**In plain words:** Tests whether two nonzero elements multiply to zero. Such a pair shows that division can fail in this algebra.

**Call:** `func IsZeroDivisorPair[T int64 | float32 | float64](sig *Signature, a, b []T) (bool, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `a` | `[]T` | 1 | Element in basis order | Exactly sig.Dim() entries; finite |
| `b` | `[]T` | 1 | Element in basis order | Exactly sig.Dim() entries; finite |

**Result:** `(bool, error)`; unit 1 unless stated otherwise. bool: true exactly when a and b are both nonzero and a*b is exactly zero. Float results use no tolerance.

**Errors:** `ErrInvalidInput`: an input has the wrong length or a nonfinite number, or `out` is too short when present. `ErrNoValue`: an arithmetic step overflows. Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.NewSignature([]int8{1})
if err != nil {
	panic(err)
}
zero, err := algebras.IsZeroDivisorPair(sig, []int64{1, 1}, []int64{1, -1})
if err != nil {
	panic(err)
}
fmt.Println(zero)
```

```text
true
```

**Method:** Checks that both elements are nonzero and their ordered product is exactly zero.

### LeftMulMatrix

**In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.

**Call:** `func LeftMulMatrix[T int64 | float32 | float64](sig *Signature, a, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `a` | `[]T` | 1 | an element, a list of exactly `sig.Dim()` finite numbers (no unit) | Exactly sig.Dim() entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | Length at least sig.Dim()*sig.Dim() |

**Result:** `out []T; error`; unit 1 unless stated otherwise. The matrix in row order, written into `out`.

**Errors:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`ErrInvalidInput`); a number gets too big for the type (`ErrNoValue`). Correct invalid inputs and provide the stated output size. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(1)
if err != nil {
	panic(err)
}
a := []float64{2, 0.5}
out := make([]float64, 4)
if err := algebras.LeftMulMatrix(sig, a, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[2.000000 -0.500000 0.500000 2.000000]
```

**Method:** Fills each column with the product of `a` and one basic block.

### Ln

**In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.

**Call:** `func Ln[T float32 | float64](sig *Signature, a, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `a` | `[]T` | 1 | an element that has a logarithm, a list of exactly `sig.Dim()` finite numbers (no unit) | Exactly sig.Dim() entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | Length at least sig.Dim() |

**Result:** `out []T; error`; unit 1 unless stated otherwise. The logarithm, written into `out`.

**Errors:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`ErrInvalidInput`); `a` is zero, a negative real number, or outside the set where the logarithm exists, or a step gives no finite number (`ErrNoValue`). For a = r+v, let q = Norm(v). When q <= 0, require r > sqrt(-q). Negative real inputs are excluded even in complex algebras. Correct invalid inputs and provide the stated output size. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(1)
if err != nil {
	panic(err)
}
a := []float64{2, 0.5}
out := make([]float64, 2)
if err := algebras.Ln(sig, a, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[0.723459 0.244979]
```

**Method:** Splits the element into its real and other parts and uses the log of the size and the angle.

### MoufangLeft

**In plain words:** Measures the difference between z*(x*(z*y)) and ((z*x)*z)*y. Zero means this identity holds for these inputs.

**Call:** `func MoufangLeft[T int64 | float32 | float64](sig *Signature, x, y, z, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `x` | `[]T` | 1 | First element in basis order | Exactly sig.Dim() entries; finite |
| `y` | `[]T` | 1 | Second element | Exactly sig.Dim() entries; finite |
| `z` | `[]T` | 1 | Third element | Exactly sig.Dim() entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | Length at least sig.Dim() |

**Result:** `out []T; error`; unit 1 unless stated otherwise. The difference named above, in out, in basis order.

**Errors:** `ErrInvalidInput`: an input has the wrong length or a nonfinite number, or `out` is too short when present. `ErrNoValue`: an arithmetic step overflows. Correct invalid inputs and provide the stated output size. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(1)
if err != nil {
	panic(err)
}
a := []float64{2, 0.5}
out := make([]float64, 2)
if err := algebras.MoufangLeft(sig, a, []float64{1, -0.25}, []float64{0.5, 1}, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[0.000000 0.000000]
```

**Method:** Computes both grouped products and subtracts.

### MoufangMiddle

**In plain words:** Measures the difference between (z*x)*(y*z) and (z*(x*y))*z. Zero means this identity holds for these inputs.

**Call:** `func MoufangMiddle[T int64 | float32 | float64](sig *Signature, x, y, z, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `x` | `[]T` | 1 | First element in basis order | Exactly sig.Dim() entries; finite |
| `y` | `[]T` | 1 | Second element | Exactly sig.Dim() entries; finite |
| `z` | `[]T` | 1 | Third element | Exactly sig.Dim() entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | Length at least sig.Dim() |

**Result:** `out []T; error`; unit 1 unless stated otherwise. The difference named above, in out, in basis order.

**Errors:** `ErrInvalidInput`: an input has the wrong length or a nonfinite number, or `out` is too short when present. `ErrNoValue`: an arithmetic step overflows. Correct invalid inputs and provide the stated output size. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(1)
if err != nil {
	panic(err)
}
a := []float64{2, 0.5}
out := make([]float64, 2)
if err := algebras.MoufangMiddle(sig, a, []float64{1, -0.25}, []float64{0.5, 1}, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[0.000000 0.000000]
```

**Method:** Computes both grouped products and subtracts.

### MoufangRight

**In plain words:** Measures the difference between x*(z*(y*z)) and ((x*z)*y)*z. Zero means this identity holds for these inputs.

**Call:** `func MoufangRight[T int64 | float32 | float64](sig *Signature, x, y, z, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `x` | `[]T` | 1 | First element in basis order | Exactly sig.Dim() entries; finite |
| `y` | `[]T` | 1 | Second element | Exactly sig.Dim() entries; finite |
| `z` | `[]T` | 1 | Third element | Exactly sig.Dim() entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | Length at least sig.Dim() |

**Result:** `out []T; error`; unit 1 unless stated otherwise. The difference named above, in out, in basis order.

**Errors:** `ErrInvalidInput`: an input has the wrong length or a nonfinite number, or `out` is too short when present. `ErrNoValue`: an arithmetic step overflows. Correct invalid inputs and provide the stated output size. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(1)
if err != nil {
	panic(err)
}
a := []float64{2, 0.5}
out := make([]float64, 2)
if err := algebras.MoufangRight(sig, a, []float64{1, -0.25}, []float64{0.5, 1}, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[0.000000 0.000000]
```

**Method:** Computes both grouped products and subtracts.

### Mul

**In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.

**Call:** `func Mul[T int64 | float32 | float64](sig *Signature, a, b, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `a` | `[]T` | 1 | an element, a list of exactly `sig.Dim()` finite numbers (no unit) | Exactly sig.Dim() entries; finite |
| `b` | `[]T` | 1 | an element, a list of exactly `sig.Dim()` finite numbers (no unit) | Exactly sig.Dim() entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | Length at least sig.Dim() |

**Result:** `out []T; error`; unit 1 unless stated otherwise. The product, written into `out`.

**Errors:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`ErrInvalidInput`); or a number gets too big for the type, or a step gives no finite number (`ErrNoValue`). Correct invalid inputs and provide the stated output size. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(1)
if err != nil {
	panic(err)
}
a := []float64{2, 0.5}
out := make([]float64, 2)
if err := algebras.Mul(sig, a, []float64{1, -0.25}, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[2.125000 0.000000]
```

**Method:** Applies the Cayley-Dickson doubling rule level by level.

### NewSignature

**In plain words:** Makes an algebra from a list of -1, 0 and 1. Use it to choose standard, split or dual numbers.

**Call:** `func NewSignature(gammas []int8) (*Signature, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gammas` | `[]int8` | 1 | Doubling parameters | At most 6 entries; each -1, 0 or 1 |

**Result:** `(*Signature, error)`; unit 1 unless stated otherwise. *Signature, with a copy of the gammas; error is nil on success. Gammas() returns a copy ([]int8); Levels() returns the doubling count (int); Dim() returns 2^Levels() (int). All have unit 1 and no error.

**Errors:** `ErrInvalidInput`: more than six gammas or a value outside -1, 0 and 1. Correct the gamma list. Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.NewSignature([]int8{-1, 1})
if err != nil {
	panic(err)
}
fmt.Println(sig.Gammas(), sig.Levels(), sig.Dim())
```

```text
[-1 1] 2 4
```

**Method:** Copies the checked list of doubling parameters.

### Norm

**In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.

**Call:** `func Norm[T int64 | float32 | float64](sig *Signature, a []T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `a` | `[]T` | 1 | an element, a list of exactly `sig.Dim()` finite numbers (no unit) | Exactly sig.Dim() entries; finite |

**Result:** `(T, error)`; unit 1 unless stated otherwise. One number, the norm of `a`.

**Errors:** `a` has the wrong length or holds NaN or infinity (`ErrInvalidInput`); a square or a sum gets too big (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(1)
if err != nil {
	panic(err)
}
a := []float64{2, 0.5}
value, err := algebras.Norm(sig, a)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
4.250000
```

**Method:** Adds each part squared, weighted by the signature.

### Powf

**In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.

**Call:** `func Powf[T float32 | float64](sig *Signature, a []T, p T, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `a` | `[]T` | 1 | an element that has a logarithm, a list of exactly `sig.Dim()` finite numbers (no unit) | Exactly sig.Dim() entries; finite |
| `p` | `T` | 1 | the power, one finite real number (no unit) | Finite numbers |
| `out` | `[]T` | 1 | Caller storage for the result | Length at least sig.Dim() |

**Result:** `out []T; error`; unit 1 unless stated otherwise. `a` to the power `p`, written into `out`.

**Errors:** `a` or `p` is invalid, or `out` is too short (`ErrInvalidInput`); `ln` fails for `a`, or a step gives no finite number (`ErrNoValue`). For a = r+v, let q = Norm(v). When q <= 0, require r > sqrt(-q). Negative real inputs are excluded even in complex algebras. The logarithm domain also applies when p is zero. Correct invalid inputs and provide the stated output size. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(1)
if err != nil {
	panic(err)
}
a := []float64{2, 0.5}
out := make([]float64, 2)
if err := algebras.Powf(sig, a, 0.5, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[1.425053 0.175432]
```

**Method:** Computes `exp(p * ln(a))`.

### RightMulMatrix

**In plain words:** Gives the matrix that multiplies by `a` on the right.

**Call:** `func RightMulMatrix[T int64 | float32 | float64](sig *Signature, a, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `a` | `[]T` | 1 | an element, a list of exactly `sig.Dim()` finite numbers (no unit) | Exactly sig.Dim() entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | Length at least sig.Dim()*sig.Dim() |

**Result:** `out []T; error`; unit 1 unless stated otherwise. The matrix in row order, written into `out`.

**Errors:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`ErrInvalidInput`); a number gets too big for the type (`ErrNoValue`). Correct invalid inputs and provide the stated output size. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(1)
if err != nil {
	panic(err)
}
a := []float64{2, 0.5}
out := make([]float64, 4)
if err := algebras.RightMulMatrix(sig, a, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[2.000000 -0.500000 0.500000 2.000000]
```

**Method:** Fills each column with the product of one basic block and `a`.

### SignatureStandard

**In plain words:** Makes the standard algebra for a given number of doublings. Use 1 for complex numbers, 2 for quaternions and 3 for octonions.

**Call:** `func SignatureStandard(levels int) (*Signature, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | `int` | 1 | Number of doublings | 0 to 6 |

**Result:** `(*Signature, error)`; unit 1 unless stated otherwise. *Signature, with a copy of the gammas; error is nil on success. Gammas() returns a copy ([]int8); Levels() returns the doubling count (int); Dim() returns 2^Levels() (int). All have unit 1 and no error.

**Errors:** `ErrInvalidInput`: levels outside 0 to 6. Correct the doubling count. Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(2)
if err != nil {
	panic(err)
}
fmt.Println(sig.Gammas(), sig.Dim())
```

```text
[-1 -1] 4
```

**Method:** Sets every doubling parameter to -1.

### Sin

**In plain words:** Gives the sine of an element, including all its parts.

**Call:** `func Sin[T float32 | float64](sig *Signature, a, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `a` | `[]T` | rad | Element in basis order | Exactly sig.Dim() entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | Length at least sig.Dim() |

**Result:** `out []T; error`; unit 1 unless stated otherwise. 

**Errors:** A wrong input length, NaN, infinity, or an output slice shorter than sig.Dim() gives `ErrInvalidInput`. A step with no finite result gives `ErrNoValue`. Correct invalid inputs and provide the stated output size. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(1)
if err != nil {
	panic(err)
}
a := []float64{2, 0.5}
out := make([]float64, 2)
if err := algebras.Sin(sig, a, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[1.025347 -0.216852]
```

**Method:** Splits the real and vector parts and uses circular or hyperbolic sine factors.

### Sinh

**In plain words:** Gives the hyperbolic sine of an element, including all its parts.

**Call:** `func Sinh[T float32 | float64](sig *Signature, a, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `a` | `[]T` | 1 | Element in basis order | Exactly sig.Dim() entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | Length at least sig.Dim() |

**Result:** `out []T; error`; unit 1 unless stated otherwise. 

**Errors:** A wrong input length, NaN, infinity, or an output slice shorter than sig.Dim() gives `ErrInvalidInput`. A step with no finite result gives `ErrNoValue`. Correct invalid inputs and provide the stated output size. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
sig, err := algebras.SignatureStandard(1)
if err != nil {
	panic(err)
}
a := []float64{2, 0.5}
out := make([]float64, 2)
if err := algebras.Sinh(sig, a, out); err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", out)
```

```text
[3.182869 1.803693]
```

**Method:** Splits the real and vector parts and uses hyperbolic or circular sine factors.

### SplitCos

**In plain words:** Gives the cosine of a split-complex number.

**Call:** `func SplitCos[T float32 | float64](z [2]T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `[2]T` | rad | Split-complex value | Finite numbers |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. 

**Errors:** NaN or infinity gives `ErrInvalidInput`. A step with no finite result gives `ErrNoValue`. Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.SplitCos([2]float64{0.5, 0.25})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[0.850301 -0.118612]
```

**Method:** Uses [cos(a)*cos(b), -sin(a)*sin(b)].

### SplitFromPolar

**In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.

**Call:** `func SplitFromPolar[T float32 | float64](rho, phi T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho` | `T` | 1 | radius, finite, 0 or more | Finite; >= 0 |
| `phi` | `T` | 1 | rapidity, finite, no unit | Finite numbers |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. `[rho*cosh(phi), rho*sinh(phi)]`.

**Errors:** `rho` is negative, or `rho` or `phi` is NaN or infinity (`ErrInvalidInput`); `phi` is so large that the result overflows (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.SplitFromPolar(2.0, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[2.255252 1.042191]
```

**Method:** Multiplies the radius by the hyperbolic cosine and sine of the rapidity.

### SplitPolar

**In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.

**Call:** `func SplitPolar[T float32 | float64](z [2]T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `[2]T` | 1 | `[z0, z1]`, two finite numbers with the same unit; `z0` must be greater than `&#124;z1&#124;` | Finite numbers |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. `[rho, phi]`: the radius (same unit as `z`) and the rapidity (no unit; not an ordinary angle). Index 0 is rho; index 1 is phi.

**Errors:** `z` holds NaN or infinity (`ErrInvalidInput`); `z0 <= |z1|`, or a step gives no finite number (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.SplitPolar([2]float64{5, 3})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[4.000000 0.693147]
```

**Method:** `rho` is the square root of `z0^2 - z1^2`, and `phi` is the inverse hyperbolic tangent of `z1 / z0`.

### FromEuler

**In plain words:** Builds a rotation quaternion from three Euler angles. The angles turn about fixed axes, in the order of the letters of the order name.

**Call:** `func FromEuler[T float32 | float64](angles [3]T, order EulerOrder) ([4]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angles` | `[3]T` | rad | three angles, in the order of the letters | Finite numbers |
| `order` | `EulerOrder` | 1 | one of the twelve orders, for example `EulerXYZ` | `EulerXYZ` to `EulerZYZ` |

**Result:** `([4]T, error)`; The unit quaternion [w, x, y, z].

**Errors:** `angles` holds NaN or infinity, or `order` is not one of the twelve orders (`ErrInvalidInput`); a step gives no finite number (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
q, err := algebras.FromEuler([3]float64{1.5707963267948966, 0, 0}, algebras.EulerXYZ)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", q)
```

```text
[0.707107 0.707107 0.000000 0.000000]
```

**Method:** Makes one axis rotation for each angle and multiplies them in order.

### FromRotationVector

**In plain words:** Turns a rotation vector into a quaternion. The direction of the vector is the axis. Its length is the angle.

**Call:** `func FromRotationVector[T float32 | float64](v [3]T) ([4]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `[3]T` | rad | the rotation vector | Finite numbers |

**Result:** `([4]T, error)`; The unit quaternion [w, x, y, z].

**Errors:** `v` holds NaN or infinity (`ErrInvalidInput`); the length of `v` is not a finite number (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
q, err := algebras.FromRotationVector([3]float64{0, 0, 3.141592653589793})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", q)
```

```text
[0.000000 0.000000 0.000000 1.000000]
```

**Method:** For a very small length the function uses the first-order form, so it does not divide an underflowed half-angle. Other lengths use the axis and the angle.

### MeanRotation

**In plain words:** Finds the weighted mean of some rotations. The sign of a quaternion has no effect.

**Call:** `func MeanRotation[T float32 | float64](quaternions [][4]T, weights []T) ([4]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `quaternions` | `[][4]T` | 1 | one or more quaternions [w, x, y, z] | Finite, not all zero |
| `weights` | `[]T` | 1 | one weight for each quaternion | Finite, not negative, with a positive sum |

**Result:** `([4]T, error)`; The unit quaternion of the mean rotation.

**Errors:** `quaternions` is empty, or the number of weights differs, or a weight or a quaternion is not valid (`ErrInvalidInput`); a step gives no finite number (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
q, err := algebras.MeanRotation([][4]float64{{1, 0, 0, 0}, {1, 0, 0, 0}}, []float64{1, 1})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", q)
```

```text
[1.000000 0.000000 0.000000 0.000000]
```

**Method:** Adds the weighted matrices `w q q^T` and takes the eigenvector of the largest eigenvalue with Jacobi turns.

### RotationFromMatrix

**In plain words:** Reads a 3 by 3 rotation matrix back as a quaternion.

**Call:** `func RotationFromMatrix[T float32 | float64](matrix [9]T) ([4]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `matrix` | `[9]T` | 1 | nine numbers, a matrix in row order | A proper rotation: the residuals of `M M^T - I` and `det(M) - 1` are at most 128 epsilon |

**Result:** `([4]T, error)`; The unit quaternion [w, x, y, z].

**Errors:** `matrix` holds NaN or infinity, is not orthogonal, or does not have determinant one (`ErrInvalidInput`); a step gives no finite number (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
q, err := algebras.RotationFromMatrix([9]float64{1, 0, 0, 0, 1, 0, 0, 0, 1})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", q)
```

```text
[1.000000 0.000000 0.000000 0.000000]
```

**Method:** Takes the largest of four squared quaternion parts and finds the other parts from the matrix cells. The function does not correct a bad matrix.

### ToAxisAngle

**In plain words:** Gives the axis and the angle of a rotation quaternion.

**Call:** `func ToAxisAngle[T float32 | float64](q [4]T) ([3]T, T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `[4]T` | 1 | a quaternion [w, x, y, z]; the function scales it to length 1 | Finite, not all zero |

**Result:** `([3]T, T, error)`; The unit axis, and the angle in rad. The sign of the quaternion is chosen so that `w` is not negative. For no rotation the axis is [1, 0, 0] and the angle is 0.

**Errors:** `q` holds NaN or infinity, or is zero (`ErrInvalidInput`); a step gives no finite number (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
axis, angle, err := algebras.ToAxisAngle([4]float64{0.5, 0.5, 0.5, 0.5})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f\n", axis, angle)
```

```text
[0.577350 0.577350 0.577350] 2.094395
```

**Method:** The angle is `2 atan2(|v|, w)`, with `v` the vector part, so small angles keep their relative accuracy.

### ToEuler

**In plain words:** Gives three Euler angles for a rotation quaternion, and a flag for gimbal lock.

**Call:** `func ToEuler[T float32 | float64](q [4]T, order EulerOrder) ([3]T, bool, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `[4]T` | 1 | a quaternion [w, x, y, z]; the function scales it to length 1 | Finite, not all zero |
| `order` | `EulerOrder` | 1 | one of the twelve orders, for example `EulerXYZ` | `EulerXYZ` to `EulerZYZ` |

**Result:** `([3]T, bool, error)`; The three angles in rad, and `true` when the rotation is at gimbal lock. At lock the third angle is 0.

**Errors:** `q` holds NaN or infinity or is zero, or `order` is not one of the twelve orders (`ErrInvalidInput`); a step gives no finite number (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
angles, locked, err := algebras.ToEuler([4]float64{0.707107, 0.707107, 0, 0}, algebras.EulerXYZ)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f %v\n", angles[0], locked)
```

```text
1.5708 false
```

**Method:** Makes the rotation matrix and reads the angles from its cells with `atan2`. Lock is the case that the two cells that fix the middle angle are at most 16 epsilon.

### ToRotationVector

**In plain words:** Gives the rotation vector of a quaternion: the axis times the angle.

**Call:** `func ToRotationVector[T float32 | float64](q [4]T) ([3]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `[4]T` | 1 | a quaternion [w, x, y, z]; the function scales it to length 1 | Finite, not all zero |

**Result:** `([3]T, error)`; The vector in rad. Its length is at most pi.

**Errors:** `q` holds NaN or infinity, or is zero (`ErrInvalidInput`); a step gives no finite number (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
v, err := algebras.ToRotationVector([4]float64{0.5, 0.5, 0.5, 0.5})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", v)
```

```text
[1.209200 1.209200 1.209200]
```

**Method:** Uses `ToAxisAngle` and multiplies the axis by the angle.

### SplitQuaternionFromMatrix

**In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.

**Call:** `func SplitQuaternionFromMatrix[T float32 | float64](m [4]T) ([4]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `[4]T` | 1 | four finite numbers, a matrix in row order (`float32` or `float64`) | Finite numbers |

**Result:** `([4]T, error)`; unit 1 unless stated otherwise. The four parts of the split quaternion. Parts are [q0, q1, q2, q3], real part first.

**Errors:** `m` holds NaN or infinity (`ErrInvalidInput`); a step gives no finite number (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.SplitQuaternionFromMatrix([4]float64{5, 5, 1, -3})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[1.000000 2.000000 3.000000 4.000000]
```

**Method:** Adds and subtracts matrix cells and halves them.

### SplitQuaternionKind

**In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.

**Call:** `func SplitQuaternionKind[T int64 | float32 | float64](q [4]T) (int8, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `[4]T` | 1 | `[q0, q1, q2, q3]`, four finite numbers; `q0` does not change the answer | Finite numbers |

**Result:** `(int8, error)`; unit 1 unless stated otherwise. 1, 0 or -1. Elliptic means a negative vector square; hyperbolic means a positive vector square; parabolic means zero.

**Errors:** `q` holds NaN or infinity (`ErrInvalidInput`); a square or a subtraction gets too big for the type (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.SplitQuaternionKind([4]int64{1, 2, 3, 4})
if err != nil {
	panic(err)
}
fmt.Println(value)
```

```text
-1
```

**Method:** Takes the sign of `q1^2 - q2^2 - q3^2`.

### RotationToMatrix

**In plain words:** Writes the rotation of a quaternion as a 3 by 3 matrix. You need it to turn many vectors with matrix tools.

**Call:** `func RotationToMatrix[T float32 | float64](q [4]T) ([9]T, error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `[4]T` | 1 | `[w, x, y, z]`, four finite numbers; the function scales q to length 1 | Not all zero |

**Result:** `([9]T, error)`; the matrix in row order. The rotation is active: it turns vectors against the clock about the axis.

**Errors:** `q` is zero, or holds NaN or infinity (`ErrInvalidInput`, name `q`); a product gets too big for the type (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**
```go
m, _ := algebras.RotationToMatrix([4]float64{1, 0, 0, 0})
fmt.Println(m)
```
```text
[1 0 0 0 1 0 0 0 1]
```

**Method:** Scales `q` to length 1, then uses the usual formula with products of its parts. Same as Rust `rotation_to_matrix`.

### Rotate

**In plain words:** Turns a 3-D vector with the rotation of a quaternion.

**Call:** `func Rotate[T float32 | float64](q [4]T, v [3]T) ([3]T, error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `[4]T` | 1 | `[w, x, y, z]`, four finite numbers; the function scales q to length 1 | Not all zero |
| `v` | `[3]T` | 1 | The vector to turn | Finite numbers |

**Result:** `([3]T, error)`; the turned vector.

**Errors:** `q` is zero or not finite (`ErrInvalidInput`, name `q`); `v` holds NaN or infinity (`ErrInvalidInput`, name `v`); a product gets too big for the type (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**
```go
y, _ := algebras.Rotate([4]float64{1, 0, 0, 0}, [3]float64{1, 2, 3})
fmt.Println(y)
```
```text
[1 2 3]
```

**Method:** Builds the matrix of `RotationToMatrix` and multiplies it with `v`. Same as Rust `rotate`.

### FromAxisAngle

**In plain words:** Makes the quaternion of a turn by an angle about an axis.

**Call:** `func FromAxisAngle[T float32 | float64](axis [3]T, angle T) ([4]T, error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `axis` | `[3]T` | 1 | The axis of the turn; the function scales it to length 1 | Finite, not all zero |
| `angle` | `T` | rad | The angle of the turn | Finite number |

**Result:** `([4]T, error)`; the quaternion `[w, x, y, z]` of length 1.

**Errors:** `axis` is zero or not finite (`ErrInvalidInput`, name `axis`); `angle` is NaN or infinite (`ErrInvalidInput`, name `angle`); a product gets too big (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**
```go
q, _ := algebras.FromAxisAngle([3]float64{0, 0, 1}, 0)
fmt.Println(q)
```
```text
[1 0 0 0]
```

**Method:** Uses `w = cos(angle/2)` and the unit axis times `sin(angle/2)`. Same as Rust `from_axis_angle`.

### AngleBetween

**In plain words:** Gives the smallest angle that turns one rotation into another.

**Call:** `func AngleBetween[T float32 | float64](a, b [4]T) (T, error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[4]T` | 1 | First quaternion `[w, x, y, z]` | Finite, not all zero |
| `b` | `[4]T` | 1 | Second quaternion `[w, x, y, z]` | Finite, not all zero |

**Result:** `(T, error)`; the angle in rad, from 0 to pi. The sign of a quaternion does not change it.

**Errors:** `a` or `b` is zero or not finite (`ErrInvalidInput`, name `a` or `b`); a product gets too big (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**
```go
angle, _ := algebras.AngleBetween([4]float64{1, 0, 0, 0}, [4]float64{0, 1, 0, 0})
fmt.Println(angle)
```
```text
3.141592653589793
```

**Method:** Multiplies the conjugate of `a` with `b` and takes `2 * atan2(length of the vector part, abs(w))`. Same as Rust `angle_between`.

### Slerp

**In plain words:** Gives a rotation on the short arc between two rotations.

**Call:** `func Slerp[T float32 | float64](a, b [4]T, t T) ([4]T, error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[4]T` | 1 | Start quaternion | Finite, not all zero |
| `b` | `[4]T` | 1 | End quaternion | Finite, not all zero |
| `t` | `T` | 1 | Place on the arc | 0 to 1 |

**Result:** `([4]T, error)`; the quaternion of length 1. At a half turn, one of the two short arcs is used.

**Errors:** `a` or `b` is zero or not finite (`ErrInvalidInput`, name `a` or `b`); `t` is NaN, infinite or outside 0 to 1 (`ErrInvalidInput`, name `t`); a product gets too big (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**
```go
q, _ := algebras.Slerp([4]float64{1, 0, 0, 0}, [4]float64{1, 0, 0, 0}, 0.5)
fmt.Println(q)
```
```text
[1 0 0 0]
```

**Method:** Takes the rotation vector of `conj(a) * b`, scales it by `t`, turns it into a quaternion and multiplies with `a`. Same as Rust `slerp`.

### IntervalMul

**In plain words:** Multiplies two elements with interval coefficients. The result holds the product of every pair of elements.

**Call:** `func IntervalMul(sig *Signature, a, b []Interval) ([]Interval, error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Signature of the algebra | Valid signature |
| `a` | `[]Interval` | unit of a | First factor | Length is the dimension of `sig` |
| `b` | `[]Interval` | unit of b | Second factor | Length is the dimension of `sig` |

**Result:** `([]Interval, error)`; the product, unit of `a` times unit of `b`. Each end is moved out by one step unless the float operation is exact.

**Errors:** A wrong length or an invalid interval (`ErrInvalidInput`, name `a`, `b` or `lo`); a result that is not finite (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Method:** Multiplies the four end pairs of each coefficient pair, keeps the lowest and highest end, and adds the signed terms. Same as Rust `mul_interval`.

**Example:**
```go
sig, _ := algebras.NewSignature([]int8{-1})
a := []algebras.Interval{{Lo: 1, Hi: 1}, {Lo: 0, Hi: 0}}
b := []algebras.Interval{{Lo: 2, Hi: 2}, {Lo: 0, Hi: 0}}
v, _ := algebras.IntervalMul(sig, a, b)
fmt.Println(v)
```
```text
[{2 2} {0 0}]
```

### IntervalNorm

**In plain words:** Gives an interval that holds the norm of every element with these interval coefficients.

**Call:** `func IntervalNorm(sig *Signature, a []Interval) (Interval, error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Signature of the algebra | Valid signature |
| `a` | `[]Interval` | unit of a | The element | Length is the dimension of `sig` |

**Result:** `(Interval, error)`; the norm, unit of `a` squared.

**Errors:** A wrong length or an invalid interval (`ErrInvalidInput`, name `a` or `lo`); a result that is not finite (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Method:** Adds the signed squares of the coefficient intervals; a square of an interval that holds 0 starts at 0. Same as Rust `norm_interval`.

**Example:**
```go
sig, _ := algebras.NewSignature([]int8{-1})
a := []algebras.Interval{{Lo: 3, Hi: 3}, {Lo: 4, Hi: 4}}
v, _ := algebras.IntervalNorm(sig, a)
fmt.Println(v)
```
```text
{25 25}
```

### InputStep

**In plain words:** Makes the step that pushes input number `k`.

**Call:** `func InputStep(k int) Step`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `int` | 1 | Input number | 0 or more |

**Result:** `Step`; a step of kind `StepInput`.

**Errors:** None. `CheckExpression` finds a bad number.

**Method:** Sets `Kind` to `StepInput` and `Input` to `k`.

**Example:**
```go
s := algebras.InputStep(2)
fmt.Println(s.Input)
```
```text
2
```

### CheckExpression

**In plain words:** Checks a postfix expression and gives the stack size that it needs.

**Call:** `func CheckExpression(steps []Step, inputCount int) (int, error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `steps` | `[]Step` | 1 | The expression in postfix order | Any length |
| `inputCount` | `int` | 1 | Number of inputs | 0 or more |

**Result:** `(int, error)`; the largest number of elements on the stack.

**Errors:** Too few elements on the stack, an input number out of range, or a final stack that does not hold exactly one element (`ErrInvalidInput`, name `steps`, with the position). Correct the expression.

**Method:** Counts the stack depth step by step. Same as Rust `check_expression`.

**Example:**
```go
steps := []algebras.Step{algebras.InputStep(0), algebras.InputStep(1), {Kind: algebras.StepMul}}
n, _ := algebras.CheckExpression(steps, 2)
fmt.Println(n)
```
```text
2
```

### LeftBracketing

**In plain words:** Makes the word `((x0*x1)*x2)*...` of `n` factors.

**Call:** `func LeftBracketing(n int) ([]Step, error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | 1 | Number of factors | 1 or more |

**Result:** `([]Step, error)`; `2n - 1` steps.

**Errors:** `n` below 1 (`ErrInvalidInput`, name `n`). Use at least one factor.

**Method:** Same as Rust `left_bracketing`.

**Example:**
```go
w, _ := algebras.LeftBracketing(3)
fmt.Println(len(w), w[3].Input)
```
```text
5 2
```

### RightBracketing

**In plain words:** Makes the word `x0*(x1*(x2*...))` of `n` factors. It is the first word of the walk of `NextBracketing`.

**Call:** `func RightBracketing(n int) ([]Step, error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | 1 | Number of factors | 1 or more |

**Result:** `([]Step, error)`; `2n - 1` steps.

**Errors:** `n` below 1 (`ErrInvalidInput`, name `n`). Use at least one factor.

**Method:** Same as Rust `right_bracketing`.

**Example:**
```go
w, _ := algebras.RightBracketing(3)
fmt.Println(len(w), w[2].Input, w[3].Kind == algebras.StepMul)
```
```text
5 2 true
```

### BalancedBracketing

**In plain words:** Makes the word that splits the factors in two halves at each level (the left half gets `n / 2`).

**Call:** `func BalancedBracketing(n int) ([]Step, error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | 1 | Number of factors | 1 or more |

**Result:** `([]Step, error)`; `2n - 1` steps.

**Errors:** `n` below 1 (`ErrInvalidInput`, name `n`). Use at least one factor.

**Method:** Same as Rust `balanced_bracketing`.

**Example:**
```go
w, _ := algebras.BalancedBracketing(4)
d, _ := algebras.CheckExpression(w, 4)
fmt.Println(len(w), d)
```
```text
7 3
```

### BracketingLength

**In plain words:** Tells you how many steps a product of `n` factors needs.

**Call:** `func BracketingLength(n int) (int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | 1 | Number of factors | Positive; result fits int |

**Result:** `2*n - 1`, without allocating a bracketing.

**Errors:** `n` below 1 gives `ErrInvalidInput`; a length that cannot fit `int` gives `ErrNoValue`.

**Method:** Checks the count and computes `n + (n - 1)`.

**Example:**
```go
length, err := algebras.BracketingLength(4)
fmt.Println(length, err)
```
```text
7 <nil>
```

### BracketingCount

**In plain words:** Counts the bracketings of `n` factors (the Catalan number `C(n-1)`).

**Call:** `func BracketingCount(n int) (count uint64, ok bool)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | 1 | Number of factors | 1 or more |

**Result:** `(uint64, bool)`; the count, and false for `n` below 1 or a count that does not fit `uint64`.

**Errors:** None. The second result is false instead of an error.

**Method:** Multiplies and divides exactly with 128-bit steps. Same as Rust `bracketing_count`.

**Example:**
```go
c, ok := algebras.BracketingCount(4)
fmt.Println(c, ok)
```
```text
5 true
```

### NextBracketing

**In plain words:** Changes a bracketing word to the next one in the walk from `RightBracketing` to `LeftBracketing`.

**Call:** `func NextBracketing(word []Step) (bool, error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `word` | `[]Step` | 1 | A bracketing word; changed in place | Only `StepInput` and `StepMul`; a valid shape |

**Result:** `(bool, error)`; false when `word` is the last word (it stays as it is).

**Errors:** A step that is not `StepInput` or `StepMul`, or a bad shape (`ErrInvalidInput`, name `steps`). Pass a word from the bracketing functions.

**Method:** Finds the last place where an input can become a product, and renumbers the inputs. Same as Rust `next_bracketing`.

**Example:**
```go
w, _ := algebras.RightBracketing(3)
more, _ := algebras.NextBracketing(w)
again, _ := algebras.NextBracketing(w)
fmt.Println(more, again)
```
```text
true false
```

### IntervalInverse

**In plain words:** Gives bounds for the inverse of an element whose coefficients have bounds.

**Call:** `func IntervalInverse(sig *Signature, a []Interval) ([]Interval, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `a` | `[]Interval` | 1 | Coefficient bounds | Exactly sig.Dim() intervals; finite, ordered ends |

**Result:** A new slice of intervals enclosing the inverse.

**Errors:** Invalid intervals or the wrong length give `ErrInvalidInput`. A norm interval containing zero or a nonfinite arithmetic result gives `ErrNoValue`.

**Method:** Divides the conjugate intervals by the norm interval, rounding each operation outwards.

**Example:**
```go
sig := new(algebras.Signature)
out, err := algebras.IntervalInverse(sig, []algebras.Interval{{Lo: 4, Hi: 4}})
if err != nil {
	panic(err)
}
fmt.Println(out[0].Lo <= 0.25 && out[0].Hi >= 0.25)
```
```text
true
```

### IntervalConj

**In plain words:** Gives the conjugate of an element with interval coefficients.

**Call:** `func IntervalConj(sig *Signature, a []Interval) ([]Interval, error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Signature of the algebra | Valid signature |
| `a` | `[]Interval` | unit of a | The element | Length is the dimension of `sig` |

**Result:** `([]Interval, error)`; the conjugate, unit of `a`.

**Errors:** A wrong length or an invalid interval (`ErrInvalidInput`); a result that is not finite (`ErrNoValue`). Correct invalid inputs. Reduce values that overflow.

**Method:** Keeps component 0 and negates the others. Same as Rust `conj_interval`.

**Example:**
```go
sig, _ := algebras.NewSignature([]int8{-1})
a := []algebras.Interval{{Lo: 1, Hi: 1}, {Lo: 2, Hi: 3}}
v, _ := algebras.IntervalConj(sig, a)
fmt.Println(v)
```
```text
[{1 1} {-3 -2}]
```

### IntervalAssociator

**In plain words:** Gives intervals that hold `(a b) c - a (b c)` for every choice of elements in `a`, `b` and `c`.

**Call:** `func IntervalAssociator(sig *Signature, a, b, c []Interval) ([]Interval, error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Signature of the algebra | Valid signature |
| `a, b, c` | `[]Interval` | unit of a, b, c | The elements | Length is the dimension of `sig` |

**Result:** `([]Interval, error)`; the associator, product of the three units.

**Errors:** A wrong length or an invalid interval (`ErrInvalidInput`); a result that is not finite (`ErrNoValue`). Correct invalid inputs. Reduce values that overflow.

**Method:** Forms both products with outward rounding and subtracts. Same as Rust `associator_interval`.

**Example:**
```go
sig, _ := algebras.NewSignature([]int8{-1})
p := []algebras.Interval{{Lo: 1, Hi: 1}, {Lo: 2, Hi: 2}}
v, _ := algebras.IntervalAssociator(sig, p, p, p)
fmt.Println(v)
```
```text
[{0 0} {0 0}]
```

### IntervalEvaluate

**In plain words:** Evaluates a postfix expression on elements with interval coefficients.

**Call:** `func IntervalEvaluate(sig *Signature, steps []Step, inputs [][]Interval) ([]Interval, error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Signature of the algebra | Valid signature |
| `steps` | `[]Step` | 1 | The expression | Passes `CheckExpression` |
| `inputs` | `[][]Interval` | unit of input | The input elements | Each has the dimension of `sig` |

**Result:** `([]Interval, error)`; the value of the expression.

**Errors:** A bad expression, a missing input, a wrong length or an invalid interval (`ErrInvalidInput`); an overflow or an inverse whose norm interval holds 0 (`ErrNoValue`). Correct the inputs.

**Method:** Runs the steps with outward rounding. Same as Rust `evaluate_interval`.

**Example:**
```go
sig, _ := algebras.NewSignature([]int8{-1})
steps := []algebras.Step{algebras.InputStep(0), algebras.InputStep(1), {Kind: algebras.StepMul}}
x := []algebras.Interval{{Lo: 2, Hi: 2}, {Lo: 0, Hi: 0}}
y := []algebras.Interval{{Lo: 3, Hi: 3}, {Lo: 0, Hi: 0}}
v, _ := algebras.IntervalEvaluate(sig, steps, [][]algebras.Interval{x, y})
fmt.Println(v)
```
```text
[{6 6} {0 0}]
```

### IntervalProductAllOrders

**In plain words:** Gives intervals that hold the product of the factors in every bracketing.

**Call:** `func IntervalProductAllOrders(sig *Signature, factors [][]Interval) ([]Interval, error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Signature of the algebra | Valid signature |
| `factors` | `[][]Interval` | unit of factor | The factors, in order | At least one; each has the dimension of `sig` |

**Result:** `([]Interval, error)`; the hull of all bracketings.

**Errors:** A wrong length or an invalid interval (`ErrInvalidInput`); a result that is not finite (`ErrNoValue`). Correct invalid inputs. Reduce values that overflow. No factor is also `ErrInvalidInput`.

**Method:** Dynamic programming over the sub-ranges; joins the interval products of each split. Same as Rust `product_all_orders_interval`.

**Example:**
```go
sig, _ := algebras.NewSignature([]int8{-1})
p := []algebras.Interval{{Lo: 1, Hi: 1}, {Lo: 1, Hi: 1}}
v, _ := algebras.IntervalProductAllOrders(sig, [][]algebras.Interval{p, p, p})
fmt.Println(v)
```
```text
[{-2 -2} {2 2}]
```

### OctonionTableProduct

**In plain words:** Gives the product of two octonion basis units in one of two named tables.

**Call:** `func OctonionTableProduct(table int32, i, j int) (sign int8, index int, err error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | `int32` | 1 | Table number | 0 (index doubling) or 1 (cycling) |
| `i` | `int` | 1 | First unit | 0 to 7 |
| `j` | `int` | 1 | Second unit | 0 to 7 |

**Result:** `(int8, int, error)`; the product is `sign * e_index`.

**Errors:** `table` is not 0 or 1, or `i` or `j` is above 7 (`ErrInvalidInput`, name `table`, `i` or `j`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Method:** Finds the pair in the seven oriented triples of the table. Same as Rust `OctonionTable::product`.

**Example:**
```go
s, k, _ := algebras.OctonionTableProduct(1, 1, 2)
fmt.Println(s, k)
```
```text
1 4
```

### ComposeU

**In plain words:** Composes two rotations and adds the covariance of both.

**Call:** `func ComposeU[T float32 | float64](a [4]T, ca [9]T, b [4]T, cb [9]T) ([4]T, [9]T, error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[4]T` | 1 | Left quaternion | Finite, not all zero |
| `ca` | `[9]T` | rad^2 | Left covariance, row by row | Symmetric, positive semidefinite |
| `b` | `[4]T` | 1 | Right quaternion (acts first) | Finite, not all zero |
| `cb` | `[9]T` | rad^2 | Right covariance, row by row | Symmetric, positive semidefinite |

**Result:** `([4]T, [9]T, error)`; the quaternion of length 1 and the covariance `Ca + Ra Cb Ra^T`.

**Errors:** A zero or not finite quaternion, or a covariance that is not symmetric positive semidefinite (`ErrInvalidInput`, name `a`, `b`, `ca` or `cb`); a product gets too big (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Method:** Normalizes both quaternions, multiplies them and moves the covariance of `b` with the matrix of `a`. Same as Rust `compose_u`.

**Example:**
```go
id := [4]float64{1, 0, 0, 0}
q, _, _ := algebras.ComposeU(id, [9]float64{}, id, [9]float64{})
fmt.Println(q)
```
```text
[1 0 0 0]
```

### DivRightU

**In plain words:** Divides `a` by `b` on the right and gives the covariance of the quotient.

**Call:** `func DivRightU[T float32 | float64](sig *Signature, a []T, ua Uncertainty[T], b []T, ub Uncertainty[T], out, cov []T) error`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | none | The algebra | Not nil |
| `a` | `[]T` | unit of a | Dividend | Finite, `sig.Dim()` values |
| `ua` | `Uncertainty[T]` | unit of a | Standard deviation of each component, or a covariance matrix | Standard deviation finite and not negative; covariance symmetric and positive |
| `b` | `[]T` | unit of b | Divisor | Finite, `sig.Dim()` values, norm not 0 |
| `ub` | `Uncertainty[T]` | unit of b | Standard deviation of each component, or a covariance matrix | As `ua` |
| `out` | `[]T` | unit of a / unit of b | Quotient | `sig.Dim()` values |
| `cov` | `[]T` | (unit of a / unit of b)^2 | Covariance of the quotient, row by row | At least `sig.Dim()^2` values |

**Result:** `error`; `out` has the quotient and `cov` has its covariance. The value part is the same as `DivRight`.

**Errors:** A wrong length, a standard deviation that is not finite or is negative, a covariance that is not symmetric and positive, or a `cov` that is too short (`ErrInvalidInput`); a divisor with norm 0 or an overflow (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain.

**Method:** Linear propagation of the covariance with the Jacobian of the quotient, computed in float64. Inputs are independent of each other. Same as Rust `div_right_u`.

**Example:**
```go
sig, _ := algebras.SignatureStandard(0)
z := algebras.Uncertainty[float64]{StdDev: []float64{0}}
out, cov := make([]float64, 1), make([]float64, 1)
_ = algebras.DivRightU(sig, []float64{6}, z, []float64{2}, z, out, cov)
fmt.Println(out, cov)
```
```text
[3] [0]
```

### DivLeftU

**In plain words:** Divides `a` by `b` on the left and gives the covariance of the quotient.

**Call:** `func DivLeftU[T float32 | float64](sig *Signature, a []T, ua Uncertainty[T], b []T, ub Uncertainty[T], out, cov []T) error`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | none | The algebra | Not nil |
| `a` | `[]T` | unit of a | Dividend | Finite, `sig.Dim()` values |
| `ua` | `Uncertainty[T]` | unit of a | Standard deviation of each component, or a covariance matrix | Standard deviation finite and not negative; covariance symmetric and positive |
| `b` | `[]T` | unit of b | Divisor | Finite, `sig.Dim()` values, norm not 0 |
| `ub` | `Uncertainty[T]` | unit of b | Standard deviation of each component, or a covariance matrix | As `ua` |
| `out` | `[]T` | unit of a / unit of b | Quotient | `sig.Dim()` values |
| `cov` | `[]T` | (unit of a / unit of b)^2 | Covariance of the quotient, row by row | At least `sig.Dim()^2` values |

**Result:** `error`; `out` has the quotient and `cov` has its covariance. The value part is the same as `DivLeft`.

**Errors:** A wrong length, a standard deviation that is not finite or is negative, a covariance that is not symmetric and positive, or a `cov` that is too short (`ErrInvalidInput`); a divisor with norm 0 or an overflow (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain.

**Method:** Linear propagation of the covariance with the Jacobian of the quotient, computed in float64. Inputs are independent of each other. Same as Rust `div_left_u`.

**Example:**
```go
sig, _ := algebras.SignatureStandard(0)
z := algebras.Uncertainty[float64]{StdDev: []float64{0}}
out, cov := make([]float64, 1), make([]float64, 1)
_ = algebras.DivLeftU(sig, []float64{6}, z, []float64{2}, z, out, cov)
fmt.Println(out, cov)
```
```text
[3] [0]
```

### EvaluateU

**In plain words:** Evaluates a postfix expression of products, sums, differences, negatives, conjugates and inverses, and gives the covariance of the result.

**Call:** `func EvaluateU[T float32 | float64](sig *Signature, steps []int32, inputs [][]T, uncertainties []Uncertainty[T], out, cov []T) error`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | none | The algebra | Not nil |
| `steps` | `[]int32` | none | Step codes: `k >= 0` pushes input `k`; `UStepMul` -1, `UStepAdd` -2, `UStepSub` -3, `UStepNeg` -4, `UStepConj` -5, `UStepInv` -6 | The expression leaves exactly one element |
| `inputs` | `[][]T` | your choice | The input elements | Finite, `sig.Dim()` values each |
| `uncertainties` | `[]Uncertainty[T]` | unit of each input | One uncertainty for each input | As `ua` of `DivRightU` |
| `out` | `[]T` | unit of the result | The value | `sig.Dim()` values |
| `cov` | `[]T` | (unit of the result)^2 | Covariance of the result, row by row | At least `sig.Dim()^2` values |

**Result:** `error`; `out` has the value and `cov` has its covariance. An input that occurs twice is one variable.

**Errors:** A bad step list, a wrong number of uncertainties, a wrong length, a bad uncertainty or a short `cov` (`ErrInvalidInput`); an inverse of an element with norm 0 or an overflow (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain.

**Example:** `EvaluateU(sig, []int32{0, 0, StepMul}, [][]float64{{2}}, ...)` with variance 0.25 gives 4 and variance 4 (TestEvaluateUSquare).

**Method:** Linear propagation of the covariance: each stack entry holds a value and its Jacobian with respect to all inputs; the result covariance is the sum of J_i C_i J_i^T. Computed in float64. Same as Rust `evaluate_u`.

### InverseRotationU

**In plain words:** Inverts a rotation and moves its covariance.

**Call:** `func InverseRotationU[T float32 | float64](q [4]T, cq [9]T) ([4]T, [9]T, error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `[4]T` | 1 | Quaternion | Finite, not all zero |
| `cq` | `[9]T` | rad^2 | Covariance, row by row | Symmetric, positive semidefinite |

**Result:** `([4]T, [9]T, error)`; the conjugate quaternion and `R^T C R`.

**Errors:** A zero or not finite quaternion, or a covariance that is not symmetric positive semidefinite (`ErrInvalidInput`, name `q` or `covariance_q`); a product gets too big (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Method:** Normalizes `q`, takes the conjugate and moves the covariance with its matrix. Same as Rust `inverse_rotation_u`.

**Example:**
```go
q, _, _ := algebras.InverseRotationU([4]float64{1, 0, 0, 0}, [9]float64{})
fmt.Println(q[0])
```
```text
1
```

### HurwitzNearestExact

**In plain words:** Finds the Hurwitz quaternion nearest to an exact point.

**Call:** `func HurwitzNearestExact(p [4]Ratio) ([4]int64, error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `[4]Ratio` | 1 | Point | Exact fractions |

**Result:** `([4]int64, error)`; the doubled coordinates of the nearest element.

**Errors:** A coordinate that does not fit `int64` (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Method:** Tests the two cosets (all even, all odd), rounds each coordinate and keeps the smaller squared distance. Same as Rust `hurwitz_nearest_exact`.

**Example:**
```go
one, _ := algebras.NewRatio(big.NewInt(1), big.NewInt(1))
v, _ := algebras.HurwitzNearestExact([4]algebras.Ratio{one})
fmt.Println(v)
```
```text
[2 0 0 0]
```

### OctonionNearestExact

**In plain words:** Finds the integral octonion of an order nearest to an exact point.

**Call:** `func OctonionNearestExact(order int, p [8]Ratio) ([8]int64, error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | Order | 1 to 7 |
| `p` | `[8]Ratio` | 1 | Point | Exact fractions |

**Result:** `([8]int64, error)`; the doubled coordinates of the nearest element.

**Errors:** `order` is not 1 to 7 (`ErrInvalidInput`, name `order`); a coordinate that does not fit `int64` (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Method:** Tests the 16 parity patterns and keeps the smallest squared distance. Same as Rust `octonion_nearest_exact`.

**Example:**
```go
v, _ := algebras.OctonionNearestExact(1, [8]algebras.Ratio{})
fmt.Println(v)
```
```text
[0 0 0 0 0 0 0 0]
```

### HurwitzDivRemRight

**In plain words:** Divides Hurwitz quaternions on the right with a remainder of smaller norm.

**Call:** `func HurwitzDivRemRight(a, b [4]int64) (q, r [4]int64, err error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[4]int64` | 1 | Dividend, doubled coordinates | Hurwitz quaternion |
| `b` | `[4]int64` | 1 | Divisor, doubled coordinates | Hurwitz quaternion, not zero |

**Result:** `(q, r, error)`; `a = q b + r` and the norm of `r` is below the norm of `b`.

**Errors:** `a` or `b` is not Hurwitz, or `b` is zero (`ErrInvalidInput`, name `a` or `b`); an overflow (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Method:** Finds the element nearest to the exact quotient. Same as Rust `hurwitz_div_rem_right`.

**Example:**
```go
q, r, _ := algebras.HurwitzDivRemRight([4]int64{2, 0, 0, 0}, [4]int64{2, 0, 0, 0})
fmt.Println(q, r)
```
```text
[2 0 0 0] [0 0 0 0]
```

### HurwitzDivRemLeft

**In plain words:** Divides Hurwitz quaternions on the left with a remainder of smaller norm.

**Call:** `func HurwitzDivRemLeft(a, b [4]int64) (q, r [4]int64, err error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[4]int64` | 1 | Dividend, doubled coordinates | Hurwitz quaternion |
| `b` | `[4]int64` | 1 | Divisor, doubled coordinates | Hurwitz quaternion, not zero |

**Result:** `(q, r, error)`; `a = b q + r` and the norm of `r` is below the norm of `b`.

**Errors:** `a` or `b` is not Hurwitz, or `b` is zero (`ErrInvalidInput`, name `a` or `b`); an overflow (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Method:** Finds the element nearest to the exact quotient. Same as Rust `hurwitz_div_rem_left`.

**Example:**
```go
q, r, _ := algebras.HurwitzDivRemLeft([4]int64{2, 0, 0, 0}, [4]int64{2, 0, 0, 0})
fmt.Println(q, r)
```
```text
[2 0 0 0] [0 0 0 0]
```

### OctonionDivRemRight

**In plain words:** Divides integral octonions on the right with a remainder of smaller norm.

**Call:** `func OctonionDivRemRight(order int, a, b [8]int64) (q, r [8]int64, err error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | Order | 1 to 7 |
| `a` | `[8]int64` | 1 | Dividend, doubled coordinates | Integral octonion of the order |
| `b` | `[8]int64` | 1 | Divisor, doubled coordinates | Integral octonion of the order, not zero |

**Result:** `(q, r, error)`; `a = q b + r` and the norm of `r` is below the norm of `b`.

**Errors:** `order` is not 1 to 7, an input is not integral, or `b` is zero (`ErrInvalidInput`, name `order`, `a` or `b`); an overflow (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Method:** Finds the element nearest to the exact quotient. Same as Rust `octonion_div_rem_right`.

**Example:**
```go
q, r, _ := algebras.OctonionDivRemRight(1, [8]int64{2}, [8]int64{2})
fmt.Println(q, r)
```
```text
[2 0 0 0 0 0 0 0] [0 0 0 0 0 0 0 0]
```

### OctonionDivRemLeft

**In plain words:** Divides integral octonions on the left with a remainder of smaller norm.

**Call:** `func OctonionDivRemLeft(order int, a, b [8]int64) (q, r [8]int64, err error)`

**Inputs:**
| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | Order | 1 to 7 |
| `a` | `[8]int64` | 1 | Dividend, doubled coordinates | Integral octonion of the order |
| `b` | `[8]int64` | 1 | Divisor, doubled coordinates | Integral octonion of the order, not zero |

**Result:** `(q, r, error)`; `a = b q + r` and the norm of `r` is below the norm of `b`.

**Errors:** `order` is not 1 to 7, an input is not integral, or `b` is zero (`ErrInvalidInput`, name `order`, `a` or `b`); an overflow (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Method:** Finds the element nearest to the exact quotient. Same as Rust `octonion_div_rem_left`.

**Example:**
```go
q, r, _ := algebras.OctonionDivRemLeft(1, [8]int64{2}, [8]int64{2})
fmt.Println(q, r)
```
```text
[2 0 0 0 0 0 0 0] [0 0 0 0 0 0 0 0]
```

### SplitQuaternionToMatrix

**In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.

**Call:** `func SplitQuaternionToMatrix[T int64 | float32 | float64](q [4]T) ([4]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `[4]T` | 1 | `[q0, q1, q2, q3]`, four finite numbers (no unit) | Finite numbers |

**Result:** `([4]T, error)`; unit 1 unless stated otherwise. Four numbers, the matrix in row order. Entries are [m00, m01, m10, m11] = [q0+q3, q1+q2, q2-q1, q0-q3].

**Errors:** `q` holds NaN or infinity (`ErrInvalidInput`); a sum or difference gets too big for the type (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.SplitQuaternionToMatrix([4]int64{1, 2, 3, 4})
if err != nil {
	panic(err)
}
fmt.Println(value)
```

```text
[5 5 1 -3]
```

**Method:** Puts sums and differences of the four parts in the matrix cells.

### SplitSin

**In plain words:** Gives the sine of a split-complex number.

**Call:** `func SplitSin[T float32 | float64](z [2]T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `[2]T` | rad | Split-complex value | Finite numbers |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. 

**Errors:** NaN or infinity gives `ErrInvalidInput`. A step with no finite result gives `ErrNoValue`. Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.SplitSin([2]float64{0.5, 0.25})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[0.464521 0.217117]
```

**Method:** Uses [sin(a)*cos(b), cos(a)*sin(b)].

### SplitSqrt

**In plain words:** Gives the square root of a split-complex number in the closed positive cone.

**Call:** `func SplitSqrt[T float32 | float64](z [2]T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `[2]T` | 1 | Split-complex value | Finite numbers; z[0] >= &#124;z[1]&#124; |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. 

**Errors:** `ErrInvalidInput`: a part is not finite. `ErrNoValue`: z[0] < |z[1]| or an arithmetic step overflows. Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.SplitSqrt([2]float64{5, 3})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", value)
```

```text
[2.121320 0.707107]
```

**Method:** Uses the square roots of a+b and a-b to avoid cancellation.

### ToNullBasis

**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

**Call:** `func ToNullBasis[T int64 | float32 | float64](z [2]T) ([2]T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `[2]T` | 1 | `[z0, z1]`, two finite numbers | Finite numbers |

**Result:** `([2]T, error)`; unit 1 unless stated otherwise. `[z0 + z1, z0 - z1]`.

**Errors:** `z` holds NaN or infinity (`ErrInvalidInput`); a sum gets too big for the type (`ErrNoValue`). Correct invalid inputs. Use the stated mathematical domain. Reduce values that overflow.

**Example:**

```go
value, err := algebras.ToNullBasis([2]int64{5, 3})
if err != nil {
	panic(err)
}
fmt.Println(value)
```

```text
[8 2]
```

**Method:** Adds and subtracts the two parts.

### TwoTermZeroDivisors

**In plain words:** Finds pairs of elements with two nonzero parts whose product is zero. Returns the total count and saves as many pairs as the output can hold.

**Call:** `func TwoTermZeroDivisors(sig *Signature, out [][6]int8) int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | Algebra to use | Non-nil; 0 to 6 doublings |
| `out` | `[][6]int8` | 1 | Caller storage for the result | Any length, including nil; stores only the available prefix |

**Result:** `int`; unit 1 unless stated otherwise. Total count as int. Each saved [6]int8 is [i,j,s,k,l,t], for (e_i+s*e_j)*(e_k+t*e_l)=0. Unused output slots stay unchanged.

**Errors:** None for a non-nil signature.

**Example:**

```go
sig, err := algebras.NewSignature([]int8{1})
if err != nil {
	panic(err)
}
pairs := make([][6]int8, 2)
count := algebras.TwoTermZeroDivisors(sig, pairs)
fmt.Println(count, pairs)
```

```text
2 [[0 1 1 0 1 -1] [0 1 -1 0 1 1]]
```

**Method:** Enumerates (e_i+s*e_j)*(e_k+t*e_l) with i<j, k<l and signs +1 then -1.

### NewRatio

**In plain words:** Makes a reduced fraction with bounded integer parts.

**Call:** `func NewRatio(numerator, denominator *big.Int) (Ratio, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `numerator, denominator` | `*big.Int` | 1 | integers | Non-nil; denominator nonzero |

**Result:** A Ratio and an error. Integer inputs are copied. All examples use dimensionless parts; products multiply units, norms square units, inverses reciprocate units.

**Errors:** `ErrInvalidInput` for bad arguments or short result storage; `ErrNoValue` for bounded overflow or division by zero. ZeroDivisorPlanes cannot fail.

**Example:**

```go
r, err := algebras.NewRatio(big.NewInt(2), big.NewInt(4))
fmt.Println(r, err)
```

```text
1/2 <nil>
```

**Method:** Reduce by the greatest common divisor; check signed 128-bit bounds. Derived from the defining equations; read: none.

### NewBigRatio

**In plain words:** Makes a reduced fraction of any size.

**Call:** `func NewBigRatio(numerator, denominator string) (BigRatio, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `numerator, denominator` | `string` | 1 | decimal integers | Denominator must be nonzero |

**Result:** A BigRatio and an error. All examples use dimensionless parts; products multiply units, norms square units, inverses reciprocate units.

**Errors:** `ErrInvalidInput` for bad arguments or short result storage; `ErrNoValue` for bounded overflow or division by zero. ZeroDivisorPlanes cannot fail.

**Example:**

```go
r, err := algebras.NewBigRatio("2", "4")
fmt.Println(r, err)
```

```text
1/2 <nil>
```

**Method:** Use standard-library math/big rational arithmetic. Derived from the defining equations; read: none.

### BigRatioFromFloat64

**In plain words:** Keeps the exact value of a floating number.

**Call:** `func BigRatioFromFloat64(x float64) (BigRatio, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float64` | 1 | a dimensionless number | Finite |

**Result:** A BigRatio and an error; every finite input bit is preserved. All examples use dimensionless parts; products multiply units, norms square units, inverses reciprocate units.

**Errors:** `ErrInvalidInput` for bad arguments or short result storage; `ErrNoValue` for bounded overflow or division by zero. ZeroDivisorPlanes cannot fail.

**Example:**

```go
r, err := algebras.BigRatioFromFloat64(0.5)
fmt.Println(r, err)
```

```text
1/2 <nil>
```

**Method:** Decode the binary64 value as an exact fraction. Derived from the defining equations; read: none.

### NewSurd

**In plain words:** Makes an exact number with a square root.

**Call:** `func NewSurd(d int32, a, b Ratio) (Surd, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d; a, b` | `int32; Ratio` | 1 | radicand and rational parts | d is square-free and is neither zero nor one |

**Result:** A Surd equal to a+b*sqrt(d), and an error. All examples use dimensionless parts; products multiply units, norms square units, inverses reciprocate units.

**Errors:** `ErrInvalidInput` for bad arguments or short result storage; `ErrNoValue` for bounded overflow or division by zero. ZeroDivisorPlanes cannot fail.

**Example:**

```go
h, _ := algebras.NewRatio(big.NewInt(1), big.NewInt(2))
s, err := algebras.NewSurd(2, h, h)
fmt.Println(s, err)
```

```text
1/2+1/2*sqrt(2) <nil>
```

**Method:** Validate the radicand and keep both rational parts. Derived from the defining equations; read: none.

### MulExact

**In plain words:** Multiplies two exact elements.

**Call:** `func MulExact[T ExactScalar[T]](sig *Signature, a, b, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig; a, b; out` | `*Signature; []T; []T` | 1 | algebra, exact inputs and result storage | Inputs have sig.Dim() parts; out has at least that many |

**Result:** Exact output parts and an error; NormExact returns one exact part. All examples use dimensionless parts; products multiply units, norms square units, inverses reciprocate units.

**Errors:** `ErrInvalidInput` for bad arguments or short result storage; `ErrNoValue` for bounded overflow or division by zero. ZeroDivisorPlanes cannot fail.

**Example:**

```go
sig, _ := algebras.SignatureStandard(1)
h, _ := algebras.NewRatio(big.NewInt(1), big.NewInt(2))
a := []algebras.Ratio{h, h}
out := make([]algebras.Ratio, 2)
err := algebras.MulExact(sig, a, a, out)
fmt.Println(out, err)
```

```text
[0 1/2] <nil>
```

**Method:** Use the signature basis signs, retaining checked exact arithmetic. Derived from the defining equations; read: none.

### ConjExact

**In plain words:** Changes the signs of imaginary parts.

**Call:** `func ConjExact[T ExactScalar[T]](sig *Signature, a, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig; a; out` | `*Signature; []T; []T` | 1 | algebra, exact inputs and result storage | Inputs have sig.Dim() parts; out has at least that many |

**Result:** Exact output parts and an error; NormExact returns one exact part. All examples use dimensionless parts; products multiply units, norms square units, inverses reciprocate units.

**Errors:** `ErrInvalidInput` for bad arguments or short result storage; `ErrNoValue` for bounded overflow or division by zero. ZeroDivisorPlanes cannot fail.

**Example:**

```go
sig, _ := algebras.SignatureStandard(1)
h, _ := algebras.NewRatio(big.NewInt(1), big.NewInt(2))
a := []algebras.Ratio{h, h}
out := make([]algebras.Ratio, 2)
err := algebras.ConjExact(sig, a, out)
fmt.Println(out, err)
```

```text
[1/2 -1/2] <nil>
```

**Method:** Use the signature basis signs, retaining checked exact arithmetic. Derived from the defining equations; read: none.

### NormExact

**In plain words:** Measures the signed sum of squared parts.

**Call:** `func NormExact[T ExactScalar[T]](sig *Signature, a []T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig; a; out` | `*Signature; []T; []T` | 1 | algebra, exact inputs and result storage | Inputs have sig.Dim() parts; out has at least that many |

**Result:** Exact output parts and an error; NormExact returns one exact part. All examples use dimensionless parts; products multiply units, norms square units, inverses reciprocate units.

**Errors:** `ErrInvalidInput` for bad arguments or short result storage; `ErrNoValue` for bounded overflow or division by zero. ZeroDivisorPlanes cannot fail.

**Example:**

```go
sig, _ := algebras.SignatureStandard(1)
h, _ := algebras.NewRatio(big.NewInt(1), big.NewInt(2))
a := []algebras.Ratio{h, h}
value, err := algebras.NormExact(sig, a)
fmt.Println(value, err)
```

```text
1/2 <nil>
```

**Method:** Use the signature basis signs, retaining checked exact arithmetic. Derived from the defining equations; read: none.

### InverseExact

**In plain words:** Finds an exact inverse.

**Call:** `func InverseExact[T ExactScalar[T]](sig *Signature, a, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig; a; out` | `*Signature; []T; []T` | 1 | algebra, exact inputs and result storage | Inputs have sig.Dim() parts; out has at least that many |

**Result:** Exact output parts and an error; NormExact returns one exact part. All examples use dimensionless parts; products multiply units, norms square units, inverses reciprocate units.

**Errors:** `ErrInvalidInput` for bad arguments or short result storage; `ErrNoValue` for bounded overflow or division by zero. ZeroDivisorPlanes cannot fail.

**Example:**

```go
sig, _ := algebras.SignatureStandard(1)
h, _ := algebras.NewRatio(big.NewInt(1), big.NewInt(2))
a := []algebras.Ratio{h, h}
out := make([]algebras.Ratio, 2)
err := algebras.InverseExact(sig, a, out)
fmt.Println(out, err)
```

```text
[1 -1] <nil>
```

**Method:** Use the signature basis signs, retaining checked exact arithmetic. Derived from the defining equations; read: none.

### FractionInverse

**In plain words:** Finds the reciprocal of one exact fraction.

**Call:** `func FractionInverse(x Ratio) (Ratio, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Ratio` | 1 | exact fraction | not zero; the result must fit the bounded parts |

**Result:** The reduced fraction 1/x and an error. The unit of the result is the reciprocal of the unit of x.

**Errors:** `ErrNoValue` for zero or when the result does not fit.

**Example:**

```go
two, _ := algebras.NewRatio(big.NewInt(2), big.NewInt(3))
out, err := algebras.FractionInverse(two)
fmt.Println(out, err)
```

```text
3/2 <nil>
```

**Method:** Divide one by the fraction with checked exact arithmetic. Port of Rust `fraction_inverse`; read: none.

### DivRightExact

**In plain words:** Divides on the right with exact parts.

**Call:** `func DivRightExact[T ExactScalar[T]](sig *Signature, a, b, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig; a, b; out` | `*Signature; []T; []T` | 1 | algebra, exact inputs and result storage | Inputs have sig.Dim() parts; out has at least that many |

**Result:** Exact output parts and an error; NormExact returns one exact part. All examples use dimensionless parts; products multiply units, norms square units, inverses reciprocate units.

**Errors:** `ErrInvalidInput` for bad arguments or short result storage; `ErrNoValue` for bounded overflow or division by zero. ZeroDivisorPlanes cannot fail.

**Example:**

```go
sig, _ := algebras.SignatureStandard(1)
h, _ := algebras.NewRatio(big.NewInt(1), big.NewInt(2))
a := []algebras.Ratio{h, h}
out := make([]algebras.Ratio, 2)
err := algebras.DivRightExact(sig, a, a, out)
fmt.Println(out, err)
```

```text
[1 0] <nil>
```

**Method:** Use the signature basis signs, retaining checked exact arithmetic. Derived from the defining equations; read: none.

### DivLeftExact

**In plain words:** Divides on the left with exact parts.

**Call:** `func DivLeftExact[T ExactScalar[T]](sig *Signature, a, b, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig; a, b; out` | `*Signature; []T; []T` | 1 | algebra, exact inputs and result storage | Inputs have sig.Dim() parts; out has at least that many |

**Result:** Exact output parts and an error; NormExact returns one exact part. All examples use dimensionless parts; products multiply units, norms square units, inverses reciprocate units.

**Errors:** `ErrInvalidInput` for bad arguments or short result storage; `ErrNoValue` for bounded overflow or division by zero. ZeroDivisorPlanes cannot fail.

**Example:**

```go
sig, _ := algebras.SignatureStandard(1)
h, _ := algebras.NewRatio(big.NewInt(1), big.NewInt(2))
a := []algebras.Ratio{h, h}
out := make([]algebras.Ratio, 2)
err := algebras.DivLeftExact(sig, a, a, out)
fmt.Println(out, err)
```

```text
[1 0] <nil>
```

**Method:** Use the signature basis signs, retaining checked exact arithmetic. Derived from the defining equations; read: none.

### AssociatorExact

**In plain words:** Measures the difference between two groupings.

**Call:** `func AssociatorExact[T ExactScalar[T]](sig *Signature, a, b, c, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig; a, b, c; out` | `*Signature; []T; []T` | 1 | algebra, exact inputs and result storage | Inputs have sig.Dim() parts; out has at least that many |

**Result:** Exact output parts and an error; NormExact returns one exact part. All examples use dimensionless parts; products multiply units, norms square units, inverses reciprocate units.

**Errors:** `ErrInvalidInput` for bad arguments or short result storage; `ErrNoValue` for bounded overflow or division by zero. ZeroDivisorPlanes cannot fail.

**Example:**

```go
sig, _ := algebras.SignatureStandard(1)
h, _ := algebras.NewRatio(big.NewInt(1), big.NewInt(2))
a := []algebras.Ratio{h, h}
out := make([]algebras.Ratio, 2)
err := algebras.AssociatorExact(sig, a, a, a, out)
fmt.Println(out, err)
```

```text
[0 0] <nil>
```

**Method:** Use the signature basis signs, retaining checked exact arithmetic. Derived from the defining equations; read: none.

### ZeroDivisorQuartic

**In plain words:** Computes the quartic test of a sedenion.

**Call:** `func ZeroDivisorQuartic(v []int64) (int64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `[]int64` | 1 | sedenion parts and optional result storage | 16 parts; floats finite; output large enough for the basis |

**Result:** The test value, basis size, or coordinate-pair list, as shown. Float test codes: No=0, Yes=1, Unknown=2. All examples use dimensionless parts; products multiply units, norms square units, inverses reciprocate units.

**Errors:** `ErrInvalidInput` for bad arguments or short result storage; `ErrNoValue` for bounded overflow or division by zero. ZeroDivisorPlanes cannot fail.

**Example:**

```go
v := make([]int64, 16)
v[1], v[10] = 1, 1
value, err := algebras.ZeroDivisorQuartic(v)
fmt.Println(value, err)
```

```text
0 <nil>
```

**Method:** D2=N^2-4*(aa*bb-ab^2); determinant N^4*D2^2. Kernels use exact elimination or two-pass Gram-Schmidt. Derived from the defining equations; read: none.

### LeftDeterminant

**In plain words:** Computes the determinant of left multiplication.

**Call:** `func LeftDeterminant(v []int64) (int64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `[]int64` | 1 | sedenion parts and optional result storage | 16 parts; floats finite; output large enough for the basis |

**Result:** The test value, basis size, or coordinate-pair list, as shown. Float test codes: No=0, Yes=1, Unknown=2. All examples use dimensionless parts; products multiply units, norms square units, inverses reciprocate units.

**Errors:** `ErrInvalidInput` for bad arguments or short result storage; `ErrNoValue` for bounded overflow or division by zero. ZeroDivisorPlanes cannot fail.

**Example:**

```go
v := make([]int64, 16)
v[1], v[10] = 1, 1
value, err := algebras.LeftDeterminant(v)
fmt.Println(value, err)
```

```text
0 <nil>
```

**Method:** D2=N^2-4*(aa*bb-ab^2); determinant N^4*D2^2. Kernels use exact elimination or two-pass Gram-Schmidt. Derived from the defining equations; read: none.

### IsZeroDivisor

**In plain words:** Tests for a nonzero element that kills another nonzero element.

**Call:** `func IsZeroDivisor(v []int64) (bool, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `[]int64` | 1 | sedenion parts and optional result storage | 16 parts; floats finite; output large enough for the basis |

**Result:** The test value, basis size, or coordinate-pair list, as shown. Float test codes: No=0, Yes=1, Unknown=2. All examples use dimensionless parts; products multiply units, norms square units, inverses reciprocate units.

**Errors:** `ErrInvalidInput` for bad arguments or short result storage; `ErrNoValue` for bounded overflow or division by zero. ZeroDivisorPlanes cannot fail.

**Example:**

```go
v := make([]int64, 16)
v[1], v[10] = 1, 1
value, err := algebras.IsZeroDivisor(v)
fmt.Println(value, err)
```

```text
true <nil>
```

**Method:** D2=N^2-4*(aa*bb-ab^2); determinant N^4*D2^2. Kernels use exact elimination or two-pass Gram-Schmidt. Derived from the defining equations; read: none.

### IsZeroDivisorFloat

**In plain words:** Tests with bounds that include rounding error.

**Call:** `func IsZeroDivisorFloat[T float32 | float64](v []T) (ZeroDivisorTest, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `[]float64` | 1 | sedenion parts and optional result storage | 16 parts; floats finite; output large enough for the basis |

**Result:** The test value, basis size, or coordinate-pair list, as shown. Float test codes: No=0, Yes=1, Unknown=2. All examples use dimensionless parts; products multiply units, norms square units, inverses reciprocate units.

**Errors:** `ErrInvalidInput` for bad arguments or short result storage; `ErrNoValue` for bounded overflow or division by zero. ZeroDivisorPlanes cannot fail.

**Example:**

```go
v := make([]float64, 16)
v[1], v[10] = 1, 1
value, err := algebras.IsZeroDivisorFloat(v)
fmt.Println(value, err)
```

```text
1 <nil>
```

**Method:** D2=N^2-4*(aa*bb-ab^2); determinant N^4*D2^2. Kernels use exact elimination or two-pass Gram-Schmidt. Derived from the defining equations; read: none.

### Annihilator

**In plain words:** Finds exact vectors whose right product with the input is zero.

**Call:** `func Annihilator(v []int64, out [][16]int64) (int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v; out` | `[]int64; [][16]int64` | 1 | sedenion parts and optional result storage | 16 parts; floats finite; output large enough for the basis |

**Result:** The test value, basis size, or coordinate-pair list, as shown. Float test codes: No=0, Yes=1, Unknown=2. All examples use dimensionless parts; products multiply units, norms square units, inverses reciprocate units.

**Errors:** `ErrInvalidInput` for bad arguments or short result storage; `ErrNoValue` for bounded overflow or division by zero. ZeroDivisorPlanes cannot fail.

**Example:**

```go
v := make([]int64, 16)
v[1], v[10] = 1, 1
out := make([][16]int64, 4)
value, err := algebras.Annihilator(v, out)
fmt.Println(value, err)
```

```text
4 <nil>
```

**Method:** D2=N^2-4*(aa*bb-ab^2); determinant N^4*D2^2. Kernels use exact elimination or two-pass Gram-Schmidt. Derived from the defining equations; read: none.

### AnnihilatorFloat

**In plain words:** Finds an orthonormal numerical right-kernel basis.

**Call:** `func AnnihilatorFloat[T float32 | float64](v []T, out [][16]T) (int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v; out` | `[]float64; [][16]float64` | 1 | sedenion parts and optional result storage | 16 parts; floats finite; output large enough for the basis |

**Result:** The test value, basis size, or coordinate-pair list, as shown. Float test codes: No=0, Yes=1, Unknown=2. All examples use dimensionless parts; products multiply units, norms square units, inverses reciprocate units.

**Errors:** `ErrInvalidInput` for bad arguments or short result storage; `ErrNoValue` for bounded overflow or division by zero. ZeroDivisorPlanes cannot fail.

**Example:**

```go
v := make([]float64, 16)
v[1], v[10] = 1, 1
out := make([][16]float64, 4)
value, err := algebras.AnnihilatorFloat(v, out)
fmt.Println(value, err)
```

```text
4 <nil>
```

**Method:** D2=N^2-4*(aa*bb-ab^2); determinant N^4*D2^2. Kernels use exact elimination or two-pass Gram-Schmidt. Derived from the defining equations; read: none.

### ZeroDivisorPlanes

**In plain words:** Lists the 42 coordinate planes with two-term zero divisors.

**Call:** `func ZeroDivisorPlanes() [42][2]uint8`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `none` | `none` | 1 | no arguments | none |

**Result:** The test value, basis size, or coordinate-pair list, as shown. Float test codes: No=0, Yes=1, Unknown=2. All examples use dimensionless parts; products multiply units, norms square units, inverses reciprocate units.

**Errors:** `ErrInvalidInput` for bad arguments or short result storage; `ErrNoValue` for bounded overflow or division by zero. ZeroDivisorPlanes cannot fail.

**Example:**

```go
fmt.Println(len(algebras.ZeroDivisorPlanes()))
```

```text
42
```

**Method:** D2=N^2-4*(aa*bb-ab^2); determinant N^4*D2^2. Kernels use exact elimination or two-pass Gram-Schmidt. Derived from the defining equations; read: none.

### IsHurwitz

**In plain words:** Tests whether four doubled coordinates are a Hurwitz quaternion.

**Call:** `func IsHurwitz(x [4]int64) bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[4]int64` | 1 | doubled coordinates (1/2 is stored as 1) | all even or all odd |

**Result:** Result is true when the four numbers have the same parity. Doubled coordinates are twice the true value; all values are dimensionless.

**Errors:** IsHurwitz cannot fail.

**Example:**

```go
fmt.Println(algebras.IsHurwitz([4]int64{1, 1, 1, 1}), algebras.IsHurwitz([4]int64{1, 0, 0, 0}))
```

```text
true false
```

**Method:** A Hurwitz quaternion has whole or all half-whole coordinates; the parity of the doubled coordinates tells which.

### IsIntegralOctonion

**In plain words:** Tests whether eight doubled coordinates are an integral octonion of one of the seven orders.

**Call:** `func IsIntegralOctonion(order int, x [8]int64) (bool, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | number of the order | 1 to 7 |
| `x` | `[8]int64` | 1 | doubled coordinates | any |

**Result:** Result is true when x is in the order. Doubled coordinates are twice the true value; all values are dimensionless.

**Errors:** `ErrInvalidInput` for an order outside 1 to 7.

**Example:**

```go
ok, err := algebras.IsIntegralOctonion(1, [8]int64{2, 0, 0, 0, 0, 0, 0, 0})
fmt.Println(ok, err)
_, err = algebras.IsIntegralOctonion(0, [8]int64{})
fmt.Println(errors.Is(err, algebras.ErrInvalidInput))
```

```text
true <nil>
true
```

**Method:** The set S of odd places is the whole numbers, all halves, `{0}` with a line of the table, or the four places left; order k exchanges places 0 and k. Derived from the definition; read: none.

### HurwitzMul

**In plain words:** Multiplies two Hurwitz quaternions.

**Call:** `func HurwitzMul(a, b [4]int64) ([4]int64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[4]int64` | 1 | doubled coordinates | Hurwitz |
| `b` | `[4]int64` | 1 | doubled coordinates | Hurwitz |

**Result:** The product in doubled coordinates; units multiply. Doubled coordinates are twice the true value; all values are dimensionless.

**Errors:** `ErrInvalidInput` when an input is not Hurwitz; `ErrNoValue` on int64 overflow.

**Example:**

```go
w := [4]int64{1, 1, 1, 1}
p, err := algebras.HurwitzMul(w, w)
fmt.Println(p, err)
```

```text
[-1 1 1 1] <nil>
```

**Method:** Quaternion product of the doubled coordinates, then halved. Derived from the definition; read: none.

### HurwitzNorm

**In plain words:** Gives the norm, a whole number, of a Hurwitz quaternion.

**Call:** `func HurwitzNorm(a [4]int64) (int64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[4]int64` | 1 | doubled coordinates | Hurwitz |

**Result:** The norm; a unit gives 1. Doubled coordinates are twice the true value; all values are dimensionless.

**Errors:** `ErrInvalidInput` when a is not Hurwitz; `ErrNoValue` on overflow.

**Example:**

```go
n, err := algebras.HurwitzNorm([4]int64{3, 1, 1, 1})
fmt.Println(n, err)
```

```text
3 <nil>
```

**Method:** Sum of squares of the doubled coordinates, divided by 4. Derived from the definition; read: none.

### IntegralOctonionMul

**In plain words:** Multiplies two integral octonions of one order.

**Call:** `func IntegralOctonionMul(order int, a, b [8]int64) ([8]int64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | number of the order | 1 to 7 |
| `a` | `[8]int64` | 1 | doubled coordinates | in the order |
| `b` | `[8]int64` | 1 | doubled coordinates | in the order |

**Result:** The product in doubled coordinates; each order is closed under the product. Doubled coordinates are twice the true value; all values are dimensionless.

**Errors:** `ErrInvalidInput` for a bad order or an element outside the order; `ErrNoValue` on overflow.

**Example:**

```go
a := [8]int64{2, 0, 0, 0, 0, 0, 0, 0}
b := [8]int64{0, 2, 0, 0, 0, 0, 0, 0}
p, err := algebras.IntegralOctonionMul(1, a, b)
fmt.Println(p, err)
```

```text
[0 2 0 0 0 0 0 0] <nil>
```

**Method:** Octonion product of the doubled coordinates, then halved. Derived from the definition; read: none.

### OctonionNorm

**In plain words:** Gives the norm of an integral octonion.

**Call:** `func OctonionNorm(order int, a [8]int64) (int64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | number of the order | 1 to 7 |
| `a` | `[8]int64` | 1 | doubled coordinates | in the order |

**Result:** The norm, a whole number. Doubled coordinates are twice the true value; all values are dimensionless.

**Errors:** `ErrInvalidInput` for a bad order or an element outside the order; `ErrNoValue` on overflow.

**Example:**

```go
n, err := algebras.OctonionNorm(1, [8]int64{2, 2, 0, 0, 0, 0, 0, 0})
fmt.Println(n, err)
```

```text
2 <nil>
```

**Method:** Sum of squares of the doubled coordinates, divided by 4. Derived from the definition; read: none.

### HurwitzCount

**In plain words:** Counts the Hurwitz quaternions of norm n.

**Call:** `func HurwitzCount(n uint64) (uint64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | 1 | norm | at least 1 |

**Result:** 24 times the sum of the odd divisors of n. Doubled coordinates are twice the true value; all values are dimensionless.

**Errors:** `ErrInvalidInput` for n = 0; `ErrNoValue` on overflow.

**Example:**

```go
c, err := algebras.HurwitzCount(2)
fmt.Println(c, err)
```

```text
24 <nil>
```

**Method:** Closed form of the number of representations. Derived and tested against the walk; read: none.

### OctonionCount

**In plain words:** Counts the integral octonions of norm n in one order.

**Call:** `func OctonionCount(n uint64) (uint64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | 1 | norm | at least 1 |

**Result:** 240 times the sum of the cubes of the divisors of n. Doubled coordinates are twice the true value; all values are dimensionless.

**Errors:** `ErrInvalidInput` for n = 0; `ErrNoValue` on overflow.

**Example:**

```go
c, err := algebras.OctonionCount(2)
fmt.Println(c, err)
```

```text
2160 <nil>
```

**Method:** Closed form of the theta series of the E8 lattice. Derived and tested against the walk; read: none.

### HurwitzForEach

**In plain words:** Calls f for every Hurwitz quaternion of norm n.

**Call:** `func HurwitzForEach(n uint64, f func([4]int64)) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | 1 | norm | at least 1 |
| `f` | `func([4]int64)` | 1 | visitor | not nil |

**Result:** f receives each element in a fixed order. Doubled coordinates are twice the true value; all values are dimensionless.

**Errors:** `ErrInvalidInput` for n = 0; `ErrNoValue` when 4n does not fit.

**Example:**

```go
count := 0
err := algebras.HurwitzForEach(1, func([4]int64) { count++ })
fmt.Println(count, err)
```

```text
24 <nil>
```

**Method:** Recursive walk over doubled coordinates with sum of squares 4n, keeping the members. Derived; read: none.

### OctonionForEach

**In plain words:** Calls f for every integral octonion of norm n in one order.

**Call:** `func OctonionForEach(order int, n uint64, f func([8]int64)) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | number of the order | 1 to 7 |
| `n` | `uint64` | 1 | norm | at least 1 |
| `f` | `func([8]int64)` | 1 | visitor | not nil |

**Result:** f receives each element in a fixed order. Doubled coordinates are twice the true value; all values are dimensionless.

**Errors:** `ErrInvalidInput` for a bad order or n = 0; `ErrNoValue` when 4n does not fit.

**Example:**

```go
count := 0
err := algebras.OctonionForEach(1, 1, func([8]int64) { count++ })
fmt.Println(count, err)
```

```text
240 <nil>
```

**Method:** Recursive walk as for the quaternions, keeping the members of the order. Derived; read: none.

### HurwitzUnit

**In plain words:** Gives unit number index of the Hurwitz order.

**Call:** `func HurwitzUnit(index int) ([4]int64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index` | `int` | 1 | position in the walk of norm 1 | 0 to 23 |

**Result:** The unit in doubled coordinates. Doubled coordinates are twice the true value; all values are dimensionless.

**Errors:** `ErrInvalidInput` for an index of 24 or more.

**Example:**

```go
u, err := algebras.HurwitzUnit(0)
fmt.Println(u, err)
```

```text
[0 0 0 2] <nil>
```

**Method:** The index-th element of the walk of norm 1. Derived; read: none.

### OctonionUnit

**In plain words:** Gives unit number index of one integral order.

**Call:** `func OctonionUnit(order, index int) ([8]int64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | number of the order | 1 to 7 |
| `index` | `int` | 1 | position in the walk of norm 1 | 0 to 239 |

**Result:** The unit in doubled coordinates. Doubled coordinates are twice the true value; all values are dimensionless.

**Errors:** `ErrInvalidInput` for a bad order or an index of 240 or more.

**Example:**

```go
u, err := algebras.OctonionUnit(1, 0)
fmt.Println(u, err)
```

```text
[0 0 0 0 0 0 0 2] <nil>
```

**Method:** The index-th element of the walk of norm 1. Derived; read: none.

### HurwitzNearest

**In plain words:** Finds the Hurwitz quaternion nearest to a real point.

**Call:** `func HurwitzNearest(p [4]float64) ([4]int64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `[4]float64` | 1 | point, true coordinates | finite |

**Result:** The nearest element in doubled coordinates. Doubled coordinates are twice the true value; all values are dimensionless.

**Errors:** `ErrInvalidInput` for a nonfinite coordinate; `ErrNoValue` for a coordinate beyond 4e18.

**Example:**

```go
q, err := algebras.HurwitzNearest([4]float64{0.4, 0.6, 0.4, 0.6})
fmt.Println(q, err)
```

```text
[1 1 1 1] <nil>
```

**Method:** Round each coordinate in the whole and the half coset; the least squared distance wins, ties go to the larger value, then to the first coset. Derived; read: none.

### HurwitzNearestExact

**In plain words:** Finds the Hurwitz quaternion nearest to an exact point.

**Call:** `func HurwitzNearestExact(p [4]Ratio) ([4]int64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `[4]Ratio` | 1 | point, true coordinates | any |

**Result:** The nearest element in doubled coordinates. Doubled coordinates are twice the true value; all values are dimensionless.

**Errors:** `ErrNoValue` for a coordinate beyond the int64 range.

**Example:**

```go
h, _ := algebras.NewRatio(big.NewInt(1), big.NewInt(2))
q, err := algebras.HurwitzNearestExact([4]algebras.Ratio{h, h, h, h})
fmt.Println(q, err)
```

```text
[1 1 1 1] <nil>
```

**Method:** As HurwitzNearest, with exact fractions. Derived; read: none.

### OctonionNearest

**In plain words:** Finds the integral octonion of one order nearest to a real point.

**Call:** `func OctonionNearest(order int, p [8]float64) ([8]int64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | number of the order | 1 to 7 |
| `p` | `[8]float64` | 1 | point, true coordinates | finite |

**Result:** The nearest element in doubled coordinates. Doubled coordinates are twice the true value; all values are dimensionless.

**Errors:** `ErrInvalidInput` for a bad order or nonfinite coordinate; `ErrNoValue` for a coordinate beyond 4e18.

**Example:**

```go
q, err := algebras.OctonionNearest(1, [8]float64{0.4, 0.6, 0.1, 0, 0, 0, 0, 0})
fmt.Println(q, err)
```

```text
[0 2 0 0 0 0 0 0] <nil>
```

**Method:** Rounding in each of the 16 cosets of the whole lattice; the least squared distance wins. Derived; read: none.

### OctonionNearestExact

**In plain words:** Finds the integral octonion of one order nearest to an exact point.

**Call:** `func OctonionNearestExact(order int, p [8]Ratio) ([8]int64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | number of the order | 1 to 7 |
| `p` | `[8]Ratio` | 1 | point, true coordinates | any |

**Result:** The nearest element in doubled coordinates. Doubled coordinates are twice the true value; all values are dimensionless.

**Errors:** `ErrInvalidInput` for a bad order; `ErrNoValue` for a coordinate beyond the int64 range.

**Example:**

```go
var p [8]algebras.Ratio
h, _ := algebras.NewRatio(big.NewInt(1), big.NewInt(2))
p[0], p[1] = h, h
q, err := algebras.OctonionNearestExact(1, p)
fmt.Println(q, err)
```

```text
[2 2 0 0 0 0 0 0] <nil>
```

**Method:** As OctonionNearest, with exact fractions. Derived; read: none.

### HurwitzDivRemRight

**In plain words:** Divides with remainder: a = q b + r.

**Call:** `func HurwitzDivRemRight(a, b [4]int64) (q, r [4]int64, err error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[4]int64` | 1 | dividend, doubled | Hurwitz |
| `b` | `[4]int64` | 1 | divisor, doubled | Hurwitz, not zero |

**Result:** The quotient q and the remainder r, doubled; norm(r) is at most norm(b)/2. Doubled coordinates are twice the true value; all values are dimensionless.

**Errors:** `ErrInvalidInput` for a non-Hurwitz input or b = 0; `ErrNoValue` on overflow.

**Example:**

```go
q, r, err := algebras.HurwitzDivRemRight([4]int64{6, 2, 0, 0}, [4]int64{2, 2, 0, 0})
fmt.Println(q, r, err)
```

```text
[4 -2 0 0] [0 0 0 0] <nil>
```

**Method:** q is the nearest element to a b^-1, r = a - q b. Derived; read: none.

### HurwitzDivRemLeft

**In plain words:** Divides with remainder: a = b q + r.

**Call:** `func HurwitzDivRemLeft(a, b [4]int64) (q, r [4]int64, err error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[4]int64` | 1 | dividend, doubled | Hurwitz |
| `b` | `[4]int64` | 1 | divisor, doubled | Hurwitz, not zero |

**Result:** The quotient q and the remainder r, doubled; norm(r) is at most norm(b)/2. Doubled coordinates are twice the true value; all values are dimensionless.

**Errors:** `ErrInvalidInput` for a non-Hurwitz input or b = 0; `ErrNoValue` on overflow.

**Example:**

```go
q, r, err := algebras.HurwitzDivRemLeft([4]int64{6, 2, 0, 0}, [4]int64{2, 2, 0, 0})
fmt.Println(q, r, err)
```

```text
[4 -2 0 0] [0 0 0 0] <nil>
```

**Method:** q is the nearest element to b^-1 a, r = a - b q. Derived; read: none.

### OctonionDivRemRight

**In plain words:** Divides integral octonions with remainder: r = a - q b.

**Call:** `func OctonionDivRemRight(order int, a, b [8]int64) (q, r [8]int64, err error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | number of the order | 1 to 7 |
| `a` | `[8]int64` | 1 | dividend, doubled | in the order |
| `b` | `[8]int64` | 1 | divisor, doubled | in the order, not zero |

**Result:** The quotient q and the remainder r, doubled; norm(r) is at most norm(b)/2. Doubled coordinates are twice the true value; all values are dimensionless.

**Errors:** `ErrInvalidInput` for a bad order, an element outside the order or b = 0; `ErrNoValue` on overflow.

**Example:**

```go
a := [8]int64{7, 3, 1, 1, 1, 1, 1, 1}
b := [8]int64{2, 2, 0, 0, 0, 0, 0, 0}
q, r, err := algebras.OctonionDivRemRight(1, a, b)
fmt.Println(q, r, err)
```

```text
[6 -1 0 1 0 1 1 0] [0 -2 0 0 0 0 0 0] <nil>
```

**Method:** q is the nearest element to a b^-1, r = a - q b. Derived; read: none.

### OctonionDivRemLeft

**In plain words:** Divides integral octonions with remainder: r = a - b q.

**Call:** `func OctonionDivRemLeft(order int, a, b [8]int64) (q, r [8]int64, err error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `order` | `int` | 1 | number of the order | 1 to 7 |
| `a` | `[8]int64` | 1 | dividend, doubled | in the order |
| `b` | `[8]int64` | 1 | divisor, doubled | in the order, not zero |

**Result:** The quotient q and the remainder r, doubled; norm(r) is at most norm(b)/2. Doubled coordinates are twice the true value; all values are dimensionless.

**Errors:** `ErrInvalidInput` for a bad order, an element outside the order or b = 0; `ErrNoValue` on overflow.

**Example:**

```go
a := [8]int64{7, 3, 1, 1, 1, 1, 1, 1}
b := [8]int64{2, 2, 0, 0, 0, 0, 0, 0}
q, r, err := algebras.OctonionDivRemLeft(1, a, b)
fmt.Println(q, r, err)
```

```text
[5 -2 1 0 1 0 0 1] [0 0 0 0 0 0 0 0] <nil>
```

**Method:** q is the nearest element to b^-1 a, r = a - b q. Derived; read: none.

### DerivationMatrix

**In plain words:** Builds the derivation D(x) = [[a, b], x] - 3 [a, b, x] of the octonions.

**Call:** `func DerivationMatrix[T int64 | float32 | float64](a, b [8]T) (Matrix8[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[8]T` | 1 | first octonion | finite |
| `b` | `[8]T` | 1 | second octonion | finite |

**Result:** The 8 by 8 matrix of D; column j holds D(e_j). All values are dimensionless.

**Errors:** `ErrNoValue` on integer overflow or a nonfinite result.

**Example:**

```go
d, err := algebras.DerivationMatrix([8]int64{0, 1}, [8]int64{0, 0, 1})
ok, _ := algebras.IsDerivation(&d)
fmt.Println(ok, d[3][1], err)
```

```text
true 0 <nil>
```

**Method:** D(x) is the commutator of [a, b] with x minus 3 times the associator. Derived; read: none.

### IsDerivation

**In plain words:** Tests exactly whether a map obeys M(xy) = M(x)y + xM(y).

**Call:** `func IsDerivation[T int64 | float32 | float64](m *Matrix8[T]) (bool, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `*Matrix8[T]` | 1 | 8 by 8 map; `m[i][j]` is coefficient i of the image of e_j | finite |

**Result:** `true` when the rule holds on all 64 basis pairs; the test is exact.

**Errors:** `ErrInvalidInput` for a nonfinite coefficient; `ErrNoValue` on overflow.

**Example:**

```go
var m algebras.Matrix8[int64]
ok, err := algebras.IsDerivation(&m)
fmt.Println(ok, err)
```

```text
true <nil>
```

**Method:** The rule is bilinear, so the basis pairs are enough. Derived; read: none.

### DerivationDefect

**In plain words:** Measures how far a map is from a derivation.

**Call:** `func DerivationDefect[T float32 | float64](m *Matrix8[T]) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `*Matrix8[T]` | 1 | 8 by 8 map; `m[i][j]` is coefficient i of the image of e_j | finite |

**Result:** The largest absolute gap of the derivation rule over the basis pairs; dimensionless; 0 for a derivation.

**Errors:** `ErrInvalidInput` for a nonfinite coefficient.

**Example:**

```go
var m algebras.Matrix8[float64]
m[0][0] = 1
d, err := algebras.DerivationDefect(&m)
fmt.Println(d, err)
```

```text
1 <nil>
```

**Method:** The largest absolute coefficient of M(xy) - M(x)y - xM(y). Derived; read: none.

### IsAutomorphism

**In plain words:** Tests exactly whether a map obeys M(xy) = M(x)M(y).

**Call:** `func IsAutomorphism[T int64 | float32 | float64](m *Matrix8[T]) (bool, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `*Matrix8[T]` | 1 | 8 by 8 map; `m[i][j]` is coefficient i of the image of e_j | finite |

**Result:** `true` when the rule holds on all 64 basis pairs.

**Errors:** `ErrInvalidInput` for a nonfinite coefficient; `ErrNoValue` on overflow.

**Example:**

```go
var m algebras.Matrix8[int64]
for i := range m {
	m[i][i] = 1
}
ok, err := algebras.IsAutomorphism(&m)
fmt.Println(ok, err)
```

```text
true <nil>
```

**Method:** The rule is bilinear, so the basis pairs are enough. Derived; read: none.

### AutomorphismDefect

**In plain words:** Measures how far a map is from an automorphism.

**Call:** `func AutomorphismDefect[T float32 | float64](m *Matrix8[T]) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `*Matrix8[T]` | 1 | 8 by 8 map; `m[i][j]` is coefficient i of the image of e_j | finite |

**Result:** The largest absolute gap of the automorphism rule; dimensionless; 0 for an automorphism.

**Errors:** `ErrInvalidInput` for a nonfinite coefficient.

**Example:**

```go
var m algebras.Matrix8[float64]
for i := range m {
	m[i][i] = 1
}
d, err := algebras.AutomorphismDefect(&m)
fmt.Println(d, err)
```

```text
0 <nil>
```

**Method:** The largest absolute coefficient of M(xy) - M(x)M(y). Derived; read: none.

### DerivationBasis

**In plain words:** Gives 14 matrices that span the derivations of the octonions (the Lie algebra of G2).

**Call:** `func DerivationBasis[T int64 | float32 | float64]() ([14]Matrix8[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| none | | | | |

**Result:** Fourteen matrices D(e_i, e_j) for the pairs (1,2) to (1,7), (2,3) to (2,7) and (4,5) to (4,7); dimensionless.

**Errors:** `ErrNoValue` only on an arithmetic failure; none for the standard types.

**Example:**

```go
b, err := algebras.DerivationBasis[int64]()
ok, _ := algebras.IsDerivation(&b[0])
fmt.Println(len(b), ok, err)
```

```text
14 true <nil>
```

**Method:** The rank 14 is proved by exact elimination in the Rust tests. Derived; read: none.

### AutomorphismFromTriple

**In plain words:** Builds the automorphism of the octonions that sends e1, e2, e4 to a given basic triple.

**Call:** `func AutomorphismFromTriple[T int64 | float32 | float64](u [3][8]T) (Matrix8[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `[3][8]T` | 1 | images of e1, e2, e4 | unit imaginary, at right angles, u3 also normal to u1 u2 |

**Result:** The 8 by 8 matrix of the automorphism; dimensionless.

**Errors:** `ErrInvalidInput` when the triple is not basic or a coefficient is not finite; `ErrNoValue` on overflow.

**Example:**

```go
u := [3][8]int64{{0, 0, 1}, {0, 1}, {0, 0, 0, 0, 1}}
m, err := algebras.AutomorphismFromTriple(u)
ok, _ := algebras.IsAutomorphism(&m)
fmt.Println(ok, err)
```

```text
true <nil>
```

**Method:** The other units are words in e1, e2, e4; they go to the same words in u. Derived; read: none.

### AutomorphismFromTripleFloat

**In plain words:** Builds the automorphism for a floating triple with a tolerance.

**Call:** `func AutomorphismFromTripleFloat[T float32 | float64](u [3][8]T, tol T) (Matrix8[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `[3][8]T` | 1 | images of e1, e2, e4 | basic within `tol` |
| `tol` | `T` | 1 | bound on each gap | finite, not negative |

**Result:** The 8 by 8 matrix; dimensionless. It is an automorphism up to the tolerance.

**Errors:** `ErrInvalidInput` for a bad `tol`, a nonfinite coefficient or a triple that is not basic within `tol`.

**Example:**

```go
u := [3][8]float64{{0, 0, 1}, {0, 1}, {0, 0, 0, 0, 1}}
m, err := algebras.AutomorphismFromTripleFloat(u, 1e-12)
fmt.Println(m[3][1], err)
```

```text
0 <nil>
```

**Method:** The same words as the exact function, with each gap compared with `tol`. Derived; read: none.

### ExpDerivation

**In plain words:** Computes the exponential of a derivation: an automorphism of the octonions (a point of G2).

**Call:** `func ExpDerivation[T float32 | float64](d *Matrix8[T]) (Matrix8[T], T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `*Matrix8[T]` | 1 | derivation matrix | finite |

**Result:** The matrix exp(d) and the measured automorphism defect; dimensionless.

**Errors:** `ErrInvalidInput` for a nonfinite coefficient; `ErrNoValue` on overflow.

**Example:**

```go
var d algebras.Matrix8[float64]
m, defect, err := algebras.ExpDerivation(&d)
fmt.Println(m[0][0], defect, err)
```

```text
1 0 <nil>
```

**Method:** Scale by a power of 2 to norm at most 1/2, 24 Taylor terms, then repeated squaring. Derived; read: none.

### TrialityMatrices

**In plain words:** Gives the three maps of triality for an octonion u: L(x) = u x, R(x) = x u and B(x) = u x u.

**Call:** `func TrialityMatrices[T int64 | float32 | float64](u [8]T) ([3]Matrix8[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `[8]T` | 1 | octonion | finite |

**Result:** The matrices L, R and B = L R; dimensionless.

**Errors:** `ErrNoValue` on overflow.

**Example:**

```go
r, err := algebras.TrialityMatrices([8]int64{0, 1})
fmt.Println(r[0][1][0], r[2][0][0], err)
```

```text
1 -1 <nil>
```

**Method:** For a unit u the Moufang rule u(xy)u = (ux)(yu) ties the three maps together. Derived; read: none.

### TrialityIdentityHolds

**In plain words:** Tests exactly the Moufang rule u(xy)u = (ux)(yu) for three octonions.

**Call:** `func TrialityIdentityHolds[T int64 | float32 | float64](u, x, y [8]T) (bool, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `[8]T` | 1 | octonion | finite |
| `x` | `[8]T` | 1 | octonion | finite |
| `y` | `[8]T` | 1 | octonion | finite |

**Result:** `true` when both sides are equal.

**Errors:** `ErrNoValue` on overflow.

**Example:**

```go
ok, err := algebras.TrialityIdentityHolds([8]int64{1, 2}, [8]int64{0, 1, 3}, [8]int64{2, 0, 0, 1})
fmt.Println(ok, err)
```

```text
true <nil>
```

**Method:** Both sides are computed with the octonion product. Derived; read: none.

### TwoTermZeroDivisorCount

**In plain words:** Counts the two-term zero divisors e_i + e_j and e_i - e_j of the standard algebra, and the planes that hold them.

**Call:** `func TwoTermZeroDivisorCount(levels int) (elements, planes int, err error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | `int` | 1 | number of doublings | 1 to 6 |

**Result:** The number of elements and of planes (i, j); dimensionless counts: 16 dimensions give 84 and 42, 32 give 588 and 294, 64 give 3036 and 1518.

**Errors:** `ErrInvalidInput` when `levels` is above 6.

**Example:**

```go
e, p, err := algebras.TwoTermZeroDivisorCount(5)
fmt.Println(e, p, err)
```

```text
588 294 <nil>
```

**Method:** Full enumeration of all two-term products. The work in dimension 64 takes about a second. Derived; read: none.

### TwoTermZeroDivisorPlanes

**In plain words:** Lists the planes [i, j] that hold a two-term zero divisor (dimension 32 has 294).

**Call:** `func TwoTermZeroDivisorPlanes(levels int, out [][2]uint8) (int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | `int` | 1 | number of doublings | 1 to 6 |
| `out` | `[][2]uint8` | 1 | output planes | 294 slots for 32 dimensions |

**Result:** The number of planes, also when `out` is too short; the first planes are written in order with i < j.

**Errors:** `ErrInvalidInput` when `levels` is above 6.

**Example:**

```go
out := make([][2]uint8, 294)
n, err := algebras.TwoTermZeroDivisorPlanes(5, out)
fmt.Println(n, out[0], err)
```

```text
294 [1 10] <nil>
```

**Method:** Full enumeration; a plane is listed when e_i + e_j or e_i - e_j is a zero divisor. Derived; read: none.

### ZeroDivisorWorkLen

**In plain words:** Gives the work length of the any-dimension functions: 4 to the power `levels`.

**Call:** `func ZeroDivisorWorkLen(levels int) int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `levels` | `int` | 1 | number of doublings | 1 to 6 |

**Result:** The number of work entries, dim times dim; dimensionless.

**Errors:** None.

**Example:**

```go
fmt.Println(algebras.ZeroDivisorWorkLen(5))
```

```text
1024
```

**Method:** The work holds the matrix of one-sided multiplication. Derived; read: none.

### IsZeroDivisorIn

**In plain words:** Tests exactly whether a nonzero element of any standard algebra up to dimension 64 is a zero divisor on one side.

**Call:** `func IsZeroDivisorIn(sig *Signature, side Side, v, work []int64) (bool, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | standard signature | up to dimension 64 |
| `side` | `Side` | 1 | `Left` or `Right` | two values |
| `v` | `[]int64` | 1 | element | length dim |
| `work` | `[]int64` | 1 | scratch | at least dim * dim |

**Result:** `true` when the matrix of one-sided multiplication by v is singular; zero is not a zero divisor.

**Errors:** `ErrInvalidInput` for a wrong length or a short work; `ErrNoValue` on overflow.

**Example:**

```go
sig, _ := algebras.SignatureStandard(5)
v := make([]int64, 32)
v[1], v[10] = 1, 1
ok, err := algebras.IsZeroDivisorIn(sig, algebras.Left, v, make([]int64, 1024))
fmt.Println(ok, err)
```

```text
true <nil>
```

**Method:** Fraction-free Gauss-Jordan elimination (Bareiss); each division is exact. Derived; read: none.

### AnnihilatorIn

**In plain words:** Gives an integer basis of the kernel of one-sided multiplication by v, in any dimension up to 64.

**Call:** `func AnnihilatorIn(sig *Signature, side Side, v, work, out []int64) (int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | standard signature | up to dimension 64 |
| `side` | `Side` | 1 | `Left` or `Right` | two values |
| `v` | `[]int64` | 1 | element | length dim |
| `work` | `[]int64` | 1 | scratch | at least dim * dim |
| `out` | `[]int64` | 1 | kernel vectors, dim entries each | dim * count |

**Result:** The dimension of the kernel, also when `out` is too short; the vectors w with v w = 0 are written to `out`.

**Errors:** `ErrInvalidInput` for a wrong length or a short work; `ErrNoValue` on overflow.

**Example:**

```go
sig, _ := algebras.SignatureStandard(4)
v := make([]int64, 16)
v[1], v[10] = 1, 1
n, err := algebras.AnnihilatorIn(sig, algebras.Left, v, make([]int64, 256), make([]int64, 256))
fmt.Println(n, err)
```

```text
4 <nil>
```

**Method:** The free columns of the reduced matrix give the kernel, with no fractions. Derived; read: none.

### IsZeroDivisorFloatIn

**In plain words:** Tests with rounding whether an element of any standard algebra up to dimension 64 is a zero divisor.

**Call:** `func IsZeroDivisorFloatIn[T float32 | float64](sig *Signature, side Side, v, work []T) (ZeroDivisorTest, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | standard signature | up to dimension 64 |
| `side` | `Side` | 1 | `Left` or `Right` | two values |
| `v` | `[]T` | 1 | element | length dim |
| `work` | `[]T` | 1 | scratch | at least dim * dim |

**Result:** `ZeroDivisorYes`, `ZeroDivisorNo` or `ZeroDivisorUnknown`; the answer is never wrong in the first two cases.

**Errors:** `ErrInvalidInput` for a wrong length, a nonfinite value or a short work.

**Example:**

```go
sig, _ := algebras.SignatureStandard(5)
v := make([]float64, 32)
v[1], v[10] = 1, 1
r, err := algebras.IsZeroDivisorFloatIn(sig, algebras.Left, v, make([]float64, 1024))
fmt.Println(r == algebras.ZeroDivisorYes, err)
```

```text
true <nil>
```

**Method:** Pivoted elimination with a rank cutoff; the rank gap must exceed 1024 times the cutoff for a sure answer. Derived; read: none.

### AnnihilatorFloatIn

**In plain words:** Gives an orthonormal basis of the kernel of one-sided multiplication, in any dimension up to 64.

**Call:** `func AnnihilatorFloatIn[T float32 | float64](sig *Signature, side Side, v, work, out []T) (int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sig` | `*Signature` | 1 | standard signature | up to dimension 64 |
| `side` | `Side` | 1 | `Left` or `Right` | two values |
| `v` | `[]T` | 1 | element | length dim |
| `work` | `[]T` | 1 | scratch | at least dim * dim |
| `out` | `[]T` | 1 | kernel vectors, dim entries each | dim * count |

**Result:** The dimension of the kernel, also when `out` is too short; orthonormal vectors are written to `out`.

**Errors:** `ErrInvalidInput` for a wrong length, a nonfinite value or a short work; `ErrNoValue` for a degenerate basis.

**Example:**

```go
sig, _ := algebras.SignatureStandard(5)
v := make([]float64, 32)
v[1], v[10] = 1, 1
n, err := algebras.AnnihilatorFloatIn(sig, algebras.Left, v, make([]float64, 1024), make([]float64, 1024))
fmt.Println(n, err)
```

```text
8 <nil>
```

**Method:** The kernel from pivoted elimination, then two-pass Gram-Schmidt. Derived; read: none.

### ZeroDivisorFromOctonions

**In plain words:** Builds a sedenion zero divisor from two orthonormal imaginary octonions.

**Call:** `func ZeroDivisorFromOctonions[T float32 | float64](a, b, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]T` | 1 | imaginary octonion, 7 numbers | unit length |
| `b` | `[]T` | 1 | imaginary octonion, 7 numbers | unit length, normal to a |
| `out` | `[]T` | 1 | sedenion | 16 entries |

**Result:** `out[1:8]` is a and `out[9:16]` is b; the other entries are 0.

**Errors:** `ErrInvalidInput` for a wrong length, a nonfinite value or vectors not orthonormal within 1024 epsilon.

**Example:**

```go
a, b := make([]float64, 7), make([]float64, 7)
a[0], b[1] = 1, 1
out := make([]float64, 16)
err := algebras.ZeroDivisorFromOctonions(a, b, out)
fmt.Println(out[1], out[10], err)
```

```text
1 1 <nil>
```

**Method:** N = 2 and |a|^2 |b|^2 - (a.b)^2 = 1 give D2 = 0. Derived; read: none.

### AnnihilatorAngles

**In plain words:** Gives the four principal angles between the annihilators of two sedenion zero divisors.

**Call:** `func AnnihilatorAngles[T float32 | float64](v, u, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `[]T` | 1 | sedenion zero divisor | length 16 |
| `u` | `[]T` | 1 | sedenion zero divisor | length 16 |
| `out` | `[]T` | rad | angles | 4 entries |

**Result:** The angles in radians, smallest first, in [0, pi/2]; equal inputs give zeros. The error is about 64 epsilon.

**Errors:** `ErrInvalidInput` for a wrong length, a nonfinite value, a short `out` or an input that is not a zero divisor; `ErrNoValue` when the test cannot decide.

**Example:**

```go
v := make([]float64, 16)
v[1], v[10] = 1, 1
out := make([]float64, 4)
err := algebras.AnnihilatorAngles(v, v, out)
fmt.Println(out[0] < 1e-12, err)
```

```text
true <nil>
```

**Method:** Singular values of A B^T by one-sided Jacobi, with sines from the residual. Derived; read: none.

### LargeWorkLen

**In plain words:** Gives the number of scratch values that `MulLarge` and `MulLargeFast` need for N coefficients. It gives 0 when N is not a power of 2 from 2 to 4096.

**Call:** `func LargeWorkLen(n int) int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | 1 | Number of coefficients | Power of 2, 2 to 4096 |

**Result:** `int`, a count of values; 0 for an invalid N (no error).

**Errors:** none; an invalid N gives 0.

**Example:** `LargeWorkLen(16)` is 96 and `LargeWorkLen(4096)` is 28656.

```go
fmt.Println(algebras.LargeWorkLen(16), algebras.LargeWorkLen(4096), algebras.LargeWorkLen(3))
```

```text
96 28656 0
```

**Method:** Method of the Rust module `large`: see docs/methods/large.md. Citation: none, read: none, locator: missing.

### MulLarge

**In plain words:** Multiplies two elements of N coefficients, N from 2 to 4096, with the fast method (about N log N operations). For N of 4 or less it uses the direct sum. The exact result equals `MulLargeDirect`.

**Call:** `func MulLarge[T int64 | float32 | float64](gammas []int8, a, b, out, work []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gammas` | `[]int8` | 1 | Signs of the levels, level 1 first | 1 to 12 values, each -1 or +1; N = 2^len(gammas) |
| `a` | `[]T` | 1 | Left factor | Exactly N entries; finite |
| `b` | `[]T` | 1 | Right factor | Exactly N entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | At least N entries |
| `work` | `[]T` | 1 | Scratch values; the content is not defined after the call | At least `LargeWorkLen(N)` entries |

**Result:** `error`; the product `a*b` is written into `out`.

**Errors:** bad `gammas`, a wrong length, a nonfinite value, `work` or `out` too short (`ErrInvalidInput`); an overflow, a nonfinite float result or an odd integer to halve (`ErrNoValue`). Correct the inputs.

**Example:** `MulLarge([]int8{-1, -1}, a, b, out, work)` with `a = 3 9 -7 4` and `b = -8 -7 2 -2` gives `61 -87 52 -69` (TestLargeReplaysTheReferenceFile).

```go
gammas := []int8{-1, -1}
a := []int64{3, 9, -7, 4}
b := []int64{-8, -7, 2, -2}
out := make([]int64, 4)
work := make([]int64, algebras.LargeWorkLen(4))
if err := algebras.MulLarge(gammas, a, b, out, work); err != nil {
	panic(err)
}
fmt.Println(out)
```

```text
[61 -87 52 -69]
```

**Method:** Method of the Rust module `large`: see docs/methods/large.md. Citation: none, read: none, locator: missing.

### MulLargeFast

**In plain words:** Multiplies like `MulLarge` but always uses the fast method, also for N of 4 or less.

**Call:** `func MulLargeFast[T int64 | float32 | float64](gammas []int8, a, b, out, work []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gammas` | `[]int8` | 1 | Signs of the levels, level 1 first | 1 to 12 values, each -1 or +1; N = 2^len(gammas) |
| `a` | `[]T` | 1 | Left factor | Exactly N entries; finite |
| `b` | `[]T` | 1 | Right factor | Exactly N entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | At least N entries |
| `work` | `[]T` | 1 | Scratch values; the content is not defined after the call | At least `LargeWorkLen(N)` entries |

**Result:** `error`; the product `a*b` is written into `out`.

**Errors:** bad `gammas`, a wrong length, a nonfinite value, `work` or `out` too short (`ErrInvalidInput`); an overflow, a nonfinite float result or an odd integer to halve (`ErrNoValue`). Correct the inputs.

**Example:** The same inputs as `MulLarge` give the same numbers (TestLargeReplaysTheReferenceFile).

```go
gammas := []int8{-1, -1}
a := []int64{3, 9, -7, 4}
b := []int64{-8, -7, 2, -2}
out := make([]int64, 4)
work := make([]int64, algebras.LargeWorkLen(4))
if err := algebras.MulLargeFast(gammas, a, b, out, work); err != nil {
	panic(err)
}
fmt.Println(out)
```

```text
[61 -87 52 -69]
```

**Method:** Method of the Rust module `large`: see docs/methods/large.md. Citation: none, read: none, locator: missing.

### MulLargeDirect

**In plain words:** Multiplies two elements of N coefficients with the direct sum over all N*N pairs. It needs no scratch values and is slow for a large N.

**Call:** `func MulLargeDirect[T int64 | float32 | float64](gammas []int8, a, b, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gammas` | `[]int8` | 1 | Signs of the levels, level 1 first | 1 to 12 values, each -1 or +1; N = 2^len(gammas) |
| `a` | `[]T` | 1 | Left factor | Exactly N entries; finite |
| `b` | `[]T` | 1 | Right factor | Exactly N entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | At least N entries |

**Result:** `error`; the product `a*b` is written into `out`.

**Errors:** bad `gammas`, a wrong length, a nonfinite value or `out` too short (`ErrInvalidInput`); an overflow or a nonfinite float result (`ErrNoValue`).

**Example:** The same inputs as `MulLarge` give the same numbers (TestLargeReplaysTheReferenceFile).

```go
gammas := []int8{-1, -1}
a := []int64{3, 9, -7, 4}
b := []int64{-8, -7, 2, -2}
out := make([]int64, 4)
if err := algebras.MulLargeDirect(gammas, a, b, out); err != nil {
	panic(err)
}
fmt.Println(out)
```

```text
[61 -87 52 -69]
```

**Method:** Method of the Rust module `large`: see docs/methods/large.md. Citation: none, read: none, locator: missing.

### ConjLarge

**In plain words:** Gives the conjugate of an element: the first coefficient stays and the others change sign.

**Call:** `func ConjLarge[T int64 | float32 | float64](gammas []int8, a, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gammas` | `[]int8` | 1 | Signs of the levels, level 1 first | 1 to 12 values, each -1 or +1; N = 2^len(gammas) |
| `a` | `[]T` | 1 | The element | Exactly N entries; finite |
| `out` | `[]T` | 1 | Caller storage for the result | At least N entries |

**Result:** `error`; the conjugate is written into `out`.

**Errors:** bad `gammas`, a wrong length, a nonfinite value or `out` too short (`ErrInvalidInput`); the negation of the smallest `int64` (`ErrNoValue`).

**Example:** `ConjLarge([]int8{-1}, []int64{-2, -8}, out)` gives `-2 8`.

```go
out := make([]int64, 2)
if err := algebras.ConjLarge([]int8{-1}, []int64{-2, -8}, out); err != nil {
	panic(err)
}
fmt.Println(out)
```

```text
[-2 8]
```

**Method:** Method of the Rust module `large`: see docs/methods/large.md. Citation: none, read: none, locator: missing.

### NormLarge

**In plain words:** Gives the norm of an element, the number a a*. Each coefficient square is added with the sign of its basis element.

**Call:** `func NormLarge[T int64 | float32 | float64](gammas []int8, a []T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gammas` | `[]int8` | 1 | Signs of the levels, level 1 first | 1 to 12 values, each -1 or +1; N = 2^len(gammas) |
| `a` | `[]T` | 1 | The element | Exactly N entries; finite |

**Result:** `T, error`; the norm, a scalar.

**Errors:** bad `gammas`, a wrong length or a nonfinite value (`ErrInvalidInput`); an overflow or a nonfinite float result (`ErrNoValue`).

**Example:** `NormLarge([]int8{-1}, []int64{-2, -8})` is 68.

```go
n, err := algebras.NormLarge([]int8{-1}, []int64{-2, -8})
if err != nil {
	panic(err)
}
fmt.Println(n)
```

```text
68
```

**Method:** Method of the Rust module `large`: see docs/methods/large.md. Citation: none, read: none, locator: missing.

### LargeFastMultiplicationCount

**In plain words:** Counts the coefficient multiplications that `MulLargeFast` does.

**Call:** `func LargeFastMultiplicationCount(gammas []int8) (uint64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gammas` | `[]int8` | 1 | Signs of the levels, level 1 first | 1 to 12 values, each -1 or +1; N = 2^len(gammas) |

**Result:** `uint64, error`; the count.

**Errors:** bad `gammas` (`ErrInvalidInput`).

**Example:** For 4 levels of -1 the count is 178; the direct sum needs 256 (TestLargeReplaysTheReferenceFile).

```go
c, err := algebras.LargeFastMultiplicationCount([]int8{-1, -1, -1, -1})
if err != nil {
	panic(err)
}
fmt.Println(c)
```

```text
178
```

**Method:** Method of the Rust module `large`: see docs/methods/large.md. Citation: none, read: none, locator: missing.

### LargeMultiplicationCount

**In plain words:** Counts the coefficient multiplications that `MulLarge` does: N*N for N of 4 or less, else the fast count.

**Call:** `func LargeMultiplicationCount(gammas []int8) (uint64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gammas` | `[]int8` | 1 | Signs of the levels, level 1 first | 1 to 12 values, each -1 or +1; N = 2^len(gammas) |

**Result:** `uint64, error`; the count.

**Errors:** bad `gammas` (`ErrInvalidInput`).

**Example:** For 2 levels the count is 16; for 4 levels of -1 it is 178 (TestLargeReplaysTheReferenceFile).

```go
c, err := algebras.LargeMultiplicationCount([]int8{-1, -1})
if err != nil {
	panic(err)
}
fmt.Println(c)
```

```text
16
```

**Method:** Method of the Rust module `large`: see docs/methods/large.md. Citation: none, read: none, locator: missing.

## Errors

A function that can fail returns an `error` as its last result.
A nil error means success.
Use `errors.Is(err, algebras.ErrInvalidInput)` for a bad argument.
Use `errors.Is(err, algebras.ErrNoValue)` for a domain or arithmetic failure.
Both checks also work with errors wrapped with `fmt.Errorf("context: %w", err)`.
The error program in Quick start shows `errors.As`.
`*algebras.InvalidInputError` has `Name` and `Reason` string fields.
`*algebras.NoValueError` has a `Reason` string field.

Inputs are checked in argument order.
NaN means not a number. NaN and infinity are invalid inputs.
Integer overflow and a nonfinite arithmetic result give `ErrNoValue`.
A domain is the set of inputs for which a function has a result.
An input outside the stated domain gives `ErrNoValue`.
Do not use results or output storage after an error.

## Number types

- `int64`: exact signed 64-bit integers. Every arithmetic step is checked.
- `float32`: single precision, about seven decimal digits.
- `float64`: double precision, about sixteen decimal digits.

A generic declaration states which types a function accepts.
Division and elementary functions accept only `float32` and `float64`.
There is no arbitrary precision coefficient type.
`Scalar[T]` and `Arithmetic[T]` provide checked arithmetic.
`FloatArithmetic[T]` also provides elementary functions.
Products that feed sums round at the coefficient precision.

For signatures, use `NewSignature([]int8{...})`:

| Algebra | Gammas |
|---|---|
| Real | empty list (or the zero value of Signature) |
| Complex | -1 |
| Quaternion | -1, -1 |
| Octonion | -1, -1, -1 |
| Sedenion | -1, -1, -1, -1 |
| Split-complex | 1 |
| Dual | 0 |
| Split quaternion | -1, 1 |
| Split octonion | -1, -1, 1 |

Use distinct input and output storage.
Output slices need at least `sig.Dim()` entries.
Multiplication matrices need at least `sig.Dim()*sig.Dim()` entries.
Extra output entries stay unchanged on success.
Fixed size functions use Go arrays with 2, 4 or 7 entries.

## Accuracy

Go tests compare integer results exactly with independent reference values.
Float tests compare each coefficient with a bound from the reference calculation.
The references use exact rational arithmetic and high precision arithmetic.
The error bound is `k * epsilon * scale`.
Here epsilon is the spacing above 1 for the coefficient type.
Scale measures the size of the terms in the calculation.
It accounts for cancellation, when large terms leave a small result.
The factor k is at least 16 and depends on the function and input.

The largest scaled error printed by the Go reference tests for this page
was 20.347130, including the extra high precision elementary-function checks.
A scaled error is the absolute difference divided by `epsilon * scale`.
This is a measured test maximum, not a bound for all inputs.
All checked results met the bound for their reference case.
The [core validation report](https://github.com/ricemath/ricemath-algebras/blob/main/docs/validation-report.json)
records separate measurements for the Rust implementation.
Go uses standard-library `math`; the core uses `libm`.
Elementary results can differ in their last bits across languages and platforms.
The bounds apply to the tested inputs, not to every possible input.

## Release notes

### Unreleased

- Plain-language descriptions explain the library and each function.
- The Go module is available from a checkout. It has no registry release as of 2026-12-13.

See the [full release notes](https://github.com/ricemath/ricemath-algebras/blob/main/CHANGELOG.md).
The module version follows the Rust crate version.
Go release tags have the form `go/vX.Y.Z`, such as `go/v0.1.2`.
A tag form does not mean that the module has been released.
Version 0 makes no promise of a stable API.

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-algebras/issues).

## Technical notes

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/algebras.svg)](https://pkg.go.dev/ricemath.com/algebras)

The package is a pure Go port of the Rust crate of the same version.
The checked operation order and scaling methods follow the core.
The Go tests replay the generated fixture rows of the Rust tests.
They also check algebra identities and error handling.
The page examples are extracted, run together, and compared with every displayed output.
See the [Go technical guide](https://github.com/ricemath/ricemath-algebras/blob/main/docs/go.md),
the [package reference](https://pkg.go.dev/ricemath.com/algebras),
and the [contribution guide](https://github.com/ricemath/ricemath-algebras/blob/main/go/CONTRIBUTING.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

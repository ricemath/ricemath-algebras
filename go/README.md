# algebras, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#vb)

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/algebras.svg)](https://pkg.go.dev/ricemath.com/algebras)

This library does arithmetic with numbers that have more than one part. A complex number has two parts. A quaternion has four. You use such numbers to describe turns in space, motion in space-time and slopes of curves. A game maker uses quaternions to turn a 3D model without a flip. A physicist uses split-complex numbers to add speeds that are near the speed of light. A programmer uses dual numbers to get the exact slope of a formula. The library gives you the product, the inverse, the exponential and more for all these numbers. For example, you can multiply two turns and get one turn that does both.

The Go package `algebras` is pure Go. It uses the standard library only. It needs no cgo and no other module. Elements are Go slices of coefficients. The package has 55 free functions.

## Install

Go has no release of this module yet, so `go get` does not work yet. Build the module from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-algebras.git
cd ricemath-algebras/go
go build ./...
go test ./...
```

To use the checkout in your own module, point your `go.mod` at the folder `go/` of the checkout:

```sh
go mod edit -require=ricemath.com/algebras@v0.0.0 -replace=ricemath.com/algebras=/path/to/ricemath-algebras/go
```

- Go version: 1.24 or later.
- Platforms: any platform that Go supports. The module is pure Go. The tests run on Linux. The module also builds for Linux on arm64 and s390x, for macOS on arm64, for Windows on amd64 and for js/wasm.
- Import line: `import "ricemath.com/algebras"`. The package name is `algebras`.
- More install steps: [INSTALL.md](https://github.com/ricemath/ricemath-algebras/blob/main/go/INSTALL.md).

## Quick start

A program that gets a result. It multiplies the basic block `e0` by itself in the real numbers:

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

A program that shows an error. The block number 1 does not exist in the real numbers, which have one block only:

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

An element of an algebra is a slice of exactly `sig.Dim()` coefficients. The real coefficient is first. Coefficients and results have no unit (unit 1), except where a row says `rad` (radians). Click a name to read its section.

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
| [`SplitQuaternionFromMatrix`](#splitquaternionfrommatrix) | `split_quaternion_from_matrix` | 1 |
| [`SplitQuaternionKind`](#splitquaternionkind) | `split_quaternion_kind` | 1 |
| [`SplitQuaternionToMatrix`](#splitquaterniontomatrix) | `split_quaternion_to_matrix` | 1 |
| [`SplitSin`](#splitsin) | `split_sin` | input angles rad; output 1 |
| [`SplitSqrt`](#splitsqrt) | `split_sqrt` | 1 |
| [`ToNullBasis`](#tonullbasis) | `to_null_basis` | 1 |
| [`TwoTermZeroDivisors`](#twotermzerodivisors) | `two_term_zero_divisors` | 1 |

### `Associator`

**In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.

- **Call:** `Associator[T int64 | float32 | float64](sig *Signature, a, b, c, out []T) error`. `T` is `int64`, `float32` or `float64`. Use `int64` for exact whole-number work. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `a` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `b` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `c` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `out` | `[]T` | 1 | Room for the answer | At least `sig.Dim()` entries |

- **Result:** `error`: `nil` on success. The answer is written into `out` (`[]T`, unit 1).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input has the wrong length, or holds NaN or infinity, or `out` is too short. Pass finite inputs of the right length and an `out` that is long enough.
  - `ErrNoValue` (`*NoValueError`): A number gets too big for the type, or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(3) // The octonions.
  a := []int64{0, 1, 0, 0, 0, 0, 0, 0}
  b := []int64{0, 0, 1, 0, 0, 0, 0, 0}
  c := []int64{0, 0, 0, 0, 1, 0, 0, 0}
  out := make([]int64, 8)
  err := algebras.Associator(sig, a, b, c, out)
  if err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0 0 0 0 0 0 0 2]
  ```

- **Method:** Computes both groupings and subtracts.

### `BasisProduct`

**In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.

- **Call:** `BasisProduct(sig *Signature, i, j int) (s int8, k int, err error)`. This function has no type parameter.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `i` | `int) (s int8` | 1 | Number of a basic block | 0 up to `sig.Dim()-1` |
  | `j` | `int) (s int8` | 1 | Number of a basic block | 0 up to `sig.Dim()-1` |
  | `k` | `int` | 1 |  |  |
  | `err` | `error` | 1 |  |  |

- **Result:** `s int8`: the sign (+1 or -1, or 0 when the algebra has a zero square). `k int`: the number of the resulting block. `err error`: the error, or `nil`.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `i` or `j` is outside its range. Pass finite inputs of the right length.
- **Example:**

  ```go
  sig := new(algebras.Signature) // The zero value is the real algebra.
  sign, index, err := algebras.BasisProduct(sig, 0, 0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("e0 * e0 = %d e%d\n", sign, index)
  ```

  ```text
  e0 * e0 = 1 e0
  ```

- **Method:** Follows the doubling rule block by block.

### `Commutator`

**In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.

- **Call:** `Commutator[T int64 | float32 | float64](sig *Signature, a, b, out []T) error`. `T` is `int64`, `float32` or `float64`. Use `int64` for exact whole-number work. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `a` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `b` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `out` | `[]T` | 1 | Room for the answer | At least `sig.Dim()` entries |

- **Result:** `error`: `nil` on success. The answer is written into `out` (`[]T`, unit 1).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input has the wrong length, or holds NaN or infinity, or `out` is too short. Pass finite inputs of the right length and an `out` that is long enough.
  - `ErrNoValue` (`*NoValueError`): A number gets too big for the type, or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(2) // The quaternions.
  a := []int64{0,1,0,0}
  b := []int64{0,0,1,0}
  out := make([]int64, 4)
  err := algebras.Commutator(sig, a, b, out)
  if err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0 0 0 2]
  ```

- **Method:** Computes both products and subtracts.

### `Conj`

**In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.

- **Call:** `Conj[T int64 | float32 | float64](sig *Signature, a, out []T) error`. `T` is `int64`, `float32` or `float64`. Use `int64` for exact whole-number work. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `a` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `out` | `[]T` | 1 | Room for the answer | At least `sig.Dim()` entries |

- **Result:** `error`: `nil` on success. The answer is written into `out` (`[]T`, unit 1).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `a` has the wrong length or holds NaN or infinity, or `out` is too short. Pass finite inputs of the right length and an `out` that is long enough.
  - `ErrNoValue` (`*NoValueError`): An `i64` part is the smallest `i64` and cannot change sign. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(2) // The quaternions.
  a := []float64{1,2,3,4}
  out := make([]float64, 4)
  err := algebras.Conj(sig, a, out)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [1 -2 -3 -4]
  ```

- **Method:** Negates every part except the first.

### `Cos`

**In plain words:** Gives the cosine of an element. The real part is an angle in radians.

- **Call:** `Cos[T float32 | float64](sig *Signature, a, out []T) error`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `a` | `[]T` | rad (real part) | An element | Exactly `sig.Dim()` finite coefficients |
  | `out` | `[]T` | 1 | Room for the answer | At least `sig.Dim()` entries |

- **Result:** `error`: `nil` on success. The answer is written into `out` (`[]T`, unit 1).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `a` has the wrong length or holds NaN or infinity, or `out` is too short. Pass finite inputs of the right length and an `out` that is long enough.
  - `ErrNoValue` (`*NoValueError`): A step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(1) // The complex numbers.
  a := []float64{0.5,1}
  out := make([]float64, 2)
  err := algebras.Cos(sig, a, out)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [1.35418 -0.563421]
  ```

- **Method:** Splits the element into its real and other parts and uses the cosine and sine of the real part.

### `Cosh`

**In plain words:** Gives the hyperbolic cosine of an element.

- **Call:** `Cosh[T float32 | float64](sig *Signature, a, out []T) error`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `a` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `out` | `[]T` | 1 | Room for the answer | At least `sig.Dim()` entries |

- **Result:** `error`: `nil` on success. The answer is written into `out` (`[]T`, unit 1).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `a` has the wrong length or holds NaN or infinity, or `out` is too short. Pass finite inputs of the right length and an `out` that is long enough.
  - `ErrNoValue` (`*NoValueError`): A step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(1) // The complex numbers.
  a := []float64{0.5,1}
  out := make([]float64, 2)
  err := algebras.Cosh(sig, a, out)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [0.609259 0.438487]
  ```

- **Method:** Splits the element into its real and other parts and uses the cosh and sinh of the real part.

### `Cross7`

**In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.

- **Call:** `Cross7[T int64 | float32 | float64](u, v [7]T) ([7]T, error)`. `T` is `int64`, `float32` or `float64`. Use `int64` for exact whole-number work. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `[7]T) ([7]T` | 1 | A vector, `e1` to `e7` | Seven finite numbers |
  | `v` | `[7]T) ([7]T` | 1 | A vector, `e1` to `e7` | Seven finite numbers |

- **Result:** `[7]T`: the cross product, `e1` to `e7`. Then an `error`.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `u` or `v` holds NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): A product or sum gets too big for the type. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  u := [7]int64{1, 0, 0, 0, 0, 0, 0}
  v := [7]int64{0, 1, 0, 0, 0, 0, 0}
  out, err := algebras.Cross7(u, v)
  if err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0 0 1 0 0 0 0]
  ```

- **Method:** Takes the imaginary part of the octonion product of `(0, u)` and `(0, v)`.

### `DivLeft`

**In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.

- **Call:** `DivLeft[T float32 | float64](sig *Signature, a, b, out []T) error`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `a` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `b` | `[]T` | 1 | The divisor | Exactly `sig.Dim()` finite coefficients; it must have an inverse |
  | `out` | `[]T` | 1 | Room for the answer | At least `sig.Dim()` entries |

- **Result:** `error`: `nil` on success. The answer is written into `out` (`[]T`, unit 1).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is invalid or `out` is too short. Pass finite inputs of the right length and an `out` that is long enough.
  - `ErrNoValue` (`*NoValueError`): `b` has no inverse or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(2) // The quaternions.
  a := []float64{1,2,3,4}
  b := []float64{0,1,0,0}
  out := make([]float64, 4)
  err := algebras.DivLeft(sig, a, b, out)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [2 -1 4 -3]
  ```

- **Method:** Multiplies the inverse of `b` by `a`.

### `DivRight`

**In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.

- **Call:** `DivRight[T float32 | float64](sig *Signature, a, b, out []T) error`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `a` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `b` | `[]T` | 1 | The divisor | Exactly `sig.Dim()` finite coefficients; it must have an inverse |
  | `out` | `[]T` | 1 | Room for the answer | At least `sig.Dim()` entries |

- **Result:** `error`: `nil` on success. The answer is written into `out` (`[]T`, unit 1).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is invalid or `out` is too short. Pass finite inputs of the right length and an `out` that is long enough.
  - `ErrNoValue` (`*NoValueError`): `b` has no inverse or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(2) // The quaternions.
  a := []float64{1,2,3,4}
  b := []float64{0,1,0,0}
  out := make([]float64, 4)
  err := algebras.DivRight(sig, a, b, out)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [2 -1 -4 3]
  ```

- **Method:** Multiplies `a` by the inverse of `b`.

### `DualAcos`

**In plain words:** Gives the angle whose cosine is the number, and its slope.

- **Call:** `DualAcos[T float32 | float64](x [2]T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[2]T) ([2]T` | 1 | Dual number `[value, slope]` | Two finite numbers |

- **Result:** ``
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): The value is -1 or less, or 1 or more, or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.DualAcos([2]float64{0.5, 1})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [1.0472 -1.1547]
  ```

- **Method:** Uses the rule that the slope of arccosine is minus one over the square root of 1 minus the square.

### `DualAcosh`

**In plain words:** Gives the inverse hyperbolic cosine of a number and its slope.

- **Call:** `DualAcosh[T float32 | float64](x [2]T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[2]T) ([2]T` | 1 | Dual number `[value, slope]` | Two finite numbers |

- **Result:** ``
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): The value is 1 or less, or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.DualAcosh([2]float64{2, 1})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [1.31696 0.57735]
  ```

- **Method:** Uses the rule that the slope of arcosh is one over the square root of the square minus 1.

### `DualAsin`

**In plain words:** Gives the angle whose sine is the number, and its slope.

- **Call:** `DualAsin[T float32 | float64](x [2]T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[2]T) ([2]T` | 1 | Dual number `[value, slope]` | Two finite numbers |

- **Result:** ``
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): The value is -1 or less, or 1 or more, or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.DualAsin([2]float64{0.5, 1})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [0.523599 1.1547]
  ```

- **Method:** Uses the rule that the slope of arcsine is one over the square root of 1 minus the square.

### `DualAsinh`

**In plain words:** Gives the inverse hyperbolic sine of a number and its slope.

- **Call:** `DualAsinh[T float32 | float64](x [2]T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[2]T) ([2]T` | 1 | Dual number `[value, slope]` | Two finite numbers |

- **Result:** ``
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): A step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.DualAsinh([2]float64{0.5, 1})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [0.481212 0.894427]
  ```

- **Method:** Uses the rule that the slope of arsinh is one over the square root of 1 plus the square.

### `DualAtan`

**In plain words:** Gives the angle whose tangent is the number, and its slope.

- **Call:** `DualAtan[T float32 | float64](x [2]T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[2]T) ([2]T` | 1 | Dual number `[value, slope]` | Two finite numbers |

- **Result:** ``
- **Errors:**
  - `ErrNoValue` (`*NoValueError`): An input is NaN or infinity (`InvalidInput`), or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.DualAtan([2]float64{0.5, 1})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [0.463648 0.8]
  ```

- **Method:** Uses the rule that the slope of arctangent is one over one plus the square.

### `DualAtanh`

**In plain words:** Gives the inverse hyperbolic tangent of a number and its slope.

- **Call:** `DualAtanh[T float32 | float64](x [2]T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[2]T) ([2]T` | 1 | Dual number `[value, slope]` | Two finite numbers |

- **Result:** ``
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): The value is -1 or less, or 1 or more, or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.DualAtanh([2]float64{0.5, 1})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [0.549306 1.33333]
  ```

- **Method:** Uses the rule that the slope of artanh is one over 1 minus the square.

### `DualCos`

**In plain words:** Gives the cosine of a number and its slope.

- **Call:** `DualCos[T float32 | float64](x [2]T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[2]T) ([2]T` | rad | Dual number `[value, slope]` | Two finite numbers |

- **Result:** ``
- **Errors:**
  - `ErrNoValue` (`*NoValueError`): An input is NaN or infinity (`InvalidInput`), or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.DualCos([2]float64{0.5, 1})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [0.877583 -0.479426]
  ```

- **Method:** Uses the rule that the slope of cosine is minus sine.

### `DualCosh`

**In plain words:** Gives the hyperbolic cosine of a number and its slope.

- **Call:** `DualCosh[T float32 | float64](x [2]T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[2]T) ([2]T` | 1 | Dual number `[value, slope]` | Two finite numbers |

- **Result:** ``
- **Errors:**
  - `ErrNoValue` (`*NoValueError`): An input is NaN or infinity (`InvalidInput`), or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.DualCosh([2]float64{0.5, 1})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [1.12763 0.521095]
  ```

- **Method:** Uses the rule that the slope of cosh is sinh.

### `DualExpM1`

**In plain words:** Gives `e` to the number, minus 1, and its slope. It stays exact for numbers near 0.

- **Call:** `DualExpM1[T float32 | float64](x [2]T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[2]T) ([2]T` | 1 | Dual number `[value, slope]` | Two finite numbers |

- **Result:** ``
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): A step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.DualExpM1([2]float64{0.5, 1})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [0.648721 1.64872]
  ```

- **Method:** Uses the rule that the slope of `e^x - 1` is `e^x`.

### `DualLn1p`

**In plain words:** Gives the natural logarithm of 1 plus the number, and its slope. It stays exact for numbers near 0.

- **Call:** `DualLn1p[T float32 | float64](x [2]T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[2]T) ([2]T` | 1 | Dual number `[value, slope]` | Two finite numbers |

- **Result:** ``
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): The value is -1 or less, or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.DualLn1p([2]float64{0.5, 1})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [0.405465 0.666667]
  ```

- **Method:** Uses the rule that the slope of `ln(1+x)` is one over `1+x`.

### `DualPowf`

**In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.

- **Call:** `DualPowf[T float32 | float64](x [2]T, p T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[2]T` | 1 | Dual number `[value, slope]` | Two finite numbers; the value must be above 0 |
  | `p` | `T) ([2]T` | 1 | Dual number `[value, slope]` | Two finite numbers; the value must be above 0 |

- **Result:** ``
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): The value is 0 or less, or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.DualPowf([2]float64{2, 1}, 3)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [8 12]
  ```

- **Method:** Uses the power rule for the slope.

### `DualSin`

**In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.

- **Call:** `DualSin[T float32 | float64](x [2]T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[2]T) ([2]T` | rad | Dual number `[value, slope]` | Two finite numbers |

- **Result:** ``
- **Errors:**
  - `ErrNoValue` (`*NoValueError`): An input is NaN or infinity (`InvalidInput`), or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.DualSin([2]float64{0.5, 1})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [0.479426 0.877583]
  ```

- **Method:** Uses the rule that the slope of sine is cosine.

### `DualSinh`

**In plain words:** Gives the hyperbolic sine of a number and its slope.

- **Call:** `DualSinh[T float32 | float64](x [2]T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[2]T) ([2]T` | 1 | Dual number `[value, slope]` | Two finite numbers |

- **Result:** ``
- **Errors:**
  - `ErrNoValue` (`*NoValueError`): An input is NaN or infinity (`InvalidInput`), or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.DualSinh([2]float64{0.5, 1})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [0.521095 1.12763]
  ```

- **Method:** Uses the rule that the slope of sinh is cosh.

### `DualSqrt`

**In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.

- **Call:** `DualSqrt[T float32 | float64](x [2]T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[2]T) ([2]T` | 1 | Dual number `[value, slope]` | Two finite numbers; the value must be above 0 |

- **Result:** ``
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): The value is 0 or less, or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.DualSqrt([2]float64{4, 1})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [2 0.25]
  ```

- **Method:** Uses the rule that the slope of the square root is one over twice the root.

### `DualTan`

**In plain words:** Gives the tangent of a number and its slope.

- **Call:** `DualTan[T float32 | float64](x [2]T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[2]T) ([2]T` | rad | Dual number `[value, slope]` | Two finite numbers |

- **Result:** ``
- **Errors:**
  - `ErrNoValue` (`*NoValueError`): An input is NaN or infinity (`InvalidInput`), or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.DualTan([2]float64{0.5, 1})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [0.546302 1.29845]
  ```

- **Method:** Uses the rule that the slope of tangent is one plus tangent squared.

### `DualTanh`

**In plain words:** Gives the hyperbolic tangent of a number and its slope.

- **Call:** `DualTanh[T float32 | float64](x [2]T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `[2]T) ([2]T` | 1 | Dual number `[value, slope]` | Two finite numbers |

- **Result:** ``
- **Errors:**
  - `ErrNoValue` (`*NoValueError`): An input is NaN or infinity (`InvalidInput`), or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.DualTanh([2]float64{0.5, 1})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [0.462117 0.786448]
  ```

- **Method:** Uses the rule that the slope of tanh is one minus tanh squared.

### `Exp`

**In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.

- **Call:** `Exp[T float32 | float64](sig *Signature, a, out []T) error`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `a` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `out` | `[]T` | 1 | Room for the answer | At least `sig.Dim()` entries |

- **Result:** `error`: `nil` on success. The answer is written into `out` (`[]T`, unit 1).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input has the wrong length, or holds NaN or infinity, or `out` is too short. Pass finite inputs of the right length and an `out` that is long enough.
  - `ErrNoValue` (`*NoValueError`): A step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(1) // The complex numbers.
  a := []float64{0,1}
  out := make([]float64, 2)
  err := algebras.Exp(sig, a, out)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [0.540302 0.841471]
  ```

- **Method:** Splits the element into its real and other parts and uses the series of each part.

### `FromNullBasis`

**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

- **Call:** `FromNullBasis[T float32 | float64](p [2]T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `[2]T) ([2]T` | 1 | The light-like parts `[p0, p1]` | Two finite numbers |

- **Result:** ``
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `p` holds NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): A step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.FromNullBasis([2]float64{8, 2})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [5 3]
  ```

- **Method:** Adds and subtracts the two parts, then halves them.

### `Inverse`

**In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.

- **Call:** `Inverse[T float32 | float64](sig *Signature, a, out []T) error`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `a` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients; not zero, and the norm is not zero |
  | `out` | `[]T` | 1 | Room for the answer | At least `sig.Dim()` entries |

- **Result:** `error`: `nil` on success. The answer is written into `out` (`[]T`, unit 1).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input is invalid or `out` is too short. Pass finite inputs of the right length and an `out` that is long enough.
  - `ErrNoValue` (`*NoValueError`): `a` is zero, its norm is zero, or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(2) // The quaternions.
  a := []float64{1,2,3,4}
  out := make([]float64, 4)
  err := algebras.Inverse(sig, a, out)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [0.0333333 -0.0666667 -0.1 -0.133333]
  ```

- **Method:** Divides the conjugate by the norm.

### `IsAlternative`

**In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.

- **Call:** `IsAlternative(sig *Signature) bool`. This function has no type parameter.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |

- **Result:** `bool`: `true` or `false`. There is no error.
- **Errors:**
  - None. The function returns no error.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(4) // The sedenions.
  fmt.Println(algebras.IsAlternative(sig))
  ```

  ```text
  false
  ```

- **Method:** Checks the alternative law on the basic blocks.

### `IsAssociative`

**In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.

- **Call:** `IsAssociative(sig *Signature) bool`. This function has no type parameter.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |

- **Result:** `bool`: `true` or `false`. There is no error.
- **Errors:**
  - None. The function returns no error.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(2) // The quaternions.
  fmt.Println(algebras.IsAssociative(sig))
  ```

  ```text
  true
  ```

- **Method:** Checks every triple of basic blocks.

### `IsCommutative`

**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.

- **Call:** `IsCommutative(sig *Signature) bool`. This function has no type parameter.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |

- **Result:** `bool`: `true` or `false`. There is no error.
- **Errors:**
  - None. The function returns no error.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(2) // The quaternions.
  fmt.Println(algebras.IsCommutative(sig))
  ```

  ```text
  false
  ```

- **Method:** Checks every pair of basic blocks.

### `IsComposition`

**In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.

- **Call:** `IsComposition(sig *Signature) bool`. This function has no type parameter.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |

- **Result:** `bool`: `true` or `false`. There is no error.
- **Errors:**
  - None. The function returns no error.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(3) // The octonions.
  fmt.Println(algebras.IsComposition(sig))
  ```

  ```text
  true
  ```

- **Method:** Checks the composition law on the basic blocks.

### `IsFlexible`

**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

- **Call:** `IsFlexible(sig *Signature) bool`. This function has no type parameter.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |

- **Result:** `bool`: `true` or `false`. There is no error.
- **Errors:**
  - None. The function returns no error.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(3) // The octonions.
  fmt.Println(algebras.IsFlexible(sig))
  ```

  ```text
  true
  ```

- **Method:** Checks the flexible law on the basic blocks.

### `IsZeroDivisorPair`

**In plain words:** Tells you if two elements that are not zero have the product zero.

- **Call:** `IsZeroDivisorPair[T int64 | float32 | float64](sig *Signature, a, b []T) (bool, error)`. `T` is `int64`, `float32` or `float64`. Use `int64` for exact whole-number work. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `a` | `[]T) (bool` | 1 | Split-complex number `[z0, z1]` | Two finite numbers |
  | `b` | `[]T) (bool` | 1 | Split-complex number `[z0, z1]` | Two finite numbers |

- **Result:** `bool`: `true` when `a` and `b` are not zero and `a*b` is zero. Then an `error`.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `a` or `b` has the wrong length or holds NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): The product overflows. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  sig, _ := algebras.NewSignature([]int8{0}) // The dual numbers.
  ok, err := algebras.IsZeroDivisorPair(sig, []int64{0, 1}, []int64{0, 1})
  if err != nil {
  	panic(err)
  }
  fmt.Println(ok)
  ```

  ```text
  true
  ```

- **Method:** Tests that `a` and `b` are not zero and that `a*b` is exactly zero.

### `LeftMulMatrix`

**In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.

- **Call:** `LeftMulMatrix[T int64 | float32 | float64](sig *Signature, a, out []T) error`. `T` is `int64`, `float32` or `float64`. Use `int64` for exact whole-number work. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `a` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `out` | `[]T` | 1 | Room for the answer | At least `sig.Dim()` entries (`n*n` for a matrix) |

- **Result:** `error`: `nil` on success. The answer is written into `out` (`[]T`, unit 1). It is the matrix in row order.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `a` has the wrong length or holds NaN or infinity, or `out` is too short. Pass finite inputs of the right length and an `out` that is long enough.
  - `ErrNoValue` (`*NoValueError`): A number gets too big for the type. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(2) // The quaternions.
  a := []int64{0,1,0,0}
  out := make([]int64, 16)
  err := algebras.LeftMulMatrix(sig, a, out)
  if err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0 -1 0 0 1 0 0 0 0 0 0 -1 0 0 1 0]
  ```

- **Method:** Fills each column with the product of `a` and one basic block.

### `Ln`

**In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.

- **Call:** `Ln[T float32 | float64](sig *Signature, a, out []T) error`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `a` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients; it must have a logarithm |
  | `out` | `[]T` | 1 | Room for the answer | At least `sig.Dim()` entries |

- **Result:** `error`: `nil` on success. The answer is written into `out` (`[]T`, unit 1).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `a` has the wrong length or holds NaN or infinity, or `out` is too short. Pass finite inputs of the right length and an `out` that is long enough.
  - `ErrNoValue` (`*NoValueError`): `a` is zero, a negative real number, or outside the set where the logarithm exists, or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(1) // The complex numbers.
  a := []float64{1,1}
  out := make([]float64, 2)
  err := algebras.Ln(sig, a, out)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [0.346574 0.785398]
  ```

- **Method:** Splits the element into its real and other parts and uses the log of the size and the angle.

### `MoufangLeft`

**In plain words:** Tells you how far the left Moufang law fails for three elements. The answer is zero when the law holds.

- **Call:** `MoufangLeft[T int64 | float32 | float64](sig *Signature, x, y, z, out []T) error`. `T` is `int64`, `float32` or `float64`. Use `int64` for exact whole-number work. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `x` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `y` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `z` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `out` | `[]T` | 1 | Room for the answer | At least `sig.Dim()` entries |

- **Result:** `error`: `nil` on success. The answer is written into `out` (`[]T`, unit 1).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input has the wrong length, or holds NaN or infinity, or `out` is too short. Pass finite inputs of the right length and an `out` that is long enough.
  - `ErrNoValue` (`*NoValueError`): A number gets too big for the type, or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(4) // The sedenions.
  x := []int64{0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0}
  y := []int64{0,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0}
  z := []int64{0,0,0,0,1,0,0,0,0,0,0,0,0,0,0,1}
  out := make([]int64, 16)
  err := algebras.MoufangLeft(sig, x, y, z, out)
  if err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0 0 0 -4 0 0 0 0 0 0 0 0 0 0 0 0]
  ```

- **Method:** Computes `z*(x*(z*y)) - ((z*x)*z)*y`.

### `MoufangMiddle`

**In plain words:** Tells you how far the middle Moufang law fails for three elements. The answer is zero when the law holds.

- **Call:** `MoufangMiddle[T int64 | float32 | float64](sig *Signature, x, y, z, out []T) error`. `T` is `int64`, `float32` or `float64`. Use `int64` for exact whole-number work. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `x` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `y` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `z` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `out` | `[]T` | 1 | Room for the answer | At least `sig.Dim()` entries |

- **Result:** `error`: `nil` on success. The answer is written into `out` (`[]T`, unit 1).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input has the wrong length, or holds NaN or infinity, or `out` is too short. Pass finite inputs of the right length and an `out` that is long enough.
  - `ErrNoValue` (`*NoValueError`): A number gets too big for the type, or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(4) // The sedenions.
  x := []int64{0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0}
  y := []int64{0,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0}
  z := []int64{0,0,0,0,1,0,0,0,0,0,0,0,0,0,0,1}
  out := make([]int64, 16)
  err := algebras.MoufangMiddle(sig, x, y, z, out)
  if err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0 0 0 -2 0 0 0 0 2 0 0 0 0 0 0 0]
  ```

- **Method:** Computes `(z*x)*(y*z) - (z*(x*y))*z`.

### `MoufangRight`

**In plain words:** Tells you how far the right Moufang law fails for three elements. The answer is zero when the law holds.

- **Call:** `MoufangRight[T int64 | float32 | float64](sig *Signature, x, y, z, out []T) error`. `T` is `int64`, `float32` or `float64`. Use `int64` for exact whole-number work. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `x` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `y` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `z` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `out` | `[]T` | 1 | Room for the answer | At least `sig.Dim()` entries |

- **Result:** `error`: `nil` on success. The answer is written into `out` (`[]T`, unit 1).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input has the wrong length, or holds NaN or infinity, or `out` is too short. Pass finite inputs of the right length and an `out` that is long enough.
  - `ErrNoValue` (`*NoValueError`): A number gets too big for the type, or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(4) // The sedenions.
  x := []int64{0,1,0,0,0,0,0,0,0,0,1,0,0,0,0,0}
  y := []int64{0,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0}
  z := []int64{0,0,0,0,1,0,0,0,0,0,0,0,0,0,0,1}
  out := make([]int64, 16)
  err := algebras.MoufangRight(sig, x, y, z, out)
  if err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0]
  ```

- **Method:** Computes `x*(z*(y*z)) - ((x*z)*y)*z`.

### `Mul`

**In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.

- **Call:** `Mul[T int64 | float32 | float64](sig *Signature, a, b, out []T) error`. `T` is `int64`, `float32` or `float64`. Use `int64` for exact whole-number work. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `a` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `b` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `out` | `[]T` | 1 | Room for the answer | At least `sig.Dim()` entries |

- **Result:** `error`: `nil` on success. The answer is written into `out` (`[]T`, unit 1).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): An input has the wrong length, or holds NaN or infinity, or `out` is too short. Pass finite inputs of the right length and an `out` that is long enough.
  - `ErrNoValue` (`*NoValueError`): A number gets too big for the type, or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(2) // The quaternions.
  a := []int64{1,2,3,4}
  b := []int64{5,6,7,8}
  out := make([]int64, 4)
  err := algebras.Mul(sig, a, b, out)
  if err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [-60 12 30 24]
  ```

- **Method:** Applies the Cayley-Dickson doubling rule level by level.

### `Norm`

**In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.

- **Call:** `Norm[T int64 | float32 | float64](sig *Signature, a []T) (T, error)`. `T` is `int64`, `float32` or `float64`. Use `int64` for exact whole-number work. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `a` | `[]T) (T` | 1 | Split-complex number `[z0, z1]` | Two finite numbers |

- **Result:** `T`: the norm of `a` (unit 1), then an `error`.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `a` has the wrong length or holds NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): A square or a sum gets too big. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(2) // The quaternions.
  n, err := algebras.Norm(sig, []float64{1, 2, 3, 4})
  if err != nil {
  	panic(err)
  }
  fmt.Println(n)
  ```

  ```text
  30
  ```

- **Method:** Adds each part squared, weighted by the signature.

### `Powf`

**In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.

- **Call:** `Powf[T float32 | float64](sig *Signature, a []T, p T, out []T) error`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `a` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients; it must have a logarithm |
  | `p` | `T` | 1 | The power | Finite |
  | `out` | `[]T` | 1 | Room for the answer | At least `sig.Dim()` entries |

- **Result:** `error`: `nil` on success. The answer is written into `out` (`[]T`, unit 1).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `a` or `p` is invalid, or `out` is too short. Pass finite inputs of the right length and an `out` that is long enough.
  - `ErrNoValue` (`*NoValueError`): `ln` fails for `a`, or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(1) // The complex numbers.
  a := []float64{1, 1}
  out := make([]float64, 2)
  err := algebras.Powf(sig, a, 2, out)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [1.22465e-16 2]
  ```

- **Method:** Computes `exp(p * ln(a))`.

### `RightMulMatrix`

**In plain words:** Gives the matrix that multiplies by `a` on the right.

- **Call:** `RightMulMatrix[T int64 | float32 | float64](sig *Signature, a, out []T) error`. `T` is `int64`, `float32` or `float64`. Use `int64` for exact whole-number work. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `a` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `out` | `[]T` | 1 | Room for the answer | At least `sig.Dim()` entries (`n*n` for a matrix) |

- **Result:** `error`: `nil` on success. The answer is written into `out` (`[]T`, unit 1). It is the matrix in row order.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `a` has the wrong length or holds NaN or infinity, or `out` is too short. Pass finite inputs of the right length and an `out` that is long enough.
  - `ErrNoValue` (`*NoValueError`): A number gets too big for the type. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(2) // The quaternions.
  a := []int64{0,1,0,0}
  out := make([]int64, 16)
  err := algebras.RightMulMatrix(sig, a, out)
  if err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [0 -1 0 0 1 0 0 0 0 0 0 1 0 0 -1 0]
  ```

- **Method:** Fills each column with the product of one basic block and `a`.

### `Sin`

**In plain words:** Gives the sine of an element. The real part is an angle in radians.

- **Call:** `Sin[T float32 | float64](sig *Signature, a, out []T) error`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `a` | `[]T` | rad (real part) | An element | Exactly `sig.Dim()` finite coefficients |
  | `out` | `[]T` | 1 | Room for the answer | At least `sig.Dim()` entries |

- **Result:** `error`: `nil` on success. The answer is written into `out` (`[]T`, unit 1).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `a` has the wrong length or holds NaN or infinity, or `out` is too short. Pass finite inputs of the right length and an `out` that is long enough.
  - `ErrNoValue` (`*NoValueError`): A step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(1) // The complex numbers.
  a := []float64{0.5,1}
  out := make([]float64, 2)
  err := algebras.Sin(sig, a, out)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [0.739792 1.03134]
  ```

- **Method:** Splits the element into its real and other parts and uses the sine and cosine of the real part.

### `Sinh`

**In plain words:** Gives the hyperbolic sine of an element.

- **Call:** `Sinh[T float32 | float64](sig *Signature, a, out []T) error`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `a` | `[]T` | 1 | An element | Exactly `sig.Dim()` finite coefficients |
  | `out` | `[]T` | 1 | Room for the answer | At least `sig.Dim()` entries |

- **Result:** `error`: `nil` on success. The answer is written into `out` (`[]T`, unit 1).
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `a` has the wrong length or holds NaN or infinity, or `out` is too short. Pass finite inputs of the right length and an `out` that is long enough.
  - `ErrNoValue` (`*NoValueError`): A step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(1) // The complex numbers.
  a := []float64{0.5,1}
  out := make([]float64, 2)
  err := algebras.Sinh(sig, a, out)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [0.281549 0.948865]
  ```

- **Method:** Splits the element into its real and other parts and uses the sinh and cosh of the real part.

### `SplitCos`

**In plain words:** Gives the cosine of a split-complex number. The parts are angles in radians.

- **Call:** `SplitCos[T float32 | float64](z [2]T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `[2]T) ([2]T` | rad | Split-complex number `[z0, z1]` | Two finite numbers |

- **Result:** ``
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `z` holds NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): A step overflows. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.SplitCos([2]float64{0.5, 0.25})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [0.850301 -0.118612]
  ```

- **Method:** Computes `[cos(z0)cos(z1), -sin(z0)sin(z1)]`.

### `SplitFromPolar`

**In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.

- **Call:** `SplitFromPolar[T float32 | float64](rho, phi T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `T) ([2]T` | 1 | Radius | Finite, 0 or more |
  | `phi` | `T) ([2]T` | 1 | Rapidity (a boost size) | Finite |

- **Result:** `[2]T`: `[rho*cosh(phi), rho*sinh(phi)]`. Then an `error`.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `rho` is negative, or `rho` or `phi` is NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): `phi` is so large that the result overflows. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.SplitFromPolar(4.0, 0.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [4.5105 2.08438]
  ```

- **Method:** Multiplies the radius by the hyperbolic cosine and sine of the rapidity.

### `SplitPolar`

**In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.

- **Call:** `SplitPolar[T float32 | float64](z [2]T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `[2]T) ([2]T` | 1 | Split-complex number `[z0, z1]` | Two finite numbers; `z0` must be above `|z1|` |

- **Result:** `[2]T`: `[rho, phi]`. `rho` is the radius (same unit as `z`). `phi` is the rapidity (no unit; not an ordinary angle). Then an `error`.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `z` holds NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): `z0 <= |z1|`, or a step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.SplitPolar([2]float64{5, 3})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [4 0.693147]
  ```

- **Method:** `rho` is the square root of `z0^2 - z1^2`, and `phi` is the inverse hyperbolic tangent of `z1 / z0`.

### `SplitQuaternionFromMatrix`

**In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.

- **Call:** `SplitQuaternionFromMatrix[T float32 | float64](m [4]T) ([4]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `[4]T) ([4]T` | 1 | The matrix, in row order | Four finite numbers |

- **Result:** `[4]T`: the four parts of the split quaternion. Then an `error`.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `m` holds NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): A step gives no finite number. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.SplitQuaternionFromMatrix([4]float64{5, 3, 2, 4})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [4.5 0.5 2.5 0.5]
  ```

- **Method:** Adds and subtracts matrix cells and halves them.

### `SplitQuaternionKind`

**In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.

- **Call:** `SplitQuaternionKind[T int64 | float32 | float64](q [4]T) (int8, error)`. `T` is `int64`, `float32` or `float64`. Use `int64` for exact whole-number work. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `[4]T) (int8` | 1 | The split quaternion `[q0, q1, q2, q3]` | Four finite numbers |

- **Result:** `int8`: 1 (elliptic), 0 (parabolic, also for a zero vector part) or -1 (hyperbolic). Then an `error`.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `q` holds NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): A square or a subtraction gets too big for the type. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  kind, err := algebras.SplitQuaternionKind([4]int64{0, 3, 1, 1})
  if err != nil {
  	panic(err)
  }
  fmt.Println(kind)
  ```

  ```text
  1
  ```

- **Method:** Takes the sign of `q1^2 - q2^2 - q3^2`.

### `SplitQuaternionToMatrix`

**In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.

- **Call:** `SplitQuaternionToMatrix[T int64 | float32 | float64](q [4]T) ([4]T, error)`. `T` is `int64`, `float32` or `float64`. Use `int64` for exact whole-number work. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `[4]T) ([4]T` | 1 | The split quaternion `[q0, q1, q2, q3]` | Four finite numbers |

- **Result:** `[4]T`: the 2 by 2 matrix in row order. Then an `error`.
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `q` holds NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): A sum or difference gets too big for the type. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.SplitQuaternionToMatrix([4]int64{1, 2, 3, 4})
  if err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [5 5 1 -3]
  ```

- **Method:** Puts sums and differences of the four parts in the matrix cells.

### `SplitSin`

**In plain words:** Gives the sine of a split-complex number. The parts are angles in radians.

- **Call:** `SplitSin[T float32 | float64](z [2]T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `[2]T) ([2]T` | rad | Split-complex number `[z0, z1]` | Two finite numbers |

- **Result:** ``
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `z` holds NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): A step overflows. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.SplitSin([2]float64{0.5, 0.25})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [0.464521 0.217117]
  ```

- **Method:** Computes `[sin(z0)cos(z1), cos(z0)sin(z1)]`.

### `SplitSqrt`

**In plain words:** Gives the square root of a split-complex number.

- **Call:** `SplitSqrt[T float32 | float64](z [2]T) ([2]T, error)`. `T` is `float32` or `float64`. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `[2]T) ([2]T` | 1 | Split-complex number `[z0, z1]` | Two finite numbers; `z0` must be above `|z1|` |

- **Result:** ``
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `z` holds NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): `z0 < |z1|`, or a step overflows. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.SplitSqrt([2]float64{5, 3})
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", out)
  ```

  ```text
  [2.12132 0.707107]
  ```

- **Method:** Takes the root of each light-like part and converts back.

### `ToNullBasis`

**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

- **Call:** `ToNullBasis[T int64 | float32 | float64](z [2]T) ([2]T, error)`. `T` is `int64`, `float32` or `float64`. Use `int64` for exact whole-number work. With `float32`, every result is rounded to `float32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `z` | `[2]T) ([2]T` | 1 | Split-complex number `[z0, z1]` | Two finite numbers |

- **Result:** ``
- **Errors:**
  - `ErrInvalidInput` (`*InvalidInputError`): `z` holds NaN or infinity. Pass finite inputs of the right length.
  - `ErrNoValue` (`*NoValueError`): A sum gets too big for the type. Use smaller values, or an input that has a result.
- **Example:**

  ```go
  out, err := algebras.ToNullBasis([2]int64{5, 3})
  if err != nil {
  	panic(err)
  }
  fmt.Println(out)
  ```

  ```text
  [8 2]
  ```

- **Method:** Adds and subtracts the two parts.

### `TwoTermZeroDivisors`

**In plain words:** Lists the pairs of two-term elements whose product is zero in an algebra.

- **Call:** `TwoTermZeroDivisors(sig *Signature, out [][6]int8) int`. This function has no type parameter.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sig` | `*Signature` | 1 | The algebra | Up to 6 doublings; `sig.Dim()` is 1 to 64 |
  | `out` | `[][6]int8` | 1 | Room for the list of results | Any length, also `nil`; the function writes as many rows as fit |

- **Result:** `int`: the number of pairs found. The function writes the first `len(out)` pairs into `out`. Each row is `[i, j, s, k, l, t]`: block numbers and signs of `(e_i + s*e_j)(e_k + t*e_l) = 0`.
- **Errors:**
  - None. The function returns no error.
- **Example:**

  ```go
  sig, _ := algebras.SignatureStandard(4) // The sedenions.
  found := make([][6]int8, 2)
  total := algebras.TwoTermZeroDivisors(sig, found)
  fmt.Println(total, found)
  ```

  ```text
  336 [[1 10 1 4 15 -1] [1 10 1 5 14 1]]
  ```

- **Method:** Tests each pair `(e_i + s*e_j)(e_k + t*e_l)` for the product zero, with the signs `s` and `t` equal to +1 or -1.

## Errors

A function that can fail returns an `error` as its last result. There are two kinds:

- `ErrInvalidInput` and `*InvalidInputError`: an argument is not valid. Invalid lengths, an output slice that is too small and inputs that are not finite are invalid input. The fields are `Name` (the argument) and `Reason`.
- `ErrNoValue` and `*NoValueError`: the arithmetic or the mathematics gives no result. Integer overflow, results that are not finite and missing mathematical results give no value. The field is `Reason`.

Use `errors.Is(err, algebras.ErrInvalidInput)` or `errors.Is(err, algebras.ErrNoValue)` to find the kind. Use `errors.As` with a `*algebras.InvalidInputError` or a `*algebras.NoValueError` to read the fields. Inputs are checked in argument order. Do not use the output after an error. The error texts are `invalid input <name>: <reason>` and `no value: <reason>`.

## Number types

- `int64`, `float32` and `float64` are the coefficient types. The functions that divide or use elementary functions take `float32` and `float64` only. The declaration in the section of each function shows its types.
- `int64` calculations are checked. An overflow gives `ErrNoValue`. There is no big-number type.
- `Signature` is the algebra: up to six gammas in {-1, 0, 1}, dimension at most 64. The zero value `new(algebras.Signature)` is the real algebra.
- `NewSignature([]int8)` and `SignatureStandard(levels int)` make a `Signature`. Both return `(*Signature, error)`. The methods `Gammas`, `Levels` and `Dim` read it.
- `SignatureStandard(0)` to `SignatureStandard(6)` give the real numbers, the complex numbers, the quaternions, the octonions, the sedenions and the two next doublings. `NewSignature([]int8{1})` gives the split-complex numbers, `NewSignature([]int8{0})` the dual numbers and `NewSignature([]int8{-1, 1})` the split quaternions.
- `Scalar[T]` and `Arithmetic[T]` do checked `int64`, `float32` and `float64` coefficient arithmetic. `FloatArithmetic[T]` does `float32` and `float64` elementary arithmetic.

## Accuracy

The Go tests replay the test rows of the Rust crate. These rows come from an independent oracle that uses exact fractions and 60-digit arithmetic. Integer results are exactly equal. Float results are within the bound of each row. The worst error reported for the Rust crate with `float64` is 1.898 in units of `epsilon * scale`. The Go package passes the same row bounds. The [validation report](https://github.com/ricemath/ricemath-algebras/blob/main/docs/validation-report.json) covers all 55 functions.

The Go package uses the `math` package of the standard library, and the Rust crate uses `libm`. For this reason the Go results can differ in the last bits from the Rust results for functions such as `Exp` and `Sin`. `float32` results are rounded back to `float32`.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-algebras/blob/main/CHANGELOG.md).

- **Unreleased:** plain-language pages for the library and for every function, with a section for each Go function (this page).
- **0.1.1 (first Go release, not tagged yet):** all 55 functions, the types `Signature`, `Scalar`, `FloatArithmetic`, `InvalidInputError` and `NoValueError`, and checked examples. The Go changelog is in [go/CHANGELOG.md](https://github.com/ricemath/ricemath-algebras/blob/main/go/CHANGELOG.md).

The version of the module is the version of the Rust crate. The git tag has the form `go/vX.Y.Z`, for example `go/v0.1.1`. Version 0 makes no promise of stability.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-algebras/issues). The reference of the package is at https://pkg.go.dev/ricemath.com/algebras.

## Technical notes

This part is for maintainers.

- The package is a port of the Rust crate `ricemath-algebras`. The behavior comes from that crate. The longer description of the port, with the tables of units, is in [docs/go.md](https://github.com/ricemath/ricemath-algebras/blob/main/docs/go.md).
- The Go tests replay the generated test rows of the Rust tests: integer rows compare exactly, float rows compare with the bound of each row.
- The examples of this page are checked by `go/docs_test.go`. A test extracts each Example block, runs it with the package from this checkout and compares its output with the block after it. The first quick start program is also compared with the first marked example of `go/example_test.go`.
- Run the document checks from the folder `go/`: `go test -race -run 'Example|Docs' -v ./...`.
- `tools/gate.sh` runs the Go build, vet, format, lint and test steps, and a cross build for linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x. A full gate ends with `GATE GREEN`.
- `go/go.sum` must not exist and `go/go.mod` has no `require` line.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

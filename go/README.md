# algebras

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/algebras.svg)](https://pkg.go.dev/ricemath.com/algebras)

Package `algebras` calculates in Cayley-Dickson algebras: the real numbers, the complex numbers, the quaternions, the octonions and the sedenions, and their split and degenerate forms. It is a port of the Rust crate `ricemath-algebras` of the repository https://github.com/ricemath/ricemath-algebras.

## Install

```sh
go get ricemath.com/algebras@latest
```

The module needs Go 1.24 or later. It is pure Go and uses the standard library only. It needs no cgo and no other module. See [INSTALL.md](INSTALL.md).

## Example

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

## Functions

The package has 55 free functions. Each one has the same name as the Rust function, in Go case.

| Go function | Rust function | Units |
|---|---|---|
| `Associator` | `associator` | 1 |
| `BasisProduct` | `basis_product` | 1 |
| `Commutator` | `commutator` | 1 |
| `Conj` | `conj` | 1 |
| `Cos` | `cos` | input angles rad; output 1 |
| `Cosh` | `cosh` | 1 |
| `Cross7` | `cross7` | 1 |
| `DivLeft` | `div_left` | 1 |
| `DivRight` | `div_right` | 1 |
| `DualAcos` | `dual_acos` | input 1; circular result rad |
| `DualAcosh` | `dual_acosh` | 1 |
| `DualAsin` | `dual_asin` | input 1; circular result rad |
| `DualAsinh` | `dual_asinh` | 1 |
| `DualAtan` | `dual_atan` | input 1; circular result rad |
| `DualAtanh` | `dual_atanh` | 1 |
| `DualCos` | `dual_cos` | input angles rad; output 1 |
| `DualCosh` | `dual_cosh` | 1 |
| `DualExpM1` | `dual_exp_m1` | 1 |
| `DualLn1p` | `dual_ln_1p` | 1 |
| `DualPowf` | `dual_powf` | 1 |
| `DualSin` | `dual_sin` | input angles rad; output 1 |
| `DualSinh` | `dual_sinh` | 1 |
| `DualSqrt` | `dual_sqrt` | 1 |
| `DualTan` | `dual_tan` | input angles rad; output 1 |
| `DualTanh` | `dual_tanh` | 1 |
| `Exp` | `exp` | 1 |
| `FromNullBasis` | `from_null_basis` | 1 |
| `Inverse` | `inverse` | 1 |
| `IsAlternative` | `is_alternative` | 1 |
| `IsAssociative` | `is_associative` | 1 |
| `IsCommutative` | `is_commutative` | 1 |
| `IsComposition` | `is_composition` | 1 |
| `IsFlexible` | `is_flexible` | 1 |
| `IsZeroDivisorPair` | `is_zero_divisor_pair` | 1 |
| `LeftMulMatrix` | `left_mul_matrix` | 1 |
| `Ln` | `ln` | 1 |
| `MoufangLeft` | `moufang_left` | 1 |
| `MoufangMiddle` | `moufang_middle` | 1 |
| `MoufangRight` | `moufang_right` | 1 |
| `Mul` | `mul` | 1 |
| `Norm` | `norm` | 1 |
| `Powf` | `powf` | 1 |
| `RightMulMatrix` | `right_mul_matrix` | 1 |
| `Sin` | `sin` | input angles rad; output 1 |
| `Sinh` | `sinh` | 1 |
| `SplitCos` | `split_cos` | input angles rad; output 1 |
| `SplitFromPolar` | `split_from_polar` | 1 |
| `SplitPolar` | `split_polar` | 1 |
| `SplitQuaternionFromMatrix` | `split_quaternion_from_matrix` | 1 |
| `SplitQuaternionKind` | `split_quaternion_kind` | 1 |
| `SplitQuaternionToMatrix` | `split_quaternion_to_matrix` | 1 |
| `SplitSin` | `split_sin` | input angles rad; output 1 |
| `SplitSqrt` | `split_sqrt` | 1 |
| `ToNullBasis` | `to_null_basis` | 1 |
| `TwoTermZeroDivisors` | `two_term_zero_divisors` | 1 |

These types and errors support the functions:

| Go name | Meaning |
|---|---|
| `Signature` | The algebra: up to six gammas in {-1, 0, 1}, dimension at most 64 |
| `NewSignature`, `SignatureStandard` | Make a `Signature`; both return `(*Signature, error)` |
| `Scalar[T]`, `Arithmetic[T]` | Checked `int64`, `float32` and `float64` coefficient arithmetic |
| `FloatArithmetic[T]` | `float32` and `float64` elementary arithmetic |
| `InvalidInputError`, `ErrInvalidInput` | An argument is not valid |
| `NoValueError`, `ErrNoValue` | The arithmetic or the mathematics gives no result |

## Errors

A function that can fail returns an `error`. Use `errors.Is(err, algebras.ErrInvalidInput)` or `errors.Is(err, algebras.ErrNoValue)` to find the kind. Use `errors.As` with a `*algebras.InvalidInputError` or a `*algebras.NoValueError` to read the fields. Invalid lengths, too small an output slice and nonfinite inputs are invalid input. Integer overflow, nonfinite results and missing mathematical results give no value. Do not use the output after an error.

## Accuracy

The Go tests replay the generated fixture rows of the Rust tests. Integer results compare exactly. Float results compare with the bound of each row. The Go package uses the `math` package of the standard library, and the Rust crate uses `libm`. For this reason the package does not promise bitwise equality with Rust for transcendental results. Float32 results are rounded back to float32.

## Versions

The version of the module is the version of the Rust crate. The git tag has the form `go/vX.Y.Z`, for example `go/v0.1.1`. Version 0 makes no promise of stability. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/algebras
- https://github.com/ricemath/ricemath-algebras/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).

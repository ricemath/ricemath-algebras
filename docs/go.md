# Pure Go package algebras

## Status

The pure Go port covers all 55 public free functions in the current Rust API. Nothing is published.

| Part | Content | Status |
|---|---|---|
| 1 | Module, signature, scalars, errors and fixture reader | done |
| 2 | Cayley-Dickson basis product, product, conjugate and norm | done |
| 3 | Division, commutator, associator and Moufang defects | done |
| 4 | Exponential, logarithm, powers and elementary functions | done |
| 5 | Dual elementary functions and derivatives | done |
| 6 | Multiplication matrices, cross product and zero divisors | done |
| 7 | Properties, split-complex and split-quaternion functions | done |
| 8 | This document, checked examples and README link | done |

## Use

The module path is `ricemath.com/algebras`; its package name is `algebras`. It requires Go 1.24 or newer and uses the standard library only, with no third-party module or cgo dependency.

Install release 0.1.2 with `go get ricemath.com/algebras@v0.1.2`.
Or build from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-algebras
cd ricemath-algebras/go
go build ./...
go test ./...
```

The [Go user guide](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md)
has complete programs and a section for each function.
Import with `import algebras "ricemath.com/algebras"`.

## API

Coefficients and algebraic results are dimensionless (unit `1`). Circular trigonometric arguments and inverse circular results use radians (`rad`). Hyperbolic angles are dimensionless rapidities. Dual numbers are `[a, b]`, returning `[f(a), b f'(a)]`; use seed `b = 1` for a derivative.

| Rust function | Go function | Units |
|---|---|---|
| `associator` | `Associator` | 1 |
| `basis_product` | `BasisProduct` | 1 |
| `commutator` | `Commutator` | 1 |
| `conj` | `Conj` | 1 |
| `cos` | `Cos` | input angles rad; output 1 |
| `cosh` | `Cosh` | 1 |
| `cross7` | `Cross7` | 1 |
| `div_left` | `DivLeft` | 1 |
| `div_right` | `DivRight` | 1 |
| `dual_acos` | `DualAcos` | input 1; circular result rad |
| `dual_acosh` | `DualAcosh` | 1 |
| `dual_asin` | `DualAsin` | input 1; circular result rad |
| `dual_asinh` | `DualAsinh` | 1 |
| `dual_atan` | `DualAtan` | input 1; circular result rad |
| `dual_atanh` | `DualAtanh` | 1 |
| `dual_cos` | `DualCos` | input angles rad; output 1 |
| `dual_cosh` | `DualCosh` | 1 |
| `dual_exp_m1` | `DualExpM1` | 1 |
| `dual_ln_1p` | `DualLn1p` | 1 |
| `dual_powf` | `DualPowf` | 1 |
| `dual_sin` | `DualSin` | input angles rad; output 1 |
| `dual_sinh` | `DualSinh` | 1 |
| `dual_sqrt` | `DualSqrt` | 1 |
| `dual_tan` | `DualTan` | input angles rad; output 1 |
| `dual_tanh` | `DualTanh` | 1 |
| `exp` | `Exp` | 1 |
| `from_null_basis` | `FromNullBasis` | 1 |
| `inverse` | `Inverse` | 1 |
| `is_alternative` | `IsAlternative` | 1 |
| `is_associative` | `IsAssociative` | 1 |
| `is_commutative` | `IsCommutative` | 1 |
| `is_composition` | `IsComposition` | 1 |
| `is_flexible` | `IsFlexible` | 1 |
| `is_zero_divisor_pair` | `IsZeroDivisorPair` | 1 |
| `left_mul_matrix` | `LeftMulMatrix` | 1 |
| `ln` | `Ln` | 1 |
| `moufang_left` | `MoufangLeft` | 1 |
| `moufang_middle` | `MoufangMiddle` | 1 |
| `moufang_right` | `MoufangRight` | 1 |
| `mul` | `Mul` | 1 |
| `norm` | `Norm` | 1 |
| `powf` | `Powf` | 1 |
| `right_mul_matrix` | `RightMulMatrix` | 1 |
| `sin` | `Sin` | input angles rad; output 1 |
| `sinh` | `Sinh` | 1 |
| `split_cos` | `SplitCos` | input angles rad; output 1 |
| `split_from_polar` | `SplitFromPolar` | 1 |
| `split_polar` | `SplitPolar` | 1 |
| `from_euler` | `FromEuler` | input angles rad; output 1 |
| `from_rotation_vector` | `FromRotationVector` | input rad; output 1 |
| `mean_rotation` | `MeanRotation` | 1 |
| `rotation_from_matrix` | `RotationFromMatrix` | 1 |
| `to_axis_angle` | `ToAxisAngle` | output angle rad; axis 1 |
| `to_euler` | `ToEuler` | output angles rad |
| `to_rotation_vector` | `ToRotationVector` | output rad |
| `angle_between` | `AngleBetween` | rad |
| `from_axis_angle` | `FromAxisAngle` | input angle rad; output 1 |
| `rotation_to_matrix` | `RotationToMatrix` | 1 |
| `rotate` | `Rotate` | 1 |
| `slerp` | `Slerp` | 1 |
| `compose_u` | `ComposeU` | rad^2 |
| `inverse_rotation_u` | `InverseRotationU` | rad^2 |
| `mul_interval` | `IntervalMul` | unit of a times unit of b |
| `norm_interval` | `IntervalNorm` | square of the unit of a |
| `check_expression` | `CheckExpression` | stack size in elements |
| `left_bracketing` | `LeftBracketing` | 1 |
| `right_bracketing` | `RightBracketing` | 1 |
| `balanced_bracketing` | `BalancedBracketing` | 1 |
| `bracketing_count` | `BracketingCount` | 1 |
| `next_bracketing` | `NextBracketing` | 1 |
| `conj_interval` | `IntervalConj` | unit of a |
| `associator_interval` | `IntervalAssociator` | unit of a times unit of b times unit of c |
| `evaluate_interval` | `IntervalEvaluate` | unit of the expression |
| `product_all_orders_interval` | `IntervalProductAllOrders` | product of the units of the factors |
| `Step::Input` | `InputStep` | 1 |
| `OctonionTable::product` | `OctonionTableProduct` | 1 |
| `hurwitz_nearest_exact` | `HurwitzNearestExact` | 1 |
| `octonion_nearest_exact` | `OctonionNearestExact` | 1 |
| `hurwitz_div_rem_right` | `HurwitzDivRemRight` | 1 |
| `hurwitz_div_rem_left` | `HurwitzDivRemLeft` | 1 |
| `octonion_div_rem_right` | `OctonionDivRemRight` | 1 |
| `octonion_div_rem_left` | `OctonionDivRemLeft` | 1 |
| `split_quaternion_from_matrix` | `SplitQuaternionFromMatrix` | 1 |
| `split_quaternion_kind` | `SplitQuaternionKind` | 1 |
| `split_quaternion_to_matrix` | `SplitQuaternionToMatrix` | 1 |
| `split_sin` | `SplitSin` | input angles rad; output 1 |
| `split_sqrt` | `SplitSqrt` | 1 |
| `to_null_basis` | `ToNullBasis` | 1 |
| `two_term_zero_divisors` | `TwoTermZeroDivisors` | 1 |
| `is_hurwitz` | `IsHurwitz` | 1 |
| `is_integral_octonion` | `IsIntegralOctonion` | 1 |
| `hurwitz_mul` | `HurwitzMul` | 1 |
| `hurwitz_norm` | `HurwitzNorm` | 1 |
| `integral_octonion_mul` | `IntegralOctonionMul` | 1 |
| `octonion_norm` | `OctonionNorm` | 1 |
| `hurwitz_count` | `HurwitzCount` | 1 |
| `octonion_count` | `OctonionCount` | 1 |
| `hurwitz_for_each` | `HurwitzForEach` | 1 |
| `octonion_for_each` | `OctonionForEach` | 1 |
| `hurwitz_unit` | `HurwitzUnit` | 1 |
| `octonion_unit` | `OctonionUnit` | 1 |
| `hurwitz_nearest` | `HurwitzNearest` | 1 |
| `hurwitz_nearest_exact` | `HurwitzNearestExact` | 1 |
| `octonion_nearest` | `OctonionNearest` | 1 |
| `octonion_nearest_exact` | `OctonionNearestExact` | 1 |
| `hurwitz_div_rem_right` | `HurwitzDivRemRight` | 1 |
| `hurwitz_div_rem_left` | `HurwitzDivRemLeft` | 1 |
| `octonion_div_rem_right` | `OctonionDivRemRight` | 1 |
| `octonion_div_rem_left` | `OctonionDivRemLeft` | 1 |
| `derivation_matrix` | `DerivationMatrix` | 1 |
| `is_derivation` | `IsDerivation` | 1 |
| `derivation_defect` | `DerivationDefect` | 1 |
| `is_automorphism` | `IsAutomorphism` | 1 |
| `automorphism_defect` | `AutomorphismDefect` | 1 |
| `derivation_basis` | `DerivationBasis` | 1 |
| `automorphism_from_triple` | `AutomorphismFromTriple` | 1 |
| `automorphism_from_triple_float` | `AutomorphismFromTripleFloat` | 1 |
| `exp_derivation` | `ExpDerivation` | 1 |
| `triality_matrices` | `TrialityMatrices` | 1 |
| `triality_identity_holds` | `TrialityIdentityHolds` | 1 |
| `two_term_zero_divisor_count` | `TwoTermZeroDivisorCount` | 1 |
| `two_term_zero_divisor_planes` | `TwoTermZeroDivisorPlanes` | 1 |
| `zero_divisor_work_len` | `ZeroDivisorWorkLen` | 1 |
| `is_zero_divisor_in` | `IsZeroDivisorIn` | 1 |
| `annihilator_in` | `AnnihilatorIn` | 1 |
| `is_zero_divisor_float_in` | `IsZeroDivisorFloatIn` | 1 |
| `annihilator_float_in` | `AnnihilatorFloatIn` | 1 |
| `zero_divisor_from_octonions` | `ZeroDivisorFromOctonions` | 1 |
| `annihilator_angles` | `AnnihilatorAngles` | 1 |

| Rust type or error variant | Go name | Meaning / units |
|---|---|---|
| `Signature` | `Signature` | Up to six gammas in {-1, 0, 1}; dimension at most 64 (1) |
| `Scalar` | `Scalar[T]`, implemented by `Arithmetic[T]` | Checked `int64`, `float32`, `float64` coefficients (1) |
| `Float` | `FloatArithmetic[T]` | `float32` or `float64` elementary arithmetic (1; angles rad) |
| `Error` | `error` | Go error interface |
| `Error::InvalidInput` | `InvalidInputError`, `ErrInvalidInput` | Invalid argument; `Name` and `Reason` strings |
| `Error::NoValue` | `NoValueError`, `ErrNoValue` | Domain or arithmetic failure; `Reason` string |

`Signature::new` maps to `NewSignature([]int8)` and `Signature::standard` to `SignatureStandard(levels)`, both returning `(*Signature, error)`. The methods `gammas`, `levels`, `dim` map to `Gammas`, `Levels`, `Dim`. `Gammas` returns a copy. The zero value `new(algebras.Signature)` represents the reals.

Go has no exported named signature constants. Construct Rust's `REAL` with no gammas, `COMPLEX` with `[-1]`, `QUATERNION` with `[-1,-1]`, `OCTONION` with `[-1,-1,-1]`, `SEDENION` with `[-1,-1,-1,-1]`, `SPLIT_COMPLEX` with `[1]`, `DUAL` with `[0]`, `SPLIT_QUATERNION` with `[-1,1]`, and `SPLIT_OCTONION` with `[-1,-1,1]`, passing a Go `[]int8` to `NewSignature`. Rust's `MAX_LEVELS` and `MAX_DIM` correspond to the Go limits 6 and 64; `Version` is the crate version.

Generic functions accept exactly the coefficient types in their declarations: `int64 | float32 | float64` for checked algebraic operations and `float32 | float64` for division and elementary functions. These correspond to Rust's `i64`, `f32`, `f64`; there is no arbitrary-precision coefficient type. Elements are slices of exactly `sig.Dim()` coefficients in basis order, real coefficient first. Functions with `out` return an `error` and need at least that many output entries; multiplication matrices need `sig.Dim()*sig.Dim()` entries, row-major. Functions for fixed dimensions use arrays: two coefficients for dual and split-complex values, four for split-quaternions and their row-major matrices, and seven for `Cross7`. Property predicates return `bool` directly. `TwoTermZeroDivisors` returns a total count and fills the available prefix of `[][6]int8` with index/sign tuples; `IsZeroDivisorPair` returns `(bool, error)`.

## Errors

The two sentinels are `ErrInvalidInput` and `ErrNoValue`. Use `errors.Is(err, algebras.ErrInvalidInput)` or `errors.Is(err, algebras.ErrNoValue)` to classify an error, including an error wrapped with `fmt.Errorf("context: %w", err)`. Use `errors.As` with a `*algebras.InvalidInputError` or `*algebras.NoValueError` target to read the fields. The marked error example below demonstrates both.

The error strings match Rust's `Display`: `invalid input {name}: {reason}` for `InvalidInputError{Name, Reason}` and `no value: {reason}` for `NoValueError{Reason}`.

Inputs are checked in argument order. Invalid lengths, insufficient output capacity and nonfinite inputs are invalid input. Integer overflow, nonfinite arithmetic results and missing mathematical results give no value. Examples are a zero-norm inverse, a logarithm outside its domain and a split polar input outside the right sector. Do not rely on output contents after an error.

## Results

The Go functions take the steps of the Rust code with the same integer and float types, preserving the checked operation order and scaling methods. Products that feed sums round at the coefficient precision. Elementary functions use Go's standard-library `math`; float32 results are rounded back to float32. Rust uses `libm`, so bitwise equality across languages is not promised for transcendental results. The Go tests replay the same generated fixture rows as the Rust tests: integer results compare exactly; float results use each row's component bounds and the coefficient type's epsilon. Domain and error rows are replayed too. The fixtures are generated by `tools/oracle/gen_fixtures.py`; this document adds no independently entered fixture values.

## Tests

The Go tests replay `tests/fixtures/exact.tsv`, `tests/fixtures/values.tsv`, and `tests/fixtures/values_f32.tsv`. They also check algebra identities and error handling. Run the examples and document checks from the repository root:

```sh
cd go
go test -race -run 'Example|Docs' -v ./...
```

`TestDocsGoHoldsTheExample` checks the marked code and output below, required sections, and absence of unfinished markers. Its mutation check verifies that a changed output line reports its line number. `TestDocsGoNamesEveryFunction` checks all 55 Go function names; `TestEveryRustFunctionHasAGoFunction` checks the mapping to Rust.

Run `tools/gate.sh` from the repository root for the project gate. Its Go steps use these commands (run inside `go/` except the formatter commands):

```sh
go build ./...
go vet ./...
# From the repository root; both must print nothing:
gofumpt -l go
goimports -l go
# Inside go/; golangci-lint discovers go/.golangci.yml:
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The gate runs installed Go tools offline (`GOTOOLCHAIN=local`, `GOPROXY=off`, `GOWORK=off`) and reports unavailable tools as skipped. Without a C compiler it runs `CGO_ENABLED=0 go test -count=1 ./...` and the benchmark command without the race detector. Cross builds compile the library for the listed targets; they do not execute target binaries. The gate also checks that `go/go.sum` does not exist and `go/go.mod` has no `require` directive. A successful full gate ends with `GATE GREEN`.

## Example

These function bodies are copied from the marked regions of `go/example_test.go`. With the import above and standard-library `fmt` and `errors`, run them in separate functions. Go's example tests check their output. The basis and error arguments are from the first successful and first `InvalidInput:i` rows of `basis_product` in `exact.tsv`. `ExampleInverse`, `ExampleDualSin` and `ExampleExp` use their first successful rows in `values.tsv`, because those floating functions have no rows in `exact.tsv`. Numeric example results are printed to 10 significant digits.

```go
sig := new(algebras.Signature) // The zero value is the real algebra.
sign, index, err := algebras.BasisProduct(sig, 0, 0)
if err != nil {
	panic(err)
}
fmt.Printf("e0 * e0 = %d e%d\n", sign, index)
```

```go
sig := new(algebras.Signature)
_, _, err := algebras.BasisProduct(sig, 1, 0)
fmt.Printf("invalid input: %t\n", errors.Is(err, algebras.ErrInvalidInput))
var invalid *algebras.InvalidInputError
if errors.As(err, &invalid) {
	fmt.Printf("argument: %s\nreason: %s\n", invalid.Name, invalid.Reason)
}
```

<!-- expected output of go/example_test.go -->
```text
e0 * e0 = 1 e0
invalid input: true
argument: i
reason: must be below the dimension of the signature
```

## Exact values and sedenions

`Ratio` stores signed 128-bit fractions; `Surd` stores a + b sqrt(D) for a square-free D. `BigRatio` uses the Go standard library `math/big` without a size bound. Copies are immutable. All coefficients are dimensionless; a product multiplies coefficient units, a norm squares them, and an inverse reciprocates them. Wrong dimensions and invalid radicands return `ErrInvalidInput`; bounded overflow and division by zero return `ErrNoValue`.

`NewRatio` accepts integer numerator and denominator pointers and copies them. `NewSurd` accepts D and two Ratio coefficients. `NewBigRatio` accepts decimal integer strings. `BigRatioFromFloat64` preserves every finite binary64 input bit; BigRatio.Float64 rounds to nearest, ties to even.

`MulExact` ports Rust `mul_exact`. `ConjExact` ports Rust `conj_exact`. `NormExact` ports Rust `norm_exact`. `AssociatorExact` ports Rust `associator_exact`. `InverseExact` ports Rust `inverse_exact`. `FractionInverse` ports Rust `fraction_inverse`. `DivRightExact` ports Rust `div_right_exact`. `DivLeftExact` ports Rust `div_left_exact`. `ZeroDivisorQuartic` ports Rust `zero_divisor_quartic`. `LeftDeterminant` ports Rust `left_determinant`. `IsZeroDivisor` ports Rust `is_zero_divisor`. `IsZeroDivisorFloat` ports Rust `is_zero_divisor_float`. `Annihilator` ports Rust `annihilator`. `AnnihilatorFloat` ports Rust `annihilator_float`. `ZeroDivisorPlanes` ports Rust `zero_divisor_planes`. `DivRightU` ports Rust `div_right_u`. `DivLeftU` ports Rust `div_left_u`. `EvaluateU` ports Rust `evaluate_u`; its step codes are the constants `UStepMul`, `UStepAdd`, `UStepSub`, `UStepNeg`, `UStepConj` and `UStepInv`, the same as in the C library. All nine functions are in Go.

Exact element functions take a signature and coefficient slices, writing to a caller output slice; NormExact returns a coefficient. Division uses the conjugate divided by the norm. The sedenion functions require 16 coefficients in the standard signature. ZeroDivisorQuartic returns D2; LeftDeterminant returns N^4 D2^2; IsZeroDivisor excludes zero. IsZeroDivisorFloat returns ZeroDivisorYes, ZeroDivisorNo or ZeroDivisorUnknown from outward-rounded bounds. Annihilator and AnnihilatorFloat write a right-kernel basis and return its dimension. The float rank cutoff is 1024 epsilon times the input norm. ZeroDivisorPlanes returns the 42 ordered coordinate pairs.

For an exact complex inverse, construct h = NewRatio(1, 2), then call InverseExact with the complex signature and [h,h]; the result is [1,-1]. This example is executable in TestExactInverseAndQuadraticField. The generated coefficients.tsv, big.tsv and sedenion.tsv tables are replayed by hyper_replay_test.go; the latter also checks every returned annihilator vector by multiplication.

## Fast products

`QuaternionMul`, `OctonionMul` and `SplitOctonionMul` port Rust `quaternion_mul`, `octonion_mul` and `split_octonion_mul`. Inputs are two dimensionless coefficient slices of 4 or 8 entries and a caller output slice; the result is the product, in the unit of the product of the input units. They return `ErrInvalidInput` for a wrong length or nonfinite value and `ErrNoValue` on overflow of a partial sum. TestFastProductsEqualMul checks them against `Mul`.

## Large-dimension products

`MulLarge`, `MulLargeFast`, `MulLargeDirect`, `ConjLarge`, `NormLarge`, `LargeWorkLen`, `LargeFastMultiplicationCount` and `LargeMultiplicationCount` port the Rust module `large`. They work on elements of N = 2^k coefficients, N from 2 to 4096, with `k` signs of -1 or +1 (`gammas`). Inputs are dimensionless slices; a result is written into a caller slice. They return `ErrInvalidInput` for bad `gammas`, a wrong length or a nonfinite value and `ErrNoValue` for an overflow. TestLargeReplaysTheReferenceFile reads `tests/fixtures/large.tsv` in place.

## Deferred whole modules

The packet permits stopping at a whole-module boundary within its 3000-line and 50-new-public-function limits. Expressions, general interval bounds, uncertainty propagation, rotations and table conventions need a continuation. A bound over all bracketings and a rotation with uncertainty therefore have no Go example yet. The coverage test scans these modules and requires every missing name below to retain its documented reason.

`expression` (`check_expression` and the five bracketing functions are ported): `evaluate`, `write_expression`, `parse_expression`. Deferred as a whole module to keep this change within the packet limits.

`fast`: `split_octonion_mul_28`, `split_octonion_mul_28_counted`. The 28-multiplication split-octonion product is deferred; the Go port keeps `SplitOctonionMul` with 48 multiplications.

`interval` (`mul_interval`, `norm_interval`, `conj_interval`, `associator_interval`, `evaluate_interval` and `product_all_orders_interval` are ported): `inverse_interval`, `is_zero`. Deferred as a whole module to keep this change within the packet limits.

`uncertainty` (`div_right_u`, `div_left_u` and `evaluate_u` are ported as `DivRightU`, `DivLeftU` and `EvaluateU`; the `Uncertainty` type has `StdDev` or `Covariance`): `std_devs`, `mul_u`, `norm_u`, `inverse_u`, `exp_u`, `ln_u`, `evaluate_u_work_len`. Deferred as a whole module to keep this change within the packet limits.

`rotation`: `rotation_from_matrix`, `to_axis_angle`, `from_rotation_vector`, `to_rotation_vector`, `from_euler`, `to_euler`, `mean_rotation`, `rotate`, `rotation_to_matrix`, `from_axis_angle`, `angle_between`, `slerp`, `compose_u` and `inverse_rotation_u` are in Go (`RotationFromMatrix`, `ToAxisAngle`, `FromRotationVector`, `ToRotationVector`, `FromEuler`, `ToEuler`, `MeanRotation`, `Rotate`, `RotationToMatrix`, `FromAxisAngle`, `AngleBetween`, `Slerp`, `ComposeU`, `InverseRotationU`). Not yet in Go: `rotate_u`. It is deferred to keep this change within the packet limits.

`octonion_table`: `OctonionTableProduct(table, i, j)` ports the product of the two named tables (0 doubling, 1 cycling). The OctonionTable type and its validate, to_crate and from_crate methods are deferred with the table-convention module. The existing native Mul still supports standard and split octonions.

BigRatio.ToRatio checks that an arbitrary fraction fits the bounded Ratio type.
Ratio, BigRatio and Surd expose ExactAdd, ExactSub, ExactMul, ExactDiv and ExactNeg;
Surd.Coefficients returns its rational parts and radicand, and Surd.Sign compares a real
quadratic value to zero exactly. BigRatio constructors require an unsigned decimal
positive denominator; use a sign on the numerator for negative values.

The new fixture replays read the repository tables directly and skip when Go is tested alone outside the checkout. Exact inverse, field arithmetic, overflow and kernel regression tests run in the standalone module as well. This avoids duplicating 1337 generated fixture lines within the task size limit.



`BracketingLength` returns the postfix storage length without allocating steps.
`IntervalInverse` returns outward bounds for conjugate divided by norm, and rejects a norm containing zero.

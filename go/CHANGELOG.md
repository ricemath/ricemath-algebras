# Changelog

All notable changes to this module are in this file. The form follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

Each release is the git tag `go/v<version>`, for example `go/v0.1.1`.

## [0.1.1]

First Go release.

- Product, basis product, conjugate and norm: `Mul`, `BasisProduct`, `Conj`, `Norm`.
- Division and inverse: `DivLeft`, `DivRight`, `Inverse`.
- Commutator, associator and Moufang defects: `Commutator`, `Associator`, `MoufangLeft`, `MoufangMiddle`, `MoufangRight`.
- Exponential, logarithm, powers and elementary functions: `Exp`, `Ln`, `Powf`, `Sin`, `Cos`, `Sinh`, `Cosh`.
- Dual number functions, for example `DualSin`, `DualSqrt` and `DualPowf`.
- Multiplication matrices, `Cross7` and zero divisors: `LeftMulMatrix`, `RightMulMatrix`, `TwoTermZeroDivisors`, `IsZeroDivisorPair`, `ToNullBasis`, `FromNullBasis`.
- Properties: `IsAlternative`, `IsAssociative`, `IsCommutative`, `IsComposition`, `IsFlexible`.
- Split-complex and split-quaternion functions, for example `SplitPolar` and `SplitQuaternionKind`.
- The types `Signature`, `Scalar`, `FloatArithmetic`, `InvalidInputError` and `NoValueError`.

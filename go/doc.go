// Package algebras calculates in Cayley-Dickson algebras.
//
// The algebras are the real numbers, the complex numbers, the quaternions,
// the octonions and the sedenions. The package also handles their split and
// degenerate forms, for example the split-complex numbers, the dual numbers
// and the split-quaternions. The package is a port of the Rust crate
// ricemath-algebras. The behaviour comes from that crate.
//
// The package is pure Go. It uses the standard library only. It needs no cgo
// and no other module.
//
// # Types
//
// A [Signature] gives the algebra. It holds up to six gammas, each in
// {-1, 0, 1}. The dimension is at most 64. Create a signature with
// [NewSignature] or [SignatureStandard]. The zero value is the real algebra.
//
// An element is a slice of exactly Dim coefficients. The real coefficient is
// first. The functions accept int64, float32 and float64 coefficients, as the
// declaration of each function states. The types [Scalar] and
// [FloatArithmetic] describe the arithmetic of these coefficients.
//
// Coefficients and algebraic results are dimensionless. Angles are in radians.
//
// # Functions
//
// The package has 55 free functions. They calculate the product, the
// conjugate and the norm, the division, the inverse and the exponential. They
// also calculate the logarithm, the powers, the elementary functions, the dual
// number functions, the multiplication matrices, the properties of an algebra
// and the split-complex and split-quaternion functions. See [BasisProduct],
// [Inverse], [Exp] and [DualSin].
//
// # Errors
//
// A function that can fail returns an error as its last result. There are two
// kinds. [InvalidInputError] means that an argument is not valid. [NoValueError]
// means that the arithmetic or the mathematics gives no result. The values
// [ErrInvalidInput] and [ErrNoValue] work with errors.Is. Do not use the
// output after an error.
//
// # Examples
//
// The examples in this documentation are run as tests. The file docs/go.md of
// the repository has the full list of functions and the units.
package algebras

package algebras

import "math"

// Scalar checks dimensionless coefficient arithmetic; overflow returns ErrNoValue.
// Implementations support the three coefficient types of the Rust crate.
type Scalar[T int64 | float32 | float64] interface {
	// CheckedAdd computes a + b; an unrepresentable result returns ErrNoValue.
	CheckedAdd(a, b T) (T, error)
	// CheckedSub computes a - b; an unrepresentable result returns ErrNoValue.
	CheckedSub(a, b T) (T, error)
	// CheckedMul computes a * b; an unrepresentable result returns ErrNoValue.
	CheckedMul(a, b T) (T, error)
	// CheckedNeg computes -a; only integer minimum returns ErrNoValue.
	CheckedNeg(a T) (T, error)
	// IsValid reports whether a is a finite dimensionless input; it cannot fail.
	IsValid(a T) bool
	// FromSign converts a dimensionless basis sign (-1, 0, 1); it cannot fail.
	FromSign(v int8) T
	// Zero returns the dimensionless additive identity, without error.
	Zero() T
	// One returns the dimensionless multiplicative identity, without error.
	One() T
}

// Arithmetic implements Scalar for native dimensionless coefficients; its zero value is ready.
// Integer overflow and nonfinite floating results return ErrNoValue.
type Arithmetic[T int64 | float32 | float64] struct{}

// Zero returns 0, dimensionless, without error.
func (Arithmetic[T]) Zero() T { return 0 }

// One returns 1, dimensionless, without error.
func (Arithmetic[T]) One() T { return 1 }

// FromSign returns T(v), dimensionless, without error; v is a basis sign.
func (Arithmetic[T]) FromSign(v int8) T { return T(v) }

// IsValid accepts every integer and finite dimensionless floats, without error.
func (Arithmetic[T]) IsValid(a T) bool { return !math.IsNaN(float64(a)) && !math.IsInf(float64(a), 0) }

func scalarResult[T int64 | float32 | float64](v T, ok bool) (T, error) {
	if !ok || !(Arithmetic[T]{}).IsValid(v) {
		return 0, &NoValueError{Reason: "the result or an intermediate value does not fit the scalar type"}
	}
	return v, nil
}

// CheckedAdd returns a + b, dimensionless, or ErrNoValue on overflow/nonfinite result.
func (Arithmetic[T]) CheckedAdd(a, b T) (T, error) {
	v := a + b
	x, okA := any(a).(int64)
	y, okB := any(b).(int64)
	z, okV := any(v).(int64)
	if okA && okB && okV {
		return scalarResult(v, (y <= 0 || z >= x) && (y >= 0 || z <= x))
	}
	return scalarResult(v, true)
}

// CheckedSub returns a - b, dimensionless, or ErrNoValue on overflow/nonfinite result.
func (Arithmetic[T]) CheckedSub(a, b T) (T, error) {
	v := a - b
	x, okA := any(a).(int64)
	y, okB := any(b).(int64)
	z, okV := any(v).(int64)
	if okA && okB && okV {
		return scalarResult(v, (y >= 0 || z >= x) && (y <= 0 || z <= x))
	}
	return scalarResult(v, true)
}

// CheckedMul returns T(a*b), dimensionless, or ErrNoValue on overflow/nonfinite result.
func (Arithmetic[T]) CheckedMul(a, b T) (T, error) {
	v := T(a * b)
	x, okA := any(a).(int64)
	y, okB := any(b).(int64)
	z, okV := any(v).(int64)
	if okA && okB && okV {
		return scalarResult(v, y == 0 || ((x != math.MinInt64 || y != -1) && z/y == x))
	}
	return scalarResult(v, true)
}

// CheckedNeg returns -a, dimensionless; integer minimum returns ErrNoValue.
// Floating negation always succeeds, including for nonfinite inputs, as in Rust.
func (Arithmetic[T]) CheckedNeg(a T) (T, error) {
	if x, ok := any(a).(int64); ok {
		return scalarResult(-a, x != math.MinInt64)
	}
	return -a, nil
}

func checkElement[T int64 | float32 | float64](sig interface{ Dim() int }, name string, x []T) error {
	if len(x) != sig.Dim() {
		return &InvalidInputError{Name: name, Reason: "the length must be the dimension of the signature"}
	}
	for _, v := range x {
		if !(Arithmetic[T]{}).IsValid(v) {
			return &InvalidInputError{Name: name, Reason: "a coefficient is NaN or infinite"}
		}
	}
	return nil
}

func checkOut[T any](out []T, n int) error {
	if len(out) < n {
		return &InvalidInputError{Name: "out", Reason: "must hold at least the dimension of the signature"}
	}
	return nil
}

// FloatArithmetic supplies dimensionless standard-library math for float coefficients.
// Angular inputs/outputs are radians; domain/range errors follow math (NaN/infinity).
// Float32 operations round the math result to float32; no cgo or external libm is used.
type FloatArithmetic[T float32 | float64] struct{ Arithmetic[T] }

// FromFloat64 returns T(v), rounded to the coefficient precision, without error.
func (FloatArithmetic[T]) FromFloat64(v float64) T { return T(v) }

// ToFloat64 returns the exact dimensionless value as float64, without error.
func (FloatArithmetic[T]) ToFloat64(v T) float64 { return float64(v) }

// Half returns 1/2, dimensionless, without error.
func (FloatArithmetic[T]) Half() T { return 0.5 }

// Two returns 2, dimensionless, without error.
func (FloatArithmetic[T]) Two() T { return 2 }

// MantissaDigits returns significand bits (24 or 53), without error.
func (FloatArithmetic[T]) MantissaDigits() int {
	var v T
	if _, ok := any(v).(float32); ok {
		return 24
	}
	return 53
}

// Epsilon returns the dimensionless spacing above 1, without error.
func (f FloatArithmetic[T]) Epsilon() T { return T(math.Ldexp(1, 1-f.MantissaDigits())) }

// Max returns the largest finite dimensionless value, without error.
func (f FloatArithmetic[T]) Max() T {
	if f.MantissaDigits() == 24 {
		return T(float64(math.MaxFloat32))
	}
	v := math.MaxFloat64
	return T(v)
}

// MinPositive returns the smallest normal dimensionless value, without error.
func (f FloatArithmetic[T]) MinPositive() T {
	if f.MantissaDigits() == 24 {
		return T(0x1p-126)
	}
	return T(0x1p-1022)
}

// Pi returns pi radians rounded to T, without error.
func (FloatArithmetic[T]) Pi() T { return T(math.Pi) }

// Abs returns |v|, dimensionless; NaN remains NaN.
func (FloatArithmetic[T]) Abs(v T) T { return T(math.Abs(float64(v))) }

// Sqrt returns sqrt(v), dimensionless; negative inputs give NaN.
func (FloatArithmetic[T]) Sqrt(v T) T { return T(math.Sqrt(float64(v))) }

// Hypot returns sqrt(v*v+w*w), dimensionless, without intermediate square overflow.
func (FloatArithmetic[T]) Hypot(v, w T) T { return T(math.Hypot(float64(v), float64(w))) }

// Exp returns exp(v), dimensionless; overflow gives infinity.
func (FloatArithmetic[T]) Exp(v T) T { return T(math.Exp(float64(v))) }

// ExpM1 returns exp(v)-1, dimensionless; overflow gives infinity.
func (FloatArithmetic[T]) ExpM1(v T) T { return T(math.Expm1(float64(v))) }

// Ln returns ln(v), dimensionless; negative/zero inputs give NaN/-infinity.
func (FloatArithmetic[T]) Ln(v T) T { return T(math.Log(float64(v))) }

// Ln1p returns ln(1+v), dimensionless; v below/at -1 gives NaN/-infinity.
func (FloatArithmetic[T]) Ln1p(v T) T { return T(math.Log1p(float64(v))) }

// Powf returns v^p, dimensionless; domain/range errors follow math.Pow.
func (FloatArithmetic[T]) Powf(v, p T) T { return T(math.Pow(float64(v), float64(p))) }

// Sin returns sin(v) for v radians; infinite inputs give NaN.
func (FloatArithmetic[T]) Sin(v T) T { return T(math.Sin(float64(v))) }

// Cos returns cos(v) for v radians; infinite inputs give NaN.
func (FloatArithmetic[T]) Cos(v T) T { return T(math.Cos(float64(v))) }

// Tan returns tan(v) for v radians; infinite inputs give NaN.
func (FloatArithmetic[T]) Tan(v T) T { return T(math.Tan(float64(v))) }

// Sinh returns sinh(v), dimensionless; overflow gives infinity.
func (FloatArithmetic[T]) Sinh(v T) T { return T(math.Sinh(float64(v))) }

// Cosh returns cosh(v), dimensionless; overflow gives infinity.
func (FloatArithmetic[T]) Cosh(v T) T { return T(math.Cosh(float64(v))) }

// Tanh returns tanh(v), dimensionless; NaN remains NaN.
func (FloatArithmetic[T]) Tanh(v T) T { return T(math.Tanh(float64(v))) }

// Atan returns atan(v) in radians; NaN remains NaN.
func (FloatArithmetic[T]) Atan(v T) T { return T(math.Atan(float64(v))) }

// Atan2 returns atan2(v,x) in radians; NaN remains NaN.
func (FloatArithmetic[T]) Atan2(v, x T) T { return T(math.Atan2(float64(v), float64(x))) }

// Atanh returns atanh(v), dimensionless; |v|>1 gives NaN and |v|=1 infinity.
func (FloatArithmetic[T]) Atanh(v T) T { return T(math.Atanh(float64(v))) }

// Scale2 returns v*2^e, dimensionless; overflow gives infinity.
func (FloatArithmetic[T]) Scale2(v T, e int) T { return T(math.Ldexp(float64(v), e)) }

// Exponent returns floor(log2(|v|)), without error, for finite nonzero v.
func (FloatArithmetic[T]) Exponent(v T) int { return math.Ilogb(float64(v)) }

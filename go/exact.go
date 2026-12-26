package algebras

import "math/big"

// ExactScalar supplies immutable, dimensionless exact field arithmetic.
// Operations return ErrNoValue for division by zero or a bounded intermediate overflow.
type ExactScalar[T any] interface {
	ExactAdd(T) (T, error)
	ExactSub(T) (T, error)
	ExactMul(T) (T, error)
	ExactDiv(T) (T, error)
	ExactNeg() (T, error)
	exactZero() T
	exactOne() T
	exactValid() bool
}

// Ratio is a reduced fraction with signed 128-bit numerator and positive 127-bit denominator.
// The zero value is zero. Copies share immutable storage.
type Ratio struct{ value *big.Rat }

func rational(r *big.Rat) *big.Rat {
	if r == nil {
		return new(big.Rat)
	}
	return new(big.Rat).Set(r)
}

func bounded(r *big.Rat) (Ratio, error) {
	n, d := r.Num(), r.Denom()
	limit := new(big.Int).Lsh(big.NewInt(1), 127)
	low := new(big.Int).Neg(limit)
	if n.Cmp(low) < 0 || n.Cmp(limit) >= 0 || d.Cmp(limit) >= 0 {
		return Ratio{}, &NoValueError{Reason: "fraction does not fit signed 128-bit coefficients"}
	}
	return Ratio{r}, nil
}

// NewRatio copies integer numerator and denominator; zero denominator is InvalidInput.
func NewRatio(numerator, denominator *big.Int) (Ratio, error) {
	if numerator == nil || denominator == nil || denominator.Sign() == 0 {
		return Ratio{}, &InvalidInputError{Name: "denominator", Reason: "nonzero integers are required"}
	}
	return bounded(new(big.Rat).SetFrac(numerator, denominator))
}

// String returns the canonical dimensionless fraction.
func (r Ratio) String() string { return rational(r.value).RatString() }

// ExactAdd returns r+o, with Rust's unsigned 128-bit intermediate bound.
func (r Ratio) ExactAdd(o Ratio) (Ratio, error) { return r.sum(o, false) }

// ExactSub returns r-o, with Rust's unsigned 128-bit intermediate bound.
func (r Ratio) ExactSub(o Ratio) (Ratio, error) { return r.sum(o, true) }

func (r Ratio) sum(o Ratio, subtract bool) (Ratio, error) {
	a, b := rational(r.value), rational(o.value)
	g := new(big.Int).GCD(nil, nil, a.Denom(), b.Denom())
	left := new(big.Int).Mul(a.Num(), new(big.Int).Quo(b.Denom(), g))
	right := new(big.Int).Mul(b.Num(), new(big.Int).Quo(a.Denom(), g))
	if subtract {
		right.Neg(right)
	}
	sum := new(big.Int).Add(left, right)
	if left.BitLen() > 128 || right.BitLen() > 128 || sum.BitLen() > 128 {
		return Ratio{}, &NoValueError{Reason: "fraction intermediate overflow"}
	}
	return bounded(new(big.Rat).Add(a, bWithSign(b, subtract)))
}

func bWithSign(b *big.Rat, negative bool) *big.Rat {
	if negative {
		return b.Neg(b)
	}
	return b
}

// ExactMul returns r*o, canceling common factors before checking the result.
func (r Ratio) ExactMul(o Ratio) (Ratio, error) {
	return bounded(new(big.Rat).Mul(rational(r.value), rational(o.value)))
}

// ExactDiv returns r/o; zero o has no value.
func (r Ratio) ExactDiv(o Ratio) (Ratio, error) {
	if rational(o.value).Sign() == 0 {
		return Ratio{}, &NoValueError{Reason: "division by zero"}
	}
	return bounded(new(big.Rat).Quo(rational(r.value), rational(o.value)))
}

// ExactNeg returns the additive inverse, with checked bounded arithmetic.
func (r Ratio) ExactNeg() (Ratio, error) { return bounded(new(big.Rat).Neg(rational(r.value))) }
func (Ratio) exactZero() Ratio           { return Ratio{} }
func (Ratio) exactOne() Ratio            { return Ratio{big.NewRat(1, 1)} }
func (Ratio) exactValid() bool           { return true }

// BigRatio is an arbitrary-size fraction backed by math/big; its zero value is zero.
// Methods never mutate operands, so copies may safely share their immutable storage.
type BigRatio struct{ value *big.Rat }

// NewBigRatio parses decimal integer strings and reduces their quotient.
func NewBigRatio(numerator, denominator string) (BigRatio, error) {
	n, nok := new(big.Int).SetString(numerator, 10)
	d, dok := new(big.Int).SetString(denominator, 10)
	if !nok || !dok || d.Sign() <= 0 || !decimalInteger(numerator, true) || !decimalInteger(denominator, false) {
		return BigRatio{}, &InvalidInputError{Name: "fraction", Reason: "decimal integers and a nonzero denominator required"}
	}
	return BigRatio{new(big.Rat).SetFrac(n, d)}, nil
}

// BigRatioFromFloat64 preserves every bit of a finite dimensionless binary64 value.
func BigRatioFromFloat64(x float64) (BigRatio, error) {
	r := new(big.Rat).SetFloat64(x)
	if r == nil {
		return BigRatio{}, &InvalidInputError{Name: "x", Reason: "must be finite"}
	}
	return BigRatio{r}, nil
}

// Float64 rounds the fraction to nearest binary64, with ties to even.
func (r BigRatio) Float64() float64 { v, _ := rational(r.value).Float64(); return v }

// String returns the canonical dimensionless fraction.
func (r BigRatio) String() string { return rational(r.value).RatString() }

// ExactAdd returns r+o without a size bound.
func (r BigRatio) ExactAdd(o BigRatio) (BigRatio, error) {
	return BigRatio{new(big.Rat).Add(rational(r.value), rational(o.value))}, nil
}

// ExactSub returns r-o without a size bound.
func (r BigRatio) ExactSub(o BigRatio) (BigRatio, error) {
	return BigRatio{new(big.Rat).Sub(rational(r.value), rational(o.value))}, nil
}

// ExactMul returns r*o without a size bound.
func (r BigRatio) ExactMul(o BigRatio) (BigRatio, error) {
	return BigRatio{new(big.Rat).Mul(rational(r.value), rational(o.value))}, nil
}

// ExactDiv returns r/o, or NoValue for zero o.
func (r BigRatio) ExactDiv(o BigRatio) (BigRatio, error) {
	if rational(o.value).Sign() == 0 {
		return BigRatio{}, &NoValueError{Reason: "division by zero"}
	}
	return BigRatio{new(big.Rat).Quo(rational(r.value), rational(o.value))}, nil
}

// ExactNeg returns the additive inverse, with checked bounded arithmetic.
func (r BigRatio) ExactNeg() (BigRatio, error) {
	return BigRatio{new(big.Rat).Neg(rational(r.value))}, nil
}
func (BigRatio) exactZero() BigRatio { return BigRatio{} }
func (BigRatio) exactOne() BigRatio  { return BigRatio{big.NewRat(1, 1)} }
func (BigRatio) exactValid() bool    { return true }

func checkExactElement[T ExactScalar[T]](sig *Signature, name string, a []T) error {
	if len(a) != sig.Dim() {
		return &InvalidInputError{Name: name, Reason: "length must equal signature dimension"}
	}
	for _, x := range a {
		if !x.exactValid() {
			return &InvalidInputError{Name: name, Reason: "invalid exact coefficient"}
		}
	}
	return nil
}

func exactInputs[T ExactScalar[T]](sig *Signature, out []T, inputs ...[]T) error {
	for i, a := range inputs {
		if err := checkExactElement(sig, []string{"a", "b", "c"}[i], a); err != nil {
			return err
		}
	}
	return checkOut(out, sig.Dim())
}

// MulExact multiplies exact elements in ascending i,j order, preserving the output suffix.
func MulExact[T ExactScalar[T]](sig *Signature, a, b, out []T) error {
	if err := exactInputs(sig, out, a, b); err != nil {
		return err
	}
	result := make([]T, sig.Dim())
	for i := range result {
		result[i] = a[0].exactZero()
	}
	for i, x := range a {
		for j, y := range b {
			s := sign(sig, i, j)
			if s == 0 {
				continue
			}
			p, err := x.ExactMul(y)
			if err != nil {
				return err
			}
			if s < 0 {
				result[i^j], err = result[i^j].ExactSub(p)
			} else {
				result[i^j], err = result[i^j].ExactAdd(p)
			}
			if err != nil {
				return err
			}
		}
	}
	copy(out, result)
	return nil
}

// ConjExact preserves the real coefficient and negates all imaginary coefficients.
func ConjExact[T ExactScalar[T]](sig *Signature, a, out []T) error {
	if err := exactInputs(sig, out, a); err != nil {
		return err
	}
	out[0] = a[0]
	for i := 1; i < len(a); i++ {
		x, err := a[i].ExactNeg()
		if err != nil {
			return err
		}
		out[i] = x
	}
	return nil
}

// NormExact computes sum_i weight(i)*a_i^2 in squared coefficient units.
func NormExact[T ExactScalar[T]](sig *Signature, a []T) (T, error) {
	var zero T
	if err := checkExactElement(sig, "a", a); err != nil {
		return zero, err
	}
	sum := a[0].exactZero()
	for i, x := range a {
		w := sig.weight(i)
		if w == 0 {
			continue
		}
		p, err := x.ExactMul(x)
		if err != nil {
			return zero, err
		}
		if w < 0 {
			sum, err = sum.ExactSub(p)
		} else {
			sum, err = sum.ExactAdd(p)
		}
		if err != nil {
			return zero, err
		}
	}
	return sum, nil
}

// InverseExact returns a*/N(a), or NoValue for a zero norm or bounded overflow.
func InverseExact[T ExactScalar[T]](sig *Signature, a, out []T) error {
	if err := exactInputs(sig, out, a); err != nil {
		return err
	}
	norm, err := NormExact(sig, a)
	if err != nil {
		return err
	}
	result := make([]T, sig.Dim())
	if conjErr := ConjExact(sig, a, result); conjErr != nil {
		return conjErr
	}
	for i, x := range result {
		result[i], err = x.ExactDiv(norm)
		if err != nil {
			return err
		}
	}
	copy(out, result)
	return nil
}

func exactQuotient[T ExactScalar[T]](sig *Signature, a, b, out []T, left bool) error {
	if err := exactInputs(sig, out, a, b); err != nil {
		return err
	}
	inverse := make([]T, sig.Dim())
	if err := InverseExact(sig, b, inverse); err != nil {
		return err
	}
	if left {
		return MulExact(sig, inverse, a, out)
	}
	return MulExact(sig, a, inverse, out)
}

// DivRightExact computes a*inverse(b) in quotient units.
func DivRightExact[T ExactScalar[T]](sig *Signature, a, b, out []T) error {
	return exactQuotient(sig, a, b, out, false)
}

// DivLeftExact computes inverse(b)*a in quotient units.
func DivLeftExact[T ExactScalar[T]](sig *Signature, a, b, out []T) error {
	return exactQuotient(sig, a, b, out, true)
}

// AssociatorExact computes (a*b)*c-a*(b*c), retaining the brackets.
func AssociatorExact[T ExactScalar[T]](sig *Signature, a, b, c, out []T) error {
	if err := exactInputs(sig, out, a, b, c); err != nil {
		return err
	}
	ab, bc, left, right := make([]T, sig.Dim()), make([]T, sig.Dim()), make([]T, sig.Dim()), make([]T, sig.Dim())
	for _, job := range []struct{ a, b, out []T }{{a, b, ab}, {b, c, bc}, {ab, c, left}, {a, bc, right}} {
		if err := MulExact(sig, job.a, job.b, job.out); err != nil {
			return err
		}
	}
	for i := range left {
		x, err := left[i].ExactSub(right[i])
		if err != nil {
			return err
		}
		out[i] = x
	}
	return nil
}

func decimalInteger(s string, signed bool) bool {
	if signed && s != "" && s[0] == '-' {
		s = s[1:]
	}
	if s == "" {
		return false
	}
	for _, c := range s {
		if c < '0' || c > '9' {
			return false
		}
	}
	return true
}

// ToRatio converts an arbitrary fraction to bounded coefficients, or returns NoValue.
func (r BigRatio) ToRatio() (Ratio, error) { return bounded(rational(r.value)) }

// FractionInverse returns 1/x, or an error for zero or a result that does not fit.
func FractionInverse(x Ratio) (Ratio, error) {
	one, err := NewRatio(big.NewInt(1), big.NewInt(1))
	if err != nil {
		return Ratio{}, err
	}
	return one.ExactDiv(x)
}

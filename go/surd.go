package algebras

import (
	"fmt"
	"math/big"
)

// Surd is a dimensionless a+b*sqrt(D), with bounded Ratio coefficients.
// D is checked at construction; the zero value has an invalid radicand.
type Surd struct {
	a, b Ratio
	d    int32
}

func validRadicand(d int32) bool {
	n := int64(d)
	if n < 0 {
		n = -n
	}
	if d == 0 || d == 1 {
		return false
	}
	for p := int64(2); p <= n/p; p++ {
		if n%(p*p) == 0 {
			return false
		}
	}
	return true
}

// NewSurd copies a and b after checking that D is square-free and neither zero nor one.
func NewSurd(d int32, a, b Ratio) (Surd, error) {
	if !validRadicand(d) {
		return Surd{}, &InvalidInputError{Name: "D", Reason: "must be square-free and neither zero nor one"}
	}
	return Surd{a, b, d}, nil
}

// Coefficients returns the rational coefficients and their radicand.
func (s Surd) Coefficients() (Ratio, Ratio, int32) { return s.a, s.b, s.d }

// String returns a canonical symbolic value, without a floating approximation.
func (s Surd) String() string { return fmt.Sprintf("%s+%s*sqrt(%d)", s.a.String(), s.b.String(), s.d) }

func (s Surd) compatible(o Surd) error {
	if !s.exactValid() || s.d != o.d {
		return &InvalidInputError{Name: "D", Reason: "matching valid radicands required"}
	}
	return nil
}

type ratioWork struct{ err error }

func (w *ratioWork) op(a, b Ratio, kind byte) Ratio {
	if w.err != nil {
		return Ratio{}
	}
	var result Ratio
	switch kind {
	case '+':
		result, w.err = a.ExactAdd(b)
	case '-':
		result, w.err = a.ExactSub(b)
	case '*':
		result, w.err = a.ExactMul(b)
	case '/':
		result, w.err = a.ExactDiv(b)
	}
	return result
}

// ExactAdd returns s+o in the same quadratic field.
func (s Surd) ExactAdd(o Surd) (Surd, error) { return s.combine(o, '+') }

// ExactSub returns s-o in the same quadratic field.
func (s Surd) ExactSub(o Surd) (Surd, error) { return s.combine(o, '-') }

func (s Surd) combine(o Surd, kind byte) (Surd, error) {
	if err := s.compatible(o); err != nil {
		return Surd{}, err
	}
	w := &ratioWork{}
	a, b := w.op(s.a, o.a, kind), w.op(s.b, o.b, kind)
	return Surd{a, b, s.d}, w.err
}

// ExactMul returns (a*c+D*b*d)+(a*d+b*c)*sqrt(D), checking each Ratio operation.
func (s Surd) ExactMul(o Surd) (Surd, error) {
	if err := s.compatible(o); err != nil {
		return Surd{}, err
	}
	w := &ratioWork{}
	d := Ratio{big.NewRat(int64(s.d), 1)}
	a := w.op(w.op(s.a, o.a, '*'), w.op(w.op(s.b, o.b, '*'), d, '*'), '+')
	b := w.op(w.op(s.a, o.b, '*'), w.op(s.b, o.a, '*'), '+')
	return Surd{a, b, s.d}, w.err
}

// ExactDiv returns the exact field quotient, or NoValue on zero or overflow.
func (s Surd) ExactDiv(o Surd) (Surd, error) {
	if err := s.compatible(o); err != nil {
		return Surd{}, err
	}
	w := &ratioWork{}
	d := Ratio{big.NewRat(int64(s.d), 1)}
	den := w.op(w.op(o.a, o.a, '*'), w.op(w.op(o.b, o.b, '*'), d, '*'), '-')
	a := w.op(w.op(w.op(s.a, o.a, '*'), w.op(w.op(s.b, o.b, '*'), d, '*'), '-'), den, '/')
	b := w.op(w.op(w.op(s.b, o.a, '*'), w.op(s.a, o.b, '*'), '-'), den, '/')
	return Surd{a, b, s.d}, w.err
}

// Sign returns the exact real sign (-1,0,1); negative D is InvalidInput.
func (s Surd) Sign() (int, error) {
	if !s.exactValid() || s.d < 0 {
		return 0, &InvalidInputError{Name: "D", Reason: "sign requires a positive square-free radicand"}
	}
	a, b := rational(s.a.value), rational(s.b.value)
	sa, sb := a.Sign(), b.Sign()
	if sa == 0 {
		return sb, nil
	}
	if sb == 0 || sa == sb {
		return sa, nil
	}
	aa := new(big.Rat).Mul(a, a)
	bb := new(big.Rat).Mul(b, b)
	bb.Mul(bb, big.NewRat(int64(s.d), 1))
	if aa.Cmp(bb) > 0 {
		return sa, nil
	}
	if aa.Cmp(bb) < 0 {
		return sb, nil
	}
	return 0, nil
}

// ExactNeg returns the additive inverse, with checked bounded arithmetic.
func (s Surd) ExactNeg() (Surd, error) {
	if !s.exactValid() {
		return Surd{}, &InvalidInputError{Name: "D", Reason: "invalid radicand"}
	}
	a, err := s.a.ExactNeg()
	if err != nil {
		return Surd{}, err
	}
	b, err := s.b.ExactNeg()
	return Surd{a, b, s.d}, err
}
func (s Surd) exactZero() Surd  { return Surd{d: s.d} }
func (s Surd) exactOne() Surd   { return Surd{a: Ratio{big.NewRat(1, 1)}, d: s.d} }
func (s Surd) exactValid() bool { return validRadicand(s.d) }

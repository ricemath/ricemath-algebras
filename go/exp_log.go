package algebras

import "math"

func vectorNorm[T float32 | float64](d *dualEval[T], sig *Signature, a []T, e int) T {
	var q T
	for i, x := range a[1:] {
		u := d.real(d.Scale2(x, -e))
		square := d.mul(u, u)
		q = d.add(q, d.mul(T(sig.weight(i+1)), square))
	}
	return q
}

func positiveNorm[T float32 | float64](d *dualEval[T], sig *Signature, a []T, e int) bool {
	var positive, negative T
	for i, x := range a {
		u := d.real(d.Scale2(x, -e))
		square := d.mul(u, u)
		switch sig.weight(i) {
		case 1:
			positive = d.add(positive, square)
		case -1:
			negative = d.add(negative, square)
		}
	}
	return positive > negative
}

func elementMax[T float32 | float64](a []T) T {
	var m T
	f := FloatArithmetic[T]{}
	for _, x := range a {
		if f.Abs(x) > m {
			m = f.Abs(x)
		}
	}
	return m
}

func vectorFactors[T float32 | float64](d *dualEval[T], sig *Signature, a []T, hyper bool) (T, T) {
	m := elementMax(a[1:])
	if m == 0 {
		return 1, 1
	}
	e := d.Exponent(m)
	q := vectorNorm(d, sig, a, e)
	if q == 0 {
		return 1, 1
	}
	t := d.real(d.Scale2(d.Sqrt(d.Abs(q)), e))
	if (q > 0) == hyper {
		return d.real(d.Cos(t)), d.quot(d.Sin(t), t)
	}
	return d.real(d.Cosh(t)), d.quot(d.real(d.Sinh(t)), t)
}

// Exp computes exp(r+v)=exp(r)(C+S*v), with scaled N(v) and C=S=1 for null vectors.
// Inputs are dimensionless. InvalidInputError checks a then out; nonfinite arithmetic gives NoValueError.
func Exp[T float32 | float64](sig *Signature, a, out []T) error {
	if e := checkCD(sig, out, a); e != nil {
		return e
	}
	d := &dualEval[T]{}
	c, s := vectorFactors(d, sig, a, true)
	scale := d.real(d.Exp(a[0]))
	return elementOutput(d, a, out, d.mul(scale, c), func(x T) T { return d.mul(scale, d.mul(s, x)) })
}

func logarithmParts[T float32 | float64](d *dualEval[T], sig *Signature, a []T, e int, r, q T) (T, T) {
	if d.err != nil {
		return 0, 0
	}
	if q > 0 {
		t := d.real(d.Sqrt(q))
		norm := d.add(d.mul(r, r), q)
		return d.mul(0.5, d.real(d.Ln(norm))), d.quot(d.Atan2(t, r), t)
	}
	if q < 0 {
		t := d.real(d.Sqrt(d.neg(q)))
		if r <= t || !positiveNorm(d, sig, a, e) {
			if d.err == nil {
				d.err = &NoValueError{Reason: "outside the logarithm cone"}
			}
			return 0, 0
		}
		minus := d.real(d.Ln(d.sub(r, t)))
		plus := d.real(d.Ln(d.add(r, t)))
		return d.mul(0.5, d.add(minus, plus)), d.quot(d.real(d.Atanh(d.quot(t, r))), t)
	}
	if r <= 0 {
		d.err = &NoValueError{Reason: "a null vector requires a positive real part"}
		return 0, 0
	}
	return d.real(d.Ln(r)), d.quot(1, r)
}

// Ln computes the principal ln(r+v), using atan2 for N(v)>0 and the positive cone otherwise.
// Coefficients are dimensionless; angles are radians. InvalidInputError checks a then out;
// zero, negative reals, points outside the logarithm cone, and nonfinite arithmetic give NoValueError.
func Ln[T float32 | float64](sig *Signature, a, out []T) error {
	if err := checkCD(sig, out, a); err != nil {
		return err
	}
	m := elementMax(a)
	if m <= 0 {
		return &NoValueError{Reason: "zero has no logarithm"}
	}
	d := &dualEval[T]{}
	e := d.Exponent(m)
	r := d.real(d.Scale2(a[0], -e))
	q := vectorNorm(d, sig, a, e)
	shift := d.mul(T(e), T(math.Ln2))
	scalarPart, factor := logarithmParts(d, sig, a, e, r, q)
	scalarPart = d.add(scalarPart, shift)
	return elementOutput(d, a, out, scalarPart, func(x T) T { return d.mul(factor, d.real(d.Scale2(x, -e))) })
}

// Powf computes exp(p*ln(a)) for dimensionless a,p, including the logarithm domain when p=0.
// InvalidInputError checks a,p,out in order; logarithm domain or arithmetic failures give NoValueError.
func Powf[T float32 | float64](sig *Signature, a []T, p T, out []T) error {
	if e := checkElement(sig, "a", a); e != nil {
		return e
	}
	d := &dualEval[T]{}
	if !d.IsValid(p) {
		return &InvalidInputError{Name: "p", Reason: "must be finite"}
	}
	if e := checkOut(out, sig.Dim()); e != nil {
		return e
	}
	var logarithm [64]T
	work := logarithm[:sig.Dim()]
	if e := Ln(sig, a, work); e != nil {
		return e
	}
	for i, x := range work {
		work[i] = d.mul(p, x)
		if d.err != nil {
			return d.err
		}
	}
	return Exp(sig, work, out)
}

func elementTrig[T float32 | float64](sig *Signature, a, out []T, hyper, odd bool) error {
	if e := checkCD(sig, out, a); e != nil {
		return e
	}
	d := &dualEval[T]{}
	var sr, cr T
	if hyper {
		sr = d.real(d.Sinh(a[0]))
		cr = d.real(d.Cosh(a[0]))
	} else {
		sr = d.real(d.Sin(a[0]))
		cr = d.real(d.Cos(a[0]))
	}
	scalarPart, derivative := sr, cr
	if !odd {
		scalarPart, derivative = cr, sr
		if !hyper {
			derivative = d.neg(sr)
		}
	}
	if d.err != nil {
		return d.err
	}
	c, s := vectorFactors(d, sig, a, hyper)
	return elementOutput(d, a, out, d.mul(scalarPart, c), func(x T) T { return d.mul(derivative, d.mul(s, x)) })
}

// Sin computes sin(r+v)=sin(r)C+cos(r)S*v, with r in radians and scaled N(v).
// InvalidInputError checks a then out; nonfinite arithmetic gives NoValueError.
func Sin[T float32 | float64](sig *Signature, a, out []T) error {
	return elementTrig(sig, a, out, false, true)
}

// Cos computes cos(r+v)=cos(r)C-sin(r)S*v, with r in radians and scaled N(v).
// InvalidInputError checks a then out; nonfinite arithmetic gives NoValueError.
func Cos[T float32 | float64](sig *Signature, a, out []T) error {
	return elementTrig(sig, a, out, false, false)
}

// Sinh computes sinh(r+v)=sinh(r)C+cosh(r)S*v, with dimensionless coefficients.
// InvalidInputError checks a then out; nonfinite arithmetic gives NoValueError.
func Sinh[T float32 | float64](sig *Signature, a, out []T) error {
	return elementTrig(sig, a, out, true, true)
}

// Cosh computes cosh(r+v)=cosh(r)C+sinh(r)S*v, with dimensionless coefficients.
// InvalidInputError checks a then out; nonfinite arithmetic gives NoValueError.
func Cosh[T float32 | float64](sig *Signature, a, out []T) error {
	return elementTrig(sig, a, out, true, false)
}

// elementOutput preserves the tail and stops before writing a failing component.
func elementOutput[T float32 | float64](d *dualEval[T], a, out []T, first T, vector func(T) T) error {
	if d.err != nil {
		return d.err
	}
	out[0] = first
	for i, x := range a[1:] {
		value := vector(x)
		if d.err != nil {
			return d.err
		}
		out[i+1] = value
	}
	return nil
}

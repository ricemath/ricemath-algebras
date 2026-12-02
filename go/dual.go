package algebras

// dualEval retains the first error while evaluating the Rust operation sequence.
// Every arithmetic result rounds to T before it is checked or used again.
type dualEval[T float32 | float64] struct {
	FloatArithmetic[T]
	err error
}

func dualInput[T float32 | float64](x [2]T) *dualEval[T] {
	d := &dualEval[T]{}
	if !d.IsValid(x[0]) || !d.IsValid(x[1]) {
		d.err = &InvalidInputError{Name: "x", Reason: "a coefficient is NaN or infinite"}
	}
	return d
}

func (d *dualEval[T]) checked(v T, err error) T {
	if d.err == nil {
		d.err = err
	}
	return v
}

func (d *dualEval[T]) real(v T) T   { return d.checked(scalarResult(v, true)) }
func (d *dualEval[T]) add(a, b T) T { return d.checked(d.CheckedAdd(a, b)) }
func (d *dualEval[T]) sub(a, b T) T { return d.checked(d.CheckedSub(a, b)) }
func (d *dualEval[T]) mul(a, b T) T { return d.checked(d.CheckedMul(a, b)) }
func (d *dualEval[T]) neg(a T) T    { return d.checked(d.CheckedNeg(a)) }

// quot permits an infinite denominator, as needed when cosh overflows in tanh.
func (d *dualEval[T]) quot(a, b T) T { return d.real(a / b) }

func (d *dualEval[T]) positive(a T) {
	if d.err == nil && !(a > 0) {
		d.err = &NoValueError{Reason: "the derivative does not exist or the power is not real"}
	}
}

func (d *dualEval[T]) pair(v, slope T) ([2]T, error) {
	d.real(v)
	d.real(slope)
	if d.err != nil {
		return [2]T{}, d.err
	}
	return [2]T{v, slope}, nil
}

func (d *dualEval[T]) circularRoot(a T) T {
	d.positive(d.sub(1, d.Abs(a)))
	return d.real(d.Sqrt(d.mul(d.sub(1, a), d.add(1, a))))
}

// DualSin returns [sin(a), b*cos(a)] for x=[a,b], with a in radians.
// InvalidInputError names x for nonfinite inputs; nonfinite arithmetic gives NoValueError.
func DualSin[T float32 | float64](x [2]T) ([2]T, error) {
	d := dualInput(x)
	return d.pair(d.Sin(x[0]), d.mul(x[1], d.Cos(x[0])))
}

// DualCos returns [cos(a), -(b*sin(a))] for x=[a,b], with a in radians.
// InvalidInputError names x for nonfinite inputs; nonfinite arithmetic gives NoValueError.
func DualCos[T float32 | float64](x [2]T) ([2]T, error) {
	d := dualInput(x)
	slope := d.neg(d.mul(x[1], d.Sin(x[0])))
	return d.pair(d.Cos(x[0]), slope)
}

// DualTan returns [tan(a), b*(1+tan(a)^2)] for x=[a,b], with a in radians.
// InvalidInputError names x for nonfinite inputs; intermediate/output overflow gives NoValueError.
func DualTan[T float32 | float64](x [2]T) ([2]T, error) {
	d := dualInput(x)
	t := d.real(d.Tan(x[0]))
	slope := d.mul(x[1], d.add(1, d.mul(t, t)))
	return d.pair(t, slope)
}

// DualSinh returns [sinh(a), b*cosh(a)] for dimensionless x=[a,b].
// InvalidInputError names x for nonfinite inputs; nonfinite arithmetic gives NoValueError.
func DualSinh[T float32 | float64](x [2]T) ([2]T, error) {
	d := dualInput(x)
	v := d.real(d.Sinh(x[0]))
	return d.pair(v, d.mul(x[1], d.real(d.Cosh(x[0]))))
}

// DualCosh returns [cosh(a), b*sinh(a)] for dimensionless x=[a,b].
// InvalidInputError names x for nonfinite inputs; nonfinite arithmetic gives NoValueError.
func DualCosh[T float32 | float64](x [2]T) ([2]T, error) {
	d := dualInput(x)
	v := d.real(d.Cosh(x[0]))
	return d.pair(v, d.mul(x[1], d.real(d.Sinh(x[0]))))
}

// DualTanh returns [tanh(a), b*h*h], h=1/cosh(a), for dimensionless x=[a,b].
// Overflow of cosh gives h=0. InvalidInputError names x for nonfinite inputs;
// other nonfinite arithmetic gives NoValueError.
func DualTanh[T float32 | float64](x [2]T) ([2]T, error) {
	d := dualInput(x)
	h := d.quot(1, d.Cosh(x[0]))
	v := d.real(d.Tanh(x[0]))
	return d.pair(v, d.mul(x[1], d.mul(h, h)))
}

// DualAtan returns [atan(a), b/(1+a*a)] for dimensionless x=[a,b], in radians.
// Reciprocal scaling avoids square overflow. InvalidInputError names x for
// nonfinite inputs; nonfinite arithmetic gives NoValueError.
func DualAtan[T float32 | float64](x [2]T) ([2]T, error) {
	d := dualInput(x)
	a, b := x[0], x[1]
	var slope T
	if d.Abs(a) <= 1 {
		slope = d.quot(1, d.add(1, d.mul(a, a)))
	} else {
		s := d.quot(1, a)
		sq := d.mul(s, s)
		slope = d.quot(sq, d.add(1, sq))
	}
	v := d.real(d.Atan(a))
	return d.pair(v, d.mul(b, slope))
}

// DualSqrt returns [sqrt(a), b/(2*sqrt(a))] for dimensionless x=[a,b].
// InvalidInputError names x for nonfinite inputs; a<=0 or nonfinite arithmetic gives NoValueError.
func DualSqrt[T float32 | float64](x [2]T) ([2]T, error) {
	d := dualInput(x)
	d.positive(x[0])
	s := d.real(d.Sqrt(x[0]))
	return d.pair(s, d.quot(x[1], d.mul(2, s)))
}

// DualPowf returns [v, b*(p*(v/a))], v=a^p, for dimensionless x=[a,b] and p.
// InvalidInputError checks x then p for finiteness; a<=0 or nonfinite arithmetic gives NoValueError.
func DualPowf[T float32 | float64](x [2]T, p T) ([2]T, error) {
	d := dualInput(x)
	if d.err == nil && !d.IsValid(p) {
		d.err = &InvalidInputError{Name: "p", Reason: "must be finite"}
	}
	d.positive(x[0])
	v := d.real(d.Powf(x[0], p))
	slope := d.mul(x[1], d.mul(p, d.quot(v, x[0])))
	return d.pair(v, slope)
}

// DualAsin returns [atan2(a,r), b/r], r=sqrt((1-a)*(1+a)), in radians for dimensionless x=[a,b].
// InvalidInputError names x for nonfinite inputs; |a|>=1 or nonfinite arithmetic gives NoValueError.
func DualAsin[T float32 | float64](x [2]T) ([2]T, error) {
	d := dualInput(x)
	r := d.circularRoot(x[0])
	v := d.real(d.Atan2(x[0], r))
	return d.pair(v, d.quot(x[1], r))
}

// DualAcos returns [atan2(r,a), -(b/r)], r=sqrt((1-a)*(1+a)), in radians for dimensionless x=[a,b].
// InvalidInputError names x for nonfinite inputs; |a|>=1 or nonfinite arithmetic gives NoValueError.
func DualAcos[T float32 | float64](x [2]T) ([2]T, error) {
	d := dualInput(x)
	r := d.circularRoot(x[0])
	v := d.real(d.Atan2(r, x[0]))
	return d.pair(v, d.neg(d.quot(x[1], r)))
}

// DualAsinh returns [asinh(a), b/hypot(1,a)] for dimensionless x=[a,b].
// Stable log1p and large-input logarithms avoid overflow. InvalidInputError names
// x for nonfinite inputs; nonfinite arithmetic gives NoValueError.
func DualAsinh[T float32 | float64](x [2]T) ([2]T, error) {
	d := dualInput(x)
	a, b := x[0], x[1]
	t := d.Abs(a)
	h := d.real(d.Hypot(1, t))
	var v T
	if t > d.quot(1, d.Sqrt(d.Epsilon())) {
		v = d.add(d.real(d.Ln(t)), d.real(d.Ln(2)))
	} else {
		q := d.quot(t, d.add(1, h))
		v = d.real(d.Ln1p(d.add(t, d.mul(t, q))))
	}
	if t <= 0 {
		v = a
	} else if a < 0 {
		v = d.neg(v)
	}
	return d.pair(v, d.quot(b, h))
}

// DualAcosh returns [acosh(a), b/sqrt(a*a-1)] for dimensionless x=[a,b].
// Scaled branches avoid overflow. InvalidInputError names x for nonfinite inputs;
// a<=1 or nonfinite arithmetic gives NoValueError.
func DualAcosh[T float32 | float64](x [2]T) ([2]T, error) {
	d := dualInput(x)
	a, b := x[0], x[1]
	d.positive(d.sub(a, 1))
	var v, slope T
	if a > d.quot(1, d.Sqrt(d.Epsilon())) {
		s := d.quot(1, a)
		r := d.circularRoot(s)
		v = d.add(d.real(d.Ln(a)), d.real(d.Ln(2)))
		slope = d.quot(d.quot(b, a), r)
	} else {
		u := d.sub(a, 1)
		r := d.mul(d.Sqrt(u), d.Sqrt(d.add(a, 1)))
		v = d.real(d.Ln1p(d.add(u, r)))
		slope = d.quot(b, r)
	}
	return d.pair(v, slope)
}

// DualAtanh returns [atanh(a), (b/(1+|a|))/(1-|a|)] for dimensionless x=[a,b].
// InvalidInputError names x for nonfinite inputs; |a|>=1 or nonfinite arithmetic gives NoValueError.
func DualAtanh[T float32 | float64](x [2]T) ([2]T, error) {
	d := dualInput(x)
	t := d.Abs(x[0])
	d.positive(d.sub(1, t))
	slope := d.quot(d.quot(x[1], d.add(1, t)), d.sub(1, t))
	return d.pair(d.real(d.Atanh(x[0])), slope)
}

// DualExpM1 returns [expm1(a), b*exp(a)] for dimensionless x=[a,b].
// InvalidInputError names x for nonfinite inputs; nonfinite intermediates, even
// exp(a) with a zero seed, or nonfinite outputs give NoValueError.
func DualExpM1[T float32 | float64](x [2]T) ([2]T, error) {
	d := dualInput(x)
	v := d.real(d.ExpM1(x[0]))
	return d.pair(v, d.mul(x[1], d.real(d.Exp(x[0]))))
}

// DualLn1p returns [ln(1+a), b/(1+a)] for dimensionless x=[a,b].
// InvalidInputError names x for nonfinite inputs; a<=-1 or nonfinite arithmetic gives NoValueError.
func DualLn1p[T float32 | float64](x [2]T) ([2]T, error) {
	d := dualInput(x)
	denom := d.add(1, x[0])
	d.positive(denom)
	v := d.real(d.Ln1p(x[0]))
	return d.pair(v, d.quot(x[1], denom))
}

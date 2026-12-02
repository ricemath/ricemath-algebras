package algebras

func splitFloatInput[T float32 | float64](name string, z [2]T) *dualEval[T] {
	return &dualEval[T]{err: checkElement(sigSplitComplex, name, z[:])}
}

// SplitPolar returns [sqrt((a-b)(a+b)), log1p(2b/(a-b))/2], in coefficient units and unitless rapidity.
// Nonfinite z gives InvalidInputError:z; a <= |b| or overflow gives ErrNoValue.
func SplitPolar[T float32 | float64](z [2]T) ([2]T, error) {
	d := splitFloatInput("z", z)
	a, b := z[0], z[1]
	if d.err != nil {
		return [2]T{}, d.err
	}
	if a <= d.Abs(b) {
		return [2]T{}, &NoValueError{Reason: "z must lie in the right sector"}
	}
	difference, sum := d.sub(a, b), d.add(a, b)
	rho := d.mul(d.Sqrt(difference), d.Sqrt(sum))
	ratio := d.quot(d.mul(2, b), difference)
	return d.pair(rho, d.mul(.5, d.Ln1p(ratio)))
}

var sigSplitComplex = &Signature{gammas: []int8{1}}

// SplitFromPolar returns [rho*cosh(phi), rho*sinh(phi)] in rho's units; phi is unitless.
// InvalidInputError checks finite nonnegative rho, then finite phi; overflow gives ErrNoValue.
func SplitFromPolar[T float32 | float64](rho, phi T) ([2]T, error) {
	d := &dualEval[T]{}
	if !d.IsValid(rho) || rho < 0 {
		return [2]T{}, &InvalidInputError{Name: "rho", Reason: "must be finite and nonnegative"}
	}
	if !d.IsValid(phi) {
		return [2]T{}, &InvalidInputError{Name: "phi", Reason: "must be finite"}
	}
	return d.pair(d.mul(rho, d.Cosh(phi)), d.mul(rho, d.Sinh(phi)))
}

// ToNullBasis returns [a+b,a-b] in coefficient units; nonfinite z gives InvalidInputError:z, overflow ErrNoValue.
func ToNullBasis[T int64 | float32 | float64](z [2]T) ([2]T, error) {
	d := splitInput(sigSplitComplex, "z", z[:])
	out := [2]T{d.add(z[0], z[1]), d.sub(z[0], z[1])}
	if d.err != nil {
		return [2]T{}, d.err
	}
	return out, nil
}

// FromNullBasis returns [(p0+p1)/2,(p0-p1)/2] in coefficient units; nonfinite p gives InvalidInputError:p, overflow ErrNoValue.
func FromNullBasis[T float32 | float64](p [2]T) ([2]T, error) {
	d := splitFloatInput("p", p)
	sum, difference := d.add(p[0], p[1]), d.sub(p[0], p[1])
	return d.pair(d.mul(sum, .5), d.mul(difference, .5))
}

// SplitSqrt returns [r/2,b/r], r=sqrt(a+b)+sqrt(a-b), or zero for zero, in square-root coefficient units.
// Nonfinite z gives InvalidInputError:z; a < |b| or overflow gives ErrNoValue.
func SplitSqrt[T float32 | float64](z [2]T) ([2]T, error) {
	d := splitFloatInput("z", z)
	a, b := z[0], z[1]
	if d.err != nil {
		return [2]T{}, d.err
	}
	if a < d.Abs(b) {
		return [2]T{}, &NoValueError{Reason: "z must lie in the closed right sector"}
	}
	s, difference := d.add(a, b), d.sub(a, b)
	r := d.add(d.Sqrt(s), d.Sqrt(difference))
	if d.err != nil {
		return [2]T{}, d.err
	}
	if r <= 0 {
		return [2]T{}, nil
	}
	imaginary := d.quot(b, r)
	return d.pair(d.mul(r, .5), imaginary)
}

// SplitSin returns [sin(a)cos(b),cos(a)sin(b)] for unitless z (radians); nonfinite z gives InvalidInputError:z, overflow ErrNoValue.
func SplitSin[T float32 | float64](z [2]T) ([2]T, error) {
	d := splitFloatInput("z", z)
	return d.pair(d.mul(d.Sin(z[0]), d.Cos(z[1])), d.mul(d.Cos(z[0]), d.Sin(z[1])))
}

// SplitCos returns [cos(a)cos(b),-sin(a)sin(b)] for unitless z (radians); nonfinite z gives InvalidInputError:z, overflow ErrNoValue.
func SplitCos[T float32 | float64](z [2]T) ([2]T, error) {
	d := splitFloatInput("z", z)
	scalarPart := d.mul(d.Cos(z[0]), d.Cos(z[1]))
	return d.pair(scalarPart, d.neg(d.mul(d.Sin(z[0]), d.Sin(z[1]))))
}

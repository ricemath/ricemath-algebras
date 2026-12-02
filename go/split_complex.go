package algebras

// SplitPolar returns [sqrt((a-b)(a+b)), log1p(2b/(a-b))/2].
// Radius keeps coefficient units; rapidity is unitless. Nonfinite z gives
// InvalidInputError naming z; a <= |b| or overflow gives ErrNoValue.
func SplitPolar[T float32 | float64](z [2]T) ([2]T, error) {
	if e := checkElement(sigSplitComplex, "z", z[:]); e != nil {
		return [2]T{}, e
	}
	d := &dualEval[T]{}
	a, b := z[0], z[1]
	if a <= d.Abs(b) {
		return [2]T{}, &NoValueError{Reason: "z must lie in the right sector"}
	}
	difference := d.sub(a, b)
	sum := d.add(a, b)
	rho := d.mul(d.Sqrt(difference), d.Sqrt(sum))
	numerator := d.mul(2, b)
	ratio := d.quot(numerator, difference)
	phi := d.mul(.5, d.Ln1p(ratio))
	return d.pair(rho, phi)
}

var sigSplitComplex = &Signature{gammas: []int8{1}}

// SplitFromPolar returns [rho*cosh(phi), rho*sinh(phi)] in rho's units.
// Nonfinite or negative rho gives InvalidInputError naming rho, then nonfinite
// unitless phi names phi; overflow gives ErrNoValue.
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

// ToNullBasis returns [a+b,a-b], preserving coefficient units.
// Nonfinite z gives InvalidInputError naming z; overflow gives ErrNoValue.
func ToNullBasis[T int64 | float32 | float64](z [2]T) ([2]T, error) {
	d := splitInput(sigSplitComplex, "z", z[:])
	out := [2]T{d.add(z[0], z[1]), d.sub(z[0], z[1])}
	if d.err != nil {
		return [2]T{}, d.err
	}
	return out, nil
}

// FromNullBasis returns [(p0+p1)/2,(p0-p1)/2], preserving coefficient units.
// Nonfinite p gives InvalidInputError naming p; intermediate overflow gives ErrNoValue.
func FromNullBasis[T float32 | float64](p [2]T) ([2]T, error) {
	if e := checkElement(sigSplitComplex, "p", p[:]); e != nil {
		return [2]T{}, e
	}
	d := &dualEval[T]{}
	sum, difference := d.add(p[0], p[1]), d.sub(p[0], p[1])
	return d.pair(d.mul(sum, .5), d.mul(difference, .5))
}

// SplitSqrt returns [(sqrt(a+b)+sqrt(a-b))/2,b/(sqrt(a+b)+sqrt(a-b))],
// with zero mapped to zero and square-root coefficient units.
// Nonfinite z gives InvalidInputError naming z; a < |b| or overflow gives ErrNoValue.
func SplitSqrt[T float32 | float64](z [2]T) ([2]T, error) {
	if e := checkElement(sigSplitComplex, "z", z[:]); e != nil {
		return [2]T{}, e
	}
	d := &dualEval[T]{}
	a, b := z[0], z[1]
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

// SplitSin returns [sin(a)cos(b),cos(a)sin(b)] for unitless z (radians).
// Nonfinite z gives InvalidInputError naming z; overflow gives ErrNoValue.
func SplitSin[T float32 | float64](z [2]T) ([2]T, error) {
	if e := checkElement(sigSplitComplex, "z", z[:]); e != nil {
		return [2]T{}, e
	}
	d := &dualEval[T]{}
	return d.pair(d.mul(d.Sin(z[0]), d.Cos(z[1])), d.mul(d.Cos(z[0]), d.Sin(z[1])))
}

// SplitCos returns [cos(a)cos(b),-sin(a)sin(b)] for unitless z (radians).
// Nonfinite z gives InvalidInputError naming z; overflow gives ErrNoValue.
func SplitCos[T float32 | float64](z [2]T) ([2]T, error) {
	if e := checkElement(sigSplitComplex, "z", z[:]); e != nil {
		return [2]T{}, e
	}
	d := &dualEval[T]{}
	scalarPart := d.mul(d.Cos(z[0]), d.Cos(z[1]))
	return d.pair(scalarPart, d.neg(d.mul(d.Sin(z[0]), d.Sin(z[1]))))
}

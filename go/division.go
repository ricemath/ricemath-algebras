package algebras

// Inverse computes a*/N(a) with power-of-two scaling, in reciprocal coefficient units.
// InvalidInput checks a then out; zero element, zero norm or nonfinite arithmetic gives NoValue.
func Inverse[T float32 | float64](sig *Signature, a, out []T) error {
	if e := checkElement(sig, "a", a); e != nil {
		return e
	}
	if e := checkOut(out, sig.Dim()); e != nil {
		return e
	}
	f := FloatArithmetic[T]{}
	var m T
	for _, v := range a {
		if f.Abs(v) > m {
			m = f.Abs(v)
		}
	}
	if m == 0 {
		return &NoValueError{Reason: "the element is 0"}
	}
	e := -f.Exponent(m)
	var scaled [64]T
	y := scaled[:sig.Dim()]
	for i, v := range a {
		y[i] = f.Scale2(v, e)
	}
	n, err := Norm(sig, y)
	if err != nil {
		return err
	}
	if n == 0 {
		return &NoValueError{Reason: "the norm is 0"}
	}
	for i, v := range y {
		if i != 0 {
			v, err = f.CheckedNeg(v)
			if err != nil {
				return err
			}
		}
		q, err := scalarResult(v/n, true)
		if err != nil {
			return err
		}
		value, err := scalarResult(f.Scale2(q, e), true)
		if err != nil {
			return err
		}
		out[i] = value
	}
	return nil
}

// DivRight computes a*Inverse(b), in coefficient-ratio units.
// InvalidInput checks a,b,out in order; inversion or product failure gives NoValue.
func DivRight[T float32 | float64](sig *Signature, a, b, out []T) error {
	return quotient(sig, a, b, out, false)
}

// DivLeft computes Inverse(b)*a, in coefficient-ratio units.
// InvalidInput checks a,b,out in order; inversion or product failure gives NoValue.
func DivLeft[T float32 | float64](sig *Signature, a, b, out []T) error {
	return quotient(sig, a, b, out, true)
}

func quotient[T float32 | float64](sig *Signature, a, b, out []T, left bool) error {
	if e := checkCD(sig, out, a, b); e != nil {
		return e
	}
	var storage [64]T
	inv := storage[:sig.Dim()]
	if e := Inverse(sig, b, inv); e != nil {
		return e
	}
	if left {
		return Mul(sig, inv, a, out)
	}
	return Mul(sig, a, inv, out)
}

// Commutator computes a*b-b*a, in coefficient-product units.
// InvalidInput checks a,b,out in order; checked product or difference failure gives NoValue.
func Commutator[T int64 | float32 | float64](sig *Signature, a, b, out []T) error {
	if e := checkCD(sig, out, a, b); e != nil {
		return e
	}
	var ab, ba [64]T
	if e := Mul(sig, a, b, ab[:]); e != nil {
		return e
	}
	if e := Mul(sig, b, a, ba[:]); e != nil {
		return e
	}
	return divisionDifference(sig, ab[:], ba[:], out)
}

// Associator computes (a*b)*c-a*(b*c), in triple coefficient-product units.
// InvalidInput checks a,b,c,out in order; checked product or difference failure gives NoValue.
func Associator[T int64 | float32 | float64](sig *Signature, a, b, c, out []T) error {
	if e := checkDivisionTriple(sig, a, b, c, out, [3]string{"a", "b", "c"}); e != nil {
		return e
	}
	var ab, bc, left, right [64]T
	if e := Mul(sig, a, b, ab[:]); e != nil {
		return e
	}
	if e := Mul(sig, ab[:sig.Dim()], c, left[:]); e != nil {
		return e
	}
	if e := Mul(sig, b, c, bc[:]); e != nil {
		return e
	}
	if e := Mul(sig, a, bc[:sig.Dim()], right[:]); e != nil {
		return e
	}
	return divisionDifference(sig, left[:], right[:], out)
}

func checkDivisionTriple[T int64 | float32 | float64](sig *Signature, a, b, c, out []T, names [3]string) error {
	for i, v := range [3][]T{a, b, c} {
		if e := checkElement(sig, names[i], v); e != nil {
			return e
		}
	}
	return checkOut(out, sig.Dim())
}

func divisionDifference[T int64 | float32 | float64](sig *Signature, left, right, out []T) error {
	for i := 0; i < sig.Dim(); i++ {
		v, e := (Arithmetic[T]{}).CheckedSub(left[i], right[i])
		if e != nil {
			return e
		}
		out[i] = v
	}
	return nil
}

// MoufangLeft computes z*(x*(z*y))-((z*x)*z)*y, in fourth coefficient-product units.
// InvalidInput checks x,y,z,out in order; checked product or difference failure gives NoValue.
func MoufangLeft[T int64 | float32 | float64](sig *Signature, x, y, z, out []T) error {
	if e := checkDivisionTriple(sig, x, y, z, out, [3]string{"x", "y", "z"}); e != nil {
		return e
	}
	var zy, xzy, left, zx, zxz, right [64]T
	n := sig.Dim()
	if e := Mul(sig, z, y, zy[:]); e != nil {
		return e
	}
	if e := Mul(sig, x, zy[:n], xzy[:]); e != nil {
		return e
	}
	if e := Mul(sig, z, xzy[:n], left[:]); e != nil {
		return e
	}
	if e := Mul(sig, z, x, zx[:]); e != nil {
		return e
	}
	if e := Mul(sig, zx[:n], z, zxz[:]); e != nil {
		return e
	}
	if e := Mul(sig, zxz[:n], y, right[:]); e != nil {
		return e
	}
	return divisionDifference(sig, left[:], right[:], out)
}

// MoufangRight computes x*(z*(y*z))-((x*z)*y)*z, in fourth coefficient-product units.
// InvalidInput checks x,y,z,out in order; checked product or difference failure gives NoValue.
func MoufangRight[T int64 | float32 | float64](sig *Signature, x, y, z, out []T) error {
	if e := checkDivisionTriple(sig, x, y, z, out, [3]string{"x", "y", "z"}); e != nil {
		return e
	}
	var yz, zyz, left, xz, xzy, right [64]T
	n := sig.Dim()
	if e := Mul(sig, y, z, yz[:]); e != nil {
		return e
	}
	if e := Mul(sig, z, yz[:n], zyz[:]); e != nil {
		return e
	}
	if e := Mul(sig, x, zyz[:n], left[:]); e != nil {
		return e
	}
	if e := Mul(sig, x, z, xz[:]); e != nil {
		return e
	}
	if e := Mul(sig, xz[:n], y, xzy[:]); e != nil {
		return e
	}
	if e := Mul(sig, xzy[:n], z, right[:]); e != nil {
		return e
	}
	return divisionDifference(sig, left[:], right[:], out)
}

// MoufangMiddle computes (z*x)*(y*z)-(z*(x*y))*z, in fourth coefficient-product units.
// InvalidInput checks x,y,z,out in order; checked product or difference failure gives NoValue.
func MoufangMiddle[T int64 | float32 | float64](sig *Signature, x, y, z, out []T) error {
	if e := checkDivisionTriple(sig, x, y, z, out, [3]string{"x", "y", "z"}); e != nil {
		return e
	}
	var zx, yz, left, xy, zxy, right [64]T
	n := sig.Dim()
	if e := Mul(sig, z, x, zx[:]); e != nil {
		return e
	}
	if e := Mul(sig, y, z, yz[:]); e != nil {
		return e
	}
	if e := Mul(sig, zx[:n], yz[:n], left[:]); e != nil {
		return e
	}
	if e := Mul(sig, x, y, xy[:]); e != nil {
		return e
	}
	if e := Mul(sig, z, xy[:n], zxy[:]); e != nil {
		return e
	}
	if e := Mul(sig, zxy[:n], z, right[:]); e != nil {
		return e
	}
	return divisionDifference(sig, left[:], right[:], out)
}

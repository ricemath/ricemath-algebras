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
	return divisionDefect(sig, [][]T{a, b}, []string{"a", "b"}, out, 0, [2]int{0, 1}, [2]int{1, 0})
}

// Associator computes (a*b)*c-a*(b*c), in triple coefficient-product units.
// InvalidInput checks a,b,c,out in order; checked product or difference failure gives NoValue.
func Associator[T int64 | float32 | float64](sig *Signature, a, b, c, out []T) error {
	return divisionDefect(sig, [][]T{a, b, c}, []string{"a", "b", "c"}, out, 1,
		[2]int{0, 1}, [2]int{3, 2}, [2]int{1, 2}, [2]int{0, 5})
}

// MoufangLeft computes z*(x*(z*y))-((z*x)*z)*y, in fourth coefficient-product units.
// InvalidInput checks x,y,z,out in order; checked product or difference failure gives NoValue.
func MoufangLeft[T int64 | float32 | float64](sig *Signature, x, y, z, out []T) error {
	return divisionDefect(sig, [][]T{x, y, z}, []string{"x", "y", "z"}, out, 2,
		[2]int{2, 1}, [2]int{0, 3}, [2]int{2, 4}, [2]int{2, 0}, [2]int{6, 2}, [2]int{7, 1})
}

// MoufangRight computes x*(z*(y*z))-((x*z)*y)*z, in fourth coefficient-product units.
// InvalidInput checks x,y,z,out in order; checked product or difference failure gives NoValue.
func MoufangRight[T int64 | float32 | float64](sig *Signature, x, y, z, out []T) error {
	return divisionDefect(sig, [][]T{x, y, z}, []string{"x", "y", "z"}, out, 2,
		[2]int{1, 2}, [2]int{2, 3}, [2]int{0, 4}, [2]int{0, 2}, [2]int{6, 1}, [2]int{7, 2})
}

// MoufangMiddle computes (z*x)*(y*z)-(z*(x*y))*z, in fourth coefficient-product units.
// InvalidInput checks x,y,z,out in order; checked product or difference failure gives NoValue.
func MoufangMiddle[T int64 | float32 | float64](sig *Signature, x, y, z, out []T) error {
	return divisionDefect(sig, [][]T{x, y, z}, []string{"x", "y", "z"}, out, 2,
		[2]int{2, 0}, [2]int{1, 2}, [2]int{3, 4}, [2]int{0, 1}, [2]int{2, 6}, [2]int{7, 2})
}

// Operand indices name the inputs first, then each product in evaluation order.
// left selects a product; the last product is the right side of the difference.
func divisionDefect[T int64 | float32 | float64](sig *Signature, args [][]T, names []string, out []T, left int, products ...[2]int) error {
	var operands [9][]T
	for i, a := range args {
		if e := checkElement(sig, names[i], a); e != nil {
			return e
		}
		operands[i] = a
	}
	if e := checkOut(out, sig.Dim()); e != nil {
		return e
	}
	var storage [6][64]T
	for i, pair := range products {
		p := storage[i][:sig.Dim()]
		if e := Mul(sig, operands[pair[0]], operands[pair[1]], p); e != nil {
			return e
		}
		operands[len(args)+i] = p
	}
	for i, v := range storage[left][:sig.Dim()] {
		d, e := (Arithmetic[T]{}).CheckedSub(v, storage[len(products)-1][i])
		if e != nil {
			return e
		}
		out[i] = d
	}
	return nil
}

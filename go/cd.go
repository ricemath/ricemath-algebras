package algebras

// BasisProduct returns s,k where e_i e_j = s e_k and k=i xor j, dimensionless.
// InvalidInput names i then j when outside [0,Dim()).
func BasisProduct(sig *Signature, i, j int) (int8, int, error) {
	for _, v := range []struct {
		name  string
		index int
	}{{"i", i}, {"j", j}} {
		if v.index < 0 || v.index >= sig.Dim() {
			return 0, 0, &InvalidInputError{Name: v.name, Reason: "must be below the dimension of the signature"}
		}
	}
	return sign(sig, i, j), i ^ j, nil
}

func sign(sig *Signature, x, y int) int8 {
	s := int8(1)
	for k := sig.Levels(); k > 0; k-- {
		h := 1 << (k - 1)
		xh, yh := x&h != 0, y&h != 0
		x, y = x&(h-1), y&(h-1)
		if xh {
			if yh {
				s *= sig.gamma(k)
			}
			if y != 0 {
				s = -s
			}
		}
		if yh {
			x, y = y, x
		}
		if s == 0 {
			return 0
		}
	}
	return s
}

func addSigned[T int64 | float32 | float64](acc T, s int8, v T) (T, error) {
	a := Arithmetic[T]{}
	switch s {
	case 1:
		return a.CheckedAdd(acc, v)
	case -1:
		return a.CheckedSub(acc, v)
	default:
		return acc, nil
	}
}

// Mul computes out_(i xor j) += s(i,j)*a_i*b_j in ascending i,j order, dimensionless.
// InvalidInput checks a,b,out in order; arithmetic overflow returns NoValue. Output suffix is preserved.
func Mul[T int64 | float32 | float64](sig *Signature, a, b, out []T) error {
	if e := checkElement(sig, "a", a); e != nil {
		return e
	}
	if e := checkElement(sig, "b", b); e != nil {
		return e
	}
	if e := checkOut(out, sig.Dim()); e != nil {
		return e
	}
	var acc [64]T
	for i, ai := range a {
		for j, bj := range b {
			s := sign(sig, i, j)
			if s == 0 {
				continue
			}
			p, e := (Arithmetic[T]{}).CheckedMul(ai, bj)
			if e != nil {
				return e
			}
			acc[i^j], e = addSigned(acc[i^j], s, p)
			if e != nil {
				return e
			}
		}
	}
	copy(out, acc[:sig.Dim()])
	return nil
}

// Conj computes a*=(a_0,-a_1,...), dimensionless; InvalidInput checks a then out.
// Negation overflow returns NoValue; output suffix is preserved.
func Conj[T int64 | float32 | float64](sig *Signature, a, out []T) error {
	if e := checkElement(sig, "a", a); e != nil {
		return e
	}
	if e := checkOut(out, sig.Dim()); e != nil {
		return e
	}
	for i, v := range a {
		if i == 0 {
			out[i] = v
		} else {
			n, e := (Arithmetic[T]{}).CheckedNeg(v)
			if e != nil {
				return e
			}
			out[i] = n
		}
	}
	return nil
}

// Norm computes sum_i w_i*a_i^2, w_i=product(-gamma_k) over set bits of i, dimensionless.
// InvalidInput checks a; squaring or accumulation overflow returns NoValue. Zero weights skip squaring.
func Norm[T int64 | float32 | float64](sig *Signature, a []T) (T, error) {
	if e := checkElement(sig, "a", a); e != nil {
		return 0, e
	}
	var acc T
	for i, v := range a {
		w := sig.weight(i)
		if w != 0 {
			p, e := (Arithmetic[T]{}).CheckedMul(v, v)
			if e != nil {
				return 0, e
			}
			acc, e = addSigned(acc, w, p)
			if e != nil {
				return 0, e
			}
		}
	}
	return acc, nil
}

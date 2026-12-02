package algebras

// BasisProduct returns dimensionless s,k with e_i*e_j=s*e_k, k=i xor j; InvalidInput checks i then j.
func BasisProduct(sig *Signature, i, j int) (int8, int, error) {
	for n, v := range []int{i, j} {
		if v < 0 || v >= sig.Dim() {
			return 0, 0, &InvalidInputError{Name: []string{"i", "j"}[n], Reason: "must be below the dimension of the signature"}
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
				s *= sig.gammas[k-1]
			}
			if y != 0 {
				s = -s
			}
		}
		if yh {
			x, y = y, x
		}
	}
	return s
}

// Mul computes out_(i xor j) += s(i,j)*a_i*b_j in ascending i,j order, dimensionless.
// InvalidInput checks a,b,out in order; arithmetic overflow returns NoValue. Output suffix is preserved.
func Mul[T int64 | float32 | float64](sig *Signature, a, b, out []T) error {
	if e := checkCD(sig, out, a, b); e != nil {
		return e
	}
	var acc [64]T
	for i, ai := range a {
		for j, bj := range b {
			s := sign(sig, i, j)
			if s == 0 {
				continue
			}
			n, e := signedProduct(acc[i^j], s, ai, bj)
			if e != nil {
				return e
			}
			acc[i^j] = n
		}
	}
	copy(out, acc[:sig.Dim()])
	return nil
}

// Conj computes dimensionless a*=(a_0,-a_1,...); InvalidInput checks a,out, and negation overflow gives NoValue.
func Conj[T int64 | float32 | float64](sig *Signature, a, out []T) error {
	if e := checkCD(sig, out, a); e != nil {
		return e
	}
	out[0] = a[0]
	for i, v := range a[1:] {
		n, e := (Arithmetic[T]{}).CheckedNeg(v)
		if e != nil {
			return e
		}
		out[i+1] = n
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
		w := int8(1)
		for k, g := range sig.gammas {
			if i&(1<<k) != 0 {
				w *= -g
			}
		}
		if w != 0 {
			n, e := signedProduct(acc, w, v, v)
			if e != nil {
				return 0, e
			}
			acc = n
		}
	}
	return acc, nil
}

func signedProduct[T int64 | float32 | float64](acc T, s int8, a, b T) (T, error) {
	p, e := (Arithmetic[T]{}).CheckedMul(a, b)
	if e != nil {
		return 0, e
	}
	if s < 0 {
		return (Arithmetic[T]{}).CheckedSub(acc, p)
	}
	return (Arithmetic[T]{}).CheckedAdd(acc, p)
}

func checkCD[T int64 | float32 | float64](s *Signature, out []T, args ...[]T) error {
	for i, a := range args {
		if e := checkElement(s, []string{"a", "b"}[i], a); e != nil {
			return e
		}
	}
	return checkOut(out, s.Dim())
}

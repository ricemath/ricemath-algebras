package algebras

// Fast products for the quaternions, the octonions and the split octonions.
// Method: the doubling (a, b)(c, d) = (a c + g d* b, d a + b c*) with a complex product of
// 3 multiplications (12 per quaternion product, 48 per octonion product). Citation: none,
// read: none, locator: missing. Every operation is checked, so a partial sum can overflow
// although Mul does not, and the rounding error is larger than that of Mul.

type fastNum interface{ int64 | float32 | float64 }

func fastCM[T fastNum](ar Arithmetic[T], x, y [2]T) ([2]T, error) {
	a, b, c, d := x[0], x[1], y[0], y[1]
	s1, err := ar.CheckedAdd(a, b)
	if err != nil {
		return [2]T{}, err
	}
	s2, err := ar.CheckedSub(d, c)
	if err != nil {
		return [2]T{}, err
	}
	s3, err := ar.CheckedAdd(c, d)
	if err != nil {
		return [2]T{}, err
	}
	k1, err := ar.CheckedMul(c, s1)
	if err != nil {
		return [2]T{}, err
	}
	k2, err := ar.CheckedMul(a, s2)
	if err != nil {
		return [2]T{}, err
	}
	k3, err := ar.CheckedMul(b, s3)
	if err != nil {
		return [2]T{}, err
	}
	re, err := ar.CheckedSub(k1, k3)
	if err != nil {
		return [2]T{}, err
	}
	im, err := ar.CheckedAdd(k1, k2)
	return [2]T{re, im}, err
}

func fastCConj[T fastNum](ar Arithmetic[T], x [2]T) ([2]T, error) {
	n, err := ar.CheckedNeg(x[1])
	return [2]T{x[0], n}, err
}

func fastCAdd[T fastNum](ar Arithmetic[T], x, y [2]T, minus bool) ([2]T, error) {
	f := ar.CheckedAdd
	if minus {
		f = ar.CheckedSub
	}
	r0, err := f(x[0], y[0])
	if err != nil {
		return [2]T{}, err
	}
	r1, err := f(x[1], y[1])
	return [2]T{r0, r1}, err
}

func fastQM[T fastNum](ar Arithmetic[T], a, b [4]T) ([4]T, error) {
	x, y, z, w := [2]T{a[0], a[1]}, [2]T{a[2], a[3]}, [2]T{b[0], b[1]}, [2]T{b[2], b[3]}
	wc, err := fastCConj(ar, w)
	if err != nil {
		return [4]T{}, err
	}
	zc, err := fastCConj(ar, z)
	if err != nil {
		return [4]T{}, err
	}
	p1, err := fastCM(ar, x, z)
	if err != nil {
		return [4]T{}, err
	}
	p2, err := fastCM(ar, wc, y)
	if err != nil {
		return [4]T{}, err
	}
	p3, err := fastCM(ar, w, x)
	if err != nil {
		return [4]T{}, err
	}
	p4, err := fastCM(ar, y, zc)
	if err != nil {
		return [4]T{}, err
	}
	lo, err := fastCAdd(ar, p1, p2, true)
	if err != nil {
		return [4]T{}, err
	}
	hi, err := fastCAdd(ar, p3, p4, false)
	return [4]T{lo[0], lo[1], hi[0], hi[1]}, err
}

func fastQConj[T fastNum](ar Arithmetic[T], a [4]T) ([4]T, error) {
	var r [4]T
	r[0] = a[0]
	for i := 1; i < 4; i++ {
		n, err := ar.CheckedNeg(a[i])
		if err != nil {
			return r, err
		}
		r[i] = n
	}
	return r, nil
}

func fastQAdd[T fastNum](ar Arithmetic[T], x, y [4]T, minus bool) ([4]T, error) {
	f := ar.CheckedAdd
	if minus {
		f = ar.CheckedSub
	}
	var r [4]T
	for i := range r {
		v, err := f(x[i], y[i])
		if err != nil {
			return r, err
		}
		r[i] = v
	}
	return r, nil
}

func fastCheck[T fastNum](levels int, a, b, out []T, body func(Arithmetic[T]) error) error {
	sig, err := SignatureStandard(levels)
	if err != nil {
		return err
	}
	if err := checkElement(sig, "a", a); err != nil {
		return err
	}
	if err := checkElement(sig, "b", b); err != nil {
		return err
	}
	if err := checkOut(out, sig.Dim()); err != nil {
		return err
	}
	return body(Arithmetic[T]{})
}

// QuaternionMul sets out = a*b for quaternions (4 coefficients each) with 12 multiplications.
// Errors: InvalidInput for a wrong length or a nonfinite value; NoValue on overflow.
func QuaternionMul[T int64 | float32 | float64](a, b, out []T) error {
	return fastCheck(2, a, b, out, func(ar Arithmetic[T]) error {
		r, err := fastQM(ar, [4]T(a), [4]T(b))
		if err == nil {
			copy(out, r[:])
		}
		return err
	})
}

func fastDouble[T fastNum](ar Arithmetic[T], g int8, a, b, out []T) error {
	a0, a1 := [4]T(a[:4]), [4]T(a[4:])
	b0, b1 := [4]T(b[:4]), [4]T(b[4:])
	// (a0, a1)(b0, b1) = (a0 b0 + g b1* a1, b1 a0 + a1 b0*)
	b1c, err := fastQConj(ar, b1)
	if err != nil {
		return err
	}
	b0c, err := fastQConj(ar, b0)
	if err != nil {
		return err
	}
	p1, err := fastQM(ar, a0, b0)
	if err != nil {
		return err
	}
	p2, err := fastQM(ar, b1c, a1)
	if err != nil {
		return err
	}
	p3, err := fastQM(ar, b1, a0)
	if err != nil {
		return err
	}
	p4, err := fastQM(ar, a1, b0c)
	if err != nil {
		return err
	}
	// g is -1 or 1: the quaternion level gamma is -1, so lo = p1 + g*p2.
	lo, err := fastQAdd(ar, p1, p2, g < 0)
	if err != nil {
		return err
	}
	hi, err := fastQAdd(ar, p3, p4, false)
	if err != nil {
		return err
	}
	copy(out, lo[:])
	copy(out[4:], hi[:])
	return nil
}

func fastOct[T fastNum](g int8, a, b, out []T) error {
	return fastCheck(3, a, b, out, func(ar Arithmetic[T]) error {
		tmp := make([]T, 8)
		if err := fastDouble(ar, g, a, b, tmp); err != nil {
			return err
		}
		copy(out, tmp)
		return nil
	})
}

// OctonionMul sets out = a*b for octonions (8 coefficients each) with 48 multiplications.
func OctonionMul[T int64 | float32 | float64](a, b, out []T) error { return fastOct(-1, a, b, out) }

// SplitOctonionMul sets out = a*b for split octonions (gammas -1, -1, 1) with 48 multiplications.
func SplitOctonionMul[T int64 | float32 | float64](a, b, out []T) error {
	return fastOct(1, a, b, out)
}

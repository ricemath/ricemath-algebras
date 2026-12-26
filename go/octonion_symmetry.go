package algebras

import "math"

// Matrix8 is a linear map of the 8-space: M[i][j] is coefficient i of M(e_j).
type Matrix8[T int64 | float32 | float64] [8][8]T

var symmetryPairs = [14][2]int{{1, 2}, {1, 3}, {1, 4}, {1, 5}, {1, 6}, {1, 7}, {2, 3}, {2, 4}, {2, 5}, {2, 6}, {2, 7}, {4, 5}, {4, 6}, {4, 7}}

func symUnit[T int64 | float32 | float64](k int) (e [8]T) {
	e[k] = 1
	return e
}

func symMul[T int64 | float32 | float64](a, b [8]T) (out [8]T, err error) {
	sig, err := SignatureStandard(3)
	if err != nil {
		return out, err
	}
	err = Mul(sig, a[:], b[:], out[:])
	return out, err
}

func symSub[T int64 | float32 | float64](a, b [8]T) (out [8]T, err error) {
	for i := range out {
		if out[i], err = (Arithmetic[T]{}).CheckedSub(a[i], b[i]); err != nil {
			return out, err
		}
	}
	return out, nil
}

func symDot[T int64 | float32 | float64](a, b [8]T) (s T, err error) {
	ar := Arithmetic[T]{}
	for i := range a {
		p, e := ar.CheckedMul(a[i], b[i])
		if e != nil {
			return 0, e
		}
		if s, err = ar.CheckedAdd(s, p); err != nil {
			return 0, err
		}
	}
	return s, nil
}

func symApply[T int64 | float32 | float64](m *Matrix8[T], x [8]T) (out [8]T, err error) {
	for i := range out {
		if out[i], err = symDot(m[i], x); err != nil {
			return out, err
		}
	}
	return out, nil
}

func symMatMul[T int64 | float32 | float64](a, b *Matrix8[T]) (out Matrix8[T], err error) {
	ar := Arithmetic[T]{}
	for i := 0; i < 8; i++ {
		for j := 0; j < 8; j++ {
			var s T
			for k := 0; k < 8; k++ {
				p, e := ar.CheckedMul(a[i][k], b[k][j])
				if e != nil {
					return out, e
				}
				if s, err = ar.CheckedAdd(s, p); err != nil {
					return out, err
				}
			}
			out[i][j] = s
		}
	}
	return out, nil
}

// DerivationMatrix returns the derivation D(x) = [[a, b], x] - 3 [a, b, x] of two octonions.
// Coefficients are dimensionless; an integer overflow returns ErrNoValue.
func DerivationMatrix[T int64 | float32 | float64](a, b [8]T) (out Matrix8[T], err error) {
	ar := Arithmetic[T]{}
	three, err := ar.CheckedAdd(2, 1)
	if err != nil {
		return out, err
	}
	ab, err := symMul(a, b)
	if err != nil {
		return out, err
	}
	ba, err := symMul(b, a)
	if err != nil {
		return out, err
	}
	c, err := symSub(ab, ba)
	if err != nil {
		return out, err
	}
	for j := 0; j < 8; j++ {
		x := symUnit[T](j)
		cx, e1 := symMul(c, x)
		xc, e2 := symMul(x, c)
		abx, e3 := symMul(ab, x)
		bx, e4 := symMul(b, x)
		if e1 != nil || e2 != nil || e3 != nil || e4 != nil {
			return out, firstErr(e1, e2, e3, e4)
		}
		abx2, err := symMul(a, bx)
		if err != nil {
			return out, err
		}
		t1, err := symSub(cx, xc)
		if err != nil {
			return out, err
		}
		t2, err := symSub(abx, abx2)
		if err != nil {
			return out, err
		}
		for i := 0; i < 8; i++ {
			p, err := ar.CheckedMul(three, t2[i])
			if err != nil {
				return out, err
			}
			if out[i][j], err = ar.CheckedSub(t1[i], p); err != nil {
				return out, err
			}
		}
	}
	return out, nil
}

func firstErr(errs ...error) error {
	for _, e := range errs {
		if e != nil {
			return e
		}
	}
	return nil
}

func symGap[T int64 | float32 | float64](m *Matrix8[T], i, j int, auto bool) (out [8]T, err error) {
	ei, ej := symUnit[T](i), symUnit[T](j)
	mi, e1 := symApply(m, ei)
	mj, e2 := symApply(m, ej)
	eij, e3 := symMul(ei, ej)
	if ferr := firstErr(e1, e2, e3); ferr != nil {
		return out, ferr
	}
	lhs, err := symApply(m, eij)
	if err != nil {
		return out, err
	}
	var rhs [8]T
	if auto {
		rhs, err = symMul(mi, mj)
		if err != nil {
			return out, err
		}
	} else {
		p, e1 := symMul(mi, ej)
		q, e2 := symMul(ei, mj)
		if ferr := firstErr(e1, e2); ferr != nil {
			return out, ferr
		}
		for k := range rhs {
			if rhs[k], err = (Arithmetic[T]{}).CheckedAdd(p[k], q[k]); err != nil {
				return out, err
			}
		}
	}
	return symSub(lhs, rhs)
}

func symCheck[T int64 | float32 | float64](m *Matrix8[T]) error {
	for i := range m {
		for _, v := range m[i] {
			if !(Arithmetic[T]{}).IsValid(v) {
				return &InvalidInputError{Name: "m", Reason: "a coefficient is not finite"}
			}
		}
	}
	return nil
}

func symAllGaps[T int64 | float32 | float64](m *Matrix8[T], auto bool) (bool, error) {
	if err := symCheck(m); err != nil {
		return false, err
	}
	for i := 0; i < 8; i++ {
		for j := 0; j < 8; j++ {
			g, err := symGap(m, i, j, auto)
			if err != nil {
				return false, err
			}
			for _, v := range g {
				if v != 0 {
					return false, nil
				}
			}
		}
	}
	return true, nil
}

func symLargest[T float32 | float64](m *Matrix8[T], auto bool) (T, error) {
	if err := symCheck(m); err != nil {
		return 0, err
	}
	var worst T
	for i := 0; i < 8; i++ {
		for j := 0; j < 8; j++ {
			g, err := symGap(m, i, j, auto)
			if err != nil {
				return 0, err
			}
			for _, v := range g {
				if a := T(math.Abs(float64(v))); a > worst {
					worst = a
				}
			}
		}
	}
	return worst, nil
}

// IsDerivation reports whether M(xy) = M(x)y + xM(y) on all basis pairs.
func IsDerivation[T int64 | float32 | float64](m *Matrix8[T]) (bool, error) {
	return symAllGaps(m, false)
}

// DerivationDefect returns the largest absolute gap of the derivation rule.
func DerivationDefect[T float32 | float64](m *Matrix8[T]) (T, error) { return symLargest(m, false) }

// IsAutomorphism reports whether M(xy) = M(x)M(y) on all basis pairs.
func IsAutomorphism[T int64 | float32 | float64](m *Matrix8[T]) (bool, error) {
	return symAllGaps(m, true)
}

// AutomorphismDefect returns the largest absolute gap of the automorphism rule.
func AutomorphismDefect[T float32 | float64](m *Matrix8[T]) (T, error) { return symLargest(m, true) }

// DerivationBasis returns the 14 matrices D(e_i, e_j) that span the derivations.
func DerivationBasis[T int64 | float32 | float64]() (out [14]Matrix8[T], err error) {
	for k, p := range symmetryPairs {
		if out[k], err = DerivationMatrix(symUnit[T](p[0]), symUnit[T](p[1])); err != nil {
			return out, err
		}
	}
	return out, nil
}

func symWord[T int64 | float32 | float64](k int, g [3][8]T) ([8]T, error) {
	switch k {
	case 0:
		return g[0], nil
	case 1:
		return g[1], nil
	case 2:
		return symMul(g[0], g[1])
	case 3:
		return g[2], nil
	case 4:
		return symMul(g[0], g[2])
	case 5:
		return symMul(g[1], g[2])
	}
	p, err := symMul(g[0], g[1])
	if err != nil {
		return p, err
	}
	return symMul(p, g[2])
}

func symTripleMatrix[T int64 | float32 | float64](u [3][8]T) (out Matrix8[T], err error) {
	base := [3][8]T{symUnit[T](1), symUnit[T](2), symUnit[T](4)}
	out[0][0] = 1
	for k := 0; k < 7; k++ {
		src, e1 := symWord(k, base)
		image, e2 := symWord(k, u)
		if ferr := firstErr(e1, e2); ferr != nil {
			return out, ferr
		}
		idx := -1
		var pivot T
		for i, v := range src {
			if v != 0 {
				idx, pivot = i, v
				break
			}
		}
		if idx < 0 {
			return out, &NoValueError{Reason: "a word of the generators is zero"}
		}
		for i, v := range image {
			if pivot != 1 {
				if v, err = (Arithmetic[T]{}).CheckedNeg(v); err != nil {
					return out, err
				}
			}
			out[i][idx] = v
		}
	}
	return out, nil
}

func symTripleGaps[T int64 | float32 | float64](u [3][8]T) (out [10]T, err error) {
	ar := Arithmetic[T]{}
	d := func(a, b [8]T) T {
		if err != nil {
			return 0
		}
		var v T
		v, err = symDot(a, b)
		return v
	}
	n := func(a [8]T) T {
		v := d(a, a)
		if err != nil {
			return 0
		}
		v, err = ar.CheckedSub(v, 1)
		return v
	}
	u12, e := symMul(u[0], u[1])
	if e != nil {
		return out, e
	}
	out = [10]T{u[0][0], u[1][0], u[2][0], d(u[0], u[1]), d(u[0], u[2]), d(u[1], u[2]), n(u[0]), n(u[1]), n(u[2]), d(u[2], u12)}
	return out, err
}

func symTripleValues[T int64 | float32 | float64](u [3][8]T) error {
	for _, r := range u {
		for _, v := range r {
			if !(Arithmetic[T]{}).IsValid(v) {
				return &InvalidInputError{Name: "u", Reason: "a coefficient is not finite"}
			}
		}
	}
	return nil
}

// AutomorphismFromTriple builds the automorphism that sends e1, e2, e4 to a basic triple u.
// The triple must be exact: unit imaginary vectors at right angles, u3 also normal to u1 u2.
func AutomorphismFromTriple[T int64 | float32 | float64](u [3][8]T) (Matrix8[T], error) {
	var none Matrix8[T]
	if err := symTripleValues(u); err != nil {
		return none, err
	}
	g, err := symTripleGaps(u)
	if err != nil {
		return none, err
	}
	for _, v := range g {
		if v != 0 {
			return none, &InvalidInputError{Name: "u", Reason: "not a basic triple of unit imaginary octonions"}
		}
	}
	return symTripleMatrix(u)
}

// AutomorphismFromTripleFloat is AutomorphismFromTriple with the tolerance tol >= 0 on each gap.
func AutomorphismFromTripleFloat[T float32 | float64](u [3][8]T, tol T) (Matrix8[T], error) {
	var none Matrix8[T]
	if !(Arithmetic[T]{}).IsValid(tol) || tol < 0 {
		return none, &InvalidInputError{Name: "tol", Reason: "must be finite and not negative"}
	}
	if err := symTripleValues(u); err != nil {
		return none, err
	}
	g, err := symTripleGaps(u)
	if err != nil {
		return none, err
	}
	for _, v := range g {
		if T(math.Abs(float64(v))) > tol {
			return none, &InvalidInputError{Name: "u", Reason: "not a basic triple of unit imaginary octonions"}
		}
	}
	return symTripleMatrix(u)
}

// symRowNorm returns the largest absolute row sum of d.
func symRowNorm[T float32 | float64](d *Matrix8[T]) (T, error) {
	ar := Arithmetic[T]{}
	var norm T
	for i := range d {
		var s T
		for _, v := range d[i] {
			var err error
			if s, err = ar.CheckedAdd(s, T(math.Abs(float64(v)))); err != nil {
				return 0, err
			}
		}
		if s > norm {
			norm = s
		}
	}
	return norm, nil
}

// ExpDerivation returns exp(d) for a derivation d and the measured automorphism defect.
// The method is scaling by a power of 2, 24 Taylor terms and repeated squaring.
func ExpDerivation[T float32 | float64](d *Matrix8[T]) (Matrix8[T], T, error) {
	var none Matrix8[T]
	if err := symCheck(d); err != nil {
		return none, 0, err
	}
	ar := Arithmetic[T]{}
	norm, err := symRowNorm(d)
	if err != nil {
		return none, 0, err
	}
	scale := 0
	for norm > 0.5 && scale < 2000 {
		norm *= 0.5
		scale++
	}
	a := *d
	for i := range a {
		for j := range a[i] {
			a[i][j] = T(math.Ldexp(float64(a[i][j]), -scale))
		}
	}
	var identity Matrix8[T]
	for i := range identity {
		identity[i][i] = 1
	}
	sum, term := identity, identity
	for k := 1; k <= 24; k++ {
		if term, err = symMatMul(&term, &a); err != nil {
			return none, 0, err
		}
		inv := 1 / T(k)
		for i := range sum {
			for j := range sum[i] {
				term[i][j] *= inv
				if sum[i][j], err = ar.CheckedAdd(sum[i][j], term[i][j]); err != nil {
					return none, 0, err
				}
			}
		}
	}
	for i := 0; i < scale; i++ {
		if sum, err = symMatMul(&sum, &sum); err != nil {
			return none, 0, err
		}
	}
	defect, err := AutomorphismDefect(&sum)
	return sum, defect, err
}

// TrialityMatrices returns the matrices of L(x) = u x, R(x) = x u and B(x) = u x u.
func TrialityMatrices[T int64 | float32 | float64](u [8]T) (out [3]Matrix8[T], err error) {
	var l, r Matrix8[T]
	for j := 0; j < 8; j++ {
		e := symUnit[T](j)
		lc, e1 := symMul(u, e)
		rc, e2 := symMul(e, u)
		if ferr := firstErr(e1, e2); ferr != nil {
			return out, ferr
		}
		for i := 0; i < 8; i++ {
			l[i][j], r[i][j] = lc[i], rc[i]
		}
	}
	b, err := symMatMul(&l, &r)
	return [3]Matrix8[T]{l, r, b}, err
}

// TrialityIdentityHolds reports whether u(xy)u = (ux)(yu) exactly (Moufang rule).
func TrialityIdentityHolds[T int64 | float32 | float64](u, x, y [8]T) (bool, error) {
	xy, e1 := symMul(x, y)
	ux, e2 := symMul(u, x)
	yu, e3 := symMul(y, u)
	if err := firstErr(e1, e2, e3); err != nil {
		return false, err
	}
	t, e1 := symMul(u, xy)
	if e1 != nil {
		return false, e1
	}
	lhs, e1 := symMul(t, u)
	rhs, e2 := symMul(ux, yu)
	if err := firstErr(e1, e2); err != nil {
		return false, err
	}
	return lhs == rhs, nil
}

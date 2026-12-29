package algebras

import "math"

// Uncertainty is the input uncertainty of one element: either one standard
// deviation for each component (independent errors), or a full covariance
// matrix, row by row. Exactly one of the two fields is used: Covariance when it
// is not nil, else StdDev.
type Uncertainty[T float32 | float64] struct {
	StdDev     []T
	Covariance []T
}

func badUncertainty() error {
	return &InvalidInputError{Name: "std_dev", Reason: "must be finite and not negative"}
}

// toCov builds the n*n covariance of u in float64, row-major.
func (u Uncertainty[T]) toCov(n int) ([]float64, error) {
	c := make([]float64, n*n)
	if u.Covariance == nil {
		if len(u.StdDev) != n {
			return nil, &InvalidInputError{Name: "std_dev", Reason: "one value for each component"}
		}
		for i, s := range u.StdDev {
			v := float64(s)
			if math.IsNaN(v) || math.IsInf(v, 0) || v < 0 {
				return nil, badUncertainty()
			}
			c[i*n+i] = v * v
		}
		return c, nil
	}
	if len(u.Covariance) != n*n {
		return nil, &InvalidInputError{Name: "std_dev", Reason: "a covariance matrix has dim * dim values"}
	}
	for i, v := range u.Covariance {
		c[i] = float64(v)
		if math.IsNaN(c[i]) || math.IsInf(c[i], 0) {
			return nil, badUncertainty()
		}
	}
	for i := 0; i < n; i++ {
		if c[i*n+i] < 0 {
			return nil, badUncertainty()
		}
		for j := 0; j < i; j++ {
			dij, dji := c[i*n+j], c[j*n+i]
			if math.Abs(dij-dji) > 1e-9*(math.Abs(dij)+math.Abs(dji)) || dij*dij > c[i*n+i]*c[j*n+j]*(1+1e-9) {
				return nil, &InvalidInputError{Name: "std_dev", Reason: "the covariance must be symmetric and positive"}
			}
		}
	}
	return c, nil
}

// uncGemm returns scale * a(r x k) * b(k x m), row-major.
func uncGemm(a []float64, r, k int, b []float64, m int, scale float64) []float64 {
	out := make([]float64, r*m)
	for i := 0; i < r; i++ {
		for l := 0; l < k; l++ {
			x := scale * a[i*k+l]
			for j := 0; j < m; j++ {
				out[i*m+j] += x * b[l*m+j]
			}
		}
	}
	return out
}

// uncSandwich returns J C J^T for J (n x n).
func uncSandwich(j []float64, n int, c []float64) []float64 {
	jt := make([]float64, n*n)
	for i := 0; i < n; i++ {
		for k := 0; k < n; k++ {
			jt[k*n+i] = j[i*n+k]
		}
	}
	return uncGemm(uncGemm(j, n, n, c, n, 1), n, n, jt, n, 1)
}

func uncInverseJacobian(sig *Signature, a []float64) ([]float64, error) {
	n := sig.Dim()
	inv := make([]float64, n)
	if err := Inverse(sig, a, inv); err != nil {
		return nil, err
	}
	l, r := make([]float64, n*n), make([]float64, n*n)
	if err := LeftMulMatrix(sig, inv, l); err != nil {
		return nil, err
	}
	if err := RightMulMatrix(sig, inv, r); err != nil {
		return nil, err
	}
	return uncGemm(r, n, n, l, n, -1), nil
}

func quotientU[T float32 | float64](sig *Signature, a []T, ua Uncertainty[T], b []T, ub Uncertainty[T], out, cov []T, right bool) error {
	n := sig.Dim()
	if e := checkElement(sig, "a", a); e != nil {
		return e
	}
	ca, e := ua.toCov(n)
	if e != nil {
		return e
	}
	if err := checkElement(sig, "b", b); err != nil {
		return err
	}
	cb, e := ub.toCov(n)
	if e != nil {
		return e
	}
	if e = checkOut(cov, n*n); e != nil {
		return &InvalidInputError{Name: "cov", Reason: "must hold at least n * n values"}
	}
	if right {
		e = DivRight(sig, a, b, out)
	} else {
		e = DivLeft(sig, a, b, out)
	}
	if e != nil {
		return e
	}
	av, bv := make([]float64, n), make([]float64, n)
	for i := range a {
		av[i], bv[i] = float64(a[i]), float64(b[i])
	}
	inv := make([]float64, n)
	if ie := Inverse(sig, bv, inv); ie != nil {
		return ie
	}
	// right: a inv(b): d/da = R_inv, d/db = L_a J_inv.
	// left: inv(b) a: d/da = L_inv, d/db = R_a J_inv.
	m, ma := make([]float64, n*n), make([]float64, n*n)
	if right {
		e = RightMulMatrix(sig, inv, m)
		if e == nil {
			e = LeftMulMatrix(sig, av, ma)
		}
	} else {
		e = LeftMulMatrix(sig, inv, m)
		if e == nil {
			e = RightMulMatrix(sig, av, ma)
		}
	}
	if e != nil {
		return e
	}
	ji, e := uncInverseJacobian(sig, bv)
	if e != nil {
		return e
	}
	c := uncSandwich(m, n, ca)
	jb := uncGemm(ma, n, n, ji, n, 1)
	cbOut := uncSandwich(jb, n, cb)
	for i := range c {
		cov[i] = T(c[i] + cbOut[i])
	}
	return nil
}

// DivRightU computes a*inverse(b) and its covariance (n*n values, row by row) in cov.
// InvalidInput checks the elements, the uncertainties and cov; the errors of DivRight also apply.
func DivRightU[T float32 | float64](sig *Signature, a []T, ua Uncertainty[T], b []T, ub Uncertainty[T], out, cov []T) error {
	return quotientU(sig, a, ua, b, ub, out, cov, true)
}

// DivLeftU computes inverse(b)*a and its covariance (n*n values, row by row) in cov.
// InvalidInput checks the elements, the uncertainties and cov; the errors of DivLeft also apply.
func DivLeftU[T float32 | float64](sig *Signature, a []T, ua Uncertainty[T], b []T, ub Uncertainty[T], out, cov []T) error {
	return quotientU(sig, a, ua, b, ub, out, cov, false)
}

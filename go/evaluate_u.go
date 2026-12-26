package algebras

import "math"

// Step codes of a postfix expression, the same as in the C library: k >= 0 pushes input k.
const (
	StepMul  int32 = -1
	StepAdd  int32 = -2
	StepSub  int32 = -3
	StepNeg  int32 = -4
	StepConj int32 = -5
	StepInv  int32 = -6
)

func invalidSteps(reason string) error { return &InvalidInputError{Name: "steps", Reason: reason} }

// checkSteps returns the stack depth that steps need, or InvalidInput.
func checkSteps(steps []int32, inputs int) (int, error) {
	depth, max := 0, 0
	for _, s := range steps {
		arity := 0
		switch {
		case s >= 0:
			if int(s) >= inputs {
				return 0, invalidSteps("input number out of range")
			}
		case s == StepMul || s == StepAdd || s == StepSub:
			arity = 2
		case s == StepNeg || s == StepConj || s == StepInv:
			arity = 1
		default:
			return 0, invalidSteps("unknown step code")
		}
		if depth < arity {
			return 0, invalidSteps("too few elements on the stack")
		}
		depth = depth - arity + 1
		if depth > max {
			max = depth
		}
	}
	if depth != 1 {
		return 0, invalidSteps("the expression must leave exactly one element")
	}
	return max, nil
}

// EvaluateU evaluates the postfix expression steps on inputs and writes the value to out (n values)
// and its covariance to cov (n*n values, row by row). An input that occurs twice is one variable.
// uncertainties has one entry for each input. InvalidInput is for a bad expression, element,
// uncertainty or short buffer; NoValue is for an inverse of a non-invertible element or an overflow.
func EvaluateU[T float32 | float64](sig *Signature, steps []int32, inputs [][]T, uncertainties []Uncertainty[T], out, cov []T) error {
	n := sig.Dim()
	k := len(inputs)
	width := k * n
	depth, e := checkSteps(steps, k)
	if e != nil {
		return e
	}
	if len(uncertainties) != k {
		return &InvalidInputError{Name: "std_dev", Reason: "one uncertainty for each input"}
	}
	if e := checkOut(out, n); e != nil {
		return e
	}
	if e := checkOut(cov, n*n); e != nil {
		return &InvalidInputError{Name: "cov", Reason: "must hold at least n * n values"}
	}
	covs := make([][]float64, k)
	for i, x := range inputs {
		if e := checkElement(sig, "inputs", x); e != nil {
			return e
		}
		if covs[i], e = uncertainties[i].toCov(n); e != nil {
			return e
		}
	}
	// vals holds the values in T (the result), fv the same in float64 for the Jacobians.
	vals := make([][]T, 0, depth)
	fv := make([][]float64, 0, depth)
	jacs := make([][]float64, 0, depth)
	for _, s := range steps {
		switch {
		case s >= 0:
			x := inputs[s]
			v := append([]T(nil), x...)
			f := make([]float64, n)
			for i := range x {
				f[i] = float64(x[i])
			}
			j := make([]float64, n*width)
			for r := 0; r < n; r++ {
				j[r*width+int(s)*n+r] = 1
			}
			vals, fv, jacs = append(vals, v), append(fv, f), append(jacs, j)
		case s == StepMul || s == StepAdd || s == StepSub:
			top := len(vals) - 1
			va, vb := vals[top-1], vals[top]
			fa, fb := fv[top-1], fv[top]
			ja, jb := jacs[top-1], jacs[top]
			r, fr := make([]T, n), make([]float64, n)
			var nj []float64
			if s == StepMul {
				if e := Mul(sig, va, vb, r); e != nil {
					return e
				}
				fr = widen(r)
				mr, ml := make([]float64, n*n), make([]float64, n*n)
				if e := RightMulMatrix(sig, fb, mr); e != nil {
					return e
				}
				if e := LeftMulMatrix(sig, fa, ml); e != nil {
					return e
				}
				nj = uncGemm(mr, n, n, ja, width, 1)
				for i, v := range uncGemm(ml, n, n, jb, width, 1) {
					nj[i] += v
				}
			} else {
				sign := 1.0
				if s == StepSub {
					sign = -1
				}
				for i := range r {
					fr[i] = fa[i] + sign*fb[i]
					r[i] = T(fr[i])
					if math.IsInf(float64(r[i]), 0) || math.IsNaN(float64(r[i])) {
						return &NoValueError{Reason: "overflow in a sum"}
					}
				}
				nj = make([]float64, len(ja))
				for i := range nj {
					nj[i] = ja[i] + sign*jb[i]
				}
			}
			vals, fv, jacs = append(vals[:top-1], r), append(fv[:top-1], fr), append(jacs[:top-1], nj)
		default:
			top := len(vals) - 1
			v, f, j := vals[top], fv[top], jacs[top]
			switch s {
			case StepNeg:
				for i := range v {
					v[i], f[i] = -v[i], -f[i]
				}
				for i := range j {
					j[i] = -j[i]
				}
			case StepConj:
				for i := 1; i < n; i++ {
					v[i], f[i] = -v[i], -f[i]
					for c := 0; c < width; c++ {
						j[i*width+c] = -j[i*width+c]
					}
				}
			default:
				jm, e := uncInverseJacobian(sig, f)
				if e != nil {
					return e
				}
				r := make([]T, n)
				if e := Inverse(sig, v, r); e != nil {
					return e
				}
				vals[top], fv[top], jacs[top] = r, widen(r), uncGemm(jm, n, n, j, width, 1)
			}
		}
	}
	for i, v := range vals[0] {
		out[i] = v
	}
	jr := jacs[0]
	c := make([]float64, n*n)
	for i := 0; i < k; i++ {
		jm := make([]float64, n*n)
		for r := 0; r < n; r++ {
			copy(jm[r*n:(r+1)*n], jr[r*width+i*n:r*width+(i+1)*n])
		}
		for q, v := range uncSandwich(jm, n, covs[i]) {
			c[q] += v
		}
	}
	for i, v := range c {
		cov[i] = T(v)
	}
	return nil
}

func widen[T float32 | float64](a []T) []float64 {
	f := make([]float64, len(a))
	for i, v := range a {
		f[i] = float64(v)
	}
	return f
}

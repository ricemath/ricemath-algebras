package algebras

import "math"

// Step codes of a postfix expression, the same as in the C library: k >= 0 pushes input k.
const (
	UStepMul  int32 = -1
	UStepAdd  int32 = -2
	UStepSub  int32 = -3
	UStepNeg  int32 = -4
	UStepConj int32 = -5
	UStepInv  int32 = -6
)

func invalidSteps(reason string) error { return &InvalidInputError{Name: "steps", Reason: reason} }

// checkSteps returns the stack depth that steps need, or InvalidInput.
func checkSteps(steps []int32, inputs int) (int, error) {
	depth, peak := 0, 0
	for _, s := range steps {
		arity := 0
		switch {
		case s >= 0:
			if int(s) >= inputs {
				return 0, invalidSteps("input number out of range")
			}
		case s == UStepMul || s == UStepAdd || s == UStepSub:
			arity = 2
		case s == UStepNeg || s == UStepConj || s == UStepInv:
			arity = 1
		default:
			return 0, invalidSteps("unknown step code")
		}
		if depth < arity {
			return 0, invalidSteps("too few elements on the stack")
		}
		depth = depth - arity + 1
		if depth > peak {
			peak = depth
		}
	}
	if depth != 1 {
		return 0, invalidSteps("the expression must leave exactly one element")
	}
	return peak, nil
}

// EvaluateU evaluates the postfix expression steps on inputs and writes the value to out (n values)
// and its covariance to cov (n*n values, row by row). An input that occurs twice is one variable.
// uncertainties has one entry for each input. InvalidInput is for a bad expression, element,
// uncertainty or short buffer; NoValue is for an inverse of a non-invertible element or an overflow.
func EvaluateU[T float32 | float64](sig *Signature, steps []int32, inputs [][]T, uncertainties []Uncertainty[T], out, cov []T) error {
	n := sig.Dim()
	k := len(inputs)
	width := k * n
	_, e := checkSteps(steps, k)
	if e != nil {
		return e
	}
	if len(uncertainties) != k {
		return &InvalidInputError{Name: "std_dev", Reason: "one uncertainty for each input"}
	}
	if err := checkOut(out, n); err != nil {
		return err
	}
	if e = checkOut(cov, n*n); e != nil {
		return &InvalidInputError{Name: "cov", Reason: "must hold at least n * n values"}
	}
	covs := make([][]float64, k)
	for i, x := range inputs {
		if err := checkElement(sig, "inputs", x); err != nil {
			return err
		}
		if covs[i], e = uncertainties[i].toCov(n); e != nil {
			return e
		}
	}
	st := &evalStack[T]{sig: sig, n: n, width: width}
	for _, s := range steps {
		var err error
		switch {
		case s >= 0:
			st.push(inputs[s], int(s))
		case s == UStepMul:
			err = evalMul(st)
		case s == UStepAdd || s == UStepSub:
			err = evalSum(st, s == UStepSub)
		case s == UStepNeg:
			st.negate()
		case s == UStepConj:
			st.conjugate()
		default:
			err = evalInv(st)
		}
		if err != nil {
			return err
		}
	}
	copy(out, st.vals[0])
	st.covariance(k, covs, cov)
	return nil
}

// evalStack holds the values in T (the result), the same in float64 and the Jacobians.
type evalStack[T float32 | float64] struct {
	sig      *Signature
	n, width int
	vals     [][]T
	fv, jacs [][]float64
}

// covariance writes J C J^T summed over the k inputs to cov.
func (st *evalStack[T]) covariance(k int, covs [][]float64, cov []T) {
	n, width, jr := st.n, st.width, st.jacs[0]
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
}

func (st *evalStack[T]) push(x []T, k int) {
	f := make([]float64, st.n)
	for i := range x {
		f[i] = float64(x[i])
	}
	j := make([]float64, st.n*st.width)
	for r := 0; r < st.n; r++ {
		j[r*st.width+k*st.n+r] = 1
	}
	st.vals = append(st.vals, append([]T(nil), x...))
	st.fv = append(st.fv, f)
	st.jacs = append(st.jacs, j)
}

// replace removes the two top elements and pushes r.
func (st *evalStack[T]) replace(r []T, fr, nj []float64) {
	top := len(st.vals) - 1
	st.vals = append(st.vals[:top-1], r)
	st.fv = append(st.fv[:top-1], fr)
	st.jacs = append(st.jacs[:top-1], nj)
}

func (st *evalStack[T]) negate() {
	top := len(st.vals) - 1
	v, f, j := st.vals[top], st.fv[top], st.jacs[top]
	for i := range v {
		v[i], f[i] = -v[i], -f[i]
	}
	for i := range j {
		j[i] = -j[i]
	}
}

func (st *evalStack[T]) conjugate() {
	top := len(st.vals) - 1
	v, f, j := st.vals[top], st.fv[top], st.jacs[top]
	for i := 1; i < st.n; i++ {
		v[i], f[i] = -v[i], -f[i]
		for c := 0; c < st.width; c++ {
			j[i*st.width+c] = -j[i*st.width+c]
		}
	}
}

func evalMul[T float32 | float64](st *evalStack[T]) error {
	n, width, top := st.n, st.width, len(st.vals)-1
	r := make([]T, n)
	if e := Mul(st.sig, st.vals[top-1], st.vals[top], r); e != nil {
		return e
	}
	mr, ml := make([]float64, n*n), make([]float64, n*n)
	if e := RightMulMatrix(st.sig, st.fv[top], mr); e != nil {
		return e
	}
	if e := LeftMulMatrix(st.sig, st.fv[top-1], ml); e != nil {
		return e
	}
	nj := uncGemm(mr, n, n, st.jacs[top-1], width, 1)
	for i, v := range uncGemm(ml, n, n, st.jacs[top], width, 1) {
		nj[i] += v
	}
	st.replace(r, widen(r), nj)
	return nil
}

func evalSum[T float32 | float64](st *evalStack[T], subtract bool) error {
	top := len(st.vals) - 1
	fa, fb, ja, jb := st.fv[top-1], st.fv[top], st.jacs[top-1], st.jacs[top]
	sign := 1.0
	if subtract {
		sign = -1
	}
	r, fr := make([]T, st.n), make([]float64, st.n)
	for i := range r {
		fr[i] = fa[i] + sign*fb[i]
		r[i] = T(fr[i])
		if math.IsInf(float64(r[i]), 0) || math.IsNaN(float64(r[i])) {
			return &NoValueError{Reason: "overflow in a sum"}
		}
	}
	nj := make([]float64, len(ja))
	for i := range nj {
		nj[i] = ja[i] + sign*jb[i]
	}
	st.replace(r, fr, nj)
	return nil
}

func evalInv[T float32 | float64](st *evalStack[T]) error {
	top := len(st.vals) - 1
	jm, e := uncInverseJacobian(st.sig, st.fv[top])
	if e != nil {
		return e
	}
	r := make([]T, st.n)
	if e := Inverse(st.sig, st.vals[top], r); e != nil {
		return e
	}
	st.vals[top], st.fv[top], st.jacs[top] = r, widen(r), uncGemm(jm, st.n, st.n, st.jacs[top], st.width, 1)
	return nil
}

func widen[T float32 | float64](a []T) []float64 {
	f := make([]float64, len(a))
	for i, v := range a {
		f[i] = float64(v)
	}
	return f
}

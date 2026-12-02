package algebras

type splitEval[T int64 | float32 | float64] struct {
	Arithmetic[T]
	err error
}

func splitInput[T int64 | float32 | float64](sig *Signature, name string, x []T) *splitEval[T] {
	return &splitEval[T]{err: checkElement(sig, name, x)}
}

func (d *splitEval[T]) checked(v T, e error) T {
	if d.err == nil {
		d.err = e
	}
	return v
}
func (d *splitEval[T]) add(a, b T) T { return d.checked(d.CheckedAdd(a, b)) }
func (d *splitEval[T]) sub(a, b T) T { return d.checked(d.CheckedSub(a, b)) }
func (d *splitEval[T]) mul(a, b T) T { return d.checked(d.CheckedMul(a, b)) }

var sigSplitQuaternion = &Signature{gammas: []int8{-1, 1}}

// SplitQuaternionToMatrix returns row-major [a+d,b+c,c-b,a-d] in coefficient units.
// Nonfinite q gives InvalidInputError:q; overflow gives ErrNoValue.
func SplitQuaternionToMatrix[T int64 | float32 | float64](q [4]T) ([4]T, error) {
	d := splitInput(sigSplitQuaternion, "q", q[:])
	out := [4]T{d.add(q[0], q[3]), d.add(q[1], q[2]), d.sub(q[2], q[1]), d.sub(q[0], q[3])}
	if d.err != nil {
		return [4]T{}, d.err
	}
	return out, nil
}

// SplitQuaternionFromMatrix returns [(a+d)/2,(b-c)/2,(b+c)/2,(a-d)/2] from row-major m, in coefficient units.
// Nonfinite m gives InvalidInputError:m; intermediate overflow gives ErrNoValue.
func SplitQuaternionFromMatrix[T float32 | float64](m [4]T) ([4]T, error) {
	d := splitInput(sigSplitQuaternion, "m", m[:])
	out := [4]T{d.mul(d.add(m[0], m[3]), .5), d.mul(d.sub(m[1], m[2]), .5), d.mul(d.add(m[1], m[2]), .5), d.mul(d.sub(m[0], m[3]), .5)}
	if d.err != nil {
		return [4]T{}, d.err
	}
	return out, nil
}

// SplitQuaternionKind returns unitless sign(b*b-c*c-d*d); nonfinite q gives InvalidInputError:q, overflow ErrNoValue.
func SplitQuaternionKind[T int64 | float32 | float64](q [4]T) (int8, error) {
	d := splitInput(sigSplitQuaternion, "q", q[:])
	positive, negative, mixed := d.mul(q[1], q[1]), d.mul(q[2], q[2]), d.mul(q[3], q[3])
	norm := d.sub(d.sub(positive, negative), mixed)
	if d.err != nil {
		return 0, d.err
	}
	if norm > 0 {
		return 1, nil
	}
	if norm < 0 {
		return -1, nil
	}
	return 0, nil
}

package algebras

import "math"

// rotEval does checked float arithmetic for the rotation functions; the first error stays.
type rotEval[T float32 | float64] struct {
	Arithmetic[T]
	err error
}

func (d *rotEval[T]) checked(v T, e error) T {
	if d.err == nil {
		d.err = e
	}
	return v
}
func (d *rotEval[T]) add(a, b T) T { return d.checked(d.CheckedAdd(a, b)) }
func (d *rotEval[T]) sub(a, b T) T { return d.checked(d.CheckedSub(a, b)) }
func (d *rotEval[T]) mul(a, b T) T { return d.checked(d.CheckedMul(a, b)) }
func (d *rotEval[T]) div(a, b T) T { return d.checked(scalarResult(T(a/b), b != 0)) }
func (d *rotEval[T]) neg(a T) T    { return -a }
func (d *rotEval[T]) fin(v T) T    { return d.checked(scalarResult(v, true)) }

func rotCheck[T float32 | float64](name string, a ...T) error {
	for _, x := range a {
		if !(Arithmetic[T]{}).IsValid(x) {
			return &InvalidInputError{Name: name, Reason: "must be finite"}
		}
	}
	return nil
}

// rotUnit scales a vector by its largest component, then to length 1; zero is an error.
func rotUnit[T float32 | float64](a []T, name string) ([]T, error) {
	if e := rotCheck(name, a...); e != nil {
		return nil, e
	}
	var scale T
	for _, x := range a {
		if T(math.Abs(float64(x))) > scale {
			scale = T(math.Abs(float64(x)))
		}
	}
	if scale <= 0 {
		return nil, &InvalidInputError{Name: name, Reason: "must have nonzero length"}
	}
	d := &rotEval[T]{}
	out, square := make([]T, len(a)), T(0)
	for i, x := range a {
		out[i] = d.div(x, scale)
		square = d.add(square, d.mul(out[i], out[i]))
	}
	length := T(math.Sqrt(float64(square)))
	for i := range out {
		out[i] = d.div(out[i], length)
	}
	return out, d.err
}

func rotNorm3[T float32 | float64](v []T) T {
	return T(math.Hypot(math.Hypot(float64(v[0]), float64(v[1])), float64(v[2])))
}

func rotProduct[T float32 | float64](a, b []T) ([4]T, error) {
	d := &rotEval[T]{}
	w, x, y, z, v, i, j, k := a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3]
	out := [4]T{
		d.sub(d.sub(d.sub(d.mul(w, v), d.mul(x, i)), d.mul(y, j)), d.mul(z, k)),
		d.sub(d.add(d.add(d.mul(w, i), d.mul(x, v)), d.mul(y, k)), d.mul(z, j)),
		d.add(d.add(d.sub(d.mul(w, j), d.mul(x, k)), d.mul(y, v)), d.mul(z, i)),
		d.add(d.sub(d.add(d.mul(w, k), d.mul(x, j)), d.mul(y, i)), d.mul(z, v)),
	}
	return out, d.err
}

func rotConj[T float32 | float64](q []T) []T { return []T{q[0], -q[1], -q[2], -q[3]} }

// RotationToMatrix returns the row-major active 3 by 3 rotation matrix of the quaternion q (w, x, y, z).
// q is normalized first; zero or nonfinite q gives InvalidInputError:q; overflow gives ErrNoValue.
func RotationToMatrix[T float32 | float64](q [4]T) ([9]T, error) {
	u, e := rotUnit(q[:], "q")
	if e != nil {
		return [9]T{}, e
	}
	d := &rotEval[T]{}
	w, x, y, z := u[0], u[1], u[2], u[3]
	xx, yy, zz := d.mul(x, x), d.mul(y, y), d.mul(z, z)
	xy, xz, yz := d.mul(x, y), d.mul(x, z), d.mul(y, z)
	wx, wy, wz := d.mul(w, x), d.mul(w, y), d.mul(w, z)
	out := [9]T{
		d.sub(1, d.mul(2, d.add(yy, zz))), d.mul(2, d.sub(xy, wz)), d.mul(2, d.add(xz, wy)),
		d.mul(2, d.add(xy, wz)), d.sub(1, d.mul(2, d.add(xx, zz))), d.mul(2, d.sub(yz, wx)),
		d.mul(2, d.sub(xz, wy)), d.mul(2, d.add(yz, wx)), d.sub(1, d.mul(2, d.add(xx, yy))),
	}
	return out, d.err
}

// Rotate applies the active rotation of the quaternion q (w, x, y, z) to the vector v.
// q is normalized first; zero or nonfinite q gives InvalidInputError:q, nonfinite v gives InvalidInputError:v.
func Rotate[T float32 | float64](q [4]T, v [3]T) ([3]T, error) {
	m, e := RotationToMatrix(q)
	if e == nil {
		e = rotCheck("v", v[:]...)
	}
	if e != nil {
		return [3]T{}, e
	}
	d := &rotEval[T]{}
	var out [3]T
	for r := range out {
		for c := range v {
			out[r] = d.add(out[r], d.mul(m[3*r+c], v[c]))
		}
	}
	return out, d.err
}

// FromAxisAngle returns the quaternion (w, x, y, z) of the rotation by angle (radians) about axis.
// A zero or nonfinite axis gives InvalidInputError:axis; a nonfinite angle gives InvalidInputError:angle.
func FromAxisAngle[T float32 | float64](axis [3]T, angle T) ([4]T, error) {
	u, e := rotUnit(axis[:], "axis")
	if e == nil {
		e = rotCheck("angle", angle)
	}
	if e != nil {
		return [4]T{}, e
	}
	d := &rotEval[T]{}
	half := float64(d.mul(angle, 0.5))
	sine := T(math.Sin(half))
	out := [4]T{T(math.Cos(half)), d.mul(u[0], sine), d.mul(u[1], sine), d.mul(u[2], sine)}
	return out, d.err
}

// rotVector returns the principal rotation vector (length at most pi) of a unit quaternion.
func rotVector[T float32 | float64](u []T) ([3]T, error) {
	q := append([]T{}, u...)
	if q[0] < 0 {
		for i := range q {
			q[i] = -q[i]
		}
	}
	length := rotNorm3(q[1:])
	if length <= 0 {
		return [3]T{}, nil
	}
	axis, e := rotUnit(q[1:], "q")
	if e != nil {
		return [3]T{}, e
	}
	d := &rotEval[T]{}
	angle := d.mul(2, T(math.Atan2(float64(length), float64(q[0]))))
	return [3]T{d.mul(axis[0], angle), d.mul(axis[1], angle), d.mul(axis[2], angle)}, d.err
}

// rotFromVector exponentiates a rotation vector, with a small-angle branch.
func rotFromVector[T float32 | float64](v [3]T) ([4]T, error) {
	angle := rotNorm3(v[:])
	if e := rotCheck("vector", angle); e != nil {
		return [4]T{}, &NoValueError{Reason: "the vector length does not fit the scalar type"}
	}
	if float64(angle) <= math.Sqrt(float64((FloatArithmetic[T]{}).Epsilon())) {
		u, e := rotUnit([]T{1, v[0] / 2, v[1] / 2, v[2] / 2}, "vector")
		if e != nil {
			return [4]T{}, e
		}
		return [4]T(u), nil
	}
	return FromAxisAngle(v, angle)
}

// AngleBetween returns the shortest angle in [0, pi] radians between the rotations a and b.
// A zero or nonfinite quaternion gives InvalidInputError:a or :b.
func AngleBetween[T float32 | float64](a, b [4]T) (T, error) {
	ua, e := rotUnit(a[:], "a")
	if e != nil {
		return 0, e
	}
	ub, e := rotUnit(b[:], "b")
	if e != nil {
		return 0, e
	}
	r, e := rotProduct(rotConj(ua), ub)
	if e != nil {
		return 0, e
	}
	d := &rotEval[T]{}
	return d.mul(2, T(math.Atan2(float64(rotNorm3(r[1:])), math.Abs(float64(r[0]))))), d.err
}

// Slerp interpolates along the shortest arc from a to b at t in [0,1].
// Invalid quaternions give InvalidInputError:a or :b; nonfinite or out-of-range t gives InvalidInputError:t.
func Slerp[T float32 | float64](a, b [4]T, t T) ([4]T, error) {
	ua, e := rotUnit(a[:], "a")
	if e != nil {
		return [4]T{}, e
	}
	ub, e := rotUnit(b[:], "b")
	if e != nil {
		return [4]T{}, e
	}
	if e = rotCheck("t", t); e != nil {
		return [4]T{}, e
	}
	if t < 0 || t > 1 {
		return [4]T{}, &InvalidInputError{Name: "t", Reason: "must be in [0,1]"}
	}
	rel, e := rotProduct(rotConj(ua), ub)
	if e != nil {
		return [4]T{}, e
	}
	vec, e := rotVector(rel[:])
	if e != nil {
		return [4]T{}, e
	}
	d := &rotEval[T]{}
	for i := range vec {
		vec[i] = d.mul(vec[i], t)
	}
	step, e := rotFromVector(vec)
	if e == nil {
		e = d.err
	}
	if e != nil {
		return [4]T{}, e
	}
	p, e := rotProduct(ua, step[:])
	if e != nil {
		return [4]T{}, e
	}
	u, e := rotUnit(p[:], "q")
	if e != nil {
		return [4]T{}, e
	}
	return [4]T(u), nil
}

func rotEpsilon[T float32 | float64]() T {
	if unsafeSize[T]() == 4 {
		return T(1.1920929e-07)
	}
	return T(2.220446049250313e-16)
}

// unsafeSize gives the byte size of T without the unsafe package: float32 loses the low bits of 1+2^-30.
func unsafeSize[T float32 | float64]() int {
	one, tiny := T(1), T(1e-10)
	if one+tiny == one {
		return 4
	}
	return 8
}

// rotCovariance checks that c (row-major 3 by 3) is finite, symmetric and positive semidefinite
// within 128 epsilon after scaling by the largest entry.
func rotCovariance[T float32 | float64](name string, c [9]T) error {
	if e := rotCheck(name, c[:]...); e != nil {
		return e
	}
	var scale T
	for _, x := range c {
		scale = max(scale, T(math.Abs(float64(x))))
	}
	if scale <= 0 {
		return nil
	}
	d := &rotEval[T]{}
	tol := d.mul(128, rotEpsilon[T]())
	var a, lower [9]T
	for i, x := range c {
		a[i] = d.div(x, scale)
	}
	for i := 0; i < 3; i++ {
		if a[i*3+i] < 0 {
			return &InvalidInputError{Name: name, Reason: "must be positive semidefinite"}
		}
		for j := 0; j < i; j++ {
			if T(math.Abs(float64(d.sub(a[i*3+j], a[j*3+i])))) > tol {
				return &InvalidInputError{Name: name, Reason: "must be symmetric"}
			}
		}
	}
	for i := 0; i < 3; i++ {
		for j := 0; j <= i; j++ {
			residual := a[i*3+j]
			for k := 0; k < j; k++ {
				residual = d.sub(residual, d.mul(lower[i*3+k], lower[j*3+k]))
			}
			pivot := lower[j*3+j]
			var v T
			switch {
			case i == j:
				if residual < -tol {
					return &InvalidInputError{Name: name, Reason: "must be positive semidefinite"}
				}
				if residual > 0 {
					v = T(math.Sqrt(float64(residual)))
				}
			case pivot > 0:
				v = d.div(residual, pivot)
			default:
				if T(math.Abs(float64(residual))) > tol {
					return &InvalidInputError{Name: name, Reason: "must be positive semidefinite"}
				}
			}
			lower[i*3+j] = v
		}
	}
	return d.err
}

// rotPropagate returns J C J^T for row-major 3 by 3 matrices.
func rotPropagate[T float32 | float64](j, c [9]T) ([9]T, error) {
	d := &rotEval[T]{}
	var out [9]T
	for i := 0; i < 3; i++ {
		for r := 0; r < 3; r++ {
			var sum T
			for k := 0; k < 3; k++ {
				for l := 0; l < 3; l++ {
					sum = d.add(sum, d.mul(d.mul(j[i*3+k], c[k*3+l]), j[r*3+l]))
				}
			}
			out[i*3+r] = sum
		}
	}
	return out, d.err
}

// ComposeU composes the rotations a b (b acts first) with independent left rotation covariances ca and cb.
// It returns the normalized product quaternion and Ca + Ra Cb Ra^T.
// A zero or nonfinite quaternion, or a covariance that is not symmetric positive semidefinite, gives InvalidInputError.
func ComposeU[T float32 | float64](a [4]T, ca [9]T, b [4]T, cb [9]T) ([4]T, [9]T, error) {
	ua, e := rotUnit(a[:], "a")
	if e == nil {
		e = rotCovariance("ca", ca)
	}
	var ub []T
	if e == nil {
		ub, e = rotUnit(b[:], "b")
	}
	if e == nil {
		e = rotCovariance("cb", cb)
	}
	if e != nil {
		return [4]T{}, [9]T{}, e
	}
	p, e := rotProduct(ua, ub)
	if e != nil {
		return [4]T{}, [9]T{}, e
	}
	q, e := rotUnit(p[:], "q")
	if e != nil {
		return [4]T{}, [9]T{}, e
	}
	m, e := RotationToMatrix([4]T(ua))
	if e != nil {
		return [4]T{}, [9]T{}, e
	}
	moved, e := rotPropagate(m, cb)
	if e != nil {
		return [4]T{}, [9]T{}, e
	}
	d := &rotEval[T]{}
	var cov [9]T
	for i := range cov {
		cov[i] = d.add(ca[i], moved[i])
	}
	return [4]T(q), cov, d.err
}

// InverseRotationU inverts the rotation q and returns the conjugate quaternion and R^T C R.
// A zero or nonfinite q, or a covariance that is not symmetric positive semidefinite, gives InvalidInputError.
func InverseRotationU[T float32 | float64](q [4]T, cq [9]T) ([4]T, [9]T, error) {
	u, e := rotUnit(q[:], "q")
	if e == nil {
		e = rotCovariance("covariance_q", cq)
	}
	if e != nil {
		return [4]T{}, [9]T{}, e
	}
	inv := [4]T(rotConj(u))
	m, e := RotationToMatrix(inv)
	if e != nil {
		return [4]T{}, [9]T{}, e
	}
	cov, e := rotPropagate(m, cq)
	return inv, cov, e
}

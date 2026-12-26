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
	if te := rotCheck("t", t); te != nil {
		return [4]T{}, te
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
	tol := d.mul(128, (FloatArithmetic[T]{}).Epsilon())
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
func ComposeU[T float32 | float64](a [4]T, ca [9]T, b [4]T, cb [9]T) (rotOut [4]T, covOut [9]T, err error) {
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
func InverseRotationU[T float32 | float64](q [4]T, cq [9]T) (rotOut [4]T, covOut [9]T, err error) {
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

// EulerOrder is a fixed-axis (extrinsic) Euler sequence, applied in the order of its letters.
type EulerOrder int

// The twelve Euler orders, in the order of the Rust enum.
const (
	EulerXYZ EulerOrder = iota
	EulerXZY
	EulerYXZ
	EulerYZX
	EulerZXY
	EulerZYX
	EulerXYX
	EulerXZX
	EulerYXY
	EulerYZY
	EulerZXZ
	EulerZYZ
)

// Quaternions are in w, x, y, z order; matrices are row-major; angles are radians.
// The arithmetic runs in float64 and the result is rounded to T.

func rotFloats[T float32 | float64](a []T) []float64 {
	out := make([]float64, len(a))
	for i, x := range a {
		out[i] = float64(x)
	}
	return out
}

func rotFinite(name string, a []float64) error {
	for _, x := range a {
		if math.IsNaN(x) || math.IsInf(x, 0) {
			return &InvalidInputError{Name: name, Reason: "must be finite"}
		}
	}
	return nil
}

func rotOut(a []float64) error {
	for _, x := range a {
		if math.IsNaN(x) || math.IsInf(x, 0) {
			return &NoValueError{Reason: "the result is not finite"}
		}
	}
	return nil
}

func cvUnit(name string, a []float64) ([]float64, error) {
	if err := rotFinite(name, a); err != nil {
		return nil, err
	}
	scale := 0.0
	for _, x := range a {
		scale = math.Max(scale, math.Abs(x))
	}
	if scale <= 0 {
		return nil, &InvalidInputError{Name: name, Reason: "must have nonzero length"}
	}
	out := make([]float64, len(a))
	square := 0.0
	for i, x := range a {
		out[i] = x / scale
		square += out[i] * out[i]
	}
	length := math.Sqrt(square)
	for i := range out {
		out[i] /= length
	}
	return out, rotOut(out)
}

func cvNorm3(v []float64) float64 { return math.Hypot(math.Hypot(v[0], v[1]), v[2]) }

func rotToMatrix(q []float64) []float64 {
	w, x, y, z := q[0], q[1], q[2], q[3]
	return []float64{
		1 - 2*(y*y+z*z), 2 * (x*y - w*z), 2 * (x*z + w*y),
		2 * (x*y + w*z), 1 - 2*(x*x+z*z), 2 * (y*z - w*x),
		2 * (x*z - w*y), 2 * (y*z + w*x), 1 - 2*(x*x+y*y),
	}
}

func cvProduct(a, b []float64) []float64 {
	return []float64{
		a[0]*b[0] - a[1]*b[1] - a[2]*b[2] - a[3]*b[3],
		a[0]*b[1] + a[1]*b[0] + a[2]*b[3] - a[3]*b[2],
		a[0]*b[2] - a[1]*b[3] + a[2]*b[0] + a[3]*b[1],
		a[0]*b[3] + a[1]*b[2] - a[2]*b[1] + a[3]*b[0],
	}
}

func rotFromAxisAngle(axis []float64, angle float64) ([]float64, error) {
	if err := rotFinite("angle", []float64{angle}); err != nil {
		return nil, err
	}
	u, err := cvUnit("axis", axis)
	if err != nil {
		return nil, err
	}
	h := angle / 2
	s := math.Sin(h)
	return cvUnit("axis", []float64{math.Cos(h), u[0] * s, u[1] * s, u[2] * s})
}

func cvFromVector(v []float64) ([]float64, error) {
	if err := rotFinite("vector", v); err != nil {
		return nil, err
	}
	angle := cvNorm3(v)
	if math.IsInf(angle, 0) {
		return nil, &NoValueError{Reason: "the vector length is not representable"}
	}
	if angle <= math.Sqrt(2.220446049250313e-16) {
		return cvUnit("vector", []float64{1, v[0] / 2, v[1] / 2, v[2] / 2})
	}
	return rotFromAxisAngle(v, angle)
}

func rotToAxisAngle(qin []float64) (unitAxis []float64, angle float64, err error) {
	q, err := cvUnit("q", qin)
	if err != nil {
		return nil, 0, err
	}
	if q[0] < 0 {
		for i := range q {
			q[i] = -q[i]
		}
	}
	vec := q[1:4]
	length := cvNorm3(vec)
	if length <= 0 {
		return []float64{1, 0, 0}, 0, nil
	}
	axis, err := cvUnit("q", vec)
	if err != nil {
		return nil, 0, err
	}
	return axis, 2 * math.Atan2(length, q[0]), nil
}

// RotationFromMatrix converts a proper row-major rotation matrix to a unit quaternion
// (w, x, y, z). The residuals of M*M^T-I and det(M)-1 must be at most 128 epsilon;
// otherwise it returns an InvalidInputError named "matrix".
func RotationFromMatrix[T float32 | float64](matrix [9]T) ([4]T, error) {
	m := rotFloats(matrix[:])
	if err := rotFinite("matrix", m); err != nil {
		return [4]T{}, err
	}
	tol := 128 * float64((FloatArithmetic[T]{}).Epsilon())
	for i := 0; i < 3; i++ {
		for j := 0; j < 3; j++ {
			dot := 0.0
			for k := 0; k < 3; k++ {
				dot += m[i*3+k] * m[j*3+k]
			}
			target := 0.0
			if i == j {
				target = 1
			}
			if math.Abs(dot-target) > tol {
				return [4]T{}, &InvalidInputError{Name: "matrix", Reason: "must be a proper rotation"}
			}
		}
	}
	a, b, c, d, e, f, g, h, i := m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], m[8]
	det := a*(e*i-f*h) - b*(d*i-f*g) + c*(d*h-e*g)
	if math.Abs(det-1) > tol {
		return [4]T{}, &InvalidInputError{Name: "matrix", Reason: "must have determinant one"}
	}
	cand := [4]float64{1 + a + e + i, 1 + a - e - i, 1 - a + e - i, 1 - a - e + i}
	largest := 0
	for k := 1; k < 4; k++ {
		if cand[k] > cand[largest] {
			largest = k
		}
	}
	s := 2 * math.Sqrt(cand[largest])
	main := s * 0.25
	var q []float64
	switch largest {
	case 0:
		q = []float64{main, (h - f) / s, (c - g) / s, (d - b) / s}
	case 1:
		q = []float64{(h - f) / s, main, (b + d) / s, (c + g) / s}
	case 2:
		q = []float64{(c - g) / s, (b + d) / s, main, (f + h) / s}
	default:
		q = []float64{(d - b) / s, (c + g) / s, (f + h) / s, main}
	}
	u, err := cvUnit("matrix", q)
	if err != nil {
		return [4]T{}, err
	}
	return [4]T{T(u[0]), T(u[1]), T(u[2]), T(u[3])}, nil
}

// ToAxisAngle returns the unit axis and the angle in [0, 2*pi] of a quaternion; the
// angle is 2*atan2(|v|, w) with w made nonnegative. The identity gives axis (1, 0, 0) and angle 0.
func ToAxisAngle[T float32 | float64](q [4]T) (unit [3]T, radians T, err error) {
	axis, angle, err := rotToAxisAngle(rotFloats(q[:]))
	if err != nil {
		return [3]T{}, 0, err
	}
	return [3]T{T(axis[0]), T(axis[1]), T(axis[2])}, T(angle), nil
}

// FromRotationVector exponentiates a rotation vector: its direction is the axis and its length the angle.
func FromRotationVector[T float32 | float64](v [3]T) ([4]T, error) {
	q, err := cvFromVector(rotFloats(v[:]))
	if err != nil {
		return [4]T{}, err
	}
	return [4]T{T(q[0]), T(q[1]), T(q[2]), T(q[3])}, nil
}

// ToRotationVector returns the principal rotation vector, with length at most pi.
func ToRotationVector[T float32 | float64](q [4]T) ([3]T, error) {
	axis, angle, err := rotToAxisAngle(rotFloats(q[:]))
	if err != nil {
		return [3]T{}, err
	}
	out := []float64{axis[0] * angle, axis[1] * angle, axis[2] * angle}
	if err := rotOut(out); err != nil {
		return [3]T{}, err
	}
	return [3]T{T(out[0]), T(out[1]), T(out[2])}, nil
}

// eulerAxes returns i, j, k, odd parity and repeated-axis flags.
func eulerAxes(o EulerOrder) (i, j, k int, odd, repeated bool) {
	switch o {
	case EulerXYZ:
		return 0, 1, 2, false, false
	case EulerXZY:
		return 0, 2, 1, true, false
	case EulerYXZ:
		return 1, 0, 2, true, false
	case EulerYZX:
		return 1, 2, 0, false, false
	case EulerZXY:
		return 2, 0, 1, false, false
	case EulerZYX:
		return 2, 1, 0, true, false
	case EulerXYX:
		return 0, 1, 2, false, true
	case EulerXZX:
		return 0, 2, 1, true, true
	case EulerYXY:
		return 1, 0, 2, true, true
	case EulerYZY:
		return 1, 2, 0, false, true
	case EulerZXZ:
		return 2, 0, 1, false, true
	case EulerZYZ:
		return 2, 1, 0, true, true
	}
	return 2, 1, 0, true, true
}

func eulerValid(o EulerOrder) error {
	if o < EulerXYZ || o > EulerZYZ {
		return &InvalidInputError{Name: "order", Reason: "must be one of the twelve Euler orders"}
	}
	return nil
}

// FromEuler builds a fixed-axis Euler rotation: the angles are applied in the order of the letters.
func FromEuler[T float32 | float64](angles [3]T, order EulerOrder) ([4]T, error) {
	if err := eulerValid(order); err != nil {
		return [4]T{}, err
	}
	a := rotFloats(angles[:])
	if err := rotFinite("angles", a); err != nil {
		return [4]T{}, err
	}
	i, j, k, _, repeated := eulerAxes(order)
	last := k
	if repeated {
		last = i
	}
	q := []float64{1, 0, 0, 0}
	for n, axis := range [3]int{i, j, last} {
		v := make([]float64, 3)
		v[axis] = 1
		r, err := rotFromAxisAngle(v, a[n])
		if err != nil {
			return [4]T{}, err
		}
		q = cvProduct(r, q)
	}
	u, err := cvUnit("angles", q)
	if err != nil {
		return [4]T{}, err
	}
	return [4]T{T(u[0]), T(u[1]), T(u[2]), T(u[3])}, nil
}

// ToEuler extracts fixed-axis Euler angles and a gimbal-lock flag. At lock the third angle is zero.
func ToEuler[T float32 | float64](q [4]T, order EulerOrder) (angles [3]T, locked bool, err error) {
	if err := eulerValid(order); err != nil {
		return [3]T{}, false, err
	}
	u, err := cvUnit("q", rotFloats(q[:]))
	if err != nil {
		return [3]T{}, false, err
	}
	mat := rotToMatrix(u)
	m := func(a, b int) float64 { return mat[a*3+b] }
	i, j, k, odd, repeated := eulerAxes(order)
	var measure float64
	if repeated {
		measure = math.Hypot(m(i, j), m(i, k))
	} else {
		measure = math.Hypot(m(i, i), m(j, i))
	}
	lock := measure <= 16*float64((FloatArithmetic[T]{}).Epsilon())
	var a, b, c float64
	if repeated {
		b = math.Atan2(measure, m(i, i))
		if lock {
			a = math.Atan2(-m(j, k), m(j, j))
		} else {
			a, c = math.Atan2(m(i, j), m(i, k)), math.Atan2(m(j, i), -m(k, i))
		}
	} else {
		b = math.Atan2(-m(k, i), measure)
		if lock {
			a = math.Atan2(-m(j, k), m(j, j))
		} else {
			a, c = math.Atan2(m(k, j), m(k, k)), math.Atan2(m(j, i), m(i, i))
		}
	}
	if odd {
		a, b, c = -a, -b, -c
	}
	out := []float64{a, b, c}
	if err := rotOut(out); err != nil {
		return [3]T{}, false, err
	}
	return [3]T{T(a), T(b), T(c)}, lock, nil
}

func rotJacobi(mat, vec []float64, p, q int) {
	off := mat[p*4+q]
	if math.Abs(off) <= 2.220446049250313e-16 {
		return
	}
	angle := 0.5 * math.Atan2(2*off, mat[q*4+q]-mat[p*4+p])
	c, s := math.Cos(angle), math.Sin(angle)
	for k := 0; k < 4; k++ {
		x, y := mat[k*4+p], mat[k*4+q]
		mat[k*4+p], mat[k*4+q] = c*x-s*y, s*x+c*y
		x, y = vec[k*4+p], vec[k*4+q]
		vec[k*4+p], vec[k*4+q] = c*x-s*y, s*x+c*y
	}
	for k := 0; k < 4; k++ {
		x, y := mat[p*4+k], mat[q*4+k]
		mat[p*4+k], mat[q*4+k] = c*x-s*y, s*x+c*y
	}
	mat[p*4+q], mat[q*4+p] = 0, 0
}

// MeanRotation returns the weighted rotation mean: the largest eigenvector of sum w*q*q^T.
// The weights are nonnegative with a positive sum, one per quaternion; the sign of a quaternion has no effect.
func MeanRotation[T float32 | float64](quaternions [][4]T, weights []T) ([4]T, error) {
	if len(quaternions) == 0 || len(quaternions) != len(weights) {
		return [4]T{}, &InvalidInputError{Name: "weights", Reason: "one weight per quaternion, nonempty"}
	}
	w := rotFloats(weights)
	if err := rotFinite("weights", w); err != nil {
		return [4]T{}, err
	}
	scale := 0.0
	for _, x := range w {
		if x < 0 {
			return [4]T{}, &InvalidInputError{Name: "weights", Reason: "must be nonnegative"}
		}
		scale = math.Max(scale, x)
	}
	if scale <= 0 {
		return [4]T{}, &InvalidInputError{Name: "weights", Reason: "must have positive sum"}
	}
	total := 0.0
	for _, x := range w {
		total += x / scale
	}
	mat := make([]float64, 16)
	for n, qq := range quaternions {
		q, err := cvUnit("quaternions", rotFloats(qq[:]))
		if err != nil {
			return [4]T{}, err
		}
		wn := w[n] / scale / total
		for i := 0; i < 4; i++ {
			for j := 0; j < 4; j++ {
				mat[i*4+j] += wn * (q[i] * q[j])
			}
		}
	}
	vec := make([]float64, 16)
	for i := 0; i < 4; i++ {
		vec[i*4+i] = 1
	}
	for sweep := 0; sweep < 32; sweep++ {
		for p := 0; p < 4; p++ {
			for q := p + 1; q < 4; q++ {
				rotJacobi(mat, vec, p, q)
			}
		}
	}
	largest := 0
	for i := 1; i < 4; i++ {
		if mat[i*4+i] > mat[largest*4+largest] {
			largest = i
		}
	}
	u, err := cvUnit("mean", []float64{vec[largest], vec[4+largest], vec[8+largest], vec[12+largest]})
	if err != nil {
		return [4]T{}, err
	}
	return [4]T{T(u[0]), T(u[1]), T(u[2]), T(u[3])}, nil
}

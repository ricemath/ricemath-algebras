package algebras

import "math"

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

func rotUnit(name string, a []float64) ([]float64, error) {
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

func rotNorm3(v []float64) float64 { return math.Hypot(math.Hypot(v[0], v[1]), v[2]) }

func rotToMatrix(q []float64) []float64 {
	w, x, y, z := q[0], q[1], q[2], q[3]
	return []float64{
		1 - 2*(y*y+z*z), 2 * (x*y - w*z), 2 * (x*z + w*y),
		2 * (x*y + w*z), 1 - 2*(x*x+z*z), 2 * (y*z - w*x),
		2 * (x*z - w*y), 2 * (y*z + w*x), 1 - 2*(x*x+y*y),
	}
}

func rotProduct(a, b []float64) []float64 {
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
	u, err := rotUnit("axis", axis)
	if err != nil {
		return nil, err
	}
	h := angle / 2
	s := math.Sin(h)
	return rotUnit("axis", []float64{math.Cos(h), u[0] * s, u[1] * s, u[2] * s})
}

func rotFromVector(v []float64) ([]float64, error) {
	if err := rotFinite("vector", v); err != nil {
		return nil, err
	}
	angle := rotNorm3(v)
	if math.IsInf(angle, 0) {
		return nil, &NoValueError{Reason: "the vector length is not representable"}
	}
	if angle <= math.Sqrt(2.220446049250313e-16) {
		return rotUnit("vector", []float64{1, v[0] / 2, v[1] / 2, v[2] / 2})
	}
	return rotFromAxisAngle(v, angle)
}

func rotToAxisAngle(qin []float64) ([]float64, float64, error) {
	q, err := rotUnit("q", qin)
	if err != nil {
		return nil, 0, err
	}
	if q[0] < 0 {
		for i := range q {
			q[i] = -q[i]
		}
	}
	vec := q[1:4]
	length := rotNorm3(vec)
	if length <= 0 {
		return []float64{1, 0, 0}, 0, nil
	}
	axis, err := rotUnit("q", vec)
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
	u, err := rotUnit("matrix", q)
	if err != nil {
		return [4]T{}, err
	}
	return [4]T{T(u[0]), T(u[1]), T(u[2]), T(u[3])}, nil
}

// ToAxisAngle returns the unit axis and the angle in [0, 2*pi] of a quaternion; the
// angle is 2*atan2(|v|, w) with w made nonnegative. The identity gives axis (1, 0, 0) and angle 0.
func ToAxisAngle[T float32 | float64](q [4]T) ([3]T, T, error) {
	axis, angle, err := rotToAxisAngle(rotFloats(q[:]))
	if err != nil {
		return [3]T{}, 0, err
	}
	return [3]T{T(axis[0]), T(axis[1]), T(axis[2])}, T(angle), nil
}

// FromRotationVector exponentiates a rotation vector: its direction is the axis and its length the angle.
func FromRotationVector[T float32 | float64](v [3]T) ([4]T, error) {
	q, err := rotFromVector(rotFloats(v[:]))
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
	default:
		return 2, 1, 0, true, true
	}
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
		q = rotProduct(r, q)
	}
	u, err := rotUnit("angles", q)
	if err != nil {
		return [4]T{}, err
	}
	return [4]T{T(u[0]), T(u[1]), T(u[2]), T(u[3])}, nil
}

// ToEuler extracts fixed-axis Euler angles and a gimbal-lock flag. At lock the third angle is zero.
func ToEuler[T float32 | float64](q [4]T, order EulerOrder) ([3]T, bool, error) {
	if err := eulerValid(order); err != nil {
		return [3]T{}, false, err
	}
	u, err := rotUnit("q", rotFloats(q[:]))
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
		q, err := rotUnit("quaternions", rotFloats(qq[:]))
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
	u, err := rotUnit("mean", []float64{vec[largest], vec[4+largest], vec[8+largest], vec[12+largest]})
	if err != nil {
		return [4]T{}, err
	}
	return [4]T{T(u[0]), T(u[1]), T(u[2]), T(u[3])}, nil
}

package algebras

import (
	"math"
	"math/big"
)

// ZeroDivisorTest is a certified yes, no, or undecided result for floating sedenions.
type ZeroDivisorTest uint8

const (
	// ZeroDivisorNo means zero input or a quartic interval excluding zero.
	ZeroDivisorNo ZeroDivisorTest = iota
	// ZeroDivisorYes means nonzero input with exactly zero quartic.
	ZeroDivisorYes
	// ZeroDivisorUnknown means rounding bounds contain zero and nonzero values.
	ZeroDivisorUnknown
)

func sedenionSignature() *Signature { return &Signature{gammas: []int8{-1, -1, -1, -1}} }

func sedenionQuarticNorm[T ExactScalar[T]](v []T) (norm T, err error) {
	n := v[0].exactZero()
	for i := 0; i < 8; i++ {
		x, err := v[i].ExactMul(v[i])
		if err != nil {
			return n, err
		}
		y, err := v[i+8].ExactMul(v[i+8])
		if err != nil {
			return n, err
		}
		n, err = n.ExactAdd(x)
		if err != nil {
			return n, err
		}
		n, err = n.ExactAdd(y)
		if err != nil {
			return n, err
		}
	}
	return n, nil
}

func quarticExact[T ExactScalar[T]](v []T) (quartic T, err error) {
	n, err := sedenionQuarticNorm(v)
	if err != nil {
		return n, err
	}
	aa, err := NormExact(&Signature{gammas: []int8{-1, -1, -1}}, append([]T{v[0].exactZero()}, v[1:8]...))
	if err != nil {
		return n, err
	}
	bb, err := NormExact(&Signature{gammas: []int8{-1, -1, -1}}, append([]T{v[0].exactZero()}, v[9:16]...))
	if err != nil {
		return n, err
	}
	ab := v[0].exactZero()
	for i := 1; i < 8; i++ {
		xy, e := v[i].ExactMul(v[i+8])
		if e != nil {
			return n, e
		}
		ab, e = ab.ExactAdd(xy)
		if e != nil {
			return n, e
		}
	}

	a, err := aa.ExactMul(bb)
	if err != nil {
		return n, err
	}
	b, err := ab.ExactMul(ab)
	if err != nil {
		return n, err
	}
	t, err := a.ExactSub(b)
	if err != nil {
		return n, err
	}
	t, err = t.ExactAdd(t)
	if err != nil {
		return n, err
	}
	t, err = t.ExactAdd(t)
	if err != nil {
		return n, err
	}
	n, err = n.ExactMul(n)
	if err != nil {
		return n, err
	}
	return n.ExactSub(t)
}

// checkedInteger preserves the exact i64 operation boundaries of Rust's ExactScalar.
type checkedInteger int64

func (x checkedInteger) ExactAdd(y checkedInteger) (checkedInteger, error) {
	v, e := (Arithmetic[int64]{}).CheckedAdd(int64(x), int64(y))
	return checkedInteger(v), e
}

func (x checkedInteger) ExactSub(y checkedInteger) (checkedInteger, error) {
	v, e := (Arithmetic[int64]{}).CheckedSub(int64(x), int64(y))
	return checkedInteger(v), e
}

func (x checkedInteger) ExactMul(y checkedInteger) (checkedInteger, error) {
	v, e := (Arithmetic[int64]{}).CheckedMul(int64(x), int64(y))
	return checkedInteger(v), e
}

func (x checkedInteger) ExactDiv(y checkedInteger) (checkedInteger, error) {
	if y == 0 || (x == math.MinInt64 && y == -1) || x%y != 0 {
		return 0, &NoValueError{Reason: "integer quotient is not representable"}
	}
	return x / y, nil
}

// ExactNeg returns the additive inverse, with checked bounded arithmetic.
func (x checkedInteger) ExactNeg() (checkedInteger, error) {
	v, e := (Arithmetic[int64]{}).CheckedNeg(int64(x))
	return checkedInteger(v), e
}
func (checkedInteger) exactZero() checkedInteger { return 0 }
func (checkedInteger) exactOne() checkedInteger  { return 1 }
func (checkedInteger) exactValid() bool          { return true }

func checkedSedenion(v []int64) ([]checkedInteger, error) {
	if err := checkElement(sedenionSignature(), "v", v); err != nil {
		return nil, err
	}
	result := make([]checkedInteger, len(v))
	for i, x := range v {
		result[i] = checkedInteger(x)
	}
	return result, nil
}

// ZeroDivisorQuartic returns N^2-4*(|a|^2*|b|^2-(a.b)^2) for 16 integer coefficients.
// Coefficients are dimensionless; any checked i64 overflow returns NoValue.
func ZeroDivisorQuartic(v []int64) (int64, error) {
	a, err := checkedSedenion(v)
	if err != nil {
		return 0, err
	}
	d, err := quarticExact(a)
	return int64(d), err
}

// LeftDeterminant returns N^4*D2^2, the determinant of left multiplication by v.
func LeftDeterminant(v []int64) (int64, error) {
	a, err := checkedSedenion(v)
	if err != nil {
		return 0, err
	}
	n, err := NormExact(sedenionSignature(), a)
	if err != nil {
		return 0, err
	}
	n, err = n.ExactMul(n)
	if err != nil {
		return 0, err
	}
	n, err = n.ExactMul(n)
	if err != nil {
		return 0, err
	}
	d, err := quarticExact(a)
	if err != nil {
		return 0, err
	}
	d, err = d.ExactMul(d)
	if err != nil {
		return 0, err
	}
	result, err := n.ExactMul(d)
	return int64(result), err
}

// IsZeroDivisor tests D2=0 exactly, excluding the zero element.
func IsZeroDivisor(v []int64) (bool, error) {
	if _, err := checkedSedenion(v); err != nil {
		return false, err
	}
	nonzero := false
	for _, x := range v {
		nonzero = nonzero || x != 0
	}
	if !nonzero {
		return false, nil
	}
	d, err := ZeroDivisorQuartic(v)
	return d == 0, err
}

// IsZeroDivisorFloat encloses every quartic arithmetic operation with outward rounding.
// Exact operations remain points; finite inputs of length 16 are required.
func IsZeroDivisorFloat[T float32 | float64](v []T) (ZeroDivisorTest, error) {
	if err := checkElement(sedenionSignature(), "v", v); err != nil {
		return ZeroDivisorNo, err
	}
	nonzero := false
	bounds := make([]floatBound[T], 16)
	for i, x := range v {
		nonzero = nonzero || x != 0
		bounds[i] = floatBound[T]{x, x}
	}
	if !nonzero {
		return ZeroDivisorNo, nil
	}
	d, err := quarticExact(bounds)
	if err != nil {
		return ZeroDivisorNo, err
	}
	if d.lo > 0 || d.hi < 0 {
		return ZeroDivisorNo, nil
	}
	if d.lo == 0 && d.hi == 0 {
		return ZeroDivisorYes, nil
	}
	return ZeroDivisorUnknown, nil
}

// Annihilator writes an exact right-kernel basis of L_v, scaled without fractional entries.
// The returned dimension is 16 for zero, 4 for nonzero zero divisors, and 0 otherwise.
func Annihilator(v []int64, out [][16]int64) (int, error) {
	a, err := checkedSedenion(v)
	if err != nil {
		return 0, err
	}
	d, err := quarticExact(a)
	if err != nil {
		return 0, err
	}
	if d != 0 {
		return 0, nil
	}
	var matrix [16][16]checkedInteger
	sig := sedenionSignature()
	for i := range matrix {
		for j := range matrix[i] {
			x := a[i^j]
			if sign(sig, i^j, j) < 0 {
				x, err = x.ExactNeg()
				if err != nil {
					return 0, err
				}
			}
			matrix[i][j] = x
		}
	}
	pivots, scale, err := eliminateSedenion(&matrix)
	if err != nil {
		return 0, err
	}
	count := 16 - len(pivots)
	if err := checkOut(out, count); err != nil {
		return 0, err
	}
	if err := writeSedenionKernel(&matrix, pivots, scale, out); err != nil {
		return 0, err
	}
	return count, nil
}

func writeSedenionKernel(matrix *[16][16]checkedInteger, pivots []int, scale checkedInteger, out [][16]int64) error {
	used := [16]bool{}
	for _, p := range pivots {
		used[p] = true
	}
	written := 0
	for f := 0; f < 16; f++ {
		if used[f] {
			continue
		}
		var w [16]int64
		w[f] = int64(scale)
		for r, c := range pivots {
			value, e := matrix[r][f].ExactNeg()
			if e != nil {
				return e
			}
			w[c] = int64(value)
		}
		out[written] = w
		written++
	}
	return nil
}

func eliminateSedenion(m *[16][16]checkedInteger) ([]int, checkedInteger, error) {
	pivots := make([]int, 0, 16)
	prev := checkedInteger(1)
	for c := 0; c < 16; c++ {
		rank := len(pivots)
		r := rank
		for r < 16 && m[r][c] == 0 {
			r++
		}
		if r == 16 {
			continue
		}
		m[r], m[rank] = m[rank], m[r]
		p := m[rank][c]
		for i := 0; i < 16; i++ {
			if i == rank {
				continue
			}
			f := m[i][c]
			for j := 0; j < 16; j++ {
				x, e := p.ExactMul(m[i][j])
				if e != nil {
					return nil, 0, e
				}
				y, e := f.ExactMul(m[rank][j])
				if e != nil {
					return nil, 0, e
				}
				x, e = x.ExactSub(y)
				if e != nil {
					return nil, 0, e
				}
				m[i][j], e = x.ExactDiv(prev)
				if e != nil {
					return nil, 0, e
				}
			}
		}
		pivots = append(pivots, c)
		prev = p
	}
	return pivots, prev, nil
}

// ZeroDivisorPlanes returns the 42 coordinate planes containing both e_i+e_j and e_i-e_j.
func ZeroDivisorPlanes() [42][2]uint8 {
	var result [42][2]uint8
	count := 0
	for i := 0; i < 16; i++ {
		for j := i + 1; j < 16; j++ {
			v := make([]int64, 16)
			v[i], v[j] = 1, 1
			yes, err := IsZeroDivisor(v)
			if err == nil && yes {
				result[count] = [2]uint8{uint8(i), uint8(j)}
				count++
			}
		}
	}
	return result
}

// Exact float comparisons use rational values solely to decide whether rounding occurred.
func exactFloatResult[T float32 | float64](x T, exact *big.Rat) (floatBound[T], error) {
	if !(Arithmetic[T]{}).IsValid(x) {
		return floatBound[T]{}, &NoValueError{Reason: "interval overflow"}
	}
	if new(big.Rat).SetFloat64(float64(x)).Cmp(exact) == 0 {
		return floatBound[T]{x, x}, nil
	}
	lo, hi := T(math.Nextafter(float64(x), math.Inf(-1))), T(math.Nextafter(float64(x), math.Inf(1)))
	if _, ok := any(x).(float32); ok {
		lo, hi = T(math.Nextafter32(float32(x), float32(math.Inf(-1)))), T(math.Nextafter32(float32(x), float32(math.Inf(1))))
	}
	if !(Arithmetic[T]{}).IsValid(lo) || !(Arithmetic[T]{}).IsValid(hi) {
		return floatBound[T]{}, &NoValueError{Reason: "interval endpoint overflow"}
	}
	return floatBound[T]{lo, hi}, nil
}

type floatBound[T float32 | float64] struct{ lo, hi T }

func (floatBound[T]) exactZero() floatBound[T] { return floatBound[T]{} }
func (floatBound[T]) exactOne() floatBound[T]  { return floatBound[T]{1, 1} }
func (floatBound[T]) exactValid() bool         { return true }

// ExactNeg returns the additive inverse, with checked bounded arithmetic.
func (x floatBound[T]) ExactNeg() (floatBound[T], error)                { return floatBound[T]{-x.hi, -x.lo}, nil }
func (x floatBound[T]) ExactDiv(y floatBound[T]) (floatBound[T], error) { return x.boundOp(y, '/') }
func (x floatBound[T]) ExactAdd(y floatBound[T]) (floatBound[T], error) { return x.boundOp(y, '+') }
func (x floatBound[T]) ExactSub(y floatBound[T]) (floatBound[T], error) {
	z, err := y.ExactNeg()
	if err != nil {
		return z, err
	}
	return x.boundOp(z, '+')
}
func (x floatBound[T]) ExactMul(y floatBound[T]) (floatBound[T], error) { return x.boundOp(y, '*') }
func (x floatBound[T]) boundOp(y floatBound[T], op byte) (floatBound[T], error) {
	lo, hi := T(math.Inf(1)), T(math.Inf(-1))
	for _, a := range []T{x.lo, x.hi} {
		for _, b := range []T{y.lo, y.hi} {
			ar, br := new(big.Rat).SetFloat64(float64(a)), new(big.Rat).SetFloat64(float64(b))
			var z T
			var r *big.Rat
			switch op {
			case '+':
				z, r = a+b, new(big.Rat).Add(ar, br)
			case '*':
				z, r = T(a*b), new(big.Rat).Mul(ar, br)
			default:
				return floatBound[T]{}, &NoValueError{Reason: "unsupported interval operation"}
			}
			p, err := exactFloatResult(z, r)
			if err != nil {
				return floatBound[T]{}, err
			}
			if p.lo < lo {
				lo = p.lo
			}
			if p.hi > hi {
				hi = p.hi
			}
		}
	}
	return floatBound[T]{lo, hi}, nil
}

func kernelResidual[T float32 | float64](v [16]T, q [][16]T) [16]T {
	for pass := 0; pass < 2; pass++ {
		for _, basis := range q {
			dot := T(0)
			for i, x := range v {
				dot += T(x * basis[i])
			}
			for i := range v {
				v[i] -= T(dot * basis[i])
			}
		}
	}
	return v
}

func extendKernel[T float32 | float64](candidates [][16]T, q *[][16]T, tol T) bool {
	var best [16]T
	norm := T(-1)
	for _, candidate := range candidates {
		residual := kernelResidual(candidate, *q)
		sum := T(0)
		for _, x := range residual {
			sum += T(x * x)
		}
		length := T(math.Sqrt(float64(sum)))
		if length > norm {
			best, norm = residual, length
		}
	}
	if norm <= tol {
		return false
	}
	for i := range best {
		best[i] /= norm
	}
	*q = append(*q, best)
	return true
}

// AnnihilatorFloat writes an orthonormal right-kernel basis, using two-pass Gram-Schmidt.
// The numerical rank cutoff is 1024*epsilon*|v|, matching Rust; this is not a certified rank.
func AnnihilatorFloat[T float32 | float64](v []T, out [][16]T) (int, error) {
	if err := checkElement(sedenionSignature(), "v", v); err != nil {
		return 0, err
	}
	rows, unit := make([][16]T, 16), make([][16]T, 16)
	sig := sedenionSignature()
	sum := T(0)
	for i, x := range v {
		sum += T(x * x)
		unit[i][i] = 1
		for j := range rows[i] {
			value := v[i^j]
			if sign(sig, i^j, j) < 0 {
				value = -value
			}
			rows[i][j] = value
		}
	}
	if !(Arithmetic[T]{}).IsValid(sum) {
		return 0, &NoValueError{Reason: "norm overflow"}
	}
	tol := T(T(math.Sqrt(float64(sum)))*(FloatArithmetic[T]{}).Epsilon()) * 1024
	q := make([][16]T, 0, 16)
	for len(q) < 16 {
		if !extendKernel(rows, &q, tol) {
			break
		}
	}
	rank := len(q)
	for len(q) < 16 {
		if !extendKernel(unit, &q, T(0.25)) {
			break
		}
	}
	count := len(q) - rank
	if err := checkOut(out, count); err != nil {
		return 0, err
	}
	copy(out, q[rank:])
	return count, nil
}

func twoTermMarks(levels int) (map[int]uint8, error) {
	if levels > 6 {
		return nil, &InvalidInputError{Name: "levels", Reason: "levels is 1 to 6"}
	}
	sig, err := SignatureStandard(levels)
	if err != nil {
		return nil, err
	}
	flags, n := map[int]uint8{}, sig.Dim()
	for i := 0; i < n; i++ {
		for j := i + 1; j < n; j++ {
			for bit, s := range [2]int8{1, -1} {
			search:
				for k := 0; k < n; k++ {
					for l := k + 1; l < n; l++ {
						for _, t := range [2]int8{1, -1} {
							if (k != i || l != j || t != s) && twoTermZero(sig, i, j, k, l, s, t) {
								flags[i*64+j] |= 1 << bit
								break search
							}
						}
					}
				}
			}
		}
	}
	return flags, nil
}

// TwoTermZeroDivisorCount counts the elements e_i+e_j and e_i-e_j (i<j) of the standard algebra
// with `levels` doublings (1 to 6) that are zero divisors of another two-term element, and the
// planes (i, j) that hold them. The values are dimensionless counts: 16: (84, 42).
func TwoTermZeroDivisorCount(levels int) (elements, planes int, err error) {
	flags, err := twoTermMarks(levels)
	if err != nil {
		return 0, 0, err
	}
	for _, f := range flags {
		elements += int(f&1) + int(f>>1&1)
		planes++
	}
	return elements, planes, nil
}

// TwoTermZeroDivisorPlanes writes the planes [i, j] (i<j) that hold a two-term zero divisor into
// out in order and returns their number, also when out is too short.
func TwoTermZeroDivisorPlanes(levels int, out [][2]uint8) (int, error) {
	flags, err := twoTermMarks(levels)
	if err != nil {
		return 0, err
	}
	count := 0
	for idx := 0; idx < 4096; idx++ {
		if flags[idx] != 0 {
			if count < len(out) {
				out[count] = [2]uint8{uint8(idx / 64), uint8(idx % 64)}
			}
			count++
		}
	}
	return count, nil
}

// ZeroDivisorFromOctonions writes the sedenion zero divisor (a, b) made of two orthonormal
// imaginary octonions (7 numbers each): out[1:8] is a and out[9:16] is b. out holds 16 entries.
// Orthonormality is tested within 1024 epsilon.
func ZeroDivisorFromOctonions[T float32 | float64](a, b, out []T) error {
	if len(a) != 7 || len(b) != 7 || len(out) < 16 {
		return &InvalidInputError{Name: "a", Reason: "7 + 7 coefficients and 16 output entries are needed"}
	}
	dot := func(x, y []T) (s T) {
		for i := range x {
			s += x[i] * y[i]
		}
		return s
	}
	for _, x := range append(append([]T{}, a...), b...) {
		if !(Arithmetic[T]{}).IsValid(x) {
			return &InvalidInputError{Name: "a", Reason: "finite coefficients are needed"}
		}
	}
	abs := func(x T) T { return T(math.Abs(float64(x))) }
	tol := (FloatArithmetic[T]{}).Epsilon() * 1024
	if abs(dot(a, a)-1) > tol || abs(dot(b, b)-1) > tol || abs(dot(a, b)) > tol {
		return &InvalidInputError{Name: "a", Reason: "a and b must be orthonormal"}
	}
	for i := 0; i < 16; i++ {
		out[i] = 0
	}
	copy(out[1:8], a)
	copy(out[9:16], b)
	return nil
}

// AnnihilatorAngles writes the four principal angles in [0, pi/2] between the annihilators of
// the sedenion zero divisors v and u, smallest first, into out (4 entries at least). The error
// is about 64 eps absolute. The method is a one-sided Jacobi iteration on A B^T and the residual.
func AnnihilatorAngles[T float32 | float64](v, u, out []T) error {
	if len(out) < 4 {
		return &InvalidInputError{Name: "out", Reason: "4 entries are needed"}
	}
	var bases [2][16][16]T
	for n, x := range [2][]T{v, u} {
		if err := annihilatorBasis(x, &bases[n]); err != nil {
			return err
		}
	}
	const stack = 20
	var cols [4][stack]T
	annihilatorColumns(&bases[0], &bases[1], &cols)
	if !jacobiSweeps(&cols) {
		return &NoValueError{Reason: "the Jacobi sweeps did not converge"}
	}
	var found [4]T
	for i := range found {
		norm := func(lo, hi int) T {
			var s T
			for _, x := range cols[i][lo:hi] {
				s += x * x
			}
			return T(math.Sqrt(float64(s)))
		}
		found[i] = T(math.Atan2(float64(norm(4, stack)), float64(norm(0, 4))))
	}
	for i := 1; i < 4; i++ {
		for j := i; j > 0 && found[j-1] > found[j]; j-- {
			found[j-1], found[j] = found[j], found[j-1]
		}
	}
	copy(out, found[:])
	return nil
}

// annihilatorBasis writes the four basis rows of the annihilator of the zero divisor x.
func annihilatorBasis[T float32 | float64](x []T, basis *[16][16]T) error {
	test, err := IsZeroDivisorFloat(x)
	if err != nil {
		return err
	}
	if test == ZeroDivisorNo {
		return &InvalidInputError{Name: "v", Reason: "the input is not a zero divisor"}
	}
	rows := make([][16]T, 16)
	k, err := AnnihilatorFloat(x, rows)
	if err != nil {
		return err
	}
	if k != 4 {
		return &NoValueError{Reason: "the test cannot decide that the input is a zero divisor"}
	}
	copy(basis[:], rows[:k])
	return nil
}

// annihilatorColumns builds the columns of A B^T and the residual of each row of b.
func annihilatorColumns[T float32 | float64](a, b *[16][16]T, cols *[4][20]T) {
	for j := 0; j < 4; j++ {
		for i := 0; i < 4; i++ {
			for k := 0; k < 16; k++ {
				cols[j][i] += a[i][k] * b[j][k]
			}
		}
		for k := 0; k < 16; k++ {
			r := b[j][k]
			for i := 0; i < 4; i++ {
				r -= cols[j][i] * a[i][k]
			}
			cols[j][4+k] = r
		}
	}
}

// jacobiRotate rotates the columns p and q when they are not yet orthogonal. It reports a rotation.
func jacobiRotate[T float32 | float64](cols *[4][20]T, p, q int, eps, floor T) bool {
	var alpha, beta, gamma T
	for k := 0; k < 4; k++ {
		alpha += cols[p][k] * cols[p][k]
		beta += cols[q][k] * cols[q][k]
		gamma += cols[p][k] * cols[q][k]
	}
	if gamma == 0 || T(math.Abs(float64(gamma))) <= eps*T(math.Sqrt(float64(alpha*beta))) || (alpha <= floor && beta <= floor) {
		return false
	}
	zeta := (beta - alpha) / (2 * gamma)
	sgn := T(1)
	if zeta < 0 {
		sgn = -1
	}
	t := sgn / (T(math.Abs(float64(zeta))) + T(math.Sqrt(float64(1+zeta*zeta))))
	c := 1 / T(math.Sqrt(float64(1+t*t)))
	s := c * t
	for k := 0; k < 20; k++ {
		x, y := cols[p][k], cols[q][k]
		cols[p][k], cols[q][k] = c*x-s*y, s*x+c*y
	}
	return true
}

// jacobiSweeps runs one-sided Jacobi sweeps and reports whether they converged.
func jacobiSweeps[T float32 | float64](cols *[4][20]T) bool {
	eps := (FloatArithmetic[T]{}).Epsilon()
	floor := eps * eps
	for sweep := 0; sweep < 60; sweep++ {
		rotated := false
		for p := 0; p < 4; p++ {
			for q := p + 1; q < 4; q++ {
				if jacobiRotate(cols, p, q, eps, floor) {
					rotated = true
				}
			}
		}
		if !rotated {
			return true
		}
	}
	return false
}

// Side selects left or right multiplication for the any-dimension tests.
type Side int

// Left and Right name the two sides of a zero divisor.
const (
	Left Side = iota
	Right
)

func sideSign(sig *Signature, side Side, k, j int) int8 {
	if side == Left {
		return sign(sig, k^j, j)
	}
	return sign(sig, j, k^j)
}

func zdWork[T int64 | float32 | float64](sig *Signature, side Side, v, work []T) (int, error) {
	if err := checkElement(sig, "v", v); err != nil {
		return 0, err
	}
	n := sig.Dim()
	if len(work) < n*n {
		return 0, &InvalidInputError{Name: "work", Reason: "must hold dim * dim entries"}
	}
	ar := Arithmetic[T]{}
	for k := 0; k < n; k++ {
		for j := 0; j < n; j++ {
			x := v[k^j]
			if sideSign(sig, side, k, j) < 0 {
				var err error
				if x, err = ar.CheckedNeg(x); err != nil {
					return 0, err
				}
			}
			work[k*n+j] = x
		}
	}
	return n, nil
}

// ZeroDivisorWorkLen returns the work length 4^levels of the any-dimension functions.
func ZeroDivisorWorkLen(levels int) int { return 1 << (2 * levels) }

func zdEliminate(work []int64, n int, pivots *[64]int) (rank int, prev int64, err error) {
	prev = 1
	ar := Arithmetic[int64]{}
	for col := 0; col < n; col++ {
		p := -1
		for r := rank; r < n; r++ {
			if work[r*n+col] != 0 {
				p = r
				break
			}
		}
		if p < 0 {
			continue
		}
		for j := 0; j < n; j++ {
			work[p*n+j], work[rank*n+j] = work[rank*n+j], work[p*n+j]
		}
		piv := work[rank*n+col]
		for i := 0; i < n; i++ {
			if i == rank {
				continue
			}
			a := work[i*n+col]
			for j := 0; j < n; j++ {
				t1, e1 := ar.CheckedMul(piv, work[i*n+j])
				t2, e2 := ar.CheckedMul(a, work[rank*n+j])
				if ferr := firstErr(e1, e2); ferr != nil {
					return 0, 0, ferr
				}
				d, e := ar.CheckedSub(t1, t2)
				if e != nil {
					return 0, 0, e
				}
				work[i*n+j] = d / prev
			}
		}
		pivots[rank] = col
		prev = piv
		rank++
	}
	return rank, prev, nil
}

// IsZeroDivisorIn tests exactly whether v is a zero divisor of one side in the standard algebra
// of sig (up to dimension 64). work holds dim*dim entries. Overflow returns ErrNoValue.
func IsZeroDivisorIn(sig *Signature, side Side, v, work []int64) (bool, error) {
	n, err := zdWork(sig, side, v, work)
	if err != nil {
		return false, err
	}
	zero := true
	for _, x := range v {
		zero = zero && x == 0
	}
	if zero {
		return false, nil
	}
	var pivots [64]int
	rank, _, err := zdEliminate(work, n, &pivots)
	return rank < n, err
}

// AnnihilatorIn writes an integer right-kernel basis of the chosen side of v into out (dim
// entries per vector) and returns its dimension, also when out is too short.
func AnnihilatorIn(sig *Signature, side Side, v, work, out []int64) (int, error) {
	n, err := zdWork(sig, side, v, work)
	if err != nil {
		return 0, err
	}
	var pivots [64]int
	rank, d, err := zdEliminate(work, n, &pivots)
	if err != nil {
		return 0, err
	}
	var isPivot [64]bool
	for _, c := range pivots[:rank] {
		isPivot[c] = true
	}
	count := 0
	for f := 0; f < n; f++ {
		if isPivot[f] {
			continue
		}
		if (count+1)*n <= len(out) {
			slot := out[count*n : (count+1)*n]
			for i := range slot {
				slot[i] = 0
			}
			slot[f] = d
			for r, c := range pivots[:rank] {
				if slot[c], err = (Arithmetic[int64]{}).CheckedNeg(work[r*n+f]); err != nil {
					return 0, err
				}
			}
		}
		count++
	}
	return count, nil
}

func zdFloatTol[T float32 | float64](work []T, n int) T {
	var biggest T
	for _, x := range work[:n*n] {
		if a := T(math.Abs(float64(x))); a > biggest {
			biggest = a
		}
	}
	return biggest * (FloatArithmetic[T]{}).Epsilon() * T(16*n)
}

func zdEliminateFloat[T float32 | float64](work []T, n int, pivots *[64]int) (rank int, smallest, rejected T) {
	tol := zdFloatTol(work, n)
	smallest = (FloatArithmetic[T]{}).Max()
	for col := 0; col < n; col++ {
		best, mag := rank, T(0)
		for r := rank; r < n; r++ {
			if m := T(math.Abs(float64(work[r*n+col]))); m > mag {
				mag, best = m, r
			}
		}
		if mag <= tol {
			if mag > rejected {
				rejected = mag
			}
			continue
		}
		for j := 0; j < n; j++ {
			work[best*n+j], work[rank*n+j] = work[rank*n+j], work[best*n+j]
		}
		p := work[rank*n+col]
		for j := 0; j < n; j++ {
			work[rank*n+j] /= p
		}
		for i := 0; i < n; i++ {
			if i == rank {
				continue
			}
			a := work[i*n+col]
			for j := 0; j < n; j++ {
				work[i*n+j] -= a * work[rank*n+j]
			}
		}
		if mag < smallest {
			smallest = mag
		}
		pivots[rank] = col
		rank++
	}
	return rank, smallest, rejected
}

// IsZeroDivisorFloatIn is the floating test for any dimension up to 64: Yes, No or Unknown.
func IsZeroDivisorFloatIn[T float32 | float64](sig *Signature, side Side, v, work []T) (ZeroDivisorTest, error) {
	n, err := zdWork(sig, side, v, work)
	if err != nil {
		return ZeroDivisorNo, err
	}
	zero := true
	for _, x := range v {
		zero = zero && x == 0
	}
	if zero {
		return ZeroDivisorNo, nil
	}
	tol := zdFloatTol(work, n)
	var pivots [64]int
	rank, smallest, rejected := zdEliminateFloat(work, n, &pivots)
	if rank == n {
		if smallest > tol*1024 {
			return ZeroDivisorNo, nil
		}
		return ZeroDivisorUnknown, nil
	}
	if rejected*1024 < smallest {
		return ZeroDivisorYes, nil
	}
	return ZeroDivisorUnknown, nil
}

// AnnihilatorFloatIn writes an orthonormal kernel basis (dim entries per vector) into out and
// returns its dimension, also when out is too short.
func AnnihilatorFloatIn[T float32 | float64](sig *Signature, side Side, v, work, out []T) (int, error) {
	n, err := zdWork(sig, side, v, work)
	if err != nil {
		return 0, err
	}
	var pivots [64]int
	rank, _, _ := zdEliminateFloat(work, n, &pivots)
	var isPivot [64]bool
	for _, c := range pivots[:rank] {
		isPivot[c] = true
	}
	count := 0
	for f := 0; f < n; f++ {
		if isPivot[f] {
			continue
		}
		if (count+1)*n <= len(out) {
			slot := out[count*n : (count+1)*n]
			for i := range slot {
				slot[i] = 0
			}
			slot[f] = 1
			for r, c := range pivots[:rank] {
				slot[c] = -work[r*n+f]
			}
		}
		count++
	}
	for a := 0; a < count && (a+1)*n <= len(out); a++ {
		va := out[a*n : (a+1)*n]
		for pass := 0; pass < 2; pass++ {
			for b := 0; b < a; b++ {
				vb := out[b*n : (b+1)*n]
				var dot T
				for i := range va {
					dot += va[i] * vb[i]
				}
				for i := range va {
					va[i] -= dot * vb[i]
				}
			}
		}
		var sum T
		for _, x := range va {
			sum += x * x
		}
		norm := T(math.Sqrt(float64(sum)))
		if norm == 0 {
			return 0, &NoValueError{Reason: "the annihilator basis is degenerate"}
		}
		for i := range va {
			va[i] /= norm
		}
	}
	return count, nil
}

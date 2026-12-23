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

func sedenionQuarticNorm[T ExactScalar[T]](v []T) (T, error) {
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

func quarticExact[T ExactScalar[T]](v []T) (T, error) {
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

package algebras

import (
	"math"
	"math/big"
)

// Integral quaternions (the Hurwitz order) and integral octonions (the E8 lattice).
// An element is an array of doubled coordinates: the value 1/2 is stored as 1.
// Every step is checked; an int64 overflow is a NoValueError.

// integralLines holds the seven lines {a, b, a xor b} of the table, as masks of the places.
var integralLines = [7]uint8{0b0000_1110, 0b0011_0010, 0b1100_0010, 0b0101_0100, 0b1010_0100, 0b1001_1000, 0b0110_1000}

func integralCoset(c int) uint8 {
	switch {
	case c == 0:
		return 0
	case c == 1:
		return 0xFF
	case c <= 8:
		return integralLines[c-2] | 1
	default:
		return ^(integralLines[c-9] | 1)
	}
}

func integralOdd(x []int64) uint8 {
	var m uint8
	for i, v := range x {
		if v&1 != 0 {
			m |= 1 << uint(i)
		}
	}
	return m
}

func integralSwap[T any](x [8]T, order int) [8]T {
	x[0], x[order] = x[order], x[0]
	return x
}

func integralOrder(order int) error {
	if order < 1 || order > 7 {
		return &InvalidInputError{Name: "order", Reason: "must be from 1 to 7"}
	}
	return nil
}

func integralInS(x [8]int64) bool {
	m := integralOdd(x[:])
	for c := 0; c < 16; c++ {
		if integralCoset(c) == m {
			return true
		}
	}
	return false
}

// IsHurwitz reports whether x (doubled coordinates) is a Hurwitz quaternion: all four have the same parity.
func IsHurwitz(x [4]int64) bool {
	m := integralOdd(x[:])
	return m == 0 || m == 0b1111
}

// IsIntegralOctonion reports whether x (doubled coordinates) is in the integral order number order (1 to 7).
// Errors: InvalidInput for an order outside 1 to 7.
func IsIntegralOctonion(order int, x [8]int64) (bool, error) {
	if err := integralOrder(order); err != nil {
		return false, err
	}
	return integralInS(integralSwap(x, order)), nil
}

func integralHalve(p []int64) error {
	for i, v := range p {
		if v&1 != 0 {
			return &InvalidInputError{Name: "a", Reason: "product is not integral"}
		}
		p[i] = v / 2
	}
	return nil
}

func integralSumSquares(a []int64) (int64, error) {
	var s int64
	for _, v := range a {
		sq, err := checkedMulInt(v, v)
		if err != nil {
			return 0, err
		}
		if s, err = checkedAddInt(s, sq); err != nil {
			return 0, err
		}
	}
	return s, nil
}

func checkedMulInt(a, b int64) (int64, error) {
	if a == 0 || b == 0 {
		return 0, nil
	}
	p := a * b
	if p/b != a || (a == -1 && b == math.MinInt64) || (b == -1 && a == math.MinInt64) {
		return 0, &NoValueError{Reason: "integer overflow"}
	}
	return p, nil
}

func checkedAddInt(a, b int64) (int64, error) {
	s := a + b
	if (a >= 0) == (b >= 0) && (s >= 0) != (a >= 0) {
		return 0, &NoValueError{Reason: "integer overflow"}
	}
	return s, nil
}

func checkedSubInt(a, b int64) (int64, error) {
	if b == math.MinInt64 {
		if a >= 0 {
			return 0, &NoValueError{Reason: "integer overflow"}
		}
		return a - b, nil
	}
	return checkedAddInt(a, -b)
}

func integralSub(a, b []int64) ([]int64, error) {
	out := make([]int64, len(a))
	for i := range a {
		v, err := checkedSubInt(a[i], b[i])
		if err != nil {
			return nil, err
		}
		out[i] = v
	}
	return out, nil
}

func integralStd(levels int) *Signature {
	s, err := SignatureStandard(levels)
	if err != nil {
		panic(err)
	}
	return s
}

// HurwitzMul returns a*b of two Hurwitz quaternions (doubled coordinates).
// Errors: InvalidInput when an argument is not Hurwitz; NoValue on overflow.
func HurwitzMul(a, b [4]int64) ([4]int64, error) {
	var r [4]int64
	if !IsHurwitz(a) || !IsHurwitz(b) {
		return r, &InvalidInputError{Name: "a", Reason: "not a Hurwitz quaternion"}
	}
	p := make([]int64, 4)
	if err := Mul(integralStd(2), a[:], b[:], p); err != nil {
		return r, err
	}
	if err := integralHalve(p); err != nil {
		return r, err
	}
	copy(r[:], p)
	return r, nil
}

// HurwitzNorm returns the norm (an integer) of a Hurwitz quaternion given in doubled coordinates.
// Errors: InvalidInput when a is not Hurwitz; NoValue on overflow.
func HurwitzNorm(a [4]int64) (int64, error) {
	if !IsHurwitz(a) {
		return 0, &InvalidInputError{Name: "a", Reason: "not a Hurwitz quaternion"}
	}
	s, err := integralSumSquares(a[:])
	return s / 4, err
}

// IntegralOctonionMul returns a*b in the integral order number order (1 to 7).
// Errors: InvalidInput for a bad order or an element outside the order; NoValue on overflow.
func IntegralOctonionMul(order int, a, b [8]int64) ([8]int64, error) {
	var r [8]int64
	for _, x := range [][8]int64{a, b} {
		ok, err := IsIntegralOctonion(order, x)
		if err != nil {
			return r, err
		}
		if !ok {
			return r, &InvalidInputError{Name: "a", Reason: "not an integral octonion of this order"}
		}
	}
	p := make([]int64, 8)
	if err := Mul(integralStd(3), a[:], b[:], p); err != nil {
		return r, err
	}
	if err := integralHalve(p); err != nil {
		return r, err
	}
	copy(r[:], p)
	return r, nil
}

// OctonionNorm returns the norm (an integer) of an integral octonion of the given order.
// Errors: InvalidInput for a bad order or element; NoValue on overflow.
func OctonionNorm(order int, a [8]int64) (int64, error) {
	ok, err := IsIntegralOctonion(order, a)
	if err != nil {
		return 0, err
	}
	if !ok {
		return 0, &InvalidInputError{Name: "a", Reason: "not an integral octonion of this order"}
	}
	s, err := integralSumSquares(a[:])
	return s / 4, err
}

// HurwitzCount returns the number of Hurwitz quaternions of norm n: 24 times the sum of the odd divisors of n.
// Errors: InvalidInput for n = 0; NoValue on overflow.
func HurwitzCount(n uint64) (uint64, error) {
	if n == 0 {
		return 0, &InvalidInputError{Name: "n", Reason: "must be positive"}
	}
	var s uint64
	for d := uint64(1); d <= n; d++ {
		if n%d == 0 && d%2 == 1 {
			s += d
			if s < d {
				return 0, &NoValueError{Reason: "integer overflow"}
			}
		}
	}
	if s > math.MaxUint64/24 {
		return 0, &NoValueError{Reason: "integer overflow"}
	}
	return s * 24, nil
}

// OctonionCount returns the number of integral octonions of norm n: 240 times the sum of the cubes of the divisors of n.
// Errors: InvalidInput for n = 0; NoValue on overflow.
func OctonionCount(n uint64) (uint64, error) {
	if n == 0 {
		return 0, &InvalidInputError{Name: "n", Reason: "must be positive"}
	}
	var s uint64
	for d := uint64(1); d <= n; d++ {
		if n%d != 0 {
			continue
		}
		if d > 2642245 { // d^3 exceeds 2^64
			return 0, &NoValueError{Reason: "integer overflow"}
		}
		c := d * d * d
		s += c
		if s < c {
			return 0, &NoValueError{Reason: "integer overflow"}
		}
	}
	if s > math.MaxUint64/240 {
		return 0, &NoValueError{Reason: "integer overflow"}
	}
	return s * 240, nil
}

func integralTarget(n uint64) (int64, error) {
	if n == 0 {
		return 0, &InvalidInputError{Name: "n", Reason: "must be positive"}
	}
	if n > math.MaxInt64/4 {
		return 0, &NoValueError{Reason: "norm does not fit"}
	}
	return int64(n) * 4, nil
}

func integralWalk(x []int64, i int, rest int64, visit func([]int64)) {
	if i == len(x) {
		if rest == 0 {
			visit(x)
		}
		return
	}
	for v := int64(0); v*v <= rest; v++ {
		for _, s := range [2]int64{v, -v} {
			x[i] = s
			integralWalk(x, i+1, rest-v*v, visit)
			if v == 0 {
				break
			}
		}
	}
	x[i] = 0
}

// HurwitzForEach calls f for every Hurwitz quaternion of norm n, in a fixed order.
// Errors: InvalidInput for n = 0; NoValue when 4n does not fit.
func HurwitzForEach(n uint64, f func([4]int64)) error {
	target, err := integralTarget(n)
	if err != nil {
		return err
	}
	var x [4]int64
	integralWalk(x[:], 0, target, func(v []int64) {
		if q := [4]int64(v); IsHurwitz(q) {
			f(q)
		}
	})
	return nil
}

// OctonionForEach calls f for every integral octonion of the given order and norm n, in a fixed order.
// Errors: InvalidInput for a bad order or n = 0; NoValue when 4n does not fit.
func OctonionForEach(order int, n uint64, f func([8]int64)) error {
	if err := integralOrder(order); err != nil {
		return err
	}
	target, err := integralTarget(n)
	if err != nil {
		return err
	}
	var x [8]int64
	integralWalk(x[:], 0, target, func(v []int64) {
		if o := [8]int64(v); integralInS(integralSwap(o, order)) {
			f(o)
		}
	})
	return nil
}

// HurwitzUnit returns the unit number index (0 to 23) of the Hurwitz order, in the order of HurwitzForEach.
// Errors: InvalidInput for an index of 24 or more.
func HurwitzUnit(index int) ([4]int64, error) {
	k, found := 0, false
	var out [4]int64
	if err := HurwitzForEach(1, func(u [4]int64) {
		if k == index {
			out, found = u, true
		}
		k++
	}); err != nil {
		return out, err
	}
	if !found {
		return out, &InvalidInputError{Name: "index", Reason: "must be below 24"}
	}
	return out, nil
}

// OctonionUnit returns the unit number index (0 to 239) of the integral order, in the order of OctonionForEach.
// Errors: InvalidInput for a bad order or an index of 240 or more.
func OctonionUnit(order, index int) ([8]int64, error) {
	k, found := 0, false
	var out [8]int64
	if err := OctonionForEach(order, 1, func(u [8]int64) {
		if k == index {
			out, found = u, true
		}
		k++
	}); err != nil {
		return out, err
	}
	if !found {
		return out, &InvalidInputError{Name: "index", Reason: "must be below 240"}
	}
	return out, nil
}

// integralNearest finds the nearest lattice point. coord(i, odd) returns the rounded whole part m and the
// squared distance of coordinate i to the coordinate (2m+odd)/2; less compares two distances.
func integralNearest[D any](n int, masks []uint8, coord func(i int, odd bool) (int64, D, error), add func(D, D) D, less func(D, D) bool, zero D) ([]int64, error) {
	var best []int64
	var bestDist D
	for _, mask := range masks {
		dist := zero
		cand := make([]int64, n)
		for i := 0; i < n; i++ {
			odd := (mask>>uint(i))&1 == 1
			m, d, err := coord(i, odd)
			if err != nil {
				return nil, err
			}
			dist = add(dist, d)
			if m > (math.MaxInt64-1)/2 || m < (math.MinInt64)/2 {
				return nil, &NoValueError{Reason: "coordinate too large"}
			}
			cand[i] = 2 * m
			if odd {
				cand[i]++
			}
		}
		if best == nil || less(dist, bestDist) {
			best, bestDist = cand, dist
		}
	}
	return best, nil
}

func integralFloatNearest(p []float64, masks []uint8) ([]int64, error) {
	return integralNearest(len(p), masks, func(i int, odd bool) (int64, float64, error) {
		t := p[i]
		if odd {
			t -= 0.5
		}
		r := math.Floor(t + 0.5)
		if !(r >= -4.0e18 && r < 4.0e18) {
			return 0, 0, &NoValueError{Reason: "coordinate too large"}
		}
		d := t - r
		return int64(r), d * d, nil
	}, func(a, b float64) float64 { return a + b }, func(a, b float64) bool { return a < b }, 0)
}

func integralRatNearest(p []*big.Rat, masks []uint8) ([]int64, error) {
	half := big.NewRat(1, 2)
	return integralNearest(len(p), masks, func(i int, odd bool) (int64, *big.Rat, error) {
		t := new(big.Rat).Set(p[i])
		if odd {
			t.Sub(t, half)
		}
		r := new(big.Int).Div(new(big.Int).Add(new(big.Int).Mul(t.Num(), big.NewInt(2)), t.Denom()), new(big.Int).Mul(t.Denom(), big.NewInt(2)))
		if !r.IsInt64() {
			return 0, nil, &NoValueError{Reason: "coordinate too large"}
		}
		d := new(big.Rat).Sub(t, new(big.Rat).SetInt(r))
		return r.Int64(), d.Mul(d, d), nil
	}, func(a, b *big.Rat) *big.Rat { return new(big.Rat).Add(a, b) }, func(a, b *big.Rat) bool { return a.Cmp(b) < 0 }, new(big.Rat))
}

func integralOctonionMasks() []uint8 {
	m := make([]uint8, 16)
	for c := range m {
		m[c] = integralCoset(c)
	}
	return m
}

// HurwitzNearest returns the nearest Hurwitz quaternion (doubled coordinates) to the point p.
// Errors: InvalidInput for a nonfinite coordinate; NoValue when a coordinate is too large.
func HurwitzNearest(p [4]float64) ([4]int64, error) {
	var r [4]int64
	for _, v := range p {
		if math.IsNaN(v) || math.IsInf(v, 0) {
			return r, &InvalidInputError{Name: "p", Reason: "must be finite"}
		}
	}
	out, err := integralFloatNearest(p[:], []uint8{0, 0b1111})
	if err == nil {
		copy(r[:], out)
	}
	return r, err
}

// HurwitzNearestExact returns the nearest Hurwitz quaternion (doubled coordinates) to the exact point p.
// Errors: NoValue when a coordinate is too large.
func HurwitzNearestExact(p [4]Ratio) ([4]int64, error) {
	var r [4]int64
	out, err := integralRatNearest(ratPoint(p[:]), []uint8{0, 0b1111})
	if err == nil {
		copy(r[:], out)
	}
	return r, err
}

func ratPoint(p []Ratio) []*big.Rat {
	out := make([]*big.Rat, len(p))
	for i, v := range p {
		out[i] = new(big.Rat)
		if v.value != nil {
			out[i].Set(rational(v.value))
		}
	}
	return out
}

// OctonionNearest returns the nearest integral octonion (doubled coordinates) of the order to the point p.
// Errors: InvalidInput for a bad order or a nonfinite coordinate; NoValue when a coordinate is too large.
func OctonionNearest(order int, p [8]float64) ([8]int64, error) {
	var r [8]int64
	if err := integralOrder(order); err != nil {
		return r, err
	}
	for _, v := range p {
		if math.IsNaN(v) || math.IsInf(v, 0) {
			return r, &InvalidInputError{Name: "p", Reason: "must be finite"}
		}
	}
	q := integralSwap(p, order)
	out, err := integralFloatNearest(q[:], integralOctonionMasks())
	if err == nil {
		copy(r[:], out)
		r = integralSwap(r, order)
	}
	return r, err
}

// OctonionNearestExact returns the nearest integral octonion (doubled coordinates) of the order to the exact point p.
// Errors: InvalidInput for a bad order; NoValue when a coordinate is too large.
func OctonionNearestExact(order int, p [8]Ratio) ([8]int64, error) {
	var r [8]int64
	if err := integralOrder(order); err != nil {
		return r, err
	}
	q := integralSwap(p, order)
	out, err := integralRatNearest(ratPoint(q[:]), integralOctonionMasks())
	if err == nil {
		copy(r[:], out)
		r = integralSwap(r, order)
	}
	return r, err
}

func integralConj(a []int64) ([]int64, error) {
	c := append([]int64(nil), a...)
	for i := 1; i < len(c); i++ {
		if c[i] == math.MinInt64 {
			return nil, &NoValueError{Reason: "integer overflow"}
		}
		c[i] = -c[i]
	}
	return c, nil
}

func integralRatios(p []int64, den int64) []*big.Rat {
	out := make([]*big.Rat, len(p))
	for i, v := range p {
		out[i] = big.NewRat(v, den)
	}
	return out
}

func integralQuotientDen(n int64) (int64, error) {
	if n == 0 {
		return 0, &InvalidInputError{Name: "b", Reason: "must not be zero"}
	}
	return checkedMulInt(n, 4)
}

// HurwitzDivRemRight returns q and r with a = q*b + r and norm(r) <= norm(b)/2.
// Errors: InvalidInput when an argument is not Hurwitz or b is zero; NoValue on overflow.
func HurwitzDivRemRight(a, b [4]int64) (q, r [4]int64, err error) {
	return hurwitzDivRem(a, b, false)
}

// HurwitzDivRemLeft returns q and r with a = b*q + r and norm(r) <= norm(b)/2.
// Errors: InvalidInput when an argument is not Hurwitz or b is zero; NoValue on overflow.
func HurwitzDivRemLeft(a, b [4]int64) (q, r [4]int64, err error) {
	return hurwitzDivRem(a, b, true)
}

func hurwitzDivRem(a, b [4]int64, left bool) (q, r [4]int64, err error) {
	nb, err := HurwitzNorm(b)
	if err != nil {
		return q, r, err
	}
	den, err := integralQuotientDen(nb)
	if err != nil {
		return q, r, err
	}
	if _, err = HurwitzNorm(a); err != nil {
		return q, r, err
	}
	cb, err := integralConj(b[:])
	if err != nil {
		return q, r, err
	}
	t := make([]int64, 4)
	if left {
		err = Mul(integralStd(2), cb, a[:], t)
	} else {
		err = Mul(integralStd(2), a[:], cb, t)
	}
	if err != nil {
		return q, r, err
	}
	nearest, err := integralRatNearest(integralRatios(t, den), []uint8{0, 0b1111})
	if err != nil {
		return q, r, err
	}
	copy(q[:], nearest)
	var prod [4]int64
	if left {
		prod, err = HurwitzMul(b, q)
	} else {
		prod, err = HurwitzMul(q, b)
	}
	if err != nil {
		return q, r, err
	}
	d, err := integralSub(a[:], prod[:])
	copy(r[:], d)
	return q, r, err
}

// OctonionDivRemRight returns q and r with r = a - q*b and norm(r) <= norm(b)/2, in the given order.
// Errors: InvalidInput for a bad order, an element outside the order or b zero; NoValue on overflow.
func OctonionDivRemRight(order int, a, b [8]int64) (q, r [8]int64, err error) {
	return octonionDivRem(order, a, b, false)
}

// OctonionDivRemLeft returns q and r with r = a - b*q and norm(r) <= norm(b)/2, in the given order.
// Errors: InvalidInput for a bad order, an element outside the order or b zero; NoValue on overflow.
func OctonionDivRemLeft(order int, a, b [8]int64) (q, r [8]int64, err error) {
	return octonionDivRem(order, a, b, true)
}

func octonionDivRem(order int, a, b [8]int64, left bool) (q, r [8]int64, err error) {
	nb, err := OctonionNorm(order, b)
	if err != nil {
		return q, r, err
	}
	den, err := integralQuotientDen(nb)
	if err != nil {
		return q, r, err
	}
	if _, err = OctonionNorm(order, a); err != nil {
		return q, r, err
	}
	cb, err := integralConj(b[:])
	if err != nil {
		return q, r, err
	}
	t := make([]int64, 8)
	if left {
		err = Mul(integralStd(3), cb, a[:], t)
	} else {
		err = Mul(integralStd(3), a[:], cb, t)
	}
	if err != nil {
		return q, r, err
	}
	pts := integralRatios(t, den)
	var arr [8]*big.Rat
	copy(arr[:], pts)
	sw := integralSwap(arr, order)
	nearest, err := integralRatNearest(sw[:], integralOctonionMasks())
	if err != nil {
		return q, r, err
	}
	copy(q[:], nearest)
	q = integralSwap(q, order)
	var prod [8]int64
	if left {
		prod, err = IntegralOctonionMul(order, b, q)
	} else {
		prod, err = IntegralOctonionMul(order, q, b)
	}
	if err != nil {
		return q, r, err
	}
	d, err := integralSub(a[:], prod[:])
	copy(r[:], d)
	return q, r, err
}

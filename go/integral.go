package algebras

import "math/big"

// Hurwitz quaternions and integral octonions in doubled coordinates (each entry is twice the coordinate),
// with the nearest-element search and the division with remainder of the Rust module integral.

var integralLines = [7]uint8{0b0000_1110, 0b0011_0010, 0b1100_0010, 0b0101_0100, 0b1010_0100, 0b1001_1000, 0b0110_1000}

func integralCoset(c int) uint8 {
	switch {
	case c == 0:
		return 0
	case c == 1:
		return 0xFF
	case c <= 8:
		return integralLines[c-2] | 1
	}
	return ^(integralLines[c-9] | 1)
}

func integralOdd(x []int64) uint8 {
	var m uint8
	for i, v := range x {
		if v&1 != 0 {
			m |= 1 << i
		}
	}
	return m
}

func integralSwap(x [8]int64, order int) [8]int64 {
	x[0], x[order] = x[order], x[0]
	return x
}

func integralOrder(order int) error {
	if order < 1 || order > 7 {
		return &InvalidInputError{Name: "order", Reason: "must be from 1 to 7"}
	}
	return nil
}

func integralFit(v *big.Int) (int64, error) {
	if !v.IsInt64() {
		return 0, &NoValueError{Reason: "overflow"}
	}
	return v.Int64(), nil
}

// isHurwitz (not exported) reports whether the doubled coordinates x are a Hurwitz quaternion (all even or all odd).
func isHurwitz(x [4]int64) bool { m := integralOdd(x[:]); return m == 0 || m == 0b1111 }

// isIntegralOctonion reports whether the doubled coordinates x are in the integral octonions of the order (1 to 7).
func isIntegralOctonion(order int, x [8]int64) (bool, error) {
	if e := integralOrder(order); e != nil {
		return false, e
	}
	sw := integralSwap(x, order)
	m := integralOdd(sw[:])
	for c := 0; c < 16; c++ {
		if integralCoset(c) == m {
			return true, nil
		}
	}
	return false, nil
}

// integralNearest finds the element of the lattice with the odd masks nearest to p (exact fractions).
func integralNearest(p []*big.Rat, masks []uint8) ([]int64, error) {
	var best []int64
	var bestDist *big.Rat
	half := big.NewRat(1, 2)
	for _, mask := range masks {
		dist, cand := new(big.Rat), make([]int64, len(p))
		for i, c := range p {
			odd := (mask>>i)&1 == 1
			t := new(big.Rat).Set(c)
			if odd {
				t.Sub(t, half)
			}
			// floor(t + 1/2)
			s := new(big.Rat).Add(t, half)
			m := new(big.Int).Div(s.Num(), s.Denom())
			d := new(big.Rat).Sub(t, new(big.Rat).SetInt(m))
			dist.Add(dist, d.Mul(d, d))
			v := new(big.Int).Lsh(m, 1)
			if odd {
				v.Add(v, big.NewInt(1))
			}
			x, e := integralFit(v)
			if e != nil {
				return nil, e
			}
			cand[i] = x
		}
		if best == nil || dist.Cmp(bestDist) < 0 {
			best, bestDist = cand, dist
		}
	}
	return best, nil
}

func integralRats(p []Ratio) []*big.Rat {
	out := make([]*big.Rat, len(p))
	for i, r := range p {
		out[i] = new(big.Rat).Set(rational(r.value))
	}
	return out
}

// HurwitzNearestExact returns the doubled coordinates of the Hurwitz quaternion nearest to p.
// A result that does not fit int64 gives ErrNoValue.
func HurwitzNearestExact(p [4]Ratio) ([4]int64, error) {
	r, e := integralNearest(integralRats(p[:]), []uint8{0, 0b1111})
	if e != nil {
		return [4]int64{}, e
	}
	return [4]int64(r), nil
}

// OctonionNearestExact returns the doubled coordinates of the integral octonion of the order (1 to 7) nearest to p.
// An order outside 1 to 7 gives InvalidInputError:order; a result that does not fit int64 gives ErrNoValue.
func OctonionNearestExact(order int, p [8]Ratio) ([8]int64, error) {
	if e := integralOrder(order); e != nil {
		return [8]int64{}, e
	}
	q := integralRats(p[:])
	q[0], q[order] = q[order], q[0]
	masks := make([]uint8, 16)
	for c := range masks {
		masks[c] = integralCoset(c)
	}
	r, e := integralNearest(q, masks)
	if e != nil {
		return [8]int64{}, e
	}
	var out [8]int64
	copy(out[:], r)
	return integralSwap(out, order), nil
}

func integralMul(sig *Signature, a, b []int64) ([]int64, error) {
	out := make([]int64, len(a))
	if e := Mul(sig, a, b, out); e != nil {
		return nil, e
	}
	return out, nil
}

func integralHalve(p []int64) ([]int64, error) {
	for i, v := range p {
		if v&1 != 0 {
			return nil, &InvalidInputError{Name: "a", Reason: "product is not integral"}
		}
		p[i] = v / 2
	}
	return p, nil
}

func integralNorm(a []int64) (int64, error) {
	s := new(big.Int)
	for _, v := range a {
		s.Add(s, new(big.Int).Mul(big.NewInt(v), big.NewInt(v)))
	}
	return integralFit(s.Div(s, big.NewInt(4)))
}

func integralConj(a []int64) ([]int64, error) {
	c := append([]int64{}, a...)
	for i := 1; i < len(c); i++ {
		if c[i] == -1<<63 {
			return nil, &NoValueError{Reason: "overflow"}
		}
		c[i] = -c[i]
	}
	return c, nil
}

// integralDivRem divides a by b on one side. right: q = nearest(a conj(b)/N(b)), r = a - q b;
// left: q = nearest(conj(b) a/N(b)), r = a - b q.
func integralDivRem(sig *Signature, right bool, norm func([]int64) (int64, error), mulI func(a, b []int64) ([]int64, error),
	nearest func([]Ratio) ([]int64, error), a, b []int64,
) ([]int64, []int64, error) {
	nb, e := norm(b)
	if e == nil {
		_, e = norm(a)
	}
	if e != nil {
		return nil, nil, e
	}
	if nb == 0 {
		return nil, nil, &InvalidInputError{Name: "b", Reason: "must not be zero"}
	}
	den := new(big.Int).Mul(big.NewInt(nb), big.NewInt(4))
	if !den.IsInt64() {
		return nil, nil, &NoValueError{Reason: "overflow"}
	}
	cb, e := integralConj(b)
	if e != nil {
		return nil, nil, e
	}
	var t []int64
	if right {
		t, e = integralMul(sig, a, cb)
	} else {
		t, e = integralMul(sig, cb, a)
	}
	if e != nil {
		return nil, nil, e
	}
	point := make([]Ratio, len(t))
	for i, v := range t {
		point[i] = Ratio{value: new(big.Rat).SetFrac(big.NewInt(v), den)}
	}
	q, e := nearest(point)
	if e != nil {
		return nil, nil, e
	}
	var qb []int64
	if right {
		qb, e = mulI(q, b)
	} else {
		qb, e = mulI(b, q)
	}
	if e != nil {
		return nil, nil, e
	}
	r := make([]int64, len(a))
	for i := range r {
		d := new(big.Int).Sub(big.NewInt(a[i]), big.NewInt(qb[i]))
		if r[i], e = integralFit(d); e != nil {
			return nil, nil, e
		}
	}
	return q, r, nil
}

func hurwitzDivRem(right bool, a, b [4]int64) (q, r [4]int64, err error) {
	sig, _ := NewSignature([]int8{-1, -1})
	check := func(x []int64) (int64, error) {
		if !isHurwitz([4]int64(x)) {
			return 0, &InvalidInputError{Name: "a", Reason: "not a Hurwitz quaternion"}
		}
		return integralNorm(x)
	}
	mulI := func(x, y []int64) ([]int64, error) {
		p, e := integralMul(sig, x, y)
		if e != nil {
			return nil, e
		}
		return integralHalve(p)
	}
	nearest := func(p []Ratio) ([]int64, error) {
		n, e := HurwitzNearestExact([4]Ratio(p))
		return n[:], e
	}
	qq, rr, e := integralDivRem(sig, right, check, mulI, nearest, a[:], b[:])
	if e != nil {
		return q, r, e
	}
	return [4]int64(qq), [4]int64(rr), nil
}

func octonionDivRem(right bool, order int, a, b [8]int64) (q, r [8]int64, err error) {
	if e := integralOrder(order); e != nil {
		return q, r, e
	}
	sig, _ := NewSignature([]int8{-1, -1, -1})
	check := func(x []int64) (int64, error) {
		ok, _ := isIntegralOctonion(order, [8]int64(x))
		if !ok {
			return 0, &InvalidInputError{Name: "a", Reason: "not an integral octonion of this order"}
		}
		return integralNorm(x)
	}
	mulI := func(x, y []int64) ([]int64, error) {
		for _, v := range [][]int64{x, y} {
			if ok, _ := isIntegralOctonion(order, [8]int64(v)); !ok {
				return nil, &InvalidInputError{Name: "a", Reason: "not an integral octonion of this order"}
			}
		}
		p, e := integralMul(sig, x, y)
		if e != nil {
			return nil, e
		}
		return integralHalve(p)
	}
	nearest := func(p []Ratio) ([]int64, error) {
		n, e := OctonionNearestExact(order, [8]Ratio(p))
		return n[:], e
	}
	qq, rr, e := integralDivRem(sig, right, check, mulI, nearest, a[:], b[:])
	if e != nil {
		return q, r, e
	}
	return [8]int64(qq), [8]int64(rr), nil
}

// HurwitzDivRemRight returns q and r with a = q b + r, and N(r) < N(b); a and b are doubled coordinates.
// A non-Hurwitz input or b = 0 gives InvalidInputError; an overflow gives ErrNoValue.
func HurwitzDivRemRight(a, b [4]int64) (q, r [4]int64, err error) { return hurwitzDivRem(true, a, b) }

// HurwitzDivRemLeft returns q and r with a = b q + r, and N(r) < N(b); a and b are doubled coordinates.
// A non-Hurwitz input or b = 0 gives InvalidInputError; an overflow gives ErrNoValue.
func HurwitzDivRemLeft(a, b [4]int64) (q, r [4]int64, err error) { return hurwitzDivRem(false, a, b) }

// OctonionDivRemRight returns q and r with a = q b + r in the integral octonions of the order (1 to 7).
// An input outside the order, an order outside 1 to 7 or b = 0 gives InvalidInputError; an overflow gives ErrNoValue.
func OctonionDivRemRight(order int, a, b [8]int64) (q, r [8]int64, err error) {
	return octonionDivRem(true, order, a, b)
}

// OctonionDivRemLeft returns q and r with a = b q + r in the integral octonions of the order (1 to 7).
// An input outside the order, an order outside 1 to 7 or b = 0 gives InvalidInputError; an overflow gives ErrNoValue.
func OctonionDivRemLeft(order int, a, b [8]int64) (q, r [8]int64, err error) {
	return octonionDivRem(false, order, a, b)
}

package algebras

import "math"

// Interval is a closed interval [Lo, Hi] of finite float64 values with Lo <= Hi.
type Interval struct{ Lo, Hi float64 }

const (
	ivEpsilon     = 2.220446049250313e-16
	ivMinPositive = 2.2250738585072014e-308
)

// newInterval (not exported) returns [lo, hi]; an end that is not finite or lo above hi gives InvalidInputError:lo.
func newInterval(lo, hi float64) (Interval, error) {
	if math.IsNaN(lo) || math.IsInf(lo, 0) || math.IsNaN(hi) || math.IsInf(hi, 0) {
		return Interval{}, &InvalidInputError{Name: "lo", Reason: "an end is not finite"}
	}
	if lo > hi {
		return Interval{}, &InvalidInputError{Name: "lo", Reason: "the lower end is above the upper end"}
	}
	return Interval{lo, hi}, nil
}

type ivEval struct{ err error }

func (d *ivEval) finite(v float64) float64 {
	if (math.IsNaN(v) || math.IsInf(v, 0)) && d.err == nil {
		d.err = &NoValueError{Reason: "overflow"}
	}
	return v
}

// pair gives the ends around v, or (v, v) when the operation is exact.
func (d *ivEval) pair(v float64, exact bool) (float64, float64) {
	v = d.finite(v)
	if exact {
		return v, v
	}
	step := math.Max(math.Abs(v)*ivEpsilon, ivMinPositive*ivEpsilon)
	return d.finite(float64(v - step)), d.finite(float64(v + step))
}

func (d *ivEval) addPair(a, b float64) (float64, float64) {
	s := float64(a + b)
	bb := float64(s - a)
	err := float64(float64(a-float64(s-bb)) + float64(b-bb))
	return d.pair(s, math.Abs(err) <= 0)
}

func ivSplit(a float64) (float64, float64) {
	c := float64(float64(1<<27+1) * a)
	hi := float64(c - float64(c-a))
	return hi, float64(a - hi)
}

func (d *ivEval) mulPair(a, b float64) (float64, float64) {
	p := float64(a * b)
	exact := false
	switch {
	case a == 0 || b == 0:
		exact = true
	case math.IsInf(p, 0) || math.IsNaN(p) || math.Abs(p) < ivMinPositive/(ivEpsilon*ivEpsilon):
	default:
		ah, al := ivSplit(a)
		bh, bl := ivSplit(b)
		e := float64(float64(float64(float64(float64(ah*bh)-p)+float64(ah*bl))+float64(al*bh)) + float64(al*bl))
		exact = !math.IsInf(e, 0) && !math.IsNaN(e) && e == 0
	}
	return d.pair(p, exact)
}

func ivAdd(d *ivEval, a, b Interval) Interval {
	lo, _ := d.addPair(a.Lo, b.Lo)
	_, hi := d.addPair(a.Hi, b.Hi)
	return Interval{lo, hi}
}

func ivNeg(a Interval) Interval { return Interval{-a.Hi, -a.Lo} }

func ivMul(d *ivEval, a, b Interval) Interval {
	lo, hi := math.Inf(1), math.Inf(-1)
	for _, p := range [][2]float64{{a.Lo, b.Lo}, {a.Lo, b.Hi}, {a.Hi, b.Lo}, {a.Hi, b.Hi}} {
		l, h := d.mulPair(p[0], p[1])
		lo, hi = math.Min(lo, l), math.Max(hi, h)
	}
	return Interval{lo, hi}
}

func ivSqr(d *ivEval, a Interval) Interval {
	al, ah := d.mulPair(a.Lo, a.Lo)
	bl, bh := d.mulPair(a.Hi, a.Hi)
	switch {
	case a.Lo >= 0:
		return Interval{al, bh}
	case a.Hi <= 0:
		return Interval{bl, ah}
	}
	return Interval{0, math.Max(ah, bh)}
}

func ivCheck(sig *Signature, name string, x []Interval) error {
	if len(x) != sig.Dim() {
		return &InvalidInputError{Name: name, Reason: "length is not the dimension of the signature"}
	}
	for _, v := range x {
		if _, e := newInterval(v.Lo, v.Hi); e != nil {
			return e
		}
	}
	return nil
}

// IntervalMul returns intervals that contain the product of every pair of elements of a and b.
// a and b need the dimension of sig and valid intervals, else InvalidInputError; an overflow gives ErrNoValue.
func IntervalMul(sig *Signature, a, b []Interval) ([]Interval, error) {
	if e := ivCheck(sig, "a", a); e != nil {
		return nil, e
	}
	if e := ivCheck(sig, "b", b); e != nil {
		return nil, e
	}
	d := &ivEval{}
	acc := make([]Interval, sig.Dim())
	for i, ai := range a {
		for j, bj := range b {
			s := sign(sig, i, j)
			if s == 0 {
				continue
			}
			p := ivMul(d, ai, bj)
			if s < 0 {
				p = ivNeg(p)
			}
			acc[i^j] = ivAdd(d, acc[i^j], p)
		}
	}
	if d.err != nil {
		return nil, d.err
	}
	return acc, nil
}

// IntervalNorm returns an interval that contains the norm of every element of a (unit: square of the unit of a).
// a needs the dimension of sig and valid intervals, else InvalidInputError; an overflow gives ErrNoValue.
func IntervalNorm(sig *Signature, a []Interval) (Interval, error) {
	if e := ivCheck(sig, "a", a); e != nil {
		return Interval{}, e
	}
	d := &ivEval{}
	var acc Interval
	for i, v := range a {
		w := sig.weight(i)
		if w == 0 {
			continue
		}
		sq := ivSqr(d, v)
		if w < 0 {
			sq = ivNeg(sq)
		}
		acc = ivAdd(d, acc, sq)
	}
	return acc, d.err
}

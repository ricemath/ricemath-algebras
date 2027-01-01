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
func (d *ivEval) pair(v float64, exact bool) (lo, hi float64) {
	v = d.finite(v)
	if exact {
		return v, v
	}
	step := math.Max(math.Abs(v)*ivEpsilon, ivMinPositive*ivEpsilon)
	return d.finite(float64(v - step)), d.finite(float64(v + step))
}

func (d *ivEval) addPair(a, b float64) (lo, hi float64) {
	s := float64(a + b)
	bb := float64(s - a)
	err := float64(float64(a-float64(s-bb)) + float64(b-bb))
	return d.pair(s, math.Abs(err) <= 0)
}

func (d *ivEval) mulPair(a, b float64) (lo, hi float64) {
	p := float64(a * b)
	exact := false
	switch {
	case a == 0 || b == 0:
		exact = true
	case math.IsInf(p, 0) || math.IsNaN(p) || math.Abs(p) < ivMinPositive/(ivEpsilon*ivEpsilon):
	default:
		exact = math.FMA(a, b, -p) == 0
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

func ivHull(a, b Interval) Interval {
	return Interval{math.Min(a.Lo, b.Lo), math.Max(a.Hi, b.Hi)}
}

// mulFlag returns a*b and whether the product is exact.
func mulFlag(a, b float64) (float64, bool) {
	p := float64(a * b)
	if a == 0 || b == 0 {
		return p, true
	}
	if math.IsInf(p, 0) || math.IsNaN(p) || math.Abs(p) < ivMinPositive/(ivEpsilon*ivEpsilon) {
		return p, false
	}
	return p, math.FMA(a, b, -p) == 0
}

func (d *ivEval) divPair(a, b float64) (lo, hi float64) {
	q := d.finite(float64(a / b))
	if a == 0 {
		return q, q
	}
	p, ex := mulFlag(q, b)
	return d.pair(q, ex && float64(p-a) == 0)
}

func ivHoldsZero(a Interval) bool { return a.Lo <= 0 && a.Hi >= 0 }

// ivDiv divides by an interval that does not hold 0.
func ivDiv(d *ivEval, a, b Interval) Interval {
	lo, hi := math.Inf(1), math.Inf(-1)
	for _, p := range [][2]float64{{a.Lo, b.Lo}, {a.Lo, b.Hi}, {a.Hi, b.Lo}, {a.Hi, b.Hi}} {
		l, h := d.divPair(p[0], p[1])
		lo, hi = math.Min(lo, l), math.Max(hi, h)
	}
	return Interval{lo, hi}
}

func ivMulCore(d *ivEval, sig *Signature, a, b []Interval) []Interval {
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
	return acc
}

func ivConjCore(a []Interval) []Interval {
	out := make([]Interval, len(a))
	for i, v := range a {
		if i == 0 {
			out[i] = v
		} else {
			out[i] = ivNeg(v)
		}
	}
	return out
}

func ivNormCore(d *ivEval, sig *Signature, a []Interval) Interval {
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
	return acc
}

func ivInvCore(d *ivEval, sig *Signature, a []Interval) ([]Interval, error) {
	n := ivNormCore(d, sig, a)
	if d.err == nil && ivHoldsZero(n) {
		return nil, &NoValueError{Reason: "the norm interval holds 0"}
	}
	c := ivConjCore(a)
	for i, v := range c {
		c[i] = ivDiv(d, v, n)
	}
	return c, nil
}

// IntervalInverse encloses conjugate(a)/norm(a), using outward rounding.
// Invalid intervals or dimensions give InvalidInputError; a norm containing zero
// or a nonfinite arithmetic result gives ErrNoValue.
func IntervalInverse(sig *Signature, a []Interval) ([]Interval, error) {
	if err := ivCheck(sig, "a", a); err != nil {
		return nil, err
	}
	d := &ivEval{}
	out, err := ivInvCore(d, sig, a)
	if err != nil {
		return nil, err
	}
	if d.err != nil {
		return nil, d.err
	}
	return out, nil
}

// IntervalConj returns the conjugate of a: the first component is kept and the others are negated.
// a needs the dimension of sig and valid intervals, else InvalidInputError.
func IntervalConj(sig *Signature, a []Interval) ([]Interval, error) {
	if e := ivCheck(sig, "a", a); e != nil {
		return nil, e
	}
	return ivConjCore(a), nil
}

// IntervalAssociator returns intervals that contain (a b) c - a (b c) for every element of a, b and c.
// Each argument needs the dimension of sig and valid intervals, else InvalidInputError; an overflow gives ErrNoValue.
func IntervalAssociator(sig *Signature, a, b, c []Interval) ([]Interval, error) {
	for _, x := range []struct {
		n string
		v []Interval
	}{{"a", a}, {"b", b}, {"c", c}} {
		if e := ivCheck(sig, x.n, x.v); e != nil {
			return nil, e
		}
	}
	d := &ivEval{}
	l := ivMulCore(d, sig, ivMulCore(d, sig, a, b), c)
	r := ivMulCore(d, sig, a, ivMulCore(d, sig, b, c))
	out := make([]Interval, len(l))
	for i := range l {
		out[i] = ivAdd(d, l[i], ivNeg(r[i]))
	}
	if d.err != nil {
		return nil, d.err
	}
	return out, nil
}

// IntervalEvaluate evaluates the postfix expression steps on the interval elements inputs.
// The result contains the value for every choice of elements inside the inputs.
// A bad expression, a missing input or a wrong length gives InvalidInputError; an overflow or an inverse
// of an element whose norm interval holds 0 gives ErrNoValue.
func IntervalEvaluate(sig *Signature, steps []Step, inputs [][]Interval) ([]Interval, error) {
	if _, e := CheckExpression(steps, len(inputs)); e != nil {
		return nil, e
	}
	for _, x := range inputs {
		if e := ivCheck(sig, "inputs", x); e != nil {
			return nil, e
		}
	}
	d := &ivEval{}
	var st [][]Interval
	for _, s := range steps {
		switch s.Kind {
		case StepInput:
			st = append(st, append([]Interval(nil), inputs[s.Input]...))
		case StepMul, StepAdd, StepSub:
			a, b := st[len(st)-2], st[len(st)-1]
			var t []Interval
			if s.Kind == StepMul {
				t = ivMulCore(d, sig, a, b)
			} else {
				t = make([]Interval, len(a))
				for i := range a {
					y := b[i]
					if s.Kind == StepSub {
						y = ivNeg(y)
					}
					t[i] = ivAdd(d, a[i], y)
				}
			}
			st = append(st[:len(st)-2], t)
		case StepNeg, StepConj, StepInv:
			a := st[len(st)-1]
			var t []Interval
			switch s.Kind {
			case StepInput, StepMul, StepAdd, StepSub:
			case StepNeg:
				t = make([]Interval, len(a))
				for i, v := range a {
					t[i] = ivNeg(v)
				}
			case StepConj:
				t = ivConjCore(a)
			case StepInv:
				var e error
				if t, e = ivInvCore(d, sig, a); e != nil {
					return nil, e
				}
			}
			st[len(st)-1] = t
		}
		if d.err != nil {
			return nil, d.err
		}
	}
	return st[0], nil
}

// IntervalProductAllOrders returns intervals that contain the product of the factors in every bracketing:
// the hull of all bracketings, found by dynamic programming over the sub-ranges.
// At least one factor is needed and each factor needs the dimension of sig, else InvalidInputError.
func IntervalProductAllOrders(sig *Signature, factors [][]Interval) ([]Interval, error) {
	n := len(factors)
	if n == 0 {
		return nil, &InvalidInputError{Name: "factors", Reason: "at least one factor is needed"}
	}
	for _, f := range factors {
		if e := ivCheck(sig, "factors", f); e != nil {
			return nil, e
		}
	}
	d := &ivEval{}
	tab := make([][][]Interval, n)
	for i, f := range factors {
		tab[i] = make([][]Interval, n)
		tab[i][i] = f
	}
	for length := 2; length <= n; length++ {
		for i := 0; i+length <= n; i++ {
			j := i + length - 1
			var best []Interval
			for k := i; k < j; k++ {
				p := ivMulCore(d, sig, tab[i][k], tab[k+1][j])
				if best == nil {
					best = p
					continue
				}
				for m := range best {
					best[m] = ivHull(best[m], p[m])
				}
			}
			tab[i][j] = best
		}
	}
	if d.err != nil {
		return nil, d.err
	}
	return tab[0][n-1], nil
}

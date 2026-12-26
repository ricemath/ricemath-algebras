package algebras

// Products of elements with 2 to 4096 coefficients (N = 2^levels) in about N log N operations.
// Port of the Rust module `large` (docs/expansion/large-dimension-fast-product.md). Every
// operation is checked: an overflow or a nonfinite float is NoValue. The first error of a
// computation is kept and the result is then not written.

const (
	largeMaxLevels = 12
	largeDirectMax = 4
)

// largeOps does checked arithmetic and keeps the first error.
type largeOps[T fastNum] struct {
	ar    Arithmetic[T]
	err   error
	count uint64
}

func (o *largeOps[T]) keep(v T, err error) T {
	if err != nil && o.err == nil {
		o.err = err
	}
	return v
}

func (o *largeOps[T]) add(a, b T) T { v, err := o.ar.CheckedAdd(a, b); return o.keep(v, err) }
func (o *largeOps[T]) sub(a, b T) T { v, err := o.ar.CheckedSub(a, b); return o.keep(v, err) }
func (o *largeOps[T]) neg(a T) T    { v, err := o.ar.CheckedNeg(a); return o.keep(v, err) }
func (o *largeOps[T]) mul(a, b T) T {
	o.count++
	v, err := o.ar.CheckedMul(a, b)
	return o.keep(v, err)
}

func (o *largeOps[T]) half(a T) T {
	if x, ok := any(a).(int64); ok && x&1 != 0 {
		return o.keep(0, &NoValueError{Reason: "a division by 2 is not exact for this integer"})
	}
	return a / 2
}

type largeE[T fastNum] [2]T

func (o *largeOps[T]) ld(v []T, j, k int) largeE[T] {
	if k == 2 {
		return largeE[T]{v[2*j], v[2*j+1]}
	}
	return largeE[T]{v[j], 0}
}

func largeSt[T fastNum](v []T, j, k int, e largeE[T]) {
	if k == 2 {
		v[2*j], v[2*j+1] = e[0], e[1]
	} else {
		v[j] = e[0]
	}
}

func (o *largeOps[T]) eadd(a, b largeE[T]) largeE[T] {
	return largeE[T]{o.add(a[0], b[0]), o.add(a[1], b[1])}
}

func (o *largeOps[T]) esub(a, b largeE[T]) largeE[T] {
	return largeE[T]{o.sub(a[0], b[0]), o.sub(a[1], b[1])}
}

func (o *largeOps[T]) ehalf(a largeE[T], comp bool) largeE[T] {
	if comp {
		return largeE[T]{o.half(a[0]), o.half(a[1])}
	}
	return largeE[T]{o.half(a[0]), 0}
}

func (o *largeOps[T]) emul(comp bool, x, y largeE[T]) largeE[T] {
	if !comp {
		return largeE[T]{o.mul(x[0], y[0]), 0}
	}
	a, b, c, d := x[0], x[1], y[0], y[1]
	k1 := o.mul(c, o.add(a, b))
	k2 := o.mul(a, o.sub(d, c))
	k3 := o.mul(b, o.add(c, d))
	return largeE[T]{o.sub(k1, k3), o.add(k1, k2)}
}

func largeWSign(gam []int8, j int) int8 {
	s := int8(1)
	for k, g := range gam {
		if (j>>k)&1 == 1 {
			s *= -g
		}
	}
	return s
}

func largeBSign(gam []int8, i, j int) int8 {
	x, y, s := i, j, int8(1)
	for k := len(gam); k >= 1; k-- {
		h := 1 << (k - 1)
		xh, yh := x&h != 0, y&h != 0
		x &= h - 1
		y &= h - 1
		switch {
		case !xh && !yh:
		case !xh && yh:
			x, y = y, x
		case xh && !yh:
			if y != 0 {
				s = -s
			}
		default:
			s *= gam[k-1]
			if y != 0 {
				s = -s
			}
			x, y = y, x
		}
	}
	return s
}

func largeCheckGammas(gammas []int8) (int, error) {
	if len(gammas) == 0 || len(gammas) > largeMaxLevels {
		return 0, &InvalidInputError{Name: "gammas", Reason: "must hold 1 to 12 values (N from 2 to 4096)"}
	}
	for _, g := range gammas {
		if g != 1 && g != -1 {
			return 0, &InvalidInputError{Name: "gammas", Reason: "each gamma must be -1 or +1"}
		}
	}
	return 1 << len(gammas), nil
}

func largeCheckElem[T fastNum](name string, x []T, n int) error {
	if len(x) != n {
		return &InvalidInputError{Name: name, Reason: "the length must be 2^(number of gammas)"}
	}
	for _, v := range x {
		if !(Arithmetic[T]{}).IsValid(v) {
			return &InvalidInputError{Name: name, Reason: "a coefficient is NaN or infinite"}
		}
	}
	return nil
}

func largeCheckAll[T fastNum](gammas []int8, a, b, out []T) (int, error) {
	n, err := largeCheckGammas(gammas)
	if err != nil {
		return 0, err
	}
	if err := largeCheckElem("a", a, n); err != nil {
		return 0, err
	}
	if b != nil {
		if err := largeCheckElem("b", b, n); err != nil {
			return 0, err
		}
	}
	if len(out) < n {
		return 0, &InvalidInputError{Name: "out", Reason: "must hold at least N values"}
	}
	return n, nil
}

// LargeWorkLen returns the number of work values that MulLarge and MulLargeFast need for N
// coefficients; it is 0 when N is not a power of 2 from 2 to 4096.
func LargeWorkLen(n int) int {
	if n < 2 || n > 4096 || n&(n-1) != 0 {
		return 0
	}
	lv := 0
	for 1<<lv < n {
		lv++
	}
	if lv < 3 {
		return 2 * n
	}
	total := 2*n + 6*(n/2)
	for k := 3; k < lv; k++ {
		total += 4 * (1 << (k - 1))
	}
	return total
}

func largeLift[T fastNum](o *largeOps[T], src []T, k, h int, rI, minus bool, dst []T, kc int) {
	for j := 0; j < h; j++ {
		u := o.ld(src, j, k)
		var s largeE[T]
		if j != 0 {
			s = o.ld(src, h+j, k)
		}
		rs := s
		if rI {
			rs = largeE[T]{o.neg(s[1]), s[0]}
		}
		if minus {
			largeSt(dst, j, kc, o.esub(u, rs))
		} else {
			largeSt(dst, j, kc, o.eadd(u, rs))
		}
	}
}

func largeRecLower[T fastNum](o *largeOps[T], gam []int8, comp bool, x, y, out, work []T) {
	k := 1
	if comp {
		k = 2
	}
	h := 1 << (len(gam) - 1)
	hk := h * k
	m := gam[len(gam)-1]
	lower := gam[:len(gam)-1]
	kc := 1
	if comp || m == -1 {
		kc = 2
	}
	p, rest := work[:h*kc], work[h*kc:]
	q, rest := rest[:h*kc], rest[h*kc:]
	rI := m == -1
	fa, fb := out[:hk], out[hk:]
	if kc == k {
		largeLift(o, x, k, h, rI, false, p, kc)
		largeLift(o, y, k, h, rI, false, q, kc)
		largeRec(o, lower, comp, p, q, fa, rest)
		largeLift(o, x, k, h, rI, true, p, kc)
		largeLift(o, y, k, h, rI, true, q, kc)
		largeRec(o, lower, comp, p, q, fb, rest)
		for j := 0; j < h; j++ {
			a, b := o.ld(fa, j, k), o.ld(fb, j, k)
			dsum := o.ehalf(o.eadd(a, b), comp)
			diff := o.ehalf(o.esub(a, b), comp)
			hh := diff
			if rI {
				hh = largeE[T]{diff[1], o.neg(diff[0])}
			}
			largeSt(fa, j, k, dsum)
			largeSt(fb, j, k, hh)
		}
	} else {
		t, rest2 := rest[:2*h], rest[2*h:]
		largeLift(o, x, k, h, rI, false, p, kc)
		largeLift(o, y, k, h, rI, false, q, kc)
		largeRec(o, lower, true, p, q, t, rest2)
		for j := 0; j < h; j++ {
			fa[j], fb[j] = t[2*j], t[2*j+1]
		}
	}
}

func largeRec[T fastNum](o *largeOps[T], gam []int8, comp bool, x, y, out, work []T) {
	n := len(gam)
	k := 1
	if comp {
		k = 2
	}
	l := 1 << n
	h := l / 2
	hk := h * k
	m := gam[n-1]
	lower := gam[:n-1]
	clear(out[:l*k])
	if n < 2 {
		return
	}
	if n >= 3 {
		largeRecLower(o, gam, comp, x, y, out, work)
	}
	g, d := o.ld(x, h, k), o.ld(y, h, k)
	var lam largeE[T]
	fa, fb := out[:hk], out[hk:]
	for j := 1; j < h; j++ {
		u, v := o.ld(x, j, k), o.ld(y, j, k)
		s, t := o.ld(x, h+j, k), o.ld(y, h+j, k)
		term := o.esub(o.emul(comp, s, v), o.emul(comp, t, u))
		if largeWSign(lower, j) > 0 {
			lam = o.eadd(lam, term)
		} else {
			lam = o.esub(lam, term)
		}
		ds := o.esub(o.emul(comp, d, s), o.emul(comp, g, t))
		du := o.esub(o.emul(comp, d, u), o.emul(comp, g, v))
		a, b := o.ld(fa, j, k), o.ld(fb, j, k)
		if m > 0 {
			largeSt(fa, j, k, o.eadd(a, ds))
		} else {
			largeSt(fa, j, k, o.esub(a, ds))
		}
		largeSt(fb, j, k, o.esub(du, b))
	}
	largeSt(fb, 0, k, o.esub(lam, o.ld(fb, 0, k)))
}

func largeFastCore[T fastNum](o *largeOps[T], gam []int8, a, b, out, work []T) {
	l := len(a)
	xw, yw, rest := work[:l], work[l:2*l], work[2*l:]
	copy(xw, a)
	copy(yw, b)
	p, q := a[0], b[0]
	xw[0], yw[0] = 0, 0
	res := out[:l]
	largeRec(o, gam, false, xw, yw, res, rest)
	var inner T
	for j := 1; j < l; j++ {
		t := o.mul(xw[j], yw[j])
		if largeWSign(gam, j) > 0 {
			inner = o.add(inner, t)
		} else {
			inner = o.sub(inner, t)
		}
		py, qx := o.mul(p, yw[j]), o.mul(q, xw[j])
		res[j] = o.add(res[j], o.add(py, qx))
	}
	res[0] = o.sub(o.mul(p, q), inner)
}

func largeDirectCore[T fastNum](o *largeOps[T], gam []int8, a, b, out []T) {
	clear(out[:len(a)])
	for i, ai := range a {
		for j, bj := range b {
			t := o.mul(ai, bj)
			if largeBSign(gam, i, j) > 0 {
				out[i^j] = o.add(out[i^j], t)
			} else {
				out[i^j] = o.sub(out[i^j], t)
			}
		}
	}
}

func largeRun[T fastNum](fast bool, gammas []int8, a, b, out, work []T) (uint64, error) {
	n, err := largeCheckAll(gammas, a, b, out)
	if err != nil {
		return 0, err
	}
	if len(work) < LargeWorkLen(n) {
		return 0, &InvalidInputError{Name: "work", Reason: "must hold at least LargeWorkLen(N) values"}
	}
	o := &largeOps[T]{}
	res := make([]T, n)
	if !fast && n <= largeDirectMax {
		largeDirectCore(o, gammas, a, b, res)
	} else {
		largeFastCore(o, gammas, a, b, res, work)
	}
	if o.err != nil {
		return 0, o.err
	}
	copy(out, res)
	return o.count, nil
}

// MulLarge sets out = a*b for N = 2^len(gammas) coefficients (N from 2 to 4096). gammas holds
// the signs -1 or +1, level 1 first. work holds at least LargeWorkLen(N) values and is
// overwritten. It uses the direct sum for N <= 4 and the fast method above.
// Errors: InvalidInput for bad gammas, a wrong length or a nonfinite value; NoValue on overflow
// or when an integer to halve is odd.
func MulLarge[T int64 | float32 | float64](gammas []int8, a, b, out, work []T) error {
	_, err := largeRun(false, gammas, a, b, out, work)
	return err
}

// MulLargeFast is MulLarge with the fast method for every N.
func MulLargeFast[T int64 | float32 | float64](gammas []int8, a, b, out, work []T) error {
	_, err := largeRun(true, gammas, a, b, out, work)
	return err
}

// MulLargeDirect sets out = a*b with the direct sum over all N*N pairs; it needs no work values.
func MulLargeDirect[T int64 | float32 | float64](gammas []int8, a, b, out []T) error {
	if _, err := largeCheckAll(gammas, a, b, out); err != nil {
		return err
	}
	o := &largeOps[T]{}
	res := make([]T, len(a))
	largeDirectCore(o, gammas, a, b, res)
	if o.err != nil {
		return o.err
	}
	copy(out, res)
	return nil
}

// ConjLarge sets out to the conjugate of a (the first value kept, the others negated).
func ConjLarge[T int64 | float32 | float64](gammas []int8, a, out []T) error {
	if _, err := largeCheckAll(gammas, a, nil, out); err != nil {
		return err
	}
	o := &largeOps[T]{}
	res := make([]T, len(a))
	res[0] = a[0]
	for j := 1; j < len(a); j++ {
		res[j] = o.neg(a[j])
	}
	if o.err != nil {
		return o.err
	}
	copy(out, res)
	return nil
}

// NormLarge returns the norm a a* of a (one scalar).
func NormLarge[T int64 | float32 | float64](gammas []int8, a []T) (T, error) {
	if _, err := largeCheckAll[T](gammas, a, nil, make([]T, len(a))); err != nil {
		return 0, err
	}
	o := &largeOps[T]{}
	var total T
	for j, v := range a {
		t := o.mul(v, v)
		if largeWSign(gammas, j) > 0 {
			total = o.add(total, t)
		} else {
			total = o.sub(total, t)
		}
	}
	return total, o.err
}

func largeCountC(gam []int8, comp bool) uint64 {
	n := len(gam)
	if n < 2 {
		return 0
	}
	h := uint64(1) << (n - 1)
	per := uint64(1)
	if comp {
		per = 3
	}
	c := 6 * (h - 1) * per
	if n >= 3 {
		lower := gam[:n-1]
		if comp || gam[n-1] > 0 {
			c += 2 * largeCountC(lower, comp)
		} else {
			c += largeCountC(lower, true)
		}
	}
	return c
}

// LargeFastMultiplicationCount returns the number of coefficient multiplications of MulLargeFast.
func LargeFastMultiplicationCount(gammas []int8) (uint64, error) {
	n, err := largeCheckGammas(gammas)
	if err != nil {
		return 0, err
	}
	if n < 1 {
		return 0, &InvalidInputError{Name: "gammas", Reason: "must not be empty"}
	}
	return 1 + 3*uint64(n-1) + largeCountC(gammas, false), nil
}

// LargeMultiplicationCount returns the number of coefficient multiplications of MulLarge.
func LargeMultiplicationCount(gammas []int8) (uint64, error) {
	n, err := largeCheckGammas(gammas)
	if err != nil {
		return 0, err
	}
	if n <= largeDirectMax {
		if n < 1 {
			return 0, &InvalidInputError{Name: "gammas", Reason: "must not be empty"}
		}
		return uint64(n) * uint64(n), nil
	}
	return LargeFastMultiplicationCount(gammas)
}

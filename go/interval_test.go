package algebras

import (
	"errors"
	"math"
	"testing"
)

func ivHolds(v Interval, x float64) bool { return v.Lo <= x && x <= v.Hi }

func TestIntervalMulContainsProducts(t *testing.T) {
	// Given quaternion intervals, when multiplied, then each product of sample elements lies in the result.
	sig := must(NewSignature([]int8{-1, -1}))
	a := []Interval{{1, 1.5}, {-2, -1}, {0.5, 0.5}, {-0.25, 0.25}}
	b := []Interval{{0.5, 1}, {0, 1}, {-1, 1}, {2, 3}}
	out, e := IntervalMul(sig, a, b)
	if e != nil || len(out) != 4 {
		t.Fatalf("%v %v", out, e)
	}
	for _, pick := range []float64{0, 0.5, 1} {
		at := func(x []Interval) []float64 {
			r := make([]float64, 4)
			for i, v := range x {
				r[i] = v.Lo + pick*(v.Hi-v.Lo)
			}
			return r
		}
		got := make([]float64, 4)
		e := Mul(sig, at(a), at(b), got)
		if e != nil {
			t.Fatal(e)
		}
		for i, v := range got {
			if !ivHolds(out[i], v) {
				t.Errorf("pick %v component %d: %v not in %v", pick, i, v, out[i])
			}
		}
	}
	// Given exact points, then the result is the exact point product.
	pt := func(v ...float64) []Interval {
		r := make([]Interval, len(v))
		for i, x := range v {
			r[i] = Interval{x, x}
		}
		return r
	}
	if got, e := IntervalMul(sig, pt(0, 1, 0, 0), pt(0, 0, 1, 0)); e != nil || got[3] != (Interval{1, 1}) {
		t.Errorf("i*j: %v %v", got, e)
	}
}

func TestIntervalNorm(t *testing.T) {
	// Given the interval [-2, 1] in the real part, when the norm is taken, then it is [0, 4] or wider.
	sig := must(NewSignature([]int8{-1}))
	n, e := IntervalNorm(sig, []Interval{{-2, 1}, {3, 3}})
	if e != nil || n.Lo > 9 || n.Hi < 13 || n.Lo < 8.9 || n.Hi > 13.1 {
		t.Errorf("norm: %v %v", n, e)
	}
}

func TestIntervalInvalid(t *testing.T) {
	// Given a wrong length, an inverted interval or an overflow, when called, then the error is of the folder's kind.
	sig := must(NewSignature([]int8{-1}))
	ok := []Interval{{0, 1}, {0, 1}}
	if _, e := IntervalMul(sig, ok[:1], ok); !errors.Is(e, ErrInvalidInput) {
		t.Errorf("length: %v", e)
	}
	if _, e := IntervalMul(sig, ok, []Interval{{2, 1}, {0, 1}}); !errors.Is(e, ErrInvalidInput) {
		t.Errorf("inverted: %v", e)
	}
	if _, e := IntervalNorm(sig, []Interval{{0, math.NaN()}, {0, 1}}); !errors.Is(e, ErrInvalidInput) {
		t.Errorf("nan: %v", e)
	}
	big := []Interval{{1e200, 1e200}, {1e200, 1e200}}
	if _, e := IntervalNorm(sig, big); !errors.Is(e, ErrNoValue) {
		t.Errorf("overflow: %v", e)
	}
}

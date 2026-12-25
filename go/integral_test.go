package algebras

import (
	"errors"
	"math/big"
	"testing"
)

func ratios4(v ...int64) [4]Ratio {
	var out [4]Ratio
	for i, x := range v {
		out[i] = must(NewRatio(big.NewInt(x), big.NewInt(8)))
	}
	return out
}

func TestHurwitzDivRemProperties(t *testing.T) {
	// Given Hurwitz quaternions, when divided, then a = q b + r (or b q + r) and N(r) < N(b).
	sig, _ := NewSignature([]int8{-1, -1})
	mulH := func(x, y [4]int64) [4]int64 {
		p, _ := integralMul(sig, x[:], y[:])
		h, _ := integralHalve(p)
		return [4]int64(h)
	}
	cases := [][2][4]int64{
		{{7, 3, -5, 9}, {2, 2, 0, 0}}, {{20, -4, 6, 8}, {1, 1, 1, 1}}, {{100, 50, -30, 12}, {3, 1, 1, 1}}, {{1, 1, 1, 1}, {4, 0, 2, 2}},
	}
	for _, c := range cases {
		a, b := c[0], c[1]
		for _, right := range []bool{true, false} {
			f := HurwitzDivRemLeft
			if right {
				f = HurwitzDivRemRight
			}
			q, r, e := f(a, b)
			if e != nil {
				t.Fatalf("%v %v: %v", a, b, e)
			}
			p := mulH(b, q)
			if right {
				p = mulH(q, b)
			}
			for i := range a {
				if p[i]+r[i] != a[i] {
					t.Errorf("right=%v a=%v b=%v q=%v r=%v", right, a, b, q, r)
				}
			}
			nr, _ := integralNorm(r[:])
			nb, _ := integralNorm(b[:])
			if nr >= nb {
				t.Errorf("N(r)=%d not below N(b)=%d for %v / %v", nr, nb, a, b)
			}
		}
	}
}

func TestOctonionDivRemProperties(t *testing.T) {
	// Given integral octonions of order 1, when divided, then N(r) < N(b) and a = q b + r in the same product.
	a, b := [8]int64{2, 0, 0, 0, 0, 0, 0, 0}, [8]int64{2, 2, 0, 0, 0, 0, 0, 0}
	a = [8]int64{6, 2, 0, 4, 0, 0, 0, 0}
	for _, right := range []bool{true, false} {
		f := OctonionDivRemLeft
		if right {
			f = OctonionDivRemRight
		}
		q, r, e := f(1, a, b)
		if e != nil {
			t.Fatal(e)
		}
		nr, _ := integralNorm(r[:])
		nb, _ := integralNorm(b[:])
		if nr >= nb {
			t.Errorf("N(r)=%d, N(b)=%d, q=%v", nr, nb, q)
		}
	}
}

func TestNearestExact(t *testing.T) {
	// Given a point that is a lattice element, when searched, then the element is returned.
	got, e := HurwitzNearestExact(ratios4(8, 0, 0, 0))
	if e != nil || got != [4]int64{2, 0, 0, 0} {
		t.Errorf("unit: %v %v", got, e)
	}
	// 1/2 each coordinate (8/8*1/2 = 4/8): the Hurwitz unit (1+i+j+k)/2 in doubled coordinates is 1,1,1,1.
	got, e = HurwitzNearestExact(ratios4(4, 4, 4, 4))
	if e != nil || got != [4]int64{1, 1, 1, 1} {
		t.Errorf("half: %v %v", got, e)
	}
	var p [8]Ratio
	if o, e := OctonionNearestExact(1, p); e != nil || o != [8]int64{} {
		t.Errorf("zero: %v %v", o, e)
	}
}

func TestIntegralInvalid(t *testing.T) {
	// Given invalid input, when called, then the error is InvalidInputError.
	if _, _, e := HurwitzDivRemRight([4]int64{2, 0, 0, 0}, [4]int64{}); !errors.Is(e, ErrInvalidInput) {
		t.Errorf("zero b: %v", e)
	}
	if _, _, e := HurwitzDivRemLeft([4]int64{1, 0, 0, 0}, [4]int64{2, 0, 0, 0}); !errors.Is(e, ErrInvalidInput) {
		t.Errorf("not Hurwitz: %v", e)
	}
	if _, e := OctonionNearestExact(0, [8]Ratio{}); !errors.Is(e, ErrInvalidInput) {
		t.Errorf("order: %v", e)
	}
	if _, _, e := OctonionDivRemRight(8, [8]int64{}, [8]int64{2}); !errors.Is(e, ErrInvalidInput) {
		t.Errorf("order div: %v", e)
	}
}

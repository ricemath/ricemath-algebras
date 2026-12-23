package algebras

import "testing"

func TestFastProductsEqualMul(t *testing.T) {
	a := []int64{1, -2, 3, 4, -5, 6, 7, -8}
	b := []int64{-9, 8, 7, -6, 5, 4, -3, 2}
	q, _ := SignatureStandard(2)
	o, _ := SignatureStandard(3)
	s, _ := NewSignature([]int8{-1, -1, 1})
	x, y := make([]int64, 4), make([]int64, 4)
	if err := QuaternionMul(a[:4], b[:4], x); err != nil {
		t.Fatal(err)
	}
	if err := Mul(q, a[:4], b[:4], y); err != nil {
		t.Fatal(err)
	}
	for i := range x {
		if x[i] != y[i] {
			t.Fatalf("quaternion %v %v", x, y)
		}
	}
	for _, c := range []struct {
		sig *Signature
		f   func(a, b, out []int64) error
	}{{o, OctonionMul[int64]}, {s, SplitOctonionMul[int64]}} {
		x, y := make([]int64, 8), make([]int64, 8)
		if err := c.f(a, b, x); err != nil {
			t.Fatal(err)
		}
		if err := Mul(c.sig, a, b, y); err != nil {
			t.Fatal(err)
		}
		for i := range x {
			if x[i] != y[i] {
				t.Fatalf("%v %v", x, y)
			}
		}
	}
	if err := QuaternionMul(a[:3], b[:4], x); err == nil {
		t.Fatal("want error")
	}
	big := []int64{1 << 62, 1 << 62, 0, 0}
	if err := QuaternionMul(big, big, make([]int64, 4)); err == nil {
		t.Fatal("want overflow")
	}
}

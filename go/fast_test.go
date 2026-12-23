package algebras

import "testing"

func TestFastProductsEqualMul(t *testing.T) {
	a := []int64{1, -2, 3, 4, -5, 6, 7, -8}
	b := []int64{-9, 8, 7, -6, 5, 4, -3, 2}
	q, err := SignatureStandard(2)
	if err != nil {
		t.Fatal(err)
	}
	o, err := SignatureStandard(3)
	if err != nil {
		t.Fatal(err)
	}
	s, err := NewSignature([]int8{-1, -1, 1})
	if err != nil {
		t.Fatal(err)
	}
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
		x8, y8 := make([]int64, 8), make([]int64, 8)
		if err := c.f(a, b, x8); err != nil {
			t.Fatal(err)
		}
		if err := Mul(c.sig, a, b, y8); err != nil {
			t.Fatal(err)
		}
		for i := range x8 {
			if x8[i] != y8[i] {
				t.Fatalf("%v %v", x8, y8)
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

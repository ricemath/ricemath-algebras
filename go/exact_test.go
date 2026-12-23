package algebras

import (
	"errors"
	"math/big"
	"testing"
)

func TestExactInverseAndQuadraticField(t *testing.T) {
	half, err := NewRatio(big.NewInt(1), big.NewInt(2))
	if err != nil {
		t.Fatal(err)
	}
	sig := must(SignatureStandard(1))
	a := []Ratio{half, half}
	out := make([]Ratio, 2)
	if err := InverseExact(sig, a, out); err != nil {
		t.Fatal(err)
	}
	if out[0].String() != "1" || out[1].String() != "-1" {
		t.Fatal(out)
	}
	x := must(NewSurd(2, half, half))
	y := must(x.ExactDiv(x))
	if y.String() != "1+0*sqrt(2)" {
		t.Fatal(y)
	}
	if _, err := NewSurd(4, half, half); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
}

func TestSedenionAnnihilators(t *testing.T) {
	v := make([]int64, 16)
	v[1], v[10] = 1, 1
	if !must(IsZeroDivisor(v)) || must(ZeroDivisorQuartic(v)) != 0 {
		t.Fatal(v)
	}
	out := make([][16]int64, 4)
	if n := must(Annihilator(v, out)); n != 4 {
		t.Fatal(n)
	}
	sig := must(SignatureStandard(4))
	for _, w := range out {
		product := make([]int64, 16)
		if err := Mul(sig, v, w[:], product); err != nil {
			t.Fatal(err)
		}
		for _, x := range product {
			if x != 0 {
				t.Fatal(product)
			}
		}
	}
	if len(ZeroDivisorPlanes()) != 42 {
		t.Fatal("planes")
	}
}

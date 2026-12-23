package algebras

import (
	"errors"
	"math"
	"math/big"
	"strings"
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

func TestExactErrorsAndImmutability(t *testing.T) {
	n, d := big.NewInt(2), big.NewInt(4)
	half := must(NewRatio(n, d))
	n.SetInt64(99)
	d.SetInt64(99)
	if half.String() != "1/2" {
		t.Fatal("constructor retained mutable input")
	}
	limit := new(big.Int).Lsh(big.NewInt(1), 127)
	if _, err := NewRatio(limit, big.NewInt(1)); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	minimum := new(big.Int).Neg(limit)
	r := must(NewRatio(minimum, big.NewInt(1)))
	if _, err := r.ExactNeg(); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	if _, err := half.ExactDiv(Ratio{}); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	huge := must(NewBigRatio("1"+strings.Repeat("0", 100), "3"))
	if _, err := huge.ToRatio(); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	if must(huge.ExactDiv(huge)).String() != "1" {
		t.Fatal("big cancellation")
	}
	for _, den := range []string{"0", "-2", "+2", " 2"} {
		if _, err := NewBigRatio("1", den); !errors.Is(err, ErrInvalidInput) {
			t.Fatal(den, err)
		}
	}
	for _, x := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		if _, err := BigRatioFromFloat64(x); !errors.Is(err, ErrInvalidInput) {
			t.Fatal(err)
		}
	}
	x := must(NewSurd(2, half, half))
	y := must(NewSurd(3, half, half))
	if _, err := x.ExactMul(y); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	if must(x.Sign()) != 1 {
		t.Fatal(x)
	}
	imaginary := must(NewSurd(-1, half, half))
	if _, err := imaginary.Sign(); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
}

func TestSedenionErrorsAndRank(t *testing.T) {
	if _, err := ZeroDivisorQuartic(make([]int64, 15)); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	v := make([]int64, 16)
	v[0] = math.MaxInt64
	if _, err := ZeroDivisorQuartic(v); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	v[0], v[1], v[10] = 0, 1, 1
	if _, err := Annihilator(v, make([][16]int64, 3)); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	floats := mapped(v, func(x int64) float64 { return float64(x) })
	if _, err := AnnihilatorFloat(floats, make([][16]float64, 3)); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	floats[0] = math.NaN()
	if _, err := IsZeroDivisorFloat(floats); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	if _, err := AnnihilatorFloat(floats, make([][16]float64, 16)); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	zero := make([]int64, 16)
	if must(IsZeroDivisor(zero)) {
		t.Fatal("zero is not a zero divisor")
	}
	out := make([][16]int64, 16)
	if must(Annihilator(zero, out)) != 16 {
		t.Fatal("zero kernel")
	}
	for i, w := range out {
		for j, x := range w {
			want := int64(0)
			if i == j {
				want = 1
			}
			if x != want {
				t.Fatal(out)
			}
		}
	}
}

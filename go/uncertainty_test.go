package algebras

import (
	"errors"
	"math"
	"testing"
)

var (
	uncA = []float64{1.2, -0.7, 0.4, 0.9}
	uncB = []float64{0.5, 1.1, -0.8, 0.3}
)

// numericQuotientCov propagates sigma through f by central differences:
// an independent route that shares no code with the analytic Jacobian.
func numericQuotientCov(t *testing.T, sig *Signature, f func(*Signature, []float64, []float64, []float64) error, sigma float64) []float64 {
	t.Helper()
	n := 4
	h := 1e-6
	cov := make([]float64, n*n)
	for which := 0; which < 2; which++ {
		jac := make([][]float64, n) // jac[k] = d out / d x_k
		for k := 0; k < n; k++ {
			var res [2][]float64
			for s, d := range []float64{h, -h} {
				a, b := append([]float64{}, uncA...), append([]float64{}, uncB...)
				if which == 0 {
					a[k] += d
				} else {
					b[k] += d
				}
				res[s] = make([]float64, n)
				if err := f(sig, a, b, res[s]); err != nil {
					t.Fatal(err)
				}
			}
			jac[k] = make([]float64, n)
			for i := range jac[k] {
				jac[k][i] = (res[0][i] - res[1][i]) / (2 * h)
			}
		}
		for i := 0; i < n; i++ {
			for j := 0; j < n; j++ {
				for k := 0; k < n; k++ {
					cov[i*n+j] += sigma * sigma * jac[k][i] * jac[k][j]
				}
			}
		}
	}
	return cov
}

func TestDivUMatchesFiniteDifferences(t *testing.T) {
	sig := must(SignatureStandard(2))
	sigma := 1e-3
	sd := Uncertainty[float64]{StdDev: []float64{sigma, sigma, sigma, sigma}}
	for _, c := range []struct {
		name  string
		u     func(*Signature, []float64, Uncertainty[float64], []float64, Uncertainty[float64], []float64, []float64) error
		plain func(*Signature, []float64, []float64, []float64) error
	}{
		{"div_right_u", DivRightU[float64], DivRight[float64]},
		{"div_left_u", DivLeftU[float64], DivLeft[float64]},
	} {
		out, cov, want := make([]float64, 4), make([]float64, 16), make([]float64, 4)
		if err := c.u(sig, uncA, sd, uncB, sd, out, cov); err != nil {
			t.Fatal(c.name, err)
		}
		if err := c.plain(sig, uncA, uncB, want); err != nil {
			t.Fatal(err)
		}
		for i := range out {
			if math.Float64bits(out[i]) != math.Float64bits(want[i]) {
				t.Fatalf("%s: value part differs from the plain function", c.name)
			}
		}
		ref := numericQuotientCov(t, sig, c.plain, sigma)
		for i := range cov {
			if math.Abs(cov[i]-ref[i]) > 1e-4*sigma*sigma+1e-6*math.Abs(ref[i]) {
				t.Fatalf("%s: cov[%d]=%g want %g", c.name, i, cov[i], ref[i])
			}
		}
	}
}

func TestDivUZeroUncertaintyAndCovarianceForm(t *testing.T) {
	sig := must(SignatureStandard(2))
	zero := Uncertainty[float64]{StdDev: make([]float64, 4)}
	out, cov := make([]float64, 4), make([]float64, 16)
	for i := range cov {
		cov[i] = 1
	}
	if err := DivRightU(sig, uncA, zero, uncB, zero, out, cov); err != nil {
		t.Fatal(err)
	}
	for _, v := range cov {
		if v != 0 {
			t.Fatal("zero uncertainty must give zero covariance")
		}
	}
	full := make([]float64, 16)
	for i := 0; i < 4; i++ {
		full[i*5] = 1e-6
	}
	sd := Uncertainty[float64]{StdDev: []float64{1e-3, 1e-3, 1e-3, 1e-3}}
	c1, c2 := make([]float64, 16), make([]float64, 16)
	must0 := func(err error) {
		if err != nil {
			t.Fatal(err)
		}
	}
	must0(DivLeftU(sig, uncA, sd, uncB, sd, out, c1))
	cv := Uncertainty[float64]{Covariance: full}
	must0(DivLeftU(sig, uncA, cv, uncB, cv, out, c2))
	for i := range c1 {
		if math.Abs(c1[i]-c2[i]) > 1e-12 {
			t.Fatal("covariance form differs from the std_dev form")
		}
	}
	f32 := Uncertainty[float32]{StdDev: []float32{1e-3, 1e-3, 1e-3, 1e-3}}
	o32, c32 := make([]float32, 4), make([]float32, 16)
	must0(DivRightU(sig, []float32{1.2, -0.7, 0.4, 0.9}, f32, []float32{0.5, 1.1, -0.8, 0.3}, f32, o32, c32))
}

func TestDivUInvalidInput(t *testing.T) {
	sig := must(SignatureStandard(2))
	sd := Uncertainty[float64]{StdDev: []float64{1e-3, 1e-3, 1e-3, 1e-3}}
	out, cov := make([]float64, 4), make([]float64, 16)
	bad := []Uncertainty[float64]{
		{StdDev: []float64{1, 1, 1}},
		{StdDev: []float64{1, 1, 1, -1}},
		{StdDev: []float64{1, 1, 1, math.NaN()}},
		{Covariance: make([]float64, 15)},
		{Covariance: []float64{1, 0, 0, 0, 5, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1}},
	}
	for i, u := range bad {
		for _, f := range []func(*Signature, []float64, Uncertainty[float64], []float64, Uncertainty[float64], []float64, []float64) error{DivRightU[float64], DivLeftU[float64]} {
			if err := f(sig, uncA, u, uncB, sd, out, cov); !errors.Is(err, ErrInvalidInput) {
				t.Fatalf("case %d: %v", i, err)
			}
		}
	}
	if err := DivRightU(sig, uncA, sd, uncB, sd, out, make([]float64, 15)); !errors.Is(err, ErrInvalidInput) {
		t.Fatal("short cov", err)
	}
	if err := DivRightU(sig, uncA[:3], sd, uncB, sd, out, cov); !errors.Is(err, ErrInvalidInput) {
		t.Fatal("short a", err)
	}
	if err := DivLeftU(sig, uncA, sd, make([]float64, 4), sd, out, cov); !errors.Is(err, ErrNoValue) {
		t.Fatal("zero divisor", err)
	}
}

package algebras

import (
	"errors"
	"math"
	"testing"
)

// Given x*x with variance 0.25 at x = 2, when evaluated, then the value is 4 and the variance (2x)^2 * 0.25 = 4
// (the reference case of capi/tests/exact_more.rs).
func TestEvaluateUSquare(t *testing.T) {
	sig := must(SignatureStandard(0))
	out, cov := make([]float64, 1), make([]float64, 1)
	err := EvaluateU(sig, []int32{0, 0, UStepMul}, [][]float64{{2}}, []Uncertainty[float64]{{Covariance: []float64{0.25}}}, out, cov)
	if err != nil || math.Abs(out[0]-4) > 1e-12 || math.Abs(cov[0]-4) > 1e-9 {
		t.Fatalf("out %v cov %v err %v", out, cov, err)
	}
}

// Given a quaternion quotient a*inv(b), when evaluated as an expression, then it equals DivRightU at the same tolerance.
func TestEvaluateUMatchesDivRightU(t *testing.T) {
	sig := must(SignatureStandard(2))
	ua := Uncertainty[float64]{StdDev: []float64{1e-3, 2e-3, 1e-3, 3e-3}}
	ub := Uncertainty[float64]{StdDev: []float64{2e-3, 1e-3, 1e-3, 1e-3}}
	out, cov := make([]float64, 4), make([]float64, 16)
	if err := EvaluateU(sig, []int32{0, 1, UStepInv, UStepMul}, [][]float64{uncA, uncB}, []Uncertainty[float64]{ua, ub}, out, cov); err != nil {
		t.Fatal(err)
	}
	wo, wc := make([]float64, 4), make([]float64, 16)
	if err := DivRightU(sig, uncA, ua, uncB, ub, wo, wc); err != nil {
		t.Fatal(err)
	}
	for i := range wo {
		if math.Abs(out[i]-wo[i]) > 1e-12 {
			t.Fatalf("value %d: %v vs %v", i, out[i], wo[i])
		}
	}
	for i := range wc {
		if math.Abs(cov[i]-wc[i]) > 1e-12*(1+math.Abs(wc[i])) {
			t.Fatalf("cov %d: %v vs %v", i, cov[i], wc[i])
		}
	}
}

// Given a bad step list, a zero divisor input or a wrong uncertainty count, when evaluated, then the error is typed.
func TestEvaluateUInvalid(t *testing.T) {
	sig := must(SignatureStandard(0))
	out, cov := make([]float64, 1), make([]float64, 1)
	u := []Uncertainty[float64]{{StdDev: []float64{0}}}
	in := [][]float64{{2}}
	if err := EvaluateU(sig, []int32{UStepMul}, in, u, out, cov); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("bad steps: %v", err)
	}
	if err := EvaluateU(sig, []int32{0}, in, nil, out, cov); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("count: %v", err)
	}
	if err := EvaluateU(sig, []int32{0, UStepInv}, [][]float64{{0}}, u, out, cov); !errors.Is(err, ErrNoValue) {
		t.Fatalf("zero inverse: %v", err)
	}
}

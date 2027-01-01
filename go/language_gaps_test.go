package algebras

import (
	"errors"
	"regexp"
	"strings"
	"testing"
)

func TestBracketingLength(t *testing.T) {
	// Given factor counts, when their storage length is requested, then it agrees with each bracketing.
	for n := 1; n <= 8; n++ {
		length, err := BracketingLength(n)
		if err != nil {
			t.Fatal(err)
		}
		for _, f := range []func(int) ([]Step, error){LeftBracketing, RightBracketing, BalancedBracketing} {
			steps := must(f(n))
			if length != len(steps) {
				t.Fatalf("n=%d length=%d steps=%d", n, length, len(steps))
			}
		}
	}
	maximum := int(^uint(0) >> 1)
	if length, err := BracketingLength(maximum/2 + 1); err != nil || length != maximum {
		t.Fatalf("maximum length: %d %v", length, err)
	}
	for _, n := range []int{-1, 0} {
		if _, err := BracketingLength(n); !errors.Is(err, ErrInvalidInput) {
			t.Errorf("n=%d: %v", n, err)
		}
	}
	for _, n := range []int{maximum/2 + 2, maximum} {
		if _, err := BracketingLength(n); !errors.Is(err, ErrNoValue) {
			t.Errorf("n=%d: %v", n, err)
		}
	}
}

func TestIntervalInverse(t *testing.T) {
	// Given valid intervals, when inverted directly, then the result agrees with the inverse expression.
	sig := must(SignatureStandard(1))
	a := []Interval{{1, 2}, {3, 4}}
	want := must(IntervalEvaluate(sig, []Step{InputStep(0), {Kind: StepInv}}, [][]Interval{a}))
	got := must(IntervalInverse(sig, a))
	for i := range want {
		if got[i] != want[i] {
			t.Fatalf("component %d: %v want %v", i, got[i], want[i])
		}
	}
	for _, a := range [][]Interval{nil, {{2, 1}, {0, 0}}} {
		if _, err := IntervalInverse(sig, a); !errors.Is(err, ErrInvalidInput) {
			t.Fatal(err)
		}
	}
	if _, err := IntervalInverse(sig, []Interval{{-1, 1}, {0, 0}}); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}

func TestIntervalInversePlainAPIReplay(t *testing.T) {
	// Given the plain API reference row, when inverted in Go, then both ends agree within rounding error.
	raw := string(repoFile(t, "tests/data/plain_api.tsv"))
	sig := must(SignatureStandard(2))
	// Inputs of the inverse_interval row, defined as iv4 in tests/plain_api.rs.
	a := []Interval{{0.31, 0.37}, {-0.77, -0.71}, {1.13, 1.19}, {0.29, 0.31}}
	pattern := regexp.MustCompile(`lo: ([^,]+), hi: ([^ }]+)`)
	for _, row := range strings.Split(raw, "\n") {
		if !strings.HasPrefix(row, "inverse_interval ") {
			continue
		}
		_, expected, ok := strings.Cut(row, "\t")
		ends := pattern.FindAllStringSubmatch(expected, -1)
		if !ok || len(ends) != len(a) {
			t.Fatal("malformed inverse_interval reference row")
		}
		got := must(IntervalInverse(sig, a))
		for i, end := range ends {
			if !closeValue(got[i].Lo, num(end[1]), 16) || !closeValue(got[i].Hi, num(end[2]), 16) {
				t.Fatalf("component %d: %v want %v", i, got[i], end[1:])
			}
		}
		return
	}
	t.Fatal("inverse_interval row absent")
}

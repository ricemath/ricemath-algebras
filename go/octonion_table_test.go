package algebras

import (
	"errors"
	"testing"
)

func TestOctonionTableProduct(t *testing.T) {
	// Given the cycling table, when e1 e2 and e2 e1 are read, then they are +e4 and -e4.
	if s, k, e := OctonionTableProduct(1, 1, 2); e != nil || s != 1 || k != 4 {
		t.Errorf("1*2: %d %d %v", s, k, e)
	}
	if s, k, e := OctonionTableProduct(1, 2, 1); e != nil || s != -1 || k != 4 {
		t.Errorf("2*1: %d %d %v", s, k, e)
	}
	// Given the doubling table, when every pair is read, then it equals the basis product of the octonion signature.
	sig := must(NewSignature([]int8{-1, -1, -1}))
	for i := 0; i < 8; i++ {
		for j := 0; j < 8; j++ {
			ws, wk, we := BasisProduct(sig, i, j)
			if we != nil {
				t.Fatal(we)
			}
			if s, k, e := OctonionTableProduct(0, i, j); e != nil || s != ws || k != wk {
				t.Errorf("doubling %d*%d: %d %d %v, want %d %d", i, j, s, k, e, ws, wk)
			}
		}
	}
}

func TestOctonionTableProductInvalid(t *testing.T) {
	// Given a bad table or index, when called, then the error is InvalidInputError.
	for name, e := range map[string]error{
		"table": third(OctonionTableProduct(2, 1, 1)),
		"i":     third(OctonionTableProduct(0, 8, 1)),
		"j":     third(OctonionTableProduct(1, 1, 8)),
	} {
		if !errors.Is(e, ErrInvalidInput) {
			t.Errorf("%s: %v", name, e)
		}
	}
}

func third[A, B any](_ A, _ B, e error) error { return e }

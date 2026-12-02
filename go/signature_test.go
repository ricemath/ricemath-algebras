package algebras

import (
	"reflect"
	"testing"
)

func TestSignature(t *testing.T) {
	for levels := 0; levels <= 6; levels++ {
		s, err := SignatureStandard(levels)
		scalarRequire(t, err == nil && s.Levels() == levels && s.Dim() == 1<<levels, s)
		roundtrip, err := NewSignature(s.Gammas())
		scalarRequire(t, err == nil && *roundtrip == *s, "round trip")
	}
	for _, g := range [][]int8{{2}, {-2}, {0, 0, 0, 0, 0, 0, 0}} {
		_, err := NewSignature(g)
		scalarRequire(t, errorOK("InvalidInput:gammas", err), g)
	}
	for _, level := range []int{-1, 7} {
		_, err := SignatureStandard(level)
		scalarRequire(t, errorOK("InvalidInput:levels", err), level)
	}
	s, _ := NewSignature([]int8{-1, 1})
	scalarRequire(t, reflect.DeepEqual(s.Gammas(), []int8{-1, 1}), "gammas")
	for i, w := range []int8{1, 1, -1, -1} {
		scalarRequire(t, s.weight(i) == w, "weight")
	}
	for k, g := range []int8{0, -1, 1, 0} {
		scalarRequire(t, s.gamma(k) == g, "gamma")
	}
	g := s.Gammas()
	g[0] = 0
	scalarRequire(t, s.gamma(1) == -1, "immutable gammas")
	d, _ := NewSignature([]int8{0})
	scalarRequire(t, d.weight(1) == 0, "dual weight")
	o, _ := SignatureStandard(3)
	for i := 0; i < 8; i++ {
		scalarRequire(t, o.weight(i) == 1, "octonion weight")
	}
}

func TestSignatureNamedSignatures(t *testing.T) {
	for _, g := range [][]int8{{}, {-1}, {-1, -1}, {-1, -1, -1}, {-1, -1, -1, -1}, {1}, {0}, {-1, 1}, {-1, -1, 1}} {
		s, e := NewSignature(g)
		scalarRequire(t, e == nil && reflect.DeepEqual(s.Gammas(), g) && s.Dim() == 1<<len(g), g)
	}
	scalarRequire(t, Signature{}.levels == 0, "zero value is real")
}

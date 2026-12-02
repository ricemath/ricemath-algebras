package algebras

import (
	"reflect"
	"testing"
)

func TestSignature(t *testing.T) {
	for _, g := range [][]int8{{}, {-1}, {-1, -1}, {-1, -1, -1}, {-1, -1, -1, -1}, {1}, {0}, {-1, 1}, {-1, -1, 1}} {
		s := must(NewSignature(g))
		scalarRequire(t, reflect.DeepEqual(s.Gammas(), g) && s.Dim() == 1<<len(g) && s.Levels() == len(g), g)
	}
	for m := 0; m <= 6; m++ {
		s := must(SignatureStandard(m))
		scalarRequire(t, s.Dim() == 1<<m && reflect.DeepEqual(s, must(NewSignature(s.Gammas()))), m)
	}
	for _, g := range [][]int8{{2}, {-2}, {0, 0, 0, 0, 0, 0, 0}} {
		_, e := NewSignature(g)
		scalarRequire(t, errorOK("InvalidInput:gammas", e), e)
	}
	for _, m := range []int{-1, 7} {
		_, e := SignatureStandard(m)
		scalarRequire(t, errorOK("InvalidInput:levels", e), e)
	}
}

func TestSignatureWeightsAndGammas(t *testing.T) {
	s := must(NewSignature([]int8{-1, 1}))
	scalarRequire(t, reflect.DeepEqual([]int8{s.weight(0), s.weight(1), s.weight(2), s.weight(3)}, []int8{1, 1, -1, -1}), "weights")
	scalarRequire(t, reflect.DeepEqual([]int8{s.gamma(0), s.gamma(1), s.gamma(2), s.gamma(3)}, []int8{0, -1, 1, 0}), "gammas")
	scalarRequire(t, must(NewSignature([]int8{0})).weight(1) == 0, "dual")
	for i := 0; i < 8; i++ {
		scalarRequire(t, must(SignatureStandard(3)).weight(i) == 1, i)
	}
	g := []int8{-1, 1}
	s = must(NewSignature(g))
	g[0] = 0
	copy := s.Gammas()
	copy[1] = 0
	scalarRequire(t, reflect.DeepEqual(s.Gammas(), []int8{-1, 1}), "signature owns its gammas")
}

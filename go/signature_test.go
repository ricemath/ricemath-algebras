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
	s := sig("2:-1,1")
	for i, w := range []int8{1, 1, -1, -1} {
		scalarRequire(t, s.weight(i) == w, "weight")
	}
	for k, g := range []int8{0, -1, 1, 0} {
		scalarRequire(t, s.gamma(k) == g, "gamma")
	}
	g := s.Gammas()
	g[0] = 0
	scalarRequire(t, s.gamma(1) == -1 && sig("1:0").weight(1) == 0, "immutable/dual")
	for i := 0; i < 8; i++ {
		scalarRequire(t, must(SignatureStandard(3)).weight(i) == 1, "octonion weight")
	}
}

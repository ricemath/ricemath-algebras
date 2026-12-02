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

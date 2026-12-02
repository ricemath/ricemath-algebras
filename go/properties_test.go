package algebras

import (
	"math/big"
	"testing"
)

func TestIsCommutativeIsAssociativeIsAlternativeIsFlexibleIsComposition(t *testing.T) {
	for name, f := range map[string]func(*Signature) bool{
		"is_commutative": IsCommutative, "is_associative": IsAssociative,
		"is_alternative": IsAlternative, "is_flexible": IsFlexible, "is_composition": IsComposition,
	} {
		t.Run(name, func(t *testing.T) {
			r := replayExact(t, name, func(s *Signature, _ [][]int64) ([]*big.Int, error) { return flag(f(s)), nil })
			scalarRequire(t, r.Rows == 126 && r.ErrorRows == 0, r)
		})
	}
}

func TestIsAssociativeImpliesAlternativeImpliesFlexible(t *testing.T) {
	for levels, count := 0, 1; levels <= 4; levels, count = levels+1, count*3 {
		for code := range count {
			gs, c := make([]int8, levels), code
			for i := range gs {
				gs[i], c = int8(c%3)-1, c/3
			}
			s := must(NewSignature(gs))
			a, b, flex := IsAssociative(s), IsAlternative(s), IsFlexible(s)
			scalarRequire(t, (!a || b) && (!b || flex) && flex, gs)
			scalarRequire(t, levels < 2 || !IsCommutative(s), gs)
		}
	}
	for _, name := range []string{"0:", "1:-1", "1:0", "1:1", "2:-1,-1", "2:-1,1", "3:-1,-1,-1", "3:-1,-1,1"} {
		scalarRequire(t, IsComposition(sig(name)), name)
	}
	scalarRequire(t, !IsComposition(must(SignatureStandard(4))), "sedenion composition")
	s := must(SignatureStandard(6))
	scalarRequire(t, IsFlexible(s) && !IsAlternative(s), "maximum signature")
}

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

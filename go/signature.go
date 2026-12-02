package algebras

// Signature stores dimensionless gammas in {-1,0,1}; dimension=2^len(gammas), with zero value real.
type Signature struct{ gammas []int8 }

// NewSignature copies dimensionless gammas; InvalidInput names gammas if len>6 or a value is outside {-1,0,1}.
func NewSignature(gammas []int8) (*Signature, error) {
	if len(gammas) > 6 {
		return nil, &InvalidInputError{Name: "gammas", Reason: "at most MAX_LEVELS (6) values"}
	}
	for _, g := range gammas {
		if g < -1 || g > 1 {
			return nil, &InvalidInputError{Name: "gammas", Reason: "each value must be -1, 0 or 1"}
		}
	}
	return &Signature{gammas: append([]int8{}, gammas...)}, nil
}

// SignatureStandard constructs m dimensionless doublings with gamma=-1; InvalidInput names levels outside [0,6].
func SignatureStandard(levels int) (*Signature, error) {
	if levels < 0 || levels > 6 {
		return nil, &InvalidInputError{Name: "levels", Reason: "at most MAX_LEVELS (6)"}
	}
	g := [6]int8{-1, -1, -1, -1, -1, -1}
	return NewSignature(g[:levels])
}

// Gammas returns a copy of the dimensionless doubling parameters, without error.
func (s *Signature) Gammas() []int8 { return append([]int8{}, s.gammas...) }

// Levels returns the dimensionless doubling count m, without error.
func (s *Signature) Levels() int { return len(s.gammas) }

// Dim returns the dimensionless coefficient count 2^m, without error.
func (s *Signature) Dim() int { return 1 << s.Levels() }

// gamma returns the parameter of level k (one-based), or zero outside the signature.
func (s *Signature) gamma(k int) int8 {
	if k < 1 || k > s.Levels() {
		return 0
	}
	return s.gammas[k-1]
}

// weight returns the product of -gamma over the set bits of i.
func (s *Signature) weight(i int) int8 {
	w := int8(1)
	for k, g := range s.gammas {
		if i&(1<<k) != 0 {
			w *= -g
		}
	}
	return w
}

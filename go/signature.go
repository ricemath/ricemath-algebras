package algebras

// Signature stores dimensionless gamma parameters; dimension = 2^levels, levels <= 6.
// Its zero value is the reals; constructors reject invalid parameters.
type Signature struct {
	gammas [6]int8
	levels int
}

// NewSignature constructs dimensionless gammas in {-1,0,1}; InvalidInput names gammas.
func NewSignature(gammas []int8) (*Signature, error) {
	if len(gammas) > 6 {
		return nil, &InvalidInputError{Name: "gammas", Reason: "at most MAX_LEVELS (6) values"}
	}
	s := &Signature{levels: len(gammas)}
	for i, g := range gammas {
		if g < -1 || g > 1 {
			return nil, &InvalidInputError{Name: "gammas", Reason: "each value must be -1, 0 or 1"}
		}
		s.gammas[i] = g
	}
	return s, nil
}

// SignatureStandard constructs levels dimensionless doublings with gamma=-1; InvalidInput names levels outside [0,6].
func SignatureStandard(levels int) (*Signature, error) {
	if levels < 0 || levels > 6 {
		return nil, &InvalidInputError{Name: "levels", Reason: "at most MAX_LEVELS (6)"}
	}
	var g [6]int8
	for i := 0; i < levels; i++ {
		g[i] = -1
	}
	return NewSignature(g[:levels])
}

// Gammas returns a copy of the dimensionless doubling parameters, without error.
func (s *Signature) Gammas() []int8 { return append([]int8{}, s.gammas[:s.levels]...) }

// Levels returns the dimensionless doubling count m, without error.
func (s *Signature) Levels() int { return s.levels }

// Dim returns the dimensionless coefficient count 2^m, without error.
func (s *Signature) Dim() int { return 1 << s.levels }

func (s *Signature) gamma(k int) int8 {
	if k < 1 || k > s.levels {
		return 0
	}
	return s.gammas[k-1]
}

func (s *Signature) weight(i int) int8 {
	w := int8(1)
	for k := 1; k <= s.levels; k++ {
		if i&(1<<(k-1)) != 0 {
			w *= -s.gamma(k)
		}
	}
	return w
}

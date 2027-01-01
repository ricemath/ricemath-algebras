package algebras

import "strconv"

// StepKind is the kind of one step of a postfix expression.
type StepKind uint8

// The kinds of step. Input pushes input number Step.Input; Mul, Add and Sub pop two elements;
// Neg, Conj and Inv replace the top element.
const (
	StepInput StepKind = iota
	StepMul
	StepAdd
	StepSub
	StepNeg
	StepConj
	StepInv
)

// Step is one step of an expression in postfix order. Input is used only when Kind is StepInput.
type Step struct {
	Kind  StepKind
	Input int
}

// InputStep returns the step that pushes input number k.
func InputStep(k int) Step { return Step{StepInput, k} }

func (s Step) arity() int {
	switch s.Kind {
	case StepInput:
		return 0
	case StepNeg, StepConj, StepInv:
		return 1
	case StepMul, StepAdd, StepSub:
		return 2
	}
	return 2
}

func badStep(pos int, reason string) error {
	return &InvalidInputError{Name: "steps", Reason: "position " + strconv.Itoa(pos) + ": " + reason}
}

// CheckExpression checks steps and returns the stack size (in elements) that evaluation needs.
// inputCount is the number of inputs. A bad step, an input number at or above inputCount, or a final
// stack that does not hold exactly one element gives InvalidInputError that names the position.
func CheckExpression(steps []Step, inputCount int) (int, error) {
	depth, peak := 0, 0
	for i, s := range steps {
		if s.Kind == StepInput && (s.Input < 0 || s.Input >= inputCount) {
			return 0, badStep(i, "input number out of range")
		}
		if depth < s.arity() {
			return 0, badStep(i, "too few elements on the stack")
		}
		depth = depth - s.arity() + 1
		if depth > peak {
			peak = depth
		}
	}
	if depth != 1 {
		return 0, badStep(len(steps), "the expression must leave exactly one element")
	}
	return peak, nil
}

// BracketingLength returns the number of postfix steps for n factors (2n-1).
// A nonpositive count gives InvalidInputError; a length that cannot fit int gives ErrNoValue.
func BracketingLength(n int) (int, error) {
	if n <= 0 {
		return 0, &InvalidInputError{Name: "n", Reason: "at least one factor is needed"}
	}
	if n > int(^uint(0)>>1)/2+1 {
		return 0, &NoValueError{Reason: "length overflow"}
	}
	return n + (n - 1), nil
}

// LeftBracketing returns ((x0*x1)*x2)*... of n factors (2n-1 steps). n below 1 gives InvalidInputError.
func LeftBracketing(n int) ([]Step, error) {
	l, e := BracketingLength(n)
	if e != nil {
		return nil, e
	}
	out := make([]Step, l)
	for i := range out {
		switch {
		case i == 0:
			out[i] = InputStep(0)
		case i%2 == 1:
			out[i] = InputStep(i/2 + 1)
		default:
			out[i] = Step{Kind: StepMul}
		}
	}
	return out, nil
}

// RightBracketing returns x0*(x1*(x2*...)) of n factors (2n-1 steps). n below 1 gives InvalidInputError.
func RightBracketing(n int) ([]Step, error) {
	l, e := BracketingLength(n)
	if e != nil {
		return nil, e
	}
	out := make([]Step, l)
	for i := range out {
		if i < n {
			out[i] = InputStep(i)
		} else {
			out[i] = Step{Kind: StepMul}
		}
	}
	return out, nil
}

func fillBalanced(first, n int, out []Step, pos int) int {
	if n == 1 {
		out[pos] = InputStep(first)
		return pos + 1
	}
	half := n / 2
	mid := fillBalanced(first, half, out, pos)
	end := fillBalanced(first+half, n-half, out, mid)
	out[end] = Step{Kind: StepMul}
	return end + 1
}

// BalancedBracketing returns the bracketing that splits the factors in halves (the left half gets n/2)
// at every level. n below 1 gives InvalidInputError.
func BalancedBracketing(n int) ([]Step, error) {
	l, e := BracketingLength(n)
	if e != nil {
		return nil, e
	}
	out := make([]Step, l)
	fillBalanced(0, n, out, 0)
	return out, nil
}

// BracketingCount returns the number of bracketings of n factors (the Catalan number C(n-1)).
// ok is false for n = 0 or when the count does not fit uint64.
func BracketingCount(n int) (count uint64, ok bool) {
	if n < 1 {
		return 0, false
	}
	c := uint64(1)
	for i := uint64(0); i < uint64(n-1); i++ {
		m := 2 * (2*i + 1)
		// c*m must fit in 128 bits; the division by i+2 is exact.
		hi, lo := mul64(c, m)
		d := i + 2
		if hi >= d {
			return 0, false
		}
		c = div128(hi, lo, d)
	}
	return c, true
}

func mul64(a, b uint64) (hi, lo uint64) {
	const mask = 1<<32 - 1
	a0, a1, b0, b1 := a&mask, a>>32, b&mask, b>>32
	w0 := a0 * b0
	t := a1*b0 + w0>>32
	w1, w2 := t&mask, t>>32
	w1 += a0 * b1
	return a1*b1 + w2 + w1>>32, a * b
}

// div128 divides (hi, lo) by d bit by bit; the caller guarantees hi < d.
func div128(hi, lo, d uint64) uint64 {
	var q uint64
	r := hi
	for i := 63; i >= 0; i-- {
		top := r >> 63
		r = r<<1 | (lo>>uint(i))&1
		q <<= 1
		if top == 1 || r >= d {
			r -= d
			q |= 1
		}
	}
	return q
}

// NextBracketing replaces word (a bracketing of n factors) by the next one in the documented order
// and renumbers the inputs. It returns false and leaves word unchanged when word is the last one
// (LeftBracketing). A step other than StepInput or StepMul, or a bad shape, gives InvalidInputError.
func NextBracketing(word []Step) (bool, error) {
	height := 0
	bp, bleaves, found := 0, 0, false
	for p, s := range word {
		switch s.Kind {
		case StepInput:
			if height >= 2 {
				h := height - 1
				r := len(word) - p - 1
				if twoA := r + 1 - h; twoA >= 0 && twoA%2 == 0 && twoA/2 <= r {
					bp, bleaves, found = p, twoA/2, true
				}
			}
			height++
		case StepMul:
			if height < 2 {
				return false, badStep(p, "not a bracketing")
			}
			height--
		case StepAdd, StepSub, StepNeg, StepConj, StepInv:
			return false, badStep(p, "not a bracketing: only Input and Mul steps")
		default:
			return false, badStep(p, "not a bracketing: only Input and Mul steps")
		}
	}
	if height != 1 {
		return false, badStep(len(word), "not a bracketing")
	}
	if !found {
		return false, nil
	}
	for i := bp; i < len(word); i++ {
		if i == bp || i > bp+bleaves {
			word[i] = Step{Kind: StepMul}
		} else {
			word[i] = InputStep(0)
		}
	}
	k := 0
	for i := range word {
		if word[i].Kind == StepInput {
			word[i].Input = k
			k++
		}
	}
	return true, nil
}

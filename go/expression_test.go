package algebras

import (
	"errors"
	"strconv"
	"strings"
	"testing"
)

// parsePostfix is a test helper: it turns the infix text of the reference table into postfix steps.
// Why: the library has no parser, and the reference data is written as text.
type exprParser struct {
	s     string
	p     int
	steps []Step
}

func (e *exprParser) peek() byte {
	if e.p < len(e.s) {
		return e.s[e.p]
	}
	return 0
}

func (e *exprParser) expr() {
	e.term()
	for e.peek() == '+' || e.peek() == '-' {
		k := StepAdd
		if e.peek() == '-' {
			k = StepSub
		}
		e.p++
		e.term()
		e.steps = append(e.steps, Step{Kind: k})
	}
}

func (e *exprParser) term() {
	e.atom()
	for e.peek() == '*' {
		e.p++
		e.atom()
		e.steps = append(e.steps, Step{Kind: StepMul})
	}
}

func (e *exprParser) atom() {
	switch {
	case e.peek() == '-':
		e.p++
		e.atom()
		e.steps = append(e.steps, Step{Kind: StepNeg})
	case e.peek() == '(':
		e.p++
		e.expr()
		e.p++
	case strings.HasPrefix(e.s[e.p:], "conj("), strings.HasPrefix(e.s[e.p:], "inv("):
		k := StepConj
		if e.s[e.p] == 'i' {
			k = StepInv
		}
		e.p += strings.IndexByte(e.s[e.p:], '(') + 1
		e.expr()
		e.p++
		e.steps = append(e.steps, Step{Kind: k})
	default:
		e.p++ // 'x'
		q := e.p
		for e.peek() >= '0' && e.peek() <= '9' {
			e.p++
		}
		k, err := strconv.Atoi(e.s[q:e.p])
		if err != nil {
			k = 0
		}
		e.steps = append(e.steps, InputStep(k))
	}
}

func parseFloats(t *testing.T, s string) []float64 {
	parts := strings.Split(s, ",")
	r := make([]float64, 0, len(parts))
	for _, f := range parts {
		v, e := strconv.ParseFloat(f, 64)
		if e != nil {
			t.Fatal(e)
		}
		r = append(r, v)
	}
	return r
}

func pointIv(v []float64) []Interval {
	r := make([]Interval, len(v))
	for i, x := range v {
		r[i] = Interval{x, x}
	}
	return r
}

func TestIntervalEvaluateReplaysHandCheckTable(t *testing.T) {
	// Given the rows of docs/expressions-for-hand-check.tsv, when each expression is evaluated on point intervals,
	// then every exact value lies inside the result.
	raw := repoFile(t, "docs/expressions-for-hand-check.tsv")
	sig := must(SignatureStandard(3))
	rows := 0
	for _, line := range strings.Split(string(raw), "\n") {
		if line == "" || line[0] == '#' || strings.HasPrefix(line, "id\t") {
			continue
		}
		f := strings.Split(line, "\t")
		ep := &exprParser{s: f[1]}
		ep.expr()
		var ins [][]Interval
		for _, c := range f[2:5] {
			ins = append(ins, pointIv(parseFloats(t, c)))
		}
		want := parseFloats(t, f[5])
		if _, e := CheckExpression(ep.steps, 3); e != nil {
			t.Fatalf("%s: %v", f[0], e)
		}
		got, e := IntervalEvaluate(sig, ep.steps, ins)
		if e != nil {
			t.Fatalf("%s: %v", f[0], e)
		}
		for i, w := range want {
			if !ivHolds(got[i], w) {
				t.Errorf("%s component %d: %v not in %v", f[0], i, w, got[i])
			}
		}
		rows++
	}
	if rows < 10 {
		t.Fatalf("only %d rows", rows)
	}
}

func TestCheckExpression(t *testing.T) {
	// Given a good and bad steps, when checked, then the stack size or InvalidInputError comes back.
	n, e := CheckExpression([]Step{InputStep(0), InputStep(1), {Kind: StepMul}}, 2)
	if n != 2 || e != nil {
		t.Errorf("%d %v", n, e)
	}
	for _, bad := range [][]Step{
		{InputStep(0), {Kind: StepMul}},
		{InputStep(0), InputStep(2), {Kind: StepMul}},
		{InputStep(0), InputStep(1)},
		nil,
	} {
		if _, e := CheckExpression(bad, 2); !errors.Is(e, ErrInvalidInput) {
			t.Errorf("%v: %v", bad, e)
		}
	}
}

func stepsText(s []Step) string {
	var st []string
	for _, x := range s {
		switch x.Kind {
		case StepInput:
			st = append(st, "x"+strconv.Itoa(x.Input))
		case StepMul:
			l, r := st[len(st)-2], st[len(st)-1]
			st = append(st[:len(st)-2], "("+l+"*"+r+")")
		case StepAdd, StepSub, StepNeg, StepConj, StepInv:
			panic("unexpected step kind")
		}
	}
	return st[0]
}

func TestBracketingsWalkCatalan(t *testing.T) {
	// Given n from 1 to 8, when the words are walked from the right to the left bracketing,
	// then the count is the Catalan number, BracketingCount agrees, and the last word is the left one.
	expected := []uint64{1, 1, 2, 5, 14, 42, 132, 429}
	for n := 1; n <= 8; n++ {
		word, e := RightBracketing(n)
		if e != nil {
			t.Fatal(e)
		}
		seen := map[string]bool{stepsText(word): true}
		for {
			more, e := NextBracketing(word)
			if e != nil {
				t.Fatal(e)
			}
			if !more {
				break
			}
			if _, e := CheckExpression(word, n); e != nil {
				t.Fatal(e)
			}
			seen[stepsText(word)] = true
		}
		left := must(LeftBracketing(n))
		if stepsText(word) != stepsText(left) {
			t.Errorf("n=%d last word %s", n, stepsText(word))
		}
		if uint64(len(seen)) != expected[n-1] {
			t.Errorf("n=%d count %d", n, len(seen))
		}
		if c, ok := BracketingCount(n); !ok || c != expected[n-1] {
			t.Errorf("BracketingCount(%d) = %d %v", n, c, ok)
		}
	}
}

func TestBracketingEdges(t *testing.T) {
	// Given the edge sizes, then the counts and shapes match the Rust tests.
	if _, ok := BracketingCount(0); ok {
		t.Error("count 0")
	}
	if c, ok := BracketingCount(20); !ok || c != 1767263190 {
		t.Errorf("count 20 = %d", c)
	}
	if _, ok := BracketingCount(1000); ok {
		t.Error("count 1000")
	}
	l := must(LeftBracketing(4))
	r := must(RightBracketing(4))
	b := must(BalancedBracketing(4))
	if stepsText(l) != "(((x0*x1)*x2)*x3)" || stepsText(r) != "(x0*(x1*(x2*x3)))" || stepsText(b) != "((x0*x1)*(x2*x3))" {
		t.Errorf("%s %s %s", stepsText(l), stepsText(r), stepsText(b))
	}
	b5 := must(BalancedBracketing(5))
	if d, e := CheckExpression(b5, 5); e != nil || d != 4 {
		t.Errorf("%d %v", d, e)
	}
}

func TestBracketingInvalidInput(t *testing.T) {
	// Given n = 0 or a word that is not a bracketing, then InvalidInputError comes back.
	for _, f := range []func(int) ([]Step, error){LeftBracketing, RightBracketing, BalancedBracketing} {
		if _, e := f(0); !errors.Is(e, ErrInvalidInput) {
			t.Error(e)
		}
	}
	if _, e := NextBracketing([]Step{InputStep(0), {Kind: StepAdd}}); !errors.Is(e, ErrInvalidInput) {
		t.Error(e)
	}
	if _, e := NextBracketing([]Step{InputStep(0), InputStep(1)}); !errors.Is(e, ErrInvalidInput) {
		t.Error(e)
	}
}

func TestIntervalConjAssociatorAllOrders(t *testing.T) {
	// Given octonion intervals, when the associator and all-orders product are taken,
	// then they contain the point values from Mul, and the conjugate flips the signs.
	sig := must(SignatureStandard(3))
	pa := []float64{1, 2, -1, 0, 3, 1, -2, 1}
	pb := []float64{0, 1, 2, -1, 1, 1, 0, 2}
	pc := []float64{2, -1, 1, 1, 0, -2, 1, 1}
	ia, ib, ic := pointIv(pa), pointIv(pb), pointIv(pc)
	cj, e := IntervalConj(sig, ia)
	if e != nil || cj[0] != ia[0] || cj[1] != (Interval{-2, -2}) {
		t.Errorf("conj %v %v", cj, e)
	}
	ab, bc := make([]float64, 8), make([]float64, 8)
	l, r := make([]float64, 8), make([]float64, 8)
	if err := Mul(sig, pa, pb, ab); err != nil {
		t.Fatal(err)
	}
	if err := Mul(sig, ab, pc, l); err != nil {
		t.Fatal(err)
	}
	if err := Mul(sig, pb, pc, bc); err != nil {
		t.Fatal(err)
	}
	if err := Mul(sig, pa, bc, r); err != nil {
		t.Fatal(err)
	}
	as, e := IntervalAssociator(sig, ia, ib, ic)
	if e != nil {
		t.Fatal(e)
	}
	for i := range as {
		if !ivHolds(as[i], l[i]-r[i]) {
			t.Errorf("associator %d: %v", i, as[i])
		}
	}
	all, e := IntervalProductAllOrders(sig, [][]Interval{ia, ib, ic})
	if e != nil {
		t.Fatal(e)
	}
	for i := range all {
		if !ivHolds(all[i], l[i]) || !ivHolds(all[i], r[i]) {
			t.Errorf("all orders %d: %v", i, all[i])
		}
	}
	one, e := IntervalProductAllOrders(sig, [][]Interval{ia})
	if e != nil || one[2] != ia[2] {
		t.Errorf("one factor %v %v", one, e)
	}
}

func TestIntervalBracketedInvalidInput(t *testing.T) {
	// Given a wrong length, no factor or a bad expression, then InvalidInputError; an inverse across 0 gives ErrNoValue.
	sig := must(SignatureStandard(1))
	good := []Interval{{1, 1}, {0, 0}}
	short := []Interval{{1, 1}}
	if _, e := IntervalConj(sig, short); !errors.Is(e, ErrInvalidInput) {
		t.Error(e)
	}
	if _, e := IntervalAssociator(sig, good, good, short); !errors.Is(e, ErrInvalidInput) {
		t.Error(e)
	}
	if _, e := IntervalProductAllOrders(sig, nil); !errors.Is(e, ErrInvalidInput) {
		t.Error(e)
	}
	if _, e := IntervalEvaluate(sig, []Step{InputStep(0), {Kind: StepMul}}, [][]Interval{good}); !errors.Is(e, ErrInvalidInput) {
		t.Error(e)
	}
	if _, e := IntervalEvaluate(sig, []Step{InputStep(0), {Kind: StepInv}}, [][]Interval{{{-1, 1}, {0, 0}}}); !errors.Is(e, ErrNoValue) {
		t.Error(e)
	}
}

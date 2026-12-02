package algebras

import (
	"errors"
	"math"
	"math/big"
	"reflect"
	"testing"

	"github.com/ricemath/ricemath-algebras-rust/go/internal/fixture"
)

func bracketCall[T int64 | float32 | float64](name string, s *Signature, a [][]T) ([]T, error) {
	switch name {
	case "commutator":
		return binary(s, a[0], a[1], Commutator[T])
	case "associator":
		return ternary(s, a[0], a[1], a[2], Associator[T])
	case "moufang_left":
		return ternary(s, a[0], a[1], a[2], MoufangLeft[T])
	case "moufang_right":
		return ternary(s, a[0], a[1], a[2], MoufangRight[T])
	default:
		return ternary(s, a[0], a[1], a[2], MoufangMiddle[T])
	}
}

func TestCommutatorAssociatorMoufangExactRowsReplay(t *testing.T) {
	for i, name := range []string{"commutator", "associator", "moufang_left", "moufang_right", "moufang_middle"} {
		file := "exact.tsv"
		if i >= 2 {
			file = "../data/moufang.tsv"
		}
		r := replay(t, file, name, 0, intArgs, func(s *Signature, a [][]int64) ([]*big.Int, error) {
			y, e := bracketCall(name, s, a)
			return wide(y), e
		}, checkExact)
		scalarRequire(t, r.Rows == []int{48, 52, 12, 12, 12}[i] && r.ErrorRows == []int{22, 26, 2, 2, 2}[i], r)
	}
}

func divisionFloatReplay[T float32 | float64](t *testing.T) {
	rows := []int{94, 54, 54, 78, 65}
	if (FloatArithmetic[T]{}).MantissaDigits() == 24 {
		rows = []int{88, 53, 53, 78, 65}
	}
	for i, name := range []string{"inverse", "div_right", "div_left", "commutator", "associator"} {
		r := replayFloat(t, name, func(s *Signature, a [][]T) ([]T, error) {
			switch name {
			case "inverse":
				return unary(s, a[0], s.Dim(), Inverse[T])
			case "div_right":
				return binary(s, a[0], a[1], DivRight[T])
			case "div_left":
				return binary(s, a[0], a[1], DivLeft[T])
			default:
				return bracketCall(name, s, a)
			}
		})
		scalarRequire(t, r.Rows == rows[i] && r.ErrorRows == []int{30, 16, 16, 13, 13}[i], r)
	}
}

func TestInverseDivRightDivLeftCommutatorAssociatorFloatRowsReplay(t *testing.T) {
	divisionFloatReplay[float64](t)
	divisionFloatReplay[float32](t)
}

func divisionElement[T float32 | float64](n, seed int) []T {
	a := make([]T, n)
	for i := range a {
		a[i] = T(float64((i+seed)%7-3) / 8)
	}
	return a
}

func inverseIdentities[T float32 | float64](t *testing.T) {
	for _, g := range [][]int8{{-1, -1}, {-1, -1, -1}, {-1, 1}, {-1, -1, -1, -1}} {
		s := must(NewSignature(g))
		for seed := 0; seed < 5; seed++ {
			a := divisionElement[T](s.Dim(), seed)
			a[0] = 4
			inv := must(unary(s, a, s.Dim(), Inverse[T]))
			for _, pair := range [][2][]T{{a, inv}, {inv, a}} {
				p := must(binary(s, pair[0], pair[1], Mul[T]))
				for i, v := range p {
					var want T
					if i == 0 {
						want = 1
					}
					scalarRequire(t, closeValue(v, want, 64), p)
				}
			}
		}
	}
	s := must(SignatureStandard(3))
	for seed := 0; seed < 5; seed++ {
		a, b := divisionElement[T](s.Dim(), seed), divisionElement[T](s.Dim(), seed+1)
		b[0] = 2
		for i, f := range []func(*Signature, []T, []T, []T) error{DivRight[T], DivLeft[T]} {
			q := must(binary(s, a, b, f))
			pair := [2][]T{q, b}
			if i == 1 {
				pair = [2][]T{b, q}
			}
			p := must(binary(s, pair[0], pair[1], Mul[T]))
			for j, v := range p {
				scalarRequire(t, closeValue(v, a[j], 64), p)
			}
		}
	}
}

func TestInverseDivRightDivLeftIdentities(t *testing.T) {
	inverseIdentities[float32](t)
	inverseIdentities[float64](t)
}

func TestCommutatorAssociatorBracketIdentities(t *testing.T) {
	for _, g := range [][]int8{{-1}, {0}, {-1, -1}, {-1, -1, -1}} {
		s := must(NewSignature(g))
		a := make([]int64, s.Dim())
		for i := range a {
			a[i] = int64(i) - 2
		}
		b := mapped(a, func(v int64) int64 { return (v*v+3)%7 - 3 })
		c := mapped(a, func(v int64) int64 { return (v*3+1)%5 - 2 })
		ab := must(binary(s, a, b, Commutator[int64]))
		ba := must(binary(s, b, a, Commutator[int64]))
		scalarRequire(t, reflect.DeepEqual(ab, mapped(ba, func(v int64) int64 { return -v })), ab)
		zero := make([]int64, s.Dim())
		if s.Dim() == 2 {
			scalarRequire(t, reflect.DeepEqual(ab, zero), ab)
		}
		scalarRequire(t, reflect.DeepEqual(must(ternary(s, a, a, b, Associator[int64])), zero), "repeated")
		if s.Dim() == 4 {
			scalarRequire(t, reflect.DeepEqual(must(ternary(s, a, b, c, Associator[int64])), zero), "associative")
		}
	}
}

func TestInverseLargeNullAndErrors(t *testing.T) {
	c, split := must(SignatureStandard(1)), must(NewSignature([]int8{1}))
	out := []float64{0, 0, 7}
	scalarRequire(t, Inverse(c, []float64{1e300, 1e300}, out) == nil && out[0] > 0 && out[1] < 0, out)
	scalarRequire(t, math.Float64bits(out[2]) == math.Float64bits(7), "suffix")
	for _, row := range []struct {
		s    *Signature
		a    []float64
		out  []float64
		want string
	}{
		{c, nil, nil, "InvalidInput:a"},
		{c, []float64{math.NaN(), 0}, nil, "InvalidInput:a"},
		{c, []float64{0, math.Inf(1)}, nil, "InvalidInput:a"},
		{c, []float64{0, math.Inf(-1)}, out, "InvalidInput:a"},
		{c, []float64{0, 0}, nil, "InvalidInput:out"},
		{c, []float64{0, 0}, out, "NoValue"},
		{split, []float64{1, 1}, out, "NoValue"},
		{c, []float64{math.SmallestNonzeroFloat64, 0}, out, "NoValue"},
	} {
		e := Inverse(row.s, row.a, row.out)
		scalarRequire(t, errorOK(row.want, e), e)
		var invalid *InvalidInputError
		var noValue *NoValueError
		scalarRequire(t, errors.As(e, &invalid) || errors.As(e, &noValue), e)
	}
}

func TestAssociatorDivRightDivLeftValidationOrder(t *testing.T) {
	s := &Signature{}
	out := []int64{9, 9}
	scalarRequire(t, Associator(s, []int64{1}, []int64{1}, []int64{1}, out) == nil && reflect.DeepEqual(out, []int64{0, 9}), out)
	for i, name := range []string{"a", "b", "c", "out"} {
		args := [][]int64{{1}, {1}, {1}, {}}
		for j := i; j < 3; j++ {
			args[j] = nil
		}
		scalarRequire(t, errorOK("InvalidInput:"+name, Associator(s, args[0], args[1], args[2], args[3])), name)
	}
	for _, f := range []func(*Signature, []float64, []float64, []float64) error{DivRight[float64], DivLeft[float64]} {
		for _, row := range []struct {
			a, b []float64
			name string
		}{{nil, []float64{math.NaN()}, "a"}, {[]float64{1}, []float64{math.NaN()}, "b"}, {[]float64{1}, []float64{0}, "out"}} {
			scalarRequire(t, errorOK("InvalidInput:"+row.name, f(s, row.a, row.b, nil)), row.name)
		}
	}
}

func moufangFunctions[T int64 | float32 | float64]() []func(*Signature, []T, []T, []T, []T) error {
	return []func(*Signature, []T, []T, []T, []T) error{MoufangLeft[T], MoufangRight[T], MoufangMiddle[T]}
}

func moufangTriple[T int64 | float32 | float64](state *uint64, n int, conv func(int64) T) [][]T {
	args := make([][]T, 3)
	for j := range args {
		args[j] = make([]T, n)
		for i := range args[j] {
			*state = *state*6364136223846793005 + 1442695040888963407
			args[j][i] = conv(int64((*state>>33)%101) - 50)
		}
	}
	return args
}

// The independent oracle supplies the classification until the properties API is ported.
func moufangSignatures(alternative bool) []*Signature {
	table := must(fixture.Read("../tests/fixtures/exact.tsv"))
	signatures := make([]*Signature, 0, 121)
	want := "0"
	if alternative {
		want = "1"
	}
	for _, row := range table.Rows {
		if row[table.Col("function")] == "is_alternative" && row[table.Col("error")] == "-" && row[table.Col("o")] == want {
			signatures = append(signatures, sig(row[table.Col("sig")]))
		}
	}
	return signatures
}

func TestMoufangLeftMoufangRightMoufangMiddleAlternativeSignaturesGiveZero(t *testing.T) {
	state, signatures := uint64(7), moufangSignatures(true)
	scalarRequire(t, len(signatures) >= 4, "alternative signatures")
	for _, s := range signatures {
		for i := 0; i < 20; i++ {
			a := moufangTriple(&state, s.Dim(), func(v int64) int64 { return v })
			for _, f := range moufangFunctions[int64]() {
				y := must(ternary(s, a[0], a[1], a[2], f))
				scalarRequire(t, reflect.DeepEqual(y, make([]int64, s.Dim())), y)
			}
		}
	}
}

func TestMoufangLeftMoufangRightMoufangMiddleFloat64OfIntegersEqualsInt64(t *testing.T) {
	state, signatures := uint64(11), moufangSignatures(false)
	scalarRequire(t, len(signatures) >= 12, "nonalternative signatures")
	for _, s := range signatures[:12] {
		a := moufangTriple(&state, s.Dim(), func(v int64) int64 { return v })
		convert := func(v int64) float64 { return float64(v) }
		b := mapped(a, func(v []int64) []float64 { return mapped(v, convert) })
		for i, fi := range moufangFunctions[int64]() {
			ff := moufangFunctions[float64]()[i]
			y := must(ternary(s, a[0], a[1], a[2], fi))
			z := must(ternary(s, b[0], b[1], b[2], ff))
			for j, v := range y {
				scalarRequire(t, math.Float64bits(float64(v)) == math.Float64bits(z[j]), z)
			}
		}
	}
}

func TestMoufangLeftMoufangRightMoufangMiddleFloat32WithinBound(t *testing.T) {
	s, state := must(SignatureStandard(3)), uint64(3)
	for i := 0; i < 20; i++ {
		a := moufangTriple(&state, s.Dim(), func(v int64) float32 { return float32(float64(v) / 50) })
		sum := func(v []float32) float64 {
			var total float64
			for _, x := range v {
				total += math.Abs(float64(x))
			}
			return total
		}
		bound := 1024 * eps[float32]() * sum(a[0]) * sum(a[1]) * sum(a[2]) * sum(a[2])
		for _, f := range moufangFunctions[float32]() {
			for _, v := range must(ternary(s, a[0], a[1], a[2], f)) {
				scalarRequire(t, within(math.Abs(float64(v)), bound), v)
			}
		}
	}
}

func TestMoufangLeftMoufangRightMoufangMiddleBadArguments(t *testing.T) {
	s := must(SignatureStandard(2))
	for _, f := range moufangFunctions[float64]() {
		for i, name := range []string{"x", "y", "z", "out"} {
			a := [][]float64{{1, 1, 1, 1}, {1, 1, 1, 1}, {1, 1, 1, 1}, {}}
			for j := i; j < 3; j++ {
				a[j] = nil
			}
			scalarRequire(t, errorOK("InvalidInput:"+name, f(s, a[0], a[1], a[2], a[3])), name)
		}
		for i, name := range []string{"x", "y", "z"} {
			a := [][]float64{{1, 1, 1, 1}, {1, 1, 1, 1}, {1, 1, 1, 1}}
			a[i][0] = math.NaN()
			scalarRequire(t, errorOK("InvalidInput:"+name, f(s, a[0], a[1], a[2], make([]float64, 4))), name)
		}
	}
}

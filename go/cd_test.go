package algebras

import (
	"reflect"
	"testing"
)

func cdCall[T int64 | float32 | float64](name string) func(*Signature, [][]T) ([]T, error) {
	return func(s *Signature, a [][]T) ([]T, error) {
		out := make([]T, s.Dim())
		var e error
		switch name {
		case "mul":
			e = Mul(s, a[0], a[1], out)
		case "conj":
			e = Conj(s, a[0], out)
		case "basis_product":
			v, k, err := BasisProduct(s, int(a[0][0]), int(a[1][0]))
			return []T{T(v), T(k)}, err
		default:
			v, err := Norm(s, a[0])
			return []T{v}, err
		}
		return out, e
	}
}

func TestCDReplay(t *testing.T) {
	// Exact rows include the concrete unit products, conjugates, norms and errors.
	for i, name := range []string{"basis_product", "mul", "conj", "norm"} {
		r := replayExact(t, name, cdCall[int64](name))
		scalarRequire(t, r.Rows == []int{311, 91, 77, 78}[i] && r.ErrorRows == []int{26, 39, 25, 26}[i], r)
	}
	floatCDReplay[float64](t)
	floatCDReplay[float32](t)
}

func floatCDReplay[T float32 | float64](t *testing.T) {
	for i, name := range []string{"mul", "conj", "norm"} {
		r := replayFloat(t, name, cdCall[T](name))
		scalarRequire(t, r.Rows == []int{91, 78, 78}[i] && r.ErrorRows == []int{26, 13, 13}[i], r)
	}
}

func ints(seed uint64, n int) []int64 {
	a := make([]int64, n)
	for i := range a {
		seed = seed*6364136223846793005 + 1442695040888963407
		a[i] = int64(seed>>60) - 8
	}
	return a
}

func TestMulConjNormProperties(t *testing.T) {
	for _, g := range [][]int8{{-1}, {0}, {-1, -1}, {-1, 1}, {-1, -1, -1}, {-1, -1, 1}, {-1, -1, -1, -1}, {1, 0, -1, 1, -1, 0}} {
		s := must(NewSignature(g))
		a := ints(uint64(s.Dim()), s.Dim())
		c := must(cdCall[int64]("conj")(s, [][]int64{a}))
		want := make([]int64, s.Dim())
		want[0] = must(Norm(s, a))
		for _, pair := range [][2][]int64{{a, c}, {c, a}} {
			scalarRequire(t, reflect.DeepEqual(must(cdCall[int64]("mul")(s, pair[:])), want), pair)
		}
		for seed := uint64(0); seed < 5 && s.Levels() <= 3; seed++ {
			a, b := ints(17+seed, s.Dim()), ints(91+seed, s.Dim())
			p := must(cdCall[int64]("mul")(s, [][]int64{a, b}))
			scalarRequire(t, must(Norm(s, p)) == must(Norm(s, a))*must(Norm(s, b)), p)
		}
	}
}

func TestMulSedenionZeroDivisors(t *testing.T) {
	// A sparse pair found by the basis search; both factors are nonzero.
	s := must(SignatureStandard(4))
	a, b := make([]int64, 16), make([]int64, 16)
	a[1], a[10], b[4], b[15] = 1, 1, 1, -1
	scalarRequire(t, reflect.DeepEqual(must(cdCall[int64]("mul")(s, [][]int64{a, b})), make([]int64, 16)), "zero divisors")
}

func TestMulFloatBilinearityAndOutput(t *testing.T) {
	s := sig("3:-1,-1,1")
	a, b := mapped(ints(5, 8), func(v int64) float64 { return float64(v) * .25 }), mapped(ints(6, 8), func(v int64) float64 { return float64(v) * .5 })
	p, p2 := must(cdCall[float64]("mul")(s, [][]float64{a, b})), must(cdCall[float64]("mul")(s, [][]float64{mapped(a, func(v float64) float64 { return 2 * v }), b}))
	for i, v := range p {
		scalarRequire(t, closeValue(2*v, p2[i], 0), i)
	}
	out := make([]float64, 9)
	out[8] = 99
	scalarRequire(t, Mul(s, a, b, out) == nil && Conj(s, a, out) == nil && closeValue(out[8], 99., 0), "suffix")
	scalarRequire(t, errorOK("InvalidInput:a", Mul(s, a[:7], b[:7], nil)) && errorOK("InvalidInput:a", Conj(s, a[:7], nil)), "input order")
}

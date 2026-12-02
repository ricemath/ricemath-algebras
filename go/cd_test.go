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

func TestMulConjNormProperties(t *testing.T) {
	for _, g := range [][]int8{{-1}, {0}, {-1, -1}, {-1, 1}, {-1, -1, -1}, {-1, -1, 1}, {-1, -1, -1, -1}, {1, 0, -1, 1, -1, 0}} {
		s := must(NewSignature(g))
		a := make([]int64, s.Dim())
		for i := range a {
			a[i] = int64(i%5) - 2
		}
		c := must(cdCall[int64]("conj")(s, [][]int64{a}))
		want := make([]int64, s.Dim())
		want[0] = must(Norm(s, a))
		for _, pair := range [][2][]int64{{a, c}, {c, a}} {
			scalarRequire(t, reflect.DeepEqual(must(cdCall[int64]("mul")(s, pair[:])), want), pair)
		}
		if s.Levels() <= 3 {
			p := must(cdCall[int64]("mul")(s, [][]int64{a, a}))
			scalarRequire(t, must(Norm(s, p)) == must(Norm(s, a))*must(Norm(s, a)), p)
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
	s := sig("1:-1")
	a, b, out := []float64{.25, .5}, []float64{.5, -.25}, []float64{0, 0, 99}
	p, p2 := must(cdCall[float64]("mul")(s, [][]float64{a, b})), must(cdCall[float64]("mul")(s, [][]float64{{.5, 1}, b}))
	for i, v := range p {
		scalarRequire(t, closeValue(2*v, p2[i], 0), i)
	}
	scalarRequire(t, Mul(s, a, b, out) == nil && Conj(s, a, out) == nil && closeValue(out[2], 99., 0), "suffix")
}

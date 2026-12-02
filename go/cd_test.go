package algebras

import (
	"math"
	"math/big"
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
		r := replayExact(t, name, exactCDCall(name))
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
		a := seededInts(uint64(1)<<s.Levels(), s.Dim())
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
	s := must(NewSignature([]int8{-1, -1, 1}))
	a, b := mapped(seededInts(5, 8), func(v int64) float64 { return float64(v) * .25 }), mapped(seededInts(6, 8), func(v int64) float64 { return float64(v) * .5 })
	twoA := mapped(a, func(v float64) float64 { return 2 * v })
	p, p2 := must(binary(s, a, b, Mul[float64])), must(binary(s, twoA, b, Mul[float64]))
	for i, v := range p {
		scalarRequire(t, closeValue(2*v, p2[i], 0), i)
	}
	c := must(SignatureStandard(1))
	out := []float64{0, 0, 99}
	scalarRequire(t, Mul(c, a[:2], b[:2], out) == nil && Conj(c, a[:2], out) == nil && closeValue(out[2], 99., 0), "suffix")
}

func TestBasisProductUnits(t *testing.T) {
	for _, m := range []int{2, 3} {
		s := must(SignatureStandard(m))
		for u := 1; u < s.Dim(); u++ {
			sg, k, e := BasisProduct(s, u, u)
			scalarRequire(t, e == nil && sg == -1 && k == 0 && sign(s, 0, u) == 1 && sign(s, u, 0) == 1, u)
			for v := 1; v < s.Dim(); v++ {
				if u != v {
					scalarRequire(t, sign(s, u, v) == -sign(s, v, u), []int{u, v})
				}
			}
		}
	}
	q := must(SignatureStandard(2))
	for _, row := range [][4]int{{1, 2, 1, 3}, {2, 3, 1, 1}, {3, 1, 1, 2}, {3, 2, -1, 1}} {
		s, k, e := BasisProduct(q, row[0], row[1])
		scalarRequire(t, e == nil && int(s) == row[2] && k == row[3], row)
	}
	for _, g := range []int8{0, 1} {
		s, k, e := BasisProduct(must(NewSignature([]int8{g})), 1, 1)
		scalarRequire(t, e == nil && s == g && k == 0, g)
	}
}

func TestMulConjNormConcreteAndErrors(t *testing.T) {
	q, c := must(SignatureStandard(2)), must(SignatureStandard(1))
	a, b, out := []int64{1, 2, 3, 4}, []int64{5, 6, 7, 8}, make([]int64, 4)
	scalarRequire(t, Mul(q, a, b, out) == nil && reflect.DeepEqual(out, []int64{-60, 12, 30, 24}), out)
	scalarRequire(t, Conj(q, a, out) == nil && reflect.DeepEqual(out, []int64{1, -2, -3, -4}), out)
	scalarRequire(t, must(Norm(q, a)) == 30 && must(Norm(must(NewSignature([]int8{-1, 1})), a)) == -20, "norms")
	scalarRequire(t, must(Norm(must(NewSignature([]int8{0})), []int64{3, math.MaxInt64})) == 9, "zero weight skips square")
	for _, row := range []struct {
		want string
		err  error
	}{
		{"InvalidInput:i", basisError(q, -1, 4)},
		{"InvalidInput:j", basisError(q, 0, 4)},
		{"InvalidInput:a", Mul(q, a[:3], b[:3], out[:3])},
		{"InvalidInput:b", Mul(q, a, b[:3], out[:3])},
		{"InvalidInput:out", Mul(q, a, b, out[:3])},
		{"NoValue", Mul(q, []int64{math.MaxInt64, 0, 0, 0}, []int64{2, 0, 0, 0}, out)},
		{"NoValue", Conj(q, []int64{0, math.MinInt64, 0, 0}, out)},
		{"InvalidInput:a", Conj(c, []float64{1, math.Inf(1)}, []float64{})},
		{"InvalidInput:out", Conj(c, []float64{1, 2}, []float64{0})},
	} {
		scalarRequire(t, errorOK(row.want, row.err), row)
	}
	_, e := Norm(c, []float64{1e200, 0})
	scalarRequire(t, errorOK("NoValue", e), e)
	_, e = Norm(c, []float32{float32(math.NaN()), 0})
	scalarRequire(t, errorOK("InvalidInput:a", e), e)
	f := make([]float32, 2)
	scalarRequire(t, Mul(c, []float32{0, 1}, []float32{0, 1}, f) == nil && math.Float32bits(f[0]) == math.Float32bits(-1) && math.Float32bits(f[1]) == 0, f)
	for _, pair := range [][2]int64{{3, 5}, {2, 2}} {
		scalarRequire(t, must(Norm(must(NewSignature([]int8{1})), pair[:])) == pair[0]*pair[0]-pair[1]*pair[1], pair)
	}
	f64 := make([]float64, 4)
	scalarRequire(t, Mul(q, []float64{.5, .5, .5, .5}, []float64{.5, -.5, -.5, -.5}, f64) == nil && closeValue(f64[0], 1., 1), f64)
	for _, v := range f64[1:] {
		scalarRequire(t, math.Abs(v) < 1e-15, f64)
	}
}
func basisError(s *Signature, i, j int) error { _, _, e := BasisProduct(s, i, j); return e }

func seededInts(seed uint64, n int) []int64 {
	a := make([]int64, n)
	for i := range a {
		seed = seed*6364136223846793005 + 1442695040888963407
		a[i] = int64(seed>>60) - 8
	}
	return a
}

func TestNormMultiplicative(t *testing.T) {
	for _, g := range [][]int8{{-1}, {0}, {-1, -1}, {-1, 1}, {-1, -1, -1}, {-1, -1, 1}} {
		s := must(NewSignature(g))
		for k := uint64(0); k < 5; k++ {
			a, b := seededInts(17+k, s.Dim()), seededInts(91+k, s.Dim())
			p := must(binary(s, a, b, Mul[int64]))
			scalarRequire(t, must(Norm(s, p)) == must(Norm(s, a))*must(Norm(s, b)), p)
		}
	}
}

func exactCDCall(name string) func(*Signature, [][]int64) ([]*big.Int, error) {
	return func(s *Signature, a [][]int64) ([]*big.Int, error) {
		y, e := cdCall[int64](name)(s, a)
		return wide(y), e
	}
}

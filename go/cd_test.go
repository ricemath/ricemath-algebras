package algebras

import (
	"math"
	"reflect"
	"testing"
)

func TestExactReplay(t *testing.T) {
	r := replayExact(t, "basis_product", func(s *Signature, a [][]int64) ([]int64, error) {
		v, k, e := BasisProduct(s, int(a[0][0]), int(a[1][0]))
		return []int64{int64(v), int64(k)}, e
	})
	scalarRequire(t, r.Rows == 311 && r.ErrorRows == 26, r)
	for i, name := range []string{"mul", "conj", "norm"} {
		r = replayExact(t, name, cdCall[int64](name))
		scalarRequire(t, r.Rows == []int{91, 77, 78}[i] && r.ErrorRows == []int{39, 25, 26}[i], r)
	}
}

func cdCall[T int64 | float32 | float64](name string) func(*Signature, [][]T) ([]T, error) {
	return func(s *Signature, a [][]T) ([]T, error) {
		switch name {
		case "mul":
			return binary(s, a[0], a[1], Mul[T])
		case "conj":
			return unary(s, a[0], s.Dim(), Conj[T])
		default:
			v, e := Norm(s, a[0])
			return []T{v}, e
		}
	}
}

func floatCDReplay[T float32 | float64](t *testing.T) {
	for i, name := range []string{"mul", "conj", "norm"} {
		r := replayFloat(t, name, cdCall[T](name))
		scalarRequire(t, r.Rows == []int{91, 78, 78}[i] && r.ErrorRows == []int{26, 13, 13}[i], r)
	}
}
func TestF64Replay(t *testing.T) { floatCDReplay[float64](t) }
func TestF32Replay(t *testing.T) { floatCDReplay[float32](t) }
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
		s, _ := NewSignature(g)
		a := ints(uint64(1)<<s.Levels(), s.Dim())
		c, n := must(unary(s, a, s.Dim(), Conj[int64])), must(Norm(s, a))
		want := make([]int64, s.Dim())
		want[0] = n
		for _, args := range [][2][]int64{{a, c}, {c, a}} {
			p := must(binary(s, args[0], args[1], Mul[int64]))
			scalarRequire(t, reflect.DeepEqual(p, want), p)
		}
		if s.Levels() > 3 {
			continue
		}
		for seed := uint64(0); seed < 5; seed++ {
			a, b := ints(17+seed, s.Dim()), ints(91+seed, s.Dim())
			p := must(binary(s, a, b, Mul[int64]))
			scalarRequire(t, must(Norm(s, p)) == must(Norm(s, a))*must(Norm(s, b)), p)
		}
	}
}

func TestBasisProductUnits(t *testing.T) {
	o, _ := SignatureStandard(3)
	for i := 1; i < 8; i++ {
		v, k, e := BasisProduct(o, i, i)
		scalarRequire(t, e == nil && v == -1 && k == 0, i)
		for j := 1; j < 8; j++ {
			if i != j {
				a, k, e := BasisProduct(o, i, j)
				b, l, f := BasisProduct(o, j, i)
				scalarRequire(t, e == nil && f == nil && a == -b && k == l, "anticommute")
			}
		}
		scalarRequire(t, sign(o, 0, i) == 1 && sign(o, i, 0) == 1, "identity")
	}
	q, _ := SignatureStandard(2)
	for _, p := range [][4]int{{1, 2, 1, 3}, {2, 3, 1, 1}, {3, 1, 1, 2}, {3, 2, -1, 1}} {
		v, k, e := BasisProduct(q, p[0], p[1])
		scalarRequire(t, e == nil && int(v) == p[2] && k == p[3], p)
	}
	for _, g := range []int8{0, 1} {
		s, _ := NewSignature([]int8{g})
		v, k, e := BasisProduct(s, 1, 1)
		scalarRequire(t, e == nil && v == g && k == 0, g)
	}
	for _, p := range [][2]int{{4, 0}, {0, 4}, {-1, 4}, {0, -1}} {
		_, _, e := BasisProduct(q, p[0], p[1])
		name := "j"
		if p[0] < 0 || p[0] >= 4 {
			name = "i"
		}
		scalarRequire(t, errorOK("InvalidInput:"+name, e), e)
	}
}

// Fixture replays above cover the concrete products, norms and arithmetic errors.
func TestMulConjNormOutput(t *testing.T) {
	q := must(SignatureStandard(2))
	a, out := []int64{1, 2, 3, 4}, []int64{0, 0, 0, 0, 99}
	scalarRequire(t, Conj(q, a, out) == nil && out[4] == 99, "conjugate suffix")
	scalarRequire(t, Mul(q, a, a, out) == nil && out[4] == 99, "product suffix")
	for _, e := range []error{Mul(q, a[:3], a[:3], nil), Conj(q, a[:3], nil)} {
		scalarRequire(t, errorOK("InvalidInput:a", e), e)
	}
}

func TestMulSedenionZeroDivisors(t *testing.T) {
	s, _ := SignatureStandard(4)
	for i := 1; i < 16; i++ {
		for j := i + 1; j < 16; j++ {
			for k := 1; k < 16; k++ {
				for l := k + 1; l < 16; l++ {
					for _, v := range []int64{1, -1} {
						a, b := make([]int64, 16), make([]int64, 16)
						a[i], a[j], b[k], b[l] = 1, 1, 1, v
						if reflect.DeepEqual(must(binary(s, a, b, Mul[int64])), make([]int64, 16)) {
							return
						}
					}
				}
			}
		}
	}
	t.Fatal("no zero divisors")
}

func TestMulFloatBilinearityAndUnits(t *testing.T) {
	s := sig("3:-1,-1,1")
	a, b := make([]float64, 8), make([]float64, 8)
	twice := make([]float64, 8)
	for i, v := range ints(5, 8) {
		a[i] = float64(v) * .25
		twice[i] = 2 * a[i]
	}
	for i, v := range ints(6, 8) {
		b[i] = float64(v) * .5
	}
	p, p2 := must(binary(s, a, b, Mul[float64])), must(binary(s, twice, b, Mul[float64]))
	for i, v := range p {
		scalarRequire(t, closeValue(2*v, p2[i], 0), i)
	}
	q, _ := SignatureStandard(2)
	p, e := binary(q, []float64{.5, .5, .5, .5}, []float64{.5, -.5, -.5, -.5}, Mul[float64])
	scalarRequire(t, e == nil && closeValue(p[0], 1, 1), p)
	for _, v := range p[1:] {
		scalarRequire(t, math.Abs(v) < 1e-15, v)
	}
	f, e := binary(sig("1:-1"), []float32{0, 1}, []float32{0, 1}, Mul[float32])
	scalarRequire(t, e == nil && math.Float32bits(f[0]) == math.Float32bits(-1) && math.Float32bits(f[1]) == 0, f)
}

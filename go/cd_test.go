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
		c, e := unary(s, a, s.Dim(), Conj[int64])
		scalarRequire(t, e == nil, e)
		n, e := Norm(s, a)
		scalarRequire(t, e == nil, e)
		want := make([]int64, s.Dim())
		want[0] = n
		for _, args := range [][2][]int64{{a, c}, {c, a}} {
			p, e := binary(s, args[0], args[1], Mul[int64])
			scalarRequire(t, e == nil && reflect.DeepEqual(p, want), p)
		}
		if s.Levels() > 3 {
			continue
		}
		for seed := uint64(0); seed < 5; seed++ {
			a, b := ints(17+seed, s.Dim()), ints(91+seed, s.Dim())
			p, e := binary(s, a, b, Mul[int64])
			na, _ := Norm(s, a)
			nb, _ := Norm(s, b)
			np, _ := Norm(s, p)
			scalarRequire(t, e == nil && np == na*nb, p)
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

func TestMulConjNormExamplesAndErrors(t *testing.T) {
	q, _ := SignatureStandard(2)
	a := []int64{1, 2, 3, 4}
	p, e := binary(q, a, []int64{5, 6, 7, 8}, Mul[int64])
	scalarRequire(t, e == nil && reflect.DeepEqual(p, []int64{-60, 12, 30, 24}), p)
	c, e := unary(q, a, 4, Conj[int64])
	scalarRequire(t, e == nil && reflect.DeepEqual(c, []int64{1, -2, -3, -4}), c)
	for _, tc := range []struct {
		g []int8
		a []int64
		n int64
	}{{[]int8{-1, -1}, a, 30}, {[]int8{-1, 1}, a, -20}, {[]int8{0}, []int64{3, 99}, 9}, {[]int8{1}, []int64{3, 5}, -16}, {[]int8{1}, []int64{2, 2}, 0}} {
		s, _ := NewSignature(tc.g)
		n, e := Norm(s, tc.a)
		scalarRequire(t, e == nil && n == tc.n, tc)
	}
	out := make([]int64, 5)
	out[4] = 99
	for _, tc := range []struct {
		err  error
		want string
	}{{Mul(q, a[:3], a, out), "InvalidInput:a"}, {Mul(q, a, a[:3], out), "InvalidInput:b"}, {Mul(q, a, a, out[:3]), "InvalidInput:out"}, {Mul(q, []int64{math.MaxInt64, 0, 0, 0}, []int64{2, 0, 0, 0}, out), "NoValue"}, {Conj(q, []int64{0, math.MinInt64, 0, 0}, out), "NoValue"}} {
		scalarRequire(t, errorOK(tc.want, tc.err), tc)
	}
	scalarRequire(t, Conj(q, a, out) == nil && out[4] == 99, "out suffix")
	s, _ := SignatureStandard(1)
	f := make([]float64, 2)
	scalarRequire(t, errorOK("InvalidInput:a", Conj(s, []float64{1, math.Inf(1)}, f)), "infinite")
	scalarRequire(t, errorOK("InvalidInput:out", Conj(s, []float64{1, 2}, f[:1])), "short output")
	_, e = Norm(s, []float64{1e200, 0})
	scalarRequire(t, errorOK("NoValue", e), e)
	_, e = Norm(s, []float32{float32(math.NaN()), 0})
	scalarRequire(t, errorOK("InvalidInput:a", e), e)
}

func TestMulSedenionZeroDivisors(t *testing.T) {
	s, _ := SignatureStandard(4)
	found := 0
	for i := 1; i < 16; i++ {
		for j := i + 1; j < 16; j++ {
			for k := 1; k < 16; k++ {
				for l := k + 1; l < 16; l++ {
					for _, v := range []int64{1, -1} {
						a, b := make([]int64, 16), make([]int64, 16)
						a[i], a[j], b[k], b[l] = 1, 1, 1, v
						p, e := binary(s, a, b, Mul[int64])
						scalarRequire(t, e == nil, e)
						if reflect.DeepEqual(p, make([]int64, 16)) {
							found++
						}
					}
				}
			}
		}
	}
	scalarRequire(t, found > 0, "zero divisors")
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
	p, e := binary(s, a, b, Mul[float64])
	scalarRequire(t, e == nil, e)
	p2, e := binary(s, twice, b, Mul[float64])
	scalarRequire(t, e == nil, e)
	for i, v := range p {
		scalarRequire(t, closeValue(2*v, p2[i], 0), i)
	}
	q, _ := SignatureStandard(2)
	p, e = binary(q, []float64{.5, .5, .5, .5}, []float64{.5, -.5, -.5, -.5}, Mul[float64])
	scalarRequire(t, e == nil && closeValue(p[0], 1, 1), p)
	for _, v := range p[1:] {
		scalarRequire(t, math.Abs(v) < 1e-15, v)
	}
	f, e := binary(sig("1:-1"), []float32{0, 1}, []float32{0, 1}, Mul[float32])
	scalarRequire(t, e == nil && math.Float32bits(f[0]) == math.Float32bits(-1) && math.Float32bits(f[1]) == 0, f)
}

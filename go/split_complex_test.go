package algebras

import (
	"math"
	"math/big"
	"testing"
)

type splitFunction[T float32 | float64] struct {
	name         string
	call         func([2]T) ([2]T, error)
	rows, errors int
}

func splitFunctions[T float32 | float64]() []splitFunction[T] {
	return []splitFunction[T]{
		{"split_polar", SplitPolar[T], 15, 5},
		{"split_from_polar", func(z [2]T) ([2]T, error) { return SplitFromPolar(z[0], z[1]) }, 12, 3},
		{"to_null_basis", ToNullBasis[T], 6, 2},
		{"from_null_basis", FromNullBasis[T], 7, 1},
		{"split_sqrt", SplitSqrt[T], 0, 0},
		{"split_sin", SplitSin[T], 0, 0},
		{"split_cos", SplitCos[T], 0, 0},
	}
}

func splitReplay[T float32 | float64](t *testing.T) {
	t.Helper()
	for _, f := range splitFunctions[T]()[:4] {
		r := replayFloat(t, f.name, func(_ *Signature, a [][]T) ([]T, error) {
			var z [2]T
			if f.name == "split_from_polar" {
				z = [2]T{a[0][0], a[1][0]}
			} else {
				z = [2]T(a[0])
			}
			y, e := f.call(z)
			return y[:], e
		})
		scalarRequire(t, r.Rows == f.rows && r.ErrorRows == f.errors, r)
	}
	file := "split_functions.tsv"
	if eps[T]() > 1e-10 {
		file = "split_functions_f32.tsv"
	}
	for _, f := range splitFunctions[T]()[4:] {
		replay(t, "../data/"+file, f.name, eps[T](), floatArgs[T], func(_ *Signature, a [][]T) ([]T, error) {
			z := [2]T(a[0])
			y, e := f.call(z)
			if e == nil {
				splitRouteP(t, f.name, z, y)
			}
			return y[:], e
		}, checkValues[T])
	}
}

func splitProduct[T float32 | float64](a, b [2]T) [2]T {
	var out [2]T
	must(struct{}{}, Mul(sig("1:1"), a[:], b[:], out[:]))
	return out
}

func splitRouteP[T float32 | float64](t *testing.T, name string, z, y [2]T) {
	t.Helper()
	square, want := splitProduct(y, y), z
	scale := math.Abs(float64(z[0])) + math.Abs(float64(z[1]))
	if name != "split_sqrt" {
		s, c := must(SplitSin(z)), must(SplitCos(z))
		ss, cc := splitProduct(s, s), splitProduct(c, c)
		square, want, scale = [2]T{T(ss[0] + cc[0]), T(ss[1] + cc[1])}, [2]T{1, 0}, 1
	}
	for i := range square {
		scalarRequire(t, within(math.Abs(float64(square[i])-float64(want[i])), 64*eps[T]()*scale), name)
	}
	if math.Abs(float64(z[0])) <= 4 && math.Abs(float64(z[1])) <= 4 {
		n := must(ToNullBasis(must(SplitSin(z))))
		f := FloatArithmetic[T]{}
		dualNear(t, n, [2]T{f.Sin(T(z[0] + z[1])), f.Sin(T(z[0] - z[1]))}, 64)
	}
}

func TestSplitPolarSplitFromPolarToNullBasisFromNullBasisSplitSqrtSplitSinSplitCos(t *testing.T) {
	r := replayExact(t, "to_null_basis", func(_ *Signature, a [][]int64) ([]*big.Int, error) {
		y, e := ToNullBasis([2]int64(a[0]))
		return wide(y[:]), e
	})
	scalarRequire(t, r.Rows == 10 && r.ErrorRows == 2, r)
	t.Run("f64", splitReplay[float64])
	t.Run("f32", splitReplay[float32])
	for _, rho := range []float64{math.NaN(), math.Inf(1), -1} {
		_, e := SplitFromPolar(rho, math.NaN())
		scalarRequire(t, errorOK("InvalidInput:rho", e), e)
	}
}

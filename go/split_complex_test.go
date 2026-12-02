package algebras

import (
	"math"
	"math/big"
	"testing"

	"github.com/ricemath/ricemath-algebras-rust/go/internal/fixture"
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
	table := must(fixture.Read("../tests/data/" + file))
	scalarRequire(t, len(table.Rows) == 28, "28 split function rows")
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
	for _, z := range [][2]float64{{1, 0}, {2, 1}, {2, -1}, {.5, .125}, {10, -9}, {1, 1 - 1e-8}} {
		p := must(SplitPolar(z))
		dualNear(t, must(SplitFromPolar(p[0], p[1])), z, 64)
	}
	for _, z := range [][2]float64{{0, 0}, {3.25, -7.5}, {-1, 1}, {2, 2}, {1e100, -2e100}, {1e-100, 2e-100}} {
		dualNear(t, must(FromNullBasis(must(ToNullBasis(z)))), z, 64)
	}
	for _, pair := range [][2][2]int64{{{1, 0}, {0, 1}}, {{2, 2}, {3, -3}}, {{-7, 4}, {5, -2}}, {{0, 0}, {8, 9}}, {{13, -6}, {-11, -3}}} {
		a, b := pair[0], pair[1]
		var product [2]int64
		must(struct{}{}, Mul(sig("1:1"), a[:], b[:], product[:]))
		na, nb := must(ToNullBasis(a)), must(ToNullBasis(b))
		scalarRequire(t, must(ToNullBasis(product)) == [2]int64{na[0] * nb[0], na[1] * nb[1]}, "null product")
	}
	splitInvalid[float64](t)
	splitInvalid[float32](t)
}

func splitInvalid[T float32 | float64](t *testing.T) {
	t.Helper()
	for _, f := range splitFunctions[T]() {
		for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
			for i := range 2 {
				z := [2]T{1, 0}
				z[i] = T(bad)
				_, e := f.call(z)
				name := "z"
				if f.name == "from_null_basis" {
					name = "p"
				}
				if f.name == "split_from_polar" {
					name = []string{"rho", "phi"}[i]
				}
				scalarRequire(t, errorOK("InvalidInput:"+name, e), e)
			}
		}
	}
	for _, rho := range []T{T(math.NaN()), T(math.Inf(1)), -1} {
		_, e := SplitFromPolar(rho, T(math.NaN()))
		scalarRequire(t, errorOK("InvalidInput:rho", e), e)
	}
	for _, z := range [][2]T{{0, 0}, {2, 2}, {-2, 0}, {1, 2}} {
		_, e := SplitPolar(z)
		scalarRequire(t, errorOK("NoValue", e), e)
	}
	maxValue := (FloatArithmetic[T]{}).Max()
	for _, z := range [][2]T{{maxValue, maxValue / 2}, {maxValue, -maxValue / 2}} {
		_, e := SplitPolar(z)
		scalarRequire(t, errorOK("NoValue", e), e)
	}
}

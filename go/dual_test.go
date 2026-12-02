package algebras

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

type dualFunction[T float32 | float64] struct {
	name string
	call func([2]T) ([2]T, error)
}

func dualFunctions[T float32 | float64]() []dualFunction[T] {
	return []dualFunction[T]{
		{"dual_sin", DualSin[T]},
		{"dual_cos", DualCos[T]},
		{"dual_tan", DualTan[T]},
		{"dual_sinh", DualSinh[T]},
		{"dual_cosh", DualCosh[T]},
		{"dual_tanh", DualTanh[T]},
		{"dual_atan", DualAtan[T]},
		{"dual_sqrt", DualSqrt[T]},
		{"dual_powf", func(x [2]T) ([2]T, error) { return DualPowf(x, T(2)) }},
		{"dual_asin", DualAsin[T]},
		{"dual_acos", DualAcos[T]},
		{"dual_asinh", DualAsinh[T]},
		{"dual_acosh", DualAcosh[T]},
		{"dual_atanh", DualAtanh[T]},
		{"dual_exp_m1", DualExpM1[T]},
		{"dual_ln_1p", DualLn1p[T]},
	}
}

func dualReplay[T float32 | float64](t *testing.T) {
	t.Helper()
	wantRows := []int{8, 8, 8, 9, 8, 8, 8, 10, 10}
	wantErrors := []int{1, 1, 1, 2, 1, 1, 1, 3, 4}
	for i, f := range dualFunctions[T]()[:9] {
		r := replayFloat(t, f.name, func(_ *Signature, a [][]T) ([]T, error) {
			x := [2]T(a[0])
			y, err := f.call(x)
			if f.name == "dual_powf" {
				y, err = DualPowf(x, a[1][0])
			}
			return y[:], err
		})
		scalarRequire(t, r.Rows == wantRows[i] && r.ErrorRows == wantErrors[i], fmt.Sprintf("%s: report %+v", f.name, r))
	}
}

func TestDualCosRowsReplayBothTypes(t *testing.T) {
	t.Run("f64", dualReplay[float64])
	t.Run("f32", dualReplay[float32])
}

func dualInverseReplay[T float32 | float64](t *testing.T, file string) {
	t.Helper()
	rows := strings.Split(strings.TrimSpace(string(must(os.ReadFile(filepath.Clean(file))))), "\n")
	wantRows, wantErrors := []int{31, 31, 31, 28, 31, 28, 28}, []int{10, 10, 4, 10, 10, 4, 7}
	total := 0
	for i, f := range dualFunctions[T]()[9:] {
		count, errors := 0, 0
		for _, line := range rows {
			if strings.HasPrefix(line, "#") {
				continue
			}
			v := strings.Split(line, "\t")
			scalarRequire(t, len(v) == 9, file+": malformed row")
			if v[0] != f.name {
				continue
			}
			count++
			y, err := f.call([2]T(floatArgs[T](v[3])[0]))
			if v[4] != "-" {
				errors++
				scalarRequire(t, errorOK(v[4], err), fmt.Sprintf("%s %s: got %v, want %s", f.name, v[1], err, v[4]))
				continue
			}
			scalarRequire(t, err == nil, err)
			scale, k := floatArgs[T](v[6])[0], num(v[7])
			for _, column := range []int{5, 8} {
				for j, want := range floatArgs[T](v[column])[0] {
					scalarRequire(t, within(math.Abs(float64(y[j])-float64(want)), k*eps[T]()*float64(scale[j])), fmt.Sprintf("%s %s component %d: got %v, want %v", f.name, v[1], j, y[j], want))
				}
			}
		}
		scalarRequire(t, count == wantRows[i] && errors == wantErrors[i], f.name+": wrong row/error counts")
		total += count
		t.Logf("%s %s: rows=%d errors=%d", file, f.name, count, errors)
	}
	scalarRequire(t, total == 207, "inverse replay must cover 207 rows")
}

func TestDualAsinAcosAsinhAcoshAtanhExpM1Ln1pRowsReplayBothTypes(t *testing.T) {
	dualInverseReplay[float64](t, "../tests/data/dual_inverse.tsv")
	dualInverseReplay[float32](t, "../tests/data/dual_inverse_f32.tsv")
}

func dualNear[T float32 | float64](t *testing.T, got, want [2]T, k float64) {
	t.Helper()
	for i := range got {
		scalarRequire(t, closeValue(got[i], want[i], k), fmt.Sprintf("component %d: got %v, want %v", i, got, want))
	}
}

func dualProduct[T float32 | float64](a, b [2]T) [2]T {
	var out [2]T
	must(struct{}{}, Mul(must(NewSignature([]int8{0})), a[:], b[:], out[:]))
	return out
}

func dualProperties[T float32 | float64](t *testing.T) {
	t.Helper()
	for _, sample := range [][2]float64{{.5, .25}, {1, -.5}, {2, 1.5}, {.25, 3}, {4, -1}} {
		x := [2]T{T(sample[0]), T(sample[1])}
		t.Run("sin_squared_plus_cos_squared_is_one", func(t *testing.T) {
			s, c := must(DualSin(x)), must(DualCos(x))
			s2, c2 := dualProduct(s, s), dualProduct(c, c)
			dualNear(t, [2]T{s2[0] + c2[0], s2[1] + c2[1]}, [2]T{1, 0}, 64)
		})
		t.Run("tanh_equals_sinh_over_cosh", func(t *testing.T) {
			s, c := must(DualSinh(x)), must(DualCosh(x))
			inv := [2]T{1 / c[0], -(c[1] / T(c[0]*c[0]))}
			dualNear(t, must(DualTanh(x)), dualProduct(s, inv), 64)
		})
		t.Run("sqrt_squared_is_the_input", func(t *testing.T) {
			s := must(DualSqrt(x))
			dualNear(t, dualProduct(s, s), x, 64)
		})
		t.Run("powf_two_equals_the_product", func(t *testing.T) {
			dualNear(t, must(DualPowf(x, T(2))), dualProduct(x, x), 64)
		})
	}
	_, err := DualSqrt([2]T{0, 1})
	scalarRequire(t, errors.Is(err, ErrNoValue), fmt.Sprintf("sqrt_of_zero_is_no_value: %v", err))
}

func dualForwardProperties[T float32 | float64](t *testing.T) {
	t.Helper()
	for _, a := range []float64{-.75, -1e-8, 0, 1e-8, .5, .75} {
		for _, b := range []float64{0, 1, -2.5} {
			x := [2]T{T(a), T(b)}
			dualNear(t, must(DualSin(must(DualAsin(x)))), x, 16)
			dualNear(t, must(DualExpM1(must(DualLn1p(x)))), x, 16)
		}
	}
	for _, a := range []float64{0, 1e-8, .5, .75} {
		for _, f := range []func([2]T) ([2]T, error){DualAsin[T], DualAsinh[T]} {
			p, n := must(f([2]T{T(a), 1})), must(f([2]T{T(-a), 1}))
			scalarRequire(t, math.Float64bits(float64(p[0])) == math.Float64bits(float64(-n[0])) && math.Float64bits(float64(p[1])) == math.Float64bits(float64(n[1])), fmt.Sprintf("odd value or even derivative: %v %v", p, n))
		}
	}
	for _, f := range dualFunctions[T]()[9:] {
		y, err := f.call([2]T{.5, 0})
		if err != nil {
			y, err = f.call([2]T{2, 0})
		}
		scalarRequire(t, err == nil && math.Abs(float64(y[1])) <= 0, fmt.Sprintf("%s zero seed: %v %v", f.name, y, err))
	}
}

func TestDualSinCosSinhCoshTanhSqrtPowfProperties(t *testing.T) {
	t.Run("f64", dualProperties[float64])
	t.Run("f32", dualProperties[float32])
}

func TestDualAsinAsinhExpM1Ln1pForwardPropertiesBothTypes(t *testing.T) {
	t.Run("f64", dualForwardProperties[float64])
	t.Run("f32", dualForwardProperties[float32])
}

func dualInvalidInputs[T float32 | float64](t *testing.T) {
	t.Helper()
	for _, f := range dualFunctions[T]() {
		for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
			for _, x := range [][2]T{{T(bad), 1}, {.5, T(bad)}} {
				_, err := f.call(x)
				var invalid *InvalidInputError
				scalarRequire(t, errors.As(err, &invalid) && invalid.Name == "x", fmt.Sprintf("%s: want InvalidInput:x, got %v", f.name, err))
			}
		}
	}
	for _, x := range [][2]T{{-1, 1}, {0, 1}, {T(math.NaN()), 1}} {
		_, err := DualPowf(x, T(math.Inf(1)))
		want := "InvalidInput:p"
		if math.IsNaN(float64(x[0])) {
			want = "InvalidInput:x"
		}
		scalarRequire(t, errorOK(want, err), fmt.Sprintf("powf input order: %v, want %s", err, want))
	}
}

func TestDualSinInvalidInputsAndPowfCheckOrder(t *testing.T) {
	t.Run("f64", dualInvalidInputs[float64])
	t.Run("f32", dualInvalidInputs[float32])
}

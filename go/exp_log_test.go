// Tests replay every elementary-function oracle row and validate error order.
package algebras

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-algebras-rust/go/internal/fixture"
)

func elementFixtures[T float32 | float64](t *testing.T, file string) {
	fs := map[string]func(*Signature, []T, []T) error{"exp": Exp[T], "ln": Ln[T], "sin": Sin[T], "cos": Cos[T], "sinh": Sinh[T], "cosh": Cosh[T]}
	for _, name := range []string{"exp", "ln", "powf"} {
		r := replayFloat(t, name, func(s *Signature, a [][]T) ([]T, error) {
			if name != "powf" {
				return unary(s, a[0], s.Dim(), fs[name])
			}
			out := make([]T, s.Dim())
			e := Powf(s, a[0], a[1][0], out)
			return out, e
		})
		counts := map[string][2]int{"exp": {83, 20}, "ln": {93, 33}, "powf": {80, 20}}
		if eps[T]() > 1e-10 {
			counts["exp"] = [2]int{80, 20}
		}
		scalarRequire(t, [2]int{r.Rows, r.ErrorRows} == counts[name], name)
	}
	table := must(fixture.Read("../tests/data/" + file))
	r := report{}
	for _, row := range table.Rows {
		r.Rows++
		s, a := sig(row[2]), floatArgs[T](row[3])[0]
		n := s.Dim()
		if row[1] == "out" {
			n = 1
		}
		y, e := unary(s, a, n, fs[row[0]])
		if row[4] != "-" {
			r.ErrorRows++
			scalarRequire(t, errorOK(row[4], e), row)
		} else {
			scalarRequire(t, e == nil && checkValues(y, func(name string) string { return row[table.Col(name)] }, eps[T](), &r), row)
			for i, want := range nums(row[table.Col("x")]) {
				bound := num(row[table.Col("k")]) * eps[T]() * nums(row[table.Col("scale")])[i]
				scalarRequire(t, within(math.Abs(float64(y[i])-want), bound), row)
			}
			trigIdentities(t, s, a)
		}
	}
	scalarRequire(t, len(table.Rows) == 37, "trig rows")
	t.Logf("%s: %+v", file, r)
	trigReal[T](t)
}

func trigReal[T float32 | float64](t *testing.T) {
	f, r := FloatArithmetic[T]{}, T(.3)
	for _, row := range []struct {
		call func(*Signature, []T, []T) error
		want T
	}{{Sin[T], f.Sin(r)}, {Cos[T], f.Cos(r)}, {Sinh[T], f.Sinh(r)}, {Cosh[T], f.Cosh(r)}} {
		out := must(unary(sig("1:-1"), []T{r, 0}, 2, row.call))
		scalarRequire(t, math.Float64bits(float64(out[0])) == math.Float64bits(float64(row.want)), "real trig bits")
	}
}

func elementClose[T float32 | float64](t *testing.T, a, b []T) {
	t.Helper()
	scalarRequire(t, len(a) == len(b), "element length")
	for i, x := range a {
		scalarRequire(t, closeValue(x, b[i], 256), []any{i, a, b})
	}
}

func trigIdentities[T float32 | float64](t *testing.T, s *Signature, a []T) {
	t.Helper()
	for _, hyper := range []bool{false, true} {
		sine, cosine, sign := Sin[T], Cos[T], 1.0
		if hyper {
			sine, cosine, sign = Sinh[T], Cosh[T], -1
		}
		x := must(unary(s, a, s.Dim(), sine))
		y := must(unary(s, a, s.Dim(), cosine))
		xx, yy := must(binary(s, x, x, Mul[T])), must(binary(s, y, y, Mul[T]))
		scale := 1.0
		for i := range x {
			scale += math.Abs(float64(x[i])) + math.Abs(float64(y[i]))
		}
		for i := range xx {
			want := 0.0
			if i == 0 {
				want = 1
			}
			scalarRequire(t, within(math.Abs(float64(yy[i])+sign*float64(xx[i])-want), 64*eps[T]()*scale*scale), "trig identity")
		}
	}
	x := must(unary(s, a, s.Dim(), Sin[T]))
	negative := mapped(a, func(v T) T { return -v })
	y := must(unary(s, negative, s.Dim(), Sin[T]))
	for i := range x {
		scalarRequire(t, math.Float64bits(float64(-x[i])) == math.Float64bits(float64(y[i])), "sin odd")
	}
}

func expIdentities[T float32 | float64](t *testing.T) {
	for _, name := range []string{"1:-1", "2:-1,-1", "1:1", "1:0", "3:-1,-1,-1"} {
		s := sig(name)
		for _, k := range []float64{1, 2, 3} {
			a := make([]T, s.Dim())
			for i := range a {
				a[i] = T(.1 * k)
			}
			a[0] = T(1 + k)
			l := must(unary(s, a, s.Dim(), Ln[T]))
			elementClose(t, must(unary(s, l, s.Dim(), Exp[T])), a)
			x := must(unary(s, a, s.Dim(), Exp[T]))
			elementClose(t, must(unary(s, x, s.Dim(), Ln[T])), a)
			if s.Levels() == 3 {
				out := make([]T, s.Dim())
				scalarRequire(t, Powf(s, a, 2, out) == nil, "power square")
				elementClose(t, out, must(binary(s, a, a, Mul[T])))
				scalarRequire(t, Powf(s, a, -1, out) == nil, "power inverse")
				one := make([]T, s.Dim())
				one[0] = 1
				elementClose(t, must(binary(s, a, out, Mul[T])), one)
			}
		}
	}
	for _, name := range []string{"2:-1,-1", "2:-1,1"} {
		s, a := sig(name), []T{.3, .2, -.4, .1}
		x := must(unary(s, a, 4, Exp[T]))
		y := must(unary(s, mapped(a, func(v T) T { return -v }), 4, Exp[T]))
		elementClose(t, must(binary(s, x, y, Mul[T])), []T{1, 0, 0, 0})
	}
	for _, r := range []T{-2, 0, 1.5} {
		e := (FloatArithmetic[T]{}).Exp(r)
		elementClose(t, must(unary(sig("0:"), []T{r}, 1, Exp[T])), []T{e})
		elementClose(t, must(unary(sig("1:0"), []T{r, 2}, 2, Exp[T])), []T{e, T(e * 2)})
	}
}

func TestExpLnPowfIdentities(t *testing.T) {
	expIdentities[float32](t)
	expIdentities[float64](t)
}

func TestExpLnPowfArgumentOrderAndTail(t *testing.T) {
	s := sig("1:-1")
	for _, f := range []func(*Signature, []float64, []float64) error{Exp[float64], Ln[float64], Sin[float64], Cos[float64], Sinh[float64], Cosh[float64]} {
		for _, a := range [][]float64{{1}, {math.NaN(), 0}, {0, math.Inf(1)}} {
			var invalid *InvalidInputError
			scalarRequire(t, errors.As(f(s, a, nil), &invalid) && invalid.Name == "a", "a before out")
		}
		scalarRequire(t, errorOK("InvalidInput:out", f(s, []float64{0, 0}, nil)), "out before domain")
		out := []float64{0, 0, 7}
		scalarRequire(t, f(s, []float64{1, 0}, out) == nil && math.Float64bits(out[2]) == math.Float64bits(7), "tail")
	}
	for _, row := range []struct {
		a    []float64
		p    float64
		name string
	}{
		{[]float64{1}, math.NaN(), "a"}, {[]float64{0, 0}, math.NaN(), "p"}, {[]float64{0, 0}, 1, "out"},
	} {
		scalarRequire(t, errorOK("InvalidInput:"+row.name, Powf(s, row.a, row.p, nil)), row.name)
	}
	out := []float64{0, 0, 7}
	scalarRequire(t, Powf(s, []float64{1, 0}, 2, out) == nil && math.Float64bits(out[2]) == math.Float64bits(7), "power tail")
}

func nullBoundary[T float32 | float64](t *testing.T, scales []T) {
	for _, scale := range scales {
		a := []T{scale, scale, scale, scale, scale, scale, scale, scale}
		scalarRequire(t, errors.Is(Ln(sig("3:-1,-1,1"), a, make([]T, 8)), ErrNoValue), "null boundary")
	}
}

func TestLnHyperbolicNullBoundary(t *testing.T) {
	nullBoundary(t, []float32{1e-30, 1, 1e30})
	nullBoundary(t, []float64{1e-200, 1, 1e200})
}

func TestExpNoValueTypeAndUnwrittenOutput(t *testing.T) {
	for _, row := range []struct {
		signature string
		a         []float64
	}{
		{"1:-1", []float64{1000, 0}},
		{"1:1", []float64{0, 1000}},
		{"2:-1,-1", []float64{0, math.MaxFloat64, math.MaxFloat64, 0}},
	} {
		out := make([]float64, len(row.a)+1)
		for i := range out {
			out[i] = 7
		}
		var noValue *NoValueError
		scalarRequire(t, errors.As(Exp(sig(row.signature), row.a, out), &noValue), "Exp arithmetic error type")
		for _, x := range out {
			scalarRequire(t, math.Float64bits(x) == math.Float64bits(7), "failed pre-output step preserves output")
		}
	}
}

func TestExpLnPowfSinCosSinhCoshFixtures(t *testing.T) {
	elementFixtures[float64](t, "element_trig.tsv")
	elementFixtures[float32](t, "element_trig_f32.tsv")
}

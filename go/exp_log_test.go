// Tests replay the oracle and check quadratic element identities.
package algebras

import (
	"fmt"
	"math"
	"testing"

	"github.com/ricemath/ricemath-algebras-rust/go/internal/fixture"
)

func elementFunctions[T float32 | float64]() map[string]func(*Signature, []T, []T) error {
	return map[string]func(*Signature, []T, []T) error{"exp": Exp[T], "ln": Ln[T], "sin": Sin[T], "cos": Cos[T], "sinh": Sinh[T], "cosh": Cosh[T]}
}

func elementFixtures[T float32 | float64](t *testing.T, file string) {
	t.Helper()
	f := FloatArithmetic[T]{}
	r := T(0.3)
	for name, want := range map[string]T{"sin": f.Sin(r), "cos": f.Cos(r), "sinh": f.Sinh(r), "cosh": f.Cosh(r), "exp": f.Exp(r)} {
		out := must(unary(must(SignatureStandard(1)), []T{r, 0}, 2, elementFunctions[T]()[name]))
		scalarRequire(t, math.Float64bits(float64(out[0])) == math.Float64bits(float64(want)), name+" real restriction")
	}
	for _, name := range []string{"exp", "ln", "powf"} {
		r := replayFloat(t, name, func(s *Signature, a [][]T) ([]T, error) {
			if name == "powf" {
				out := make([]T, s.Dim())
				e := Powf(s, a[0], a[1][0], out)
				return out, e
			}
			return unary(s, a[0], s.Dim(), elementFunctions[T]()[name])
		})
		rows, errors := 80, 20
		if name == "ln" {
			rows, errors = 93, 33
		}
		if name == "exp" {
			rows = 83
			if eps[T]() > 1e-10 {
				rows = 80
			}
		}
		scalarRequire(t, r.Rows == rows && r.ErrorRows == errors, r)
	}
	table := must(fixture.Read(file))
	for _, row := range table.Rows {
		s, a := sig(row[2]), floatArgs[T](row[3])[0]
		n := s.Dim()
		if row[1] == "out" {
			n = 1
		}
		out := make([]T, n)
		e := elementFunctions[T]()[row[0]](s, a, out)
		if row[4] != "-" {
			scalarRequire(t, errorOK(row[4], e), row)
			continue
		}
		scalarRequire(t, e == nil, fmt.Sprintf("%v: %v", row, e))
		for _, col := range []int{5, 8} {
			for i, w := range nums(row[col]) {
				scalarRequire(t, within(math.Abs(float64(out[i])-w), num(row[7])*eps[T]()*nums(row[6])[i]), row)
			}
		}
		elementTrigIdentities(t, s, a)
	}
	scalarRequire(t, len(table.Rows) == 37, len(table.Rows))
	t.Logf("%s: %d rows", file, len(table.Rows))
}

func elementTrigIdentities[T float32 | float64](t *testing.T, s *Signature, a []T) {
	t.Helper()
	for _, pair := range []struct {
		s, c string
		sign float64
	}{{"sin", "cos", 1}, {"sinh", "cosh", -1}} {
		fs := elementFunctions[T]()
		sn := must(unary(s, a, s.Dim(), fs[pair.s]))
		cs := must(unary(s, a, s.Dim(), fs[pair.c]))
		ss := must(binary(s, sn, sn, Mul[T]))
		cc := must(binary(s, cs, cs, Mul[T]))
		scale := 1.0
		for i := range sn {
			scale += math.Abs(float64(sn[i])) + math.Abs(float64(cs[i]))
		}
		for i := range ss {
			want := 0.0
			if i == 0 {
				want = 1
			}
			scalarRequire(t, within(math.Abs(float64(cc[i])+pair.sign*float64(ss[i])-want), 64*eps[T]()*scale*scale), "trig identity")
		}
	}
	negative := mapped(a, func(x T) T { return -x })
	p := must(unary(s, a, s.Dim(), Sin[T]))
	m := must(unary(s, negative, s.Dim(), Sin[T]))
	for i := range p {
		scalarRequire(t, math.Float64bits(float64(-p[i])) == math.Float64bits(float64(m[i])), "odd sine")
	}
}

func TestExpLnPowfCosCoshFixtures(t *testing.T) {
	elementFixtures[float64](t, "../tests/data/element_trig.tsv")
	elementFixtures[float32](t, "../tests/data/element_trig_f32.tsv")
}

func elementIdentities[T float32 | float64](t *testing.T) {
	t.Helper()
	for _, g := range [][]int8{{-1}, {-1, -1}, {1}, {0}, {-1, -1, -1}} {
		s := must(NewSignature(g))
		for _, k := range []float64{1, 2, 3} {
			a := make([]T, s.Dim())
			for i := range a {
				a[i] = T(0.1 * k)
			}
			a[0] = T(1 + k)
			l := must(unary(s, a, s.Dim(), Ln[T]))
			back := must(unary(s, l, s.Dim(), Exp[T]))
			ex := must(unary(s, a, s.Dim(), Exp[T]))
			log := must(unary(s, ex, s.Dim(), Ln[T]))
			for i := range a {
				scalarRequire(t, closeValue(back[i], a[i], 256) && closeValue(log[i], a[i], 256), "exp/log inverse")
			}
			if s.Dim() == 8 {
				for _, p := range []T{2, -1} {
					out := make([]T, 8)
					scalarRequire(t, Powf(s, a, p, out) == nil, "power")
					want := must(binary(s, a, a, Mul[T]))
					if p < 0 {
						want = make([]T, 8)
						want[0] = 1
						out = must(binary(s, a, out, Mul[T]))
					}
					for i := range out {
						scalarRequire(t, closeValue(out[i], want[i], 256), "power identity")
					}
				}
			}
		}
	}
	for _, g := range [][]int8{{-1, -1}, {-1, 1}} {
		s := must(NewSignature(g))
		a := []T{0.3, 0.2, -0.4, 0.1}
		x := must(unary(s, a, 4, Exp[T]))
		y := must(unary(s, mapped(a, func(v T) T { return -v }), 4, Exp[T]))
		p := must(binary(s, x, y, Mul[T]))
		for i, v := range p {
			want := T(0)
			if i == 0 {
				want = 1
			}
			scalarRequire(t, closeValue(v, want, 256), "exp negative")
		}
	}
	elementBoundaryIdentities[T](t)
}

func elementBoundaryIdentities[T float32 | float64](t *testing.T) {
	t.Helper()
	for _, r := range []T{-2, 0, 1.5} {
		f := FloatArithmetic[T]{}
		s := must(NewSignature([]int8{0}))
		out := must(unary(s, []T{r, 2}, 2, Exp[T]))
		scalarRequire(t, closeValue(out[0], f.Exp(r), 256) && closeValue(out[1], T(f.Exp(r)*2), 256), "dual exp")
	}
	s := must(NewSignature([]int8{-1, -1, 1}))
	for _, v := range []T{T(1e-30), 1, T(1e30)} {
		a := make([]T, 8)
		for i := range a {
			a[i] = v
		}
		scalarRequire(t, errorOK("NoValue", Ln(s, a, make([]T, 8))), "null boundary")
	}
}

func TestExpLnPowfIdentities(t *testing.T) {
	elementIdentities[float64](t)
	elementIdentities[float32](t)
}

func TestExpLnPowfArgumentOrderAndOutputTail(t *testing.T) {
	s := must(SignatureStandard(1))
	for _, row := range []struct {
		a    []float64
		p    float64
		name string
	}{{[]float64{1}, math.NaN(), "a"}, {[]float64{0, 0}, math.NaN(), "p"}, {[]float64{0, 0}, 1, "out"}} {
		scalarRequire(t, errorOK("InvalidInput:"+row.name, Powf(s, row.a, row.p, nil)), row)
	}
	for name, f := range elementFunctions[float64]() {
		scalarRequire(t, errorOK("InvalidInput:a", f(s, []float64{math.NaN(), 0}, nil)), name)
		scalarRequire(t, errorOK("InvalidInput:out", f(s, []float64{0, 0}, nil)), name)
		out := []float64{0, 0, 7}
		scalarRequire(t, f(s, []float64{1, 0}, out) == nil && math.Float64bits(out[2]) == math.Float64bits(7), name)
	}
	out := []float64{0, 0, 7}
	scalarRequire(t, Powf(s, []float64{1, 0}, 2, out) == nil && math.Float64bits(out[2]) == math.Float64bits(7), "powf tail")
}

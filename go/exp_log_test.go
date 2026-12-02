// Tests replay every elementary-function oracle row and validate error order.
package algebras

import (
	"math"
	"testing"
)

func elementFixtures[T float32 | float64](t *testing.T, file string) {
	fs := map[string]func(*Signature, []T, []T) error{"exp": Exp[T], "ln": Ln[T], "sin": Sin[T], "cos": Cos[T], "sinh": Sinh[T], "cosh": Cosh[T]}
	for _, name := range []string{"exp", "ln", "powf"} {
		replayFloat(t, name, func(s *Signature, a [][]T) ([]T, error) {
			if name != "powf" {
				return unary(s, a[0], s.Dim(), fs[name])
			}
			out := make([]T, s.Dim())
			e := Powf(s, a[0], a[1][0], out)
			return out, e
		})
	}
	for _, name := range []string{"sin", "cos", "sinh", "cosh"} {
		replay(t, "../data/"+file, name, eps[T](), floatArgs[T], func(s *Signature, a [][]T) ([]T, error) {
			return unary(s, a[0], s.Dim(), fs[name])
		}, checkValues[T])
	}
	s := must(SignatureStandard(1))
	for _, f := range fs {
		scalarRequire(t, errorOK("InvalidInput:a", f(s, []T{T(math.NaN()), 0}, nil)), "a before out")
		scalarRequire(t, errorOK("InvalidInput:out", f(s, []T{1, 0}, nil)), "out")
		out := []T{0, 0, 7}
		scalarRequire(t, f(s, []T{1, 0}, out) == nil && closeValue(out[2], T(7), 0), "tail")
	}
	for i, name := range []string{"a", "p", "out"} {
		a, p := []T{1}, T(math.NaN())
		if i > 0 {
			a = []T{1, 0}
		}
		if i > 1 {
			p = 1
		}
		scalarRequire(t, errorOK("InvalidInput:"+name, Powf(s, a, p, nil)), name)
	}
}

func TestExpLnPowfSinCosSinhCoshFixtures(t *testing.T) {
	elementFixtures[float64](t, "element_trig.tsv")
	elementFixtures[float32](t, "element_trig_f32.tsv")
}

// Tests replay every elementary-function oracle row and validate error order.
package algebras

import (
	"testing"

	"github.com/ricemath/ricemath-algebras-rust/go/internal/fixture"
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
	table := must(fixture.Read("../tests/data/" + file))
	for _, row := range table.Rows {
		s, a := sig(row[2]), floatArgs[T](row[3])[0]
		n := s.Dim()
		if row[1] == "out" {
			n = 1
		}
		y, e := unary(s, a, n, fs[row[0]])
		if row[4] != "-" {
			scalarRequire(t, errorOK(row[4], e), row)
		} else {
			scalarRequire(t, e == nil && checkValues(y, func(name string) string { return row[table.Col(name)] }, eps[T](), &report{}), row)
		}
	}
	scalarRequire(t, len(table.Rows) == 37, "trig rows")
	t.Logf("%s: %d rows", file, len(table.Rows))
}

func TestExpLnPowfSinCosSinhCoshFixtures(t *testing.T) {
	elementFixtures[float64](t, "element_trig.tsv")
	elementFixtures[float32](t, "element_trig_f32.tsv")
}

package algebras

import (
	"errors"
	"fmt"
	"math"
	"math/big"
	"reflect"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-algebras-rust/go/internal/fixture"
)

// Parsing helpers panic on malformed fields, matching the Rust harness.
func num(s string) float64 {
	v, e := strconv.ParseFloat(s, 64)
	if e != nil {
		panic(e)
	}
	return v
}

func nums(s string) []float64 {
	if s == "-" {
		return nil
	}
	v := []float64{}
	for _, p := range strings.Split(s, ";") {
		v = append(v, num(p))
	}
	return v
}

func exact(s string) []*big.Int {
	if s == "-" {
		return nil
	}
	v := []*big.Int{}
	for _, p := range strings.Split(s, ";") {
		n, ok := new(big.Int).SetString(p, 10)
		if !ok {
			panic(p)
		}
		v = append(v, n)
	}
	return v
}

func sig(s string) *Signature {
	if s == "-" {
		s = "0:"
	}
	_, gs, ok := strings.Cut(s, ":")
	if !ok {
		panic(s)
	}
	g := []int8{}
	if gs != "" {
		for _, p := range strings.Split(gs, ",") {
			v, e := strconv.ParseInt(p, 10, 8)
			if e != nil {
				panic(e)
			}
			g = append(g, int8(v))
		}
	}
	v, e := NewSignature(g)
	if e != nil {
		panic(e)
	}
	return v
}

func intArgs(s string) [][]int64 {
	if s == "-" {
		return nil
	}
	a := [][]int64{}
	for _, p := range strings.Split(s, "|") {
		v := []int64{}
		for _, n := range exact(p) {
			if !n.IsInt64() {
				panic(n)
			}
			v = append(v, n.Int64())
		}
		a = append(a, v)
	}
	return a
}

func floatArgs[T float32 | float64](s string) [][]T {
	if s == "-" {
		return nil
	}
	a := [][]T{}
	for _, p := range strings.Split(s, "|") {
		v := []T{}
		for _, n := range nums(p) {
			v = append(v, T(n))
		}
		a = append(a, v)
	}
	return a
}
func within(err, bound float64) bool    { return err <= bound }
func eps[T float32 | float64]() float64 { return float64((FloatArithmetic[T]{}).Epsilon()) }
func arr[T any](v []T, n int) []T {
	if len(v) != n {
		panic("wrong array length")
	}
	return append([]T{}, v...)
}

func wide(v []int64) []*big.Int {
	a := make([]*big.Int, 0, len(v))
	for _, n := range v {
		a = append(a, big.NewInt(n))
	}
	return a
}

func flag(b bool) []*big.Int {
	if b {
		return small(1)
	}
	return small(0)
}
func small(v int8) []*big.Int { return wide([]int64{int64(v)}) }
func unary[T any](s *Signature, a []T, n int, f func(*Signature, []T, []T) error) ([]T, error) {
	out := make([]T, n)
	return out, f(s, a, out)
}

func binary[T any](s *Signature, a, b []T, f func(*Signature, []T, []T, []T) error) ([]T, error) {
	out := make([]T, s.Dim())
	return out, f(s, a, b, out)
}

func ternary[T any](s *Signature, a, b, c []T, f func(*Signature, []T, []T, []T, []T) error) ([]T, error) {
	out := make([]T, s.Dim())
	return out, f(s, a, b, c, out)
}

func errorOK(want string, e error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var v *InvalidInputError
		return errors.As(e, &v) && v.Name == name
	}
	return errors.Is(e, ErrNoValue)
}

func boundOf(scales []float64, i int, k, epsilon float64) float64 {
	if len(scales) == 0 {
		return 0
	}
	if i >= len(scales) {
		i = 0
	}
	return k * epsilon * scales[i]
}

func closeValue[T float32 | float64](a, b T, k float64) bool {
	return within(math.Abs(float64(a)-float64(b)), k*eps[T]()*math.Max(1, math.Abs(float64(b))))
}

type (
	report struct {
		Rows, ErrorRows, XRows int
		Worst                  float64
	}
	// A minimal reporter lets guard tests inspect the single aggregated failure.
	replayReporter interface {
		Errorf(string, ...any)
		Logf(string, ...any)
	}
)

func finish(t replayReporter, failures []string) {
	if len(failures) > 0 {
		t.Errorf("failed rows: %s", strings.Join(failures, "\n"))
	}
}

func replay[T any](t replayReporter, file, function string, args func(string) [][]T, f func(*Signature, [][]T) ([]T, error), check func([]T, string, []string, *fixture.Table, *report) bool) report {
	table, e := fixture.Read("../tests/fixtures/" + file)
	if e != nil {
		panic(e)
	}
	r := report{}
	failures := []string{}
	for _, row := range table.Rows {
		col := func(n string) string { return row[table.Col(n)] }
		if col("function") != function {
			continue
		}
		r.Rows++
		got, e := f(sig(col("sig")), args(col("args")))
		ok := true
		if col("error") != "-" {
			r.ErrorRows++
			ok = errorOK(col("error"), e)
		} else {
			ok = e == nil && check(got, "o", row, table, &r)
			if col("x") != "-" && e == nil {
				r.XRows++
				ok = check(got, "x", row, table, &r) && ok
			}
		}
		if !ok {
			failures = append(failures, fmt.Sprintf("%s %s case=%s sig=%s: got %v error %v expected %s O=%s X=%s", file, function, col("case"), col("sig"), got, e, col("error"), col("o"), col("x")))
		}
	}
	if r.Rows == 0 {
		failures = append(failures, "no rows of "+function)
	}
	finish(t, failures)
	t.Logf("%s %s: %+v", file, function, r)
	return r
}

func replayExact(t replayReporter, name string, f func(*Signature, [][]int64) ([]int64, error)) report {
	return replay(t, "exact.tsv", name, intArgs, f, func(y []int64, route string, row []string, table *fixture.Table, _ *report) bool {
		return reflect.DeepEqual(wide(y), exact(row[table.Col(route)]))
	})
}

func replayFloat[T float32 | float64](t replayReporter, name string, f func(*Signature, [][]T) ([]T, error)) report {
	file := "values.tsv"
	if eps[T]() > 1e-10 {
		file = "values_f32.tsv"
	}
	return replay(t, file, name, floatArgs[T], f, func(y []T, route string, row []string, table *fixture.Table, r *report) bool {
		col := func(n string) string { return row[table.Col(n)] }
		o, x, scales := nums(col("o")), nums(col(route)), nums(col("scale"))
		k := num(col("k"))
		ok := true
		if len(y) != len(o) {
			return false
		}
		for i, v := range y {
			bound := boundOf(scales, i, k, eps[T]())
			err := math.Abs(float64(v) - o[i])
			if route == "o" {
				if units := err / (bound / k); units > r.Worst {
					r.Worst = units
				}
			} else if i < len(x) {
				err = math.Abs(float64(v) - x[i])
				bound += math.Abs(x[i] - o[i])
			} else {
				continue
			}
			ok = within(err, bound) && ok
		}
		return ok
	})
}

type replayCapture struct{ failures []string }

func (c *replayCapture) Errorf(s string, a ...any) {
	c.failures = append(c.failures, fmt.Sprintf(s, a...))
}
func (*replayCapture) Logf(string, ...any) {}
func TestReplayGuardsAndHelpers(t *testing.T) {
	c := &replayCapture{}
	replayFloat(c, "norm", func(s *Signature, a [][]float64) ([]float64, error) {
		v, e := Norm(s, a[0])
		return []float64{v * (1 + 1e-6)}, e
	})
	scalarRequire(t, len(c.failures) == 1 && strings.HasPrefix(c.failures[0], "failed rows"), c.failures)
	c = &replayCapture{}
	replayExact(c, "absent", cdCall[int64]("norm"))
	scalarRequire(t, len(c.failures) == 1, c)
	scalarRequire(t, within(num("1.5"), 2) && !within(math.NaN(), 1) && eps[float32]() > eps[float64](), "bounds")
	scalarRequire(t, math.IsNaN(num("nan")) && math.IsInf(num("inf"), 1) && closeValue(1.0, 1.0, 0), "floats")
	scalarRequire(t, len(nums("-"))+len(exact("-"))+len(intArgs("-"))+len(floatArgs[float32]("-")) == 0, "absent")
	scalarRequire(t, reflect.DeepEqual(arr([]int{1, 2}, 2), []int{1, 2}) && reflect.DeepEqual(flag(true), small(1)) && reflect.DeepEqual(flag(false), small(0)), "conversion")
	s := sig("2:-1,-1")
	a := []int64{0, 1, 0, 0}
	b := []int64{0, 0, 1, 0}
	p, e := ternary(s, a, b, a, func(s *Signature, a, b, _, out []int64) error { return Mul(s, a, b, out) })
	scalarRequire(t, e == nil && reflect.DeepEqual(p, []int64{0, 0, 0, 1}), p)
	scalarRequire(t, within(boundOf([]float64{2}, 3, 4, .5)-4, 0) && sig("-").Dim() == 1, "fallbacks")
}

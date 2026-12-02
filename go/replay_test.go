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
func must[T any](v T, e error) T {
	if e != nil {
		panic(e)
	}
	return v
}

func mapped[A, B any](v []A, f func(A) B) []B {
	out := make([]B, len(v))
	for i, x := range v {
		out[i] = f(x)
	}
	return out
}

func fields(s, sep string) []string {
	if s == "-" {
		return nil
	}
	return strings.Split(s, sep)
}
func num(s string) float64    { return must(strconv.ParseFloat(s, 64)) }
func nums(s string) []float64 { return must(fixture.Floats(s, ";")) }
func exact(s string) []*big.Int {
	return mapped(fields(s, ";"), func(p string) *big.Int {
		n, ok := new(big.Int).SetString(p, 10)
		if !ok {
			panic(p)
		}
		return n
	})
}

func sig(s string) *Signature {
	if s == "-" {
		s = "0:"
	}
	_, gs, ok := strings.Cut(s, ":")
	if !ok {
		panic(s)
	}
	if gs == "" {
		return &Signature{}
	}
	return must(NewSignature(mapped(fields(gs, ","), func(p string) int8 {
		return int8(must(strconv.ParseInt(p, 10, 8)))
	})))
}

func intArgs(s string) [][]int64 {
	return mapped(fields(s, "|"), func(p string) []int64 {
		return mapped(fields(p, ";"), func(n string) int64 { return must(strconv.ParseInt(n, 10, 64)) })
	})
}

func floatArgs[T float32 | float64](s string) [][]T {
	return mapped(fields(s, "|"), func(p string) []T { return mapped(nums(p), func(v float64) T { return T(v) }) })
}
func within(err, bound float64) bool    { return err <= bound }
func eps[T float32 | float64]() float64 { return float64((FloatArithmetic[T]{}).Epsilon()) }
func arr[T any](v []T, n int) []T {
	if len(v) != n {
		panic("wrong array length")
	}
	return append([]T{}, v...)
}

func wide(v []int64) []*big.Int { return mapped(v, big.NewInt) }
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

func replay[T any](t replayReporter, file, function string, args func(string) [][]T, f func(*Signature, [][]T) ([]T, error), check func([]T, func(string) string, *report) bool) report {
	table := must(fixture.Read("../tests/fixtures/" + file))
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
			ok = e == nil && check(got, col, &r)
			if col("x") != "-" && e == nil {
				r.XRows++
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
	return replay(t, "exact.tsv", name, intArgs, f, func(y []int64, col func(string) string, _ *report) bool {
		return reflect.DeepEqual(wide(y), exact(col("o"))) && (col("x") == "-" || reflect.DeepEqual(wide(y), exact(col("x"))))
	})
}

func replayFloat[T float32 | float64](t replayReporter, name string, f func(*Signature, [][]T) ([]T, error)) report {
	file := "values.tsv"
	if eps[T]() > 1e-10 {
		file = "values_f32.tsv"
	}
	return replay(t, file, name, floatArgs[T], f, func(y []T, col func(string) string, r *report) bool {
		o, x, scales, k := nums(col("o")), nums(col("x")), nums(col("scale")), num(col("k"))
		ok := len(y) == len(o)
		for i, v := range y {
			if i >= len(o) {
				return false
			}
			bound, err := boundOf(scales, i, k, eps[T]()), math.Abs(float64(v)-o[i])
			if units := err / (bound / k); units > r.Worst {
				r.Worst = units
			}
			ok = within(err, bound) && ok
			if i < len(x) {
				ok = within(math.Abs(float64(v)-x[i]), bound+math.Abs(x[i]-o[i])) && ok
			}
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
}

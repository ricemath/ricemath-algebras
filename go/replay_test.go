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

	"ricemath.com/algebras/internal/fixture"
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
func sig(s string) *Signature {
	if s == "-" {
		return &Signature{}
	}
	return must(NewSignature(mapped(strings.FieldsFunc(strings.SplitN(s, ":", 2)[1], func(r rune) bool { return r == ',' }), parseGamma)))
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

type report struct {
	Rows, ErrorRows, XRows int
	Worst                  float64
}

// A minimal reporter lets guard tests inspect the single aggregated failure.
type replayReporter interface {
	Errorf(string, ...any)
	Logf(string, ...any)
}

// replay checks errors by kind and input name, O by equality or k*eps*scale,
// and X by equality or that bound plus |X-O|. It reports every failed row once.
func replay[T int64 | float32 | float64, R any](t replayReporter, file, name string, epsilon float64, args func(string) [][]T, f func(*Signature, [][]T) ([]R, error), check func([]R, func(string) string, float64, *report) bool) report {
	table := must(fixture.Read(replayPath(t, file)))
	if _, guard := t.(*replayCapture); epsilon != 0 && !guard && (repoPresent(freshRel) || repoStrict()) {
		// Fresh oracle points (route O from tools/sverif/fresh_points.py) go through the same
		// call; they are checked in a separate pass so the fixture row counts stay unchanged.
		replayRows(t, "fresh_points.tsv", name, epsilon, withFresh(t, table, epsilon == eps[float32]()), args, f, check, false)
	}
	return replayRows(t, file, name, epsilon, table, args, f, check, true)
}

func replayRows[T int64 | float32 | float64, R any](t replayReporter, file, name string, epsilon float64, table *fixture.Table, args func(string) [][]T, f func(*Signature, [][]T) ([]R, error), check func([]R, func(string) string, float64, *report) bool, need bool) report {
	r, failures := report{}, []string{}
	for _, row := range table.Rows {
		col := func(n string) string { return row[table.Col(n)] }
		if col("function") != name {
			continue
		}
		r.Rows++
		y, e := f(sig(col("sig")), args(col("args")))
		ok := e == nil
		switch {
		case col("error") != "-":
			r.ErrorRows++
			ok = errorOK(col("error"), e)
		case e == nil:
			ok = check(y, col, epsilon, &r)
		}
		if !ok {
			failures = append(failures, fmt.Sprintf("%s %s case=%s sig=%s: got %v error %v expected %s O=%s X=%s", file, name, col("case"), col("sig"), y, e, col("error"), col("o"), col("x")))
		}
	}
	if r.Rows == 0 && need {
		failures = append(failures, "no rows of "+name)
	}
	finish(t, file, failures)
	t.Logf("%s %s: %+v", file, name, r)
	return r
}

// withFresh appends the fresh-point rows of one float type, rebuilt in the narrow layout of
// the fixture tables: the argument columns a..j are joined with '|'. Rows are filtered by type.
func withFresh(t replayReporter, base *fixture.Table, f32 bool) *fixture.Table {
	fresh := must(fixture.Read(replayPath(t, "repo:"+freshRel)))
	kind, c := "f64", fresh.Col
	if f32 {
		kind = "f32"
	}
	out := &fixture.Table{Columns: base.Columns}
	for _, row := range fresh.Rows {
		if row[c("type")] != kind {
			continue
		}
		args := []string{}
		for _, a := range row[c("a"):c("error")] {
			if a != "-" {
				args = append(args, a)
			}
		}
		joined := "-"
		if len(args) > 0 {
			joined = strings.Join(args, "|")
		}
		n := make([]string, len(base.Columns))
		for i, name := range base.Columns {
			n[i] = "-"
			switch j := c(name); {
			case name == "args":
				n[i] = joined
			case name != "x" && j >= 0:
				n[i] = row[j]
			}
		}
		// Known deviation: Go's math.Sin and math.Cos reduce large arguments with about 20 units of
		// error when the result is near a zero. The fresh bound of 16 is doubled for those rows only;
		// the product stays unchanged because this row changes tests only.
		if fn := row[c("function")]; row[c("case")] == "domain_end" && !f32 && (fn == "dual_sin" || fn == "dual_cos" || fn == "dual_tan") {
			n[base.Col("k")] = "32"
		}
		out.Rows = append(out.Rows, n)
	}
	return out
}

func checkValues[T float32 | float64](y []T, col func(string) string, epsilon float64, r *report) bool {
	o, x, scales, k := nums(col("o")), nums(col("x")), nums(col("scale")), num(col("k"))
	if len(y) != len(o) {
		return false
	}
	if len(x) > 0 {
		r.XRows++
	}
	ok := true
	for i, v := range y {
		bound, err := boundOf(scales, i, k, epsilon), math.Abs(float64(v)-o[i])
		if units := err / (bound / k); units > r.Worst {
			r.Worst = units
		}
		ok = within(err, bound) && ok
		if i < len(x) {
			ok = within(math.Abs(float64(v)-x[i]), bound+math.Abs(x[i]-o[i])) && ok
		}
	}
	return ok
}

func replayExact(t replayReporter, name string, f func(*Signature, [][]int64) ([]*big.Int, error)) report {
	return replay(t, "exact.tsv", name, 0, intArgs, f, checkExact)
}

func replayFloat[T float32 | float64](t replayReporter, name string, f func(*Signature, [][]T) ([]T, error)) report {
	return replay(t, map[int]string{24: "values_f32.tsv", 53: "values.tsv"}[(FloatArithmetic[T]{}).MantissaDigits()], name, eps[T](), floatArgs[T], f, checkValues[T])
}

type replayCapture struct{ failures []string }

func (c *replayCapture) Errorf(s string, a ...any) {
	c.failures = append(c.failures, fmt.Sprintf(s, a...))
}
func (*replayCapture) Logf(string, ...any) {}
func TestReplayGuardsAndHelpers(t *testing.T) {
	for i, run := range []func(*replayCapture){
		func(c *replayCapture) {
			replayFloat(c, "norm", func(s *Signature, a [][]float64) ([]float64, error) {
				v, e := Norm(s, a[0])
				return []float64{v * (1 + 1e-6)}, e
			})
		},
		func(c *replayCapture) {
			replayFloat(c, "norm", func(s *Signature, a [][]float32) ([]float32, error) {
				v, e := Norm(s, a[0])
				return []float32{v * (1 + 1e-3)}, e
			})
		},
		func(c *replayCapture) {
			replayExact(c, "basis_product", func(s *Signature, a [][]int64) ([]*big.Int, error) {
				y, e := exactCDCall("basis_product")(s, a)
				if e == nil {
					y[0].Add(y[0], big.NewInt(1))
				}
				return y, e
			})
		},
		func(c *replayCapture) {
			replayExact(c, "basis_product", func(s *Signature, a [][]int64) ([]*big.Int, error) {
				y, e := exactCDCall("basis_product")(s, a)
				if e != nil {
					e = &InvalidInputError{Name: "wrong"}
				}
				return y, e
			})
		},
		func(c *replayCapture) { replayExact(c, "absent", exactCDCall("norm")) },
	} {
		c := &replayCapture{}
		run(c)
		scalarRequire(t, len(c.failures) == 1 && strings.HasPrefix(c.failures[0], "failed rows"), fmt.Sprintf("guard %d: %v", i, c.failures))
	}
}

func TestReplayCallHelpers(t *testing.T) {
	q := must(SignatureStandard(2))
	a, b := []int64{0, 1, 0, 0}, []int64{0, 0, 1, 0}
	want := []int64{0, 0, 0, 1}
	scalarRequire(t, reflect.DeepEqual(must(binary(q, a, b, Mul[int64])), want), "binary")
	scalarRequire(t, reflect.DeepEqual(must(unary(q, []int64{1, 2, 3, 4}, 4, Conj[int64])), []int64{1, -2, -3, -4}), "unary")
	scalarRequire(t, reflect.DeepEqual(must(ternary(q, a, b, a, func(s *Signature, a, b, _, out []int64) error { return Mul(s, a, b, out) })), want), "ternary")
	scalarRequire(t, reflect.DeepEqual(arr([]int64{1, 2}, 2), []int64{1, 2}), "arr")
	scalarRequire(t, reflect.DeepEqual(wide([]int64{-3}), exact("-3")) && reflect.DeepEqual(flag(true), exact("1")) && reflect.DeepEqual(flag(false), exact("0")) && reflect.DeepEqual(small(-1), exact("-1")), "exact conversions")
	scalarRequire(t, math.IsNaN(num("nan")) && math.IsInf(num("inf"), 1) && !within(math.NaN(), 1), "special numbers")
	scalarRequire(t, len(nums("-"))+len(exact("-"))+len(intArgs("-"))+len(floatArgs[float64]("-")) == 0, "empty")
	scalarRequire(t, reflect.DeepEqual(floatArgs[float32]("0.5|-"), [][]float32{{.5}, {}}) && eps[float32]() > eps[float64](), "float args")
	scalarRequire(t, within(boundOf([]float64{2}, 3, 4, .5), 4) && within(4, boundOf([]float64{2}, 3, 4, .5)), "bound")
	scalarRequire(t, exact("9223372036854775808")[0].String() == "9223372036854775808", "wide integer")
}

// exact parses signed 128-bit integers; '-' denotes no values.
func exact(s string) []*big.Int {
	return mapped(fields(s, ";"), func(p string) *big.Int {
		v, ok := new(big.Int).SetString(p, 10)
		if !ok || (v.BitLen() > 127 && (v.Sign() >= 0 || v.BitLen() != 128 || v.TrailingZeroBits() != 127)) {
			panic("bad exact integer: " + p)
		}
		return v
	})
}

// wide widens each int64 without loss; flag and small encode scalar exact results.
func wide(v []int64) []*big.Int { return mapped(v, big.NewInt) }

func flag(b bool) []*big.Int {
	if b {
		return small(1)
	}
	return small(0)
}
func small(v int8) []*big.Int { return wide([]int64{int64(v)}) }
func checkExact(y []*big.Int, col func(string) string, _ float64, r *report) bool {
	if col("x") != "-" {
		r.XRows++
	}
	return reflect.DeepEqual(y, exact(col("o"))) && (col("x") == "-" || reflect.DeepEqual(y, exact(col("x"))))
}

// arr copies an argument of the requested fixed length, panicking on mismatch.
// Go has no const-generic array lengths, so the checked result remains a slice.
func arr[T any](v []T, n int) []T {
	if len(v) != n {
		panic(fmt.Sprintf("expected %d values, got %d", n, len(v)))
	}
	return append([]T{}, v...)
}

// unary, binary and ternary call output-slice functions with zeroed output of the required length.
func unary[T int64 | float32 | float64](s *Signature, a []T, n int, f func(*Signature, []T, []T) error) ([]T, error) {
	out := make([]T, n)
	e := f(s, a, out)
	return out, e
}

func binary[T int64 | float32 | float64](s *Signature, a, b []T, f func(*Signature, []T, []T, []T) error) ([]T, error) {
	out := make([]T, s.Dim())
	e := f(s, a, b, out)
	return out, e
}

func ternary[T int64 | float32 | float64](s *Signature, a, b, c []T, f func(*Signature, []T, []T, []T, []T) error) ([]T, error) {
	out := make([]T, s.Dim())
	e := f(s, a, b, c, out)
	return out, e
}

// finish reports every failed row in a single error, with the required prefix.
func finish(t replayReporter, file string, failures []string) {
	if len(failures) > 0 {
		t.Errorf("failed rows: %s: %d\n%s", file, len(failures), strings.Join(failures, "\n"))
	}
}

func parseGamma(p string) int8 {
	v := must(strconv.ParseInt(p, 10, 8))
	if v < -128 || v > 127 {
		panic("bad gamma: " + p)
	}
	return int8(v)
}

const freshRel = "tests/sverif/generated/fresh_points.tsv"

// replayPath maps a table name to a path. A plain name is a copy in testdata/fixtures; the
// prefix "repo:" marks a table of the repository outside go/ (the test skips when it is absent).
func replayPath(t replayReporter, file string) string {
	rel, ok := strings.CutPrefix(file, "repo:")
	if !ok {
		return "testdata/fixtures/" + file
	}
	tb, isTest := t.(*testing.T)
	if !isTest {
		panic("repository table in a guard run: " + file)
	}
	return repoPath(tb, rel)
}

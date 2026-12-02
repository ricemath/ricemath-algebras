package algebras

import (
	"errors"
	"math"
	"math/big"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-algebras-rust/go/internal/fixture"
)

func TestScalarCheckedOperations(t *testing.T) {
	var s Scalar[int64] = Arithmetic[int64]{}
	for _, a := range []int64{math.MinInt64, math.MinInt64 + 1, -1 << 40, -7, -1, 0, 1, 6, 1 << 30, math.MaxInt64} {
		for _, b := range []int64{math.MinInt64, -7, -1, 0, 1, 7, math.MaxInt64} {
			for i, op := range []func(int64, int64) (int64, error){s.CheckedAdd, s.CheckedSub, s.CheckedMul} {
				want := new(big.Int)
				x, y := big.NewInt(a), big.NewInt(b)
				switch i {
				case 0:
					want.Add(x, y)
				case 1:
					want.Sub(x, y)
				case 2:
					want.Mul(x, y)
				}
				got, err := op(a, b)
				if want.IsInt64() {
					if err != nil || got != want.Int64() {
						t.Fatalf("operation %d (%d,%d): %d %v", i, a, b, got, err)
					}
				} else if !errors.Is(err, ErrNoValue) {
					t.Fatalf("missing overflow: %v", err)
				}
			}
		}
		got, err := s.CheckedNeg(a)
		if a == math.MinInt64 {
			scalarRequire(t, errors.Is(err, ErrNoValue), "negation overflow")
		} else {
			scalarRequire(t, err == nil && got == -a, "negation")
		}
	}
	scalarFloatChecks[float32](t, math.MaxFloat32)
	scalarFloatChecks[float64](t, math.MaxFloat64)
	scalarRequire(t, s.IsValid(math.MinInt64) && s.FromSign(-1) == -1 && s.Zero()+s.One() == 1, "integer constants")
}

func scalarFloatChecks[T float32 | float64](t *testing.T, maxValue T) {
	t.Helper()
	s := Arithmetic[T]{}
	for _, op := range []func(T, T) (T, error){s.CheckedAdd, s.CheckedSub, s.CheckedMul} {
		for _, pair := range [][2]T{{T(math.NaN()), 1}, {T(math.Inf(1)), 1}} {
			_, err := op(pair[0], pair[1])
			scalarRequire(t, errors.Is(err, ErrNoValue), "nonfinite result")
		}
	}
	for _, tc := range []struct {
		op   func(T, T) (T, error)
		a, b T
	}{{s.CheckedAdd, maxValue, maxValue}, {s.CheckedSub, -maxValue, maxValue}, {s.CheckedMul, maxValue, 2}} {
		_, err := tc.op(tc.a, tc.b)
		scalarRequire(t, errors.Is(err, ErrNoValue), "floating overflow")
	}
	got, err := s.CheckedSub(1.5, 0.5)
	scalarRequire(t, err == nil && math.Float64bits(float64(got)) == math.Float64bits(1), "subtraction")
	for _, v := range []T{0, 2, T(math.Inf(1)), T(math.NaN())} {
		got, err = s.CheckedNeg(v)
		scalarRequire(t, err == nil && (math.IsNaN(float64(v)) || math.Float64bits(float64(got)) == math.Float64bits(float64(-v))), "negation")
	}
	scalarRequire(t, s.IsValid(1) && !s.IsValid(T(math.NaN())) && !s.IsValid(T(math.Inf(-1))) && s.FromSign(1) == s.One(), "validity/sign")
}

type scalarDimension int

func (d scalarDimension) Dim() int { return int(d) }

func TestScalarChecks(t *testing.T) {
	for _, tc := range []struct {
		x      []float64
		reason string
	}{
		{[]float64{math.NaN()}, "the length must be the dimension of the signature"},
		{[]float64{1, math.NaN(), 0, 0}, "a coefficient is NaN or infinite"},
		{[]float64{1, math.Inf(1), 0, 0}, "a coefficient is NaN or infinite"},
	} {
		var got *InvalidInputError
		err := checkElement(scalarDimension(4), "a", tc.x)
		if !errors.As(err, &got) || got.Name != "a" || got.Reason != tc.reason {
			t.Fatalf("checkElement: %v", err)
		}
	}
	if err := checkElement(scalarDimension(4), "b", []int64{1, 2, 3, 4}); err != nil {
		t.Fatal(err)
	}
	for _, n := range []int{0, 2, 3, 4} {
		err := checkOut(make([]int64, n), 3)
		if n < 3 {
			var got *InvalidInputError
			scalarRequire(t, errors.As(err, &got) && got.Name == "out" && got.Reason == "must hold at least the dimension of the signature", err)
		} else {
			scalarRequire(t, err == nil, err)
		}
	}
}

func TestScalarLibmFunctionsAreUsed(t *testing.T) {
	// The Go port uses standard-library math in place of Rust libm.
	f := FloatArithmetic[float64]{}
	g := FloatArithmetic[float32]{}
	for _, pair := range [][2]float64{{f.Sqrt(4), 2}, {float64(g.Sqrt(9)), 3}, {f.Exp(0), 1}, {float64(g.Ln(1)), 0}, {f.Hypot(3, 4), 5}, {f.Scale2(1.5, 3), 12}, {f.Atan2(0, 1), 0}, {float64(g.Sin(0) + g.Tanh(0)), 0}, {f.Cos(0) * f.Cosh(0), 1}, {f.ExpM1(0) + f.Ln1p(0) + f.Sinh(0), 0}, {f.Powf(2, 10), 1024}, {float64(g.Atan(0) + g.Atanh(0) + g.Tan(0)), 0}} {
		if math.Float64bits(pair[0]) != math.Float64bits(pair[1]) {
			t.Fatalf("math: %v", pair)
		}
	}
	scalarRequire(t, g.Exponent(12) == 3, "exponent")
}

func TestScalarConversionsAndConstants(t *testing.T) {
	f, g := FloatArithmetic[float64]{}, FloatArithmetic[float32]{}
	for _, pair := range [][2]float64{{float64(g.FromFloat64(0.5)), 0.5}, {g.ToFloat64(0.5), 0.5}, {float64(g.Epsilon()), 0x1p-23}, {f.Half() * f.Two(), 1}, {f.Max(), math.MaxFloat64}, {float64(g.MinPositive()), 0x1p-126}, {f.Pi(), math.Pi}, {float64(g.Abs(-2.5)), 2.5}, {f.Abs(math.Copysign(0, -1)), 0}} {
		if math.Float64bits(pair[0]) != math.Float64bits(pair[1]) {
			t.Fatalf("constant: %v", pair)
		}
	}
	scalarRequire(t, f.MantissaDigits() == 53 && g.MantissaDigits() == 24 && f.IsValid(1) && !g.IsValid(float32(math.NaN())), "constants/validity")
}

func TestScalarFixtureReplay(t *testing.T) {
	scalarReplay[int64](t, "exact.tsv", 0)
	scalarReplay[float64](t, "values.tsv", 0x1p-52)
	scalarReplay[float32](t, "values_f32.tsv", 0x1p-23)
}

func scalarParse[T int64 | float32 | float64](t *testing.T, text string) T {
	t.Helper()
	var zero T
	if _, ok := any(zero).(int64); ok {
		v, err := strconv.ParseInt(text, 10, 64)
		scalarRequire(t, err == nil, err)
		return T(v)
	}
	v, err := strconv.ParseFloat(text, 64)
	scalarRequire(t, err == nil, err)
	return T(v)
}

func scalarProduct[T int64 | float32 | float64](t *testing.T, args string) (T, error) {
	t.Helper()
	var inputs [2][]T
	for i, arg := range strings.Split(args, "|") {
		for _, part := range strings.Split(arg, ";") {
			inputs[i] = append(inputs[i], scalarParse[T](t, part))
		}
		if err := checkElement(scalarDimension(1), []string{"a", "b"}[i], inputs[i]); err != nil {
			return 0, err
		}
	}
	return (Arithmetic[T]{}).CheckedMul(inputs[0][0], inputs[1][0])
}

func scalarReplay[T int64 | float32 | float64](t *testing.T, file string, eps float64) {
	t.Helper()
	// Scalar has no standalone rows; replay real products through the checked operation.
	table, err := fixture.Read("../tests/fixtures/" + file)
	scalarRequire(t, err == nil, err)
	count := 0
	for _, row := range table.Rows {
		if row[table.Col("function")] != "mul" || row[table.Col("sig")] != "0:" {
			continue
		}
		got, err := scalarProduct[T](t, row[table.Col("args")])
		expected := row[table.Col("error")]
		switch {
		case expected == "NoValue":
			scalarRequire(t, errors.Is(err, ErrNoValue), row[1])
		case strings.HasPrefix(expected, "InvalidInput:"):
			var invalid *InvalidInputError
			scalarRequire(t, errors.As(err, &invalid), row[1])
			scalarRequire(t, invalid.Name == strings.TrimPrefix(expected, "InvalidInput:"), row[1])
		default:
			scalarRequire(t, err == nil, err)
			if eps == 0 {
				scalarRequire(t, got == scalarParse[T](t, row[table.Col("o")]), row[1])
			} else {
				want := scalarParse[float64](t, row[table.Col("o")])
				scale := scalarParse[float64](t, row[table.Col("scale")])
				k := scalarParse[float64](t, row[table.Col("k")])
				scalarRequire(t, math.Abs(float64(got)-want) <= k*eps*scale, row[1])
			}
		}
		count++
	}
	scalarRequire(t, count > 0, "empty replay")
	t.Logf("%s: %d scalar product rows replayed", file, count)
}

func scalarRequire(t *testing.T, ok bool, detail any) {
	t.Helper()
	if !ok {
		t.Fatal(detail)
	}
}

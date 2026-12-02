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
			if !errors.Is(err, ErrNoValue) {
				t.Fatal("negation overflow")
			}
		} else if err != nil || got != -a {
			t.Fatal("negation")
		}
	}
	scalarFloatChecks[float32](t, math.MaxFloat32)
	scalarFloatChecks[float64](t, math.MaxFloat64)
	if !s.IsValid(math.MinInt64) || s.FromSign(-1) != -1 || s.Zero()+s.One() != 1 {
		t.Fatal("integer constants")
	}
}

func scalarFloatChecks[T float32 | float64](t *testing.T, maxValue T) {
	t.Helper()
	s := Arithmetic[T]{}
	for _, op := range []func(T, T) (T, error){s.CheckedAdd, s.CheckedSub, s.CheckedMul} {
		for _, pair := range [][2]T{{T(math.NaN()), 1}, {T(math.Inf(1)), 1}} {
			if _, err := op(pair[0], pair[1]); !errors.Is(err, ErrNoValue) {
				t.Fatal("nonfinite result")
			}
		}
	}
	for _, tc := range []struct {
		op   func(T, T) (T, error)
		a, b T
	}{{s.CheckedAdd, maxValue, maxValue}, {s.CheckedSub, -maxValue, maxValue}, {s.CheckedMul, maxValue, 2}} {
		if _, err := tc.op(tc.a, tc.b); !errors.Is(err, ErrNoValue) {
			t.Fatal("floating overflow")
		}
	}
	got, err := s.CheckedSub(1.5, 0.5)
	if err != nil || math.Float64bits(float64(got)) != math.Float64bits(1) {
		t.Fatal("subtraction")
	}
	for _, v := range []T{0, 2, T(math.Inf(1)), T(math.NaN())} {
		got, err = s.CheckedNeg(v)
		if err != nil || (!math.IsNaN(float64(v)) && math.Float64bits(float64(got)) != math.Float64bits(float64(-v))) {
			t.Fatal("negation")
		}
	}
	if !s.IsValid(1) || s.IsValid(T(math.NaN())) || s.IsValid(T(math.Inf(-1))) || s.FromSign(1) != s.One() {
		t.Fatal("validity/sign")
	}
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
			if !errors.As(err, &got) || got.Name != "out" || got.Reason != "must hold at least the dimension of the signature" {
				t.Fatal(err)
			}
		} else if err != nil {
			t.Fatal(err)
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
	if g.Exponent(12) != 3 {
		t.Fatal("exponent")
	}
}

func TestScalarConversionsAndConstants(t *testing.T) {
	f, g := FloatArithmetic[float64]{}, FloatArithmetic[float32]{}
	for _, pair := range [][2]float64{{float64(g.FromFloat64(0.5)), 0.5}, {g.ToFloat64(0.5), 0.5}, {float64(g.Epsilon()), 0x1p-23}, {f.Half() * f.Two(), 1}, {f.Max(), math.MaxFloat64}, {float64(g.MinPositive()), 0x1p-126}, {f.Pi(), math.Pi}, {float64(g.Abs(-2.5)), 2.5}, {f.Abs(math.Copysign(0, -1)), 0}} {
		if math.Float64bits(pair[0]) != math.Float64bits(pair[1]) {
			t.Fatalf("constant: %v", pair)
		}
	}
	if f.MantissaDigits() != 53 || g.MantissaDigits() != 24 || !f.IsValid(1) || g.IsValid(float32(math.NaN())) {
		t.Fatal("constants/validity")
	}
}

func TestScalarFixtureReplay(t *testing.T) {
	// Scalar has no standalone fixture rows; real multiplication exercises its checked product.
	for _, file := range []string{"exact.tsv", "values.tsv", "values_f32.tsv"} {
		table, err := fixture.Read("../tests/fixtures/" + file)
		if err != nil {
			t.Fatal(err)
		}
		count := 0
		for _, row := range table.Rows {
			if row[table.Col("function")] != "mul" || row[table.Col("sig")] != "0:" {
				continue
			}
			args := strings.Split(row[table.Col("args")], "|")
			expected := row[table.Col("o")]
			var got string
			if file == "exact.tsv" {
				a, e := strconv.ParseInt(args[0], 10, 64)
				if e != nil {
					t.Fatal(e)
				}
				b, e := strconv.ParseInt(args[1], 10, 64)
				if e != nil {
					t.Fatal(e)
				}
				value, e := (Arithmetic[int64]{}).CheckedMul(a, b)
				err = e
				got = strconv.FormatInt(value, 10)
			} else {
				a, e := strconv.ParseFloat(args[0], 64)
				if e != nil {
					t.Fatal(e)
				}
				b, e := strconv.ParseFloat(args[1], 64)
				if e != nil {
					t.Fatal(e)
				}
				var value float64
				if file == "values_f32.tsv" {
					v, e := (Arithmetic[float32]{}).CheckedMul(float32(a), float32(b))
					value, err = float64(v), e
				} else {
					value, err = (Arithmetic[float64]{}).CheckedMul(a, b)
				}
				if expected != "-" {
					want, _, e := fixture.Float(expected)
					if e != nil {
						t.Fatal(e)
					}
					scale, _, e := fixture.Float(row[table.Col("scale")])
					if e != nil {
						t.Fatal(e)
					}
					k, _, e := fixture.Float(row[table.Col("k")])
					if e != nil {
						t.Fatal(e)
					}
					eps := 0x1p-52
					if file == "values_f32.tsv" {
						eps = 0x1p-23
					}
					if math.IsNaN(value) || math.Abs(value-want) > k*eps*scale {
						t.Fatalf("%s: %g", row[1], value)
					}
				}
				got = expected
			}
			if row[table.Col("error")] == "NoValue" {
				if !errors.Is(err, ErrNoValue) {
					t.Fatal("missing overflow")
				}
			} else if err != nil || got != expected {
				t.Fatalf("%s: got %s %v want %s", row[1], got, err, expected)
			}
			count++
		}
		if count == 0 {
			t.Fatal("empty replay")
		}
		t.Logf("%s: %d scalar product rows replayed", file, count)
	}
}

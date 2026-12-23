package algebras

import (
	"errors"
	"fmt"
	"math"
	"math/big"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/algebras/internal/fixture"
)

func parseRational(text string) *big.Rat {
	r, ok := new(big.Rat).SetString(text)
	if !ok {
		panic("bad fixture rational")
	}
	return r
}

func parseSurds(text string, d int32) []Surd {
	return mapped(strings.Split(text, ";"), func(s string) Surd {
		pair := strings.Split(s, ",")
		a, b := parseRational(pair[0]), parseRational(pair[1])
		return must(NewSurd(d, must(NewRatio(a.Num(), a.Denom())), must(NewRatio(b.Num(), b.Denom()))))
	})
}

func TestExactCoefficientFixtures(t *testing.T) {
	table := must(fixture.Read(repoPath(t, "tests/fixtures/coefficients.tsv")))
	for _, row := range table.Rows {
		var d int32
		if _, err := fmt.Sscan(row[1], &d); err != nil {
			t.Fatal(err)
		}
		if d == 0 {
			d = 2
		}
		gammas := mapped(fields(row[2], ","), parseGamma)
		signature := must(NewSignature(gammas))
		a, b := parseSurds(row[3], d), parseSurds(row[4], d)
		out := make([]Surd, len(a))
		var err error
		switch row[0] {
		case "mul":
			err = MulExact(signature, a, b, out)
		case "inverse_exact":
			err = InverseExact(signature, b, out)
		case "div_right_exact":
			err = DivRightExact(signature, a, b, out)
		case "div_left_exact":
			err = DivLeftExact(signature, a, b, out)
		default:
			t.Fatalf("unknown function %s", row[0])
		}
		if row[5] == "NoValue" {
			if !errors.Is(err, ErrNoValue) {
				t.Fatal(row, err)
			}
			continue
		}
		if err != nil {
			t.Fatal(row, err)
		}
		want := parseSurds(row[5], d)
		for i, x := range out {
			if x.String() != want[i].String() {
				t.Fatal(row, x, want[i])
			}
		}
	}
	if len(table.Rows) < 100 {
		t.Fatal("missing coefficient rows")
	}
}

func bigFraction(text string) BigRatio {
	r := parseRational(text)
	return must(NewBigRatio(r.Num().String(), r.Denom().String()))
}

func TestBigFractionFixtures(t *testing.T) {
	table := must(fixture.Read(repoPath(t, "tests/fixtures/big.tsv")))
	count := 0
	for _, row := range table.Rows {
		kind := row[0]
		if replayBigFloat(t, row) {
			count++
			continue
		}
		if kind != "add" && kind != "sub" && kind != "mul" && kind != "fadd" && kind != "fsub" && kind != "fmul" && kind != "fdiv" {
			continue
		}
		a, b := bigFraction(row[1]), bigFraction(row[2])
		var result BigRatio
		var err error
		switch kind {
		case "add", "fadd":
			result, err = a.ExactAdd(b)
		case "sub", "fsub":
			result, err = a.ExactSub(b)
		case "mul", "fmul":
			result, err = a.ExactMul(b)
		case "fdiv":
			result, err = a.ExactDiv(b)
		}
		if err != nil || result.String() != bigFraction(row[3]).String() {
			t.Fatal(row, result, err)
		}
		count++
	}
	if count < 150 {
		t.Fatal("missing big fraction rows", count)
	}
}

func sedenionFixture[T float32 | float64](t *testing.T, name string, v []int64) (int64, error) {
	t.Helper()
	floats := mapped(v, func(x int64) T { return T(x) })
	if name == "is_zero_divisor_float" {
		x, err := IsZeroDivisorFloat(floats)
		return int64(x), err
	}
	out := make([][16]T, 16)
	n, err := AnnihilatorFloat(floats, out)
	signature := sedenionSignature()
	for _, w := range out[:n] {
		product := make([]T, 16)
		if e := Mul(signature, floats, w[:], product); e != nil {
			t.Fatal(e)
		}
		for _, x := range product {
			if math.Abs(float64(x)) > 4096*eps[T]() {
				t.Fatal(name, product)
			}
		}
	}
	return int64(n), err
}

func TestSedenionFixtures(t *testing.T) {
	table := must(fixture.Read(repoPath(t, "tests/fixtures/sedenion.tsv")))
	for _, row := range table.Rows {
		name := row[0]
		if name == "zero_divisor_planes" {
			continue
		}
		v := intArgs(row[3])[0]
		var got int64
		var err error
		switch name {
		case "zero_divisor_quartic":
			got, err = ZeroDivisorQuartic(v)
		case "left_determinant":
			got, err = LeftDeterminant(v)
		case "is_zero_divisor":
			var yes bool
			yes, err = IsZeroDivisor(v)
			if yes {
				got = 1
			}
		case "annihilator":
			got, err = replayExactAnnihilator(t, v)
		case "is_zero_divisor_float", "annihilator_float":
			got, err = sedenionBothPrecisions(t, name, v)
		default:
			t.Fatal("unknown sedenion function", name)
		}
		if row[4] != "-" {
			if !errorOK(row[4], err) {
				t.Fatal(row, err)
			}
			continue
		}
		if err != nil || strconv.FormatInt(got, 10) != row[5] || row[5] != row[6] {
			t.Fatal(row, got, err)
		}
	}
	if len(table.Rows) < 50 {
		t.Fatal("missing sedenion rows")
	}
}

func replayBigFloat(t *testing.T, row []string) bool {
	t.Helper()
	kind := row[0]
	if kind == "f64_exact" {
		bits := must(strconv.ParseUint(row[1], 16, 64))
		r := must(BigRatioFromFloat64(math.Float64frombits(bits)))
		if r.String() != bigFraction(row[3]).String() {
			t.Fatal(row, r)
		}
		want := bits
		if bits == 1<<63 {
			want = 0
		}
		if math.Float64bits(r.Float64()) != want {
			t.Fatal(row, r)
		}
		return true
	}
	if kind == "f64_round" {
		want := must(strconv.ParseUint(row[3], 16, 64))
		if got := math.Float64bits(bigFraction(row[1]).Float64()); got != want {
			t.Fatal(row, got)
		}
		return true
	}
	return false
}

func sedenionBothPrecisions(t *testing.T, name string, v []int64) (int64, error) {
	t.Helper()
	got, err := sedenionFixture[float64](t, name, v)
	other, e := sedenionFixture[float32](t, name, v)
	if other != got || (e == nil) != (err == nil) {
		t.Fatal(name, other, e, got, err)
	}
	return got, err
}

func replayExactAnnihilator(t *testing.T, v []int64) (int64, error) {
	t.Helper()
	out := make([][16]int64, 16)
	n, err := Annihilator(v, out)
	if err != nil {
		return int64(n), err
	}
	for i := range out[:n] {
		w := &out[i]
		product := make([]int64, 16)
		if e := Mul(sedenionSignature(), v, w[:], product); e != nil {
			t.Fatal(e)
		}
		for _, x := range product {
			if x != 0 {
				t.Fatal(v, product)
			}
		}
	}
	return int64(n), nil
}

func TestZeroDivisorPlaneFixture(t *testing.T) {
	table := must(fixture.Read(repoPath(t, "tests/fixtures/sedenion.tsv")))
	count := 0
	for _, row := range table.Rows {
		if row[0] != "zero_divisor_planes" {
			continue
		}
		want := intArgs(row[5])[0]
		other := intArgs(row[6])[0]
		planes := ZeroDivisorPlanes()
		if len(want) != len(planes)*2 || len(other) != len(want) {
			t.Fatal(row)
		}
		for i, p := range planes {
			for j, x := range p {
				if int64(x) != want[i*2+j] || int64(x) != other[i*2+j] {
					t.Fatal(row, planes)
				}
			}
		}
		count++
	}
	if count != 1 {
		t.Fatal("plane fixture missing")
	}
}

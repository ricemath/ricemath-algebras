package algebras

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/algebras/internal/fixture"
)

func largeInts(s string) []int64 {
	r := make([]int64, 0, len(strings.Fields(s)))
	for _, f := range strings.Fields(s) {
		v, err := strconv.ParseInt(f, 10, 64)
		if err != nil {
			panic(err)
		}
		r = append(r, v)
	}
	return r
}

func largeGammas(s string) []int8 {
	v64 := largeInts(s)
	r := make([]int8, 0, len(v64))
	for _, v := range v64 {
		switch v {
		case -1:
			r = append(r, -1)
		case 1:
			r = append(r, 1)
		default:
			panic("bad gamma")
		}
	}
	return r
}

func largeEval(fn string, row []string) ([]int64, error) {
	g := largeGammas(row[3])
	var got []int64
	var gerr error
	switch fn {
	case "large_fast_multiplication_count", "large_multiplication_count":
		f := LargeFastMultiplicationCount
		if fn == "large_multiplication_count" {
			f = LargeMultiplicationCount
		}
		var c uint64
		c, gerr = f(g)
		if c > math.MaxInt64 {
			panic("count too large")
		}
		got = []int64{int64(c)}
	case "norm_large":
		var v int64
		v, gerr = NormLarge(g, largeInts(row[4]))
		got = []int64{v}
	case "conj_large":
		a := largeInts(row[4])
		got = make([]int64, len(a))
		gerr = ConjLarge(g, a, got)
	default:
		a, b := largeInts(row[4]), largeInts(row[5])
		got = make([]int64, len(a))
		work := make([]int64, LargeWorkLen(len(a)))
		switch fn {
		case "mul_large":
			gerr = MulLarge(g, a, b, got, work)
		case "mul_large_fast":
			gerr = MulLargeFast(g, a, b, got, work)
		default:
			gerr = MulLargeDirect(g, a, b, got)
		}
	}
	return got, gerr
}

func TestLargeReplaysTheReferenceFile(t *testing.T) {
	table, err := fixture.Read(repoPath(t, "tests/fixtures/large.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	for _, row := range table.Rows {
		fn, tag := row[0], strings.Join(row[:3], " ")
		want := largeInts(row[6])
		if fn == "large_work_len" {
			lv, _ := strconv.Atoi(row[1])
			if got := LargeWorkLen(1 << lv); int64(got) != want[0] {
				t.Errorf("%s: %d want %d", tag, got, want[0])
			}
			continue
		}
		got, gerr := largeEval(fn, row)
		if gerr != nil {
			t.Fatalf("%s %s: %v", fn, tag, gerr)
		}
		for i := range want {
			if got[i] != want[i] {
				t.Fatalf("%s %s: got %v want %v", fn, tag, got, want)
			}
		}
	}
}

func TestLargeFloatFastEqualsDirectWithinTolerance(t *testing.T) {
	for lv := 1; lv <= 9; lv++ {
		n := 1 << lv
		g := make([]int8, lv)
		for i := range g {
			g[i] = int8(1 - 2*((i+lv)%2))
		}
		a, b := make([]float64, n), make([]float64, n)
		for i := range a {
			a[i] = math.Sin(float64(3*i + lv))
			b[i] = math.Cos(float64(5*i + lv))
		}
		want, got := make([]float64, n), make([]float64, n)
		if err := MulLargeDirect(g, a, b, want); err != nil {
			t.Fatal(err)
		}
		if err := MulLargeFast(g, a, b, got, make([]float64, LargeWorkLen(n))); err != nil {
			t.Fatal(err)
		}
		for i := range want {
			if math.Abs(got[i]-want[i]) > 1e-12*float64(n) {
				t.Fatalf("N=%d i=%d got %g want %g", n, i, got[i], want[i])
			}
		}
	}
}

func TestLargeInvalidInput(t *testing.T) {
	a := []int64{1, 2, 3, 4}
	out := make([]int64, 4)
	err := MulLarge([]int8{-1, 0}, a, a, out, make([]int64, 8))
	var e *InvalidInputError
	if !errors.As(err, &e) || e.Name != "gammas" {
		t.Fatalf("want InvalidInput gammas, got %v", err)
	}
	err = MulLargeFast([]int8{-1, -1}, a, a, out, nil)
	if !errors.As(err, &e) || e.Name != "work" {
		t.Fatalf("want InvalidInput work, got %v", err)
	}
	if err = MulLarge([]int8{-1, -1}, a[:3], a, out, make([]int64, 8)); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("want ErrInvalidInput, got %v", err)
	}
	big := []int64{math.MaxInt64, 1}
	if err = MulLarge([]int8{-1}, big, big, make([]int64, 2), make([]int64, 4)); !errors.Is(err, ErrNoValue) {
		t.Fatalf("want ErrNoValue, got %v", err)
	}
	if LargeWorkLen(3) != 0 || LargeWorkLen(8192) != 0 {
		t.Fatal("work length of an invalid N must be 0")
	}
}

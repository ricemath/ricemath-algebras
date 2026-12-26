package algebras

import (
	"errors"
	"math/big"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/algebras/internal/fixture"
)

func integralInts(s string) []int64 {
	return mapped(fields(s, ";"), func(n string) int64 { return must(strconv.ParseInt(n, 10, 64)) })
}

func integralRats(s string) []*big.Rat {
	return mapped(fields(s, ";"), func(n string) *big.Rat {
		r, ok := new(big.Rat).SetString(n)
		if !ok {
			panic(n)
		}
		return r
	})
}

func integralRatio(r *big.Rat) Ratio { return must(NewRatio(r.Num(), r.Denom())) }

func integralText(x []int64) string {
	return strings.Join(mapped(x, func(v int64) string { return strconv.FormatInt(v, 10) }), ";")
}

func integralErr(err error) string {
	var e *InvalidInputError
	if errors.As(err, &e) {
		return "InvalidInput:" + e.Name
	}
	return "NoValue"
}

func integralBool(ok bool) string { return map[bool]string{true: "True", false: "False"}[ok] }

func integralInt(k int, args []string) []int64 { return integralInts(args[k]) }

func integralPair(q, r []int64, err error) (string, error) {
	return integralText(q) + "|" + integralText(r), err
}

// integralBasic replays the predicates, products, norms, counts and units.
func integralBasic(fn string, order int, args []string) (text string, found bool, failure error) {
	i := func(k int) []int64 { return integralInt(k, args) }
	switch fn {
	case "is_hurwitz":
		return integralBool(IsHurwitz([4]int64(i(0)))), true, nil
	case "is_integral_octonion":
		ok, err := IsIntegralOctonion(order, [8]int64(i(0)))
		return integralBool(ok), true, err
	case "hurwitz_mul":
		r, err := HurwitzMul([4]int64(i(0)), [4]int64(i(1)))
		return integralText(r[:]), true, err
	case "hurwitz_norm":
		r, err := HurwitzNorm([4]int64(i(0)))
		return strconv.FormatInt(r, 10), true, err
	case "integral_octonion_mul":
		r, err := IntegralOctonionMul(order, [8]int64(i(0)), [8]int64(i(1)))
		return integralText(r[:]), true, err
	case "octonion_norm":
		r, err := OctonionNorm(order, [8]int64(i(0)))
		return strconv.FormatInt(r, 10), true, err
	}
	return "", false, nil
}

// integralCounts replays the counts, the units and the nearest points.
func integralCounts(fn string, order int, args []string) (text string, found bool, failure error) {
	i := func(k int) []int64 { return integralInt(k, args) }
	switch fn {
	case "hurwitz_count", "octonion_count":
		n := must(strconv.ParseUint(args[0], 10, 64))
		f := HurwitzCount
		if fn == "octonion_count" {
			f = OctonionCount
		}
		r, err := f(n)
		return strconv.FormatUint(r, 10), true, err
	case "hurwitz_unit":
		r, err := HurwitzUnit(int(i(0)[0]))
		return integralText(r[:]), true, err
	case "octonion_unit":
		r, err := OctonionUnit(order, int(i(0)[0]))
		return integralText(r[:]), true, err
	case "hurwitz_nearest":
		var p [4]float64
		var e [4]Ratio
		for k, v := range integralRats(args[0]) {
			p[k], _ = v.Float64()
			e[k] = integralRatio(v)
		}
		r, err := HurwitzNearest(p)
		// the exact route must agree with the float route on these dyadic points
		x, xerr := HurwitzNearestExact(e)
		if xerr != nil || x != r {
			return "exact route differs", true, errRouteDiffers
		}
		return integralText(r[:]), true, err
	case "octonion_nearest":
		var p [8]float64
		var e [8]Ratio
		for k, v := range integralRats(args[0]) {
			p[k], _ = v.Float64()
			e[k] = integralRatio(v)
		}
		r, err := OctonionNearest(order, p)
		x, xerr := OctonionNearestExact(order, e)
		if xerr != nil || x != r {
			return "exact route differs", true, errRouteDiffers
		}
		return integralText(r[:]), true, err
	}
	return "", false, nil
}

var errRouteDiffers = errors.New("exact route differs")

func integralCall(fn string, order int, args []string) (string, error) {
	if s, ok, err := integralBasic(fn, order, args); ok {
		return s, err
	}
	if s, ok, err := integralCounts(fn, order, args); ok {
		return s, err
	}
	i := func(k int) []int64 { return integralInt(k, args) }
	switch fn {
	case "hurwitz_div_rem_right":
		q, r, err := HurwitzDivRemRight([4]int64(i(0)), [4]int64(i(1)))
		return integralPair(q[:], r[:], err)
	case "hurwitz_div_rem_left":
		q, r, err := HurwitzDivRemLeft([4]int64(i(0)), [4]int64(i(1)))
		return integralPair(q[:], r[:], err)
	case "octonion_div_rem_right":
		q, r, err := OctonionDivRemRight(order, [8]int64(i(0)), [8]int64(i(1)))
		return integralPair(q[:], r[:], err)
	case "octonion_div_rem_left":
		q, r, err := OctonionDivRemLeft(order, [8]int64(i(0)), [8]int64(i(1)))
		return integralPair(q[:], r[:], err)
	}
	return "unknown function " + fn, nil
}

func TestIntegralFixtureReplay(t *testing.T) {
	table := must(fixture.Read(repoPath(t, "tests/fixtures/integral.tsv")))
	seen := map[string]int{}
	for _, row := range table.Rows {
		parts := strings.Split(row[2], "|")
		order := int(must(strconv.ParseInt(parts[0], 10, 64)))
		got, err := integralCall(row[1], order, parts[1:])
		if err != nil {
			got = integralErr(err)
		}
		if got != row[3] {
			t.Fatalf("case %s %s(%v): got %q want %q", row[0], row[1], row[2], got, row[3])
		}
		seen[row[1]]++
	}
	if len(seen) != 16 {
		t.Fatalf("functions replayed: %d %v", len(seen), seen)
	}
}

func TestIntegralOverflowAndForEach(t *testing.T) {
	huge := int64(1) << 62
	if _, err := HurwitzNorm([4]int64{huge, huge, huge, huge}); err == nil {
		t.Fatal("overflow must be an error")
	}
	if _, err := HurwitzMul([4]int64{huge, 0, 0, 0}, [4]int64{huge, 0, 0, 0}); err == nil {
		t.Fatal("overflow must be an error")
	}
	n := 0
	if err := OctonionForEach(3, 2, func([8]int64) { n++ }); err != nil || n != 2160 {
		t.Fatalf("count %d %v", n, err)
	}
	if got := must(OctonionCount(2)); got != 2160 {
		t.Fatal(got)
	}
}

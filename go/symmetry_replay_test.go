package algebras

import (
	"math"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/algebras/internal/fixture"
)

func symInts(s string) []int64 { return integralInts(s) }

func symMatrix(s string) Matrix8[int64] {
	var m Matrix8[int64]
	for k, v := range symInts(s) {
		m[k/8][k%8] = v
	}
	return m
}

func symFloats(s string) []float64 {
	return mapped(fields(s, ";"), func(n string) float64 { return must(strconv.ParseFloat(n, 64)) })
}

func symText(m Matrix8[int64]) string {
	var flat []int64
	for _, r := range m {
		flat = append(flat, r[:]...)
	}
	return integralText(flat)
}

func symJoin(ms ...Matrix8[int64]) string {
	return strings.Join(mapped(ms, symText), "|")
}

func symTriple(s string) (u [3][8]int64) {
	for k, part := range strings.Split(s, "|") {
		u[k] = [8]int64(symInts(part))
	}
	return u
}

func symBool(b bool) string { return map[bool]string{true: "True", false: "False"}[b] }

func symCall(t *testing.T, fn, args string) string {
	t.Helper()
	parts := strings.Split(args, "|")
	vec := func(k int) [8]int64 { return [8]int64(symInts(parts[k])) }
	switch fn {
	case "derivation_basis":
		b := must(DerivationBasis[int64]())
		return symJoin(b[:]...)
	case "derivation_matrix":
		return symText(must(DerivationMatrix(vec(0), vec(1))))
	case "is_derivation":
		m := symMatrix(args)
		return symBool(must(IsDerivation(&m)))
	case "is_automorphism":
		m := symMatrix(args)
		return symBool(must(IsAutomorphism(&m)))
	case "automorphism_from_triple":
		m, err := AutomorphismFromTriple(symTriple(args))
		if err != nil {
			return integralErr(err)
		}
		return symText(m)
	case "automorphism_from_triple_float":
		var u [3][8]float64
		for k, part := range parts[1:] {
			copy(u[k][:], symFloats(part))
		}
		m, err := AutomorphismFromTripleFloat(u, must(strconv.ParseFloat(parts[0], 64)))
		if err != nil {
			return integralErr(err)
		}
		var im Matrix8[int64]
		for i := range m {
			for j := range m[i] {
				im[i][j] = int64(m[i][j])
			}
		}
		return symText(im)
	case "triality_matrices":
		r := must(TrialityMatrices(vec(0)))
		return symJoin(r[:]...)
	case "triality_identity_holds":
		return symBool(must(TrialityIdentityHolds(vec(0), vec(1), vec(2))))
	}
	return "unknown function " + fn
}

func symFloatMatrix(m Matrix8[int64]) (f Matrix8[float64]) {
	for i := range m {
		for j := range m[i] {
			f[i][j] = float64(m[i][j])
		}
	}
	return f
}

func TestOctonionSymmetryFixtureReplay(t *testing.T) {
	table := must(fixture.Read(repoPath(t, "tests/fixtures/octonion_symmetry.tsv")))
	seen := map[string]int{}
	for _, row := range table.Rows {
		fn, args, want := row[1], row[2], row[3]
		seen[fn]++
		switch fn {
		case "exp_derivation":
			parts := strings.Split(args, "|")
			d := symFloatMatrix(symMatrix(parts[0]))
			for i := range d {
				for j := range d[i] {
					d[i][j] /= 4
				}
			}
			got, defect, err := ExpDerivation(&d)
			if err != nil || defect > 1e-12 {
				t.Fatal(row[0], err, defect)
			}
			for k, w := range symFloats(want) {
				if math.Abs(got[k/8][k%8]-w) > 1e-12 {
					t.Fatalf("case %s entry %d: %v want %v", row[0], k, got[k/8][k%8], w)
				}
			}
		case "derivation_defect", "automorphism_defect":
			m := symFloatMatrix(symMatrix(args))
			f := DerivationDefect[float64]
			if fn == "automorphism_defect" {
				f = AutomorphismDefect[float64]
			}
			if got := must(f(&m)); math.Abs(got-must(strconv.ParseFloat(want, 64))) > 1e-12 {
				t.Fatalf("case %s: %v want %s", row[0], got, want)
			}
		default:
			if got := symCall(t, fn, args); got != want {
				t.Fatalf("case %s %s: got %q want %q", row[0], fn, got, want)
			}
		}
	}
	if len(seen) != 11 {
		t.Fatalf("functions replayed: %d %v", len(seen), seen)
	}
}

func TestOctonionSymmetryOverflowAndFloatIsDerivation(t *testing.T) {
	big := int64(1) << 62
	if _, err := DerivationMatrix([8]int64{0, big}, [8]int64{0, 0, big}); err == nil {
		t.Fatal("overflow must be an error")
	}
	m := symFloatMatrix(symMatrix(strings.Repeat("0;", 63) + "0"))
	m[0][0] = math.NaN()
	if _, err := IsDerivation(&m); err == nil {
		t.Fatal("NaN must be rejected")
	}
	if _, err := AutomorphismFromTripleFloat([3][8]float64{}, -1); err == nil {
		t.Fatal("a negative tolerance must be rejected")
	}
}

func TestAnnihilatorAnglesFixtureReplay(t *testing.T) {
	table := must(fixture.Read(repoPath(t, "tests/fixtures/annihilator_angles.tsv")))
	for _, row := range table.Rows {
		v, u := mapped(symInts(row[1]), func(x int64) float64 { return float64(x) }), mapped(symInts(row[2]), func(x int64) float64 { return float64(x) })
		out := make([]float64, 4)
		if err := AnnihilatorAngles(v, u, out); err != nil {
			t.Fatal(row[0], err)
		}
		for k, w := range symFloats(row[3]) {
			if math.Abs(out[k]-w) > 1e-10 {
				t.Fatalf("case %s angle %d: %v want %v", row[0], k, out[k], w)
			}
		}
	}
	if err := AnnihilatorAngles(make([]float64, 16), make([]float64, 16), make([]float64, 4)); err == nil {
		t.Fatal("zero is not a zero divisor of rank 4")
	}
	if err := AnnihilatorAngles(make([]float64, 16), make([]float64, 16), make([]float64, 3)); err == nil {
		t.Fatal("a short out must be rejected")
	}
}

// checkPlaneDivisor checks the annihilator of v when v is a zero divisor and reports that.
func checkPlaneDivisor(t *testing.T, sig *Signature, v []int64) bool {
	t.Helper()
	work, out := make([]int64, 1024), make([]int64, 32*32)
	ok, err := IsZeroDivisorIn(sig, Left, v, work)
	if err != nil {
		t.Fatal(err)
	}
	if !ok {
		return false
	}
	n, err := AnnihilatorIn(sig, Left, v, work, out)
	if err != nil || n == 0 {
		t.Fatal(n, err)
	}
	w := make([]int64, 32)
	if err := Mul(sig, v, out[:32], w); err != nil {
		t.Fatal(err)
	}
	for _, x := range w {
		if x != 0 {
			t.Fatal(w)
		}
	}
	fv := mapped(v, func(x int64) float64 { return float64(x) })
	fw, fo := make([]float64, 1024), make([]float64, 32*32)
	if r, err := IsZeroDivisorFloatIn(sig, Left, fv, fw); err != nil || r != ZeroDivisorYes {
		t.Fatal(r, err)
	}
	if k, err := AnnihilatorFloatIn(sig, Left, fv, fw, fo); err != nil || k != n {
		t.Fatal(k, n, err)
	}
	return true
}

func TestZeroDivisorsAnyDimension(t *testing.T) {
	for levels, want := range map[int][2]int{4: {84, 42}, 5: {588, 294}} {
		e, p, err := TwoTermZeroDivisorCount(levels)
		if err != nil || e != want[0] || p != want[1] {
			t.Fatal(levels, e, p, err)
		}
		planes := make([][2]uint8, p)
		if n, err := TwoTermZeroDivisorPlanes(levels, planes); err != nil || n != p {
			t.Fatal(levels, n, err)
		}
	}
	if _, _, err := TwoTermZeroDivisorCount(7); err == nil {
		t.Fatal("levels above 6 must fail")
	}
	sig := must(SignatureStandard(5))
	v := make([]int64, 32)
	work := make([]int64, 1024)
	if ok, err := IsZeroDivisorIn(sig, Left, v, work); ok || err != nil {
		t.Fatal(ok, err)
	}
	planes := make([][2]uint8, 294)
	if _, err := TwoTermZeroDivisorPlanes(5, planes); err != nil {
		t.Fatal(err)
	}
	i, j := planes[0][0], planes[0][1]
	for _, s := range []int64{1, -1} {
		v[i], v[j] = 1, s
		if checkPlaneDivisor(t, sig, v) {
			return
		}
	}
	t.Fatal("the first plane holds a zero divisor")
}

func TestZeroDivisorFromOctonions(t *testing.T) {
	a, b, out := make([]float64, 7), make([]float64, 7), make([]float64, 16)
	a[0], b[1] = 1, 1
	if err := ZeroDivisorFromOctonions(a, b, out); err != nil || out[1] != 1 || out[10] != 1 {
		t.Fatal(out, err)
	}
	if r, err := IsZeroDivisorFloat(out); err != nil || r != ZeroDivisorYes {
		t.Fatal(r, err)
	}
	b[0] = 1
	if err := ZeroDivisorFromOctonions(a, b, out); err == nil {
		t.Fatal("non-orthonormal input must fail")
	}
}

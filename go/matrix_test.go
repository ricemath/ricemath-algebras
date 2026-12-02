// Tests replay matrices and zero divisors and verify their algebraic action.
package algebras

import (
	"fmt"
	"math"
	"math/big"
	"reflect"
	"testing"

	"github.com/ricemath/ricemath-algebras-rust/go/internal/fixture"
)

func TestLeftMulMatrixRightMulMatrixCross7Exact(t *testing.T) {
	total, translated := 0, 0
	for name, f := range map[string]func(*Signature, []int64, []int64) error{"left_mul_matrix": LeftMulMatrix[int64], "right_mul_matrix": RightMulMatrix[int64]} {
		r := replayExact(t, name, func(s *Signature, a [][]int64) ([]*big.Int, error) {
			out, e := unary(s, a[0], s.Dim()*s.Dim(), f)
			if name == "left_mul_matrix" && s.Levels() == 1 && s.gamma(1) >= 0 && len(a[0]) == 2 && a[0][0] == 0 && a[0][1] == math.MinInt64 {
				scalarRequire(t, e == nil, "representable minimum")
				for j := 0; j < 2; j++ {
					b := make([]int64, 2)
					b[j] = 1
					scalarRequire(t, reflect.DeepEqual(matrixApply(out, b), must(binary(s, a[0], b, Mul[int64]))), "minimum action")
				}
				translated++
				return nil, &NoValueError{Reason: "fixture marks a representable minimum as NoValue"}
			}
			return wide(out), e
		})
		total += r.Rows
	}
	r := replayExact(t, "cross7", func(_ *Signature, a [][]int64) ([]*big.Int, error) {
		y, e := Cross7([7]int64(a[0]), [7]int64(a[1]))
		return wide(y[:]), e
	})
	total += r.Rows
	scalarRequire(t, total == 58 && translated == 2, fmt.Sprintf("rows=%d translated=%d", total, translated))
}

func matrixApply(m, x []int64) []int64 {
	y := make([]int64, len(x))
	for i := range y {
		for j, v := range x {
			y[i] += m[i*len(x)+j] * v
		}
	}
	return y
}

func matrixInts(seed uint64, n int) []int64 {
	a := make([]int64, n)
	for i := range a {
		seed = seed*6364136223846793005 + 1
		a[i] = int64(seed>>60) - 8
	}
	return a
}

func matrixOf(s *Signature, a []int64, left bool) []int64 {
	f := RightMulMatrix[int64]
	if left {
		f = LeftMulMatrix[int64]
	}
	return must(unary(s, a, s.Dim()*s.Dim(), f))
}

func matrixDot(a, b []int64) int64 {
	var r int64
	for i, v := range a {
		r += v * b[i]
	}
	return r
}

func TestLeftMulMatrixRightMulMatrixProperties(t *testing.T) {
	for _, g := range [][]int8{{-1, -1}, {-1, -1, 1}, {-1, -1, -1, -1}, {-1, -1, -1, -1, -1, -1}, {-1}, {0}} {
		s := must(NewSignature(g))
		for seed := uint64(0); seed < 8; seed++ {
			a, b := matrixInts(seed, s.Dim()), matrixInts(seed+100, s.Dim())
			l, r := matrixOf(s, a, true), matrixOf(s, a, false)
			scalarRequire(t, reflect.DeepEqual(matrixApply(l, b), must(binary(s, a, b, Mul[int64]))), "left action")
			scalarRequire(t, reflect.DeepEqual(matrixApply(r, b), must(binary(s, b, a, Mul[int64]))), "right action")
			if s.Levels() == 1 {
				scalarRequire(t, reflect.DeepEqual(l, r), "commutative matrices")
			}
			if s.Levels() == 2 {
				lb := matrixOf(s, b, true)
				lab := matrixOf(s, must(binary(s, a, b, Mul[int64])), true)
				for k := 0; k < 4; k++ {
					for j := 0; j < 4; j++ {
						var v int64
						for i := 0; i < 4; i++ {
							v += l[k*4+i] * lb[i*4+j]
						}
						scalarRequire(t, v == lab[k*4+j], "quaternion homomorphism")
					}
				}
			}
		}
	}
	for seed := uint64(0); seed < 32; seed++ {
		u, v := [7]int64(matrixInts(seed, 7)), [7]int64(matrixInts(seed+300, 7))
		uv, vu, uu := must(Cross7(u, v)), must(Cross7(v, u)), must(Cross7(u, u))
		for i := range uv {
			scalarRequire(t, uv[i] == -vu[i] && uu[i] == 0, "alternating")
		}
		dot := matrixDot(u[:], v[:])
		scalarRequire(t, matrixDot(uv[:], u[:]) == 0 && matrixDot(uv[:], v[:]) == 0 && matrixDot(uv[:], uv[:]) == matrixDot(u[:], u[:])*matrixDot(v[:], v[:])-dot*dot, "cross orthogonality and norm")
	}
}

func TestIsZeroDivisorPairOracleAndSearch(t *testing.T) {
	table := must(fixture.Read("../tests/data/zero_divisors.tsv"))
	for _, row := range table.Rows {
		s, a := sig(row[2]), intArgs(row[3])
		var y []*big.Int
		var e error
		if row[0] == "two_term_zero_divisors" {
			out := make([][6]int8, 4)
			n := TwoTermZeroDivisors(s, out)
			y = []*big.Int{big.NewInt(int64(n))}
			for _, tuple := range out[:min(n, 4)] {
				for _, v := range tuple {
					y = append(y, big.NewInt(int64(v)))
				}
			}
		} else {
			var b bool
			b, e = IsZeroDivisorPair(s, a[0], a[1])
			y = flag(b)
		}
		if row[4] != "-" {
			scalarRequire(t, errorOK(row[4], e), row)
			continue
		}
		scalarRequire(t, e == nil && reflect.DeepEqual(y, exact(row[5])) && reflect.DeepEqual(y, exact(row[6])), row)
	}
	scalarRequire(t, len(table.Rows) == 30, len(table.Rows))
	t.Logf("zero_divisors.tsv: %d rows", len(table.Rows))
	for levels := 0; levels < 4; levels++ {
		scalarRequire(t, TwoTermZeroDivisors(must(SignatureStandard(levels)), nil) == 0, "division algebras")
	}
	previous := 0
	for _, g := range [][]int8{{1}, {-1, -1, -1, -1}, {-1, -1, -1, -1, -1}} {
		s := must(NewSignature(g))
		count := TwoTermZeroDivisors(s, nil)
		scalarRequire(t, count > 0 && count >= previous, count)
		previous = count
		prefix, all := make([][6]int8, 4), make([][6]int8, count+1)
		all[count] = [6]int8{99, 99, 99, 99, 99, 99}
		scalarRequire(t, TwoTermZeroDivisors(s, prefix) == count && TwoTermZeroDivisors(s, all) == count && all[count][0] == 99 && reflect.DeepEqual(prefix[:min(count, 4)], all[:min(count, 4)]), "prefix and tail")
		for _, tuple := range all[:count] {
			a, b := make([]int64, s.Dim()), make([]int64, s.Dim())
			a[tuple[0]], a[tuple[1]], b[tuple[3]], b[tuple[4]] = 1, int64(tuple[2]), 1, int64(tuple[5])
			p := must(binary(s, a, b, Mul[int64]))
			scalarRequire(t, reflect.DeepEqual(p, make([]int64, s.Dim())) && must(IsZeroDivisorPair(s, a, b)), tuple)
		}
	}
}

func matrixFloatValidation[T float32 | float64](t *testing.T) {
	t.Helper()
	s := must(SignatureStandard(1))
	f := FloatArithmetic[T]{}
	for _, fn := range []func(*Signature, []T, []T) error{LeftMulMatrix[T], RightMulMatrix[T]} {
		for _, a := range [][]T{{1}, {T(math.NaN()), 0}, {0, T(math.Inf(1))}} {
			scalarRequire(t, errorOK("InvalidInput:a", fn(s, a, nil)), "matrix input")
		}
		scalarRequire(t, errorOK("InvalidInput:out", fn(s, []T{1, 2}, make([]T, 3))), "matrix output")
		out := []T{0, 0, 0, 0, 99, 99}
		scalarRequire(t, fn(s, []T{1, 2}, out) == nil && reflect.DeepEqual(out, []T{1, -2, 2, 1, 99, 99}), "matrix tail")
		scalarRequire(t, fn(s, []T{f.Max(), f.Max()}, out) == nil, "finite max")
	}
	u, v := [7]T{f.Max()}, [7]T{0, f.Max()}
	_, e := Cross7(u, v)
	scalarRequire(t, errorOK("NoValue", e), "cross overflow")
	u[0], v[1] = T(math.NaN()), T(math.Inf(1))
	_, e = Cross7(u, v)
	scalarRequire(t, errorOK("InvalidInput:u", e), e)
	u[0] = 0
	_, e = Cross7(u, v)
	scalarRequire(t, errorOK("InvalidInput:v", e), e)
	u[0], v[1] = 1, 1
	scalarRequire(t, closeValue(must(Cross7(u, v))[2], T(1), 0), "basis cross")
	split := must(NewSignature([]int8{1}))
	for _, row := range []struct {
		a, b []T
		want bool
	}{{[]T{1, 1}, []T{1, -1}, true}, {[]T{1, 1}, []T{1, 1}, false}, {[]T{0, 0}, []T{1, -1}, false}} {
		scalarRequire(t, must(IsZeroDivisorPair(split, row.a, row.b)) == row.want, "float pair")
	}
	_, e = IsZeroDivisorPair(split, []T{f.Max(), f.Max()}, []T{f.Max(), f.Max()})
	scalarRequire(t, errorOK("NoValue", e), e)
	for i, name := range []string{"a", "b"} {
		a, b := []T{1, 1}, []T{1, 1}
		if i == 0 {
			a[0] = T(math.NaN())
		} else {
			b[1] = T(math.Inf(1))
		}
		_, e = IsZeroDivisorPair(split, a, b)
		scalarRequire(t, errorOK("InvalidInput:"+name, e), e)
	}
}

func TestLeftMulMatrixCross7IsZeroDivisorPairValidation(t *testing.T) {
	matrixFloatValidation[float32](t)
	matrixFloatValidation[float64](t)
}

func TestLeftMulMatrixRightMulMatrixMinimumNegation(t *testing.T) {
	for _, f := range []func(*Signature, []int64, []int64) error{LeftMulMatrix[int64], RightMulMatrix[int64]} {
		for _, g := range []int8{0, 1, -1} {
			s := must(NewSignature([]int8{g}))
			out, e := unary(s, []int64{0, math.MinInt64}, 4, f)
			if g < 0 {
				scalarRequire(t, errorOK("NoValue", e), e)
				continue
			}
			scalarRequire(t, e == nil && reflect.DeepEqual(matrixApply(out, []int64{1, 0}), []int64{0, math.MinInt64}), "minimum coefficient")
		}
	}
}

// Tests replay matrix, cross-product and zero-divisor oracles.
package algebras

import (
	"math"
	"math/big"
	"reflect"
	"testing"
)

func TestLeftMulMatrixRightMulMatrixCross7Exact(t *testing.T) {
	total := 0
	for name, f := range map[string]func(*Signature, []int64, []int64) error{"left_mul_matrix": LeftMulMatrix[int64], "right_mul_matrix": RightMulMatrix[int64]} {
		r := replayExact(t, name, func(s *Signature, a [][]int64) ([]*big.Int, error) {
			out, e := unary(s, a[0], s.Dim()*s.Dim(), f)
			// Two left-matrix fixture rows reject a representable minimum; check it separately.
			if name == "left_mul_matrix" && s.Levels() == 1 && s.gamma(1) >= 0 && len(a[0]) == 2 && a[0][0] == 0 && a[0][1] == math.MinInt64 {
				scalarRequire(t, e == nil && reflect.DeepEqual(out, []int64{0, int64(s.gamma(1)) * math.MinInt64, math.MinInt64, 0}), "representable minimum")
				return nil, &NoValueError{Reason: "fixture rejects representable minimum"}
			}
			return wide(out), e
		})
		total += r.Rows
	}
	r := replayExact(t, "cross7", func(_ *Signature, a [][]int64) ([]*big.Int, error) {
		y, e := Cross7([7]int64(a[0]), [7]int64(a[1]))
		return wide(y[:]), e
	})
	scalarRequire(t, total+r.Rows == 58, "58 exact rows")
}

func TestIsZeroDivisorPairOracleAndSearch(t *testing.T) {
	for _, name := range []string{"two_term_zero_divisors", "is_zero_divisor_pair"} {
		replay(t, "repo:tests/data/zero_divisors.tsv", name, 0, intArgs, func(s *Signature, a [][]int64) ([]*big.Int, error) {
			if name == "is_zero_divisor_pair" {
				b, e := IsZeroDivisorPair(s, a[0], a[1])
				return flag(b), e
			}
			out := make([][6]int8, 4)
			n := TwoTermZeroDivisors(s, out)
			y := []*big.Int{big.NewInt(int64(n))}
			for _, tuple := range out[:min(n, 4)] {
				for _, v := range tuple {
					y = append(y, big.NewInt(int64(v)))
				}
			}
			return y, nil
		}, checkExact)
	}
}

func matrixInts(seed uint64, n int) []int64 {
	out := make([]int64, n)
	for i := range out {
		seed = seed*6364136223846793005 + 1
		out[i] = int64(seed>>60) - 8
	}
	return out
}

func matrixDot(a, b []int64) int64 {
	var sum int64
	for i, x := range a {
		sum += x * b[i]
	}
	return sum
}

func matrixApply(m, x []int64) []int64 {
	y := make([]int64, len(x))
	for i := range y {
		y[i] = matrixDot(m[i*len(x):(i+1)*len(x)], x)
	}
	return y
}

func TestLeftMulMatrixRightMulMatrixProducts(t *testing.T) {
	for _, name := range []string{"2:-1,-1", "3:-1,-1,1", "4:-1,-1,-1,-1", "6:-1,-1,-1,-1,-1,-1", "1:-1", "1:0"} {
		s := sig(name)
		for seed := uint64(0); seed < 8; seed++ {
			a, x := matrixInts(seed, s.Dim()), matrixInts(seed+100, s.Dim())
			left := must(unary(s, a, s.Dim()*s.Dim(), LeftMulMatrix[int64]))
			right := must(unary(s, a, s.Dim()*s.Dim(), RightMulMatrix[int64]))
			scalarRequire(t, reflect.DeepEqual(matrixApply(left, x), must(binary(s, a, x, Mul[int64]))), "left action")
			scalarRequire(t, reflect.DeepEqual(matrixApply(right, x), must(binary(s, x, a, Mul[int64]))), "right action")
			if s.Levels() == 1 {
				scalarRequire(t, reflect.DeepEqual(left, right), "commutative matrices")
			}
		}
	}
}

func TestLeftMulMatrixQuaternionPreservesProducts(t *testing.T) {
	s := sig("2:-1,-1")
	for seed := uint64(0); seed < 16; seed++ {
		a, b := matrixInts(seed, 4), matrixInts(seed+200, 4)
		ab := must(binary(s, a, b, Mul[int64]))
		la := must(unary(s, a, 16, LeftMulMatrix[int64]))
		lb := must(unary(s, b, 16, LeftMulMatrix[int64]))
		lab := must(unary(s, ab, 16, LeftMulMatrix[int64]))
		for k := range 4 {
			for j := range 4 {
				var entry int64
				for i := range 4 {
					entry += la[k*4+i] * lb[i*4+j]
				}
				scalarRequire(t, lab[k*4+j] == entry, "matrix composition")
			}
		}
	}
}

func TestCross7AlternatingOrthogonalLagrangeNorm(t *testing.T) {
	for seed := uint64(0); seed < 32; seed++ {
		u, v := [7]int64(matrixInts(seed, 7)), [7]int64(matrixInts(seed+300, 7))
		uv, vu := must(Cross7(u, v)), must(Cross7(v, u))
		scalarRequire(t, must(Cross7(u, u)) == [7]int64{}, "alternating")
		for i := range uv {
			scalarRequire(t, uv[i] == -vu[i], "antisymmetric")
		}
		scalarRequire(t, matrixDot(uv[:], u[:]) == 0 && matrixDot(uv[:], v[:]) == 0, "orthogonal")
		dot := matrixDot(u[:], v[:])
		scalarRequire(t, matrixDot(uv[:], uv[:]) == matrixDot(u[:], u[:])*matrixDot(v[:], v[:])-dot*dot, "Lagrange norm")
	}
}

func TestLeftMulMatrixRightMulMatrixValidationAndMinimum(t *testing.T) {
	s := sig("1:-1")
	for _, f := range []func(*Signature, []float64, []float64) error{LeftMulMatrix[float64], RightMulMatrix[float64]} {
		for _, a := range [][]float64{{1}, {math.NaN(), 0}, {0, math.Inf(1)}} {
			scalarRequire(t, errorOK("InvalidInput:a", f(s, a, nil)), "a first")
		}
		scalarRequire(t, errorOK("InvalidInput:out", f(s, []float64{1, 2}, make([]float64, 3))), "short matrix")
		out := []float64{99, 99, 99, 99, 99, 99}
		scalarRequire(t, f(s, []float64{1, 2}, out) == nil, "matrix output")
		elementClose(t, out, []float64{1, -2, 2, 1, 99, 99})
	}
	for _, f := range []func(*Signature, []int64, []int64) error{LeftMulMatrix[int64], RightMulMatrix[int64]} {
		for _, name := range []string{"1:0", "1:1"} {
			m := must(unary(sig(name), []int64{0, math.MinInt64}, 4, f))
			scalarRequire(t, reflect.DeepEqual(matrixApply(m, []int64{1, 0}), []int64{0, math.MinInt64}), "minimum fits")
		}
		scalarRequire(t, errorOK("NoValue", f(s, []int64{0, math.MinInt64}, make([]int64, 4))), "negated minimum")
	}
}

func matrixFloats[T float32 | float64](t *testing.T) {
	maxValue := (FloatArithmetic[T]{}).Max()
	for _, f := range []func(*Signature, []T, []T) error{LeftMulMatrix[T], RightMulMatrix[T]} {
		out := must(unary(sig("1:-1"), []T{maxValue, maxValue}, 4, f))
		for _, x := range out {
			scalarRequire(t, (Arithmetic[T]{}).IsValid(x), "finite matrix")
		}
	}
	var u, v [7]T
	u[0], v[1] = maxValue, maxValue
	_, e := Cross7(u, v)
	scalarRequire(t, errorOK("NoValue", e), "cross overflow")
	u[0], v[1] = T(math.NaN()), T(math.Inf(1))
	_, e = Cross7(u, v)
	scalarRequire(t, errorOK("InvalidInput:u", e), "u first")
	u[0] = 0
	_, e = Cross7(u, v)
	scalarRequire(t, errorOK("InvalidInput:v", e), "v invalid")
	u[0], v[1] = 1, 1
	uv := must(Cross7(u, v))
	scalarRequire(t, closeValue(uv[2], T(1), 0), "cross basis")
	s := sig("1:1")
	for _, row := range []struct {
		a, b []T
		want bool
	}{
		{[]T{1, 1}, []T{1, -1}, true}, {[]T{1, 1}, []T{1, 1}, false}, {[]T{0, 0}, []T{1, -1}, false},
	} {
		scalarRequire(t, must(IsZeroDivisorPair(s, row.a, row.b)) == row.want, "float pair")
	}
	_, e = IsZeroDivisorPair(s, []T{maxValue, maxValue}, []T{maxValue, maxValue})
	scalarRequire(t, errorOK("NoValue", e), "pair overflow")
	for _, row := range []struct {
		a, b []T
		name string
	}{
		{[]T{T(math.NaN()), 1}, []T{1, 1}, "a"}, {[]T{1, 1}, []T{1, T(math.Inf(1))}, "b"},
	} {
		_, e = IsZeroDivisorPair(s, row.a, row.b)
		scalarRequire(t, errorOK("InvalidInput:"+row.name, e), row.name)
	}
}

func TestCross7IsZeroDivisorPairFloatValidation(t *testing.T) {
	matrixFloats[float32](t)
	matrixFloats[float64](t)
}

func TestIsZeroDivisorPairSearchCountsAndEveryTuple(t *testing.T) {
	for levels := range 4 {
		scalarRequire(t, TwoTermZeroDivisors(must(SignatureStandard(levels)), nil) == 0, "division algebras")
	}
	previous := 0
	for _, s := range []*Signature{sig("1:1"), must(SignatureStandard(4)), must(SignatureStandard(5))} {
		count := TwoTermZeroDivisors(s, nil)
		scalarRequire(t, count > 0 && count >= previous, "search counts")
		previous = count
		prefix, all := make([][6]int8, 4), make([][6]int8, count+1)
		all[count] = [6]int8{99, 99, 99, 99, 99, 99}
		scalarRequire(t, TwoTermZeroDivisors(s, prefix) == count && TwoTermZeroDivisors(s, all) == count, "truncated count")
		scalarRequire(t, reflect.DeepEqual(prefix[:min(4, count)], all[:min(4, count)]) && all[count] == [6]int8{99, 99, 99, 99, 99, 99}, "prefix and tail")
		for _, tuple := range all[:count] {
			a, b := make([]int64, s.Dim()), make([]int64, s.Dim())
			a[tuple[0]], a[tuple[1]], b[tuple[3]], b[tuple[4]] = 1, int64(tuple[2]), 1, int64(tuple[5])
			scalarRequire(t, allZero(must(binary(s, a, b, Mul[int64]))) && must(IsZeroDivisorPair(s, a, b)), tuple)
		}
	}
}

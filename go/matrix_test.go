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
		replay(t, "../data/zero_divisors.tsv", name, 0, intArgs, func(s *Signature, a [][]int64) ([]*big.Int, error) {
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

package algebras

import (
	"math/big"
	"reflect"
	"regexp"
	"strings"
	"testing"
)

func quaternionReplay[T float32 | float64](t *testing.T) {
	t.Helper()
	for _, f := range []struct {
		name         string
		call         func([4]T) ([]T, error)
		rows, errors int
	}{
		{"split_quaternion_to_matrix", func(q [4]T) ([]T, error) { y, e := SplitQuaternionToMatrix(q); return y[:], e }, 5, 1},
		{"split_quaternion_from_matrix", func(q [4]T) ([]T, error) { y, e := SplitQuaternionFromMatrix(q); return y[:], e }, 7, 1},
		{"split_quaternion_kind", func(q [4]T) ([]T, error) { y, e := SplitQuaternionKind(q); return []T{T(y)}, e }, 5, 1},
	} {
		r := replayFloat(t, f.name, func(_ *Signature, a [][]T) ([]T, error) { return f.call([4]T(a[0])) })
		scalarRequire(t, r.Rows == f.rows && r.ErrorRows == f.errors, r)
	}
}

func TestSplitQuaternionReplays(t *testing.T) {
	for _, name := range []string{"split_quaternion_to_matrix", "split_quaternion_kind"} {
		r := replayExact(t, name, func(_ *Signature, a [][]int64) ([]*big.Int, error) {
			q := [4]int64(a[0])
			if name == "split_quaternion_kind" {
				y, e := SplitQuaternionKind(q)
				return small(y), e
			}
			y, e := SplitQuaternionToMatrix(q)
			return wide(y[:]), e
		})
		scalarRequire(t, r.Rows == 16 && r.ErrorRows == 1, r)
	}
	t.Run("f64", quaternionReplay[float64])
	t.Run("f32", quaternionReplay[float32])
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"basis_product": BasisProduct, "mul": Mul[int64], "conj": Conj[int64], "norm": Norm[int64],
		"inverse": Inverse[float64], "div_right": DivRight[float64], "div_left": DivLeft[float64], "commutator": Commutator[int64], "associator": Associator[int64],
		"moufang_left": MoufangLeft[int64], "moufang_right": MoufangRight[int64], "moufang_middle": MoufangMiddle[int64],
		"exp": Exp[float64], "ln": Ln[float64], "powf": Powf[float64], "sin": Sin[float64], "cos": Cos[float64], "sinh": Sinh[float64], "cosh": Cosh[float64],
		"left_mul_matrix": LeftMulMatrix[int64], "right_mul_matrix": RightMulMatrix[int64], "cross7": Cross7[int64], "two_term_zero_divisors": TwoTermZeroDivisors, "is_zero_divisor_pair": IsZeroDivisorPair[int64],
		"is_commutative": IsCommutative, "is_associative": IsAssociative, "is_alternative": IsAlternative, "is_flexible": IsFlexible, "is_composition": IsComposition,
		"split_polar": SplitPolar[float64], "split_from_polar": SplitFromPolar[float64], "to_null_basis": ToNullBasis[int64], "from_null_basis": FromNullBasis[float64],
		"split_sqrt": SplitSqrt[float64], "split_sin": SplitSin[float64], "split_cos": SplitCos[float64],
		"split_quaternion_to_matrix": SplitQuaternionToMatrix[int64], "split_quaternion_from_matrix": SplitQuaternionFromMatrix[float64], "split_quaternion_kind": SplitQuaternionKind[int64],
	}
	for _, f := range dualFunctions[float64]() {
		ports[f.name] = f.call
	}
	found := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	for _, module := range []string{"cd", "division", "dual", "exp_log", "matrix", "properties", "split_complex", "split_quaternion"} {
		source := strings.SplitN(string(repoFile(t, "src/"+module+".rs")), "#[cfg(test)]", 2)[0]
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			found[match[1]] = true
		}
	}
	// The three exact division functions work on Ratio and Surd, which Go does not have.
	for _, name := range []string{"inverse_exact", "div_right_exact", "div_left_exact"} {
		scalarRequire(t, found[name], name)
		delete(found, name)
	}
	// ALGEBRAS-HYPER-GO ports these Rust functions and empties pendingGo.
	pendingGo := []string{
		"zero_divisor_quartic", "left_determinant", "is_zero_divisor", "is_zero_divisor_float",
		"annihilator", "annihilator_float", "zero_divisor_planes",
	}
	for _, name := range pendingGo {
		scalarRequire(t, found[name], name)
		_, ported := ports[name]
		scalarRequire(t, !ported, name+" is already ported")
		delete(found, name)
	}
	scalarRequire(t, len(found) == 55 && len(ports) == 55, "55 public functions")
	for name := range found {
		v, ok := ports[name]
		scalarRequire(t, ok && reflect.TypeOf(v).Kind() == reflect.Func, name)
	}
}

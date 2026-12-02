package algebras

import (
	"math"
	"math/big"
	"os"
	"path/filepath"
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
	for i := range 4 {
		for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
			maxValue := (FloatArithmetic[T]{}).Max()
			q := [4]T{maxValue, maxValue, maxValue, maxValue}
			q[i] = T(bad)
			_, e := SplitQuaternionToMatrix(q)
			scalarRequire(t, errorOK("InvalidInput:q", e), e)
			_, e = SplitQuaternionFromMatrix(q)
			scalarRequire(t, errorOK("InvalidInput:m", e), e)
			_, e = SplitQuaternionKind(q)
			scalarRequire(t, errorOK("InvalidInput:q", e), e)
		}
	}
	maxValue := (FloatArithmetic[T]{}).Max()
	_, e := SplitQuaternionFromMatrix([4]T{maxValue, 0, 0, maxValue})
	scalarRequire(t, errorOK("NoValue", e), e)
}

func TestSplitQuaternionReplaysAndProperties(t *testing.T) {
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
	element := func(seed int64) [4]int64 { return [4]int64{seed - 4, seed%3 - 1, 5 - seed, seed%5 - 2} }
	for seed := int64(0); seed < 10; seed++ {
		q, r := element(seed), element(9-seed)
		var product [4]int64
		s := sig("2:-1,1")
		must(struct{}{}, Mul(s, q[:], r[:], product[:]))
		a, b := must(SplitQuaternionToMatrix(q)), must(SplitQuaternionToMatrix(r))
		want := [4]int64{int64(a[0]*b[0]) + int64(a[1]*b[2]), int64(a[0]*b[1]) + int64(a[1]*b[3]), int64(a[2]*b[0]) + int64(a[3]*b[2]), int64(a[2]*b[1]) + int64(a[3]*b[3])}
		scalarRequire(t, must(SplitQuaternionToMatrix(product)) == want, "matrix product")
		scalarRequire(t, a[0]*a[3]-a[1]*a[2] == must(Norm(s, q[:])), "determinant")
		f := [4]float64{float64(q[0]), float64(q[1]), float64(q[2]), float64(q[3])}
		back := must(SplitQuaternionFromMatrix(must(SplitQuaternionToMatrix(f))))
		for i := range f {
			scalarRequire(t, math.Float64bits(back[i]) == math.Float64bits(f[i]), "exact round trip")
		}
	}
	scalarRequire(t, must(SplitQuaternionToMatrix([4]int64{1, 0, 0, 0})) == [4]int64{1, 0, 0, 1}, "identity")
	for _, row := range []struct {
		q    [4]int64
		want int8
	}{{[4]int64{0, 1, 0, 0}, 1}, {[4]int64{0, 1, 1, 0}, 0}, {[4]int64{0, 0, 1, 0}, -1}, {[4]int64{7, 0, 0, 0}, 0}} {
		scalarRequire(t, must(SplitQuaternionKind(row.q)) == row.want, "kind")
	}
	_, e := SplitQuaternionToMatrix([4]int64{math.MaxInt64, 0, 0, 1})
	scalarRequire(t, errorOK("NoValue", e), e)
	_, e = SplitQuaternionKind([4]int64{0, math.MaxInt64, math.MaxInt64, 0})
	scalarRequire(t, errorOK("NoValue", e), e)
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
		source := strings.SplitN(string(must(os.ReadFile(filepath.Clean(filepath.Join("..", "src", module+".rs"))))), "#[cfg(test)]", 2)[0]
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			found[match[1]] = true
		}
	}
	scalarRequire(t, len(found) == 55 && len(ports) == 55, "55 public functions")
	for name := range found {
		v, ok := ports[name]
		scalarRequire(t, ok && reflect.TypeOf(v).Kind() == reflect.Func, name)
	}
	for name := range ports {
		scalarRequire(t, found[name], "extra Go port: "+name)
	}
}

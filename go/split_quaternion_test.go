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

func addExtraPorts(ports map[string]any) {
	ports["mul_exact"] = MulExact[Ratio]
	ports["conj_exact"] = ConjExact[Ratio]
	ports["norm_exact"] = NormExact[Ratio]
	ports["associator_exact"] = AssociatorExact[Ratio]
	ports["inverse_exact"] = InverseExact[Ratio]
	ports["div_right_exact"] = DivRightExact[Ratio]
	ports["div_left_exact"] = DivLeftExact[Ratio]
	ports["zero_divisor_quartic"] = ZeroDivisorQuartic
	ports["left_determinant"] = LeftDeterminant
	ports["is_zero_divisor"] = IsZeroDivisor
	ports["is_zero_divisor_float"] = IsZeroDivisorFloat[float64]
	ports["annihilator"] = Annihilator
	ports["annihilator_float"] = AnnihilatorFloat[float64]
	ports["zero_divisor_planes"] = ZeroDivisorPlanes
	ports["is_zero_divisor_in"], ports["annihilator_in"] = IsZeroDivisorIn, AnnihilatorIn
	ports["is_zero_divisor_float_in"], ports["annihilator_float_in"] = IsZeroDivisorFloatIn[float64], AnnihilatorFloatIn[float64]
	ports["two_term_zero_divisor_count"], ports["two_term_zero_divisor_planes"] = TwoTermZeroDivisorCount, TwoTermZeroDivisorPlanes
	ports["annihilator_angles"], ports["zero_divisor_from_octonions"] = AnnihilatorAngles[float64], ZeroDivisorFromOctonions[float64]
	ports["derivation_matrix"], ports["is_derivation"], ports["derivation_defect"] = DerivationMatrix[int64], IsDerivation[int64], DerivationDefect[float64]
	ports["is_automorphism"], ports["automorphism_defect"], ports["derivation_basis"] = IsAutomorphism[int64], AutomorphismDefect[float64], DerivationBasis[int64]
	ports["automorphism_from_triple"], ports["automorphism_from_triple_float"] = AutomorphismFromTriple[int64], AutomorphismFromTripleFloat[float64]
	ports["exp_derivation"], ports["triality_matrices"], ports["triality_identity_holds"] = ExpDerivation[float64], TrialityMatrices[int64], TrialityIdentityHolds[int64]
	ports["quaternion_mul"] = QuaternionMul[float64]
	ports["octonion_mul"] = OctonionMul[float64]
	ports["split_octonion_mul"] = SplitOctonionMul[float64]
<<<<<<< HEAD
	ports["rotate"] = Rotate[float64]
	ports["rotation_to_matrix"] = RotationToMatrix[float64]
	ports["from_axis_angle"] = FromAxisAngle[float64]
	ports["angle_between"] = AngleBetween[float64]
	ports["slerp"] = Slerp[float64]
	ports["mul_interval"], ports["norm_interval"] = IntervalMul, IntervalNorm
	ports["compose_u"], ports["inverse_rotation_u"] = ComposeU[float64], InverseRotationU[float64]
	ports["is_hurwitz"], ports["is_integral_octonion"] = isHurwitz, isIntegralOctonion
	ports["hurwitz_nearest_exact"], ports["octonion_nearest_exact"] = HurwitzNearestExact, OctonionNearestExact
	ports["hurwitz_div_rem_right"], ports["hurwitz_div_rem_left"] = HurwitzDivRemRight, HurwitzDivRemLeft
	ports["octonion_div_rem_right"], ports["octonion_div_rem_left"] = OctonionDivRemRight, OctonionDivRemLeft
=======
	ports["is_hurwitz"], ports["is_integral_octonion"], ports["hurwitz_mul"], ports["hurwitz_norm"] = IsHurwitz, IsIntegralOctonion, HurwitzMul, HurwitzNorm
	ports["integral_octonion_mul"], ports["octonion_norm"], ports["hurwitz_count"], ports["octonion_count"] = IntegralOctonionMul, OctonionNorm, HurwitzCount, OctonionCount
	ports["hurwitz_for_each"], ports["octonion_for_each"], ports["hurwitz_unit"], ports["octonion_unit"] = HurwitzForEach, OctonionForEach, HurwitzUnit, OctonionUnit
	ports["hurwitz_nearest"], ports["hurwitz_nearest_exact"], ports["octonion_nearest"], ports["octonion_nearest_exact"] = HurwitzNearest, HurwitzNearestExact, OctonionNearest, OctonionNearestExact
	ports["hurwitz_div_rem_right"], ports["hurwitz_div_rem_left"], ports["octonion_div_rem_right"], ports["octonion_div_rem_left"] = HurwitzDivRemRight, HurwitzDivRemLeft, OctonionDivRemRight, OctonionDivRemLeft
>>>>>>> a71e2efb3eb39743b247f08397b15072215b7770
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
	addExtraPorts(ports)

	for _, f := range dualFunctions[float64]() {
		ports[f.name] = f.call
	}
	found := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	for _, module := range []string{"cd", "division", "dual", "exp_log", "matrix", "properties", "split_complex", "split_quaternion", "exact", "exact_scalar", "big/mod", "big/ratio", "expression", "interval", "uncertainty", "zero_divisors", "rotation", "fast", "octonion_table", "integral", "octonion_symmetry"} {
		source := strings.SplitN(string(repoFile(t, "src/"+module+".rs")), "#[cfg(test)]", 2)[0]
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			found[match[1]] = true
		}
	}
	checkDeferredGo(t, found, ports)
	scalarRequire(t, len(found) == len(ports), "every nondeferred Rust function has a port")
	for name := range found {
		v, ok := ports[name]
		scalarRequire(t, ok && reflect.TypeOf(v).Kind() == reflect.Func, name)
	}
}

// pendingGoNames lists whole modules deferred under the packet size limit; each name has a documented reason.
func pendingGoNames() map[string]string {
	return map[string]string{
<<<<<<< HEAD
		"check_expression":             "expression",
		"evaluate":                     "expression",
		"left_bracketing":              "expression",
		"right_bracketing":             "expression",
		"balanced_bracketing":          "expression",
		"bracketing_count":             "expression",
		"next_bracketing":              "expression",
		"write_expression":             "expression",
		"parse_expression":             "expression",
		"conj_interval":                "interval",
		"inverse_interval":             "interval",
		"associator_interval":          "interval",
		"evaluate_interval":            "interval",
		"product_all_orders_interval":  "interval",
		"is_zero":                      "interval",
		"std_devs":                     "uncertainty",
		"mul_u":                        "uncertainty",
		"norm_u":                       "uncertainty",
		"inverse_u":                    "uncertainty",
		"div_right_u":                  "uncertainty",
		"div_left_u":                   "uncertainty",
		"exp_u":                        "uncertainty",
		"ln_u":                         "uncertainty",
		"evaluate_u_work_len":          "uncertainty",
		"evaluate_u":                   "uncertainty",
		"rotation_from_matrix":         "rotation",
		"to_axis_angle":                "rotation",
		"from_rotation_vector":         "rotation",
		"to_rotation_vector":           "rotation",
		"from_euler":                   "rotation",
		"to_euler":                     "rotation",
		"mean_rotation":                "rotation",
		"rotate_u":                     "rotation",
		"hurwitz_mul":                  "integral",
		"hurwitz_norm":                 "integral",
		"integral_octonion_mul":        "integral",
		"octonion_norm":                "integral",
		"hurwitz_count":                "integral",
		"octonion_count":               "integral",
		"hurwitz_for_each":             "integral",
		"octonion_for_each":            "integral",
		"hurwitz_unit":                 "integral",
		"octonion_unit":                "integral",
		"hurwitz_nearest":              "integral",
		"octonion_nearest":             "integral",
		"is_zero_divisor_in":           "zero_divisors",
		"annihilator_in":               "zero_divisors",
		"is_zero_divisor_float_in":     "zero_divisors",
		"annihilator_float_in":         "zero_divisors",
		"two_term_zero_divisor_count":  "zero_divisors",
		"two_term_zero_divisor_planes": "zero_divisors",
		"annihilator_angles":           "zero_divisors",
		"zero_divisor_from_octonions":  "zero_divisors",
	}
}

// pendingSymmetryNames lists the functions of the octonion_symmetry module, not yet ported.
func pendingSymmetryNames() []string {
	return []string{
		"derivation_matrix", "is_derivation", "derivation_defect", "is_automorphism",
		"automorphism_defect", "derivation_basis", "automorphism_from_triple",
		"automorphism_from_triple_float", "exp_derivation", "triality_matrices",
		"triality_identity_holds",
=======
		"check_expression":            "expression",
		"evaluate":                    "expression",
		"left_bracketing":             "expression",
		"right_bracketing":            "expression",
		"balanced_bracketing":         "expression",
		"bracketing_count":            "expression",
		"next_bracketing":             "expression",
		"write_expression":            "expression",
		"parse_expression":            "expression",
		"mul_interval":                "interval",
		"conj_interval":               "interval",
		"norm_interval":               "interval",
		"inverse_interval":            "interval",
		"associator_interval":         "interval",
		"evaluate_interval":           "interval",
		"product_all_orders_interval": "interval",
		"is_zero":                     "interval",
		"std_devs":                    "uncertainty",
		"mul_u":                       "uncertainty",
		"norm_u":                      "uncertainty",
		"inverse_u":                   "uncertainty",
		"div_right_u":                 "uncertainty",
		"div_left_u":                  "uncertainty",
		"exp_u":                       "uncertainty",
		"ln_u":                        "uncertainty",
		"evaluate_u_work_len":         "uncertainty",
		"evaluate_u":                  "uncertainty",
		"rotate":                      "rotation",
		"rotation_to_matrix":          "rotation",
		"rotation_from_matrix":        "rotation",
		"from_axis_angle":             "rotation",
		"to_axis_angle":               "rotation",
		"from_rotation_vector":        "rotation",
		"to_rotation_vector":          "rotation",
		"from_euler":                  "rotation",
		"to_euler":                    "rotation",
		"angle_between":               "rotation",
		"slerp":                       "rotation",
		"mean_rotation":               "rotation",
		"rotate_u":                    "rotation",
		"compose_u":                   "rotation",
		"inverse_rotation_u":          "rotation",
>>>>>>> a71e2efb3eb39743b247f08397b15072215b7770
	}
}

func checkDeferredGo(t *testing.T, found map[string]bool, ports map[string]any) {
	t.Helper()
	doc := string(repoFile(t, "docs/go.md"))
	pending := pendingGoNames()
	for name, module := range pending {
		scalarRequire(t, found[name], name)
		_, ported := ports[name]
		scalarRequire(t, !ported && strings.Contains(doc, "`"+name+"`") && strings.Contains(doc, "`"+module+"`"), name+" needs a documented deferral")
		delete(found, name)
	}
}

package algebras

import (
	"go/ast"
	"go/parser"
	"go/token"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// goCoverage maps the C names of the task list (without the prefix rm_algebras_) to the Go function
// that holds them. A Go name that is not in the folder fails the test and is named in the message.
func goCoverage() map[string]string {
	return map[string]string{
		"angle_between": "AngleBetween", "from_axis_angle": "FromAxisAngle", "rotate": "Rotate",
		"rotation_to_matrix": "RotationToMatrix", "slerp": "Slerp",
		"interval_mul": "IntervalMul", "interval_norm": "IntervalNorm", "octonion_table_product": "OctonionTableProduct",
		"compose_u": "ComposeU", "inverse_rotation_u": "InverseRotationU",
		"hurwitz_div_rem_left": "HurwitzDivRemLeft", "hurwitz_div_rem_right": "HurwitzDivRemRight",
		"octonion_div_rem_left": "OctonionDivRemLeft", "octonion_div_rem_right": "OctonionDivRemRight",
		"hurwitz_nearest_exact": "HurwitzNearestExact", "octonion_nearest_exact": "OctonionNearestExact",
		"associator_interval":         "IntervalAssociator",
		"big_ratio_normalize":         "NewBigRatio",
		"big_ratio_quotient":          "BigRatio.ExactDiv",
		"hurwitz_for_each":            "HurwitzForEach",
		"octonion_for_each":           "OctonionForEach",
		"bracketing_length":           "BracketingLength",
		"cd_conj":                     "Conj",
		"cd_mul":                      "Mul",
		"cd_norm":                     "Norm",
		"conj_interval":               "IntervalConj",
		"division_associator":         "Associator",
		"division_commutator":         "Commutator",
		"division_div_left":           "DivLeft",
		"division_div_right":          "DivRight",
		"division_inverse":            "Inverse",
		"division_moufang_left":       "MoufangLeft",
		"division_moufang_middle":     "MoufangMiddle",
		"division_moufang_right":      "MoufangRight",
		"evaluate_interval":           "IntervalEvaluate",
		"interval_inverse":            "IntervalInverse",
		"product_all_orders_interval": "IntervalProductAllOrders",
		"ratio_inverse":               "FractionInverse",
		"ratio_new":                   "NewRatio",
	}
}

// goCoverageExceptions holds the C names without a Go function, each with its reason.
// Each reason is a module that docs/go.md names as deferred, or a C form that has no Rust plain form.
// goCoverageExceptions holds the C names without a Go function, each with its reason.
// Every C name of the task list has a Go function now, so the list is empty.
func goCoverageExceptions() map[string]string { return map[string]string{} }

func goExportedFunctions(t *testing.T) map[string]bool {
	t.Helper()
	found := map[string]bool{}
	for _, file := range must(filepath.Glob("*.go")) {
		if strings.HasSuffix(file, "_test.go") {
			continue
		}
		for _, d := range must(parser.ParseFile(token.NewFileSet(), file, nil, 0)).Decls {
			if fn, ok := d.(*ast.FuncDecl); ok && fn.Name.IsExported() {
				if fn.Recv == nil {
					found[fn.Name.Name] = true
				} else if receiver, ok := fn.Recv.List[0].Type.(*ast.Ident); ok {
					found[receiver.Name+"."+fn.Name.Name] = true
				}
			}
		}
	}
	return found
}

func cHeaderNames(t *testing.T) map[string]bool {
	t.Helper()
	names := map[string]bool{}
	pattern := regexp.MustCompile(`rm_algebras_([a-z0-9_]+)\(`)
	for _, header := range []string{"ricemath_algebras", "ricemath_algebras_exact", "ricemath_algebras_octonion"} {
		for _, m := range pattern.FindAllStringSubmatch(string(repoFile(t, "capi/include/"+header+".h")), -1) {
			names[m[1]] = true
		}
	}
	return names
}

func TestGoCoversTheCHeaderNames(t *testing.T) {
	// Given the C header, when the Go folder is read, then each listed C name has a Go function or a reason.
	header, functions, doc := cHeaderNames(t), goExportedFunctions(t), string(repoFile(t, "docs/go.md"))
	for c, goName := range goCoverage() {
		scalarRequire(t, header[c], "the C header has no "+c)
		scalarRequire(t, functions[goName], "missing Go function "+goName+" for C "+c)
	}
	for c, module := range goCoverageExceptions() {
		scalarRequire(t, header[c], "the C header has no "+c)
		scalarRequire(t, strings.Contains(doc, "`"+module+"`"), c+" needs a documented reason: "+module)
	}
}

func TestCoverageFailsWhenAGoFunctionIsMissing(t *testing.T) {
	// Given a copy of the folder without one function, when the coverage test runs, then it names the function.
	functions := goExportedFunctions(t)
	delete(functions, "Slerp")
	missing := []string{}
	for _, goName := range goCoverage() {
		if !functions[goName] {
			missing = append(missing, goName)
		}
	}
	scalarRequire(t, len(missing) == 1 && missing[0] == "Slerp", missing)
}

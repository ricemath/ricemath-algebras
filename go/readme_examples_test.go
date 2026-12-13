package algebras

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

// readmeExample is one code block of the README with the text block after it.
type readmeExample struct {
	name, code, want string
}

// readmeFence returns the lines of the fenced block that starts at lines[start], without the indent.
func readmeFence(lines []string, start int) (body string, next int) {
	indent := len(lines[start]) - len(strings.TrimLeft(lines[start], " "))
	var kept []string
	i := start + 1
	for ; i < len(lines) && strings.TrimSpace(lines[i]) != "```"; i++ {
		kept = append(kept, strings.TrimPrefix(lines[i], strings.Repeat(" ", indent)))
	}
	return strings.TrimSpace(strings.Join(kept, "\n")), i + 1
}

// readmeExamples pairs each go block with the text block that follows it.
func readmeExamples(doc string) []readmeExample {
	var found []readmeExample
	lines := strings.Split(doc, "\n")
	name, quick := "quick start", 0
	for i := 0; i < len(lines); {
		line := strings.TrimSpace(lines[i])
		switch {
		case strings.HasPrefix(line, "### `"):
			name = strings.Trim(strings.TrimPrefix(line, "### "), "`")
			i++
		case line == "```go":
			var code string
			code, i = readmeFence(lines, i)
			for i < len(lines) && strings.TrimSpace(lines[i]) == "" {
				i++
			}
			if i >= len(lines) || strings.TrimSpace(lines[i]) != "```text" {
				continue
			}
			var want string
			want, i = readmeFence(lines, i)
			label := name
			if strings.HasPrefix(code, "package main") {
				quick++
				label = fmt.Sprintf("program %d", quick)
			}
			found = append(found, readmeExample{label, code, want})
		default:
			i++
		}
	}
	return found
}

func readmeGoCommand(t *testing.T, dir string, args ...string) string {
	t.Helper()
	goTool, err := exec.LookPath("go")
	scalarRequire(t, err == nil, "the go tool is not on the path")
	cmd := exec.Command(goTool, args...) //nolint:gosec // the test runs the go tool with arguments that the test itself builds
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOWORK=off", "GOPROXY=off", "GOTOOLCHAIN=local")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go %s: %v\n%s", strings.Join(args, " "), err, out)
	}
	return string(out)
}

// TestDocsReadmeExamplesRun runs every example of README.md and compares its output with the page.
func TestDocsReadmeExamplesRun(t *testing.T) {
	examples := readmeExamples(docsGoFile(t, "README.md"))
	here := must(os.Getwd())
	dir := t.TempDir()
	module := "module example\n\ngo 1.24\n\nrequire ricemath.com/algebras v0.0.0\n\nreplace ricemath.com/algebras => " + filepath.ToSlash(here) + "\n"
	scalarRequire(t, os.WriteFile(filepath.Join(dir, "go.mod"), []byte(module), 0o600) == nil, "cannot write go.mod")
	var funcs, calls strings.Builder
	sections, programs := 0, 0
	for i, ex := range examples {
		if strings.HasPrefix(ex.code, "package main") {
			sub := filepath.Join(dir, fmt.Sprintf("p%d", programs))
			programs++
			scalarRequire(t, os.MkdirAll(sub, 0o700) == nil, "cannot make folder")
			scalarRequire(t, os.WriteFile(filepath.Join(sub, "main.go"), []byte(ex.code+"\n"), 0o600) == nil, "cannot write program")
			if got := strings.TrimSpace(readmeGoCommand(t, dir, "run", "./"+filepath.Base(sub))); got != ex.want {
				t.Errorf("%s: printed %q; the page shows %q", ex.name, got, ex.want)
			}
			continue
		}
		sections++
		fmt.Fprintf(&funcs, "func ex%d() {\n%s\n}\n\n", i, ex.code)
		fmt.Fprintf(&calls, "\tfmt.Println(\"=== %s\")\n\tex%d()\n", ex.name, i)
	}
	scalarRequire(t, programs == 2, "expected two quick start programs")
	scalarRequire(t, sections == 55, fmt.Sprintf("expected 55 function examples; found %d", sections))
	source := "package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\n\t\"ricemath.com/algebras\"\n)\n\nvar _ = errors.Is\n\n" + funcs.String() + "func main() {\n" + calls.String() + "}\n"
	scalarRequire(t, os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600) == nil, "cannot write examples")
	printed := map[string]string{}
	current := ""
	for _, line := range strings.Split(readmeGoCommand(t, dir, "run", "."), "\n") {
		if name, ok := strings.CutPrefix(line, "=== "); ok {
			current = name
			continue
		}
		printed[current] += line + "\n"
	}
	for _, ex := range examples {
		if strings.HasPrefix(ex.code, "package main") {
			continue
		}
		if got := strings.TrimSpace(printed[ex.name]); got != ex.want {
			t.Errorf("%s: printed %q; the page shows %q", ex.name, got, ex.want)
		}
	}
}

func TestDocsReadmeExampleParserFindsPairs(t *testing.T) {
	doc := "### `F`\n\n- **Example:**\n\n  ```go\n  fmt.Println(1)\n  ```\n\n  ```text\n  1\n  ```\n"
	found := readmeExamples(doc)
	scalarRequire(t, len(found) == 1 && found[0].name == "F" && found[0].code == "fmt.Println(1)" && found[0].want == "1", "parser result differs")
}

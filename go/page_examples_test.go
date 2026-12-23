package algebras

import (
	"context"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

func pageProgram(blocks []string) string {
	var source strings.Builder
	source.WriteString("package main\nimport (\"fmt\"; \"errors\"; \"math/big\"; \"ricemath.com/algebras\")\n")
	for i, block := range blocks {
		if strings.HasPrefix(block, "package main\n") {
			_, block, _ = strings.Cut(block, "func main()")
			fmt.Fprintf(&source, "func page%d() %s\n", i, block)
		} else {
			fmt.Fprintf(&source, "func page%d() {\n%s\n}\n", i, block)
		}
	}
	source.WriteString("func main() {\n")
	for i := range blocks {
		fmt.Fprintf(&source, "fmt.Println(\"--- example %d ---\"); page%d()\n", i, i)
	}
	source.WriteString("}\n")
	return source.String()
}

func pageOutputMismatch(got string, outputs []string) error {
	var want strings.Builder
	for i, output := range outputs {
		fmt.Fprintf(&want, "--- example %d ---\n%s\n", i, output)
	}
	if got != want.String() {
		return fmt.Errorf("page output differs:\ngot:\n%swant:\n%s", got, want.String())
	}
	return nil
}

func TestDocsPageExamples(t *testing.T) {
	// Given page examples, when Go runs them, then every displayed output matches.
	doc := docsGoFile(t, "README.md")
	blocks, outputs := docsBlocks(doc, "go"), docsBlocks(doc, "text")
	if len(blocks) < 59 || len(blocks) != len(outputs) {
		t.Fatalf("each example needs output: %d Go blocks, %d output blocks", len(blocks), len(outputs))
	}
	for i, block := range blocks {
		if strings.HasPrefix(block, "package main\n") {
			got := runPageProgram(t, block)
			if got != outputs[i]+"\n" {
				t.Fatalf("complete program %d: got %q; want %q", i, got, outputs[i])
			}
		}
	}
	got := runPageProgram(t, pageProgram(blocks))
	if err := pageOutputMismatch(got, outputs); err != nil {
		t.Fatal(err)
	}
	outputs[0] = "changed output"
	if pageOutputMismatch(got, outputs) == nil {
		t.Fatal("changed displayed output was accepted")
	}
}

func runPageProgram(t *testing.T, source string) string {
	t.Helper()
	dir := t.TempDir()
	path := filepath.Join(dir, "main.go")
	if err := os.WriteFile(path, []byte(source), 0o600); err != nil {
		t.Fatal(err)
	}
	ctx, cancel := context.WithTimeout(t.Context(), 15*time.Second)
	defer cancel()
	// The command and source path are fixed here; no shell evaluates page text.
	cmd := exec.CommandContext(ctx, "go", "run", "-p=2", "main.go")
	cmd.Dir = dir
	moduleDir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	module := fmt.Sprintf("module pageexample\n\ngo 1.24\nrequire ricemath.com/algebras v0.0.0\nreplace ricemath.com/algebras => %q\n", moduleDir)
	err = os.WriteFile(filepath.Join(dir, "go.mod"), []byte(module), 0o600)
	if err != nil {
		t.Fatal(err)
	}
	cmd.Env = append(os.Environ(), "GOPROXY=off", "GOWORK=off", "GOTOOLCHAIN=local", "GOMAXPROCS=2")
	got, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("page examples: %v\n%s", err, got)
	}
	return string(got)
}

func TestDocsPageFunctionSections(t *testing.T) {
	// Given the API, when reading its page, then each function has a complete section.
	doc := docsGoFile(t, "README.md")
	files := must(filepath.Glob("*.go"))
	for _, file := range files {
		if strings.HasSuffix(file, "_test.go") {
			continue
		}
		tree := must(parser.ParseFile(token.NewFileSet(), file, nil, 0))
		for _, declaration := range tree.Decls {
			fn, ok := declaration.(*ast.FuncDecl)
			if !ok || fn.Recv != nil || !fn.Name.IsExported() {
				continue
			}
			_, section, found := strings.Cut(doc, "\n### "+fn.Name.Name+"\n")
			if !found {
				t.Errorf("missing section %s", fn.Name.Name)
				continue
			}
			section, _, _ = strings.Cut(section, "\n### ")
			section, _, _ = strings.Cut(section, "\n## ")
			for _, label := range []string{"In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"} {
				if !strings.Contains(section, "**"+label+":**") {
					t.Errorf("%s: missing %s", fn.Name.Name, label)
				}
			}
			if !strings.Contains(section, "| Name | Type | Unit | Meaning | Limits |") {
				t.Errorf("%s: missing input table", fn.Name.Name)
			}
		}
	}
}

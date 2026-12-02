package algebras

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func docsRead(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func docsBlocks(text, language string) []string {
	var blocks []string
	for _, part := range strings.Split(text, "```"+language+"\n")[1:] {
		block, _, ok := strings.Cut(part, "```")
		if ok {
			blocks = append(blocks, strings.TrimSpace(block))
		}
	}
	return blocks
}

func docsExampleParts(source string) ([]string, []string) {
	var code, output []string
	for _, part := range strings.Split(source, "// docs:start\n")[1:] {
		body, _, ok := strings.Cut(part, "// docs:end")
		if !ok {
			continue
		}
		var lines []string
		for _, line := range strings.Split(strings.TrimSpace(body), "\n") {
			lines = append(lines, strings.TrimPrefix(line, "\t"))
		}
		code = append(code, strings.Join(lines, "\n"))
		_, after, ok := strings.Cut(part, "// Output:\n")
		if !ok {
			continue
		}
		var printed []string
		for _, line := range strings.Split(after, "\n") {
			line = strings.TrimSpace(line)
			if !strings.HasPrefix(line, "// ") {
				break
			}
			printed = append(printed, strings.TrimPrefix(line, "// "))
		}
		output = append(output, strings.Join(printed, "\n"))
	}
	return code, output
}

func docsExampleMismatch(doc, source string) error {
	code, output := docsExampleParts(source)
	if len(code) != 2 || len(output) != 2 {
		return fmt.Errorf("expected two marked examples with output")
	}
	blocks := docsBlocks(doc, "go")
	for _, example := range code {
		found := false
		for _, block := range blocks {
			found = found || block == example
		}
		if !found {
			return fmt.Errorf("missing Go block:\n%s", example)
		}
	}
	_, after, ok := strings.Cut(doc, "<!-- expected output of go/example_test.go -->\n")
	printed := docsBlocks(after, "text")
	if !ok || len(printed) != 1 {
		return fmt.Errorf("expected one text block after output marker")
	}
	want := strings.Join(output, "\n")
	actualLines, expectedLines := strings.Split(printed[0], "\n"), strings.Split(want, "\n")
	for i := 0; i < max(len(actualLines), len(expectedLines)); i++ {
		actual, expected := "<missing>", "<missing>"
		if i < len(actualLines) {
			actual = actualLines[i]
		}
		if i < len(expectedLines) {
			expected = expectedLines[i]
		}
		if actual != expected {
			return fmt.Errorf("example output line %d: got %q; want %q", i+1, actual, expected)
		}
	}
	return nil
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := docsRead(t, "../docs/go.md")
	source := docsRead(t, "example_test.go")
	if err := docsExampleMismatch(doc, source); err != nil {
		t.Fatal(err)
	}
	for _, heading := range []string{"Status", "Use", "API", "Errors", "Results", "Tests", "Example"} {
		if !strings.Contains(doc, "\n## "+heading+"\n") {
			t.Errorf("missing section %s", heading)
		}
	}
	if strings.Contains(doc, "TODO") {
		t.Error("unfinished document")
	}
	_, output := docsExampleParts(source)
	changed := strings.Replace(doc, output[0], "changed output", 1)
	if err := docsExampleMismatch(changed, source); err == nil || !strings.Contains(err.Error(), "output line 1") {
		t.Fatalf("changed output must report line 1: %v", err)
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := docsRead(t, "../docs/go.md")
	files, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, file := range files {
		if strings.HasSuffix(file, "_test.go") {
			continue
		}
		tree, err := parser.ParseFile(token.NewFileSet(), file, nil, 0)
		if err != nil {
			t.Fatal(err)
		}
		for _, declaration := range tree.Decls {
			fn, ok := declaration.(*ast.FuncDecl)
			if !ok || fn.Recv != nil || !fn.Name.IsExported() || fn.Name.Name == "NewSignature" || fn.Name.Name == "SignatureStandard" {
				continue
			}
			count++
			if !strings.Contains(doc, "`"+fn.Name.Name+"`") {
				t.Errorf("missing Go function %s", fn.Name.Name)
			}
		}
	}
	if count != 55 {
		t.Fatalf("expected the 55 ports checked by TestEveryRustFunctionHasAGoFunction; found %d", count)
	}
}

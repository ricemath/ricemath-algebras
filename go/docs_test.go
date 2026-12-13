package algebras

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"testing"
)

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

func docsExampleParts(source string) (code, output []string) {
	for _, part := range strings.Split(source, "// docs:start\n")[1:] {
		body, _, ok := strings.Cut(part, "// docs:end")
		if !ok {
			continue
		}
		code = append(code, strings.ReplaceAll(strings.TrimSpace(body), "\n\t", "\n"))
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
		if !slices.Contains(blocks, example) {
			return fmt.Errorf("missing Go block:\n%s", example)
		}
	}
	_, after, ok := strings.Cut(doc, "<!-- expected output of go/example_test.go -->\n")
	printed := docsBlocks(after, "text")
	if !ok || len(printed) != 1 {
		return fmt.Errorf("expected one text block after output marker")
	}
	want := strings.Join(output, "\n")
	if printed[0] != want {
		actual, expected := strings.Split(printed[0], "\n"), strings.Split(want, "\n")
		line := 0
		for line < min(len(actual), len(expected)) && actual[line] == expected[line] {
			line++
		}
		return fmt.Errorf("example output line %d differs: got %q; want %q", line+1, printed[0], want)
	}
	return nil
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(must(repoFile(t, "docs/go.md"), error(nil)))
	source := string(must(os.ReadFile("example_test.go")))
	if err := docsExampleMismatch(doc, source); err != nil {
		t.Fatal(err)
	}
	for _, heading := range []string{"Status", "Use", "API", "Errors", "Results", "Tests", "Example"} {
		scalarRequire(t, strings.Contains(doc, "\n## "+heading+"\n"), "missing section "+heading)
	}
	scalarRequire(t, !strings.Contains(doc, "TODO"), "unfinished document")
	_, output := docsExampleParts(source)
	changed := strings.Replace(doc, output[0], "changed output", 1)
	if err := docsExampleMismatch(changed, source); err == nil || !strings.Contains(err.Error(), "output line 1") {
		t.Fatalf("changed output must report line 1: %v", err)
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(must(repoFile(t, "docs/go.md"), error(nil)))
	files := must(filepath.Glob("*.go"))
	count := 0
	for _, file := range files {
		if strings.HasSuffix(file, "_test.go") {
			continue
		}
		tree := must(parser.ParseFile(token.NewFileSet(), file, nil, 0))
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

func docsGoFile(t *testing.T, name string) string {
	t.Helper()
	return string(must(fs.ReadFile(os.DirFS("."), name)))
}

func TestDocsReadmeSections(t *testing.T) {
	doc := docsGoFile(t, "README.md")
	last := -1
	for _, heading := range []string{"# algebras, for Go\n", "\n## Install\n", "\n## Quick start\n", "\n## Functions\n", "\n## Errors\n", "\n## Number types\n", "\n## Accuracy\n", "\n## Release notes\n", "\n## Help\n", "\n## Technical notes\n", "<!-- user-page -->"} {
		at := strings.Index(doc, heading)
		scalarRequire(t, at > last, "missing or misplaced section "+strings.TrimSpace(heading))
		last = at
	}
	badge := "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/algebras.svg)](https://pkg.go.dev/ricemath.com/algebras)"
	scalarRequire(t, strings.Contains(doc, badge), "missing badge")
}

// docsReadmeMismatch compares the README example with the first marked example.
func docsReadmeMismatch(doc, source string) error {
	code, output := docsExampleParts(source)
	blocks, printed := docsBlocks(doc, "go"), docsBlocks(doc, "text")
	if len(blocks) == 0 || len(printed) == 0 {
		return fmt.Errorf("missing go or text block")
	}
	var body []string
	inImport := false
	for _, line := range strings.Split(blocks[0], "\n") {
		switch {
		case inImport:
			inImport = line != ")"
		case strings.HasPrefix(line, "package "), strings.HasPrefix(line, "func main()"), line == "}", line == "":
		case strings.HasPrefix(line, "import ("):
			inImport = true
		case strings.HasPrefix(line, "import "):
		default:
			body = append(body, strings.TrimPrefix(line, "\t"))
		}
	}
	if strings.Join(body, "\n") != code[0] {
		return fmt.Errorf("README example differs from the first marked example:\n%s", strings.Join(body, "\n"))
	}
	if printed[0] != output[0] {
		actual, expected := strings.Split(printed[0], "\n"), strings.Split(output[0], "\n")
		line := 0
		for line < min(len(actual), len(expected)) && actual[line] == expected[line] {
			line++
		}
		return fmt.Errorf("README output line %d differs: got %q; want %q", line+1, printed[0], output[0])
	}
	return nil
}

func TestDocsReadmeHoldsTheExample(t *testing.T) {
	doc, source := docsGoFile(t, "README.md"), docsGoFile(t, "example_test.go")
	if err := docsReadmeMismatch(doc, source); err != nil {
		t.Fatal(err)
	}
	_, output := docsExampleParts(source)
	changed := strings.Replace(doc, output[0], "changed output", 1)
	if err := docsReadmeMismatch(changed, source); err == nil || !strings.Contains(err.Error(), "output line 1") {
		t.Fatalf("changed output must report line 1: %v", err)
	}
}

// docsLink finds a Markdown link; a Go call such as `F[T any](a []T)` has a space in its target and is no link.
var docsLink = regexp.MustCompile(`\[[^\]\n]*\]\(([^)\s]+)\)`)

func TestDocsLinksAreRelativeOrHTTPS(t *testing.T) {
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		text := docsGoFile(t, name)
		for _, match := range docsLink.FindAllStringSubmatch(text, -1) {
			target, _, _ := strings.Cut(match[1], "#")
			if strings.HasPrefix(target, "https://") || target == "" {
				continue
			}
			if _, err := os.Stat(target); err != nil || strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q is not https or a file in go/", name, target)
			}
		}
	}
}

func TestDocsChangelogTopVersion(t *testing.T) {
	text := docsGoFile(t, "CHANGELOG.md")
	_, after, ok := strings.Cut(text, "\n## [")
	scalarRequire(t, ok, "no version entry")
	version, _, _ := strings.Cut(after, "]")
	scalarRequire(t, version == Version, "top version "+version+" differs from "+Version)
	scalarRequire(t, strings.Contains(text, "`go/v<version>`"), "missing tag form")
}

func TestDocsNoReplaceLine(t *testing.T) {
	module := "ricemath.com/" + "algebras"
	old := "github.com/ricemath/ricemath-algebras" + "-rust/go"
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md", "CHANGELOG.md", "go.mod", "doc.go"} {
		text := docsGoFile(t, name)
		for _, line := range strings.Split(text, "\n") {
			scalarRequire(t, !strings.Contains(line, "replace "+module), name+": replace line")
		}
		scalarRequire(t, !strings.Contains(text, old), name+": old module path")
	}
}

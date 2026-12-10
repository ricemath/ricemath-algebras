package algebras

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoRoot returns the parent folder of the folder that holds go.mod, or "" when there is none.
func repoRoot() string {
	dir, err := os.Getwd()
	if err != nil {
		return ""
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			return ""
		}
		dir = parent
	}
}

// repoReporter is the part of testing.TB that the repository helpers use.
type repoReporter interface {
	Helper()
	Fatalf(string, ...any)
	Skipf(string, ...any)
}

// repoStrict is true when a missing repository file is a fault (the gate sets it).
func repoStrict() bool { return os.Getenv("RICEMATH_REPO_TESTS") == "1" }

// repoPresent reports whether rel exists in a clone of the repository.
func repoPresent(rel string) bool {
	root := repoRoot()
	if root == "" {
		return false
	}
	_, err := os.Stat(filepath.Join(root, filepath.FromSlash(rel)))
	return err == nil
}

// repoPath returns the path of rel. A missing path fails (RICEMATH_REPO_TESTS=1) or skips the test.
func repoPath(t repoReporter, rel string) string {
	t.Helper()
	if !repoPresent(rel) {
		if repoStrict() {
			t.Fatalf("%s", rel)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return filepath.Join(repoRoot(), filepath.FromSlash(rel))
}

// repoFile reads a file of the repository; rel is a path from the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		t.Fatalf("%s: %v", rel, err)
	}
	return data
}

// repoDir returns a folder of the repository; rel is a path from the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return os.DirFS(repoPath(t, rel))
}

func TestRepoHelpersSkipOrFail(t *testing.T) {
	t.Setenv("RICEMATH_REPO_TESTS", "")
	if repoPresent("no/such/file.tsv") {
		t.Fatal("unexpected file")
	}
	if repoRoot() != "" && !repoPresent("go/go.mod") {
		t.Skip("go/ is not in a clone of the repository")
	}
}

func TestRepoDirOpens(t *testing.T) {
	if _, err := fs.Stat(repoDir(t, "go"), "go.mod"); err != nil {
		t.Fatal(err)
	}
}

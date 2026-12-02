package algebras

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-algebras-rust/go/internal/fixture"
)

func TestModuleVersion(t *testing.T) {
	manifest, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(manifest), "version = \""+Version+"\"") {
		t.Fatal("version differs from Rust")
	}
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(mod) != "module github.com/ricemath/ricemath-algebras-rust/go\n\ngo 1.24\n" {
		t.Fatal("unexpected module declaration")
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("unexpected go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "a", Reason: "bad length"}
	noValue := &NoValueError{Reason: "overflow"}
	for _, tc := range []struct {
		err, own, other error
		text            string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input a: bad length"},
		{noValue, ErrNoValue, ErrInvalidInput, "no value: overflow"},
	} {
		wrapped := fmt.Errorf("context: %w", tc.err)
		if !errors.Is(wrapped, tc.own) || errors.Is(wrapped, tc.other) || errors.Is(wrapped, errors.New("unrelated")) {
			t.Fatal("incorrect error identity")
		}
		if tc.err.Error() != tc.text {
			t.Fatalf("text: %s", tc.err)
		}
	}
	var gotInvalid *InvalidInputError
	if !errors.As(fmt.Errorf("context: %w", invalid), &gotInvalid) || gotInvalid.Name != "a" || gotInvalid.Reason != "bad length" {
		t.Fatal("invalid input fields lost")
	}
	var gotNoValue *NoValueError
	if !errors.As(fmt.Errorf("context: %w", noValue), &gotNoValue) || gotNoValue.Reason != "overflow" {
		t.Fatal("no value fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	for _, tc := range []struct {
		file    string
		rows    int
		columns string
	}{
		{"exact.tsv", 1387, "function case sig args error o x"},
		{"values.tsv", 982, "function case sig args error o scale k x"},
		{"values_f32.tsv", 971, "function case sig args error o scale k x"},
	} {
		table, err := fixture.Read("../tests/fixtures/" + tc.file)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != tc.rows || !reflect.DeepEqual(table.Columns, strings.Fields(tc.columns)) {
			t.Fatalf("%s: wrong rows or columns", tc.file)
		}
		for i, name := range table.Columns {
			if table.Col(name) != i {
				t.Fatal("column index")
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("missing column")
		}
	}
}

func TestFixtureReaderEdges(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, tc := range []struct {
		text string
		bad  bool
	}{
		{"# comment\na\tb\n1\t2\n# trailing comment\n", false},
		{"a\tb\n1\n", true},
		{"a\tb\n1\t2\t3\n", true},
		{"", true},
		{"# only comment\n", true},
		{"a\tb\n1\t\n", false},
		{"a\n" + strings.Repeat("1", 70000) + "\n", false},
	} {
		if err := os.WriteFile(path, []byte(tc.text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); (err != nil) != tc.bad {
			t.Fatalf("reader error: %v, expected failure %t", err, tc.bad)
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing")); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("open error: %v", err)
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, tc := range []struct {
		text    string
		value   float64
		ok, bad bool
	}{
		{"-", 0, false, false},
		{"1.25", 1.25, true, false},
		{"nan", math.NaN(), true, false},
		{"inf", math.Inf(1), true, false},
		{"-inf", math.Inf(-1), true, false},
		{"bad", 0, false, true},
	} {
		value, ok, err := fixture.Float(tc.text)
		if (err != nil) != tc.bad || ok != tc.ok {
			t.Fatalf("Float(%q): ok=%t err=%v", tc.text, ok, err)
		}
		if ok && !(math.IsNaN(value) && math.IsNaN(tc.value)) && math.Float64bits(value) != math.Float64bits(tc.value) {
			t.Fatalf("Float(%q): wrong value", tc.text)
		}
	}
	values, err := fixture.Floats("1.25;-2.5", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, -2.5}) {
		t.Fatalf("list: %v %v", values, err)
	}
	values, err = fixture.Floats("-", ";")
	if err != nil || len(values) != 0 {
		t.Fatal("absent list")
	}
	for _, text := range []string{"1;bad", "1;-", ""} {
		if _, err := fixture.Floats(text, ";"); err == nil {
			t.Fatalf("accepted malformed list %q", text)
		}
	}
}

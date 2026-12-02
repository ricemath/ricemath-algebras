// Package fixture reads the shared Rust and Go oracle tables.
package fixture

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

// Table holds tab-separated column names and rows.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read loads a table, ignoring comment lines and checking every row width.
func Read(path string) (*Table, error) {
	data, err := os.ReadFile(path) //nolint:gosec // The test caller intentionally selects the fixture path.
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	table := &Table{}
	text := strings.TrimSuffix(string(data), "\n")
	for i, line := range strings.Split(text, "\n") {
		line = strings.TrimSuffix(line, "\r")
		if strings.HasPrefix(line, "#") {
			continue
		}
		if table.Columns == nil {
			if line == "" {
				return nil, fmt.Errorf("fixture %s: missing header", path)
			}
			table.Columns = strings.Split(line, "\t")
			continue
		}
		row := strings.Split(line, "\t")
		if len(row) != len(table.Columns) {
			return nil, fmt.Errorf("fixture %s line %d: got %d fields, want %d", path, i+1, len(row), len(table.Columns))
		}
		table.Rows = append(table.Rows, row)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture %s: missing header", path)
	}
	return table, nil
}

// Col returns the index of name, or -1 when absent.
func (t *Table) Col(name string) int {
	for i, column := range t.Columns {
		if column == name {
			return i
		}
	}
	return -1
}

// Float parses a scalar, with '-' denoting an absent value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	if err != nil {
		return 0, false, fmt.Errorf("fixture float %q: %w", field, err)
	}
	return v, true, nil
}

// Floats parses a separated list; '-' denotes an absent list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, part := range fields {
		v, ok, err := Float(part)
		if err != nil {
			return nil, err
		}
		if !ok {
			return nil, fmt.Errorf("fixture list: absent component %d", i)
		}
		values[i] = v
	}
	return values, nil
}

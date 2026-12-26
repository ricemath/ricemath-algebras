package algebras

// Octonion multiplication tables: table 0 is the index doubling of the crate, table 1 the cycling
// triples (i, i+1, i+3) modulo 7. Each table lists seven oriented triples of the units 1 to 7.

// octonionTriples returns the oriented triples of a table, or false for an unknown table.
func octonionTriples(table int32) ([7][3]int, bool) {
	switch table {
	case 0:
		var out [7][3]int
		sig, sigErr := NewSignature([]int8{-1, -1, -1})
		if sigErr != nil {
			return out, false
		}
		for n, p := range [7][2]int{{1, 2}, {1, 4}, {1, 6}, {2, 4}, {2, 5}, {3, 4}, {3, 5}} {
			a, b := p[0], p[1]
			if s, _, e := BasisProduct(sig, a, b); e == nil && s > 0 {
				out[n] = [3]int{a, b, a ^ b}
			} else {
				out[n] = [3]int{b, a, a ^ b}
			}
		}
		return out, true
	case 1:
		return [7][3]int{{1, 2, 4}, {2, 3, 5}, {3, 4, 6}, {4, 5, 7}, {5, 6, 1}, {6, 7, 2}, {7, 1, 3}}, true
	}
	return [7][3]int{}, false
}

// OctonionTableProduct returns the product e_i e_j of the table (0 doubling, 1 cycling) as sign * e_index.
// A table other than 0 or 1, or i or j above 7, gives InvalidInputError.
func OctonionTableProduct(table int32, i, j int) (sign int8, index int, err error) {
	triples, ok := octonionTriples(table)
	if !ok {
		return 0, 0, &InvalidInputError{Name: "table", Reason: "must be 0 or 1"}
	}
	if i < 0 || i >= 8 {
		return 0, 0, &InvalidInputError{Name: "i", Reason: "must be below 8"}
	}
	if j < 0 || j >= 8 {
		return 0, 0, &InvalidInputError{Name: "j", Reason: "must be below 8"}
	}
	switch {
	case i == 0:
		return 1, j, nil
	case j == 0:
		return 1, i, nil
	case i == j:
		return -1, 0, nil
	}
	for _, t := range triples {
		for r := 0; r < 3; r++ {
			p, q, s := t[r], t[(r+1)%3], t[(r+2)%3]
			if p == i && q == j {
				return 1, s, nil
			}
			if q == i && p == j {
				return -1, s, nil
			}
		}
	}
	return 0, 0, &InvalidInputError{Name: "triples", Reason: "a pair of units is in no triple"}
}

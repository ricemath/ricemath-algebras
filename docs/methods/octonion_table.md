# Methods of the table functions of src/octonion_table.rs

Written from the code and the module doc. No source text was read; a function with no full derivation stays in `docs/missing-citations.txt`.

## OctonionTable::new

**What it calculates:** a table from seven oriented triples.

**Steps the code does:** stores the triples; nothing is checked.

**Range and errors:** Range: use `validate` before use.

**Definition:** a table is its seven oriented triples.

## OctonionTable::triples

**What it calculates:** the seven oriented triples.

**Steps the code does:** returns the stored array.

**Range and errors:** none beyond the input rules of the module.

**Definition:** the accessor of the stored triples.

## OctonionTable::product

**What it calculates:** the product `e_i e_j` as `(sign, index)`.

**Steps the code does:** builds the full table; for `i = 0` or `j = 0` gives the other unit; for `i = j` gives `-1`; else finds the triple of the pair and reads the sign from its orientation.

**Range and errors:** Errors: InvalidInput for an index above 7 or a table that is not a full table.

**Definition:** the rule of the module doc: `e_a e_b = e_c`, `e_b e_c = e_a`, `e_c e_a = e_b`, the reversed products have the opposite sign, `e_i e_i = -1`.

## OctonionTable::validate

**What it calculates:** a proof that the table is an octonion algebra.

**Steps the code does:** builds the full table (every pair in exactly one triple); checks that the associator of every three units changes sign when two arguments are swapped.

**Range and errors:** Errors: InvalidInput when a check fails.

**Source:** none read; written here from the definition of an alternative algebra; a test counts the 480 valid tables of the 3840.

## OctonionTable::to_crate

**What it calculates:** an element of this table in the convention of the crate.

**Steps the code does:** finds the isomorphism by a search over the images of three generating units, checking the product on all pairs; maps each coefficient with its sign and index.

**Range and errors:** Errors: InvalidInput for a bad length or an invalid table; NoValue on overflow.

**Source:** none read; the search is written here and checked on all pairs.

## OctonionTable::from_crate

**What it calculates:** the inverse of `to_crate`.

**Steps the code does:** applies the inverse of the same map (the signs are their own inverse).

**Range and errors:** Errors as `to_crate`.

**Source:** none read; written here, a test checks the round trip.

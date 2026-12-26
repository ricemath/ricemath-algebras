# Methods of the property tests of src/properties.rs

Written from the code and the module doc. No source text was read; a function with no full derivation stays in `docs/missing-citations.txt`.

## is_commutative

**What it calculates:** whether `x y = y x` for all elements.

**Steps the code does:** checks `s(i, j) == s(j, i)` for all basis pairs and stops at the first failure.

**Range and errors:** Range: signatures of 0 to 6 levels.

**Source:** none read; the basis is enough because each rule is multilinear (stated in the module doc); that argument is not derived in full here.

## is_associative

**What it calculates:** whether `(x y) z = x (y z)` for all elements.

**Equation:** `A(i, j, k) = s(i, j) s(i ^ j, k) - s(j, k) s(i, j ^ k)`.

**Steps the code does:** checks `A(i, j, k) == 0` for all basis triples.

**Range and errors:** Range: signatures of 0 to 6 levels; cost `n^3`.

**Source:** none read; the basis is enough because each rule is multilinear (stated in the module doc); that argument is not derived in full here.

## is_alternative

**What it calculates:** whether `(x x) y = x (x y)` and `y (x x) = (y x) x`.

**Steps the code does:** checks `A(i, j, k) + A(j, i, k) == 0` and `A(k, i, j) + A(k, j, i) == 0` for all triples.

**Range and errors:** Range: signatures of 0 to 6 levels.

**Source:** none read; the basis is enough because each rule is multilinear (stated in the module doc); that argument is not derived in full here.

## is_flexible

**What it calculates:** whether `(x y) x = x (y x)`.

**Steps the code does:** checks `A(i, j, k) + A(k, j, i) == 0` for all triples.

**Range and errors:** Range: signatures of 0 to 6 levels.

**Source:** none read; the basis is enough because each rule is multilinear (stated in the module doc); that argument is not derived in full here.

## is_composition

**What it calculates:** whether `N(x y) = N(x) N(y)`.

**Steps the code does:** checks `w(i ^ j) s(i, j)^2 == w(i) w(j)` for all pairs, and the cross terms `w(i ^ j) s(i, j) s(i2, j2) + w(i ^ j2) s(i, j2) s(i2, j) == 0` for `i < i2`, `j < j2`, `i ^ i2 == j ^ j2`.

**Range and errors:** Range: signatures of 0 to 6 levels.

**Source:** none read; the basis is enough because each rule is multilinear (stated in the module doc); that argument is not derived in full here.

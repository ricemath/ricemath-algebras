# Methods of the matrix and zero-divisor functions of src/matrix.rs

Written from the code and the module doc. No source text was read; a function with no full derivation stays in `docs/missing-citations.txt`.

## left_mul_matrix

**What it calculates:** the matrix `L_a` with `a x = L_a x`.

**Equation:** `L[k][j] = s(k ^ j, j) a_(k ^ j)`.

**Steps the code does:** for each row `k` and column `j` writes `s(k ^ j, j) a_(k ^ j)` with checked negation.

**Range and errors:** Errors: InvalidInput for a wrong length, a non-finite coefficient or a short `out`; NoValue for an overflow.

**Definition:** the matrix of the map `x -> a x`; the entry follows from the product rule of `cd::mul`, `e_i e_j = s(i, j) e_(i ^ j)`.

## right_mul_matrix

**What it calculates:** the matrix `R_a` with `x a = R_a x`.

**Equation:** `R[k][j] = s(j, k ^ j) a_(k ^ j)`.

**Steps the code does:** for each row `k` and column `j` writes `s(j, k ^ j) a_(k ^ j)` with checked negation.

**Range and errors:** As `left_mul_matrix`.

**Definition:** the matrix of the map `x -> x a`; the entry follows from the product rule of `cd::mul`.

## cross7

**What it calculates:** the cross product of two vectors of seven dimensions.

**Steps the code does:** puts `u` and `v` in the imaginary places of two octonions, multiplies them with `cd::mul` and takes the imaginary part.

**Range and errors:** Errors: InvalidInput for a non-finite coefficient; NoValue for overflow.

**Definition:** `u x v` is the imaginary part of `(0, u)(0, v)` in the standard octonions.

## two_term_zero_divisors

**What it calculates:** the ordered pairs `(e_i + s e_j)(e_k + t e_l) = 0`.

**Steps the code does:** loops over `i, j, s, k, l, t` in that order (`i < j`, `k < l`, signs 1 and -1), expands the product with the basis signs and records each pair whose four terms cancel.

**Range and errors:** Range: returns the count; `out` takes as many as it can hold.

**Source:** none read; the search is exact by the basis signs.

## is_zero_divisor_pair

**What it calculates:** whether two nonzero elements have the product zero.

**Steps the code does:** checks the lengths and the coefficients; either operand zero gives false; computes `a b` with `cd::mul` and tests all components for exact zero.

**Range and errors:** Errors: InvalidInput; NoValue for overflow.

**Derivation:** The definition of a zero-divisor pair is a != 0, b != 0, a b=0. The product is computed with `cd::mul` in exact arithmetic (checked i64), and the pair is accepted when each of the n components is exactly 0. There is no approximation, so the answer is the definition applied to the exact product.


## zero_divisor_quartic

**What it calculates:** the quartic `D2` of a sedenion.

**Equation:** `D2 = N^2 - 4 (|a|^2 |b|^2 - (a . b)^2)`.

**Steps the code does:** computes `N` (squared norm of 16 coefficients), `|a|^2`, `|b|^2` and `a . b` of the two halves with checked arithmetic.

**Range and errors:** Range: a nonzero `v` is a zero divisor exactly when `D2 = 0`. Errors: NoValue on overflow.

**Source:** none read; the quartic and the determinant are derived in the code comments and tested exactly. No full derivation is written here yet.

## left_determinant

**What it calculates:** the determinant of the left multiplication matrix.

**Equation:** `det L_v = N^4 D2^2`.

**Steps the code does:** computes `N` and `D2` and returns `N^4 D2^2` (the code and the exact tests show the square, not `N^4 D2`).

**Range and errors:** Errors: NoValue on overflow.

**Source:** none read; the quartic and the determinant are derived in the code comments and tested exactly. No full derivation is written here yet.

## is_zero_divisor

**What it calculates:** whether a sedenion is a nonzero zero divisor.

**Steps the code does:** gives false for zero; else tests `zero_divisor_quartic` for 0.

**Range and errors:** Range: exact for `i64`, `Ratio` and `Surd`. Errors: NoValue on overflow.

**Source:** none read; the quartic and the determinant are derived in the code comments and tested exactly. No full derivation is written here yet.

## is_zero_divisor_float

**What it calculates:** a three-way zero-divisor test for floats.

**Steps the code does:** computes the interval of `D2` with interval arithmetic; `Yes` only when it is exactly `[0, 0]` and `v` is not zero; `No` when `v` is zero or the interval excludes 0; else `Unknown`.

**Range and errors:** Errors: InvalidInput for non-finite input.

**Source:** none read; the quartic and the determinant are derived in the code comments and tested exactly. No full derivation is written here yet.

## annihilator

**What it calculates:** a basis of all `w` with `v w = 0`.

**Steps the code does:** builds `L_v`; runs Bareiss Gauss-Jordan elimination (every division exact); reads the null space from the pivot rows.

**Range and errors:** Range: 4 vectors for a nonzero zero divisor, 0 for other nonzero `v`. Errors: NoValue on overflow.

**Derivation:** Same argument as [annihilator_in](zero_divisors.md#annihilator_in): v w=0 is linear in w, so the solutions are the null space of L_v; fraction-free Gauss-Jordan elimination (exact divisions by Sylvester's identity) gives the rank and one basis vector for each free column. For a sedenion a nonzero zero divisor has a null space of dimension 4 and any other nonzero v has 0, a fact that the code does not use; it returns the dimension that the elimination finds.


## annihilator_float

**What it calculates:** an orthonormal basis of all `w` with `v w = 0`, for floats.

**Steps the code does:** builds `L_v`; adds candidates with Gram-Schmidt in two passes; stops at a residual under the cut `1024 eps |v|`.

**Range and errors:** Range: finite `v`. Errors: InvalidInput for non-finite input.

**Derivation:** Row k of L_v holds the coefficients of component k of v w, so L_v w=0 if and only if every row is orthogonal to w, that is w lies in the orthogonal complement of the row space. The code runs Gram-Schmidt with two passes (the second pass removes the rounding loss of the first) over the 16 rows and keeps a row as a new orthonormal vector only when the part left after removal of the earlier vectors is above the cut 1024 eps |v|; a row below the cut counts as dependent (a perturbation E of a matrix moves each singular value by at most |E| (Weyl), so a cut of the size of the rounding error does not change the rank in a clear case). The rank r is the number of kept vectors. The code then completes the orthonormal basis with unit vectors by the same Gram-Schmidt step; the 16-r added vectors are orthogonal to all rows and form an orthonormal basis of the null space. The result is a numerical null space for the stated cut, not a proof of exact zero.


## zero_divisor_planes

**What it calculates:** the 42 coordinate planes `(i, j)` of the 84 two-term zero divisors.

**Steps the code does:** returns the fixed list in the order of `two_term_zero_divisors`.

**Range and errors:** none beyond the input rules of the module.

**Source:** none read; the list is the exact result of `two_term_zero_divisors`.

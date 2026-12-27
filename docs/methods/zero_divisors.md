# Methods of src/zero_divisors.rs

For an element `v` of a Cayley-Dickson algebra of dimension `n`, the matrix of left (or right) multiplication has the entry `sign(k, j) v_(k xor j)` at row `k`, column `j`, with `sign` from `cd::sign` (for the right side the arguments are swapped). `v` is a zero divisor of that side when this matrix is singular. `Side` selects Left or Right.

## zero_divisor_work_len

**What it calculates:** the length of the work buffer of the functions of this module.

**Equation:** `2^(2 levels)`, that is `dim * dim`.

**Steps the code does:** the shift `1 << (2 * levels)`.

**Range and errors:** no error.

**Definition:** the work buffer holds the `dim x dim` multiplication matrix.

## is_zero_divisor_in

**What it calculates:** whether a nonzero `v` is a zero divisor of one side, exactly.

**Steps the code does:** checks `v` has `dim` entries and is valid (InvalidInput `v`), and `work` has `dim * dim` entries; fills the matrix; a zero `v` gives false; runs fraction-free Gauss-Jordan elimination (Bareiss): the pivot is the first nonzero entry of a column at or below the current row, rows are swapped, each other row entry becomes `(pivot * x - a * y) / previous pivot` with checked exact multiply, subtract and divide; the result is true when the rank is below `dim`.

**Range and errors:** exact scalars (`i64` and others of `ExactScalar`); overflow is NoValue; a zero element is not a zero divisor.

**Derivation:** A nonzero v is a zero divisor of one side if and only if there is a nonzero w with v w=0, that is the null space of L_v (linear in w) is not zero, that is rank L_v < dim. The elimination of [annihilator_in](#annihilator_in) gives the rank exactly (Sylvester's identity: each division is exact, the row space is unchanged, the rank is the number of pivots). The function returns true when the rank is below dim, and false for v=0 by the definition.


## annihilator_in

**What it calculates:** a basis of the vectors `x` with `v x = 0` (left side; the other side for Right), as exact integer vectors.

**Steps the code does:** fills the matrix and eliminates as `is_zero_divisor_in`; the free columns `f` (not pivot columns) each give one basis vector with entry `d` (the last pivot) at `f` and `-work[r][f]` at the pivot column of row `r`; writes them to `out` (a slot is written only when it fits) and returns the count.

**Range and errors:** the errors of the fill and of the elimination. A zero `v` gives the full space.

**Derivation:** The condition v w = 0 is linear in w (the product is bilinear): L_v w=0 with L_v the matrix of left multiplication (right for the other side). The solution set is the null space of L_v. Fraction-free (Bareiss) Gauss-Jordan elimination with the update (p x - a y)/p_prev: by Sylvester's identity each entry after step k is a minor of order k+1 of the starting matrix, so each division is exact over the whole numbers and the row space is not changed (each step multiplies a row by p and subtracts a multiple of the pivot row, with p != 0). The rank is the number of pivots. For each free column f the vector with d (the last pivot) at f and -work[r][f] at the pivot column of row r solves the reduced system: row r reads d x_pivot + work[r][f] x_f=0 (rows are diagonal in the pivots, each with value d). These vectors are independent (one free column each), and their count is dim minus rank, so they are a basis of the null space. A zero v gives L_v=0 and the whole space.


## is_zero_divisor_float_in

**What it calculates:** a three-valued test (Yes, No, Unknown) for float `v`.

**Steps the code does:** checks `v` and `work`; fills the matrix; a zero `v` gives No; the tolerance is `tol = max|entry| * eps * 16 n`; Gauss-Jordan elimination with row pivoting on the largest entry, a pivot at or below `tol` is rejected; with full rank the answer is No if the smallest accepted pivot is above `1024 tol`, else Unknown; with lower rank it is Yes if `1024 * (largest rejected pivot)` is below the smallest accepted pivot, else Unknown.

**Range and errors:** finite `v`. The factor 1024 and the tolerance are choices of the code, not published values.

**Derivation:** A nonzero v is a zero divisor of the side if and only if the matrix L of that side is singular (L w=0 is linear in w). The code runs a float elimination with pivoting on L and gets the rank, the least accepted pivot `smallest` and the largest rejected candidate `rejected`; tol is the rounding scale of the matrix. Rank n and smallest > 1024 tol: every pivot is far above the rounding error (a perturbation E moves a singular value by at most |E| (Weyl)), so the answer is No. Rank below n and 1024 rejected < smallest: the rejected candidates are below the rounding error and the accepted pivots are far above it, so the matrix is within rounding error of a matrix of lower rank, and the answer is Yes for that bound. Any other case is Unknown. A zero v is No by the definition. Yes and No are numerical results for the stated bound; the exact test is [is_zero_divisor_in](#is_zero_divisor_in).


## annihilator_float_in

**What it calculates:** an orthonormal basis of the annihilator of float `v`.

**Steps the code does:** fills the matrix; eliminates as `is_zero_divisor_float_in`; builds one basis vector for each free column as in `annihilator_in` (entry 1, negated reduced entries); orthogonalizes each vector against the earlier ones twice (Gram-Schmidt with re-orthogonalization); divides by its length; a zero length is NoValue.

**Range and errors:** NoValue for a degenerate basis. The count is the number of free columns.

**Derivation:** Same argument as [annihilator_float](matrix.md#annihilator_float), with the matrix of the signature and the side: L w=0 if and only if each row is orthogonal to w; Gram-Schmidt on the rows gives the row space up to the cut, the completion with unit vectors gives an orthonormal basis of its orthogonal complement, the numerical null space. The cut is a multiple of the rounding unit (Weyl: a perturbation E moves a singular value by at most |E|).


## two_term_zero_divisor_count

**What it calculates:** the number of elements with two nonzero terms that are zero divisors, and the number of their planes, in the standard algebra of `levels` doublings.

**Steps the code does:** builds the standard signature (InvalidInput for `levels` above 6); for each pair of basis indices `i < j` and each sign `s`, searches the pairs `k < l` and signs `t` (other than the same pair) for which the four products `e_i e_k`, `t e_i e_l`, `s e_j e_k`, `s t e_j e_l` cancel in sum; marks the element if one exists; counts marked elements and pairs with a mark.

**Range and errors:** `levels` 0 to 6.

**Source:** the code counts; no closed formula was found. The counts for dimensions 16, 32 and 64 are written in the module notes and were found by the enumeration; they are not from a source.

## two_term_zero_divisor_planes

**What it calculates:** the index pairs `[i, j]` of the planes counted by `two_term_zero_divisor_count`.

**Steps the code does:** the same marking; writes each marked pair `[idx / 64, idx % 64]` into `out` while it has room; returns the number of pairs.

**Range and errors:** `levels` 0 to 6; the return value may be larger than `out.len()`.

**Source:** as `two_term_zero_divisor_count`.

## annihilator_angles

**What it calculates:** the 4 principal angles between the annihilators of two sedenion zero divisors, ascending.

**Equation:** the cosines are the singular values of `M = A B^T`; the sines are the singular values of `R = B - M^T A`.

**Steps the code does:** `out` needs 4 entries; for each input, `is_zero_divisor_float` No gives InvalidInput, and `annihilator_float` must return 4 vectors (else NoValue); builds the columns of `M` and of `R`; one-sided Jacobi rotations (at most 60 sweeps, else NoValue) make the columns of `M` orthogonal and apply the same rotations to `R`; angle `i` is `atan2(|R column i|, |M column i|)`; sorts ascending.

**Range and errors:** sedenions only, both inputs zero divisors.

**Derivation:** Let A and B (4 x 16) have orthonormal rows that span the two 4-dimensional subspaces. The principal angles are defined by cos theta_i = the singular values of M=A B^T: the largest cosine is the largest inner product of a unit vector of one subspace with a unit vector of the other, and each next one is the largest inner product in the orthogonal complement of the earlier maximisers; the singular value decomposition of M solves this. The projection of the rows of B on the span of A is M^T A, so R=B-M^T A is the part of B outside A. For a right singular vector u of M, |M u|=cos theta and |u|^2=|(M^T A) part|^2+|R u|^2 gives |R u|^2=1-cos^2 theta, so |R u|=sin theta. The code makes the columns of M orthogonal by one-sided Jacobi rotations and applies the same rotations to R, so column i has |M_i|=cos theta_i and |R_i|=sin theta_i; angle i=atan2(|R_i|,|M_i|), stable for small and large angles. The angles are sorted ascending.


## zero_divisor_from_octonions

**What it calculates:** the sedenion `(a, b)` of two orthonormal imaginary octonions.

**Steps the code does:** needs `a` and `b` of 7 entries and `out` of 16 (InvalidInput); checks finite and orthonormal within `1024 eps`; writes `a` to entries 1 to 7 and `b` to entries 9 to 15; the other entries are 0.

**Range and errors:** InvalidInput for a wrong length, a non-finite value or vectors that are not orthonormal.

**Source:** the doc comment gives `D2 = 0` for `N = 2` and `|a|^2 |b|^2 - (a.b)^2 = 1`; the formula for `D2` is stated by the module notes and is not derived here.

# Methods of the symmetry functions of src/octonion_symmetry.rs

Written from the code and the module doc. No source text was read; a function with no full derivation stays in `docs/missing-citations.txt`.

## derivation_matrix

**What it calculates:** the matrix of the derivation `D(x) = [[a, b], x] - 3 [a, b, x]`.

**Equation:** `D(x) = [[a, b], x] - 3 [a, b, x]`.

**Steps the code does:** for each unit `e_j` forms the commutator and the associator with `cd::mul` and writes the result as column `j`.

**Range and errors:** Errors: InvalidInput for non-finite input; NoValue on overflow.

**Source:** none read; the method is derived in the module doc and tested exactly on the basis; no full derivation is written here yet.

## is_derivation

**What it calculates:** whether a matrix obeys `M(x y) = M(x) y + x M(y)`.

**Steps the code does:** for the 64 basis pairs forms the gap and tests every component for exact zero.

**Range and errors:** Errors: NoValue on overflow.

**Definition:** a derivation is a linear map with `M(x y) = M(x) y + x M(y)`; the rule is bilinear, so the basis pairs are enough.

## derivation_defect

**What it calculates:** the largest absolute gap of the derivation rule.

**Steps the code does:** forms the gap for the 64 basis pairs and takes the largest absolute component.

**Range and errors:** Errors: NoValue for a non-finite result.

**Definition:** the defect is `max |M(e_i e_j) - M(e_i) e_j - e_i M(e_j)|`.

## is_automorphism

**What it calculates:** whether a matrix obeys `M(x y) = M(x) M(y)`.

**Steps the code does:** for the 64 basis pairs forms the gap and tests every component for exact zero.

**Range and errors:** Errors: NoValue on overflow.

**Definition:** an automorphism obeys `M(x y) = M(x) M(y)`; the test does not test invertibility.

## automorphism_defect

**What it calculates:** the largest absolute gap of the automorphism rule.

**Steps the code does:** forms the gap for the 64 basis pairs and takes the largest absolute component.

**Range and errors:** Errors: NoValue for a non-finite result.

**Definition:** the defect is `max |M(e_i e_j) - M(e_i) M(e_j)|`.

## derivation_basis

**What it calculates:** 14 derivations that span all derivations.

**Steps the code does:** returns `derivation_matrix` for 14 fixed pairs of imaginary units.

**Range and errors:** none beyond the input rules of the module.

**Source:** none read; a test finds rank 14 by exact elimination.

## automorphism_from_triple

**What it calculates:** the automorphism that sends `e_1`, `e_2`, `e_4` to a basic triple.

**Steps the code does:** checks the ten conditions with equality; builds the images of the other units from the words `e_1 e_2`, `e_1 e_4`, `e_2 e_4`, `(e_1 e_2) e_4` of `u1`, `u2`, `u3`.

**Range and errors:** Errors: InvalidInput when the triple is not basic; NoValue on overflow.

**Source:** none read; the method is derived in the module doc and tested exactly on the basis; no full derivation is written here yet.

## automorphism_from_triple_float

**What it calculates:** the same with a tolerance, for floats.

**Steps the code does:** as `automorphism_from_triple`, with each condition allowed to be off by `tol`.

**Range and errors:** Range: the defect of the result is of order `tol`. Errors: InvalidInput for a triple off by more than `tol` or a negative `tol`.

**Source:** none read; the method is derived in the module doc and tested exactly on the basis; no full derivation is written here yet.

## exp_derivation

**What it calculates:** the exponential of a derivation matrix and its defect.

**Equation:** `exp(D) = (sum_{m=0..23} (D / 2^s)^m / m!)^(2^s)`.

**Steps the code does:** scales by a power of 2 so that the norm is at most 1/2, sums 24 Taylor terms, squares back, and returns `automorphism_defect` of the result.

**Range and errors:** Range: the truncation is below 1e-30 of the size. Errors: NoValue for a non-finite result.

**Source:** none read; the method is derived in the module doc and tested exactly on the basis; no full derivation is written here yet.

## triality_matrices

**What it calculates:** the matrices `[L, R, B]` of `x -> u x`, `x -> x u`, `x -> u x u`.

**Steps the code does:** builds `L` and `R` as in `matrix`, and `B` as their product.

**Range and errors:** Errors: InvalidInput for non-finite input; NoValue.

**Definition:** `L = (x -> u x)`, `R = (x -> x u)`, `B = (x -> u x u)`; `B = L R` because the octonions are flexible.

## triality_identity_holds

**What it calculates:** whether `u (x y) u = (u x)(y u)` for given octonions.

**Steps the code does:** computes both sides with `cd::mul` and compares for exact equality.

**Range and errors:** Errors: NoValue on overflow.

**Definition:** the function tests the stated identity on the given values; that it holds for every octonion is a Moufang identity.

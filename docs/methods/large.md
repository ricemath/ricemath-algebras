# Methods of src/large.rs

Elements have `N = 2^n` coefficients (`n` from 1 to 12). `gammas` holds the `n` gammas, level 1 first, each -1 or 1 (0 is InvalidInput). The coefficient types are `i64`, `f32` and `f64`; every operation is checked and an overflow is NoValue. The fast method is from Lemley (arXiv 2609.11588v5, as the module doc and `spec/large.yaml` say); it was read only through the task text of an earlier row, so the register records it as not read.

## large_work_len

**What it calculates:** the length of the `work` slice that `mul_large` needs.

**Equation:** 0 unless `N` is a power of 2 from 2 to 4096; `2N` for `N < 8`; else `2N + 6 (N/2) + sum over k = 3 .. n-1 of 4 * 2^(k-1)`.

**Steps the code does:** the range check; the level count by `trailing_zeros`; the sum.

**Range and errors:** returns 0 for an invalid `N`.

**Definition:** the length is the room that the recursion of this module takes from `work`, as the code lays it out.

## mul_large

**What it calculates:** the product `a b` of two elements.

**Steps the code does:** `run` with the automatic method: checks the gammas, the lengths of `a`, `b`, `out` and `work` (at least `large_work_len(N)`); for `N <= 4` the direct recursion (`mul_large_direct`), else the fast recursion (`mul_large_fast`).

**Range and errors:** InvalidInput for a bad length or gamma; NoValue for overflow or an odd integer at a halving.

**Source:** see `mul_large_fast` and `mul_large_direct`.

## mul_large_fast

**What it calculates:** the product by the quasilinear method.

**Equation:** `x y = (p q - <X, Y>) + p Y + q X + C(X, Y)`, `C = (X Y - Y X) / 2`, with `<x, y> = sum w_j x_j y_j`, `w_0 = 1`, `w_k = (w_(k-1), -m_k w_(k-1))`.

**Steps the code does:** `run` with the fast method: the commutator part of level `n` takes two calls of level `n - 1`; below that, complex products with 3 real multiplications; each halving is exact for integers (an odd value is NoValue).

**Range and errors:** a partial sum may overflow `i64` although the result fits (NoValue); float rounding error is larger than that of the direct method.

**Source:** Lemley, arXiv 2609.11588v5, Proposition 2.4, Theorem 3.3, Corollary 3.4: not read by this register (`read: none`).

## mul_large_direct

**What it calculates:** the product by the doubling rule `(a, b)(c, d) = (a c + m d* b, d a + b c*)`.

**Steps the code does:** checks the gammas and lengths; `direct_core` applies the rule recursively and takes `N^2` coefficient multiplications.

**Range and errors:** InvalidInput for a bad length or gamma; overflow is NoValue.

**Definition:** the product in the algebra of the gammas is the doubling rule applied level by level.

## conj_large

**What it calculates:** the conjugate.

**Equation:** `a_0` stays, every other coefficient changes sign.

**Steps the code does:** checks the gammas and lengths; copies the first value; negates the others with a check.

**Range and errors:** negating the smallest `i64` is NoValue.

**Definition:** the conjugate is the real part minus the imaginary part by definition.

## norm_large

**What it calculates:** the quadratic norm `N(a) = sum w_j a_j^2`.

**Steps the code does:** checks the gammas and length; for each coefficient a checked square, added when the sign `w_j` is positive and subtracted when it is negative.

**Range and errors:** overflow is NoValue.

**Definition:** the norm is `a a*`, the weighted sum of squares with the weights `w_j` of the gammas, as the module doc gives it.

## large_fast_multiplication_count

**What it calculates:** the number of real multiplications of the fast method.

**Equation:** `1 + 3 (n - 1) + C(gammas)`, with `C` counted by the recursion of the code (`6 (2^(n-1) - 1)` times 1 or 3 plus one or two calls of the lower level).

**Steps the code does:** checks the gammas; the sum; a test in the code compares it with a measured count.

**Range and errors:** InvalidInput for bad gammas.

**Source:** Lemley (not read by this register). The formula is the count of the code's own recursion.

## large_multiplication_count

**What it calculates:** the number of multiplications of `mul_large`.

**Steps the code does:** checks the gammas; `N^2` for `N <= 4` (the direct method), else `large_fast_multiplication_count`.

**Range and errors:** InvalidInput for bad gammas.

**Definition:** the count is that of the method that `mul_large` chooses.

# Methods of the interval functions of src/interval.rs

Written from the code and the module doc. No source text was read; a function with no full derivation stays in `docs/missing-citations.txt`.

## Interval::new

**What it calculates:** the interval `[lo, hi]`.

**Steps the code does:** checks that both ends are finite and `lo <= hi`; stores them.

**Range and errors:** Errors: InvalidInput for a non-finite end or `lo > hi`.

**Definition:** a closed interval is the set of numbers between its two ends, with the lower end not above the upper end.

## Interval::point

**What it calculates:** the interval `[x, x]`.

**Steps the code does:** stores `x` as both ends.

**Range and errors:** Range: `x` should be finite.

**Definition:** the interval of one number has that number as both ends.

## Interval::lo

**What it calculates:** the lower end.

**Steps the code does:** returns the stored lower end.

**Range and errors:** none beyond the input rules of the module.

**Definition:** the lower end of `[lo, hi]` is `lo`.

## Interval::hi

**What it calculates:** the upper end.

**Steps the code does:** returns the stored upper end.

**Range and errors:** none beyond the input rules of the module.

**Definition:** the upper end of `[lo, hi]` is `hi`.

## Interval::width

**What it calculates:** `hi - lo`.

**Steps the code does:** subtracts in the float type, rounded to nearest; for display, not a bound.

**Range and errors:** none beyond the input rules of the module.

**Definition:** the width of `[lo, hi]` is `hi - lo`.

## Interval::contains

**What it calculates:** whether `x` is inside the interval.

**Steps the code does:** compares `lo <= x` and `x <= hi`.

**Range and errors:** none beyond the input rules of the module.

**Definition:** `x` is in `[lo, hi]` when `lo <= x <= hi`.

## mul_interval

**What it calculates:** an interval for each component of the product `a b`.

**Steps the code does:** forms each term `s_ij a_i b_j` of `cd::mul` as an interval product (the hull of the four end products, rounded outward) and adds the terms with interval sums.

**Range and errors:** Errors: InvalidInput for a wrong length or `sig`; NoValue when an end is not finite.

**Derivation:** Outward rounding: each machine operation is computed in floating point and its lower end is moved one step down and its upper end one step up (module doc: the step is at least one and at most two units in the last place; an end that is exact does not move), so the result interval contains the exact result of the operation on any two points of the argument intervals. Component k of a b is sum over i^j=k of s(i,j) a_i b_j. The product of two intervals is the hull of the four end products (the extreme of a bilinear function on a box is at a corner), rounded outward; the sign s(i,j) is exact. The terms are added with interval sums. By induction over the operations the exact component is inside the result for every pair of points in the boxes.


## conj_interval

**What it calculates:** the conjugate of an element given by intervals.

**Steps the code does:** keeps the interval of `e_0` and negates the others (an end swap, no rounding).

**Range and errors:** Errors: InvalidInput for a wrong length.

**Definition:** the conjugate keeps the real part and changes the sign of the other coefficients; negating an interval swaps and negates its ends, which is exact.

## norm_interval

**What it calculates:** the norm `N(a)` as an interval.

**Equation:** `N(a) = sum_i w_i a_i^2`.

**Steps the code does:** squares each component interval (nonnegative, tight when the interval holds 0), multiplies by the weight and adds with interval sums.

**Range and errors:** Errors: InvalidInput for a wrong length; NoValue for a non-finite end.

**Derivation:** Outward rounding: each machine operation is computed in floating point and its lower end is moved one step down and its upper end one step up (module doc: the step is at least one and at most two units in the last place; an end that is exact does not move), so the result interval contains the exact result of the operation on any two points of the argument intervals. N(a)=sum w_i a_i^2. For a in the box, a_i^2 lies in the square of the interval (nonnegative; the least end is 0 when the interval holds 0, which keeps it tight), w_i a_i^2 lies in the product with the weight, and the sum lies in the interval sum. By induction over the operations the exact N(a) is inside the result.


## inverse_interval

**What it calculates:** an interval for each component of `a* / N(a)`.

**Equation:** `a^-1 = a* / N(a)`.

**Steps the code does:** takes `norm_interval`, fails when it holds 0, divides each component of the conjugate by it with outward rounding.

**Range and errors:** Errors: NoValue when the element may be zero.

**Derivation:** Outward rounding: each machine operation is computed in floating point and its lower end is moved one step down and its upper end one step up (module doc: the step is at least one and at most two units in the last place; an end that is exact does not move), so the result interval contains the exact result of the operation on any two points of the argument intervals. a^-1=a*/N(a) (a standard inverse of the algebra: a a* = N(a) for the signatures where the inverse exists). The interval N holds N(a) for all a in the box (as [norm_interval](#norm_interval)); if it holds 0 the function stops (NoValue). Otherwise the quotient of an interval by an interval that does not hold 0 is the hull of the four end quotients, rounded outward, and contains every a_i*/N; the conjugate only changes signs, which are exact.


## associator_interval

**What it calculates:** an interval for each component of `(a b) c - a (b c)`.

**Steps the code does:** forms both bracketings with `mul_interval` and subtracts with interval differences.

**Range and errors:** Range: holds for exact elements inside the inputs. Errors as `mul_interval`.

**Derivation:** Outward rounding: each machine operation is computed in floating point and its lower end is moved one step down and its upper end one step up (module doc: the step is at least one and at most two units in the last place; an end that is exact does not move), so the result interval contains the exact result of the operation on any two points of the argument intervals. Each of (a b) c and a (b c) is computed with [mul_interval](#mul_interval); each result contains the exact value for every point in the boxes. The difference of two intervals [l1,h1]-[l2,h2] is [l1-h2,h1-l2], rounded outward, and it contains x-y for x, y in the two intervals. So the associator of every point of the boxes is inside the result. Dependence between the two bracketings is not used, so the interval may be wider than the true range.


## evaluate_interval

**What it calculates:** an interval for an expression with its own brackets.

**Steps the code does:** runs the postfix steps of `expression` on a stack of interval elements, with the interval product, sum, difference, negative, conjugate and inverse.

**Range and errors:** Range: the bound holds for that bracketing only. Errors: InvalidInput for a bad expression or buffer; NoValue.

**Derivation:** Outward rounding: each machine operation is computed in floating point and its lower end is moved one step down and its upper end one step up (module doc: the step is at least one and at most two units in the last place; an end that is exact does not move), so the result interval contains the exact result of the operation on any two points of the argument intervals. The postfix program runs on a stack of interval elements. Claim: after each step, each stack entry contains the exact value of its partial expression for every choice of points in the input boxes. Input: true. Add, Sub, Neg, Conj: the interval operations contain the results of the operations on points (outward rounding). Mul and Inv: [mul_interval](#mul_interval) and [inverse_interval](#inverse_interval). By induction on the steps the claim holds at the end. It holds for the bracketing in the program only.


## product_all_orders_interval

**What it calculates:** one bound for every bracketing of a product of `n` factors.

**Equation:** `H(i, j) = hull over k of H(i, k) H(k + 1, j)`.

**Steps the code does:** dynamic programming: `H(i, i)` is the factor `i`; `H(i, j)` is the componentwise hull over the splits `k` of `H(i, k) H(k + 1, j)` (interval products); `n^3` interval products.

**Range and errors:** Range: safe but possibly wider than the true spread. Errors: InvalidInput for bad buffers; NoValue.

**Derivation:** Let H(i,j) be the componentwise hull of the products of the factors i..j over all bracketings. The last product of a bracketing of i..j splits at some k, i<=k<j, into a bracketing of i..k and a bracketing of k+1..j. Claim: every bracketing of i..j has all its components inside H(i,j). Base: H(i,i) is the interval of the factor i. Step: by the hypothesis for shorter runs, the left part is inside H(i,k) and the right part inside H(k+1,j); by [mul_interval](#mul_interval) the product is inside the interval product H(i,k) H(k+1,j), which is inside the hull over k. The code uses this recurrence as a dynamic program with n^3 interval products. The bound is safe and may be wider than the true spread.


## is_zero

**What it calculates:** whether an element given by intervals is zero.

**Steps the code does:** `Zero` when every component is `[0, 0]`; `NonZero` when a component interval does not hold 0; else `Unknown`.

**Range and errors:** Errors: InvalidInput for a wrong length.

**Derivation:** An interval [lo,hi] contains every real number between the ends. Zero element: when every component interval is exactly [0,0], the only element in the box is 0, so the answer is Zero. Nonzero: when a component interval does not contain 0, every element in the box has that component nonzero, so the element is nonzero (NonZero). Otherwise the box holds both the zero element and, unless it is a point, nonzero elements, so no decision is possible (Unknown). The three answers are exhaustive and follow from the definition of the box.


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

**Source:** none read; the outward rounding is derived in the module doc (a moved end goes one step below or above; the step is at least one and at most two units in the last place; an end that is shown exact does not move). The doc says the error-free transforms are the two-sum and the Dekker split; no source was read for them.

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

**Source:** none read; the outward rounding is derived in the module doc (a moved end goes one step below or above; the step is at least one and at most two units in the last place; an end that is shown exact does not move). The doc says the error-free transforms are the two-sum and the Dekker split; no source was read for them.

## inverse_interval

**What it calculates:** an interval for each component of `a* / N(a)`.

**Equation:** `a^-1 = a* / N(a)`.

**Steps the code does:** takes `norm_interval`, fails when it holds 0, divides each component of the conjugate by it with outward rounding.

**Range and errors:** Errors: NoValue when the element may be zero.

**Source:** none read; the outward rounding is derived in the module doc (a moved end goes one step below or above; the step is at least one and at most two units in the last place; an end that is shown exact does not move). The doc says the error-free transforms are the two-sum and the Dekker split; no source was read for them.

## associator_interval

**What it calculates:** an interval for each component of `(a b) c - a (b c)`.

**Steps the code does:** forms both bracketings with `mul_interval` and subtracts with interval differences.

**Range and errors:** Range: holds for exact elements inside the inputs. Errors as `mul_interval`.

**Source:** none read; the outward rounding is derived in the module doc (a moved end goes one step below or above; the step is at least one and at most two units in the last place; an end that is shown exact does not move). The doc says the error-free transforms are the two-sum and the Dekker split; no source was read for them.

## evaluate_interval

**What it calculates:** an interval for an expression with its own brackets.

**Steps the code does:** runs the postfix steps of `expression` on a stack of interval elements, with the interval product, sum, difference, negative, conjugate and inverse.

**Range and errors:** Range: the bound holds for that bracketing only. Errors: InvalidInput for a bad expression or buffer; NoValue.

**Source:** none read; the outward rounding is derived in the module doc (a moved end goes one step below or above; the step is at least one and at most two units in the last place; an end that is shown exact does not move). The doc says the error-free transforms are the two-sum and the Dekker split; no source was read for them.

## product_all_orders_interval

**What it calculates:** one bound for every bracketing of a product of `n` factors.

**Equation:** `H(i, j) = hull over k of H(i, k) H(k + 1, j)`.

**Steps the code does:** dynamic programming: `H(i, i)` is the factor `i`; `H(i, j)` is the componentwise hull over the splits `k` of `H(i, k) H(k + 1, j)` (interval products); `n^3` interval products.

**Range and errors:** Range: safe but possibly wider than the true spread. Errors: InvalidInput for bad buffers; NoValue.

**Source:** none read; the outward rounding is derived in the module doc (a moved end goes one step below or above; the step is at least one and at most two units in the last place; an end that is shown exact does not move). The doc says the error-free transforms are the two-sum and the Dekker split; no source was read for them.

## is_zero

**What it calculates:** whether an element given by intervals is zero.

**Steps the code does:** `Zero` when every component is `[0, 0]`; `NonZero` when a component interval does not hold 0; else `Unknown`.

**Range and errors:** Errors: InvalidInput for a wrong length.

**Source:** none read; the three answers follow from the definition of an interval.

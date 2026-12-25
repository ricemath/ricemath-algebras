# Methods of src/division.rs

All functions use `cd::mul`, `cd::conj`-style negation and `cd::norm` on elements of `sig.dim()` coefficients.

## inverse

**What it calculates:** the inverse `a^-1 = a* / N(a)`.

**Equation:** `a^-1 = a* / N(a)`, with `N(a)` from cd::norm.

**Steps the code does:** finds the largest `|a_i|` m (0 gives NoValue); scales `a` by `2^-exponent(m)` so that the norm does not overflow; takes the norm of the scaled element (0 gives NoValue); divides the conjugate by the norm; scales back by `2^exponent(m)`; a non-finite quotient or result is NoValue (overflow).

**Range and errors:** zero element, zero norm and overflow give NoValue.

**Source:** the fact `a a* = N(a)` is named by the spec to Schafer and Baez; neither was read, and it is not derived here.

## div_right

**What it calculates:** `a b^-1`.

**Steps the code does:** `inverse(b)` then `cd::mul(a, inverse)`.

**Range and errors:** the errors of inverse and mul.

**Definition:** `a / b` on the right is the product of a and the inverse of b.

## div_left

**What it calculates:** `b^-1 a`.

**Steps the code does:** `inverse(b)` then `cd::mul(inverse, a)`.

**Range and errors:** the errors of inverse and mul.

**Definition:** `a / b` on the left is the product of the inverse of b and a.

## commutator

**What it calculates:** `[a, b] = a b - b a`.

**Steps the code does:** two `cd::mul` calls, then a checked subtraction for each coefficient.

**Range and errors:** overflow is NoValue.

**Definition:** the commutator is `a b - b a` by definition.

## associator

**What it calculates:** `[a, b, c] = (a b) c - a (b c)`.

**Steps the code does:** four `cd::mul` calls, then a checked subtraction for each coefficient.

**Range and errors:** overflow is NoValue.

**Definition:** the associator is `(a b) c - a (b c)` by definition.

## moufang_left

**What it calculates:** the defect of the left Moufang identity: `z (x (z y)) - ((z x) z) y`.

**Steps the code does:** forms both sides with `cd::mul` and subtracts with checked operations.

**Range and errors:** overflow is NoValue.

**Definition:** the defect is the left side minus the right side of the identity as written above.

## moufang_right

**What it calculates:** the defect of the right Moufang identity: `x (z (y z)) - ((x z) y) z`.

**Steps the code does:** forms both sides with `cd::mul` and subtracts with checked operations.

**Range and errors:** overflow is NoValue.

**Definition:** the defect is the left side minus the right side of the identity as written above.

## moufang_middle

**What it calculates:** the defect of the middle Moufang identity: `(z x)(y z) - (z (x y)) z`.

**Steps the code does:** forms both sides with `cd::mul` and subtracts with checked operations.

**Range and errors:** overflow is NoValue.

**Definition:** the defect is the left side minus the right side of the identity as written above.

## inverse_exact

**What it calculates:** `a* / N(a)` in an exact scalar type (no scaling).

**Steps the code does:** checks the element, takes `norm_exact` (zero gives NoValue), divides each coefficient by the norm first and then negates the vector part, so a minimum numerator can still fit.

**Range and errors:** zero norm, an inexact `i64` quotient and an overflow give NoValue.

**Source:** as for inverse; not derived here.

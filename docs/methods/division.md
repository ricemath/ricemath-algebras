# Methods of src/division.rs

All functions use `cd::mul`, `cd::conj`-style negation and `cd::norm` on elements of `sig.dim()` coefficients.

## inverse

**What it calculates:** the inverse `a^-1 = a* / N(a)`.

**Equation:** `a^-1 = a* / N(a)`, with `N(a)` from cd::norm.

**Steps the code does:** finds the largest `|a_i|` m (0 gives NoValue); scales `a` by `2^-exponent(m)` so that the norm does not overflow; takes the norm of the scaled element (0 gives NoValue); divides the conjugate by the norm; scales back by `2^exponent(m)`; a non-finite quotient or result is NoValue (overflow).

**Range and errors:** zero element, zero norm and overflow give NoValue.

**Derivation:** Induct on doublings to obtain aa*=a*a=N(a). At the next level the first
component of (a,b)(a*,-b) is aa*-g b*b=N(a)-g N(b); the second is
-ba+ba=0. Reversing the factors gives the same scalar by the induction hypothesis.
Consequently for any nonzero N(x), bilinearity over real scalars gives
x(x*/N(x))=(x*/N(x))x=1. No reassociation of three arbitrary elements and no
alternativity assumption is needed, even beyond octonions.
For x=r+v, x*=r-v implies v^2=-N(v); the span of 1,v has the multiplication
of R[t]/(t^2+N(v)) and is associative and commutative. It need not be a field:
split and null signatures can have zero divisors. Invertibility here requires
N(x) nonzero. If y=2^e x, then N(y)=2^(2e)N(x), hence
2^e y*/N(y)=x*/N(x). This is the code's exponent scaling and final rescaling.
The zero element, zero computed norm and nonfinite arithmetic return NoValue.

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

**Derivation:** The two-sided identity and norm induction are proved in [inverse](#inverse).
Exact arithmetic uses x*/N(x) directly: each scalar coefficient is divided by
the norm and the imaginary coefficients are then negated. This order avoids an
unrepresentable intermediate negation when division first reduces its magnitude.
A zero norm has no such inverse; a nonexact integer division or unrepresentable
coefficient is NoValue. Rational and quadratic coefficients obey the same proof.

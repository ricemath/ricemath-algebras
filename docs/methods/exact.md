# Methods of src/exact.rs

`Ratio` is a fraction `num/den` of two `i128` values in lowest terms with `den > 0`.
`Surd<D>` is `a + b sqrt(D)` with `a` and `b` of type `Ratio` and `D` square-free, not 0 and not 1.

## Ratio::new

**What it calculates:** the fraction `numerator/denominator` in lowest terms.

**Steps the code does:** a zero denominator is Invalid; it takes the absolute values, the sign of the quotient, and reduces by the greatest common divisor; a value that does not fit in `i128` is NoValue.

**Range and errors:** denominator not 0; the absolute values must fit after reduction.

**Definition:** a fraction `n/d` equals `(n/g)/(d/g)` for the common divisor g, with the sign kept in the numerator.

## Ratio::numerator

**What it calculates:** the numerator of the reduced fraction.

**Definition:** the stored numerator `num`; `den > 0` always.

## Ratio::denominator

**What it calculates:** the denominator of the reduced fraction.

**Definition:** the stored denominator `den`, which is above 0.

## Ratio::inverse

**What it calculates:** `1/x`.

**Equation:** `(n/d)^-1 = d/n`.

**Steps the code does:** the quotient of `Ratio` 1 by the value with checked division; zero gives NoValue.

**Range and errors:** zero is NoValue; the result must fit.

**Definition:** the inverse of `n/d` is `d/n` with the sign moved to the numerator.

## Surd::new

**What it calculates:** `a + b sqrt(D)`.

**Steps the code does:** rejects a radicand that is not square-free or is 0 or 1 (Invalid), else stores the pair.

**Range and errors:** D square-free, not 0, not 1.

**Definition:** the pair `(a, b)` stands for `a + b sqrt(D)`.

## Surd::coefficients

**What it calculates:** the pair `(a, b)`.

**Definition:** the two stored fractions.

## Surd::inverse

**What it calculates:** `1/(a + b sqrt(D))`.

**Steps the code does:** the checked division `1 / self` of the Scalar trait of `Surd`.

**Range and errors:** zero is NoValue; the result must fit.

**Source:** none. The conjugate form `(a - b sqrt(D)) / (a^2 - D b^2)` is not the code path here and the division code was not derived in this part.

## Surd::sign

**What it calculates:** the sign (-1, 0, 1) of `a + b sqrt(D)` for `D > 0`.

**Equation:** with `a = p/c`, `b = q/d` (c, d above 0): when `a` and `b` have the same sign, or one is 0, the sign is that sign; otherwise the sign is the sign of `a` when `p^2 d^2 > q^2 c^2 D`, the sign of `b` when it is smaller, and 0 when equal.

**Steps the code does:** the signs of both numerators; for opposite signs the products `p^2 d^2` and `q^2 c^2 D` in 18 limbs of 32 bits (an overflow of these limbs is NoValue); the comparison from the top limb down.

**Range and errors:** `D <= 0` is Invalid.

**Derivation:** start from `x = a + b sqrt(D)` with `a` and `b` of opposite signs. Then `x` has the sign of the term with the larger absolute value. `|a| > |b| sqrt(D)` holds exactly when `a^2 > b^2 D` (both sides are not negative and squaring keeps the order), which gives `p^2 / c^2 > q^2 D / d^2`. Multiplying by the positive `c^2 d^2` gives `p^2 d^2 > q^2 c^2 D`.

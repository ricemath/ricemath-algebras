# Methods of src/big/ratio.rs

`BigRatio` is a fraction `num/den` of big integers in lowest terms with `den > 0`.

## BigRatio::from_i64

**What it calculates:** the fraction `v/1`.

**Definition:** an integer `v` equals the fraction `v/1`.

## BigRatio::from_ratio

**What it calculates:** the big fraction with the numerator and denominator of a `Ratio`.

**Definition:** the stored `i128` numerator and denominator of the `Ratio` (already in lowest terms, denominator above 0) are copied.

## BigRatio::to_ratio

**What it calculates:** the `Ratio` with the same value.

**Steps the code does:** converts the numerator and the denominator to `i128`; when one does not fit it gives NoValue; otherwise `Ratio::new`.

**Definition:** the same fraction in a smaller type, when both parts fit.

## BigRatio::from_f64

**What it calculates:** the exact fraction of a finite `f64`.

**Steps the code does:** rejects NaN and infinity (Invalid); splits the bits into the exponent field and the 52-bit fraction; for a normal number the mantissa gets the hidden bit and the exponent is the field minus 1075, for a subnormal the exponent is -1074; strips trailing zero bits of the mantissa; applies the sign; a non-negative exponent shifts the numerator left, a negative one makes the denominator a power of 2.

**Range and errors:** finite input only.

**Source:** none read. The code uses the binary64 bit layout; no source for it was read in this part.

## BigRatio::to_f64

**What it calculates:** the `f64` nearest to the fraction (ties to even), with the range of `f64`.

**Steps the code does:** scales the numerator or the denominator by a power of 2 so that the integer quotient has 55 or 56 bits; divides with remainder; keeps 53 bits (fewer for a subnormal result), rounds up when the dropped part is above one half, or exactly one half and the kept part is odd; builds the value with `ldexp`; applies the sign.

**Range and errors:** no error; a huge value gives infinity through `ldexp`, a tiny one gives 0.

**Source:** none read; the rounding rule is not cited.

## BigRatio::from_decimal

**What it calculates:** the fraction of two decimal integer strings.

**Steps the code does:** parses both strings (Invalid for a text that is not a decimal integer); a zero or negative denominator is Invalid; reduces by the greatest common divisor.

**Definition:** `n/d` equals `(n/g)/(d/g)`.

## BigRatio::numerator_decimal

**What it calculates:** the numerator as a decimal string.

**Definition:** the decimal text of the stored numerator, with a minus sign when negative.

## BigRatio::denominator_decimal

**What it calculates:** the denominator as a decimal string.

**Definition:** the decimal text of the stored denominator.

## BigRatio::quotient

**What it calculates:** `self / o`.

**Equation:** `(n1/d1) / (n2/d2) = (n1 d2 sign(n2)) / (d1 |n2|)`.

**Steps the code does:** a zero divisor is NoValue; multiplies numerator by the denominator of `o` with the sign of the numerator of `o`; multiplies the denominator by the absolute numerator of `o`; reduces by the greatest common divisor.

**Definition:** dividing by `n2/d2` is multiplying by `d2/n2`, with the sign moved to the numerator.

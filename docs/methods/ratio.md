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

**Derivation:** State the binary representation used by this code explicitly: sign s,
11-bit exponent field F and 52-bit fraction f encode (-1)^s (2^52+f)2^(F-1075)
for 1<=F<=2046, and (-1)^s f 2^-1074 for F=0. The field F=2047 denotes
nonfinite values and is rejected. Thus the decoded finite value is an integer
mantissa m times 2^e. Removing t trailing zero bits replaces (m,e) by
(m/2^t,e+t) without changing the value. If e>=0 place the shift in the numerator
and use denominator one; otherwise use denominator 2^-e. The remaining odd
mantissa makes this fraction reduced. A zero mantissa maps either signed zero
to the single rational zero. The layout is stated as the representation premise
of this derivation, not attributed to an unread standard.

## BigRatio::to_f64

**What it calculates:** the `f64` nearest to the fraction (ties to even), with the range of `f64`.

**Steps the code does:** scales the numerator or the denominator by a power of 2 so that the integer quotient has 55 or 56 bits; divides with remainder; keeps 53 bits (fewer for a subnormal result), rounds up when the dropped part is above one half, or exactly one half and the kept part is odd; builds the value with `ldexp`; applies the sign.

**Range and errors:** no error; a huge value gives infinity through `ldexp`, a tiny one gives 0.

**Derivation:** For positive magnitude n/d, choose k=55-(bit_len(n)-bit_len(d)).
The scaled quotient n 2^k/d has 55 or 56 integer bits; for negative k scale the
denominator instead. Euclidean division yields q+r/d2 with 0<=r<d2. If b is
the bit length of q, the leading exponent is top=b-1-k. Normal values keep
53 bits. Subnormal spacing is 2^-1074, so keep=top+1075 bits instead when
top<-1022; dropping b-keep bits then leaves precisely that spacing.
Writing q=kept 2^drop+discard, compare discard+r/d2 with 2^(drop-1).
The highest discarded bit is the half bit; any lower bit or nonzero r is the
sticky bit. Round up iff half is set and either sticky is set or kept is odd.
This proves nearest rounding with even ties, including carry into the next exponent.
If keep=0 the same rule rounds to zero or the least subnormal; if keep<0 the
magnitude is strictly below half the least subnormal and rounds to zero.
The exact reconstruction kept times 2^(drop-k), via `ldexp`, covers subnormals
and normals. The greatest finite value is (2^53-1)2^971; its half-ulp overflow
threshold is (2^54-1)2^970, which rounds to infinity. A negative input applies
its sign after rounding, retaining negative zero on underflow. Rational zero
returns positive zero. These bounds follow from the representation premise of
[from_f64](#bigratiofrom_f64), with no claim of reading a binary-format standard.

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

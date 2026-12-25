# Methods of src/exp_log.rs

For an element `a = r + v` (real part `r`, vector part `v`) let `q = N(v) = sum_(i>0) w_i a_i^2`, computed after scaling by a power of 2 so that the squares do not overflow.
The helper `vector_factors` gives `(C, S)`. For a zero vector part or `q = 0` it gives `C = S = 1`. Otherwise `t = sqrt|q|` and the pair is the circular pair `(cos t, sin t / t)` or the hyperbolic pair `(cosh t, sinh t / t)`.
exp, sinh and cosh use the circular pair when `q > 0` and the hyperbolic pair when `q < 0`; sin and cos use the hyperbolic pair when `q > 0` and the circular pair when `q < 0`.

## exp

**What it calculates:** the exponential of an element.

**Equation:** `exp(r + v) = e^r (C + S v)`.

**Steps the code does:** `vector_factors` for exp, then `e^r C` for index 0 and `e^r S a_i` for the others, each with checked multiply; non-finite is NoValue.

**Range and errors:** overflow is NoValue.

**Source:** Schafer and Baez are named by the spec; neither was read. The formula is not derived here.

## ln

**What it calculates:** a logarithm of an element.

**Equation:** `ln(a) = ln sqrt(N(a)) + f v` with `f = atan2(t, r) / t` (`q > 0`), `atanh(t / r) / t` (`q < 0`, `t = sqrt(-q)`) or `1 / r` (`q = 0`).

**Steps the code does:** scales by a power of 2 `2^e` (the largest coefficient decides), computes `q`, takes the branch, adds `e ln 2` to the real part; for `q < 0` it needs `r > t` and a positive norm (else NoValue, "outside the logarithm cone"); for `q = 0` it needs `r > 0`.

**Range and errors:** zero, an element outside the cone and a null vector with `r <= 0` give NoValue.

**Source:** as for exp; not derived here.

## powf

**What it calculates:** `a^p` for a real `p`.

**Equation:** `a^p = exp(p ln(a))`.

**Steps the code does:** `ln(a)`, multiplies each coefficient by `p` (checked), then `exp`.

**Range and errors:** `p` must be finite; the errors of ln and exp.

**Source:** as for exp; not derived here.

## sin

**What it calculates:** the sine of an element.

**Equation:** `sin(r + v) = sin r C + cos r S v` with the pair `(C, S)` chosen as above.

**Steps the code does:** `sin r`, `cos r`, `vector_factors` for sin, then the real part `sin r C` and the others `cos r S a_i`.

**Range and errors:** overflow is NoValue.

**Source:** as for exp; not derived here.

## cos

**What it calculates:** the cosine of an element.

**Equation:** `cos(r + v) = cos r C - sin r S v` with the pair `(C, S)` chosen as above.

**Steps the code does:** as sin, with the real part `cos r C` and the others `-sin r S a_i`.

**Range and errors:** overflow is NoValue.

**Source:** as for exp; not derived here.

## sinh

**What it calculates:** the hyperbolic sine of an element.

**Equation:** `sinh(r + v) = sinh r C + cosh r S v` with the pair `(C, S)` chosen as above.

**Steps the code does:** as sin with `sinh r`, `cosh r`.

**Range and errors:** overflow is NoValue.

**Source:** as for exp; not derived here.

## cosh

**What it calculates:** the hyperbolic cosine of an element.

**Equation:** `cosh(r + v) = cosh r C + sinh r S v`.

**Steps the code does:** as sin with the real part `cosh r C` and the others `sinh r S a_i`.

**Range and errors:** overflow is NoValue.

**Source:** as for exp; not derived here.

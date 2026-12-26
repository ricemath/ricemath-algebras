# Methods of src/split_complex.rs

The algebra is `Signature::SPLIT_COMPLEX`: `z = z_0 + z_1 j`, `j^2 = 1`, norm `N(z) = z_0^2 - z_1^2`.

## split_polar

**What it calculates:** the radius `rho` and rapidity `phi` with `z = rho (cosh phi + j sinh phi)`.

**Equation:** `rho = sqrt(z_0 - z_1) sqrt(z_0 + z_1)`, `phi = 0.5 ln(1 + 2 z_1 / (z_0 - z_1))`.

**Steps the code does:** checks `z` is finite (InvalidInput `z`); `z_0 <= |z_1|` gives NoValue; forms `d = z_0 - z_1` and `s = z_0 + z_1` with checked arithmetic; `rho = sqrt(d) * sqrt(s)`; `ratio = 2 z_1 / d` (not finite gives NoValue overflow); `phi = 0.5 * ln_1p(ratio)`.

**Range and errors:** right sector `z_0 > |z_1|` only. Overflow is NoValue.

**Source:** no source was read. The identity `1 + 2 z_1/d = s/d` that makes `phi = 0.5 ln(s/d)` is not derived here.

## split_from_polar

**What it calculates:** `[rho cosh phi, rho sinh phi]`.

**Steps the code does:** `rho` not finite or below 0 gives InvalidInput (`rho`); `phi` not finite gives InvalidInput (`phi`); computes `cosh` and `sinh` of `phi`, multiplies each by `rho` with a check; a non-finite result is NoValue.

**Range and errors:** `rho >= 0`, finite `phi`; overflow is NoValue.

**Definition:** the split-complex number with radius `rho` and rapidity `phi` is `rho (cosh phi + j sinh phi)` by definition.

## to_null_basis

**What it calculates:** the coefficients of `z` in the idempotents `(1 + j) / 2` and `(1 - j) / 2`.

**Steps the code does:** checks `z`; returns `[z_0 + z_1, z_0 - z_1]` with checked sums.

**Range and errors:** all sectors; `i64` overflow or a non-finite float is NoValue.

**Definition:** the null-basis coordinates of `z` are `z_0 + z_1` and `z_0 - z_1` by definition.

## from_null_basis

**What it calculates:** `z` from null-basis coefficients `p`.

**Steps the code does:** checks `p`; `sum = p_0 + p_1`, `difference = p_0 - p_1`, both checked; each multiplied by one half with a check.

**Range and errors:** floats only; intermediate overflow is NoValue.

**Definition:** the inverse of the null-basis coordinates is `[(p_0 + p_1)/2, (p_0 - p_1)/2]` by definition.

## split_sqrt

**What it calculates:** the principal square root of `z` on the closed right sector.

**Equation:** with `r = sqrt(z_0 + z_1) + sqrt(z_0 - z_1)`: `[r / 2, z_1 / r]`.

**Steps the code does:** checks `z`; `z_0 < |z_1|` gives NoValue; `s = z_0 + z_1` and `d = z_0 - z_1` checked; `r = sqrt(s) + sqrt(d)`; `r <= 0` returns `[0, 0]`; `z_1 / r` not finite is NoValue; `r / 2` checked.

**Range and errors:** `z_0 >= |z_1|`.

**Source:** no source was read. The check that the result squares to `z` is not derived here.

## split_sin

**What it calculates:** the split-complex sine.

**Equation:** `[sin z_0 cos z_1, cos z_0 sin z_1]`.

**Steps the code does:** checks `z`; two products of libm `sin` and `cos`, each checked.

**Range and errors:** all finite `z`; a non-finite result is NoValue.

**Source:** no source was read. The formula is the one of the code; it is not derived here, and it differs from the series of `sin` in the split-complex algebra only if that series was not checked (not checked).

## split_cos

**What it calculates:** the split-complex cosine.

**Equation:** `[cos z_0 cos z_1, -sin z_0 sin z_1]`.

**Steps the code does:** checks `z`; the product of two cosines; the product of two sines, negated; each checked.

**Range and errors:** all finite `z`; a non-finite result is NoValue.

**Source:** no source was read; not derived here.

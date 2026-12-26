# Methods of src/split_complex.rs

The algebra is `Signature::SPLIT_COMPLEX`: `z = z_0 + z_1 j`, `j^2 = 1`, norm `N(z) = z_0^2 - z_1^2`.

## split_polar

**What it calculates:** the radius `rho` and rapidity `phi` with `z = rho (cosh phi + j sinh phi)`.

**Equation:** `rho = sqrt(z_0 - z_1) sqrt(z_0 + z_1)`, `phi = 0.5 ln(1 + 2 z_1 / (z_0 - z_1))`.

**Steps the code does:** checks `z` is finite (InvalidInput `z`); `z_0 <= |z_1|` gives NoValue; forms `d = z_0 - z_1` and `s = z_0 + z_1` with checked arithmetic; `rho = sqrt(d) * sqrt(s)`; `ratio = 2 z_1 / d` (not finite gives NoValue overflow); `phi = 0.5 * ln_1p(ratio)`.

**Range and errors:** right sector `z_0 > |z_1|` only. Overflow is NoValue.

**Derivation:** Let p=z_0+z_1 and m=z_0-z_1. In the right sector both are positive.
The equations z_0=rho cosh(phi), z_1=rho sinh(phi) imply p=rho exp(phi)
and m=rho exp(-phi). Multiplying yields rho=sqrt(p)sqrt(m); dividing and taking
logs yields phi=log(p/m)/2=atanh(z_1/z_0). Since p=m+2z_1, this is
log1p(2z_1/m)/2, the implemented expression. The strict sector check ensures
positive square roots and logarithm arguments; intermediate overflow is NoValue.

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

**Derivation:** The idempotents E+=(1+j)/2 and E-=(1-j)/2 satisfy E+E-=0,
E+^2=E+, E-^2=E-. Thus z=p E+ + m E- and a principal real root exists for
p,m>=0. Squaring sqrt(p)E+ + sqrt(m)E- gives z. Converting back gives real
part r/2 and vector part (sqrt(p)-sqrt(m))/2, where r=sqrt(p)+sqrt(m).
For r>0 rationalizing gives (p-m)/(2r)=z_1/r, the code's stable vector part.
On either null boundary one root vanishes and this identity still holds; at the
origin r=0 the code returns zero instead of dividing. Outside the closed right
sector at least one real idempotent root is unavailable and NoValue is returned.

## split_sin

**What it calculates:** the split-complex sine.

**Equation:** `[sin z_0 cos z_1, cos z_0 sin z_1]`.

**Steps the code does:** checks `z`; two products of libm `sin` and `cos`, each checked.

**Range and errors:** all finite `z`; a non-finite result is NoValue.

**Derivation:** Using the orthogonal idempotents derived in [split_sqrt](#split_sqrt),
each power satisfies z^n=p^n E+ + m^n E-. Hence the sine series gives
sin(z)=sin(p)E+ + sin(m)E-. Its two coefficients are the half-sum and
half-difference of sin(z_0+z_1), sin(z_0-z_1). The real addition formulas reduce
these to sin(z_0)cos(z_1) and cos(z_0)sin(z_1). These are circular, not
hyperbolic, scalar factors because j^2=+1. Every finite input is in the domain.

## split_cos

**What it calculates:** the split-complex cosine.

**Equation:** `[cos z_0 cos z_1, -sin z_0 sin z_1]`.

**Steps the code does:** checks `z`; the product of two cosines; the product of two sines, negated; each checked.

**Range and errors:** all finite `z`; a non-finite result is NoValue.

**Derivation:** By the idempotent power rule in [split_sin](#split_sin), cosine has
coefficients (cos(p)+cos(m))/2 and (cos(p)-cos(m))/2. Expanding the two scalar
cosine addition formulas gives cos(z_0)cos(z_1) and -sin(z_0)sin(z_1).
This proves the negative vector sign and the all-finite-input domain.

# Methods of src/exp_log.rs

For an element `a = r + v` (real part `r`, vector part `v`) let `q = N(v) = sum_(i>0) w_i a_i^2`, computed after scaling by a power of 2 so that the squares do not overflow.
The helper `vector_factors` gives `(C, S)`. For a zero vector part or `q = 0` it gives `C = S = 1`. Otherwise `t = sqrt|q|` and the pair is the circular pair `(cos t, sin t / t)` or the hyperbolic pair `(cosh t, sinh t / t)`.
exp, sinh and cosh use the circular pair when `q > 0` and the hyperbolic pair when `q < 0`; sin and cos use the hyperbolic pair when `q > 0` and the circular pair when `q < 0`.

## exp

**What it calculates:** the exponential of an element.

**Equation:** `exp(r + v) = e^r (C + S v)`.

**Steps the code does:** `vector_factors` for exp, then `e^r C` for index 0 and `e^r S a_i` for the others, each with checked multiply; non-finite is NoValue.

**Range and errors:** overflow is NoValue.

**Derivation:** From (r+v)(r-v)=r^2+N(v) obtain v^2=-q with q=N(v). Products in
span(1,v) are products of polynomials modulo t^2+q, so associativity needed for
power series holds there for every signature. The even powers are (-q)^k and
the odd powers are (-q)^k v. Splitting sum v^n/n! yields cos(t)+sin(t)v/t
when q>0, t=sqrt(q), and cosh(t)+sinh(t)v/t when q<0, t=sqrt(-q).
When q=0 all terms from v^2 on vanish and the result is 1+v, including nonzero
null v. Since r commutes with v, the binomial expansion gives exp(r+v)=exp(r)exp(v).
The norm helper computes q on a power-of-two scaled vector and rescales t,
which preserves the formula. Nonfinite intermediate factors return NoValue.

## ln

**What it calculates:** a logarithm of an element.

**Equation:** `ln(a) = ln sqrt(N(a)) + f v` with `f = atan2(t, r) / t` (`q > 0`), `atanh(t / r) / t` (`q < 0`, `t = sqrt(-q)`) or `1 / r` (`q = 0`).

**Steps the code does:** scales by a power of 2 `2^e` (the largest coefficient decides), computes `q`, takes the branch, adds `e ln 2` to the real part; for `q < 0` it needs `r > t` and a positive norm (else NoValue, "outside the logarithm cone"); for `q = 0` it needs `r > 0`.

**Range and errors:** zero, an element outside the cone and a null vector with `r <= 0` give NoValue.

**Derivation:** Use v^2=-q and the exponential derived in [exp](#exp). If q>0, set
u=v/sqrt(q), so u^2=-1. Writing r+v=rho(cos(theta)+u sin(theta)) gives
rho=sqrt(r^2+q), theta=atan2(sqrt(q),r), hence log(rho)+theta v/sqrt(q).
If q<0, u=v/sqrt(-q) has u^2=1. On r>sqrt(-q), the idempotent coordinates
r+sqrt(-q) and r-sqrt(-q) are positive. Their logarithms have half-sum
log(rho) and half-difference atanh(sqrt(-q)/r), giving the hyperbolic factor.
If q=0 and r>0, exp(v/r)=1+v/r, giving log(r)+v/r. The code excludes zero,
negative real inputs without a chosen imaginary direction, and other cones.
For a=2^e a_scaled, add e log(2) to the real part and multiply the scaled vector
by its factor. This proves the scaling and all three branches; the hyperbolic
positive-norm check guards the computed cone near cancellation.

## powf

**What it calculates:** `a^p` for a real `p`.

**Equation:** `a^p = exp(p ln(a))`.

**Steps the code does:** `ln(a)`, multiplies each coefficient by `p` (checked), then `exp`.

**Range and errors:** `p` must be finite; the errors of ln and exp.

**Derivation:** Define the real power on the domain of the chosen logarithm by
exp(p log(a)). The `ln` derivation specifies that branch; scalar multiplication
by finite p remains in span(1,v), and `exp` evaluates the resulting exponential.
Thus the two calls and coefficientwise checked multiplication implement the
chosen power. There is no claim of a logarithm outside that domain, even for
p=0, because the code evaluates the logarithm first.

## sin

**What it calculates:** the sine of an element.

**Equation:** `sin(r + v) = sin r C + cos r S v` with the pair `(C, S)` chosen as above.

**Steps the code does:** `sin r`, `cos r`, `vector_factors` for sin, then the real part `sin r C` and the others `cos r S a_i`.

**Range and errors:** overflow is NoValue.

**Derivation:** In span(1,v), v^2=-q as proved in [exp](#exp). Splitting the sine
series gives sin(v)=S v with S=sinh(t)/t for q>0 and sin(t)/t for q<0;
splitting cosine gives C=cosh(t) and cos(t), respectively. The binomial expansion
of sin(r+v) then gives sin(r)C+cos(r)S v. For q=0, C=S=1 because v^2=0.
This proves the reversed circular/hyperbolic choice in `vector_factors`.

## cos

**What it calculates:** the cosine of an element.

**Equation:** `cos(r + v) = cos r C - sin r S v` with the pair `(C, S)` chosen as above.

**Steps the code does:** as sin, with the real part `cos r C` and the others `-sin r S a_i`.

**Range and errors:** overflow is NoValue.

**Derivation:** The even cosine series and odd sine series in [sin](#sin) give
cos(v)=C and sin(v)=S v. Expanding the addition formula in the same commutative
plane gives cos(r+v)=cos(r)C-sin(r)S v. Thus the imaginary coefficients have the
negative sign used by the code. At q=0 the formula is cos(r)-sin(r)v.

## sinh

**What it calculates:** the hyperbolic sine of an element.

**Equation:** `sinh(r + v) = sinh r C + cosh r S v` with the pair `(C, S)` chosen as above.

**Steps the code does:** as sin with `sinh r`, `cosh r`.

**Range and errors:** overflow is NoValue.

**Derivation:** The even series for cosh(v) is sum (-q)^k/(2k)!, and the odd
series for sinh(v) is v sum (-q)^k/(2k+1)!. These are the C,S factors of
[exp](#exp). Addition in span(1,v) gives sinh(r+v)=sinh(r)C+cosh(r)S v.
At q=0 the factors are one. This proves both sign branches and the null case.

## cosh

**What it calculates:** the hyperbolic cosine of an element.

**Equation:** `cosh(r + v) = cosh r C + sinh r S v`.

**Steps the code does:** as sin with the real part `cosh r C` and the others `sinh r S a_i`.

**Range and errors:** overflow is NoValue.

**Derivation:** With cosh(v)=C and sinh(v)=S v from [sinh](#sinh), the addition
series gives cosh(r+v)=cosh(r)C+sinh(r)S v. In particular the imaginary sign is
positive. The q=0 limit is cosh(r)+sinh(r)v, matching the shared helper.

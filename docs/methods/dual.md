# Methods of the dual number functions

Each function of src/dual.rs takes `x = [a, b]`, the dual number a + b e, and gives `[f(a), f'(a) b]`.
Both coefficients must be finite (else Invalid); a result that is not finite is NoValue.

Starting equations: Dual numbers: x = a + b e with e*e = 0. For a function f with a Taylor series, f(a + b e) = f(a) + f'(a) b e, because every Taylor term with e^k, k >= 2, is 0.

## dual_sin

**What it calculates:** the sine and its slope.

**Equation:** sin(a + b e) = sin(a) + b cos(a) e.

**Steps the code does:** calls sin and cos of a; the slope is b cos(a), checked for overflow.

**Range and errors:** none beyond finite input.

**Derivation:** from the starting equations above and d/da sin(a) = cos(a).

## dual_cos

**What it calculates:** the cosine and its slope.

**Equation:** cos(a + b e) = cos(a) - b sin(a) e.

**Steps the code does:** calls cos and sin of a; the slope is the negative of b sin(a).

**Range and errors:** none beyond finite input.

**Derivation:** from the starting equations above and d/da cos(a) = -sin(a).

## dual_tan

**What it calculates:** the tangent and its slope.

**Equation:** tan(a + b e) = t + b (1 + t^2) e with t = tan(a).

**Steps the code does:** t = tan(a) must be finite; the slope is b (1 + t t).

**Range and errors:** a where tan(a) is not finite gives NoValue.

**Derivation:** from the starting equations above and d/da tan(a) = 1 / cos(a)^2 = 1 + tan(a)^2 (divide sin^2 + cos^2 = 1 by cos^2).

## dual_sinh

**What it calculates:** the hyperbolic sine and its slope.

**Equation:** sinh(a + b e) = sinh(a) + b cosh(a) e.

**Steps the code does:** calls sinh and cosh of a; each must be finite.

**Range and errors:** an overflow gives NoValue.

**Derivation:** from the starting equations above and d/da sinh(a) = cosh(a), from sinh(a) = (e^a - e^-a) / 2.

## dual_cosh

**What it calculates:** the hyperbolic cosine and its slope.

**Equation:** cosh(a + b e) = cosh(a) + b sinh(a) e.

**Steps the code does:** calls cosh and sinh of a; each must be finite.

**Range and errors:** an overflow gives NoValue.

**Derivation:** from the starting equations above and d/da cosh(a) = sinh(a), from cosh(a) = (e^a + e^-a) / 2.

## dual_tanh

**What it calculates:** the hyperbolic tangent and its slope.

**Equation:** tanh(a + b e) = tanh(a) + b / cosh(a)^2 e.

**Steps the code does:** h = 1 / cosh(a), slope b h h.

**Range and errors:** an overflow gives NoValue.

**Derivation:** from the starting equations above and d/da tanh(a) = (cosh^2 - sinh^2) / cosh^2 = 1 / cosh(a)^2.

## dual_atan

**What it calculates:** the arc tangent and its slope.

**Equation:** atan(a + b e) = atan(a) + b / (1 + a^2) e.

**Steps the code does:** if |a| <= 1 the slope factor is 1 / (1 + a a); otherwise s = 1 / a and the factor is s s / (1 + s s), which is the same number and does not overflow.

**Range and errors:** an overflow gives NoValue.

**Derivation:** from the starting equations above and d/da atan(a) = 1 / (1 + a^2), from tan(atan(a)) = a and the rule for an inverse function.

## dual_sqrt

**What it calculates:** the square root and its slope.

**Equation:** sqrt(a + b e) = s + b / (2 s) e with s = sqrt(a).

**Steps the code does:** a must be above 0 (checked first); s = sqrt(a); slope b / (2 s).

**Range and errors:** a <= 0 gives NoValue.

**Derivation:** from the starting equations above and d/da sqrt(a) = 1 / (2 sqrt(a)), from (sqrt(a))^2 = a.

## dual_powf

**What it calculates:** the power with a real exponent and its slope.

**Equation:** (a + b e)^p = a^p + b p a^(p-1) e.

**Steps the code does:** a must be above 0; v = a^p; the slope is b (p (v / a)), the same value as b p a^(p-1).

**Range and errors:** a <= 0 gives NoValue; p must be finite.

**Derivation:** from the starting equations above and d/da a^p = p a^(p-1).

## dual_asin

**What it calculates:** the arc sine and its slope.

**Equation:** asin(a + b e) = asin(a) + b / sqrt(1 - a^2) e.

**Steps the code does:** r = sqrt((1 - a)(1 + a)) after the check |a| < 1; the value is atan2(a, r); the slope is b / r.

**Range and errors:** |a| >= 1 gives NoValue.

**Derivation:** from the starting equations above and d/da asin(a) = 1 / cos(asin(a)) = 1 / sqrt(1 - a^2), from sin(asin(a)) = a.

## dual_acos

**What it calculates:** the arc cosine and its slope.

**Equation:** acos(a + b e) = acos(a) - b / sqrt(1 - a^2) e.

**Steps the code does:** r as for dual_asin; the value is atan2(r, a); the slope is -(b / r).

**Range and errors:** |a| >= 1 gives NoValue.

**Derivation:** from the starting equations above and d/da acos(a) = -1 / sin(acos(a)) = -1 / sqrt(1 - a^2), from cos(acos(a)) = a.

## dual_asinh

**What it calculates:** the inverse hyperbolic sine and its slope.

**Equation:** asinh(a + b e) = asinh(a) + b / sqrt(1 + a^2) e.

**Steps the code does:** t = |a|, h = hypot(1, t); for t above 1/sqrt(eps) the value is ln(t) + ln(2); otherwise ln_1p(t + t t / (1 + h)); the sign of a is put back; the slope is b / h.

**Range and errors:** an overflow gives NoValue.

**Derivation:** from the starting equations above and d/da asinh(a) = 1 / cosh(asinh(a)) = 1 / sqrt(1 + a^2), from sinh(asinh(a)) = a.

## dual_acosh

**What it calculates:** the inverse hyperbolic cosine and its slope.

**Equation:** acosh(a + b e) = acosh(a) + b / sqrt(a^2 - 1) e.

**Steps the code does:** a must be above 1; for a above 1/sqrt(eps) the value is ln(a) + ln(2) and the slope (b / a) / sqrt(1 - 1/a^2); otherwise u = a - 1, r = sqrt(u) sqrt(a + 1), the value ln_1p(u + r) and the slope b / r.

**Range and errors:** a <= 1 gives NoValue.

**Derivation:** from the starting equations above and d/da acosh(a) = 1 / sinh(acosh(a)) = 1 / sqrt(a^2 - 1), from cosh(acosh(a)) = a.

## dual_atanh

**What it calculates:** the inverse hyperbolic tangent and its slope.

**Equation:** atanh(a + b e) = atanh(a) + b / (1 - a^2) e.

**Steps the code does:** |a| must be below 1; the slope is (b / (1 + |a|)) / (1 - |a|), the same number as b / (1 - a^2) with no cancellation.

**Range and errors:** |a| >= 1 gives NoValue.

**Derivation:** from the starting equations above and d/da atanh(a) = 1 / (1 - a^2), from tanh(atanh(a)) = a.

## dual_exp_m1

**What it calculates:** the exp(x) - 1 and its slope.

**Equation:** (exp(a + b e) - 1) = expm1(a) + b exp(a) e.

**Steps the code does:** calls expm1 and exp of a; each must be finite.

**Range and errors:** an overflow gives NoValue.

**Derivation:** from the starting equations above and d/da (exp(a) - 1) = exp(a).

## dual_ln_1p

**What it calculates:** the ln(1 + x) and its slope.

**Equation:** ln(1 + a + b e) = ln_1p(a) + b / (1 + a) e.

**Steps the code does:** d = 1 + a must be above 0; the value is ln_1p(a); the slope is b / d.

**Range and errors:** 1 + a <= 0 gives NoValue.

**Derivation:** from the starting equations above and d/da ln(1 + a) = 1 / (1 + a).

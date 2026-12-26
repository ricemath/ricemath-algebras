# Methods of src/cd.rs

An element of a Cayley-Dickson algebra of `n = 2^k` coefficients (k <= 6) is a slice `a[0..n]`;
`a[0]` is the real part. `Signature` holds the sign `g_k` of each doubling and the weights `w_i`.

## basis_product

**What it calculates:** the product of two basis elements, `e_i e_j = s e_(i xor j)`, as `(s, i xor j)`.

**Equation:** the doubling rule `(a, b)(c, d) = (a c + g d* b, d a + b c*)`, `s` in {-1, 0, 1}.

**Steps the code does:** checks `i` and `j` against the dimension (Invalid otherwise), then runs `sign`:
for each doubling level k from the top down it reads bit `h = 2^(k-1)` of i and j, clears it, and
(low, low) does nothing; (low, high) swaps the lower parts; (high, low) flips the sign when the lower part of j
is not 0; (high, high) multiplies by `g_k`, flips the sign when the lower part of j is not 0 and swaps. A zero sign stops early.

**Range and errors:** i, j below the dimension; no overflow is possible.

**Derivation:** Start with the defining product P_g((a,b),(c,d)) = (ac + g d* b, da + bc*)
and involution (a,b)* = (a*,-b), over real scalars. Substitution of the four possible
half-basis pairs gives (e_i e_j,0), (0,e_j e_i), (0,e_i e_j*), and
(g e_j* e_i,0), respectively. A lower basis element conjugates to itself for
index zero and to its negative otherwise. These four substitutions therefore give
exactly the sign flips, gamma factor and swaps in `sign`. Induction from e_0 e_0 = 1
proves the recursion; the high output bit is the xor of the input high bits, so
induction also proves the index i xor j. A zero gamma annihilates the last case.

The alternative product B((a,b),(c,d)) = (ac-db*,a*d+cb) supplied in the packet
is related at a division doubling by T(a,b)=(a,b*). Indeed
T(B(x,y))=(ac-db*,d*a+b*c*)=P_-1(T(x),T(y)), since (xy)*=y*x*.
Also T(T(x))=x and T commutes with the involutions. On basis units T fixes
(e_i,0) and (0,1), and negates (0,e_i) for i>0. Substitution into the four
half-basis cases above checks the map on every pair; bilinearity extends it to
elements. The split extension changes the minus sign to gamma +1; it is the
specified algebra definition, not a claim that the quoted division formula has
gamma +1. No source text or locator is claimed as read here.

## basis_sign

**What it calculates:** the same sign as `basis_product`, from a list of `g_k` values, usable in constants.

**Equation:** as for basis_product.

**Steps the code does:** from the highest level down, it keeps a parity bit: it flips when the lower part of j is not 0 and the high bit of i is set, flips for `g < 0` when both high bits are set, returns 0 for `g = 0`, and swaps the lower parts when the high bit of j is set. It returns -1 for odd parity, else 1.

**Range and errors:** more than 6 doublings give 0. No error type.

**Derivation:** Apply the four substitutions proved in [basis_product](#basis_product).
The sign is represented as (-1)^neg. The high bit of i and a nonzero low j
contribute the conjugation parity; two high bits contribute gamma, represented by
a parity flip for -1 and immediate zero for 0. A high bit of j reverses the two
low operands in both cases that require a swap. Clearing each high bit and
repeating therefore preserves the sign invariant until dimension one. More than
six gammas returns zero; indices and gammas outside the documented preconditions
have no algebraic interpretation.

## mul

**What it calculates:** the product `a b` of two elements.

**Equation:** `(a b)_k = sum over i xor j = k of s(i, j) a_i b_j`.

**Steps the code does:** checks both elements and the output size; for each pair (i, j) it takes `s(i, j)` from the sign rule, skips a zero sign, forms `a_i b_j` with a checked multiply and adds or subtracts it in slot `i xor j` with a checked operation; it copies the slots to `out` at the end.

**Range and errors:** every overflow of an `i64` or a non-finite float is NoValue; a wrong length is Invalid.

**Derivation:** Expand a=sum_i a_i e_i and b=sum_j b_j e_j using bilinearity over the
real scalar coefficients. Substituting e_i e_j=s(i,j)e_(i xor j), proved in
[basis_product](#basis_product), and collecting each output index k gives
(ab)_k=sum_(i xor j=k) s(i,j)a_i b_j. This is precisely the nested loop, including
skipping s=0. Checked operations retain this algebraic expression when they
succeed; intermediate overflow is an error, not a change to the expression.

## conj

**What it calculates:** the conjugate `a*`.

**Equation:** `a*_0 = a_0`, `a*_i = -a_i` for i > 0.

**Steps the code does:** checks sizes; copies index 0; negates the other indices with a checked negation.

**Range and errors:** the negation of the minimum `i64` is NoValue.

**Definition:** the conjugate of a doubled element is `(a, b)* = (a*, -b)`; by induction it keeps the real part and negates all others.

## norm

**What it calculates:** the norm `N(a) = a a*` (real number).

**Equation:** `N(a) = sum w_i a_i^2` with the weight `w_i` in {-1, 0, 1} from the signature.

**Steps the code does:** adds `w_i a_i^2` for each i with `w_i` not 0, with checked square, add and subtract.

**Range and errors:** overflow is NoValue; the result can be 0 or negative for split algebras.

**Definition:** the weighted sum of squares above is the definition used by this crate.

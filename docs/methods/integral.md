# Methods of the integral quaternion and octonion functions of src/integral.rs

Written from the code and the module doc. No source text was read; a function with no full derivation stays in `docs/missing-citations.txt`.

## is_hurwitz

**What it calculates:** whether a doubled-coordinate quaternion is a Hurwitz quaternion.

**Steps the code does:** compares the parity of the four coordinates.

**Range and errors:** Range: any `i64`.

**Definition:** a Hurwitz quaternion has four coordinates that are all whole numbers or all halves of odd numbers; in doubled coordinates the four values are all even or all odd.

## is_integral_octonion

**What it calculates:** whether a doubled vector is an integral octonion of the order `order`.

**Steps the code does:** exchanges the places 0 and `order`; then the vector must be all even, all odd, or odd exactly on the set `{0}` plus a line of the table, or exactly on the 4 places left.

**Range and errors:** Errors: InvalidInput when `order` is not 1 to 7.

**Source:** none read; the set and the seven orders are derived in the module doc and a test checks closure on all 240 x 240 products.

## hurwitz_mul

**What it calculates:** the product of two Hurwitz quaternions.

**Steps the code does:** checks that both are members; multiplies the doubled coordinates with the quaternion product and halves the result (checked); the doubled product is `2 a b`.

**Range and errors:** Errors: InvalidInput for a non-member; NoValue on overflow.

**Source:** none read; the method is derived in the module doc and tested exactly; no text was read for the Hurwitz order.

## hurwitz_norm

**What it calculates:** the norm of a Hurwitz quaternion, a whole number.

**Equation:** `N(a) = (sum of the squares of the doubled coordinates) / 4`.

**Steps the code does:** checks membership; sums the squares of the doubled coordinates and divides by 4 (checked).

**Range and errors:** Errors: InvalidInput for a non-member; NoValue on overflow.

**Source:** none read; the method is derived in the module doc and tested exactly; no text was read for the Hurwitz order.

## integral_octonion_mul

**What it calculates:** the product of two integral octonions of one order.

**Steps the code does:** checks the order and both members; multiplies the doubled coordinates with the octonion product of the crate and halves the result (checked).

**Range and errors:** Errors: InvalidInput for a bad order or a non-member; NoValue on overflow.

**Source:** none read; the method is derived in the module doc and tested exactly; no text was read for the Hurwitz order.

## octonion_norm

**What it calculates:** the norm of an integral octonion, a whole number.

**Equation:** `N(a) = (sum of the squares of the doubled coordinates) / 4`.

**Steps the code does:** checks the order and membership; sums the squares of the doubled coordinates and divides by 4 (checked).

**Range and errors:** Errors: InvalidInput for a bad order or a non-member; NoValue on overflow.

**Source:** none read; the method is derived in the module doc and tested exactly; no text was read for the Hurwitz order.

## hurwitz_count

**What it calculates:** the number of Hurwitz quaternions of norm `n`.

**Equation:** `count(n) = 24 * (sum of the odd divisors of n)`.

**Steps the code does:** sums the odd divisors of `n` with checked arithmetic and multiplies by 24.

**Range and errors:** Errors: InvalidInput for `n = 0`; NoValue on overflow.

**Source:** none read; the formula is stated in the module doc, no source was read for it, and a test compares it with the enumeration.

## octonion_count

**What it calculates:** the number of integral octonions of norm `n` (one order).

**Equation:** `count(n) = 240 * (sum of the cubes of the divisors of n)`.

**Steps the code does:** sums the cubes of the divisors of `n` with checked arithmetic and multiplies by 240.

**Range and errors:** Errors: InvalidInput for `n = 0`; NoValue on overflow.

**Source:** none read; the formula is stated in the module doc, no source was read for it, and a test compares it with the enumeration.

## hurwitz_for_each

**What it calculates:** a call of `f` for each Hurwitz quaternion of norm `n`.

**Steps the code does:** a depth-first walk over doubled vectors whose squares sum to `4 n`, keeping the vectors whose coordinates have one parity.

**Range and errors:** Errors: InvalidInput for `n = 0`; NoValue when `4 n` does not fit.

**Source:** none read; the method is derived in the module doc and tested exactly; no text was read for the Hurwitz order.

## octonion_for_each

**What it calculates:** a call of `f` for each integral octonion of one order with norm `n`.

**Steps the code does:** the same walk over 8 doubled coordinates with the squares summing to `4 n`, keeping the members of the order.

**Range and errors:** Errors: InvalidInput for a bad order or `n = 0`; NoValue when `4 n` does not fit.

**Source:** none read; the method is derived in the module doc and tested exactly; no text was read for the Hurwitz order.

## hurwitz_unit

**What it calculates:** the `index`-th Hurwitz unit, 0 to 23.

**Steps the code does:** takes the `index`-th element of the walk of `hurwitz_for_each` for norm 1.

**Range and errors:** Errors: InvalidInput when `index` is 24 or more.

**Source:** none read; the method is derived in the module doc and tested exactly; no text was read for the Hurwitz order.

## octonion_unit

**What it calculates:** the `index`-th unit of an order, 0 to 239.

**Steps the code does:** takes the `index`-th element of the walk of `octonion_for_each` for norm 1.

**Range and errors:** Errors: InvalidInput for a bad order or `index` of 240 or more.

**Source:** none read; the method is derived in the module doc and tested exactly; no text was read for the Hurwitz order.

## hurwitz_nearest

**What it calculates:** the Hurwitz quaternion nearest to a float point.

**Steps the code does:** for each of the two cosets (all whole, all half) rounds each coordinate alone (a tie goes up); keeps the coset with the least squared distance; equal cosets go to the first in the order of the coset code.

**Range and errors:** Range: the squared distance is at most 1/2. Errors: NoValue when the result does not fit.

**Source:** none read; the method is derived in the module doc (cosets of the whole-number lattice, each coordinate rounded alone, least squared distance wins).

## hurwitz_nearest_exact

**What it calculates:** the Hurwitz quaternion nearest to an exact point.

**Steps the code does:** the same search as `hurwitz_nearest` with `Ratio` coordinates.

**Range and errors:** Errors: NoValue on overflow.

**Source:** none read; the method is derived in the module doc (cosets of the whole-number lattice, each coordinate rounded alone, least squared distance wins).

## octonion_nearest

**What it calculates:** the integral octonion of one order nearest to a float point.

**Steps the code does:** exchanges the places 0 and `order`, searches the 16 cosets of the set `S` (each coordinate rounded alone, least squared distance, ties by coset code) and exchanges back.

**Range and errors:** Range: the squared distance is at most 1/2. Errors: InvalidInput for a bad order or a non-finite point; NoValue when too large.

**Source:** none read; the method is derived in the module doc (cosets of the whole-number lattice, each coordinate rounded alone, least squared distance wins).

## octonion_nearest_exact

**What it calculates:** the integral octonion of one order nearest to an exact point.

**Steps the code does:** the same search as `octonion_nearest` with `Ratio` coordinates.

**Range and errors:** Errors: InvalidInput for a bad order; NoValue on overflow.

**Source:** none read; the method is derived in the module doc (cosets of the whole-number lattice, each coordinate rounded alone, least squared distance wins).

## hurwitz_div_rem_right

**What it calculates:** the quotient and remainder `a = q b + r`.

**Equation:** `q = nearest(a b^-1), r = a - q b`.

**Steps the code does:** forms `a b*` with `cd::mul` (`b*` is the conjugate) and divides by the norm of `b` into a `Ratio` point (`a b^-1 = a b* / N(b)`), takes the nearest Hurwitz quaternion `q`, and sets `r = a - q b`.

**Range and errors:** Range: `2 norm(r) <= norm(b)`. Errors: InvalidInput for a non-member or `b = 0`; NoValue on overflow.

**Source:** none read; the rule is derived in the module doc: the nearest element gives a remainder of norm at most half the norm of `b`.

## hurwitz_div_rem_left

**What it calculates:** the quotient and remainder `a = b q + r`.

**Equation:** `q = nearest(b^-1 a), r = a - b q`.

**Steps the code does:** forms `b* a` with `cd::mul` and divides by the norm of `b` into a `Ratio` point, takes the nearest Hurwitz quaternion `q`, and sets `r = a - b q`.

**Range and errors:** As `hurwitz_div_rem_right`.

**Source:** none read; the rule is derived in the module doc: the nearest element gives a remainder of norm at most half the norm of `b`.

## octonion_div_rem_right

**What it calculates:** the quotient and remainder `a = q b + r` of integral octonions.

**Equation:** `q = nearest(a b^-1), r = a - q b`.

**Steps the code does:** as `hurwitz_div_rem_right` with the octonion product and `octonion_nearest_exact` of the given order; checks that `a` is a member.

**Range and errors:** Range: `2 norm(r) <= norm(b)`. Errors: InvalidInput for a bad order, a non-member or `b = 0`; NoValue on overflow.

**Source:** none read; the rule is derived in the module doc: the nearest element gives a remainder of norm at most half the norm of `b`.

## octonion_div_rem_left

**What it calculates:** the quotient and remainder `a = b q + r` of integral octonions.

**Equation:** `q = nearest(b^-1 a), r = a - b q`.

**Steps the code does:** as `hurwitz_div_rem_left` with `octonion_nearest_exact` of the given order.

**Range and errors:** As `octonion_div_rem_right`.

**Source:** none read; the rule is derived in the module doc: the nearest element gives a remainder of norm at most half the norm of `b`.

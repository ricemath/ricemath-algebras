Mutants not caught before this row: 15; killed by this row: 1; listed as equivalent: 14.

Killed: `src/exp_log.rs:110 (vector_factors)` col 22 `>` to `>=`. With a zero vector part, `m == 0`, the mutant
calls `vector_norm` with `e = ilogb(0) = i32::MIN`, and `-e` panics with an overflow in the test profile;
`tests/mutants_5_properties_exp_log.rs` calls `exp` on the element 0 and on `[ln 2, 0, 0, 0]` (checked by a hand
mutation: both tests fail with the mutant and pass with the real code).

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/division.rs:75 (inverse) | col 42 `>` to `>=` | The fold keeps the maximum of `v.abs()`; when `v.abs() == m` both branches keep the same value, and `check_element` rejects NaN. |
| src/dual.rs:504 (dual_asinh) | col 17 `<` to `<=` | The branch `t <= 0` runs first and takes `a == ±0`, so in the `a < 0` test `a` is never 0 and `a < 0` equals `a <= 0`. |
| src/exp_log.rs:104 (vector_factors) | col 42 `>` to `>=` | The fold keeps the maximum of `x.abs()`; on equal values both branches keep the same value. |
| src/exp_log.rs:209 (ln) | col 42 `>` to `>=` | The fold keeps the maximum of `x.abs()`; on equal values both branches keep the same value. |
| src/matrix.rs:218 (two_term_zero_divisors) | col 43 `*` to `/` | The mutant computes `(s / t) * d`; `t` loops over `[1, -1]`, and for `t = ±1` the integer `s / t` equals `s * t`. |
| src/matrix.rs:222 (two_term_zero_divisors) | col 41 `+` to `-` | The fold then gives the negated sum of the terms with this index, and a sum is 0 exactly when its negation is 0. |
| src/matrix.rs:222 (two_term_zero_divisors) | col 52 `==` to `!=` | Only `i^k = j^l` and `i^l = j^k` can make two indices equal, so the terms form 4 singles, 1 pair and 2 singles, or 2 pairs; the sum over the other indices is odd (nonzero) in the first two forms and is the other pair's sum in the third, so the test has the same value. |
| src/properties.rs:150 (is_alternative) | col 45 `+` to `-` | Values of the associator are in {-2, 0, 2}, and by flexibility the right sum is minus the left sum; an exhaustive search over all 1093 gamma lists in {-1, 0, 1} with 0 to 6 levels (every valid signature, `Signature::new`) gave the same result for the mutant and the real code on each. |
| src/properties.rs:151 (is_alternative) | col 21 `&&` to `\|\|` | Every Cayley-Dickson algebra is flexible (`A(i,j,k) = -A(k,j,i)`), so `A(k,i,j) + A(k,j,i) = -(A(j,i,k) + A(i,j,k))` and the two tests are nonzero together. |
| src/properties.rs:151 (is_alternative) | col 49 `+` to `-` | By flexibility `A(k,i,j) - A(k,j,i) = A(i,j,k) - A(j,i,k)`, so this mutant gives the same condition as the col 45 mutant above, which the exhaustive search shows equivalent. |
| src/properties.rs:184 (is_flexible) | replace with `true` | Every Cayley-Dickson algebra is flexible for every valid gamma list, so the real function always returns true. |
| src/properties.rs:232 (is_composition) | col 22 `+` to `*` | The mutant starts `i2` at `i` instead of `i + 1`; `i2 == i` gives `j2 == j`, which the `j < j2` test skips, so no check is added. |
| src/properties.rs:236 (is_composition) | col 22 `<` to `<=` | `j == j2` needs `i == i2`, but `i2 > i` in the loop, so the case never occurs. |
| src/properties.rs:236 (is_composition) | col 22 `<` to `>` | The tested sum is symmetric when `j` and `j2` swap, so visiting the other member of each pair gives the same result. |

`cargo mutants` could not be started by this row (the session did not allow the command); the list above is the
list of the row, each mutant was checked from the code, and the `vector_factors` mutant was applied by hand.

Mutants not caught before this row: 15; killed by this row: 0; listed as equivalent: 15.

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/division.rs:75 (inverse) | col 42 `>` to `>=` | The fold is a maximum of `v.abs()`; on equal values both branches keep the same number. |
| src/dual.rs:504 (dual_asinh) | col 17 `<` to `<=` | The branch `t <= 0` runs first, so `a` is never 0 (of either sign) here, and `a < 0` equals `a <= 0`. |
| src/exp_log.rs:104 (vector_factors) | col 42 `>` to `>=` | The fold is a maximum; on equal values both branches keep the same number. |
| src/exp_log.rs:110 (vector_factors) | col 22 `>` to `>=` | With `m == 0` every vector part is 0; `libm::ilogb(0)` is `-i32::MAX`, so `-e` does not overflow, `scalbn(0, i32::MAX)` is 0, `q == 0`, and the inner branch returns `(1, 1)` like the outer else. |
| src/exp_log.rs:209 (ln) | col 42 `>` to `>=` | The fold is a maximum; on equal values both branches keep the same number. |
| src/matrix.rs:218 (two_term_zero_divisors) | col 43 `*` to `/` | Column 43 is the first `*` of `s * t * d`, so the mutant computes `(s / t) * d`; `t` loops over `[1, -1]`, and for `t = ±1` the integer `s / t` equals `s * t`. |
| src/matrix.rs:222 (two_term_zero_divisors) | col 41 `+` to `-` | The fold then gives the negated sum of the terms with this index, and a sum is 0 exactly when its negation is 0. |
| src/matrix.rs:222 (two_term_zero_divisors) | col 52 `==` to `!=` | Only `i^k = j^l` and `i^l = j^k` can give equal indices, so the four terms form 4 singles, 1 pair or 2 pairs, and for each form the changed test has the same truth value as the real one. |
| src/properties.rs:150 (is_alternative) | col 45 `+` to `-` | The mutant returns false when some basis triple has `A(i,j,k) != ±A(j,i,k)`, the real code when some triple has `A(i,j,k) != -A(j,i,k)`; `tests/mutants_4_properties_exp_log.rs` checks the real code against the product definition, and a hand run of the mutant on all 121 gamma lists in {-1,0,1} to 4 levels gave the same result on each. |
| src/properties.rs:151 (is_alternative) | col 21 `&&` to `\|\|` | Every Cayley-Dickson algebra is flexible (`A(i,j,k) = -A(k,j,i)`), so the right sum `A(k,i,j) + A(k,j,i)` is minus the left sum and the two tests are nonzero together. |
| src/properties.rs:151 (is_alternative) | col 49 `+` to `-` | By flexibility, `A(k,i,j) - A(k,j,i) = A(i,j,k) - A(j,i,k)`, so this mutant gives the same condition as the col 45 mutant above, which is equivalent. |
| src/properties.rs:184 (is_flexible) | replace with `true` | Every Cayley-Dickson algebra is flexible (checked by earlier rows for all gamma lists in {-1,0,1} to 5 levels), so the real function always returns true. |
| src/properties.rs:232 (is_composition) | col 22 `+` to `*` | The mutant starts `i2` at `i` instead of `i + 1`; `i2 == i` gives `j2 == j`, which the `j < j2` test skips, so no check is added. |
| src/properties.rs:236 (is_composition) | col 22 `<` to `<=` | `j == j2` needs `i == i2`, but `i2 > i` in the loop, so the case never occurs. |
| src/properties.rs:236 (is_composition) | col 22 `<` to `>` | The tested sum is symmetric when `j` and `j2` swap, so visiting the other member of each pair gives the same result. |

The tool was not run by this row (the session could not start `cargo mutants`); each mutant was checked from the
code, and the col 45 mutant was also applied by hand and run against the new tests.

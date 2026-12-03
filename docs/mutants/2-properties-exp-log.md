Mutants not caught before this row: 13; killed by this row: 1; listed as equivalent: 12.

| Location | Mutation | Why no test can tell it apart |
|---|---|---|
| src/division.rs line 74 (inverse) | `>` to `>=` | The fold keeps `v.abs()` when equal to `m`, and the two values are the same number. |
| src/dual.rs line 492 (dual_asinh) | `<` to `<=` | This branch runs only when `t = a.abs() > 0`, so `a` is never 0 and `a < 0` equals `a <= 0`. |
| src/exp_log.rs line 104 (vector_factors) | `>` to `>=` | On equality the fold replaces `m` by a value that is equal to it. |
| src/exp_log.rs line 207 (ln) | `>` to `>=` | On equality the fold replaces `m` by a value that is equal to it. |
| src/matrix.rs line 214 (two_term_zero_divisors) | `*` to `/` | The sign `d` is always +1 or -1, so `s * t / d` equals `s * t * d`. |
| src/matrix.rs line 218 (two_term_zero_divisors) | `+` to `-` | The fold then gives the negated sum of the terms with this index, and a sum is zero exactly when its negation is zero. |
| src/matrix.rs line 218 (two_term_zero_divisors) | `==` to `!=` | Only `i^k = j^l` and `i^l = j^k` can give equal indices, so the four terms form 4 singles, 1 pair or 2 pairs; for each form the changed test (total minus group sum is 0 for every index) has the same truth value as the real one. |
| src/properties.rs line 148 (is_alternative) | `\|\|` to `&&` | Every Cayley-Dickson algebra is flexible, so the right-alternative sum is the negative of the left-alternative sum and the two tests fail together. |
| src/properties.rs line 180 (is_flexible) | body replaced by `true` | Every Cayley-Dickson algebra is flexible (Schafer), so the function returns true for every valid signature. |
| src/properties.rs line 227 (is_composition) | `+` to `*` | `i * 1` is `i`, so the loop adds `i2 = i`, where `j2 = j` and `j < j2` is false. |
| src/properties.rs line 231 (is_composition) | `<` to `<=` | `j == j2` needs `i == i2`, which the loop excludes since `i2 > i`. |
| src/properties.rs line 231 (is_composition) | `<` to `>` | The checked sum is symmetric under swapping `j` and `j2`, so the other ordering visits the same pairs. |

Killed by this row: src/exp_log.rs line 110 (vector_factors) `>` to `>=`; with `m = 0` the mutant takes `ilogb(0) = i32::MIN` and `-e` overflows, tested by `tests/mutants_2_properties_exp_log.rs`.

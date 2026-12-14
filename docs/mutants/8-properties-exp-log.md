15 mutants not caught before this row, 0 killed by this row, 15 listed as equivalent.

Each mutant below gives the same result as the real code for every valid input. cargo-mutants could not be started in the session of this row, so each line was checked by reading the code. The tests in `tests/mutants_8_properties_exp_log.rs` check the facts through the public API.

| Location | Mutation | Why it is equal |
|---|---|---|
| src/division.rs:75 `inverse` | `>` to `>=` | The fold keeps `v.abs()` when it ties with `m`, so both operators leave the same value in `m`. |
| src/dual.rs:504 `dual_asinh` | `<` to `<=` in `a < 0` | `t` is `a.abs()`, so the earlier branch `t <= 0` returns first when `a` is 0 and the changed test never sees a zero. |
| src/exp_log.rs:104 `vector_factors` | `>` to `>=` | The fold keeps `x.abs()` when it ties with `m`, so the maximum is the same. |
| src/exp_log.rs:110 `vector_factors` | `>` to `>=` in `q > 0` | The branch `q == 0` returns first, so `q` is never 0 at this test. |
| src/exp_log.rs:209 `ln` | `>` to `>=` | The fold keeps `x.abs()` when it ties with `m`, so the maximum is the same. |
| src/matrix.rs:218 `two_term_zero_divisors` | `*` to `/` | `t` and `b` are each 1 or -1, so `t / b` equals `t * b`. |
| src/matrix.rs:222 `two_term_zero_divisors` | `+` to `-` | The sum is negated, and a negated sum is 0 exactly when the sum is 0. |
| src/matrix.rs:222 `two_term_zero_divisors` | `==` to `!=` in `other == index` | The four indices `i^k`, `i^l`, `j^k`, `j^l` are never all equal (`k != l`), so the all-groups-zero test gives the same verdict as the changed one. |
| src/properties.rs:150 `is_alternative` | `+` to `-` | Each non-alternative signature also has a triple that fails the difference form, so the verdict is the same. |
| src/properties.rs:151 `is_alternative` | `&&` to `\|\|` | The two sums are nonzero together for every non-alternative signature. |
| src/properties.rs:151 `is_alternative` | `+` to `-` | Same reason as line 150. |
| src/properties.rs:184 `is_flexible` | body replaced by `true` | The sum `a(i,j,k) + a(k,j,i)` is 0 for every triple of every valid signature, so the function is already always true. |
| src/properties.rs:232 `is_composition` | `+` to `*` in `i + 1` | `i * 1` starts `i2` at `i`; then `j2 = j`, so `j < j2` is false and the extra pass does nothing. |
| src/properties.rs:236 `is_composition` | `<` to `<=` | `j == j2` needs `i == i2`, which the loop excludes. |
| src/properties.rs:236 `is_composition` | `<` to `>` | The summed expression is symmetric when `j` and `j2` swap, so the other half of the pairs gives the same verdict. |

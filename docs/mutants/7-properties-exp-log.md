15 mutants not caught before this row, 0 killed by this row, 15 listed as equivalent.

Each mutant below gives the same result as the real code for every valid input. The tests in `tests/mutants_7_properties_exp_log.rs` and `tests/mutants_6_properties_exp_log.rs` check the facts through the public API.

| Location | Mutation | Why it is equal |
|---|---|---|
| src/division.rs:75 `inverse` | `>` to `>=` | The fold keeps `v.abs()` when it ties with `m`, so both operators leave the same value in `m`. |
| src/dual.rs:504 `dual_asinh` | `<` to `<=` in `a < 0` | The earlier branch `t <= 0` already returns `a` when `a` is 0, so the changed test never sees a zero. |
| src/exp_log.rs:104 `vector_factors` | `>` to `>=` | The fold keeps `x.abs()` when it ties with `m`, so the maximum is the same. |
| src/exp_log.rs:110 `vector_factors` | `>` to `>=` in `q > 0` | The branch `q == 0` returns first, so `q` is never 0 at this test. |
| src/exp_log.rs:209 `ln` | `>` to `>=` | The fold keeps `x.abs()` when it ties with `m`, so the maximum is the same. |
| src/matrix.rs:218 `two_term_zero_divisors` | `*` to `/` | `t` and `b` are each 1 or -1, so `t / b` equals `t * b`. |
| src/matrix.rs:222 `two_term_zero_divisors` | `+` to `-` | The sum is negated, and a negated sum is 0 exactly when the sum is 0. |
| src/matrix.rs:222 `two_term_zero_divisors` | `==` to `!=` in `other == index` | The four indices `i^k`, `i^l`, `j^k`, `j^l` are never all equal (`k != l`), so with two or more groups all group sums equal the total only when each is 0. |
| src/properties.rs:150 `is_alternative` | `+` to `-` | Evidence in `tests/mutants_6_properties_exp_log.rs`: each non-alternative signature also has a triple that fails the difference form. |
| src/properties.rs:151 `is_alternative` | `&&` to `\|\|` | Same evidence: the two sums are nonzero together for every non-alternative signature. |
| src/properties.rs:151 `is_alternative` | `+` to `-` | Same evidence as line 150. |
| src/properties.rs:184 `is_flexible` | body replaced by `true` | The associator sum `a(i,j,k) + a(k,j,i)` is 0 for every triple of every valid signature, so the function is already always true (checked to 4 levels in the tests). |
| src/properties.rs:232 `is_composition` | `+` to `*` in `i + 1` | `i * 1` starts `i2` at `i`; then `j2 = j`, so `j < j2` is false and the extra pass does nothing. |
| src/properties.rs:236 `is_composition` | `<` to `<=` | `j == j2` needs `i == i2`, which the loop excludes. |
| src/properties.rs:236 `is_composition` | `<` to `>` | The summed expression is symmetric when `j` and `j2` swap, so the test on the other half of the pairs gives the same verdict. |

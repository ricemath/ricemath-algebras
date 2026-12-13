15 mutants not caught before this row, 0 killed by this row, 15 listed as equivalent.

Locations below use the task's line numbers (unchanged in production code).
Equivalent mutations cannot be killed by a test of observable behavior.
The tests in `tests/mutants_8_properties_exp_log.rs` exercise both float types,
signed zeros, tied maxima, null vector norms and exact products with zero gammas.
The private tests in `src/properties.rs::mutant_tests` check the associator
facts used below without reimplementing the associator.

| Location | Mutation | Code fact that makes the mutation equal |
|---|---|---|
| `src/division.rs:75`, `inverse` | `>` to `>=` | At equality the fold chooses between equal nonnegative absolute values, so its numeric value and bits do not change, including zero. |
| `src/dual.rs:504`, `dual_asinh` | `<` to `<=` | Both signed zeros have already returned through `t <= ZERO`, so the sign-restoration comparison only sees nonzero `a`. |
| `src/exp_log.rs:104`, `vector_factors` | `>` to `>=` | At a tie both candidates are the same nonnegative absolute value, including positive zero, so the selected maximum is identical. |
| `src/exp_log.rs:110`, `vector_factors` | `>` to `>=` | The preceding `q == ZERO` branch excludes both signed zeros and the checked norm excludes NaN, leaving identical comparisons. |
| `src/exp_log.rs:209`, `ln` | `>` to `>=` | Choosing the new or previous equal absolute maximum leaves exactly the same floating-point value. |
| `src/matrix.rs:218:43`, `two_term_zero_divisors` | first `*` to `/` in `s * t * d` | The replacement is `(s / t) * d`, and `t` is always 1 or -1, so division equals multiplication even when `d` is zero. |
| `src/matrix.rs:222:41`, `two_term_zero_divisors` | `+` to `-` | Starting from zero, subtracting each selected term negates the final sum, preserving its zero test without overflow because there are only four signed-unit-or-zero terms. |
| `src/matrix.rs:222:52`, `two_term_zero_divisors` | `==` to `!=` | There are at least two XOR-index groups, and requiring every complementary group sum to vanish forces the total and every individual group sum to vanish. |
| `src/properties.rs:150`, `is_alternative` | first `+` to `-` | Flexibility makes the two original sums negatives, and whenever one is nonzero one of its two associator coefficients is zero, so replacing the first sum by its difference preserves the conjunction. |
| `src/properties.rs:151:21`, `is_alternative` | `&&` to `\|\|` | Flexibility makes the two sums negatives of each other, hence their nonzero predicates always agree. |
| `src/properties.rs:151:49`, `is_alternative` | second `+` to `-` | Whenever the first sum is nonzero, the opposite second sum has one zero associator coefficient, so its difference is also nonzero. |
| `src/properties.rs:184`, `is_flexible` | body to `true` | The Cayley-Dickson product is flexible for every permitted gamma, so the basis associator sum checked by this function always vanishes. |
| `src/properties.rs:232`, `is_composition` | `+` to `*` in `i + 1` | The only added iteration is `i2 == i`, which gives `j2 == j` and is excluded by `j < j2`. |
| `src/properties.rs:236`, `is_composition` | `<` to `<=` | Equality of `j` and `j2 = i ^ i2 ^ j` would require `i == i2`, excluded by the outer loop. |
| `src/properties.rs:236`, `is_composition` | `<` to `>` | Swapping `j` and `j2` interchanges the two integer summands, so checking the other half of the pairs gives the same verdict. |

For the complementary-sum mutation, let the total be T and the distinct group
sums be S1,...,Sm, with m >= 2 because k != l gives i^k != i^l.
The changed test requires every Sr = T; summing gives T = m*T,
so T = 0 and every Sr = 0, exactly the original condition.

For the alternative predicates, write A for the first associator and B for its
first-two-arguments swap. Flexibility identifies the right sum with -(A+B).
The basis multiplication rule gives cyclic associator coefficients that are
all equal or include zero coefficients; consequently A+B != 0 implies A == 0
or B == 0. The private tests check these implications and the three changed
predicates on every basis triple for standard, split and degenerate examples.
These finite examples support the structural argument; they are not an
exhaustive proof over all signatures.

Validation: the new integration tests passed in 0.08 seconds and the three
private tests passed in 0.32 seconds in their focused runs; Clippy passed with
warnings denied. A filtered cargo-mutants 27.1.0 pass using `--lib --test
mutants_8_properties_exp_log` confirmed all fifteen listed mutants as MISSED
with no TIMEOUT. Its location filter also included the unlisted `<` to `==`
composition mutation, which is not classified as equivalent here: that limited
suite does not run the existing public composition tests. The full five-file
command found 241 mutations; its unmutated baseline passed, but the complete
pass was stopped because it exceeds the session budget at the measured build
and test times. Full-suite mutation results remain to be obtained.

The unlisted `<` to `==` control mutation was caught when run separately
against `tests/properties.rs`; its survival in the limited suite is therefore
not evidence of equivalence. The gate passed workspace tests, no_std tests,
documentation and the microcontroller build before staticcheck encountered a
read-only cache directory; a rerun redirects its cache into `target/`.

The cache-adjusted gate rerun passed Rust workspace/no_std tests, documentation,
the microcontroller build, Go lint and Go race tests, but was stopped during
Go cross builds at the session deadline; it did not reach `GATE GREEN`.
The full mutation output is requested through `NEEDS_INPUT.json`; the gate
also needs to finish in a subsequent run.

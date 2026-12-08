Mutants not caught before this row: 15; killed by this row: 0; listed as equivalent: 14.

The counts do not add up to 15 because one mutant of the list was already caught before this row started:
`src/exp_log.rs:105 (vector_factors)` `m > 0` to `m >= 0` (line 110 in the list) fails both tests of
`tests/mutants_5_properties_exp_log.rs` with "attempt to negate with overflow".

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/division.rs:75 (inverse) | col 42 `>` to `>=` | The fold keeps the maximum of `v.abs()`, and when `v.abs() == m` both branches give the same value. |
| src/dual.rs:504 (dual_asinh) | col 17 `<` to `<=` | The branch `t <= 0` with `t = \|a\|` runs first, so `a` is never zero at this comparison. |
| src/exp_log.rs:104 (vector_factors) | col 42 `>` to `>=` | The fold keeps the maximum of `x.abs()`, and on equal values both branches give the same value. |
| src/exp_log.rs:209 (ln) | col 42 `>` to `>=` | The fold keeps the maximum of `x.abs()`, and on equal values both branches give the same value. |
| src/matrix.rs:218 (two_term_zero_divisors) | col 43 `*` to `/` | `t` is 1 or -1, so `s / t` equals `s * t`. |
| src/matrix.rs:222 (two_term_zero_divisors) | col 41 `+` to `-` | The fold gives the negated sum, which is zero exactly when the sum is zero. |
| src/matrix.rs:222 (two_term_zero_divisors) | col 52 `==` to `!=` | The four indices are all different or form two equal pairs (`i^k = j^l` exactly when `i^l = j^k`), and in both cases "every sum over the other indices is zero" holds exactly when "every sum over the same index is zero" holds, also with zero signs. |
| src/properties.rs:150 (is_alternative) | col 45 `+` to `-` | Each signature that is not alternative also has a basis triple where this difference and the right sum are both nonzero (note 1). |
| src/properties.rs:151 (is_alternative) | col 21 `&&` to `\|\|` | The algebras are flexible, `A(a,b,c) = -A(c,b,a)`, so the right sum is minus the left sum and both are nonzero together (note 1). |
| src/properties.rs:151 (is_alternative) | col 49 `+` to `-` | Each signature that is not alternative also has a basis triple where the left sum and this difference are both nonzero (note 1). |
| src/properties.rs:184 (is_flexible) | replace with `true` | The real function returns true for every valid signature (note 1). |
| src/properties.rs:232 (is_composition) | col 22 `+` to `*` | The only added case is `i2 == i`, which gives `j2 == j`, and the test `j < j2` skips it. |
| src/properties.rs:236 (is_composition) | col 22 `<` to `<=` | `j == j2` needs `i == i2`, but the loop has `i2 > i`. |
| src/properties.rs:236 (is_composition) | col 22 `<` to `>` | The tested sum does not change when `j` and `j2` swap, so the other member of each pair gives the same result. |

Note 1: `tests/mutants_6_properties_exp_log.rs` checks the two difference forms for 0 to 5 levels and
flexibility for 0 to 4 levels. The same two tests, with both bounds set to 6, passed once in a release
build, which covers all 1093 valid signatures (about 3 minutes, so it is not the committed bound).
A valid signature has at most 6 levels with each gamma in {-1, 0, 1}.

Method: `cargo mutants` is installed, but the session of this row did not allow the command, so there is
no tool report for this head. The 15 mutants of the list were made by hand: the `vector_factors` mutant
of line 105 alone, and the other 14 in three groups, each followed by `cargo test --offline`. All 14
passed every test; each reason above was checked against the code for the single mutant.

Mutants not caught before this row: 13; killed by this row: 1; listed as equivalent: 12.

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/division.rs:74 (inverse) | col 42 `>` to `>=` | The fold keeps `v.abs()` or `m`; when they are equal both choices give the same value. |
| src/exp_log.rs:104 (vector_factors) | col 42 `>` to `>=` | The fold is a maximum; on equal values both branches return the same number. |
| src/exp_log.rs:110 (vector_factors) | col 22 `>` to `>=` | `m == 0` means every vector part is 0, so `q == 0` and the inner branch returns `(1, 1)`, the same as the outer else. |
| src/exp_log.rs:207 (ln) | col 42 `>` to `>=` | The fold is a maximum; on equal values both branches return the same number. |
| src/matrix.rs:214 (two_term_zero_divisors) | col 43 `*` to `/` | `s * t * d` with `d` from `cd::sign`, which is always 1 or -1, so `s * t / d` equals `s * t * d`. |
| src/matrix.rs:218 (two_term_zero_divisors) | col 41 `+` to `-` | The sum is only compared with 0, and `-x == 0` exactly when `x == 0`. |
| src/matrix.rs:218 (two_term_zero_divisors) | col 52 `==` to `!=` | At least two distinct indices occur (`i^k != i^l`); if each sum of the other indices is 0 then total T satisfies (m-1)T = 0 with m >= 2, so T = 0 and each own-index sum is 0 too. |
| src/properties.rs:148 (is_alternative) | col 21 `\|\|` to `&&` | Every Cayley-Dickson algebra is flexible, so A(a,b,c) = -A(c,b,a); the right condition then equals minus the left condition and both fail together. |
| src/properties.rs:180 (is_flexible) | replace with `true` | Every Cayley-Dickson algebra is flexible (checked for all gamma lists in {-1,0,1} up to 5 doublings), so the real function always returns true. |
| src/properties.rs:227 (is_composition) | col 22 `+` to `*` | The mutant gives `i2` from `i` instead of `i+1`; `i2 == i` gives `j2 == j`, which the `j < j2` test skips, so no check is added. |
| src/properties.rs:231 (is_composition) | col 22 `<` to `<=` | `j == j2` needs `i == i2`, but `i2 > i` in the loop, so the case never occurs. |
| src/properties.rs:231 (is_composition) | col 22 `<` to `>` | The tested sum is symmetric when `j` and `j2` swap, so visiting the other member of each pair gives the same result. |
| src/dual.rs:492 (dual_asinh) | col 17 `<` to `<=` | Not equivalent: killed by `asinh_of_negative_zero_keeps_the_sign`; at `t == 0` the mutant returns `a` instead of `v`, which differs for `a = -0.0` in the sign bit. |

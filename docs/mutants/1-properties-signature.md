Previously uncaught: 16; killed by this row's tests: 9; equivalent: 7.

The locations below identify the original report; function names identify the
same expressions in the current source. Production code is unchanged.

| Location | Mutation | Why equivalent |
| --- | --- | --- |
| `properties.rs:148`, `is_alternative` (original 130) | `||` to `&&` | Flexibility gives `A(k,i,j) = -A(j,i,k)`, so the two tested sums are negatives and are nonzero together. |
| `properties.rs:180`, `is_flexible` (original 156) | Return `true` | Every supported Cayley-Dickson signature is flexible, including degenerate signatures, so the function already returns true for every constructible input. |
| `properties.rs:227`, `is_composition` (original 198) | `i + 1` to `i * 1` | The only added iteration has `i2 = i`, which forces `j2 = j` and fails the strict `j < j2` guard. |
| `properties.rs:231`, `is_composition` (original 202) | `<` to `<=` | Since `i2 > i`, their XOR is nonzero and `j2 = i ^ i2 ^ j` can never equal `j`. |
| `properties.rs:231`, `is_composition` (original 202) | `<` to `>` | Reversing the selected pair `j,j2` exchanges the two integer summands without changing their sum or the set of constraints. |
| `exp_log.rs:104`, `vector_factors` maximum fold (`exp`, original 113) | `>` to `>=` | Validated finite coefficients have nonnegative absolute values, so equal candidates and the running maximum have identical bits, including positive zero. |
| `exp_log.rs:207`, `ln` maximum fold (original 164) | `>` to `>=` | Validated finite coefficients have nonnegative absolute values, so choosing either operand on a tie leaves the maximum's bits unchanged. |

The alternative-identity argument uses the associator notation from the module
documentation: flexibility says `A(x,y,z) = -A(z,y,x)`; therefore the right
alternative sum is the negative of the left alternative sum at the same triple.
All these coefficients are small exact integers, so no rounding or overflow can
invalidate the argument. The composition sum is likewise exact integer arithmetic.

| Non-equivalent mutation | Regression test |
| --- | --- |
| `dual.rs`, `pair`: `&&` to `||` | `dual::tests::pair_rejects_either_nonfinite_component` checks a nonfinite value and a nonfinite derivative separately. |
| `dual.rs`, `positive`: `>` to `>=` | `dual::tests::positive_rejects_signed_zero_at_domain_boundary` checks both signed zeros, with positive and negative controls. |
| `scalar.rs`, `Float for f32::hypot`: return default | `float_hypot_has_exact_pythagorean_result` checks the exact 3-4-5 triangle with signed arguments. |
| `scalar.rs`, `Float for f32::exp_m1`: return default | `float_exp_m1_preserves_nonzero_tiny_inputs` checks exact rounding at signed powers of two. |
| `scalar.rs`, `Float for f64::exp_m1`: return default | `float_exp_m1_preserves_nonzero_tiny_inputs` checks exact rounding at signed powers of two. |
| `signature.rs`, `SEDENION`: delete each of four minus signs | `sedenion_constant_has_four_negative_gammas` checks the four public gammas directly, killing four distinct mutations. |

Integration tests are in `tests/mutants_1_properties_signature.rs`; private
helper tests are confined to the `#[cfg(test)]` module in `src/dual.rs`.
The scalar expected results follow exact mathematics rather than another
implementation of the function: `3² + 4² = 5²`, and for the chosen tiny
arguments the correction to `expm1(x) = x + x²/2 + …` is below half an ulp.

Validation: cargo-mutants 27.1.0 caught all nine non-equivalent mutations in a
targeted run using only `--lib --test mutants_1_properties_signature` (nine
caught, zero missed, zero timeouts). The new tests also pass without mutation,
and the workspace passes clippy with warnings denied.

The current source also has inverse hyperbolic functions beyond the original
report. The full scan exposed these additional survivors:

| Location | Mutation | Resolution |
| --- | --- | --- |
| `dual.rs:484`, `dual_asinh` | `>` to `==` | `dual_inverse_hyperbolics_accept_maximum_finite_inputs_with_zero_seed` requires successful evaluation at signed finite extremes, where the small branch overflows. |
| `dual.rs:484`, `dual_asinh` | `>` to `>=` | `dual_inverse_hyperbolics_use_small_branch_at_exact_threshold` checks the rounded value at the branch limit for both float types. |
| `dual.rs:492`, `dual_asinh` | `<` to `<=` | Equivalent: the preceding `t <= 0` arm already handles both signed zeros, so this comparison only sees nonzero `a`. |
| `dual.rs:513`, `dual_acosh` | `>` to `==` | `dual_inverse_hyperbolics_accept_maximum_finite_inputs_with_zero_seed` requires a value at the finite maximum, where the small branch overflows. |
| `dual.rs:513`, `dual_acosh` | `>` to `>=` | `dual_inverse_hyperbolics_use_small_branch_at_exact_threshold` checks the rounded value at the branch limit for both float types. |
| `exp_log.rs:110`, `vector_factors` | `>` to `>=` | Equivalent: the preceding `q == 0` arm handles zero, so this comparison only sees nonzero `q`. |

For the threshold test, a separate calculation with Python's standard-library
`decimal` at precision 90 evaluated the definitions
`ln(t + sqrt(t*t + 1))` and `ln(t + sqrt(t*t - 1))` at each representable
threshold. Both round to the same result as `ln(2*t)` for each float width;
the implementation's alternative large-argument expression differs by one ulp.
The test derives its reference from this asymptote, without storing oracle values
or reproducing the implementation's small-argument formula. The first-line
counts concern the original 16 only.

The full initial command tested 277 mutations: 249 caught, 19 missed, nine
unviable, zero timeouts. The updated-test rerun uses the same command with
`--iterate`, reusing the 258 previously caught or unviable results and retesting
all 19 survivors. No production code changed between these runs.
The three scalar mutations from the supplied older report were already caught
by the current checkout's existing tests; the new tests independently catch them
as well, as confirmed by the targeted nine-mutation run.

The final rerun caught 10 of the 19 survivors, with nine missed and zero
timeouts. All nine remaining mutations are equivalent: seven from the original
report, plus the guarded `dual_asinh` sign comparison and the guarded
`vector_factors` norm comparison listed above. Combining cached results with the
rerun gives 259 caught, nine equivalent survivors and nine unviable mutations
across all 277 candidates. The seven new tests finish in under one second in
focused runs; each is below the five-second limit.

The final `tools/gate.sh` run exited zero and ended with `GATE GREEN`, using
writable caches under `target/`. It covered workspace and no_std tests, lint,
documentation, the microcontroller build, and the Go, Perl and C checks.

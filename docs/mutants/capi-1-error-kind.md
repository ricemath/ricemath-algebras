Mutants not caught before this row: 14; killed by this row: 13; listed as equivalent: 1.

## Coverage of the original survivor list

Locations below use the original report's line numbers; function names identify the current code. The tests check the C caller's detail contract and all 256 kind bytes with five high-bit patterns, including negative codes.

| Location | Mutation | Test and checkable reason |
| --- | --- | --- |
| `rm_algebras_error_kind_name`, lines 282, 283, 285, 286, 287 | Delete the OK, INVALID_INPUT, NULL_POINTER, PANIC or UNKNOWN_ERROR arm (5 mutants). | `capi/tests/mutants_1_error_kind.rs::every_kind_has_its_exact_name` checks every numeric constant, extracted kind and exact string, so the fallback `unknown` cannot replace any arm. |
| Test constants `B` and `C`, lines 672–673 | Delete either negative sign (2 mutants). | `tests::bits_helper_and_constants` requires both affected components to be negative. |
| `tests::bits`, line 675 | Return `vec![0]`, `vec![1]` or `vec![]` (3 mutants). | `tests::bits_helper_and_constants` requires three distinct bit patterns in order and checks empty input separately. |
| `tests::dual_rows`, line 799 | Replace `!=` with `==`. | `tests::dual_rows_selects_by_name` requires no rows for an absent name and at least one row for `dual_sin`. |
| `tests::dual_result`, line 810 | Replace the body with `()`. | The two `dual_result_rejects_wrong_*` tests require an assertion panic for an incorrect success code or error code. |
| `tests::fixture`, line 909 | Replace `\|\|` with `&&`. | Equivalent: real rows fail parsing their empty gamma string, and for every function name in the five embedded sources the first parsable non-real row already has error `-`, so both filters select the same inputs. |
| `tests::check_new_error`, line 934 | Replace the body with `()`. | `tests::check_new_error_rejects_wrong_code` requires an assertion panic for a callback returning success instead of the expected fault. |

## Equivalent mutants

The `fixture` mutation is equivalent for the current embedded sources, including every possible function-name argument: absent names return `None`, and present names select identical inputs. A scan of all names across the five sources confirmed this. The `fixture_skips_real_signature` test passes under both versions because the later gamma parser also rejects `0:`; it does not kill this mutant. Changing generated fixtures to distinguish it is outside this row.

## Additional boundary coverage

Four additional `tests::dual_result_rejects_*` tests isolate the checks after the return-code assertion:
`wrong_success_bits` rejects a changed sign bit on zero, `stale_success_detail` rejects a nonzero
`set` bit, `wrong_error_detail` rejects missing core error text despite the correct code, and
`overwritten_error_output` rejects changed output despite the correct fault and detail.
The error cases obtain their expected fault from the core `dual_sqrt` result.

The integration tests check argument lengths zero, one, two and three; null input/output pointers and null detail; exact packed codes; kind names; all detail fields and numeric set bits; output preservation on failure; core result bits on success; and zero-filled detail storage after success. `dual_oversized_lengths_preserve_output_and_report_position` checks that excess input and output lengths are rejected, that the input length wins when both are invalid, and that all three output slots remain unchanged. Unit tests check 31-byte fields, 127-byte reasons, the final NUL at exact capacity, and truncation at a UTF-8 boundary. No fixture values are added.

## TIMEOUT: `copy_text`, line 88, delete `!`

The original loop decrements `n` until it reaches a UTF-8 boundary; zero is always a boundary, so it terminates. The mutant instead loops while `n` is a boundary. For ASCII text it reaches zero, where `saturating_sub(1)` leaves it at zero and `is_char_boundary(0)` stays true. There is no iteration limit or other exit. Empty text also enters this infinite loop immediately. This is a mutation-induced infinite loop, not a fault in the original code; production code is unchanged.

## Verification

Both verification passes with cargo-mutants 27.1.0 tested 116 mutants: 104 caught, one missed (`fixture`, `||` to `&&`, equivalent as explained above), ten unviable and one timeout (`copy_text`, delete `!`). Both commands exited 3 because of the documented survivor and timeout. Runs use `-j 2 --jobserver-tasks 2` instead of `-j 4` to obey the repository CPU limit; the other requested arguments are unchanged. The final pass includes the oversized-length test.

All eight integration tests pass in under 0.01 seconds total. The workspace tests pass through the gate, which exited 0 with final line `GATE GREEN`. The first gate attempt encountered a read-only default staticcheck cache; the successful retry used `XDG_CACHE_HOME="$PWD/target/xdg-cache" GOLANGCI_LINT_CACHE="$PWD/target/golangci-lint-cache" nice -n 10 tools/gate.sh`, without changing repository configuration.

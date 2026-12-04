Mutants not caught before this row: 14; killed by this row: 14; listed as equivalent: 0.

## Coverage of the original survivor list

Locations below use the original report's line numbers; function names identify the current code. The existing tests from the earlier attempt remain, with additional coverage for the last survivor and the C caller's detail contract.

| Location | Mutation | Test and checkable reason |
| --- | --- | --- |
| `rm_algebras_error_kind_name`, lines 282, 283, 285, 286, 287 | Delete the OK, INVALID_INPUT, NULL_POINTER, PANIC or UNKNOWN_ERROR arm (5 mutants). | `capi/tests/mutants_1_error_kind.rs::every_kind_has_its_exact_name` checks every numeric constant, extracted kind and exact string, so the fallback `unknown` cannot replace any arm. |
| Test constants `B` and `C`, lines 672–673 | Delete either negative sign (2 mutants). | `tests::bits_helper_and_constants` requires both affected components to be negative. |
| `tests::bits`, line 675 | Return `vec![0]`, `vec![1]` or `vec![]` (3 mutants). | `tests::bits_helper_and_constants` requires three distinct bit patterns in order and checks empty input separately. |
| `tests::dual_rows`, line 799 | Replace `!=` with `==`. | `tests::dual_rows_selects_by_name` requires no rows for an absent name and at least one row for `dual_sin`. |
| `tests::dual_result`, line 810 | Replace the body with `()`. | The two `dual_result_rejects_wrong_*` tests require an assertion panic for an incorrect success code or error code. |
| `tests::fixture`, line 909 | Replace `\|\|` with `&&`. | `tests::fixture_skips_real_signature` requests `mul`, whose generated rows begin with successful `0:` signatures, and requires a nonempty signature. |
| `tests::check_new_error`, line 934 | Replace the body with `()`. | `tests::check_new_error_rejects_wrong_code` requires an assertion panic for a callback returning success instead of the expected fault. |

## Equivalent mutants

None of the original 14 survivors is equivalent. The earlier report classified the fixture mutation as equivalent only for its existing callers. Calling the same helper with `mul` distinguishes it without changing fixtures or production code.

## Additional boundary coverage

The integration tests check argument lengths zero, one and two; null input/output pointers and null detail; exact packed codes; kind names; all detail fields and numeric set bits; output preservation on failure; core result bits on success; and zero-filled detail storage after success. Unit tests check 31-byte fields, 127-byte reasons, the final NUL at exact capacity, and truncation at a UTF-8 boundary. No fixture values are added.

## TIMEOUT: `copy_text`, line 88, delete `!`

The original loop decrements `n` until it reaches a UTF-8 boundary; zero is always a boundary, so it terminates. The mutant instead loops while `n` is a boundary. For ASCII text it reaches zero, where `saturating_sub(1)` leaves it at zero and `is_char_boundary(0)` stays true. There is no iteration limit or other exit. Empty text also enters this infinite loop immediately. This is a mutation-induced infinite loop, not a fault in the original code; production code is unchanged.

## Verification

The first cargo-mutants 27.1.0 pass tested 116 mutants: 104 caught, one missed (`fixture`, `||` to `&&`), ten unviable and one timeout (`copy_text`, delete `!`). The final pass adds the distinguishing real-signature test; its result and the gate result follow after completion.

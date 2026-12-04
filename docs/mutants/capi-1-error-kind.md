Mutants not caught before this row: 14 (list entries); killed by this row: 13 by new tests (cargo-mutants was not run, see below); listed as equivalent: 1.

The tool `cargo mutants` was not run in this session (the shell did not allow it). Each kill below is argued from the test, and the `||` to `&&` change in `fixture` was tried by hand.

## Killed

| Location | Mutation | Test |
| --- | --- | --- |
| `rm_algebras_error_kind_name` (5 arms: OK, INVALID_INPUT, NULL_POINTER, PANIC, UNKNOWN_ERROR) | delete match arm | `capi/tests/mutants_1_error_kind.rs`: `every_kind_has_its_exact_name`, `position_bits_do_not_change_kind_or_name` check each name string; a deleted arm gives `unknown`. |
| `B` and `C` constants in the test module | delete `-` | `bits_helper_and_constants` checks `B[1] < 0` and `C[2] < 0`. |
| `tests::bits` | replace with `vec![0]`, `vec![1]`, `vec![]` | `bits_helper_and_constants` checks the exact bit patterns. |
| `tests::dual_rows` | `!=` to `==` | `dual_rows_selects_by_name`: an unknown name gives 0 rows. |
| `tests::dual_result` | replace with `()` | `dual_result_rejects_wrong_success`, `dual_result_rejects_wrong_error_code` (`should_panic`). |
| `tests::check_new_error` | replace with `()` | `check_new_error_rejects_wrong_code` (`should_panic`). |

## Equivalent

| Location | Mutation | Reason |
| --- | --- | --- |
| `tests::fixture`, `cols.next()? != "-" \|\| sig == "0:"` | `\|\|` to `&&` | The first row of each name that the callers ask for is a success row (column 5 is `-`) with a signature other than `0:`, so `find_map` returns the same row; the changed test `fixture_skips_error_rows` still passes with the change (tried by hand). |

## TIMEOUT

`copy_text`, line 88 (`while !text.is_char_boundary(n)`), delete `!`: with the change the loop runs while `n` IS a boundary and `n` does not change at a boundary (`saturating_sub(1)` only runs inside the loop, so it would reduce `n` each pass to 0, where index 0 is a boundary, and then stay at 0 for ever). The loop has no limit that stops it. The code is not changed in this row. `copy_text_truncation_and_nul` runs `copy_text` with a text that fits, which enters the changed loop and so does not return with the change: the mutant ends as a timeout, not as a pass.

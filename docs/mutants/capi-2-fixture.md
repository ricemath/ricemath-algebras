Mutants not caught before this row: 1; killed by this row: 1; listed as equivalent: 0.

| Location | Mutation | Result |
|---|---|---|
| `capi/src/lib.rs` `tests::fixture` (line 909 at the base, now the helper `tests::skip_row`) | `\|\|` to `&&` | Killed: the row test needs the generated rows to hold an error row that comes before a valid row of the same name, and they hold none, so the test `skip_row_truth_table` calls the condition directly with an error row and a `0:` signature row. |

## Timeout

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs` `copy_text` line 88 | delete `!` in `while !text.is_char_boundary(n)` | No limit stops it: with `!` deleted the loop runs while `n` is a boundary; `n` reaches 0 by `saturating_sub(1)`, 0 is always a boundary, so `n` stays 0 and the loop never ends for any text that is not empty. The real code is not changed in this row. |

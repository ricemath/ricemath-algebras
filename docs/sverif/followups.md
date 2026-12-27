KEY_TAIL: SVERIF-FIX-R5-1-CHECK-OTHER-FAMILIES
TITLE: algebras SVERIF: check the families that recheck 4 did not reach
SIZE: m
DEPENDS_ON: none
TEXT: Findings F5. Recheck 4 gave definitions D1.15 to D7.10 and checked only the rotation family. Statements D2.29 to D2.35, D3.20 to D3.25, D4.26 to D4.29, D5.15, D5.16, D6.9 to D6.11 and D7.9 are SKIPPED, and so is D2.28 for ten Euler orders. No test is ignored now. Add fresh points (mpmath at 50 digits or exact Python integers) and tests for the most used families first: uncertainty, integral, interval, exact and big. A test that fails because the code is wrong stays as `#[ignore = "<finding id>"]`. Files it may change: docs/sverif/dod.md, docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv. Pass when: `tools/gate.sh` exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the TSV, when it is read, then it has points for uncertainty, integral, interval, exact and big functions, no input is in tests/fixtures/, and the rows number at most 400 in total.
2. Given `cargo test --offline --test sverif`, when it runs, then each added family has a value test, an error test that names the variant and an edge test, and each test runs in under 5 seconds.
3. Given docs/sverif/report.md, when it is read, then D2.28 and D2.29 to D2.35, D3.20 to D3.25 and D4.26 to D4.29 are yes or no with evidence, none is SKIPPED for "not checked in this row", and the last line is `SVERIF: <grade> <date> <commit>`.
4. Given src/ and the protected folders, when they are compared with the base, then no line is changed.

KEY_TAIL: SVERIF-FIX-R5-2-FRESH-POINTS-FULL-MODE
TITLE: algebras SVERIF: make the full mode of fresh_points.py work again
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6. `python3 -I tools/sverif/fresh_points.py --date <date>` fails with `ValueError: could not convert string to float: 'angles'` in `key` (called from `select`) because the oracle now writes rows with an argument that is not a number. Fix `key` and the callers so that the full mode rebuilds the earlier rows, then run it and check that the earlier rows keep their inputs. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the oracle of today, when the generator runs with no option, then it exits 0 and writes the TSV.
2. Given the new TSV, when `cargo test --offline --test sverif` runs, then every test that is not ignored passes.
3. Given the new TSV, when its first line is read, then it names the generator, the date and the mpmath version.

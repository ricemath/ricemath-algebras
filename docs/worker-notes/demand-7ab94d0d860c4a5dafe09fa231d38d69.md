Implement the Go scalar API and input checks from the existing Rust definitions.
Read the repository rules and existing Go fixture helpers before choosing the API.
Write failing scalar tests, implement only the two assigned Go files, then run focused tests and the project gate.
Keep this required progress record; leave committing to the launcher.
Verified input-check ordering and scalar semantics; CodeGraph has zero indexed files, so source reads are necessary. Use a generic arithmetic provider for native Go coefficients; no Signature exists yet, so checks accept a dimension provider.
Wrote scalar tests first: integer oracle comparisons, float edge cases, ordered input checks, Rust math/constants cases, and real multiplication fixture replay. Running them before adding the implementation to prove the missing API fails.
Confirmed the new tests fail on the missing API, then implemented checked native-coefficient arithmetic and math adapters. Focused tests now pass except fixture replay parsing an intentionally invalid-length input; fix replay validation and trim the 440-line change to the 400-line limit before the gate.
Replay now validates arguments in order and uses generic helpers for exact and bounded float results. Addressed lint suggestions; focused tests rerun, then reduce line count and run the full gate with writable linter caches.
Focused race tests pass: 21 fixture rows plus independent integer boundary checks and float math/constants ports. Both Go files total 400 lines, strict lint reports zero issues, and the full project gate is running.
- 2026-12-02T17:38:00Z launcher: no commit for 60 s; 390 s elapsed. Files changed so far: docs/worker-notes/demand-7ab94d0d860c4a5dafe09fa231d38d69.md, go/scalar.go, go/scalar_test.go.
Full gate passed Rust, no_std, docs, Go lint, and race tests; cross builds are finishing. Trimmed redundant test structure to include this required record within the line budget and strengthened NaN negation verification; rerun the gate for the final files.
Complete: final focused race tests pass (21 fixture rows), strict lint reports zero issues, and the final full gate exits 0 with GATE GREEN. Only the two assigned Go files and this required record were written; launcher handles commits.

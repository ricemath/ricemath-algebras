Add C ABI fixture replay with independent core buffers and explicit error codes.
Cover concurrent calls against serial results, with no timing dependencies.
Prove wrong binding detection, then run focused tests and the project gate.
Only replay tests and this required worker record are planned changes.
Read ABI wrappers and fixture readers; C exports are f64 only, so replay uses f64 core on each file input.
CodeGraph status points to checkout but index has zero symbols; direct reads needed. Building shared dispatch table next.
- 2026-12-03T13:29:57Z launcher: no commit for 60 s; 723 s elapsed. Files changed so far: docs/worker-notes/demand-459a20fb94f241eba8a4a0af831fb96f.md.
Wrong-binding experiment: C dual_sin called core dual_cos; replay failed naming dual_sin in 9.13s; original C source restored byte for byte.
Clippy passes without exceptions; replay includes zero-divisor pair and search outputs, including a four-tuple prefix. Next: rerun focused suite and gate.
Focused replay/thread suite exit 0; wall time 9.40s including compilation. Counts: exact 1387, values 982, f32 971, dual inverse 208 each (task says 207), trig 37 each, split 28 each, Moufang 36, zero divisors 30; skipped 0.
Focused tests pass after restoration: 2 passed, harness 8.01s. Full gate running; no production or fixture changes.
Gate reached workspace tests after lint checks; replay covers 3952 input rows, no skips. Waiting for complete gate result.
Workspace suite passed, including new replay/thread tests in 7.51s. no_std tests, docs and microcontroller build passed; gate now checks Go and Perl.
Gate stopped at Go staticcheck: default cache path is read-only. Rerunning unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under /tmp; no source changes needed.
Session-base scope verified against d3fcb2bec67d114c978bf7144fd451041b0411fb: only capi/tests/replay.rs and required worker notes. Production C source restored; dependency-head tool/fixture differences predate this session. Gate rerun in progress.
Gate rerun again passed Rust workspace, no_std, docs and target build; writable-cache Go lint checks now running. New suite took 9.65s under gate load.
Go staticcheck and golangci-lint passed with writable caches (0 issues). Gate is running Go race tests and benchmarks; no implementation changes since focused pass.
Go race tests and benchmark run passed. Gate is cross-building supported Go targets before Perl and final C checks.
Cross-build stage still running with a fresh writable cache; no gate errors. Waiting for declared gate to finish.
Full gate with writable tool caches exited 0 in 281.16s.
Complete: tools/gate.sh exited 0 with last line GATE GREEN (281.16s; writable temporary caches). Added 392-line replay test plus required worker record only; no production, fixture, dependency or lint changes. Focused suite 2 passed in 8.01s; wrong binding produced 14 named differences and was restored.

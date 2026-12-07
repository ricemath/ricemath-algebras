Reconcile release inventories, public documentation contracts, and verification criteria with the existing implementations.
Preserve numerical code and public signatures; update only authorized documentation and inventory/regression tests.
Start from PLAN.md and the named verification files, then run focused Rust tests, doc tests, and tools/gate.sh.
Extended the inventory regression to reject stale PLAN.md claims; focused tests are compiling. Existing docs/examples cover 55 functions, but the embedded README count remains 36 and several scalar-only contracts incorrectly mention libm.
Observed both stale inventory assertions fail, corrected the authorized embedded count and historical release claims, and passed 15 library + 11 split-quaternion + 8 verification tests. Full gate started; report now records F2/F3 separately from outstanding F1/F4 audit coverage.
Gate passed fixture provenance/spec checks, documentation checks, Rust formatting/clippy, lint baselines and C/JS/Python/shell lint; workspace tests are running. Comparing source with the supplied commit requires ignoring doc-related blank lines; checking substantive differences next.

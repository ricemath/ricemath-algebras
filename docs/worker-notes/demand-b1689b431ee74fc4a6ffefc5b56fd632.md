I will resolve the retained number-forms gate conflict while preserving both language checks.
I will reproduce the Python buffer-protocol regression and inspect the wheel backend assertion.
I will fix the binding dispatch at its source, then run focused Python tests and applicable lints.
The full gate is reserved for the factory under this session's explicit time budget.
The gate part already preserves Python and wasm checks; the raw-buffer bypass and wheel unwrap assertion are present. Focused surface/number-form tests and lint reproduction are running.
mw-test routes this Rust project to cargo and rejects Python paths; using the exact Python pytest command from the gate instead. Ruff and Refurb passed. Added native-wrapper buffer parity checks to cover installed-wheel dispatch.
The native and ctypes surface plus number-form suite passed (101 tests). All generator checks, lint baseline, Rust formatting, and workspace Clippy passed. Broader Refurb reports only unchanged legacy files; task files are clean. Fixture replay and wheel tests are next.
Expanded source checks passed: 110 tests, two wheel-only skips. The wheel builds offline; fresh-environment installation and replay now test the pyo3 backend with form dispatch enabled.
Pyright reports 100% type completeness. Task-file Ruff and Refurb are clean; the native-wrapper regression test is included in the 110 passing source tests.
Fresh-wheel form tests exposed mismatched exception identities: wrappers raised ctypes errors while public errors were pyo3 classes (three failures). I will translate wrapper errors to the active backend while preserving all detail fields, then repeat source and wheel tests.
The new exception regression failed before the fix and passed after it; source tests now pass 112 tests with two wheel-only skips. Extracted backend error translation into a small helper to meet Ruff complexity limits.
Final verification: 112 source tests passed (2 wheel-only skips); 105 freshly installed wheel tests passed. Ruff, changed-file Refurb, generators, lint baseline, Rust fmt/Clippy and Pyright (100%) passed. The gate part preserves both Python and wasm checks; full gate is reserved for the factory. Work is complete.

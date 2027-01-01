Continue the Python number-form implementation and retain its acceptance criteria.
Resolve the number-form gate-part conflict while preserving both checks.
Reproduce the buffer-protocol regression and the wheel backend assertion, then fix their causes.
Run focused Python tests and affected lint/generator checks; the factory runs the full gate.
Resolved the gate-part conflict, retained both generators, and updated wheel checks to unwrap dispatch before verifying the native backend; added raw-buffer identity regression cases.
C library release build passed. Ruff and lint baseline checks passed. mw-test selected cargo for Python files and failed before tests; running the named pytest tests directly instead.
Python/WASM generators and shell syntax passed. Preparing fixture replay and building a fresh wheel to validate the revised native-backend assertions; focused Python tests are still building their native module.
Focused regression and number-form tests passed: 95 passed in 42.69s, including the retained buffer-protocol failure. Workspace rustfmt/clippy, language coverage, and Rust/C/Python/WASM generator checks passed.
The complete pyo3 surface/error selection passed (13 tests); fixture output generation completed. Source-package replay, wheel build, and focused gate integration tests are running.
Fresh installed-wheel checks passed: 11 tests, including native backend unwrapping and fixture replay. Source buffer/number-form tests (95), pyo3 surface/error tests (13), and Rust integration checks (8) passed. Full gate remains for the factory as required.

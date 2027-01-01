Continue the Python number-form implementation and retain its acceptance criteria.
Resolve the number-form gate-part conflict while preserving both checks.
Reproduce the buffer-protocol regression and the wheel backend assertion, then fix their causes.
Run focused Python tests and affected lint/generator checks; the factory runs the full gate.
Resolved the gate-part conflict, retained both generators, and updated wheel checks to unwrap dispatch before verifying the native backend; added raw-buffer identity regression cases.
C library release build passed. Ruff and lint baseline checks passed. mw-test selected cargo for Python files and failed before tests; running the named pytest tests directly instead.

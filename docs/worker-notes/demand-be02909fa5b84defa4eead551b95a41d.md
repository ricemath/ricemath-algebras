Implement the five algebra predicates from the basis sign definitions.
Write exact replay and structural property tests first, then confirm they fail on the stub.
Keep changes limited to the row files and this required progress record.
Run focused tests in both feature modes and the declared project gate.
Read the basis definitions and seed APIs; CodeGraph returned no symbols. Added five replay tests and the required route P checks before implementation.
The new test target failed with all five imports missing, as required. Implemented bounded i32 basis identities and the cubic XOR-constrained composition check.
Focused tests passed: 12 tests, all 630 exact fixture rows, and required route P checks in 1.54 seconds. The full gate is now running.
Full gate exited 0 with GATE GREEN: lint, all tests in default and no-default-feature modes, doctests, documentation, and thumbv7em-none-eabihf no_std build passed. No fixture or protected seed files changed; implementation is complete.

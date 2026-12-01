Implement the split-quaternion matrix maps and kind within the assigned module, spec, and test paths.
Read the repository contract and helper API, then write fixture replay and algebraic property tests first.
Confirm the tests fail on the stub, implement checked arithmetic, and run the focused tests and project gate.
Keep fixtures and shared infrastructure unchanged; record progress and final validation here.
Wrote fixture replay, ten-pair matrix properties, identity, round-trip, kind, invalid-input, and overflow tests; the focused command failed on the three missing stub functions as required.
Blocked by the exact kind signature: Scalar has no PartialOrd or sign method, while src/scalar.rs is protected. Recorded two API corrections in NEEDS_OWNER.json; recommend adding PartialOrd to Scalar.
Final: gate passed fixture integrity, spec consistency, and formatting, then failed compiling tests because the requested functions are absent. Source, spec, shared API, fixtures, and tools remain unchanged pending the owner API decision.

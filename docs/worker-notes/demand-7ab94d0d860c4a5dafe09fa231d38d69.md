Implement the Go scalar API and input checks from the existing Rust definitions.
Read the repository rules and existing Go fixture helpers before choosing the API.
Write failing scalar tests, implement only the two assigned Go files, then run focused tests and the project gate.
Keep this required progress record; leave committing to the launcher.
Verified input-check ordering and scalar semantics; CodeGraph has zero indexed files, so source reads are necessary. Use a generic arithmetic provider for native Go coefficients; no Signature exists yet, so checks accept a dimension provider.
Wrote scalar tests first: integer oracle comparisons, float edge cases, ordered input checks, Rust math/constants cases, and real multiplication fixture replay. Running them before adding the implementation to prove the missing API fails.

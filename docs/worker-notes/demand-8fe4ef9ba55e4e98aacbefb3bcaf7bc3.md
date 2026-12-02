Port the exponential, logarithm, trigonometric and matrix APIs to Go with Rust-compatible validation.
Read the Rust implementations and existing Go replay helpers before writing table-driven failing tests.
Change only the four assigned Go files plus this required worker record; preserve fixtures and shared APIs.
Run focused Go tests, race checks and tools/gate.sh; leave commits to the launcher.
Prior attempt already contains all twelve functions and fixture replays, but lacks the requested property and validation tests; CodeGraph has an empty index, so source reads are local. Rust tests document two representable-minimum fixture exceptions that the Go replay already mirrors.
Added exp/log inverse and power identities, element trig identities for successful fixture rows, explicit errors.As validation precedence, output-tail preservation and hyperbolic-null boundary tests. Baseline race run is building; next add matrix and search properties, then run lint and the full gate.

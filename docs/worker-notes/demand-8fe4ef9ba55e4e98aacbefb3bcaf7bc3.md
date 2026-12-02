Port the exponential, logarithm, trigonometric and matrix APIs to Go with Rust-compatible validation.
Read the Rust implementations and existing Go replay helpers before writing table-driven failing tests.
Change only the four assigned Go files plus this required worker record; preserve fixtures and shared APIs.
Run focused Go tests, race checks and tools/gate.sh; leave commits to the launcher.
Prior attempt already contains all twelve functions and fixture replays, but lacks the requested property and validation tests; CodeGraph has an empty index, so source reads are local. Rust tests document two representable-minimum fixture exceptions that the Go replay already mirrors.
Added exp/log inverse and power identities, element trig identities for successful fixture rows, explicit errors.As validation precedence, output-tail preservation and hyperbolic-null boundary tests. Baseline race run is building; next add matrix and search properties, then run lint and the full gate.
All requested Rust property-test families now have Go counterparts, including dimension-64 matrix action and every two-term search tuple through dimension 32. Formatted total is 685 lines for the four Go files, below 800; focused race tests and repository Go lint are running.
Focused Go race tests passed in 7.45 seconds and golangci-lint reported zero issues. Excluding the two implementation files makes the tests fail to compile with undefined Exp/Ln/Sin/etc., proving the tests require this row. Added scalar trig bit checks and strict route-X bounds matching Rust.

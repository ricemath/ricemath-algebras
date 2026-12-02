Port the exponential, logarithm, trigonometric and matrix APIs to Go with Rust-compatible validation.
Read the Rust implementations and existing Go replay helpers before writing table-driven failing tests.
Change only the four assigned Go files plus this required worker record; preserve fixtures and shared APIs.
Run focused Go tests, race checks and tools/gate.sh; leave commits to the launcher.

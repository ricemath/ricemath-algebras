Port the eight division and Moufang functions into the Go package.
Write table-driven fixture and identity tests before implementation.
Preserve Rust validation order, checked arithmetic, and error input names.
Run focused race tests and the repository gate; change only the assigned files plus this required record.
Read Rust division and Moufang implementations, Go arithmetic, and replay helpers; the CodeGraph index has no symbols. Next: write replay and validation tests before implementation.
- 2026-12-02T18:37:43Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-2d0b55e51d414f98b91aaffce33f0f9f.md, go/division_test.go.
Wrote fixture, inverse identity, bracket identity, validation-order and float32 Moufang tests first. Running them against the base to confirm missing API failures.

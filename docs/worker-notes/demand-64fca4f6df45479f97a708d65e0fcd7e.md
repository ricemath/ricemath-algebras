I will read PLAN.md and the C API soname tests plus the musl workflow job.
I will update target-directory discovery consistently in related C API tests and preserve non-musl failures.
I will run focused Rust/workflow checks only because the packet forbids the full gate in this session.
The page examples test is explicitly disabled on musl and has a fallback build; soname.rs is the only direct shared-library lookup. Next I will implement CARGO_TARGET_DIR resolution and musl skip behavior, and move the release build before tests.
The alternate-target release build and soname tests passed (2/2); cargo fmt --check passed. I updated page_examples.rs to resolve CARGO_TARGET_DIR too; next I am running its focused integration test using /tmp/target and reviewing the diff.
The workflow package test passed (2/2), confirming the Alpine job remains structurally valid; the focused soname and page example tests passed with CARGO_TARGET_DIR=/tmp/target. I did not run tools/gate.sh because the packet explicitly forbids the full gate in this session. Final check: formatting and whitespace checks passed.

I will read PLAN.md and the C API soname tests plus the musl workflow job.
I will update target-directory discovery consistently in related C API tests and preserve non-musl failures.
I will run focused Rust/workflow checks only because the packet forbids the full gate in this session.
The page examples test is explicitly disabled on musl and has a fallback build; soname.rs is the only direct shared-library lookup. Next I will implement CARGO_TARGET_DIR resolution and musl skip behavior, and move the release build before tests.

Plan: make cargo test pass with only Rust on PATH. Find tests that spawn cc/python3/bash/etc, gate them with tool_present helper (RICEMATH_REPO_TESTS aware), keep gate.sh export, verify with PATH-restricted cargo test.
- turn4: lint failures = allow attrs, eprintln, unwrap, indexing in capi/tests/page_examples.rs + tool_present helpers. Rewriting them lint-clean; cc gating already present.
- turn5: rewrote capi/tests/page_examples.rs and tool_present helpers lint-clean (no allow/eprintln/unwrap outside tests). next: clippy on capi tests, then PATH-restricted cargo test
- turn7: clippy capi tests clean; restricted-PATH workspace test running in background (log in $d/out.log, path in /tmp/restricted_dir_path)

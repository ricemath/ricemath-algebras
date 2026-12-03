I will add the twelve exp_log and matrix C exports in capi/src/lib.rs.
I will first read the plan, ABI helpers, and core signatures, then write failing unit tests.
The wrappers will delegate all mathematics to the core and preserve output and error-detail rules.
I will run focused C API tests and tools/gate.sh; the launcher handles commits.
Read the existing ABI and core methods; new output wrappers will stage results so errors preserve caller buffers. Tests will load generated fixture inputs rather than type fixture values.
The tests first failed on the twelve missing exports. All fourteen C API tests now pass; I am extending edge coverage and checking workspace lint before the gate.
Workspace lint identified large matrix staging buffers; finite f64 matrix entries only multiply by basis signs, so these wrappers use the existing direct helper after validation. Added overflow-preservation, short-buffer, and enumeration truncation tests without lint exceptions.
The gate passed fixture integrity, specs, formatting, workspace clippy, and lint checks. It is now running workspace tests; no dependencies or lint baseline changes were needed.
All workspace tests passed, including sixteen C API tests in 0.04 seconds. The gate continues through documentation, no_std, and the existing language-port checks.
Workspace tests and all 59 core documentation examples passed; validation report matches. Waiting for the no-default-features build and the remaining gate checks.
The first gate passed all tests including no_std, but rustdoc rejected the unquoted pair tuple as a link. Marked the tuple as code and reran the full gate.
The rerun passed workspace and no_std tests again and reached documentation generation with the corrected tuple comment. All implementation changes remain confined to capi/src/lib.rs.
Final: all twelve exports and tests are implemented. Sixteen C API tests passed in 0.04 seconds; workspace clippy/tests, no_std tests, docs, and the thumbv7em build passed. The gate then failed in Go build/vet because the device has no space left; remaining Go and Perl gate steps could not run. No cleanup outside task paths was attempted. The launcher handles commits.
The space check isolated the failure to the /tmp tmpfs; the checkout filesystem has ample space. Rerunning the gate with TMPDIR under target/gate-tmp, without deleting files or changing configuration.
- 2026-12-03T10:35:13Z launcher: no commit for 60 s; 620 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-cbf518417a3d45d29c87af60adb2d76c.md.
With temporary files redirected to target/gate-tmp, Rust checks passed again and the gate is running Go build/vet on the filesystem with free space.
Go build/vet and formatting passed after the temp-directory change. Staticcheck then hit a read-only default cache; rerunning with XDG_CACHE_HOME under target/gate-cache as well.
- 2026-12-03T10:36:47Z launcher: no commit for 61 s; 713 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-cbf518417a3d45d29c87af60adb2d76c.md.
The full gate is rerunning with build scratch and tool caches on the checkout filesystem. No tracked code changed after the documentation fix.
Go staticcheck and golangci-lint passed with zero issues using the local cache. The gate is running Go race tests and benchmarks.
Go race tests and benchmarks passed. Waiting for the gate's Go cross builds and Perl checks; the cache and scratch changes are only invocation environment variables.
Final result: COMPLETE. The full gate exited 0 with last line GATE GREEN, using TMPDIR=target/gate-tmp, XDG_CACHE_HOME=target/gate-cache and GOLANGCI_LINT_CACHE=target/gate-cache/golangci-lint to avoid host scratch/cache restrictions. All twelve exports, fixture-based bit comparisons, error/null checks, overflow preservation, and enumeration edge tests are implemented; no lint exceptions, new dependencies, or fixture changes. No git writes were performed.

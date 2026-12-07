KEY_TAIL: SVERIF-FIX-1-DOCS
TITLE: Reconcile release documentation and precision contracts
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F2 and F3 in docs/sverif/dod.md, docs/sverif/report.md, PLAN.md, README.md, docs/guide/, docs/validation-report.json, documentation comments in src/, and tests/sverif.rs. Preserve function signatures and numerical behavior. Distinguish vector-kind classification from full norm. Document each function's actual caller-type algorithm; require f64 promotion only for identified published f64 coefficients. Add runnable examples and truthful function inventories. No ignored tests to turn on.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the 55 implemented functions, when documentation and validation inventories are checked, then each is represented and no obsolete 36-function completeness claim remains (new tests/sverif.rs::release_inventory_matches_public_functions).
2. Given public function docs, when doc tests run, then each function has a runnable example and an explicit precision/range/citation contract (Rust doc tests for each item).
3. Given fixed-array APIs and vector-kind classification, when the DoD is compared with specs, then criteria describe the actual API and classify a real split quaternion consistently (tests/split_quaternion.rs::kinds_distinguish_vector_norm_signs).

KEY_TAIL: SVERIF-FIX-2-CORE-TESTS
TITLE: Complete fresh signature and special-value verification
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve core portions of F1 and F4. Allowed files: tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py, tests/<module>.rs, docs/sverif/report.md. Limits: tests only. Include oracle generation as test support. Complete every core SKIPPED statement, fresh boundary/regime points, i64 equality, quaternion and split-function X comparisons, determinant and chain-rule checks. Replace packed argument fields with the work packet’s individual input columns and retain rounded-input novelty checks. Derive composite bounds instead of copying unexplained factors; assert exact error variants. No production edits, protected fixtures or helpers. No ignored tests to turn on; report any newly found numerical defect with its own ignored regression.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every signature through four levels and sampled larger signatures, when fresh exact products/basis pairs and identities replay, then independent expected values agree (tests/sverif.rs, new signature sweep tests).
2. Given each float input's domain ends, subnormals and q-regime transitions, when f32/f64 calls replay, then exact error variants or oracle bounds hold and each test takes under one minute (tests/sverif.rs, new boundary tests).
3. Given composite property checks, when their tolerances are reviewed, then each larger factor has a derived conditioning bound and no direct fixture bound is widened (tests/exp_log.rs and tests/split_complex.rs).

KEY_TAIL: SVERIF-FIX-3-BINDING-TESTS
TITLE: Replay fresh oracle points through present bindings
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve binding portions of F1 in capi/tests/, wasm/tests/, go/*_test.go, python/tests/, tools/sverif/fresh_points.py and docs/sverif/report.md. Limits: tests only. Use the generated independent references, not Rust outputs as the sole mathematical oracle. Cover all functions currently implemented by each present surface; absent surfaces and additions belonging to open binding rows are excluded. Verify versions and documentation names. No ignored tests to turn on.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given generated fresh points, when C, wasm, Go and ctypes replay them, then all implemented function families satisfy their oracle bounds (capi/tests/replay.rs, wasm/tests/replay.mjs, go/replay_test.go, python/tests/test_replay.py).
2. Given invalid inputs, null pointers where applicable and overflowing outputs, when present surfaces are called, then each returns its exact documented error kind/detail and preserves outputs on failure (the same binding test files).
3. Given each binding version and documented function name, when compared with core VERSION and C declarations, then no mismatch remains (binding replay tests and documentation name checks).

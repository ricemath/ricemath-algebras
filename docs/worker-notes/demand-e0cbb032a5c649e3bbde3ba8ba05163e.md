Plan: read AGENTS.md, PLAN.md; add integral/zero_divisors/octonion_symmetry bindings to wasm/ and python/ following existing pattern; gate last.
t1: read wasm numbered-f64 wire + capi oct_more.rs; checking python + replay tests for pending lists
t2: decided: python ctypes _octonion.py first (table-driven), then wasm numbered calls 55+, docs, changelog
t3: wrote python/_octonion.py, committed; building capi release
t4: python layer + tests + pyi pass (8 tests, ruff clean). Next: wasm calls 55+, JS table, docs
t5: wrote wasm/src/octonion.rs (47 calls); next wire into lib.rs + JS
t6: wasm octonion wire + JS + wasm/tests/octonion.mjs pass; next d.ts, gate wiring, docs, changelog
t7: docs/python.md, docs/wasm.md, CHANGELOG done; next: run doc tests, README, full gate
t8: python/README.md needs a section per stub function (test_readme); generating via /tmp/genreadme.py
t9: python/README.md sections generated; python tests all pass; running gate in background -> /tmp/gate.log

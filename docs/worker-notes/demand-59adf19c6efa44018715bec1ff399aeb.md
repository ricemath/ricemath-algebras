Implement Python thread verification, the runnable example, and the user documentation.
Read the plan and repository rules before using the existing replay and C example contracts.
Keep changes within the named task files plus this required progress record.
Run focused Python checks and the configured project gate; leave commits to the launcher.
Added the tests first; preparing the native library and replay output to demonstrate the missing document failure. README has no WebAssembly section, so Python will precede the licence after the existing C section.
Confirmed both document tests fail before implementation; built the native library and replay values. The Python example produces the exact C example text, including the invalid-input detail.
Thread replay passed in 3.29 seconds with eight workers and four repetitions. Wrote all 55 API mappings, setup/error/thread guidance and output captured from the example; Ruff check and format pass.
All 3311 Python tests passed in 9.81 seconds. Full gate has passed fixture/spec checks, formatting, Clippy and lint checks and is running Rust tests; task additions remain below the 400-line limit.
- 2026-12-03T18:25:23Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: CHANGELOG.md, PLAN.md, README.md, docs/python.md, docs/worker-notes/demand-59adf19c6efa44018715bec1ff399aeb.md, python/examples/example.py, python/tests/test_example.py, python/tests/test_threads.py.
Gate continues without failures; waiting for remaining no_std, language-port and binding validation steps.
Workspace tests, documentation examples, no_std tests and microcontroller build passed. Gate stopped on Staticcheck's read-only external cache; retrying unchanged gate with writable tool caches under target/.
- 2026-12-03T18:28:24Z launcher: no commit for 60 s; 513 s elapsed. Files changed so far: CHANGELOG.md, PLAN.md, README.md, docs/python.md, docs/worker-notes/demand-59adf19c6efa44018715bec1ff399aeb.md, python/examples/example.py, python/tests/test_example.py, python/tests/test_threads.py.

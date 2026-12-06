This attempt addresses the two Pyright attribute errors in the SVERIF generator.
Read the repository plan and rules before editing; preserve the existing verification scope.
Use precise module typing, then run focused checks and the configured project gate.
Replaced the untyped Values parameter with the numeric cast that select actually needs; checking Pyright, Ruff, audit tests and the full gate.
Pyright reports zero errors; Ruff and all seven focused Rust audit tests pass.
Full regeneration is blocked by the cached oracle environment: default Python lacks packages and Python 3.14 cannot load the cached NumPy extension. The generated TSV remains unchanged; the full gate is still running.
Direct helper checks reproduce the existing selected rows for both dtype groups. Gate passed Rust workspace/no_std/docs and lint checks and is checking bindings.
Go race/cross-build, Perl (17,990 tests), and C checks passed. Waiting for wasm, Python, MATLAB and Excel gate stages.
- 2026-12-06T23:47:10Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-340fdaefdf7a4ddc9d681677c016fffa.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
Wasm replay, Python (3,311 tests), and MATLAB (3,952 replay rows; zero differences) passed. Excel checks are running.
Final: both reported Pyright errors are fixed; Pyright, Ruff, seven SVERIF tests, and direct selection replay pass. TSV hash is unchanged.
Full gate exited 1 at the XLL Wine harness: wineserver could not create its runtime directory on the read-only filesystem; all preceding stages passed. Full oracle regeneration is also unavailable because cached NumPy extensions cannot load. No protected implementation or fixture path was changed.

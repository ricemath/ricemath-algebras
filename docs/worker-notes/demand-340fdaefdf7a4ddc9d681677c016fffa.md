Audit release 0.1 against docs/sverif/dod.md without changing production code.
Generate independent fresh oracle points, add replay and evidence tests, and document gaps honestly.
Read provenance and repository rules first; use existing permitted oracle sources only.
Run focused Rust tests and the declared gate, then record findings and follow-up rows.
Initial audit found 55 module functions, 36 root exports, and incomplete precision documentation; default Python lacks mpmath, so checking local package caches without network.
- 2026-12-06T23:23:06Z launcher: no commit for 60 s; 573 s elapsed. Files changed so far: docs/worker-notes/demand-340fdaefdf7a4ddc9d681677c016fffa.md.
Local cached oracle packages are available; Python ABI mismatch resolved by using the installed 3.13 interpreter. Writing generator and generic replay for all 55 functions; upstream source reading stays within provenance permissions.
Fresh replay now passes all 55 functions at both precisions (7 tests total, 0.31 seconds); generator checks rounded input novelty. Coverage tool exists but llvm-tools is missing and cannot install; report will mark coverage SKIPPED.
- 2026-12-06T23:28:39Z launcher: no commit for 60 s; 906 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-340fdaefdf7a4ddc9d681677c016fffa.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
Report now accounts for all 108 statement ids, distinguishing sampled evidence from unverified universal claims; provisional B findings cover missing checks, criterion/API mismatches, documentation, and loose property/error assertions. Three concrete follow-up rows drafted; production paths unchanged.
Two gate attempts caught audit-test lint/formatting changes during development; focused checks fixed those. Full workspace and 59 doctests passed in the second run before a transient macro edit reached no_std compilation. Rerunning the final gate against stable files.
Final artifact count is 602 generated points across all 55 functions, with 3–6 per function/type, and under 400 authored lines. Marked audit partial explicitly because exhaustive core/edge sweeps and new binding replays remain, rather than presenting those gaps as completed verification.
Final gate has passed Rust workspace tests, C replay, all 59 doctests, and no_std host tests so far. Protected-path diff against the assigned base is empty; remaining gate checks cover the language bindings and release tooling.
Final gate passed Go formatting and static analysis (0 issues), and is running race tests and the remaining binding checks. Report keeps unfinished item-by-item documentation comparisons SKIPPED rather than overstating representative inspection.

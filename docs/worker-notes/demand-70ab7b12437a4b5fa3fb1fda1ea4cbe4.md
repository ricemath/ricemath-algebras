Plan: study the R/Fortran/COBOL row (847ce57f), then add MATLAB and Excel wrappers for the exact, bound, _u, rotation functions, with replay tests and docs.
- 2026-12-23T22:04:03Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-70ab7b12437a4b5fa3fb1fda1ea4cbe4.md.
- 2026-12-23T22:05:03Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-70ab7b12437a4b5fa3fb1fda1ea4cbe4.md.
wrappers written (matlab/src/+ricemath/+algebras). Next: quick octave check, test_hyper.m w/ fixture replay, gate lines, docs, excel.
MATLAB side done and passing 10/10 in octave (test_hyper.m). Next: miss_hit, C lint, gate.sh lines, build_pkg, Excel, CHANGELOG.
gate.sh + build_pkg + C lint done. Running full run_tests; then Excel (rotations, fraction text, bounds), CHANGELOG, README.

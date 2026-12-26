# Worker Notes: ALGEBRAS-LARGE-DIMENSION-FAST-PRODUCT-C-BINDINGS

Plan:
1. Read `docs/expansion/large-dimension-fast-product.md` and inspect existing C API (`capi/`) and language bindings (`csharp/`, `java/`, `python/`, `perl/`, `matlab/`, `r/`, `fortran/`, `cobol/`, `excel-xll/`) to see which exist and how exports, generators, tests, and docs are structured.
2. Implement C library exports (`capi/`) and tests, then proceed language by language in the specified order, running focused tests and committing after each.
3. Update `docs/pages/functions.md`, language pages, `docs/expansion/large-dimension-fast-product.md`, and `CHANGELOG.md`, and run targeted gate checks.

- [turn 1] Started: reading expansion note, PLAN.md, and checking existing language folders.
- 2026-12-26T01:12:41Z launcher: no commit for 60 s; 92 s elapsed. Files changed so far: docs/worker-notes/demand-8deaaf5867424710afffd4f93bd9b7d9.md.
- [turn 7] Added C exports in `capi/src/large.rs` (13 functions: f64, f32, work_len, multiplication counts), declared in `capi/include/ricemath_algebras_exact.h`, updated `python/pyo3/src/keep.rs` via `tools/gen_keep.py`, added `capi/tests/large.rs` and `capi/tests/exact.c` checks. Verifying clippy, C99/C++11 headers, symbols, and tests now.
- [turn 10] Java (`Algebras.java`, `LargeTest.java`, `check.sh`) passed `java/check.sh` (9787 checks, 0 failed). Fixed `Program.cs` path for C#; running `csharp/check.sh` and committing C# and Java now, then implementing Python (ctypes + pyo3).
- [turn 15] Completed and verified Python (ctypes + pyo3 + NumPy) and R (`ricemath_r_large.c`, `large.R`, `test-large.R`: 162 rows + invalid inputs passed). Implemented MATLAB/Octave (`mex_exact.c`, 8 `.m` wrappers, `test_large.m`) and writing Fortran (`ricemath_algebras_large.f90`, `large.f90`) now.
- 2026-12-26T01:24:49Z launcher: no commit for 60 s; 819 s elapsed. Files changed so far: capi/include/ricemath_algebras_exact.h, capi/src/large.rs, capi/src/lib.rs, capi/tests/exact.c, capi/tests/large.rs, cobol/build.sh, cobol/test/large.cob, csharp/src/AlgebrasLarge.cs, csharp/tests/Program.cs, docs/worker-notes/demand-8deaaf5867424710afffd4f93bd9b7d9.md, excel-xll/src/exact_udf.h, excel-xll/src/udf_exact.h.

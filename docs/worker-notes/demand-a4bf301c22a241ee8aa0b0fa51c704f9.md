Plan: write tools/matlab/gen_mex.py, matlab/src/mex_core.c, call.m, miss_hit.cfg, tests, gate steps, AGENTS item.
Part 1 binds the fixed-size functions only (dual_*, split_*, cross7); signature slices and caller buffers are skipped (part 2).
No Octave on this host: Octave steps cannot run here; checked with a stub mex.h and gcc/clang-tidy/cppcheck/miss_hit.

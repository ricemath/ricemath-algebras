Trace the retained Octave test lookup failure in the existing implementation.
Keep changes within the document/package task paths and preserve acceptance criteria.
Run focused Octave tests, then the declared project gate; record results here.
Found run(script_path) changing directories with relative gate paths, a missing builder path, and placeholder example output; fixed test execution paths, building MEX next.
Focused tests exposed package COPYING requirement and pkg install also dropping relative paths. Added COPYING from MIT licence, canonical test paths, and installed-wrapper assertions; capturing real example output.
Package installs and loads in a child Octave process without changing parent paths or package settings; fixture replay reports 3952 rows, 55 functions, zero differences. Full gate running; corrected one lint line and added output-line mismatch coverage.
Document tests pass all four cases, including line-numbered mismatch detection. Checking the remaining package-test assertion while the gate passes Rust and proceeds through language checks.
Initial gate stopped at staticcheck because its default cache is read-only. Rerunning with XDG_CACHE_HOME under target; corrected package assertion because successful uninstall removes its local list file.
Both focused test files now pass with default Octave warnings; all miss_hit checks pass. Package INDEX includes version as well as every numeric function; uninstall check derives the version from DESCRIPTION. Gate rerun continues with writable cache.
Gate passed Rust and Go lint/race tests with the writable cache; cross-builds are running. Final MATLAB files total under 200 lines and all miss_hit checks pass.
Full Octave suite passed: 6 files, zero failures, 3952 replay rows and 55 functions, 23.42 seconds. Focused timings: docs 4/4 in 0.098 seconds; package 1/1 in 1.027 seconds. README diff against dependency head contains only the MATLAB bullet and its separator.
Gate MATLAB step passed with default warnings: zero failures in six files, all 3952 replay rows equal, 22 seconds. Remaining gate checks are Excel and final reports; no protected source or gate files changed.
Complete: XDG_CACHE_HOME="$PWD/target/gate-cache" nice -n 10 tools/gate.sh exited 0; final line GATE GREEN. Fixed document execution/output and package isolation/installability, preserved README bullet and protected paths; launcher handles commits.

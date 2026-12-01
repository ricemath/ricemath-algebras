Inspect the merged split-quaternion implementation and its tests.
Apply the owner-approved PartialOrd bound only to kind and its declared signatures.
Preserve shared APIs and fixtures; verify focused tests, no_std, and the project gate.
No git writes; the launcher saves the changes.
Confirmed focused tests fail on missing functions; implemented all three with checked arithmetic and the approved kind bound, updating only its spec signature and status.
Focused suite passes: 11 tests, including all fixture counts and route P properties; full gate is running after fixture, spec, and format checks passed.
Completed: tools/gate.sh exited 0 with GATE GREEN; standard and no_std tests, doctests, clippy, docs, and thumbv7em-none-eabihf build pass. Base comparison shows only the three task files and this required note; shared APIs, fixtures, helpers, and tools are unchanged.
